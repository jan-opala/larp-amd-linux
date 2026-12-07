# Upstream synchronization

## Revisions

- Working-tree baseline (LARP-AMD-Linux `main`): `20747c7033c1a0143038f0395a5ba150283abedc`.
- LARP-AMD baseline: `52b27468d8b3126c0d89d449e978b2af69a61d94` (4.5.1, 2026-12-06).
- Original LARP reviewed: `6410ff7e92b16179f995fc42708895a9ccb3909f` (`main`, 2026-12-07).
- AMD/LARP common history: `f20975613ed3574707bf72653392b5b70da2801a`.

The upstream AMD release refs and tags were fetched and reviewed alongside original LARP `main`, its AMD branches and release tags. The integration was performed on `dev`, with per-change commits and original upstream hashes retained in commit subjects or bodies where practical. The AMD source is the comparison baseline; the LARP-AMD-Linux changes over it were treated as Linux/Victory-xmem adaptations and preserved.

## Integrated

- XAsync race and lifetime fixes: `0a9cc063`, `0d5e92c0`, and `87e3ce90` close result/status TOCTOU and use-after-free windows, track queue work, and honor termination waits and delayed callback cancellation.
- GPU resource and synchronization fixes: `09f94395`, `13e71fe8`, `7d92e863`, `555f4531`, `1a285779`, `b217c7ea`, `3b064aeb`, and `ed3d31d0` improve allocator/query reuse, realloc statistics safety, sparse range arithmetic, fence waits, mapped-view lookup, descriptor heap cleanup, and shadow-pool memory bounds.
- Storage, input, and loader fixes: `21c1c03e`, `a9a94f50`, `56e98078`, `ba76d6f5`, `dee0d4fd`, and `a727d701` cover mip destination cleanup, staging fairness and bounded worker counts, input buffer reuse, crash metadata validation, and safe detour writes. DirectStorage staging accounting was adapted to this port's Linux-safe file-read bounce buffers and covered by tests.
- Audio flowgraph diagnostics from `f36f3702`, adapted to the local audio graph representation.
- AMD shader correctness from `1759379086d27a7fd1aa15919cb7beb994adac12` and `c17045ac3c877657240f628177018639455015fc`: prevent merging uniform and non-uniform heap indices while retaining same-kind reuse. Regression tests cover both cases.
- AMD multi-CCD behavior from `46f8f104`: symmetric equal-cache CCDs stay unbound by default; `LARP_CORES=ccd` opts into one sufficiently large CCD. Existing heterogeneous-cache placement remains intact.
- The RT-instance-table sorted cursor optimization (`d30dae38`) was applied from original LARP.
- RADV facial-animation correction from AMD-specific upstream commit `44b6a8dd4f5fefa45e09b46b59cd9b20d0b4fa31`: the `CS_FormulaOperation` replacement keeps the animation graph's first 4096 workspace words in group shared memory, avoiding stale typed-UAV reads between rounds. Its heap layout is compiled for both the normal 1M-slot and optional 2M-slot heaps; the matching replacement variant is selected at runtime.

## Linux and Victory-xmem adaptations

The existing Linux runner, Wine/Proton path, RADV/Vulkan dependencies, Victory-xmem memory and rendering hooks, settings, and launch procedures remain in place. Changes were adapted at source level where the Linux port diverges: local audio flowgraph state, local PlayStation pad types, Linux file-read staging buffers, and shader heap-index representation. No Windows-only or NVIDIA-only runtime dependency was added. `LARP_DSTORAGE_WORKERS` and `LARP_CORES` are documented in `docs/SETTINGS.md`.

## Reviewed but not integrated

- Shader compilation parallelism (`dc8fb7bd`) and several shader lowering changes: the local translator has extensive Victory-specific lowering changes and does not share the upstream architecture; importing the upstream implementation would replace those changes and could not be validated as an isolated improvement.
- Descriptor lock striping (`b6c013df`) and compact memory-copy indexing (`6686d241`): the relevant local descriptor and memory paths have diverged substantially; the upstream patch did not apply as a behavior-preserving change. Heap lifetime cleanup was independently adapted.
- Empty command-list submission fast path (`d9645637`) and presentation fast path (`58079994`): both depend on upstream command-list/host ownership and presentation architecture that differs materially from the local Linux/Victory implementation.
- Agility SDK PE parsing (`f30f2214`): applies to Windows SDK selection and has no corresponding Linux/Wine runtime path here.
- Broader audio/DSP/XMA scratch-buffer reuse (`99dfaf28`): the local audio implementation is substantially different; safely porting it requires audio-output and workload validation beyond the available unit tests.
- Experimental AMD frame-generation pacing/instrumentation changes were reviewed but not substituted for the local FSR/MLFG paths, which have different scheduling and presentation ownership.
- The rest of `44b6a8dd`'s lighting/water replacements and masked FP16 wave-sum lowering were not part of this Jason-face follow-up: the user-reported regression maps directly to `0aa7934094794dbf`, while the additional replacements alter separate rendering paths and require broader image validation. The facial shader's portable and wide descriptor layouts were retained.
- Upstream improvements already present in the AMD baseline, including the descriptor spin limit and FSR frame-generation version selection, were not duplicated.

These exclusions are architectural compatibility decisions, not claims that the upstream changes lack merit. They remain candidates for separate subsystem work with targeted Linux runtime validation.

## Build and tests

- Intended Linux development environment: `nix-shell -I nixpkgs=channel:nixos-unstable`; project build targets the source-only Windows binary used by the Linux Wine launcher.
- Full `./build.sh` release build: passed on `dev` after synchronization.
- HLE library tests: 85 passed, 0 failed, 3 ignored.
- GPU library tests under Wine/RADV on AMD Radeon RX 7800 XT: 19 passed, 0 failed, 2 ignored. AMD Radeon(TM) Graphics was also enumerated by Vulkan.
- Shader library tests: 2 passed, 0 failed.
- Ignored tests require attached PlayStation hardware or a private populated shader cache/timing setup.
- Jason facial-animation follow-up: the full `./build.sh` release build passed in the documented Nix shell; the GPU library tests passed again (19 passed, 0 failed, 2 ignored), and DXC successfully compiled the new shader for both 1M and 2M descriptor heaps. Runtime image validation remains for the user; no benchmark was run for this visual fix.

## Runtime benchmarks and remaining validation

Six valid three-minute ray-tracing-enabled runs were completed on the same machine, with frame generation off, FSR quality at 4K output, `KEEP_FREE=4096`, and `VICTORY_BENCH_ROUTE=drive`. Each route sample records 150 seconds after its 30-second route warm-up. Hardware/software: Ryzen 5 7600, Radeon RX 7800 XT (RADV 26.3.1), NixOS 26.05, kernel 7.3.5-cachyos. The `drive` route is explicitly experimental: its AI may take varying paths, so these results are indicative rather than a fixed-scene performance claim.

| Branch | Average FPS, runs | Median | 1% low, runs | Median |
|---|---:|---:|---:|---:|
| LARP-AMD-Linux baseline (`20747c70`) | 25.1, 25.9, 25.3 | 25.3 | 14.7, 16.0, 15.5 | 15.5 |
| `dev` (source head `1572c47b`) | 25.6, 25.7, 25.3 | 25.6 | 16.3, 16.1, 15.8 | 16.1 |

The observed median difference is +1.2% average FPS and +3.9% 1% low for `dev`. Given the experimental route's path variation and the small sample, this does not establish a repeatable performance gain. `downtown` did not find ground at its start coordinate on this setup. Some `drive` attempts also hit the route's 60-second terrain-load timeout; only runs whose report says `route_status=ran` are included above. Detailed per-run reports are in ignored local paths `local/benchmark/20261207-183828-rt`, `local/benchmark/20261207-184300-rt`, `local/benchmark/20261207-185033-rt`, `local/benchmark/20261207-190256-rt`, `local/benchmark/20261207-190720-rt`, and `local/benchmark/20261207-191405-rt`.

Runtime confidence still depends on repeatable fixed-scene measurements and gameplay checks for image correctness, storage streaming, audio, and frame-generation pacing on this AMD/Linux setup.

## ReVictory-RDNA3 synchronization

- ReVictory source reviewed: `6caee830fa5e2fa686f452375947efe51a81b23a` (`revictory/main`, README identifies its engine base as LARP v1.1.6).
- Integrated candidate: `53bfedf9` on `dev`, based on LARP-AMD-Linux `main` commit `eac6763d`.
- The README's main measured changes were mapped to their actual ReVictory/LARP commits before porting. Pipeline retention and warm-start improvements (`c7325fa0`, LARP `8c4dd45c`/`fa4c25ab`), memory commit headroom and pipeline brake (`c7325fa0`), empty-list submission (`4af9fa6b`, LARP `f4643bdc`), and the follow-up present correctness fix (`7fa3d9b9`) are integrated in `ef91d8fb`, `710ea6af`, `7a7feb50`, and `eadb740a` respectively.
- Related performance and stability adaptations: copy planning, descriptor fast paths, and streaming lock/scratch reductions (`f96cde3c`, `29228866`, `10c22db6`, `a2b7d9a1`); placed-texture CPU read fixes (`a4235ce8`, `ff8461c9`); Wine worker stack and hot-guard configuration (`385b9006`, `b88b9210`); per-present timing diagnostics (`aa1e9ab2`); and audio mixer unlock safety (`53bfedf9`). The LARP-AMD moving main has an equivalent audio fix (`96dac891`), but it was absent from the pinned baseline used by this fork.
- FSR selection was already supported locally. ReVictory's launcher, Windows setup/page-file UI, bundled Windows/NVIDIA runtime, and cheat overlay were excluded from the Linux runtime. Its experiments that worsened frame pacing or lowered performance (skipping draws and background pipeline construction) were not ported. The NVIDIA-oriented no-sparse default was also excluded to preserve AMD behavior.
- Victory-xmem, Wine/Proton, RADV, Linux dependencies, configuration, and build/launch scripts remain the runtime environment. AMD capability behavior stays enabled; no mandatory NVIDIA or Windows-only runtime dependency was introduced.

### ReVictory candidate build and benchmarks

The full `./build.sh` release build passed in the documented Nix shell at `53bfedf9`. Three valid three-minute RT runs were then completed on `dev`; each used the `drive` route, and each report has `route_status=ran`. Settings and hardware were the same as the prior comparison above: RT on, frame generation off, FSR Quality at 2560x1440 render / 3840x2160 output, `KEEP_FREE=4096`; Ryzen 5 7600, Radeon RX 7800 XT, RADV 26.3.1, NixOS 26.05, kernel 7.3.5-cachyos, 30 GB RAM. Each recorded 150 seconds after 30 seconds of route warm-up.

| `dev` run | Average FPS | 1% low | Valid route report |
|---|---:|---:|---|
| `20261207-215443-rt` | 25.7 | 17.1 | `route_status=ran` |
| `20261207-215851-rt` | 26.1 | 16.6 | `route_status=ran` |
| `20261207-220826-rt` | 25.9 | 16.8 | `route_status=ran` |

The median is 25.9 average FPS and 16.8 FPS 1% low, versus the existing `main` baseline medians of 25.3 and 15.5. That is +2.4% and +8.4% in this small sample. The drive route is AI-driven and varies; these results do not prove a repeatable gain or guarantee performance on other systems. Two additional attempts were excluded because the route ground failed to load; the benchmark reports marked them `failed_after_setup`. Reports for the three included runs are in ignored local paths listed above and `local/benchmark/20261207-215443-rt`, `local/benchmark/20261207-215851-rt`, and `local/benchmark/20261207-220826-rt`.

The game's library tests include the new audio unlock regression test, which passed. The broader game library suite still has one unrelated host-font glyph assertion failure (`prompts::font::tests::the_host_font_outlines_every_label_character_within_its_advance`); rerunning with only that test excluded passes the other 60 tests. That test was not disabled or changed. Runtime visual correctness, long-session stability, and repeatability of frame-time improvements still need user gameplay validation on this AMD/Linux setup.

## CPU optimization pass on the accepted ReVictory candidate

- Working branch: `dev`, starting at accepted LARP-AMD-Linux `main` commit
  `29a179c91ff0bb64724c88745c64f177008b6922`; current candidate commit is
  `25309066`.
- Original LARP reviewed: `bf4bcefcaa892c4966ddc4e6b78c6f7585d8bb08`.
- LARP-AMD known source baseline: `52b27468d8b3126c0d89d449e978b2af69a61d94`;
  fetched current AMD `main`: `122dec1d`.
- ReVictory reviewed: `6caee830fa5e2fa686f452375947efe51a81b23a`.

Integrated runtime CPU changes, with source commit references retained in commit
subjects:

- Original LARP `5c43fe66`: bit-exact deduplication of repeated graphics state,
  batched barrier tracking, and larger thread-local recording caches. Kept the
  existing AMD heap/state behavior and made the heap-cleanup tests use this
  fork's `HostHeap` API.
- Original LARP `feb3edc1`: mimalloc as the Rust global allocator, with the
  diagnostics `Counting` wrapper composed around it. This applies to the LARP
  process allocations (including Rust-backed xmem allocation), not the title's
  CRT or driver allocators.
- Original LARP `0db921c3`, `e81f3a05`, `419f724a`, `78e65bc0`, and `0e17413b`:
  lock-free/read-fast paths for GPU resource bounds, finals and private object
  data; less queue rescanning; and reuse of frame intervals.
- Original LARP `3bf768cf` and `fbe7875b`: write only changed root-constant
  spans and compact joined resource ranges in place.
- Original LARP experimental agent change `93df351c`: reuse scratch storage
  for card-range processing. Adapted as `9a4e037c`.
- The benchmark route fix `25309066` removes the 60-second drive-route ground
  wait. It requests collision and tries the ground query once, then starts at
  `z=0` when the game cannot answer. This is test-route behavior, not a game
  runtime optimization.

The shader translator optimization `dc8fb7bd` was reviewed but not ported in
this pass. Its hot-path implementation overlaps extensively with AMD-edited
translator logic (the lowering file has substantial line-level divergence),
and its measured gains are shader-catalog translation time rather than steady
frame CPU time. Replacing the subsystem without per-shader output equivalence
validation would risk AMD shader behavior. Original LARP's untouched-list
submission optimization `d9645637` was also not duplicated: LARP-AMD already
skips empty command lists via `LARP_SKIP_EMPTY_LISTS`, with different barrier
and timestamp handling. Experimental large-scale queue/descriptor lock-free
rewrites were left out because they depend on upstream ownership structures
not present in this fork.

The Linux release build passed before the final route-start-only adjustment.
GPU library tests passed (49 passed, 6 ignored); loader library tests passed
(20 passed). No i7-9700 was available to validate the reported 20 ms CPU frame.

The user stopped the new comparison while the drive route was waiting for
terrain. Two valid accepted-main runs completed (`route_status=ran`):
`20261207-224207-rt` at 25.8 average / 17.1 1% low and
`20261207-224630-rt` at 25.6 / 14.1. The two-run median is 25.7 / 15.6.
These are only partial baseline data; no CPU-candidate benchmarks were
completed, so there is no measured candidate gain or stability result. The
three-run-per-branch comparison remains incomplete. The route no longer blocks
on terrain in the latest `dev` commit, but this fix has not been runtime-tested.
The candidate remains on `dev` and is not merged into `main` for review.
