# LARP-AMD Linux

A Linux-first port of [LARP-AMD](https://github.com/iceboerg00/larp-amd) built
on the memory-sharing and RADV work in
[VIctory-xmem](https://github.com/lobomfz/VIctory-xmem). It runs the Xbox
Series PC title through Wine or Proton, vkd3d-proton, and RADV. This repository
contains source code only; it does not include game files, saves, SDK binaries,
or driver libraries.

This is an experimental community port, not an official release of LARP,
VIctory, AMD, or the game's publisher. It is developed and exercised on Linux
with AMD GPUs. Different AMD cards and drivers may need additional fixes.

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

Use the pinned Nixpkgs channel for the build environment:

```sh
nix-shell -I nixpkgs=channel:nixos-unstable
```

In that shell, make a local config from the example, set `GAME` to your own
game directory, prepare dependencies, build, and launch:

```sh
cp run.conf.larp.example run.conf
# Edit GAME in run.conf before setup or launch.
./setup.sh
./run.sh shaders
./run.sh play
```

The first shader/pipeline preparation can take a while. Keep the Nix shell open
for setup, builds, and gameplay. `./build.sh` rebuilds the source-only Windows
binary. To rebuild an individual dependency, use the matching setup step, for
example `./setup.sh mesa` or `./setup.sh vkd3d`; do not rebuild unrelated
dependencies.

`./run.sh play` uses the existing `local/data` tree by default, so saves are
read from the configured data directory instead of being copied into a second
tree. `local/`, `run.conf`, dependencies, caches, logs, and build artifacts are
excluded from Git.

## Configuration

Copy `run.conf.larp.example` to `run.conf` and edit the local paths and settings
there. The example selects 1080p output, FSR quality upscaling, 2x FSR frame
generation, and the frame-generation HUD-less and pacing paths. These are
starting values, not universal recommendations. LARP settings use `LARP_*`
variables; the remaining `VICTORY_*` options configure retained xmem hooks and
the benchmark path.

For example, the xmem benchmark mode remains available:

```sh
./run.sh play VICTORY_BENCH=rt VICTORY_BENCH_MINUTES=3 VICTORY_BENCH_ROUTE=drive
```

This enables ray tracing and closes the game after the timed run. The
experimental `drive` route uses the game's AI and may vary between runs;
`downtown` is intended as the fixed route, though its start terrain did not
load on the current test setup.
Omit `VICTORY_BENCH` for normal gameplay.

### Benchmark snapshot

Three valid runs per source revision were recorded on 2026-12-07 using the
ray-tracing benchmark route. Each session lasts three minutes; after the route
starts, it warms up for 30 seconds and records 150 seconds of frame data.
Settings were RT on, frame generation off, FSR Quality (2560x1440 render) with
3840x2160 output, `KEEP_FREE=4096`, and `VICTORY_BENCH_ROUTE=drive`.
Hardware/software: Ryzen 5 7600, Radeon RX 7800 XT on RADV 26.3.1, NixOS
26.05, kernel 7.3.5-cachyos, 30 GB RAM.

| Source | Average FPS (three runs; median) | 1% low (three runs; median) |
|---|---:|---:|
| Linux baseline `20747c70` | 25.1, 25.9, 25.3; **25.3** | 14.7, 16.0, 15.5; **15.5** |
| earlier synchronized `dev` `1572c47b` | 25.6, 25.7, 25.3; **25.6** | 16.3, 16.1, 15.8; **16.1** |
| ReVictory-integrated `dev` `53bfedf9` | 25.7, 26.1, 25.9; **25.9** | 17.1, 16.6, 16.8; **16.8** |

Compared with the three-run Linux baseline, the latest `dev` median is +2.4%
average FPS and +8.4% on the 1% low. This is an indicative result, not a
repeatable performance claim: the experimental AI-driven route can take
different paths. Only runs with `route_status=ran` are included. The earlier
partial-sync benchmark is retained for context; it is not the latest candidate
measurement. No FPS improvement is claimed beyond these measurements.

## Frame generation and current validation

The LARP F10 menu or `LARP_FRAME_GENERATOR` selects the generator. FSR makes
one generated picture per title frame (2x); MVFG can generate up to three.
`LARP_FG_PACE_MADE=0` restores the legacy pacing behavior; it is enabled in the
example config. The port logs generated-picture submissions and native
bypasses during play. Those counters confirm what the application submits,
not what a display ultimately scans out.

The current RX 7800 XT / RADV run created the FSR 3.1.6 frame-generation
context at 1280x720 render size and 1920x1080 output. In ordinary gameplay log
windows, the layer submitted approximately one generated picture for each
title frame. This does not guarantee even display timing or performance on
other hardware; base frame times and presentation cadence still vary by scene.

## Build details

See [docs/BUILD.md](docs/BUILD.md) for the setup steps and dependency versions.
The setup scripts fetch and build runtime dependencies locally; they are not
stored in this repository. Do not run setup or build commands as root.

## Attribution and license

This snapshot incorporates source from LARP-AMD 4.5.1
([upstream repository](https://github.com/iceboerg00/larp-amd), commit
`52b27468d8b3126c0d89d449e978b2af69a61d94`) and VIctory-xmem. See
[UPSTREAMS.md](UPSTREAMS.md) for provenance and adaptation notes. The project
is licensed under GPL-3.0-or-later; see [LICENSE](LICENSE) and
[THIRD-PARTY.md](THIRD-PARTY.md).

## CPU optimization candidate for review

The current `dev` candidate starts from accepted LARP-AMD-Linux `main`
`29a179c91ff0bb64724c88745c64f177008b6922`. It ports CPU-side upstream work
from original LARP `bf4bcefc` and selected commits from the ReVictory history
recorded in [UPSTREAM_SYNC.md](UPSTREAM_SYNC.md). The changes reduce repeated
graphics-state calls, batch resource-barrier tracking, enlarge thread-local
recording caches, reuse frame and heap-event scratch storage, avoid redundant
root-constant writes, and compact joined resource ranges in place. The Rust
global allocator now uses mimalloc, including the diagnostics allocation
counter wrapper. Victory-xmem, Linux/Wine/RADV behavior and AMD shader
workarounds remain enabled.

Validation on this workstation: `./build.sh` completed in the documented Nix
shell; GPU library tests passed (49 passed, 6 ignored), and loader library
tests passed (20 passed). No i7-9700 system was available, so the specific
20 ms CPU-frame case has not been measured here.

The benchmark comparison was stopped at the user's request after the drive
route stalled during terrain streaming. Two valid three-minute RT runs on
accepted `main` completed before the stop. Each report says `route_status=ran`
and records 150 seconds after 30 seconds of route warm-up. Settings and
hardware match the snapshot above.

| Accepted `main` run | Average FPS | 1% low | Route status |
|---|---:|---:|---|
| `20261207-224207-rt` | 25.8 | 17.1 | ran |
| `20261207-224630-rt` | 25.6 | 14.1 | ran |

Two-run median: 25.7 average FPS and 15.6 FPS 1% low. These samples are only
a partial baseline; there are no benchmark measurements for the CPU candidate,
so this does not establish a performance change. The drive route's ground
wait has since been removed on `dev`: it now makes one ground-height query and
falls back to `z=0` instead of blocking for up to 60 seconds. This route fix
has not yet been rebenchmarked. The candidate is left on `dev` for review and
has not been merged into `main`.
