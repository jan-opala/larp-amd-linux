//! Timed gameplay benchmark compatible with xmem's `VICTORY_BENCH` output.
//! The route and warm-up accounting are shared with `larp_core::bench`.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use larp_core::bench::{self, Recorder, RouteState};

#[derive(Default)]
struct Run {
    first: Option<Instant>,
    started: Option<Instant>,
    last: Option<Instant>,
    frames: Recorder,
}

static RUN: OnceLock<Mutex<Run>> = OnceLock::new();

fn run() -> &'static Mutex<Run> {
    RUN.get_or_init(|| Mutex::new(Run::default()))
}

/// A frame reached swap-chain presentation.
pub(crate) fn presented() {
    if !bench::running() {
        return;
    }
    let now = Instant::now();
    let done = {
        let mut run = run().lock().unwrap_or_else(|e| e.into_inner());
        if run.started.is_none() {
            if bench::route().is_some()
                && !matches!(
                    bench::route_state(),
                    RouteState::Running
                        | RouteState::Stopped
                        | RouteState::Failed
                        | RouteState::FailedAfterSetup
                )
            {
                if now.duration_since(*run.first.get_or_insert(now)) < Duration::from_secs(600) {
                    return;
                }
                bench::set_route_state(RouteState::Failed);
            }
            run.started = Some(now);
            tracing::info!(route = ?bench::route(), minutes = bench::minutes(), "benchmark: timed capture started");
        }
        if let Some(last) = run.last.replace(now) {
            run.frames.add(now.duration_since(last).as_secs_f64());
        }
        run.started
            .is_some_and(|s| now.duration_since(s) >= Duration::from_secs(60 * bench::minutes()))
    };
    if done {
        finish();
    }
}

fn finish() -> ! {
    let route = bench::route();
    let state = bench::route_state();
    let run = run().lock().unwrap_or_else(|e| e.into_inner());
    let mut text = String::new();
    if let Some(route) = route {
        text.push_str(&format!("route={}\n", route.name()));
        text.push_str(&format!(
            "route_status={}\n",
            match state {
                RouteState::Running => "ran",
                RouteState::Stopped => "stopped",
                RouteState::FailedAfterSetup => "failed_after_setup",
                _ => "failed",
            }
        ));
        text.push_str(&format!(
            "route_skip={:.0}\n",
            if matches!(state, RouteState::Running | RouteState::Stopped) {
                bench::ROUTE_SKIPPED_SECONDS
            } else {
                0.0
            }
        ));
        if matches!(
            state,
            RouteState::Failed | RouteState::FailedAfterSetup | RouteState::Pending
        ) {
            text.push_str("route_failed=1\n");
        }
    }
    let skip = if route.is_some() && matches!(state, RouteState::Running | RouteState::Stopped) {
        bench::ROUTE_SKIPPED_SECONDS
    } else {
        0.0
    };
    if let Some(s) = run.frames.summary_skipping(skip) {
        text.push_str(&format!("seconds={:.0}\nframes={}\naverage={:.1}\nlow_1pct={:.1}\nlowest={:.1}\nhighest={:.1}\n", s.seconds, s.frames, s.average, s.low_1pct, s.lowest, s.highest));
    }
    drop(run);
    if let Some(dir) = std::env::var_os("VICTORY_BENCH_DIR") {
        let folder = PathBuf::from(dir);
        if let Err(e) = std::fs::write(folder.join("bench_stats.txt"), &text) {
            tracing::warn!(error = %e, "benchmark: figures not written");
        }
    } else {
        println!("{text}");
    }
    tracing::info!("benchmark: done, closing");
    std::process::exit(0);
}
