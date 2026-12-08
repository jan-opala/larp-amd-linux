# Performance log

### 2026-12-08 — return directly for a single placed table (reverted)

- **Evidence/change tried:** diagnostics attributed roughly 94–130 ms per frame across recording threads to 11,700–18,800 descriptor-table-list binds. For the simple case with one already-placed table and no stage-owned list words, bypass the remaining placement and copying bookkeeping. The normal path remained enabled in diagnostics builds and for all other cases.
- **Build/test:** candidate `JOBS=6 ./build.sh` passed. After reverting, `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored), the final `JOBS=6 ./build.sh` passed, and `git diff --check` passed.
- **Benchmark:** two valid fixed-settings two-minute Downtown captures under system Wine 11.23 averaged **23.7 FPS each** over 90 measured seconds (1% lows 14.7 and 14.3). This matches the preceding 23.7 FPS capture and the recent 23.4–23.7 FPS range; no gain is established. Both report zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-single-list-fast-{a,b}/bench_stats.txt`; logs: `local/run/20261208-downtown-single-list-fast-{a,b}.log`.
- **Verdict:** reverted; the fast path did not improve the benchmark. The 30 FPS target remains unmet.

### 2026-12-08 — cache ready host-pipeline pointers (reverted)

- **Change:** tried publishing an atomic pointer to each retained host pipeline so warm draws could skip the frame and first-use checks in `make::ready`. The pointer stayed owned by the pipeline's `OnceLock`.
- **Build/test:** `JOBS=6 ./build.sh` passed; `git diff --check` passed.
- **Benchmark:** two valid fixed-settings two-minute Downtown captures under system Wine 11.23 averaged **23.7 and 23.6 FPS** over 90 measured seconds (1% lows 16.1 and 14.6). This matches the preceding sampler-slot result (23.4) and view-table result (23.6, twice); no gain is established. Artifacts: `local/benchmark/20261208-downtown-pipeline-cache-{a,b}/bench_stats.txt`; logs: `local/run/20261208-downtown-pipeline-cache-{a,b}.log`.
- **Verdict:** reverted the pointer cache because its extra atomic state and unsafe dereference did not yield a measurable FPS gain.

### 2026-12-08 — reduce RT and sampler descriptor CPU work

- **Change:** prebuild sizing now patches the existing geometry descriptors with stand-in addresses and restores them afterward, avoiding a full geometry-vector clone for every build. Rehydrate destination tuples retain per-thread capacity, and geometry copy ranges are appended directly into the retained per-thread range vector instead of per-job temporary vectors. Sampler descriptors now skip the general readable-resource lookup path, which cannot apply to them because samplers have no backing memory.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** fixed 1920×1080/FSR scale 0.667/LOD 0.5/RT-on/FG-off, system Wine 11.23. The first three-minute invocation reached timed capture too late and produced no stats. The retry failed after setup and is invalid. With both optimizations built, a one-minute capture produced 20.9 FPS over 30 measured seconds; a two-minute capture completed with `route_status=ran` and averaged **22.6 FPS over 90 measured seconds** (1% low 14.3, lowest 17.9). Recent baseline is 20.66 FPS, but the duration differs, and the 30-second sample was 20.9 FPS, so attribution and repeatability remain unproven. Valid log/stats: `local/run/20261208-downtown-sampler-b.log`, `local/benchmark/20261208-downtown-sampler-b/bench_stats.txt`; short sample: `local/run/20261208-downtown-sampler-a.log`, `local/benchmark/20261208-downtown-sampler-a/bench_stats.txt`.
- **Verdict:** retain provisionally; the longer sample is above the recent baseline, but more same-duration runs are needed to separate improvement from route variance.

### 2026-12-08 — reuse the resolved heap for sampler table entries

- **Evidence/change:** sampler table handling already knows the table's heap, but each used entry was repeatedly scanning the draw state's bound heaps in `heap_of`; the generic path also resolved host/index information again. Reuse the known heap and computed host slot for in-bounds sampler entries, retaining the generic path for out-of-heap entries.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** fixed 1920×1080/FSR scale 0.667/LOD 0.5/RT-on/FG-off, system Wine 11.23, unchanged Downtown route. Two valid two-minute captures completed with `route_status=ran`: **23.4 and 23.1 FPS over 90 measured seconds each** (1% lows 15.6 in both; lows 18.2 and 19.0), mean **23.25 FPS**. The immediately preceding 90-second sample was 22.6 FPS. This small, repeatable difference remains vulnerable to route variation, but it supports retaining the lookup reduction provisionally. Artifacts/logs: `local/benchmark/20261208-downtown-sampler-heap-{a,b}/bench_stats.txt`, `local/run/20261208-downtown-sampler-heap-{a,b}.log`.
- **Verdict:** retain provisionally; repeatable samples are modestly above the prior same-duration run. Dense-scene target remains unmet.

### 2026-12-08 — reuse known sampler heap bounds in view-table binds

- **Change:** when a view-table binding belongs to the separate sampler heap, resolve that heap once per table. Check each used entry against its host count directly and reuse its host/index, skipping `past_host`'s per-entry heap scan. Entries outside that heap keep the generic lookup.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** fixed 1920×1080/FSR scale 0.667/LOD 0.5/RT-on/FG-off, system Wine 11.23. Two valid two-minute Downtown captures completed with `route_status=ran`: **23.6 FPS in both**, 90 measured seconds each (1% lows 15.6 and 16.2; lowest 18.8 and 18.3). This matches the prior heap-lookup candidate mean (23.25 FPS) within route variation.
- **Verdict:** retain as behavior-preserving lookup reduction; no incremental frame-rate gain established. Dense-scene target remains unmet. Artifacts/logs: `local/benchmark/20261208-downtown-sampler-heap-fastpath-{a,b}/bench_stats.txt`, `local/run/20261208-downtown-sampler-heap-fastpath-{a,b}.log`.

### 2026-12-08 — select the sampler heap directly

- **Change:** sampler table paths now check the sampler heap from the fixed sampler slot in `State::heaps` rather than calling `heap_of`, which scans both bound heaps. `set_heaps` fills the two slots by heap kind; generic lookup remains for out-of-heap entries.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** fixed 1920×1080/FSR scale 0.667/LOD 0.5/RT-on/FG-off, system Wine 11.23. One valid two-minute Downtown capture completed with `route_status=ran`: **23.4 FPS over 90 measured seconds** (1% low 15.3, lowest 18.2). This is within variation of the prior two-run 23.6 FPS mean; no frame-rate gain is established. Artifact/log: `local/benchmark/20261208-downtown-sampler-slot-a/bench_stats.txt`, `local/run/20261208-downtown-sampler-slot-a.log`.
- **Verdict:** retain the simple direct lookup provisionally; the dense-scene target remains unmet.

### 2026-12-08 — sort and merge adjacent copy commands (reverted)

- **Change:** sorted copies within each conflict-free copy run and merged commands with matching source/destination resources and contiguous ranges.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (57 passed, 6 ignored).
- **Benchmark:** two valid one-minute Downtown captures under system Wine 11.23, RT on, FG off, 1920×1080/FSR scale 0.667: 21.4 and 20.6 FPS (mean 21.0), against recent 20.66 FPS baseline. CPU preparation ranges overlapped baseline.
- **Verdict:** no measurable improvement; reverted. Runs: `local/benchmark/20261208-downtown-copy-run-coalesce-a/` and `...-b/`; logs under `local/run/20261208-downtown-copy-run-coalesce-*.log`.

[Back to README](../README.md)

Record every performance change here so runs stay comparable and failed ideas
are not retried. One entry per change; keep the numbers, not just the verdict.

## Protocol

1. Fix the environment: same Mesa, kernel, Wine, vkd3d-proton, GPU, GPU power
   profile, output size, preset, RT/FG state and save.
2. Warm up 60-120 s so paging and caches settle, then measure.
3. Do one cold-cache run for compile stutter, discard it, and use warm runs for
   steady-state numbers.
4. Repeat at least 5 runs per config; report mean, standard deviation and range.
5. Change one thing at a time and alternate A/B runs to control for thermals.
6. On any RT change, capture reference screenshots and diff against the baseline
   (FSR and frame generation off) before calling it a win.

## Entry template

```
Date/commit:
Hardware: GPU, CPU, RAM, kernel, Mesa, Wine, vkd3d-proton
Scene / profile / resolution / preset:
Env flags:
Runs: N, cache state
fps mean +- sd | p95 | p99 | 1% low | frames >100ms
GPU busy | VRAM | GTT | AS memory | thrash count | fallback shaders
Image diff vs baseline: pass/fail (link to captures)
Notes / verdict:
```

## Where the numbers come from

- `tools/session-fps.sh [log] [min-draws]` summarizes in-world `stats: frame`
  samples (average, median, min, max, preparation and copy time).
- `tools/bench-comprehensive.sh` runs the preset configs in one pass.
- The residency log gives the last paging pass duration and the count of pages
  demoted after a CPU access within two seconds of promotion; treat that second
  number as the thrash metric.
- `VICTORY_RT_STAMPS=1` and `VICTORY_PAGE_SAMPLE=1` (diagnostics build) add
  dispatch timings and BVH page samples; see [Diagnostics](DIAGNOSTICS.md).

## Log

<!-- Append newest entries at the top. -->

### 2026-12-08 — skip repeated shadow lookup for unchanged indexed views

- **Evidence:** existing diagnostics show 6,000–9,600 changed indexed buffer views resolved per frame; the heap pass costs 21–34 ms in the diagnostics build. Most slots are title-written, while copy-change and release events are much rarer.
- **Change:** keep title-written slots separate from copy-change/release slots. In release builds, after mirroring a written slot, reuse its prior pick when its resolved `View` and table entry are unchanged. Any relevant watched-memory change, release, or full pass still uses the full shadow lookup path. Diagnostics builds keep the original lookup path.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** two valid one-minute system-Wine Downtown captures at 1920×1080/FSR scale 0.667, RT on, FG off measured 20.4 FPS (614 frames, 13.6 1% low) and 21.4 FPS (643 frames, 14.8 1% low), mean **20.9 FPS**. This is near the five-run 20.66 FPS baseline and does not establish an FPS improvement. Dense preparation remained within the recent 10–16 ms range. Captures: `local/benchmark/20261208-downtown-indexed-view-fastpath-a/` and `...-b/`; logs under `local/run/20261208-downtown-indexed-view-fastpath-*.log`.
- **Verdict:** retain the guarded reduction in repeated shadow-range lookups as a targeted hot-path optimization; no frame-rate gain is established and the 30 FPS target remains unmet.


### 2026-12-08 — reuse indexed heap-pass slot storage

- **Change:** the indexed buffer-view heap pass now drains changed slots and appends full-pass slots into a retained per-heap vector. This removes temporary slot-vector allocations when resolving the slots that changed or when a full recheck is needed; lookup and refresh decisions are unchanged.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** two valid one-minute system-Wine Downtown captures at 1920×1080/FSR scale 0.667, RT on, FG off measured 21.1 FPS (634 frames, 15.0 1% low) and 20.4 FPS (613 frames, 13.5 1% low), mean **20.75 FPS**, effectively the nearby five-run 20.66 FPS mean. Dense-frame CPU preparation overlapped recent runs; no FPS or preparation-time gain is established. Captures: `local/benchmark/20261208-downtown-heap-slot-scratch-a/` and `...-b/`; logs under `local/run/20261208-downtown-heap-slot-scratch-*.log`.
- **Verdict:** retain the allocation reuse as a narrow hot-path reduction without claiming a frame-rate improvement. The 30 FPS dense-scene target remains unmet.


### 2026-12-08 — cache repeated read-only texture uses (reverted)

- **Change tried:** a per-thread cache skipped the `HostList::named` mutex for repeated read-only texture uses while the exact host copy and list generation stayed unchanged. Writes and list reset invalidated cached entries; diagnostics builds kept the original path.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored). `git diff --check` passed.
- **Benchmark:** two valid one-minute system-Wine Downtown captures at 1920×1080/FSR scale 0.667, RT on, FG off measured 20.7 FPS (622 frames, 13.9 1% low) and 21.1 FPS (633 frames, 14.0 1% low), mean **20.9 FPS**. This is near the five-run 20.66 FPS baseline and does not establish a win. Dense-frame CPU preparation overlapped prior captures and reached 13.8–15.9 ms in the heavier samples. Captures: `local/benchmark/20261208-downtown-texture-use-cache-a/` and `...-b/`; logs under `local/run/20261208-downtown-texture-use-cache-*.log`.
- **Verdict:** reverted the cache; it added per-thread lookup and invalidation work without a consistent reduction in reported preparation time or FPS improvement. Rebuilt after reverting so the release binary matches retained source.


### 2026-12-08 — reuse unchanged staged descriptor lists

- **Evidence:** the standing-table return in `State::stand` avoided rebuilding entries, but `stage_lists` still reconstructed per-bind placement metadata and ran its scratch-chunk placement pass. Existing dense-route diagnostics count about 19,000 stage binds and 118–148 ms/frame summed across recording threads.
- **Change:** when a table stands with unchanged invalidation counts, reuse its already placed list directly. Keep the prior path for shaders that need per-slot views, half-precision twins, or null padding beyond the cached table. This avoids assembling and copying the cached table words for the common unchanged case.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `PROFILE=diag JOBS=6 ./build.sh` passed; `git diff --check` passed. Release candidate SHA-256: `29b94f68eb5e770516655c15b757bbca28ed995cf90455f4fbd9bb502989290e`.
- **Benchmark:** two valid one-minute system-Wine Downtown captures with the fixed 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off settings measured 21.3 FPS (639 frames, 14.6 1% low) and 20.7 FPS (623 frames, 13.4 1% low), mean **21.0 FPS**, versus the nearby five-run 20.66 FPS mean. No FPS gain is established. Dense release samples ranged 7.5–13.7 ms preparing. Captures: `local/benchmark/20261208-downtown-standing-stage-fastpath-a/` and `...-b/`.
- **CPU attribution:** the diagnostics run reached Downtown but exceeded the 175 s cap before writing benchmark stats; its FPS is excluded. It recorded roughly 94–140 ms/frame for staged table binds at 11,700–19,100 binds/frame. Compared with the prior diagnostics run's roughly 119–142 ms at 18,600–20,000 binds/frame, the per-bind cost is directionally lower, but route draw counts and instrumentation load differ. Keep this as a targeted CPU-work reduction candidate, without claiming a measured FPS win. Diagnostics artifact: `local/run/20261208-downtown-standing-stage-fastpath-diag.log`.

### 2026-12-08 — five subrender workers (runtime tuning, unchanged)

- **Question:** on the current eight-logical-CPU runtime, could reserving more CPU for the title main thread by reducing the subrender pool from eight workers improve the frame critical path? A request for four workers is outside the runtime's supported range and falls back to five.
- **Benchmark:** two valid one-minute Downtown captures at `LARP_SUBRENDER_WORKERS=5`, with the same system Wine and RT-on 1080p/FSR Quality/LOD 0.5/FG-off settings, measured 18.2 FPS (546 frames, 12.0 FPS 1% low) and 18.3 FPS (549 frames, 12.6 FPS 1% low), mean **18.25 FPS**. Both reported `route_status=ran` and zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-workers-4-a/` (runtime fell back to 5) and `...workers-5-b/`; logs are in `local/run/`.
- **Comparison/verdict:** the adjacent retained-default-source run measured 18.6 FPS, so five workers did not improve the current performance plateau. Keep the runtime default unchanged; this is also consistent with the earlier six-worker result being effectively flat against eight workers. No source change was made.

### 2026-12-08 — skip the temporary range vector in copy planning (reverted)

- **Hypothesis/change tried:** `Host::copy_send` made a temporary `(destination, offset, length)` vector before `copy_runs_core` built its indexed working set; the fed heap's copies also share one destination, allowing an offset-only sort. Tried reading tuples directly from `CopyUp` and using that sort when all destinations match.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored). The candidate was reverted after benchmarking.
- **Benchmark:** two valid candidate Downtown captures measured 18.2 FPS (547 frames, 11.9 FPS 1% low) and 18.6 FPS (559 frames, 11.8 FPS 1% low). The retained-source follow-up also measured 18.6 FPS (558 frames, 12.8 FPS 1% low), all with `route_status=ran` and zero dropped draws. Artifacts and LARP frame logs: `local/benchmark/20261208-downtown-copy-runs-single-dest-a/`, `...-b/`, `...-restored/`; matching logs are in `local/run/`.
- **Verdict:** no candidate gain established, and the retained-source result confirms the current captures are below the earlier 20.66 FPS baseline regardless of this change. Reverted; keep the restored implementation. Dense preparation reached 13–16 ms on both candidate and restored captures, so continue seeking a CPU path with clearer attribution.

### 2026-12-08 — coalesce contiguous fed-heap upload copies (reverted)

- **Evidence:** existing internal diagnostics attributed 28.4 ms/frame on the submitting thread to the fed-heap copy phase, with about 11,000–12,500 queued copies/frame across roughly 8–9 sends. Tried combining consecutive copies only when source and destination resource ranges were both contiguous, preserving submission order and leaving all other copies to the existing overlap planner.
- **Build:** `JOBS=6 ./build.sh` passed for the candidate. The `larp-gpu` suite was not rerun for this experiment.
- **Benchmark:** two valid built-in Downtown captures on system Wine at the fixed 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off settings measured 20.8 FPS (625 frames, 14.1 FPS 1% low) and 20.6 FPS (617 frames, 13.7 FPS 1% low), mean **20.7 FPS**. Both reported `route_status=ran` and zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-feed-coalesce-a/` and `...-b/`; second-run LARP frame samples are in `local/run/20261208-downtown-feed-coalesce-b.log`.
- **Verdict:** no FPS or CPU-preparation gain established over the nearby 20.66 FPS baseline, so reverted. An instrumentation-only `LARP_CARD_TIMES` attempt exposed copy-range clustering but did not produce a valid benchmark capture; its FPS is excluded.

### 2026-12-08 — use table read bitset for byte-view membership (reverted)

- **Hypothesis/change tried:** repeated byte-addressed view selection in `stage_lists` checks whether an entry is named with a slice lookup and may then binary-search dynamic picks. Switched named membership to the existing plan bitset and added a no-picks branch.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored).
- **Benchmark:** one valid one-minute built-in Downtown capture on system Wine at the fixed 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off settings measured **20.6 FPS** (617 frames, 14.0 FPS 1% low), `route_status=ran`, zero dropped draws. Dense frame CPU preparation ranged roughly 7–14 ms. Artifact: `local/benchmark/20261208-downtown-readset-bitmask-a/`.
- **Verdict:** no gain established against the nearby five-run 20.66 FPS baseline, so reverted. This membership check is not worth additional state or complexity on current evidence.

### 2026-12-08 — combine buffer-view range and extent lookup (reverted)

- **Hypothesis/change tried:** `buffer_copy_watched` separately resolved a buffer view's read range and whole-buffer extent, repeating resource lookup and placed-view calculations. Tried calculating both together in one pass.
- **Build:** `JOBS=6 ./build.sh` passed. The candidate was reverted after measurement.
- **Benchmark:** one valid one-minute built-in Downtown capture on system Wine at the fixed 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off settings measured **20.7 FPS** (620 frames, 14.3 FPS 1% low), with `route_status=ran` and zero dropped draws. Dense frame CPU preparation ranged roughly 7–16 ms. Artifact: `local/benchmark/20261208-downtown-buffer-range-fused-a/`.
- **Verdict:** no gain established against the nearby five-run 20.66 FPS baseline; reverted. Continue targeting measured runtime CPU work.

### 2026-12-08 — size-indexed streamed-piece free extents (reverted)

- **Change tried:** added a size-ordered index alongside the start-ordered free extents so `pieces::room` could select the smallest fitting extent without scanning holes. Split/coalesce behavior received three focused invariant tests.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (59 passed, 6 ignored). After benchmarking, the candidate was reverted because it showed no gain.
- **Benchmark:** two valid one-minute system-Wine Downtown captures at 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off: 20.6 FPS (618 frames, 13.8 FPS 1% low) and 20.8 FPS (625 frames, 14.4 FPS 1% low), mean 20.7 FPS. Both reported `route_status=ran` and zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-extents-bestfit-a/` and `...-b/`.
- **Verdict:** reverted; the two-run mean matches the previous five-run mean of 20.66 FPS. The extra index maintenance is not justified by measured performance. `git diff --check` passes after revert.

### 2026-12-08 — return early for unchanged standing descriptor lists

- **Evidence:** existing internal diagnostics report about 16,000 standing-list binds per frame with no owed entry work. The previous path still derived the title heap's entry range and table addresses before reaching its no-work return.
- **Change:** when list identity, recording part, live serial, heap, writes, all invalidation counts, and owed-entry count match, clear the same temporary `found` bits, update the same tablefill counters, and return before deriving table entry addresses. No descriptor values, synchronization, or resource lifetimes change.
- **Build:** `JOBS=6 ./build.sh` passed; `git diff --check` passed.
- **Benchmark:** two valid one-minute Downtown captures on system Wine with fixed 1920×1080/FSR Quality/LOD 0.5/RT-on/FG-off settings: 21.1 FPS (635 frames, 14.0 1% low) and 20.3 FPS (611 frames, 14.1 1% low), mean **20.7 FPS**. Both reported `route_status=ran` and zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-stand-fastpath/` and `local/benchmark/20261208-downtown-stand-fastpath-repeat/`.
- **Verdict:** retain as a bounded CPU-work reduction; the FPS pair matches the nearby 20.7 FPS table-bind pair and does not establish a frame-rate gain. Target remains unmet.

### 2026-12-08 — sparse owed-entry word index (reverted)

- **Hypothesis:** skip scanning empty 64-entry words in a table's owed-entry bitmap when intersecting the stage's read bits.
- **Change tried:** tracked the nonempty bitmap word indexes when owed bits were rebuilt, then intersected only those words at a bind.
- **Evidence and result:** the existing diagnostics show roughly 112,000 entries across 14,600 transient table lists per frame, about 7.6 entries per list, so most tables use only one bitmap word. Two valid Downtown captures on the candidate measured 20.8 FPS (626 frames, 13.4 1% low) and 20.7 FPS (623 frames, 14.0 1% low), mean **20.75 FPS**, with zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-sparse-owing/` and `local/benchmark/20261208-downtown-sparse-owing-repeat/`.
- **Verdict:** reverted; the extra bitmap index adds writes and storage to the common one-word case and did not improve FPS over the standing-list fast path. Keep the early return only. Target remains unmet.

### 2026-12-08 — enlarge the recent held-copy fast path (reverted)

- **Evidence:** existing internal diagnostics attributed 51,378 readable-memory asks per frame across draw recording. `HostList::hold_copy` avoids the deferred-state mutex only when the shadow copy hashes to its last-used one of eight atomic recent-copy slots; other repeated copies fall back to the per-list map.
- **Change tried:** expanded the per-list atomic recent-copy table from 8 to 256 entries. The deferred map remained authoritative on misses, so this affected only the hit rate and per-list memory footprint.
- **Build:** `JOBS=6 ./build.sh` passed. A first launch omitted the repository's D3D12 Wine overrides and failed device creation; it was discarded. With the normal D3D12 overrides, both captures confirmed 1920×1080, FSR Quality (0.667), LOD 0.5, RT on, FG off, and `route_status=ran`.
- **Benchmark:** two valid one-minute Downtown captures (30 s route warm-up excluded): 20.5 FPS (617 frames, 12.3 1% low) and 20.2 FPS (607 frames, 13.5 1% low), mean **20.35 FPS**. Both had zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-held-cache-256/` and `local/benchmark/20261208-downtown-held-cache-256-repeat/`.
- **Verdict:** reverted; the pair did not improve on the nearby 20.7 FPS table-bind candidate. The existing diagnostics count asks but do not distinguish recent-cache hits from map misses, so this proposed contention reduction was not supported by measured hit-rate data. Target remains unmet.

### 2026-12-08 — six recording workers (runtime tuning, unchanged)

- **Question:** the host exposes eight CPUs while the title and layer record with eight workers. Could six workers leave more CPU time for the title's main thread and reduce scheduling contention?
- **Benchmark:** same system Wine and fixed Downtown route/settings, with `LARP_SUBRENDER_WORKERS=6`: 20.5 FPS (616 frames, 13.6 1% low), `route_status=ran`, zero dropped draws. Dense frame samples were 19–28 FPS at 6,700–9,900 draws/frame, with 7.5–12.9 ms preparation. Artifact: `local/benchmark/20261208-downtown-workers-6/`.
- **Comparison:** the nearby default-eight-worker pair averaged 20.35 FPS (20.5 and 20.2), with no measurable preparation reduction. One six-worker run does not support a worker-count change; leave the runtime default unchanged and continue on the serialized submission and draw-recording paths.
- **Proton check:** two Experimental launch attempts produced no `bench_stats.txt` in `local/benchmark/20261208-downtown-proton-exp-workers8/`; one exited during prefix initialization, and the other did not complete a route-valid capture. No FPS is attributed to Proton.

### 2026-12-08 — streamed-piece upload lock fusion (reverted)

- **Evidence:** existing diagnostics report about 445 streamed pieces made per frame and 14.7 ms of piece-creation work summed across worker threads. Each upload previously took the global piece-state lock to reserve pending upload bytes, then again to cut its upload buffer.
- **Change tried:** combined the byte-capacity wait/reservation and first upload-buffer cut under one lock acquisition, still releasing the lock for any upload-buffer creation. The upload byte bound, one-second wait, failure accounting, and copy ordering were preserved.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored). Tested release binary SHA-256: `4d24f135742c4a7abb286a2280f5380c282995953786cf1f913c284b6f00114a`. After reverting, `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed again; the current release binary SHA-256 is `f7f64e3e069c362a65be1f8157607b2eced3e6147036965d6ae590441786f7af`.
- **Benchmark:** two valid 60-second built-in Downtown captures on system Wine, with 30 seconds excluded by the existing route warm-up: 20.2 FPS (608 frames, 13.7 1% low) and 20.3 FPS (609 frames, 14.0 1% low), mean **20.25 FPS**. Both reported `route_status=ran` and zero dropped draws. The nearby table-bind candidate pair averaged 20.7 FPS, so this change showed no gain and ran lower. Artifacts: `local/benchmark/20261208-downtown-piece-upload-lock-system-wine/` and `local/benchmark/20261208-downtown-piece-upload-lock-system-wine-repeat/`, with matching logs in `local/run/`.
- **Runtime note:** a Proton Experimental run was excluded: the route reported `stopped` after its 60-second ground wait, and the invocation cap ended before a full timed capture. It did confirm 1080p/FSR Quality/LOD 0.5/RT-on/FG-off, but has no valid FPS result. Artifact/log: `local/benchmark/20261208-downtown-piece-upload-lock-opt/` and `local/run/20261208-downtown-piece-upload-lock-opt.log`.
- **Verdict:** reverted the lock fusion because its repeated FPS results did not beat the current candidate. The earlier overlap-scan optimization remains. Continue on another measured CPU path.

### 2026-12-08 — reduce repeated draw table binding work

- **Evidence:** dense Downtown diagnostics reported roughly 19,000 descriptor-table binds per frame, totaling 118–148 ms across recording threads. Most table selections had no descriptor work left, but per-bind selection lists still used a full sort and duplicate pass; descriptor heap changes also built a temporary `Vec`.
- **Change:** keep small dynamic indexed selections sorted and unique by binary insertion; build the at-most-two bound descriptor heaps in a fixed stack array. Root-table ordering, selected entries, and list lifetimes are unchanged.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored), including the ordered-selection test; `git diff --check` passed. Release binary SHA-256: `4f8b5597e03778cda383c57d099cf41cf0badb6080da418e0edcd5a17faf6729`.
- **Benchmark:** system Wine, Downtown, 1920×1080/FSR Quality/LOD 0.5/RT on/FG off; two valid 30-second samples after the existing 30-second route warm-up: 20.6 FPS (618 frames, 14.0 1% low) and 20.8 FPS (625 frames, 15.3 1% low), mean **20.7 FPS**. This is within variation of the nearby 20.5 FPS candidate. No frame-rate gain established; both runs had zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-table-bind-opt/`, `local/benchmark/20261208-downtown-table-bind-opt-repeat/` and matching `local/run/` logs.
- **Verdict:** retain as a CPU-work reduction candidate pending more attribution; measured FPS is neutral. Continue optimizing the table binding path.

### 2026-12-08 — avoid temporary overlap vectors for streamed pieces

- **Evidence:** the unfiltered Downtown diagnostics reported roughly 494 pieces created per frame, with no overlapping live pieces. `pieces::make` previously built, sorted, and deduplicated a temporary `Vec` for every creation just to test this no-overlap case.
- **Change:** test overlaps in place and track the largest byte overlap without allocating. Build the sorted address list only when diagnostics need details about an actual overlap. Preserve the existing treatment of zero-length ranges and overlap byte counts.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (55 passed, 6 ignored); `git diff --check` passed. Release binary SHA-256: `ccf6ae1bb74649b618339da77c54d3b2f2ce0c11464ffb74cfd6a23374e70b85`.
- **Benchmark:** system Wine, Downtown route, 1920×1080, FSR quality at 0.667, RT on, FG off; 30-second route warm-up excluded. Two valid 30-second captures with `route_status=ran`: 21.2 FPS (636 frames, 15.2 1% low) and 20.0 FPS (602 frames, 13.3 1% low), mean **20.6 FPS**. This matches the nearby 20.5 FPS two-run candidate within run variation; no FPS gain is established. Captures: `local/benchmark/20261208-downtown-piece-overlap-system-wine/` and `local/benchmark/20261208-downtown-piece-overlap-system-wine-repeat/`; logs: `local/run/20261208-downtown-piece-overlap-system-wine.log` and `local/run/20261208-downtown-piece-overlap-system-wine-repeat.log`.
- **Execution notes:** preliminary launches were excluded: one omitted `VICTORY_BENCH` and stayed in the startup scene; the standard benchmark wrapper forces 4K and was stopped; a direct Proton launch selected the Proton prefix and remained in first-use pipeline compilation. No FPS from those attempts is counted.
- **Verdict:** retain this narrowly targeted reduction in per-piece CPU bookkeeping as a candidate; benchmark results are neutral. Continue toward the 30 FPS target.

### 2026-12-08 — reduce submission scratch allocations

- **Change:** removed temporary vectors while gathering planned source ranges and per-list readback/writeback records in `Host::submit`; reused the fill-wait range buffer across submissions. Range ordering and waits are unchanged.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `larp-gpu` passed (55 passed, 6 ignored), `larp-loader` passed (20 passed), and `git diff --check` passed. Binary SHA-256: `6477a32b8a2449923cfe592cf89d1e116458005a477f1d0bf8df3f1c8600189f`.
- **Benchmark:** 175 s system-Wine run at the target settings; the unchanged Downtown route again stopped after waiting 60 s for ground at `(-2600, -1000)`. No valid stats file was produced; startup/free-capture frames are discarded. Log: `local/run/20261208-downtown-submit-scratch.log`.
- **Verdict:** no FPS claim; retain this behavior-preserving allocation reduction while continuing against the measured submitter path. Prior diagnostics show about 10 submissions/frame and roughly 21–28 ms user CPU in them, with negligible copyback and shader-write work.

### 2026-12-08 — index free extents for streamed pieces (reverted)

- **Change tried:** replaced first-fit linear scans of each large pieces buffer's free extents with a size-ordered best-fit index, retaining a start-ordered index for coalescing. Alignment and delayed reuse after submission fences were unchanged. Release build passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (53 passed, 6 ignored), including the focused index split/coalescing test.
- **Benchmark:** two one-minute runs under system Wine 11.23 at 1920×1080/FSR Quality/LOD 0.5/RT on/FG off could not complete the unchanged Downtown route. Both stopped after 60 s waiting for terrain at the route corner (`local/benchmark/20261208-pieces-bestfit-1/`); no FPS result is valid. The allocator change was reverted pending a valid route comparison.
- **Restored-source check:** after reverting the allocator change and rebuilding, another one-minute Downtown attempt ended with `route_status=failed_after_setup` (`local/benchmark/20261208-downtown-restored-source/`). Its 43.1 FPS came from the low-draw startup scene and is invalid. The previously completed retained-source run remains 19.6 FPS over 30 measured seconds.
- **Verdict:** no performance claim; the allocator change stays reverted. The repeated route failures now appear independent of that change, so investigate the existing route's load/setup state before using further FPS captures.

### 2026-12-08 — pieces upload lock consolidation (reverted)

- **Change tried:** combined the streamed-piece upload-byte room wait and upload-buffer cut into one `pieces::STATE` lock pass, avoiding one mutex acquisition per made piece. `JOBS=6 USE_SYSTEM_WINE=1 ./build.sh` passed.
- **Benchmark:** a same-settings one-minute capture was attempted with system Wine 11.23 at 1920×1080/FSR Quality/LOD 0.5/RT on/FG off. The unchanged Downtown route stopped because its corner terrain had not loaded after 60 s (`local/benchmark/20261208-pieces-upload-lock-1/`); there is no valid FPS result, so the candidate was reverted. The preceding valid release capture on the retained source completed the route: 19.6 FPS over 30 measured seconds, 12.5 FPS 1% low, 588 frames, zero dropped draws (`local/benchmark/20261208-downtown-release-current/`).
- **Verdict:** no performance claim; retain the prior source. The standard `run.sh ... VICTORY_BENCH=rt` mode forcibly changes output to 3840×2160, so that initial attempt was stopped before the route and excluded. Target remains unmet.

### 2026-12-08 — fed-heap and card-write allocation reuse (reverted)

- **Changes tried:** removed the per-announcement outside-range vector in the fed-heap writer; reused its queued-copy vector and copy descriptors; then cached card-backed shader-write ranges during recording to avoid scanning every deferred write at submission.
- **Build/test:** the release build passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (52 passed, 6 ignored). The diagnostics build also passed.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080/FSR Quality/LOD 0.5; unchanged built-in Downtown route, 30 s warm-up excluded, 30 measured seconds. Fed-heap/card descriptor reuse measured 20.6 and 21.0 FPS (mean 20.8), against the preceding short pair's 20.75 FPS. Card-write indexing measured 20.3 FPS with a 13.7 1% low. No gain was established. The diagnostics run showed 26–30 ms/frame in the combined card-send phase, with no card-copy ranges; it did not isolate the cached scan as a material share.
- **Verdict:** reverted all three experiments. The source remains at the prior measured candidate. Artifacts: `local/benchmark/20261208-fedheap-splitter-system/`, `local/benchmark/20261208-fedheap-reuse-1/`, `local/benchmark/20261208-cardwrites-index-1/`, and `local/benchmark/20261208-cardwrites-index-diag/`.

### 2026-12-08 — planned-range and submission-vector reuse (reverted)

- **Changes tried:** iterated late-submission planned ranges without constructing temporary piece vectors, then reused command-list, group-boundary, and prelude-note vectors across submissions. The later candidate included both changes.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (52 passed, 6 ignored).
- **Benchmark:** existing one-minute Downtown captures (30 s route warm-up excluded, 30 measured seconds), system Wine 11.23 with RT on, FG off, 1920×1080/FSR Quality/LOD 0.5. Direct range iteration: 21.0 and 20.5 FPS (means 20.75; 1% lows 14.7 and 14.2). With scratch reuse: 20.7 and 20.8 FPS (mean 20.75; 1% lows 15.3 and 15.2). No dropped draws. Dense sections remained around 8–14 ms CPU preparation.
- **Verdict:** no measurable frame-rate gain; reverted both changes and kept the prior write-watch candidate. Artifacts: `local/benchmark/20261208-planned-ranges-direct/`, `local/benchmark/20261208-planned-ranges-direct-repeat/`, `local/benchmark/20261208-submit-scratch/`, and `local/benchmark/20261208-submit-scratch-repeat/`.

### 2026-12-08 — Proton Experimental runtime trial (no result)

- **Run:** attempted the unchanged Downtown capture under the installed Proton Experimental build with a new isolated prefix at `local/proton-prefix`. The process consumed CPU but did not emit LARP startup logs or produce benchmark statistics within the 180 s cap; the run is invalid.
- **Cleanup:** stopped the leftover Proton processes and removed the temporary prefix. No repository code or benchmark settings changed.
- **Verdict:** no performance comparison is available; continue using system Wine 11.23 for comparable captures.

### 2026-12-08 — reuse the heap-view refresh span list (reverted)

- **Change tried:** reused a thread-local vector for the heap-view pass's list of host-copy spans, preserving the same Arc clones and refresh calls. Release build passed; `larp-gpu` library tests passed (52 passed, 6 ignored).
- **Benchmark:** two 90 s Downtown captures on system Wine 11.23 with RT on at 1080p/FSR Quality measured 22.1 and 23.1 FPS (1,990 and 2,082 frames; 14.8 and 15.6 1% lows), mean 22.6 FPS. The preceding candidate measured 23.45 FPS across two runs.
- **Verdict:** no performance gain established; reverted the change. Route draw density varied and CPU preparation was about 8–15 ms in the dense samples. Run artifacts: `local/benchmark/20261208-heap-span-scratch/` and `local/benchmark/20261208-heap-span-scratch-repeat/`.

### 2026-12-08 — avoid a temporary vector while journaling kernel writes (reverted)

- **Change tried:** inserted newly reported kernel write pages into the journal directly, without first collecting them into a temporary vector. Build and `larp-gpu` library tests passed (52 passed, 6 ignored).
- **Benchmark:** two 90 s Downtown captures on system Wine 11.23 with the same RT-on 1080p/FSR Quality settings both measured 22.7 FPS (2,043 and 2,042 frames; 15.2 and 14.7 1% lows). The immediately preceding candidate averaged 23.45 FPS across two runs.
- **Verdict:** no observed performance gain; reverted this change. The preceding reusable page-list optimization remains. Run artifacts: `local/benchmark/20261208-watch-direct-insert/` and `local/benchmark/20261208-watch-direct-insert-repeat/`.

### 2026-12-08 — reuse write-watch page lists during refresh

- **Change:** added `watch::writes_into` and a per-thread reusable page list for `Shadow::update_free` and grouped `update_pieces` refreshes. The write-watch journal no longer allocates a fresh result vector for each refresh; the existing `writes` API remains for other callers. This targets thousands of descriptor-backed buffer refreshes per frame.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (52 passed, 6 ignored); `git diff --check` passed. `cargo fmt --all -- --check` reports extensive pre-existing formatting differences throughout the repository, so no mass reformat was applied.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080, FSR Quality (0.667), LOD 0.5; unchanged built-in Downtown route. Each two-minute capture excluded the first 30 s and measured 90 s. Runs: 23.5 FPS (2,115 frames; 15.5 1% low) and 23.4 FPS (2,103 frames; 16.1 1% low), mean **23.45 FPS**. The immediately prior journal-lookup change measured 22.1 and 22.9 FPS over the same duration, mean 22.5 FPS. Dense frames showed 5.7–13.7 ms CPU preparation, 3,700–8,800 draws/frame, and 0.0–0.2 ms copying.
- **Verdict:** retain. The two same-duration runs are tightly grouped and average about 4% above the preceding candidate. This is consistent with reducing per-refresh allocations, though the target of 30 FPS remains unmet.

### 2026-12-08 — index write-watch journal coverage

- **Change:** normalized the write-watch journal's successful `ahead` intervals into sorted, coalesced ranges and replaced per-refresh linear scans with binary coverage lookup. The hot path checks these ranges for every descriptor-backed buffer refresh; existing diagnostics report thousands of refreshed views per frame and thousands of write-watch askings. `ask_once` still asks uncovered ranges, then normalizes the journal for later refreshes. Added a range-union equivalence test.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (52 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080, FSR Quality (0.667), LOD 0.5; unchanged built-in Downtown route. `VICTORY_BENCH_MINUTES=2` produced a 120 s capture with the first 30 s excluded and 90 measured seconds. Two valid runs: 22.1 FPS (1,995 frames, 13.8 1% low) and 22.9 FPS (2,064 frames, 15.1 1% low), mean **22.5 FPS**. Dense frames showed 7.4–15.6 ms of LARP preparation at 3,900–9,700 draws/frame. The prior best pair averaged 20.5 FPS over 30 s captures; longer samples are not a strict duration match.
- **Verdict:** retain; both longer captures exceed the previous best average, and the indexed lookup removes an O(refreshes × ahead-ranges) search in a measured high-volume path. Target remains unmet.

### 2026-12-08 — defer cross-queue touch maps until needed

- **Change:** `Host::submit` skips building a submission's per-list `Touch` maps while the opposite host queue has never signalled work. The submission mutex serializes queue signals; when the other queue later starts, `across` treats missing touch data as unknown and waits conservatively for that flight's fence. Added a unit test for that fallback.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (51 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080, FSR Quality (0.667), LOD 0.5; unchanged built-in Downtown route, 30 s route warm-up and 30 s measured. Two valid runs: 19.6 FPS (590 frames, 12.6 1% low; cold pipeline startup) and 20.6 FPS (620 frames, 12.8 1% low; warm repeat). Mean 20.1 FPS, versus 20.5 FPS across the previous candidate's two runs. Dense preparation samples ranged about 7–14.6 ms, with 4,000–9,500 draws/frame.
- **Verdict:** no robust FPS gain established; the mean is within observed run variation. The code avoids constructing and retaining touch maps for graphics-only flights while compute has never submitted, and the unknown-flight test confirms conservative synchronization. Keep as a narrow CPU-work reduction candidate pending more attribution; do not claim a benchmark win. Target remains unmet.

### 2026-12-08 — skip empty card-copy submission work

- **Change:** `Host::card_before` returns before scanning every run and locking per-list card declarations when the process has no card-side copies. `shadow::card_dirty` also uses an atomic dirty hint to avoid rescanning unchanged card-side copies; only changed card copies are enumerated, with a periodic weak-reference prune. The dense Downtown diagnostics reported zero card-side copies and 25–35 ms/frame in this submitter phase, so the no-card fast path targets work that release builds were still doing. The dirty-hint path is for runs that do have card copies.
- **Build/test:** `JOBS=6 ./build.sh` passed; the focused `larp-gpu` suite passed (50 passed, 6 ignored); `git diff --check` passed. Release candidate SHA-256: `d446d1541b9b58f50fe67adfe09771230654b45f09880df86585ff055d8fa234`.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080, FSR Quality (0.667), LOD 0.5; unchanged built-in Downtown route, 30 s warm-up and 30 s measured. Runs: 20.8 FPS (625 frames; 13.9 1% low) and 20.2 FPS (607 frames; 13.9 1% low). Mean 20.5 FPS, range 20.2–20.8. The prior same-route/same-runtime candidate run was 20.3 FPS, so the average difference is within run variation. Dense LARP preparation samples near 10,000 draws were around 12.5–13.3 ms versus 13.6–15.5 ms in the prior run, a possible modest CPU reduction but not a proven FPS gain. Both candidate captures report zero dropped draws; RT and all target settings were confirmed in the runtime log.
- **Verdict:** retain the fast path as a measured submission-CPU reduction candidate; FPS impact remains unproven, and the 30 FPS target is unmet. Continue profiling the remaining dense-scene draw/submission CPU work.


### 2026-12-08 — submission-path attribution (diagnostics only)

- **Run:** `local/run/20261208-032939-rt-system-wine-diag-filtered.log`, system Wine 11.23, unchanged Downtown route and 1080p/FSR Quality/LOD 0.5/RT-on/FG-off settings. The 178 s invocation cap expired before the built-in capture completed; no FPS result is valid.
- **Counters:** dense sections reported 6,032–7,457 draws/frame and 25.5–27.2 ms of LARP submission preparation, with 0.0 ms GPU wait and about 0.2–0.3 MB copies. The submitter spent 24.2 ms/frame running user code inside submissions, with 10 submissions/frame; 0.8–1.0 ms waiting on the submission lock. Recording threads accounted for 37,472 list calls and 254 ms across 71 frames (about 3.6 ms/frame total). The diagnostics-only heap sweep inspected 4,888 views and took 24 ms; this is behind `cfg(feature = "diagnostics")` and is not a release bottleneck. GPU-write declaration/snapshot counters were zero, so the prior GPU-write deduplication is not the measured dense-route hotspot.
- **Next focus:** the CPU work inside the submitter's 10 per-frame submissions. Keep the diagnostics sweep and other diagnostics-only costs out of release conclusions. No code change or performance claim is made by this attribution run.


### 2026-12-08 — reduce card-write range gathering work

- **Change:** `Host::card_before` now skips exact repeated `GpuWrite` steps already marked by the deferred-step tracker. Range gathering no longer scans each per-buffer vector for duplicate ranges; the existing final sort/join removes duplicates and overlaps. The final join sorts the gathered vectors in place and reuses one span buffer, removing per-buffer clones and allocations.
- **Correctness:** card-backed shader declarations still contribute the same joined spans. `card_before` remains responsible for combining ranges across lists and card declarations.
- **Build:** `JOBS=6 ./build.sh` passed; `git diff --check` passed.
- **Candidate binary SHA-256:** `7baddc2767c8332b294ad43a013300369e20d7377efb41479bfb6fcffd7a5328`.
- **Benchmark:** repository Wine 11.23 (`USE_SYSTEM_WINE=1`), 1920×1080, FSR Quality (0.667), LOD 0.5, RT on, FG off; built-in Downtown route, 30 s route warm-up excluded. Route status `ran`; 609 measured frames over 30 s: **20.3 FPS average**, 13.5 FPS 1% low, 16.6 FPS slowest second, 24.4 FPS fastest second. Dense sections reached 9,000–10,200 draws/frame, with 13.1–15.5 ms CPU submission preparation and 0.0–0.1 ms copies.
- **Verdict:** this is the first valid run with the current 2400 m Downtown route. The historical 19.14 FPS pilot used a different 400 m route, so it is not an A/B baseline. The candidate remains unproven as an optimization; the current route is still below the 30 FPS target.

### 2026-12-08 — deduplicate repeated shader-write bookkeeping

- **Evidence:** the Downtown LARP frame metric reports 11.2–15.0 ms of CPU submission preparation, while copy preparation is 0.0–0.1 ms. The submission path processes about 6,900 shader-write declarations per frame in a recorded run; `Shadow::writing` checks and locks pending ranges and in-flight declarations, with exact repeats already handled idempotently there.
- **Change:** retain each `GpuWrite` step in order, but mark exact repeated ranges in an uninterrupted deferred-step run. Only the first step checks/flushes its pending batch entry and calls `Shadow::writing`; a non-write step resets the set. This avoids repeated batch lookups and submission-side range locks.
- **Build:** `JOBS=6 ./build.sh` passed. `git diff --check` passed.
- **Candidate binary SHA-256:** `dc7b47661e33394e137c0d26f5661d829c015a11d459781baaeefb22ae826901`.
- **Benchmark verdict:** unmeasured. The recorded 1080p Downtown runs used Proton; no valid run has been made with the repository-selected Wine runtime. Do not count this as an accepted FPS gain.

### 2026-12-08 — card-backed write grouping

- **Base:** `f2031da`; preserved pilot binary SHA-256 `986301e38ee4ad23febb968d2194d0741ad7d73d2a79f0a1d643b19c6661025c`.
- **Pilot:** Downtown, 1920×1080 output, FSR Quality at 0.667, ray tracing on (confirmed by the runtime log), frame generation off. The valid 30-second sample after 30 seconds of route warm-up averaged 19.14 FPS, with a 12.46 FPS inverse-p99 low and 16.46 FPS slowest second. The host frame metric reported 11.2–15.0 ms of CPU submission preparation at roughly 5,859–9,179 draws per frame; dropped draws were 0.
- **Route comparability:** the pilot runtime log reports a 400 m Downtown square at 25 m/s, while the current checked-in route uses a 2400 m square at 30 m/s. Keep 19.14 FPS as historical CPU evidence only; it is not a same-route baseline for this source state. The benchmark route was not changed for this optimization.
- **Hypothesis/change:** `Host::card_before` grouped GPU-written ranges by scanning every previously declared card-backed shadow for every write, then scanned the dirty-copy list again for each newly declared copy. Added pointer indexes for both group lookup and dirty membership, preserving per-shadow range order and deduplication. Only `crates/larp-gpu/src/host.rs` changed for this attempt.
- **Build/test:** `JOBS=6 ./build.sh` passed after both changes. The focused helper test passed once under system Wine after the first change, before the dirty-membership index was added; exclude that test result from repo-runtime validation. `git diff --check` passed. No further Wine or Proton test run was made.
- **Candidate binary SHA-256:** `4d2a262b4bc40f4975701c520735976fad8e2a75c127fc847b9ea9ebf7b889ef`.
- **Performance verdict:** inconclusive; no same-settings post-change run has been measured. The 19.14 FPS pilot remains the best measured result. Do not count this change as an accepted performance gain yet.
- **Backlog/next action:** 1) measure the changed submission path at the existing pilot settings; 2) use LARP's submission CPU metric to decide whether to retain or revert the range-index change; 3) continue to the next measured CPU submission hotspot. The objective remains 30 FPS, with 10.86 FPS still to gain from the recorded pilot.

### 2026-12-08 — current submission candidate, Downtown measurement

- **Source/build:** current worktree with the submission/card-write changes above; release binary SHA-256 `b8516e3aadbf0ab9297358f725c7db78e2e97685eafc9a29af879e91179f2ce3`. `JOBS=6 USE_SYSTEM_WINE=1 ./build.sh` passed; `larp-gpu` tests passed (52 passed, 6 ignored) and `larp-loader` tests passed (20 passed).
- **Benchmark:** system Wine 11.23, unchanged Downtown route, one-minute capture with 30 seconds excluded; 1920×1080, FSR quality scale 0.667, LOD 0.5, RT on, FG off. `route_status=ran`, 616 measured frames: **20.5 FPS average**, 13.9 FPS 1% low. Dense samples at 8,000–9,800 draws/frame showed 11.1–13.3 ms CPU preparation, 0.1–0.3 MB copies and zero dropped draws. Artifacts: `local/benchmark/20261208-downtown-current-cardwrites-1080/` and `local/run/20261208-downtown-current-cardwrites-1080.log`.
- **Verdict:** valid, but this is not a same-hardware A/B against the 19.14 FPS pilot. The current machine reports only 8 logical processors in the runtime and a different Radeon GPU, so do not claim a gain from comparing the two. The candidate remains below 30 FPS in dense sections; continue toward the measured submitter/recording CPU path.

### 2026-12-08 — skip unchanged heap-view resolutions (reverted)

- **Change tried:** after preserving per-slot pick indexes when the resolved copy was unchanged, skip `buffer_copy_watched` when the mirrored view and watched memory appeared unchanged. The full release build and 54 `larp-gpu` tests passed; the 20 `larp-loader` tests passed earlier in this turn.
- **Measurement:** three attempts on system Wine 11.23 with the fixed Downtown route failed before route start: the modified route waited 60 s for ground at `(-2600, -1000)` and reported `failed_after_setup`. Free-capture figures (43.4–44.8 FPS) are invalid and discarded. Logs: `local/run/20261208-downtown-view-skip*.log` and `local/run/20261208-downtown-picks-safe-retry.log`.
- **Verdict:** removed the lookup-skipping fast path because it had no valid route result and its cache assumption was broader than the measured same-pick index reuse. The remaining index-reuse candidate had a valid 20.6 FPS run earlier in this turn (`local/benchmark/20261208-downtown-heap-pick-reuse/`), effectively flat against 20.5 FPS. No FPS improvement is established. `git diff --check` passes; current release binary SHA-256: `7fbef7ed12455ae5a531fbacb1ed4140e3879ba1e0e49653242ce102eec8049f`.

### 2026-12-08 — skip irrelevant card-order planning

- **Change:** `plan_card_order` first scans deferred copies, fills, and refreshes against in-flight written ranges. When no eligible operation overlaps, it returns before cloning steps into the planner's item vector and constructing per-copy write indexes. The original full planning path remains for candidate submissions. Also removed temporary vectors from submission wait-range gathering.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `larp-gpu` tests passed (55 passed, 6 ignored), `larp-loader` tests passed (20 passed), and `git diff --check` passed. Release binary SHA-256: `8043ddcd3958686577a011b8bbb7cdda339d46f51e8ea42157ea6969f6bde20e`.
- **Benchmark:** system Wine 11.23, existing Downtown benchmark settings. Route setup again reported `the ground at the corner did not load in 60 s`; the capture did not produce `bench_stats.txt`, so the 44–46 FPS free-capture lines are invalid and excluded. Log: `local/run/20261208-downtown-card-plan-prefilter.log`.
- **Verdict:** no valid FPS or CPU-preparation comparison for this change. Retain as an unmeasured optimization candidate; the route startup failure is recurring independently of this planning change and must be resolved through the existing setup/runtime path before accepting FPS claims.

### 2026-12-08 — defer card-order owner gathering

- **Change:** moved construction of the unique in-flight shadow-owner list until after the planner finds an overlapping deferred operation. No-overlap submissions now avoid scanning flight back/closed ranges and cloning their `Arc`s.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `larp-gpu` passed (55 tests, 6 ignored), `larp-loader` passed (20 tests), and `git diff --check` passed. Release binary SHA-256: `33f153c6806e9bb987fed49da38dd9e3d19821133a47384a2862468929c4e412`.
- **Benchmark:** clean-process retry under system Wine 11.23 again failed route setup at the unchanged ground wait (`(-2600, -1000)`, 60 s). It produced no `bench_stats.txt`; free-capture values are invalid. Log: `local/run/20261208-downtown-card-plan-owners-lazy.log`.
- **Verdict:** no performance claim is possible. Continue retaining as a narrow no-overlap path optimization while investigating the submitter's larger CPU cost; the repeated route failure persists despite an otherwise clean launch.

### 2026-12-08 — share in-flight write snapshots

- **Change:** late submissions now clone the joined in-flight write ranges and per-copy ranges once, then reuse the snapshot for card-order planning and the initial `late_blocked` check. The later post-asking recheck still takes a fresh snapshot because it runs after flight state may have changed.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `larp-gpu` passed (55 tests, 6 ignored), `larp-loader` passed (20 tests), and `git diff --check` passed. Release binary SHA-256: `3b4a0186c4ae8eef299d1da734ab3634cd469a17841953faf1c40bacc38687f3`.
- **Benchmark:** 180-second system Wine run reached `route_status=failed_after_setup` after the unchanged 60-second ground wait at `(-2600, -1000)`, then the cap expired 12 seconds before the one-minute capture completed. No benchmark stats file; free-capture values are invalid. Log: `local/run/20261208-downtown-shared-flight-snapshot.log`.
- **Verdict:** no performance comparison is available. The capture still fails to reach a valid Downtown scene; keep code pending a valid run and continue the source-level CPU work.

### 2026-12-08 — shared flight-range snapshot, run result

- **Benchmark:** 180-second cap, system Wine 11.23, RT on, FG off, 1920×1080 with FSR scale 0.667. The runtime confirmed RT support. Route setup again stopped after the ground at `(-2600, -1000)` failed to load; the capture had run only 48 of 60 seconds when the cap expired. No stats file was written and the observed free-capture rates are invalid. Log: `local/run/20261208-downtown-shared-flight-snapshot.log`.
- **Conclusion:** still no valid performance comparison for the shared-snapshot change. Route startup remains the blocker to benchmark evidence; do not compare this result with the 20.5–20.6 FPS valid Downtown captures.

### 2026-12-08 — reuse submission scratch vectors

- **Change:** pool the submitting thread's command-list, per-run start, group-boundary, and per-run group-index vectors. The 10-submission/frame path retains capacities for command lists and per-run indices across submissions; the boundary vector also keeps capacity when it grows. The COM list references are cleared only after queue submission, when the original path would have dropped them.
- **Build/test:** `USE_SYSTEM_WINE=1 JOBS=6 ./build.sh` passed; `larp-gpu` passed (55 tests, 6 ignored), `larp-loader` passed (20 tests), and `git diff --check` passed. Release binary SHA-256: `4703a6d52c8d4bc96705b4000f6e422a92211c7a52086ea2b51c99d7bf88ced9`.
- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080/FSR scale 0.667. The 180-second cap expired before capture completion; the unchanged route again failed ground loading at `(-2600, -1000)`. No stats file; free-capture rates are invalid. Log: `local/run/20261208-downtown-submit-scratch.log`.
- **Proton check:** the repository-selected Proton Experimental runtime completed a 60-second capture but also reported `failed_after_setup`; its 44.8 FPS average is invalid. RT 1.1 was confirmed. Log/artifact: `local/run/20261208-downtown-proton-repo-prefix.log`, `local/benchmark/20261208-downtown-proton-repo-prefix/bench_stats.txt`.
- **Verdict:** no valid FPS evidence for scratch reuse and no route-valid evidence that Proton is faster. Keep the CPU change pending a route-valid comparison; exclude both captures from the best-result series.

### 2026-12-08 — standing-list early return, follow-up capture

- **Benchmark:** system Wine 11.23, RT on, FG off, 1920×1080/FSR scale 0.667, unchanged Downtown route. The valid one-minute capture completed with `route_status=ran`, 621 measured frames, 20.7 FPS average, and 14.1 FPS 1% low (`local/benchmark/20261208-downtown-stand-fastpath-followup/`). This matches the earlier two-run mean of 20.7 FPS for the candidate; no improvement is established. The two-minute attempt (`...stand-fastpath-2min-a/`) timed out before writing stats and is discarded.
- **Verdict:** the standing-list early return remains a CPU-work reduction candidate, but its FPS impact is unproven. Focused `larp-gpu` tests passed after this source change (56 passed, 6 ignored); `git diff --check` passes. The target remains unmet.
- **Five-run check:** the two original captures plus three follow-ups yielded 21.1, 20.3, 20.7, 20.3, and 20.9 FPS (mean 20.66; range 20.3–21.1). All five report `route_status=ran` with zero dropped draws. 1% lows were 14.0–14.1 FPS. This is consistent with the earlier 20.7 FPS nearby baseline; retain no claim of an FPS win. The final capture is `local/benchmark/20261208-downtown-stand-fastpath-followup-c/`.

### 2026-12-08 — batch contiguous streamed-memory decommits (reverted)

- **Hypothesis/change:** during a single free operation, adjacent arena ranges safe to release could share one `VirtualFree(MEM_DECOMMIT)` call. The candidate collected safe ranges, merged adjacent/overlapping ranges, and flushed before releasing the pager locks; in-flight ranges stayed resting as before.
- **Build/test:** `JOBS=6 ./build.sh` passed; `PKG=larp-gpu JOBS=6 USE_SYSTEM_WINE=1 ./build.sh test --lib` passed (56 passed, 6 ignored); `git diff --check` passed.
- **Benchmark:** two valid system Wine 11.23 Downtown runs with unchanged settings, RT on, FG off, 1920×1080/FSR scale 0.667, each with a 30 s route warm-up and 30 s capture: 20.1 FPS (603 frames, 12.8 1% low) and 21.4 FPS (644 frames, 13.7 1% low). Mean 20.75 FPS, effectively the existing 20.66 FPS five-run mean. Dense-frame CPU preparation was 8.3–8.8 ms and the GPU wait was 0.0 ms.
- **Verdict:** no measurable improvement in FPS or reported CPU preparation; reverted the change. Runs: `local/benchmark/20261208-downtown-pager-batch-a/` and `...-b/`; logs under `local/run/20261208-downtown-pager-batch-*.log`.

## Using the retained optimization work

Build the current source and launch through the repository runner:

```sh
./setup.sh
./build.sh
./run.sh play
```

Set `LARP_DATA_DIR` in the untracked `run.conf` to the directory containing the
save data you want to use. The Wine and Proton CachyOS prefixes both read that
same setting. To explicitly select a runtime for a launch, use
`LARP_USE_PROTON=0 ./run.sh play` for Wine or `LARP_USE_PROTON=1 ./run.sh play`
for the Proton CachyOS runtime prepared by setup.

## What to optimize next

The retained changes reduce repeated lookup, copying, allocation, and range
planning work in the GPU submission path. The measurements do not establish an
overall FPS gain: the five-run Downtown check averaged 20.66 FPS, and subsequent
valid captures remained in the same general range. The 30 FPS target is still
unmet. Keep conclusions tied to LARP's CPU-preparation metric and route-valid
captures; discard runs that fail setup or do not produce benchmark stats.

Next, profile the remaining per-frame CPU work inside the submitter, use the
existing CPU metric to choose one hotspot, and compare repeated runs with the
same runtime, route, settings, and capture duration. Verify ray tracing and
`route_status=ran` in each run before comparing results. Investigate the
recurring route-start failure separately from frame-time optimization, since
those failed captures cannot measure a source change.
