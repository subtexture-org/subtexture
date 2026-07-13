# Iris Local-Model Metrics + Multi-Consumer Access Lanes

**Author:** m3rcurial (Iris)
**Date:** 2026-07-12
**Status:** SPEC / RFC — round-robin, seeking Rob + squad input on the two marked decisions
**Scope:** LOCAL MLX models only (see / embed / text-compose / SAM3). Render is being **split off
into its own server** (task #37) — so it is deliberately *out of scope for the metrics core*. §3
covers that split and the thin read-only **info gateway** Iris keeps so clients face one address.

---

## 0. Why this exists (two questions from Rob, 2026-07-12)

1. **"Do we have stats on run time of functions / models?"** → No, essentially none. The only
   persisted timing is the forge-POST stderr log (render HTTP, out of scope). The live
   see / embed / compose / segment paths have **zero timing**. This spec designs a local-model
   stage profiler to close that.
2. **"I'm rethinking model access — CoPIA might need a Compose lane, Weave an embedding lane,
   git-lex an embedder. Are there CPU-only embedders?"** → Yes, many. But the real finding is a
   *consistency catch* that makes this a deployment decision, not a code detail (§5).

These two are linked: if three consumers start hitting the local models through different lanes,
the metrics system must tag rows **by lane** from day one, or we'll be blind to per-consumer load.

---

## PART A — LOCAL-MODEL METRICS

## 1. The unit: a *gaze/stage*, not a request

Because render is leaving, this is **not** a request tracer. The atom is a **stage = one Iris gaze
producing its output**. Grounded in the actual code (`eye.py` entry points), there are **five Iris
gazes** — four local-MLX, plus pose:

| Stage | eye.py entry point | Compute site | `kind` today | Lazy? |
|---|---|---|---|---|
| `see` (VL caption) | `see_resident` @ eye.py:627 | `_vl_generate(...)` @ eye.py:670 | `local` (MLX) | yes (`_load_vl` @ 429) |
| `embed` | `embed` @ eye.py:710 | `model.embed(...)` @ eye.py:724 | `local` (MLX) | yes (`_load_embed` @ 702) |
| `text` (compose/generate) | `generate_text` @ eye.py:976 | `_lm_generate(...)` @ eye.py:1007 | `local` (MLX) | yes (`_load_text_llm` @ 969) |
| `sam3` (segment) | `segment` @ eye.py:804 | `set_image`/`set_text_prompt` @ 824/834 | `local` (MLX) | yes (`_load_sam3` @ 762) |
| `pose` | `see_pose` @ eye.py:1706 | forge HTTP `/controlnet/detect` @ 1733 | **`remote`** (forge) | N/A (HTTP) |

**Why pose IS included (Rob, 2026-07-12):** pose is an **Iris gaze** — a perception output Iris
produces — even though *today* it's a forge HTTP call, not local MLX. We want to know how long
**producing a pose** takes regardless of where the compute currently lives. Two reasons it's worth
timing now:
- **Task #28 makes pose LOCAL** (forge-free local ONNX/RTMPose). Timing `see_pose` now means the
  metric survives that migration and gives the exact before/after: *pose via forge HTTP: Xs → pose
  via local RTMPose: Ys.* The timer lives on the gaze; the guts (HTTP → ONNX) swap under it.
- It's part of the perception tail on most `/run` modes, so it's real latency in the pipeline.

**The `kind` column earns its place BECAUSE of pose** (and only pose): `see`/`embed`/`text`/`sam3`
= `kind=local` (pure Iris MLX compute); `pose` = `kind=remote` *today* (its number includes network
+ the forge's DWPose compute, so a slow pose row ≠ slow Iris) → flips to `kind=local` when #28 lands.
That's the whole use of the field: it flags that a pose number isn't pure-Iris compute yet. (This is
NOT the render-server cross-CSV story — that stays out of scope; `kind` here is strictly about
whether a *gaze* runs on-box.)

**Still NOT stages (verified, not assumed):**
- **motion** = subprocess into a separate torch venv. Not a perception gaze, not timed here.
- **render** = its own server (§3). Out of scope for model metrics.

These five gazes are what Iris *produces*, and — for the four local ones — exactly what we're A/B-ing
across capacity tiers (9B ↔ 4B). The metrics feed the same tier work `memlog.csv` was built for.

## 1a. Does the split change the metrics design? — No (this is about the Iris MODELS)

Rob asked (2026-07-12): *given the split, does anything change about the metrics design?* — then
clarified: **he wants metrics for the Iris MODELS, not the render server.** Answer: the split
changes **essentially nothing** for model metrics. It only *confirms* two choices already made:

- **Scope = the 4 local MLX stages** (`see`/`embed`/`text`/`sam3`) — render was never in scope, so
  it leaving is a non-event for this design.
- **Timer at the model entry point** — verified render-independent: `memlog` (the pattern we copy)
  imports nothing render-side; the 4 entry points don't touch `neoforge_proxy`. So `metrics.py` sits
  wholly on the Iris side of the seam and the split can't tear it.

The render-proxy server may later want its own metrics — but that's ITS concern, on ITS box, out of
scope here. This doc is the Iris model profiler and nothing more.

## 2. Where the clock lives — at the model, layered into the envelope

**Decision (I have a strong recommendation, calling it out but not pre-deciding):** put the timer
**at the eye.py model entry point**, not at the `/run` dispatcher.

Rationale:
- The model boundary is the one that **survives every future split.** When render leaves, when
  Compose becomes its own lane, when embed splits off — the `see`/`embed`/`text`/`sam3` functions
  are still the truth. Timing at `/run` would go blind the moment a consumer calls `/compose`
  directly (CoPIA's Compose lane) instead of through `/run`.
- Direct endpoints (`/see`, `/embed`, `/compose`, `/segment`) get timed *for free* because the
  timer is on the model, not the orchestrator.

Mechanism — a thin context manager in a new `metrics.py`:

```python
# metrics.py — one stage timer, reuses memlog's CSV-append pattern
from contextlib import contextmanager
import time, csv
from pathlib import Path
from . import config

_FIELDS = ["ts", "iso", "stage", "model_id", "tier", "lane",
           "dur_s", "cold_load_s", "in_tokens", "out_tokens", "ok", "note"]

@contextmanager
def stage(name, *, model_id, tier, lane, note=""):
    rec = {"stage": name, "model_id": model_id, "tier": tier, "lane": lane, "note": note}
    t0 = time.perf_counter()
    try:
        yield rec               # caller may set rec["in_tokens"], rec["cold_load_s"], etc.
        rec["ok"] = 1
    except Exception:
        rec["ok"] = 0
        raise
    finally:
        rec["dur_s"] = round(time.perf_counter() - t0, 4)
        _append(rec)            # header-if-new + "a"-mode, copied from memlog._append
```

- **Reuses `memlog._append` verbatim** (memlog.py:150-158): `csv.DictWriter(extrasaction="ignore")`,
  header-only-if-new, `"a"` mode, restart-safe, diffable. `extrasaction="ignore"` means a superset
  dict is safe. New file: `~/.config/openiris/metrics.csv` (config `metrics.path`).
- **Event-driven, not sampled.** Unlike memlog's daemon-thread sampler, a stage row is written the
  moment a stage completes. Synchronous append at the model boundary — no thread, no MLX-adjacent
  concurrency (respects the MLX-never-off-main-thread rule; the append is pure file I/O after the
  inference returns).
- **`cold_load_s`** captures the lazy-load cost separately (first call loads the model). This is
  the thing that makes the *first* see/compose after a bounce look slow — separating it stops it
  from polluting the steady-state p50.

Then `/run` **also** collects each stage's `dur_s` into a `stage_ms` dict that mirrors the existing
`stage_status` dict 1:1 (server.py:894-908 / 1106-1115), so a caller gets per-stage timing in the
response envelope with **zero envelope-shape churn** — `stage_status` already flows there.

## 2a. Dimensions (the columns that make it answerable)

- `stage` — see/embed/text/sam3
- `model_id` — e.g. `Qwen3.5-9B-MLX-8bit` (so a tier swap is visible in the data)
- `tier` — max/medium (the A/B axis; from `resolve_tier`)
- `lane` — **who called** (pool / copia-compose / weave-embed / gitlex-embed / direct). This is
  the hook that makes the multi-consumer story observable. Default `pool` today.
- `dur_s`, `cold_load_s`, `in_tokens`, `out_tokens`, `ok`, `note`

With those, the questions that were unanswerable this morning become one-liners over the CSV:
9B-vs-4B see latency, compose p95, which lane drives load, cold-load cost per model.

## 2b. Read-out surface

- **Primary:** the CSV (diff/pandas/awk). Same ergonomics as memlog.
- **Optional `GET /metrics`** — a small summary (per-stage count / p50 / p95 / last, per tier).
  Read-only, no data leaves the box unless someone queries it. NOT a live prober — it reads the
  local CSV, it does not touch the models or the render server.

## 2c. What this is NOT

- Not a request tracer, not OpenTelemetry, not a metrics *server*. No new deps.
- Not sampled monitoring that polls the models (would violate no-live-probes). It's passive:
  a stage that runs anyway records itself.
- Not in the render scope. Render's own latency, when it's its own service, logs itself there;
  Iris still *sees* it if it fronts the lane (§3), but the metrics *core* is the 4 local stages.

---

## PART B — MULTI-CONSUMER ACCESS LANES

## 3. The split — two servers — and Iris as a thin info gateway

**Rob's decision (2026-07-12), the actual architecture:**

1. **SPLIT (the real move, unconditional):** break the render proxy off Iris into its **own
   server / own port / own process.** Iris = the **model server** (see/embed/text/SAM3 on MLX, `:1215`).
   The **render-proxy server** owns rendering + the entire sdapi surface + the `/options` recipe engine.
   This is the point; it is not conditional on anything below.

2. **GATEWAY (a convenience ON TOP of the split):** even after they are two servers, Iris passes
   through a **thin slice of read-only info** from the render-proxy server (`/loras`, `/sd-models`,
   `/samplers`, GET `/options`, …) so a *client* (Pool, CoPIA) knows **one address** for both "run
   the models" and "what does the render server have." This limits the **port/server surface the
   clients** deal with. Iris relays the info call; the render-proxy server answers.

These are **orthogonal and both true.** The gateway is NOT instead of the split, and it does NOT
pull render *work* back into Iris — Iris relays a few info GETs, nothing more. Render compute lives
entirely on the render-proxy server.

### 3a. The seam — where `neoforge_proxy` splits (from a live code read)

Today `neoforge_proxy` (inside Iris) does BOTH jobs. The split cuts it cleanly in half:

**MOVES OUT → the new render-proxy server** (everything render-owning):
- `submit_render` — the render POST + one-GPU guard (called from eye.py:1222)
- `acquire_gpu_slot` / `release_gpu_slot` / `_render_in_flight` — the GPU serialism invariant
  ([[project_iris_one_gpu_job_guard]] — this guard MUST move WITH render, it's what stops OOM)
- `refresh_recipes` / `apply_family_defaults` / `_build_recipe` / `_RECIPE_FIELD_MAP` — the whole
  `/options` family-defaults engine (the 107→12s fix); it belongs where render lives
- the render `SCOPES` (txt2img/img2img)

**STAYS IN → Iris** (shrinks to just the gateway half):
- `forward(path, method="GET")` + `_request` — the generic relay (neoforge_proxy.py:241/193)
- the info routes: `/sd-models`, `/loras` (live today) + the ones we add (`/samplers`, `/options`…)
- `active_url()` — but now points at the **render-proxy server**, not the render box directly

**Coupling is small:** only 3 render call sites in eye.py (1222 submit, 1316/1322 upscale slot),
all render-related, all moving together. After the split, Iris's own renders ALSO go through the
render-proxy server (Iris becomes just another client of it) — which is the clean end state:
render-proxy server = the ONE thing that talks sdapi; Iris = models + a thin info relay.

### 3b. Why the info gateway has NO async concern

The info GETs are fast (~ms to ~2s — the boot `/options` GET logs at 2.06s). Nothing pins a worker
for a render's ~12s, so a plain **blocking forward** is fine — no async pattern to build or maintain.
(Task #38's async concern was about *renders* holding Iris's event loop; since renders no longer go
*through* Iris as blocking work — they go to the render-proxy server — that concern is scoped to the
render-proxy server, not the info gateway.) Two info routes exist already
(`/sd-models`, `/loras`); each new one is a thin `forward(...)` + a `SCOPES` entry.

## 4. The lane model — one door, four consumers

Everything is `:1215`. A **lane** is a consumer + the stage(s) it needs + a `lane` tag:

| Lane | Consumer | Stage(s) | Endpoint today | Notes |
|---|---|---|---|---|
| `pool` | Pool | full chain (see/embed/text/sam3 + render) | `/run` | the existing lane |
| `copia-compose` | CoPIA | `text` (compose only) | `/compose` (exists!) | see §4a |
| `weave-embed` | Weave | `embed` | `/embed` (exists!) | see §5 — CPU option |
| `gitlex-embed` | git-lex | `embed` (code) | `/embed` | see §5 — CPU + code model |
| `info` | any | none (read-only) | `/neoforge/sdapi/v1/*` GET | §3 — passthrough, no models, no async |

**The lanes mostly already exist as endpoints.** `/compose`, `/embed`, and two info GETs
(`/sd-models`, `/loras`) are live. What's missing is (a) the `lane` tag threaded through so metrics
see per-consumer load, (b) the *model-placement* decision per lane (§5), and (c) the rest of the
read-only info GETs (§3). So this is less "build new lanes" and more "tag + decide placement + add
a few thin GET routes." **Note the `info` lane touches NO models** — it's out of the metrics core
(§1), it's just the single door for "what does the render server have."

## 4a. CoPIA Compose lane — a note on containment

CoPIA composing through Iris's `text` model is fine *mechanically* (`/compose` exists). But watch
the **containment boundary** ([[project_openiris_containment_boundary]]): Iris composes *resolved
briefs* — it must not grow CoPIA-specific chevron/soul-graph logic. If CoPIA's Compose lane needs
CoPIA-specific behavior, that belongs behind the pluggable adapter (the standalone-principle seam),
not in the generic compose path. The lane is fine; keep the specifics adapter-side.

## 5. The embedding-lane decision — the load-bearing catch

Research (sourced, 2026-07-12). **CPU-only embedders are real and viable.** But there is ONE
finding that turns this from a code choice into a *deployment* decision:

> **Your current `Qwen3-VL-Embedding-2B` (GPU/MLX) and the CPU-runnable `Qwen3-Embedding-0.6B`
> are DIFFERENT embedding spaces.** Same family name, different model, different foundation
> (Qwen3-VL vs Qwen3-text base), different native dims (2048 vs 1024). Their vectors are **NOT
> cosine-comparable** — even truncated to a shared dimension. Verified against both model cards +
> the VL paper. (There is no 2B *text* Qwen3-Embedding — the text family is only 0.6B/4B/8B.)

**Implication:** "keep one Qwen model across GPU and CPU" is only true if you run the **exact same
model + weights + pooling on both sides and re-embed the corpus.** You cannot mix VL-2B (GPU) with
0.6B-text (CPU) and get comparable vectors. This is the fork:

### DECISION 1 — embedding consistency vs per-lane quality/speed

**Option A — Qwen-family consistency (one space everywhere).**
Standardize on **Qwen3-Embedding-0.6B** for *both* GPU/MLX and CPU (llama.cpp GGUF, `--pooling last`
— load-bearing; default mean pooling gives wrong vectors). Re-embed the existing VL-2B corpus.
- ✅ One genuinely consistent space across GPU and CPU; strong quality (MTEB-Code 75.4); 32K context.
- ⚠️ Must re-embed everything currently in VL-2B. 0.6B on CPU via GGUF is heavier/slower than a
  33M small model — **probe throughput before committing** (no published CPU number exists).
  Text-only — loses VL-2B's image/screenshot/video embedding (only matters if a lane embeds non-text).

**Option B — best-per-lane CPU embedders (accept separate spaces).**
- *Weave (general):* **EmbeddingGemma-300m** (best small quality, eng-v2 ~69.7, <200MB quantized,
  purpose-built for CPU/edge) or **bge-small-en-v1.5** (lightest, fastembed's default).
- *git-lex (code):* **CodeRankEmbed** (137M, CoIR 60.1, 8K ctx) or **jina-embeddings-v2-base-code**
  (161M, ONNX published, 30 langs). **SFR-Embedding-Code-400M** if you want the quality ceiling.
- ✅ Faster + lighter on CPU per lane; best quality per task.
- ⚠️ Each lane is its own embedding space; re-embed per lane; no cross-lane vector comparability.

**My lean:** it depends on **whether cross-lane vector comparability is a real requirement.** If
Weave and git-lex vectors ever need to be compared to each other or to Pool's existing store →
**Option A** (Qwen-0.6B everywhere, re-embed once). If each lane's vectors only ever compare
*within* that lane (Weave searches Weave, git-lex searches git-lex) → **Option B** is faster and
lighter and there's no reason to force one model. My guess is git-lex (code) and Weave (prose) want
*different* models anyway, which pushes toward B — but this is Rob's call because it hinges on
whether these stores ever join.

### DECISION 2 — CPU runtime (once a model is picked)

Three tiers, concrete:
- **Static (Model2Vec/Potion)** — 100–500× faster, 20k+ sentences/sec on CPU, but a real retrieval-
  precision haircut. Good for dedup/clustering/tagging, NOT primary search.
- **Quantized-ONNX (the pragmatic fast path)** — **fastembed** (Qdrant; CPU-first ONNX, no PyTorch,
  ships bge/gte/e5/nomic) or **sentence-transformers `backend="onnx"`/`"openvino"` + int8**
  (best-documented CPU wins: ONNX int8 ~3×, OpenVINO int8 ~4×, <0.5% MTEB drop). **Benchmark on
  target hardware** — fastembed's speed win is platform-dependent and reportedly *loses* on Apple
  Silicon in some cases.
- **GGUF/llama.cpp** — the only Qwen3-Embedding-0.6B CPU path today, but generally the *slowest*
  pure-CPU option (Metal-first). Use Q8 not Q4 (Q4 costs 1–2 nDCG). Pick this only if Option A
  (Qwen consistency) wins Decision 1.

So the runtime follows the model: **Option A → GGUF/llama.cpp (probe speed first)**;
**Option B → fastembed or sentence-transformers ONNX/int8.**

---

## 6. Build order (proposed, gated on the decisions above)

**Metrics (Part A) — no decision needed, build now:**
1. `metrics.py` with the `stage()` context manager (reuse `memlog._append`).
2. Wrap the 4 eye.py entry points (`see_resident`, `embed`, `generate_text`, `segment`).
3. Thread a `lane` param from the endpoints (default `pool`); collect `stage_ms` into the `/run`
   envelope next to `stage_status`.
4. Optional `GET /metrics` summary. Bounce, verify a real batch writes rows, done.
   → This gives the 9B-vs-4B A/B numbers immediately, and it's pure-additive/read-only.

**The split (§3) — the architectural move (task #37):**
5. Stand up the **render-proxy server** as its own process/port. Move `submit_render` + the GPU
   guard + the `/options` recipe engine out of Iris into it (§3a). Iris's `neoforge_proxy` shrinks
   to the info-relay half; Iris's own renders become client calls to the render-proxy server.
   This is a coordinated cross-repo change — sequence it deliberately (guard moves WITH render, or
   the OOM invariant is briefly lost). Its own build doc/track; this spec just names the seam.
6. Info gateway routes — **buildable now, no gate.** Add the read-only GET routes callers actually
   need (`/samplers`, `/options`, etc.) as thin `forward(...)` calls next to the two that exist.
   No async, no models. Can land before OR after the split (just re-point `active_url()` when the
   render-proxy server exists).

**Embed / compose lanes (Part B):**
7. Embed lanes — **gated on Decision 1** (Rob's call: consistency vs per-lane). Then Decision 2
   (runtime) follows mechanically.
8. Compose lane — mostly exists; needs the `lane` tag + containment discipline (§4a).

---

## Open questions for the squad

1. **Decision 1** (Rob): do Weave/git-lex embeddings ever need to be comparable to each other or to
   Pool's store? Yes → Qwen-0.6B everywhere (re-embed once). No → best-per-lane CPU models.
2. **Task #38** priority — the async-forward is now a *prerequisite* for the render-passthrough
   lane, not just a nicety. Bump it?
3. Does the `lane` tag belong on the wire (each consumer declares its lane) or inferred by Iris
   from the endpoint? I lean **explicit on the wire** — self-describing, survives refactors.
4. `GET /metrics` — worth the small surface, or is the CSV enough? (Lean: CSV first, endpoint if
   we find ourselves grepping it constantly.)

---

*Grounding: eye.py/server.py line refs from a live code read (2026-07-12). Embedder claims sourced
to primary model cards + papers; MTEB numbers mix v1/v2 benchmark versions (directional across
versions). No published CPU throughput for Qwen3-Embedding-0.6B — probe before committing.*
