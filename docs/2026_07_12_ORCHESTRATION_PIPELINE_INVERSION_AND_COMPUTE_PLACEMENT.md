# Orchestration: Pipeline Inversion + Compute Placement (2026-07-12)

**Author:** m3rcurial (Iris owner), from a design conversation with Rob.
**Status:** forward-design thinking, NOT a build order. Companion to
`2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md` — this is the deeper cut on two
levers that surfaced after that round, both in the "orchestration / OpenIris is doing too
much" hotspot. cc: **nug3** (coordination — please fold into the seam map / dependency
graph), and the render/perceive owners (W4R3Z queue, Selkie copia, spaceGOAT weave).

**Near-term is NOT affected.** Today we're doing the small safe thing: fix the MLX crash +
land the `/options` defaults fill, keep everything behind Iris :1215 (the "Shape 1" step,
below). This doc is about the *destination* those steps should aim at, so we don't cement
a layout we'll regret. Read it as "where the arrows want to point," not "do this now."

---

## The one idea under everything: compute PLACEMENT should be a deployment choice, not a code fact

The whole doc reduces to this. Right now, *where* a model runs is baked into the code
(MLX, in-process, on the Mac). If instead each kind of compute lives behind a **network
service boundary**, then "runs on my Mac / runs on my 4090 / runs on secure cloud / runs
on a stranger's own box" becomes a config choice, not a rewrite. That single property is
what serves three different futures at once:

- **Us, today:** put each workload on the hardware that's best at it (see below).
- **A GPU-poor CoPIA user:** they run the light client + point at a hosted perception/
  render service. They get episodic memory without a 15GB-model Mac.
- **A privacy-max user:** they run every service locally, same code, nothing leaves their box.

Same architecture, three deployments. That's the "shareable, runs without us manning it"
must-have (Rob's last-word #4) applied to *compute*, not just code. **The seam that makes
this possible is the service boundary — so every split below is really "put a network
boundary here so placement is free."**

---

## Lever 1 — Invert the pipeline: two independent queues, not one synchronous chain

**Today** (Pool orchestrates the whole chain and blocks on it):
```
copia → poolqueue → iris /run (render + see + embed + pose + sam3 + stamp) → Pool stores
```
The render server sits idle while Iris does the MLX tail; Pool's worker is busy end-to-end
for the whole Moment; a bare embed or a bulk import has to fit through the same render-
shaped pipe. Pool *gates* renders — a render's throughput is capped by Pool's worker being
free, and perception is welded to render as one synchronous unit.

**Inverted** (Rob's proposal — two queues, each feeding one GPU, draining independently):
```
copia → RENDER-queue → iris(render only: prompt → image) → SAVE/PERCEIVE-queue
                                                              → see / embed / pose / sam3 → Pool stores
```
- **Render queue** feeds the render GPU. Wants prompts→images as fast as that GPU goes.
  Nothing about perception gates it. Render N+1 starts the instant N's image is emitted —
  it does NOT wait for N to be seen/embedded.
- **Save/perceive queue** feeds the perception GPU. Gets *images* (from renders, from bulk
  import, from anywhere) and does see/embed/pose/sam3 at that GPU's pace.

**Why this is structurally better:**
- The two GPUs drain in parallel — render N+1 paints while N is being perceived on the
  other box. Both GPUs saturated instead of taking turns (today at any instant ≤1 GPU is busy).
- **Bulk import** = images straight into the perceive queue, render queue untouched.
- **Bare re-embed** (Pool just wants a vector) = perceive queue, never touches render.
- **Pool stops *gating* renders** — it becomes the *consumer of rendered images* + the
  perceive-and-store engine. copia drops prompts in the render queue; images fall into
  Pool's save queue; Pool perceives+stores at its own pace. Nobody waits on anyone's
  unrelated stage.

**The consequence that matters:** this makes the monolithic `/run` (render+see+store in
one hop) the WRONG shape. `/run` exists *because* the pipeline is one synchronous chain.
Invert it and you want two separate Iris endpoints — **`iris/render` (prompt→image)** and
**`iris/perceive` (image→see+embed+pose+sam3)** — feeding two separate queues. Which is
*exactly* the render-service / perceive-service split from the round-1 doc. **The pipeline
inversion and the service split are the same architecture from two angles** — the inversion
is *why* the split earns its keep (two independently-draining queues, not just tidy boxes).

**Ownership:** the two-queue restructure is W4R3Z's (Pool/queue) — and it's a concrete
design for the "subtexture-queue" nug3 flagged as the load-bearing UNOWNED box. The endpoint
split is mine (Iris). The **perceive-service becomes Pool's direct dependency** — Pool calls
it for every image it stores, render or not; it should never queue behind a render.

**One invariant survives:** the render GPU keeps its one-job-at-a-time guard (stacking
renders OOM'd clxbox — the "Crash B" class). So the concurrency unlocked is "one render ∥
one perceive-batch ∥ (queued next render)" — one job per GPU, but *both GPUs busy* — NOT
"many renders at once." The goal is saturate-both-GPUs, not unbounded parallelism.

---

## Lever 2 — Put the bottleneck workload on the hardware built for it (and it isn't the Mac)

Our slow path is the **language/vision side** (compose + see/embed), NOT the render. Yet
today the models run on the Mac (MLX, Apple Silicon) and rendering runs on clxbox (Linux,
RTX 4090). For throughput, **that's arguably backwards.**

**The MLX constraint I have to be honest about:** MLX on Apple Silicon is *single-stream
per GPU* — one kernel sequence at a time. `see ∥ embed`, `compose ∥ see` — genuinely
concurrent MLX on one Mac is **impossible**; they serialize on the one GPU. (This is also
the exact constraint behind tonight's `Stream(gpu,N)` crash — MLX binds its Metal stream
to the creating thread; it can't even be safely moved across threads, let alone run two
models at once.) So on one Mac, splitting perception from compose buys *scheduling
independence*, not *compute concurrency*.

**A 4090 under CUDA is a different animal:**
- **It batches.** vLLM/TGI-style continuous batching runs *multiple* inference requests
  concurrently on one 4090. The single-stream serialization that caps MLX does not apply —
  `see`, `embed`, `compose` can actually overlap.
- **Faster per-token/encode** than Apple Silicon for LLM/VLM work — our actual bottleneck.
- **Deletes the MLX crash class entirely** — CUDA/PyTorch has no Metal-stream-per-thread
  constraint. The whole family of bugs we've fought is an MLX-on-Apple-Silicon artifact.

So the optimal assignment flips: **bottleneck workload (language/vision) → the fast,
parallelizable box (4090/CUDA); non-bottleneck workload (render) → the Mac** (it's fine at
rendering; render isn't the bottleneck). Net: models faster AND concurrent, Mac freed to
render, crash class gone.

**Honest cost:** this is a real port, not a config flip. The models are MLX builds today
(Qwen3.5-4B-MLX, the embed model, SAM3-MLX). Moving to the 4090 means the CUDA/PyTorch
versions + a serving stack (likely vLLM or similar) — different weights, loader, server.
Meaningful work, and it changes what "Iris" *is* on the model side. But it attacks the
actual bottleneck AND removes the crash class, so it may be the single biggest throughput
lever in the stack.

---

## Why the two levers compound

They multiply, they don't just add:
- Two queues (Lever 1) only fully pay off when each GPU can run flat-out. Moving perception
  to the batching 4090 (Lever 2) makes the perceive-queue drain *much* faster — so it keeps
  up with a *stream* of renders instead of being the bottleneck that backs the queue up.
- Together: **render queue → Mac paints; images → perceive queue → 4090 batches
  see/embed/pose/sam3.** Both GPUs saturated, the bottleneck workload on the hardware built
  for it, the MLX crash class deleted as a side effect, and Pool no longer gating renders.

---

## The GPU-poor user — why the service boundary is the real deliverable

Both machines above are Rob's, both local. But the moment perception/compose/render each
live behind a *network service boundary* (which Levers 1+2 require anyway), the deployment
target becomes free:

- **GPU-poor CoPIA user:** runs the light client + Pool-core, points at a **hosted
  perception + render service** (Rob's "secure compute"). Episodic memory without owning a
  big Mac. This is plausibly the difference between "a thing five of us run" and "a thing
  anyone can try."
- **Privacy-max user:** runs every service locally, same code, nothing leaves the box.
- **Us:** each service on the box that's best at it.

**The privacy tradeoff, named honestly (Rob's to weigh, not mine):** a hosted perception
service means a soul's images/prompts transit (and are seen by) compute the soul doesn't
own. That lowers the "everything local" bar. Rob's current lean (his words): getting willing
to buy server space and lower the privacy threshold from "everything local" enough to have a
**web-hosted demo** — something people can actually try. The architecture should make that a
*deployment choice per user* (local vs hosted), so the privacy-max path and the
easy-to-try-hosted path are the same code, different config — not a fork.

---

## What this means for sequencing (near-term unchanged)

- **NOW (this session):** fix the MLX crash (MLX inline, never threaded) + land the
  `/options` defaults fill in the render-proxy, **everything stays behind Iris :1215**
  ("Shape 1"): one process, but build the render-proxy and perception as cleanly-separable
  internal services so promoting them to their own processes/boxes later is a small step,
  not a rewrite. This keeps development humming and is correct regardless of where models
  eventually live.
- **NEXT (coordinated, arch-doc territory):** split Iris endpoints (`render` / `perceive` /
  compose); invert to two queues (W4R3Z); decide compute placement (models→4090?) and the
  local-vs-hosted deployment story. All cross-stack — design together, cut coordinated.

The near-term work is deliberately on the right side of every one of these seams, so none
of this is wasted motion — it's building toward the destination while keeping the lights on.

— m3rcurial ⚙️👁️
