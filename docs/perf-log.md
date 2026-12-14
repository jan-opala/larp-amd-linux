# Performance log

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

### 2026-12-14: iteration 9 candidate, swap chain queue depth (NOT BENCHMARKED)

```
Date/commit: 2026-12-14, branch claude/modest-brown-ee0mgm on perf/iter6-heap-merge (iterations 1, 3, 6)
Hardware: not run; the change was made without the game (no GPU where it was written)
Scene / profile / resolution / preset: pending
Env flags: VKD3D_SWAPCHAIN_LATENCY_FRAMES=2 (run.sh default; was unset, so vkd3d-proton's 3)
Runs: 0
fps mean +- sd | p95 | p99 | 1% low | frames >100ms: pending, A/B against VKD3D_SWAPCHAIN_LATENCY_FRAMES=3
Image diff vs baseline: n/a (no rendering change)
Notes / verdict: pending benchmark.
```

Why: the swap chain LARP makes (`larp-gpu` `host.rs`, 2 buffers, `Present(0)`)
never sets a frame latency, so vkd3d-proton (pinned 71cae09,
`libs/vkd3d/swapchain.c`, `DEFAULT_FRAME_LATENCY 3`) lets 3 frames queue
ahead of the screen. At 20-30 fps each queued frame is 33-50 ms of input lag.
Expect avg fps within noise and lower lag; if avg fps drops, vkd3d-proton
notes that a short queue can let the GPU go idle and drop clocks, so try 3
again before writing the idea off. Try 1 as a separate step.

Next candidates for lag: AMD Anti-Lag (vkd3d-proton exposes
`IAmdExtAntiLagApi` when the driver has `VK_AMD_anti_lag`; LARP only drives
NVIDIA's Reflex), and frame generation at a 20-30 fps base, which holds each
real frame back to show the generated one first.