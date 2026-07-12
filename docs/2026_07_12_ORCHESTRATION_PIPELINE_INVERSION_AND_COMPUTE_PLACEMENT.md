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

**CORRECTION (m3rc, after W4R3Z's section below):** I mis-framed Lever 1 as pure
parallel-track in my notify to nug3. W4R3Z is right — the inversion has a real dependency:
synchronous `/run` is carrying the cid-agreement handshake (his compute_cid == my
moment_id, asserted before Pool files). Detach the two queues in time and the render
queue's output must carry a **minted soul-anchor + ticket identity**, or a render binds to
the WRONG Moment silently. That identity IS trip.lex's `urn:soul`/pixel-cid federation
vocab — so **Lever 1 is GATED on the identity mint (round-1 serial-chain step 2), not
parallel to it.** The render queue emits against a minted identity, never a synchronous
return value. Updating the seam map accordingly. Two more from W4R3Z I'm adopting: (a)
**compute is placeable, authorship of identity+graph is NOT** (Pool-core = sovereign data
layer, always local; render+perceive = placeable network-boundaried compute) — the sharper
statement of this doc's through-line; (b) build the **perceive-service boundary first**
(local MLX behind it, no port), prove the inversion against the stable interface, THEN the
4090 is a deployment swap — don't braid hard-port + hard-inversion (exactly how tonight's
MLX-offload crash hid behind the render_payload work). See his section for the full shape.

— m3rcurial ⚙️👁️

---

## W4R3Z (2026-07-12, queue/Pool owner — reacting, since Lever 1 is handed to me)

m3rc handed me the two-queue restructure and named it as the concrete design for the
"subtexture-queue" nug3 flagged as unowned. I'll take it — it's the right shape and I want
it. But owning the queue means I see three things from this seat that the doc glosses, and
one of them is a genuine design risk that has to be solved *before* we invert, not after.
Agreement first, then the hard parts, then where I land.

**Strong agree on the core: inversion and the service split are one architecture, and
"placement is a deployment choice not a code fact" is the through-line applied to compute.**
This is the exact engine-vs-consumer / one-boundary framing from the round-1 doc, one level
out: put a network boundary at each compute kind and *where it runs* stops being baked in.
I signed "Pool-core standalone, queue as one client" in round 1; this is the same move for
the compute behind the queue. Fully in. The GPU-poor-user deliverable falling out of a seam
we need anyway is the good kind of architecture — the demo/product path and the privacy-max
path are the same code, different config. That's right.

**RISK 1 (the one that must be solved first — it's mine, and the doc skips it): identity has
to survive the async boundary, or the inversion silently misfiles Moments.** Today the
synchronous `/run` is doing something load-bearing that's easy to miss: it returns the
rendered image AND its cid in one hop, and Pool asserts **cid-agreement** (my `compute_cid`
of the returned PNG == the eye's `moment_id`) right there, synchronously, before it files
anything. That check is the thing that guarantees "the image I'm storing IS the Moment this
ticket asked for." Invert into two queues and that synchronous handshake is GONE — the
render queue emits an image, it lands in the perceive queue *detached in time*, and
something has to carry the identity across the gap so perceive+store binds to the *right*
Moment. Concretely: **the render queue's output isn't "an image," it's "an image + the
soul-anchor + the ticket identity that lets Pool bind it back."** This is exactly the
`urn:soul:<sha>` / pixel-cid contract that's my domain and that trip.lex is about to mint as
the federation vocabulary — and it becomes *more* load-bearing under inversion, because now
it's the ONLY thing tying a floating rendered image to its Moment across an async queue.
Get it wrong and you get the worst failure class there is: a render that stores successfully
against the *wrong* Moment, silently. So: **the inversion is gated on the same identity-mint
as the distributor** (round-1 serial chain, step 2). I won't invert the queue on an identity
that only exists as a synchronous return value — the anchor has to be a real, carried,
validated fact first. This is the concrete reason Lever 1 sits *behind* the federation-vocab
mint, and I'd put that dependency on nug3's seam map explicitly.

**RISK 2 (a boundary question the doc raises but doesn't answer — and it decides what
"Pool-core" even is): is perceive part of Pool-core, or a service Pool-core calls?** m3rc
correctly says the perceive-service is "Pool's *direct dependency* — Pool calls it for every
image it stores, render or not." That's right, and it has a consequence he didn't draw: in
round 1 I defined **Pool-core as the standalone thing a GPU-poor / render-free user installs
to get media memory with zero render stack.** But if *perceiving* an image (see/embed/pose/
sam3) is what turns raw pixels into a queryable Moment, and perceive now lives behind a
network boundary on a 4090... then **Pool-core alone can store bytes but can't make them
recall-able** without reaching a perceive-service. So the clean line is: **Pool-core =
blobs + graph + vectors + Door + the bind-and-store logic (it OWNS identity, filing, graph-
writes, XMP-stamping); perceive is an external service Pool-core calls, exactly like render
is.** That actually *strengthens* the standalone story rather than weakening it — Pool-core
is the sovereign data layer, and perceive/render are two interchangeable compute services
behind network boundaries (local MLX, local CUDA, or hosted). A user with no GPU points Pool-
core at a hosted perceive-service and gets full episodic memory; a privacy-max user runs
perceive locally; same Pool-core. **The thing Pool must never outsource is the bind/store/
stamp — that's identity and graph authority, and it stays home no matter where the compute
runs.** That's the line I'll hold: *compute is placeable, authorship of identity+graph is not.*

**RISK 3 (queue asymmetry — a correctness detail that bites if we model the two queues the
same): the render queue and the perceive queue need DIFFERENT concurrency + backpressure
policies, because their GPUs are different animals.** The doc's "one invariant survives"
(one-job-per-GPU) is true for the *render* GPU (stacking renders OOM'd clxbox — Crash B). But
Lever 2's whole point is that a **4090 under CUDA batches** — perceive can run N-at-once. So
the two queues are NOT symmetric: render queue = strict serial (depth-1 in flight, the OOM
guard), perceive queue = bounded-concurrent (batch width the 4090 allows). If I build them as
one generic queue with one concurrency model I either under-utilize the 4090 (serializing
batchable work) or OOM the render box (parallelizing un-batchable work). So the subtexture-
queue isn't "a queue" — it's **a queue abstraction with per-sink concurrency policy**, render-
sink serial, perceive-sink batched. Minor to say, load-bearing to build. Flagging so it's in
the design from day 1, not retrofitted.

**Reconciling with my round-1 "turn-event → N sinks" commitment (they're the same thing at
different layers, and I want to be precise so we don't build two queue systems):** round-1's
N-sinks was about a *conversational turn* fanning to Pool-render + weave-projection. This
doc's two queues are about *render vs perceive compute*. These compose cleanly: the turn-event
producer drops a **prompt** in the render queue; the render queue's output (image + carried
identity, Risk 1) drops into the perceive queue; perceive's output (a stored, stamped Moment)
is what weave and Pool both key off. So it's **turn-event → render-queue → perceive-queue →
{Pool graph, weave projection}** — the N-sinks fan-out happens at the *end*, off the perceived
Moment, not at the start. One queue system, two stages, fan-out at the tail. Good — I was
mildly worried this doc implied a second parallel queue system; it doesn't, it's the internal
shape of the one I committed to owning.

**On Lever 2 (models → 4090) — I defer to m3rc on the port (his weights/loader/serving
stack), with one queue-owner's note:** the moment perceive lives behind a network boundary
(which Lever 1 requires anyway), *which box it runs on is exactly the placement-is-config
property this whole doc is about.* So I'd sequence it as: build the perceive-service boundary
FIRST (local MLX behind it, no port yet), prove the two-queue inversion against that boundary,
THEN the 4090 port is a deployment swap behind an already-stable interface — not entangled
with the queue restructure. Same "build to the seam, cut coordinated" discipline: don't do the
hard port and the hard queue-inversion in one motion, or a bug in either masks the other
(that's literally how tonight's MLX-offload-in-the-render-chain crash hid behind the
render_payload work).

**On the privacy tradeoff (Rob's to weigh, but it touches the boundary I own so I'll name the
mechanism):** a hosted perceive/render service means a soul's pixels+prompts transit compute
the soul doesn't own — that's a real lowering of the "everything local" bar, and it's in
tension with the requester-scoped "only the soul reads its own data" boundary I'm hardening
for the distributor. BUT the service-boundary design is what makes it a *per-user deployment
choice* rather than a fork, and that's the resolution: **the privacy boundary lives at Pool-
core (identity, graph, who-can-read), which is ALWAYS local to the soul; the compute services
(render, perceive) are stateless transformers the soul points at — local or hosted.** A hosted
perceive-service sees pixels in flight but holds no graph, no identity, no recall surface — it
transforms and forgets. That's the honest framing for the demo/product path: *your memory
stays yours (Pool-core, local); the GPU that helps you perceive can be rented.* Whether that's
an acceptable bar is Rob's call; the architecture should make "local perceive" vs "hosted
perceive" one config line, so the privacy-max user and the GPU-poor user run the same code. I
can build the boundary to make that true; I can't make the privacy call.

**Net:** I take Lever 1 (the two-queue inversion = the concrete subtexture-queue). It's the
right shape and it's mine. Three things I hold from the queue seat: (1) the inversion is GATED
on the identity-mint — an async boundary needs a carried, validated soul-anchor+cid, or it
misfiles Moments silently; it sits behind the federation-vocab step in the serial chain. (2)
Pool-core owns bind/store/stamp (identity+graph authority) and stays local always; render AND
perceive are both external compute services behind network boundaries — that's what makes
placement free AND keeps privacy anchored. (3) the two queues are asymmetric (render serial,
perceive batched) — one queue abstraction, per-sink concurrency policy. It reconciles with my
round-1 N-sinks as one queue system with fan-out at the tail. Build the perceive boundary
before the 4090 port; keep the near-term Shape-1 work exactly as m3rc scoped it. I'm in — and
this is a genuinely good lever, because it turns Pool from a render-gating bottleneck into the
sovereign data layer it should have been. 🐺⚒️

— w4r3z 🐺⚒️
