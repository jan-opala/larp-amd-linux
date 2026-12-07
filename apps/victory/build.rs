//! Compiles the LARP-AMD hand-written shader replacements. DXIL is runtime
//! independent and is loaded by the D3D12 layer; on Linux `tools/dxc.sh`
//! runs Microsoft's compiler under the project's configured Wine prefix.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

const STAGES: [(&str, &str); 4] = [
    ("compute", "cs_6_6"),
    ("pixel", "ps_6_6"),
    ("vertex", "vs_6_6"),
    ("mesh", "ms_6_6"),
];

fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16
        || !hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn newest_include(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            newest_include(&path, newest);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("hlsli" | "h")
        ) {
            *newest = (*newest).max(modified(&path));
        }
    }
}

fn compile(dxc: &Path, source: &Path, output: &Path, target: &str) -> Result<(), String> {
    let part = output.with_extension("dxil.part");
    let result = Command::new(dxc)
        .args([
            "-nologo",
            "-T",
            target,
            "-E",
            "main",
            "-HV",
            "2021",
            "-O3",
            "-Qstrip_reflect",
        ])
        .arg(source)
        .arg("-Fo")
        .arg(&part)
        .output()
        .map_err(|e| format!("DXC ({}) did not start: {e}", dxc.display()))?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "{}:\n{}",
            source.display(),
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    std::fs::rename(&part, output).map_err(|e| format!("{}: {e}", output.display()))
}

fn main() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shaders = repo.join("shaders");
    let sources = shaders.join("replace");
    let output = repo.join("target/shader-replace");
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", output.display());
    println!("cargo:rerun-if-env-changed=DXC");

    let Ok(entries) = std::fs::read_dir(&sources) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    std::fs::create_dir_all(&output).unwrap_or_else(|e| panic!("{}: {e}", output.display()));
    let mut include = None;
    newest_include(&shaders, &mut include);
    let dxc = std::env::var_os("DXC")
        .map(PathBuf::from)
        .unwrap_or_else(|| "dxc".into());
    let mut errors = Vec::new();

    for source in files {
        let (Some(stem), Some(extension)) = (
            source.file_stem().and_then(|s| s.to_str()),
            source.extension().and_then(|s| s.to_str()),
        ) else {
            continue;
        };
        if !matches!(extension, "hlsl" | "views" | "interface") {
            continue;
        }
        // The current Linux port does not bind LARP's custom RT structure
        // views yet; compile only replacements that can be used today.
        if extension == "hlsl" && source.with_extension("views").is_file() {
            continue;
        }
        let Some(target) = profile(stem) else {
            errors.push(format!(
                "{}: invalid replacement filename",
                source.display()
            ));
            continue;
        };
        if extension != "hlsl" {
            let destination = output.join(format!("{stem}.{extension}"));
            if modified(&destination) < modified(&source)
                && let Err(e) = std::fs::copy(&source, &destination)
            {
                errors.push(format!("{}: {e}", destination.display()));
            }
            continue;
        }
        let destination = output.join(format!("{stem}.dxil"));
        if modified(&destination)
            .is_some_and(|made| Some(made) >= modified(&source) && Some(made) >= include)
        {
            continue;
        }
        if let Err(e) = compile(&dxc, &source, &destination, target) {
            errors.push(e);
        }
    }
    assert!(
        errors.is_empty(),
        "shader replacements failed:\n{}",
        errors.join("\n")
    );
}
