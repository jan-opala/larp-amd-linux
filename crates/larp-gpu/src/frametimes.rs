//! Optional per-present intervals for benchmark analysis.
//! `LARP_FRAMETIMES=<file>` appends one line per present in microseconds,
//! flushing every second so interrupted runs lose at most the last second.

use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::time::Instant;

/// 0 not read yet, 1 off, 2 on.
static STATE: AtomicU8 = AtomicU8::new(0);
static OUT: Mutex<Option<(std::io::BufWriter<std::fs::File>, Instant)>> = Mutex::new(None);

/// Notes one time between presents, in microseconds.
pub(crate) fn note(us: u64) {
    let state = match STATE.load(Relaxed) {
        0 => {
            let file = std::env::var_os("LARP_FRAMETIMES")
                .filter(|value| !value.is_empty())
                .and_then(|path| std::fs::OpenOptions::new().create(true).append(true).open(path).ok());
            let on = file.is_some();
            if let Some(file) = file {
                *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some((std::io::BufWriter::new(file), Instant::now()));
            }
            STATE.store(if on { 2 } else { 1 }, Relaxed);
            if on { 2 } else { 1 }
        }
        state => state,
    };
    if state != 2 {
        return;
    }
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((writer, flushed)) = out.as_mut() {
        let _ = writeln!(writer, "{us}");
        if flushed.elapsed().as_secs() >= 1 {
            let _ = writer.flush();
            *flushed = Instant::now();
        }
    }
}
