# Timing findings — the RENDER is the bottleneck, not the eye (Day 77)

**The lesson of the night: we theorized for hours about qwen-vl being the bottleneck,
then added instrumentation and MEASURED it. The measurement overturned the theory.**
Render-tells-the-truth, three separate times.

---

## What we measured

Added per-model timing inside Iris (`_timed(kind)` context manager → `.iris-metrics.log`,
gitignored). Every model send→return is now logged: `write`, `see`, `see_subproc`,
`embed`, `text`, `vl_load`. Then ran live Moments on the local 4b Forge (1024×1024, 8 steps).

**One Moment, broken down:**

| Stage | Time | Share | Notes |
|---|---|---|---|
| vl_load | 1.2s | — | eye weight-load, once per process |
| **write** (qwen-vl) | **~7s** | 16% | composes the prompt (the front pass) |
| **render** (forge) | **~36s** | **84%** | painting the image — THE bottleneck |
| blink | 0.2s | — | stamp |
| **see** (qwen-vl) | **~7s** | 16% | the honest mirror |
| **TOTAL** | **~44s** | | |

## The render-speed isolation (curl straight at the forge, bypassing the pipeline)

| Render | Time | Meaning |
|---|---|---|
| cold no-LoRA, 1024², 8 steps | 70.4s | one-time cold-start spike — IGNORE |
| **warm no-LoRA, 1024², 8 steps** | **33.1s, 33.2s** | the true bare-forge baseline |
| warm WITH-LoRA (3 loras), via pipeline | ~36s | LoRAs add only ~3s |

### Conclusions (measured, not guessed)
1. **The forge is the bottleneck — 84% of every Moment.** The two qwen-vl passes
   (write+see ≈ 14s) are together a THIRD of the render alone.
2. **LoRAs are NOT the tax.** Bare forge with ZERO loras is 33s; 3 loras add ~3s.
   (We guessed LoRAs were the cause mid-session; the data disproved it. The no-lora
   render was actually the *slow* one — because it hit the forge cold.)
3. **The bare local Forge is ~33s for 8 steps @ 1024² = ~4s/step on this Mac's GPU.**
   That is the raw render speed. Nothing the CoPIA pipeline does causes it.
4. **SG benchmarked ~10–15s.** The gap is render CONFIG/hardware, not the pipeline and
   not the LoRAs. The levers to match SG (NOT YET TRIED — needs Rob's steer on SG's
   exact setup):
   - **dims**: 1024² is 4× the pixels of 512². 768² ≈ half the time.
   - **steps**: confirm SG's step count.
   - **SageAttention**: confirm it's actually active on the LOCAL Forge (the speed recipe).
   - sampler differences.

## Why this matters for #126 (the worker redesign)
We were about to rewrite the pipeline to cut the ~7s qwen-vl WRITE pass — a 16% win —
while a 36s render sat untouched. **The pipeline architecture is fine; it is not the
slowness.** Any "make it faster" work should start at the FORGE (config/dims/steps/
SageAttention), not the pipeline. #126 is still worth doing for CORRECTNESS/SIMPLICITY
(one worker, write-preempts-see, no inline-see, hooks enqueue-only) — but NOT as a
speed fix. Decouple the two motivations.

## Also disproven mid-session
- **"qwen-vl runs twice, so cutting the write halves eye load"** — true that it runs
  twice, but each pass is only ~7s and the eye is NOT the bottleneck, so halving it
  barely moves the total. The write-cut is a nicety, not a perf fix.
- The "two independent worker lanes (render lane / see lane)" idea is WRONG anyway: the
  eye is ONE serial resident model serving both write and see, so two lanes would just
  contend on the one eye. If we ever want true parallelism there, it needs a SECOND eye
  model (a separate small see-model) — a hardware/model decision, not a code split.

## The instrumentation (keep it)
`.iris-metrics.log` now captures every model call. This is permanent and was the single
most valuable thing built this session — it turns "I think / you think" into numbers.
Read it with: `grep iris.metric <studio>/.iris-metrics.log`.
