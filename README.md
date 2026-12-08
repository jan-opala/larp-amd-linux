# LARP-AMD Linux

A Linux-first port of [LARP-AMD](https://github.com/iceboerg00/larp-amd), built
on the memory-sharing and RADV work in
[VIctory-xmem](https://github.com/lobomfz/VIctory-xmem). It runs the Xbox
Series PC title through Wine or Proton, vkd3d-proton, and RADV. This repository
contains source code only; it does not include game files, saves, SDK binaries,
or driver libraries.

This is an experimental community project, not an official release of LARP,
VIctory, AMD, or the game's publisher. It is developed and tested on Linux with
AMD GPUs. Different AMD cards and drivers may need additional fixes.

Development work and the ReVictory-RDNA3 integrations have been brought
together in `main`. The commit history records how the project evolved from
the initial Linux port through the current shared codebase.

## What is included

- LARP-AMD 4.5.1's renderer, game hooks, streaming and memory code, pipeline
  cache, and shader translator.
- LARP's 86 hand-written or rewritten HLSL shader replacements. The source
  shaders and their binding metadata are compiled during the normal build.
- Linux/xmem integration: patched RADV and vkd3d-proton setup, Wine/Proton
  launch scripts, the existing save/data directory, and xmem benchmark support.
- FSR upscaling and frame generation, plus LARP's MVFG implementation. The
  local source does not include DittoSR; `LARP_DITTOSR_PATH` and the `ditto`
  generator name are not implemented here.

The port preserves the original Linux-oriented build and launch environment.
It does not replace it with LARP's Windows launcher. `run.sh` launches the
in-tree `larp.exe`; local data and configuration stay under ignored local paths.

## Quick start

Nix is optional. The project can be built and run on a regular Linux
installation, including CachyOS, without entering a Nix shell. Install the
required host build tools and system dependencies for your distribution
(first see [docs/BUILD.md](docs/BUILD.md)), then use the setup and launch
scripts:

```sh
cp run.conf.larp.example run.conf
# Edit GAME in run.conf before setup or launch.
./setup.sh
./run.sh shaders
./run.sh play
```

The first shader/pipeline preparation can take a while. `./build.sh` rebuilds
the source-only Windows binary. To rebuild an individual dependency, use the
matching setup step, for example `./setup.sh mesa` or `./setup.sh vkd3d`; do not
rebuild unrelated dependencies.

`./run.sh play` uses the existing `local/data` tree by default, so saves are
read from the configured data directory instead of being copied into a second
tree. `local/`, `run.conf`, dependencies, caches, logs, and build artifacts are
excluded from Git.

### Nix users

A pinned Nixpkgs shell is provided as a convenience for users who want the
project's expected build environment:

```sh
nix-shell -I nixpkgs=channel:nixos-unstable
```

Run the same setup, build, and launch commands from inside that shell. Using
Nix is not a requirement; on other distributions, install the equivalent
system dependencies using the package manager and instructions for that
distribution.

## Configuration

Copy `run.conf.larp.example` to `run.conf` and edit the local paths and settings
there. The example selects 1080p output, FSR quality upscaling, 2x FSR frame
generation, and the frame-generation HUD-less and pacing paths. These are
starting values, not universal recommendations. LARP settings use `LARP_*`
variables; the remaining `VICTORY_*` options configure retained xmem hooks and
the benchmark path.

### Wine and Proton CachyOS

`./setup.sh` prepares both the repository Wine runtime and Proton CachyOS. Both
use the same saves path from `LARP_DATA_DIR` in `run.conf`; the example uses
`local/data`. Select a runtime for one launch with:

```sh
LARP_USE_PROTON=0 ./run.sh play  # Wine
LARP_USE_PROTON=1 ./run.sh play  # Proton CachyOS
```

You can set `LARP_USE_PROTON=1` in `run.conf` to make CachyOS Proton the
default. Set it to `0` to explicitly use Wine. With the variable unset, the
existing runtime selection behavior is preserved. See [docs/BUILD.md](docs/BUILD.md)
for setup details.

For example, the xmem benchmark mode remains available:

```sh
./run.sh play VICTORY_BENCH=rt VICTORY_BENCH_MINUTES=3 VICTORY_BENCH_ROUTE=drive
```

This enables ray tracing and closes the game after the timed run. The
experimental `drive` route uses the game's AI and may vary between runs.
`downtown` is intended as the fixed route, though its start terrain did not
load on the original test setup. Omit `VICTORY_BENCH` for normal gameplay.

## Performance work

The performance-related changes in this repository come from the LARP and
ReVictory-RDNA3 code paths, alongside the Linux-specific work needed to
integrate them. The following is a summary of changes recorded in the Git
history; it describes implemented code, not a promise of a particular FPS
increase on every system.

### GPU submission and copy paths

- Reworked copy-range planning with a sort-and-cluster planner, reusable
  thread-local scratch storage, and equivalence tests against the previous
  algorithm.
- Reused submission-planning and refresh-batch storage, including vectors and
  pointer-keyed maps, to reduce repeated allocations and hashing overhead.
- Added a fast path for stable descriptor-heap tables so unchanged command-list
  and heap bindings can reuse the existing table address.
- Avoided submitting host command lists that contain no card work, while
  retaining lists needed for queries, global barriers, and GPU timestamps.
- Limited root-constant uploads to the changed word range instead of rewriting
  the full parameter block on every update.
- Compact joined resource ranges in place and reused the frame interval from
  the next tick.
- Reduced repeated draw-state work, batched barrier tracking, and expanded
  thread-local recording caches.

### GPU memory, resource tracking, and synchronization

- Added fast per-heap bounds checks for buffer objects, reducing unnecessary
  global map locking on common lookups and release paths.
- Replaced broad final-resource range checks with per-class live bounds and
  fast probes, avoiding temporary allocations on common paths.
- Reduced slot-free queue overhead by tracking the already-stamped queue
  prefix, combining queue operations under one lock, and avoiding idle scans.
- Avoided repeated streaming allocator locks when no copy or retired range is
  ready, and allowed concurrent reads of already-requested write-watch ranges.
- Looked up mapped-view aliases in one pass rather than repeatedly locking and
  looking up each block.
- Reused heap-event scratch storage across frame flips and retained command
  allocator and closed-query vector capacity.
- Added commit-headroom-aware cache cleanup and bounded the retained shadow
  snapshot pool to reduce unnecessary memory retention under pressure.

### Pipelines, shaders, and memory allocation

- Retained recently used pipeline keys across runs, warmed those pipelines at
  startup, shared root signatures, hashed borrowed shader bytes, and saved
  pipeline catalogs after batches.
- Integrated AMD shader fixes, including heap-handle index handling and the
  RADV facial-animation shader workaround.
- Switched the Rust global allocator to mimalloc, retaining the diagnostics
  allocation counter wrapper. The commit history records full-catalog shader
  translation measurements showing faster translation in the tested
  configurations; those results are specific to the listed systems and runs.
- Improved DirectStorage staging fairness, reused scratch buffers, and capped
  worker counts based on installed RAM.
- Reused input buffers and avoided temporary vectors in keyboard polling.

These changes target CPU overhead, allocation pressure, lock contention,
resource tracking, and GPU submission overhead. Their impact depends on the
game scene, CPU, GPU, driver, Wine/Proton version, and configuration.

The latest CPU hot-path work also reduces repeated shadow-range lookups,
sampler-heap resolution, descriptor copying, and submission-planning overhead.
Build and focused GPU/loader tests passed for these changes. Valid Downtown
captures stayed near the recent 20.66 FPS five-run mean; the measurements do
not establish an FPS improvement, and the 30 FPS target remains unmet. The
individual changes, valid and failed captures, and next profiling targets are
recorded in [docs/perf-log.md](docs/perf-log.md).

## Benchmark snapshot

A historical three-run comparison was recorded on 2026-12-07 using the
ray-tracing benchmark route. Each session lasted three minutes; after the route
started, it warmed up for 30 seconds and recorded 150 seconds of frame data.
Settings were RT on, frame generation off, FSR Quality (2560x1440 render) with
3840x2160 output, `KEEP_FREE=4096`, and `VICTORY_BENCH_ROUTE=drive`.
Hardware/software: Ryzen 5 7600, Radeon RX 7800 XT on RADV 26.3.1, NixOS
26.05, kernel 7.3.5-cachyos, 30 GB RAM.

| Source revision | Average FPS (three runs; median) | 1% low (three runs; median) |
|---|---:|---:|
| Linux baseline (Larp-amd in xmem enviroment) `20747c70` | 25.1, 25.9, 25.3; **25.3** | 14.7, 16.0, 15.5; **15.5** |
| With performance patches (larp 1.2 + ReVictory) `53bfedf9` | 25.7, 26.1, 25.9; **25.9** | 17.1, 16.6, 16.8; **16.8** |

Compared with the three-run Linux baseline, the ReVictory-integrated revision
recorded +2.4% average FPS and +8.4% on the 1% low. Treat this as a historical,
indicative result, not a guaranteed or independently repeatable performance
claim: the experimental AI-driven route can take different paths. Only runs
with `route_status=ran` are included. These numbers predate some of the later
performance changes listed above and should not be read as a benchmark of every
change in the current repository.

## Frame generation and current validation

The LARP F10 menu or `LARP_FRAME_GENERATOR` selects the generator. FSR makes
one generated picture per title frame (2x); MVFG can generate up to three.
`LARP_FG_PACE_MADE=0` restores the legacy pacing behavior; it is enabled in the
example config. The port logs generated-picture submissions and native
bypasses during play. Those counters confirm what the application submits,
not what a display ultimately scans out.

The documented RX 7800 XT / RADV run created the FSR 3.1.6 frame-generation
context at 1280x720 render size and 1920x1080 output. In ordinary gameplay log
windows, the layer submitted approximately one generated picture for each
title frame. This does not guarantee even display timing or performance on
other hardware; base frame times and presentation cadence still vary by scene.

## Build details

See [docs/BUILD.md](docs/BUILD.md) for the setup steps and dependency versions.
The setup scripts fetch and build runtime dependencies locally; they are not
stored in this repository. Do not run setup or build commands as root.

## AI DISCLOSURE

Project is entirely AI Slop, done purely using OpenAI Codex, i did not read or write one line of code. I just wanted easy way to play the game on my personal PC. Please review the code, expect rough edges, and treat it as
experimental.

## Attribution and license

This repository combines work from the following projects:

- [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) — the Linux
  environment, memory-sharing foundation, and RADV-related integration.
- [LARP-AMD](https://github.com/iceboerg00/larp-amd) — the LARP codebase and
  the base used for this repository.
- LARP — original performance and implementation work incorporated into the
  project.
- ReVictory-RDNA3 — additional performance fixes and optimizations integrated
  into this codebase.

See [UPSTREAMS.md](UPSTREAMS.md) and [UPSTREAM_SYNC.md](UPSTREAM_SYNC.md) for
source provenance, commit references, and adaptation notes. The project is
licensed under GPL-3.0-or-later; see [LICENSE](LICENSE) and
[THIRD-PARTY.md](THIRD-PARTY.md).
