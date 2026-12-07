//! Validated DXIL overrides ported from LARP-AMD's hand-written shaders.
//! The replacement keeps xmem's translated root signature and may bind only
//! resources that translation declared. Ray-query replacements with `.views`
//! are deliberately deferred until xmem's RT view integration is ported.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use victory_shader::emit::{HostShader, ROOT_CBV_SPACE, SAMPLER_SPACE, USER_DATA_SPACE};
use victory_shader::{Container, DxilProgram, FourCC, HwStage, ShaderKind};

type Key = (String, &'static str);

#[derive(Clone, Copy)]
struct Binding {
    kind: u32,
    space: u32,
    lower: u32,
    upper: u32,
    structure: bool,
}

struct Replacement {
    path: PathBuf,
    dxil: Vec<u8>,
    bindings: Vec<Binding>,
}

static FILES: OnceLock<Result<HashMap<Key, Replacement>, String>> = OnceLock::new();

const STAGES: [(&str, ShaderKind, HwStage); 4] = [
    ("vertex", ShaderKind::Vertex, HwStage::Vs),
    ("pixel", ShaderKind::Pixel, HwStage::Ps),
    ("compute", ShaderKind::Compute, HwStage::Cs),
    ("mesh", ShaderKind::Mesh, HwStage::Ms),
];

fn key(name: &str) -> Option<(Key, ShaderKind)> {
    let stem = name.strip_suffix(".dxil")?;
    let (hash, stage) = stem.split_once('.')?;
    if hash.len() != 16
        || !hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let (stage, kind, _) = STAGES.iter().find(|(s, _, _)| *s == stage)?;
    Some(((hash.to_owned(), *stage), *kind))
}

fn folder() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("VICTORY_SHADER_REPLACE") {
        return Ok(PathBuf::from(dir));
    }
    let exe = std::env::current_exe().map_err(|e| format!("executable path unavailable: {e}"))?;
    let at = exe.parent().unwrap_or(Path::new("."));
    let candidates = [
        at.join("shader-replace"),
        at.parent()
            .and_then(Path::parent)
            .unwrap_or(at)
            .join("shader-replace"),
    ];
    candidates
        .iter()
        .find(|path| path.is_dir())
        .cloned()
        .ok_or_else(|| {
            format!(
                "no shader-replace folder beside the executable or in its target directory: {}",
                candidates
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

fn read(dir: &Path) -> Result<HashMap<Key, Replacement>, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("{} cannot be read: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "dxil"))
        .collect();
    paths.sort();

    let mut files = HashMap::new();
    for path in paths {
        match load(&path) {
            Ok((key, file)) => {
                files.insert(key, file);
            }
            Err(reason) => tracing::warn!(
                file = %path.display(),
                "shader replacement refused at startup: {reason}; xmem translation remains active"
            ),
        }
    }
    tracing::info!(folder = %dir.display(), usable = files.len(), "shader replacements loaded");
    Ok(files)
}

fn load(path: &Path) -> Result<(Key, Replacement), String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let (key, kind) = key(name).ok_or("expected <16 hex digits>.<stage>.dxil")?;
    if path.with_extension("views").is_file() {
        return Err(
            "this replacement needs LARP ray-tracing view bindings, not yet available in xmem"
                .into(),
        );
    }
    let bytes = std::fs::read(path).map_err(|e| format!("unreadable: {e}"))?;
    let container = Container::parse(&bytes).map_err(|e| format!("invalid DXIL container: {e}"))?;
    let declared_size = bytes
        .get(24..28)
        .map(|b| u32::from_le_bytes(b.try_into().expect("four bytes")) as usize)
        .ok_or("truncated DXIL container header")?;
    let dxil = container
        .part(FourCC::DXIL)
        .ok_or("container has no DXIL part")?;
    let program =
        DxilProgram::parse(dxil.data).map_err(|e| format!("invalid DXIL program: {e}"))?;
    if program.kind != kind {
        return Err(format!(
            "stage mismatch: {:?} container named {name}",
            program.kind
        ));
    }
    if container.part(FourCC(*b"RTS0")).is_some() {
        return Err("replacement declares its own root signature".into());
    }
    if declared_size != bytes.len() {
        return Err(format!(
            "container size {declared_size} differs from file size {}",
            bytes.len()
        ));
    }
    let bindings = bindings(&container)?;
    Ok((
        key,
        Replacement {
            path: path.to_owned(),
            dxil: bytes,
            bindings,
        },
    ))
}

fn bindings(container: &Container<'_>) -> Result<Vec<Binding>, String> {
    let psv = container
        .part(FourCC(*b"PSV0"))
        .ok_or("container has no PSV0 resource declarations")?
        .data;
    let word = |at: usize| {
        psv.get(at..at + 4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("four bytes")))
            .ok_or_else(|| "truncated PSV0 resource declarations".to_owned())
    };
    let runtime_info_size = word(0)? as usize;
    let count = word(4 + runtime_info_size)? as usize;
    if count > 4096 {
        return Err(format!("implausible PSV0 binding count {count}"));
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let stride = word(8 + runtime_info_size)? as usize;
    if stride < 16 || stride > 256 {
        return Err(format!("unsupported PSV0 binding record size {stride}"));
    }
    (0..count)
        .map(|i| {
            let at = 12 + runtime_info_size + i * stride;
            Ok(Binding {
                kind: word(at)?,
                space: word(at + 4)?,
                lower: word(at + 8)?,
                upper: word(at + 12)?,
                structure: stride >= 24 && word(at + 16)? == 16,
            })
        })
        .collect()
}

fn declared(host: &HostShader, binding: Binding, register: u32) -> bool {
    let root = |slots: &[u8]| {
        binding.space == ROOT_CBV_SPACE && u8::try_from(register).is_ok_and(|r| slots.contains(&r))
    };
    match binding.kind {
        // CBV: the translated title's root constants or a root CBV.
        2 => {
            (binding.space == USER_DATA_SPACE && register == 0 && host.user_data_dwords() > 0)
                || root(&host.root_cbvs)
        }
        // Raw SRV and UAV: the binding has to be in the translated root signature.
        4 => !binding.structure && root(&host.root_srvs),
        7 => root(&host.root_uavs),
        // Immediate samplers are made from the title's sampler words.
        1 => binding.space == SAMPLER_SPACE && register < host.static_samplers.len() as u32,
        _ => false,
    }
}

fn compatible(host: &HostShader, replacement: &Replacement) -> Result<(), String> {
    if STAGES
        .iter()
        .find(|(_, _, stage)| *stage == host.stage)
        .is_none()
    {
        return Err(format!("unsupported host stage {:?}", host.stage));
    }
    for b in &replacement.bindings {
        if b.upper < b.lower || b.upper - b.lower >= 256 {
            return Err(format!(
                "unbounded or oversized binding range {}..{} space{}",
                b.lower, b.upper, b.space
            ));
        }
        for register in b.lower..=b.upper {
            if !declared(host, *b, register) {
                return Err(format!(
                    "binding register {register} space{} kind {} is absent from translated interface",
                    b.space, b.kind
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn open() -> Result<(), String> {
    FILES
        .get_or_init(|| folder().and_then(|dir| read(&dir)))
        .as_ref()
        .map(|_| ())
        .map_err(Clone::clone)
}

/// Replaces DXIL only after validating the stage and every statically
/// declared resource against xmem's translated root signature.
pub(crate) fn apply(hash: &str, stage: &str, host: &mut HostShader) -> bool {
    let Some(files) = FILES.get().and_then(|r| r.as_ref().ok()) else {
        return false;
    };
    let Some(replacement) = files.get(&(hash.to_owned(), stage)) else {
        return false;
    };
    if let Err(reason) = compatible(host, replacement) {
        tracing::warn!(hash, stage, file = %replacement.path.display(), "shader replacement refused: {reason}");
        return false;
    }
    host.dxil.clone_from(&replacement.dxil);
    tracing::info!(
        hash,
        stage,
        file = %replacement.path.display(),
        bytes = replacement.dxil.len(),
        "LARP shader replacement active"
    );
    true
}
