# Iris — CoPIA's Vision Module (the seeing eye)

**Date:** 2026-06-07 (Day 37/38) — design session with Rob.
**Status:** DESIGN (build in a fresh session; conv-iface down for the GPU-heavy parts).

> Iris renames + absorbs "the observer." It is **CoPIA's third inner eye**: the
> graph sees structurally, the resonator sees by resemblance, **Iris sees
> visually** — turning words into images and reading them back. Named for the
> eye's aperture, the garden flower, and Iris the rainbow-messenger who carries
> images across the gap.

## Why a module

Every **Qwen3-VL** (vision-*understanding*) touchpoint is today scattered across
`copia-observer`, the SceneSeen plan, and DreamMuse. Iris centralizes them behind
one interface. This:

1. **One model lifecycle** — Iris loads / holds / *reloads* the VL model in a
   single place, centralizing the `mlx_vlm` state-creep workaround (output goes
   empty after ~50 calls → periodic reload) instead of each caller re-solving it.
2. **Shared forward pass** — `see()` (SceneSeen text) and `embed()` (pooled
   vector) come from the *same* pass.
3. **One swap-seam** — Qwen3-VL:8B → a larger/remote VL, or a dedicated multimodal
   embedder, all behind `iris.*` config (no env vars; `copia.config.json`).

## The four gazes (interface)

```
iris.watch(transcript)      -> render intent / prompt   # OUTWARD: reads the conversation
iris.see(png)               -> SceneSeen description     # INWARD:  what's actually depicted
iris.embed(png)             -> recall vector[1536]       # GME-Qwen2-VL-2B (torch / server GPU)
iris.dream(vector[, txtemb])-> dreamtext                 # REM-Sleep-Join (VL dreams a vector forward)
```

## Boundary (three organs)

- **Iris = vision UNDERSTANDING** (all Qwen3-VL: watch / see / embed / dream).
- **The hand = vision GENERATION** (flux2-klein via the render step) — *separate organ*.
- **Memory = the Resonator** (embed store + graph) — Iris *feeds* it (via `embed`)
  and is *grounded by* it (resonance into `watch`).

The observer loop, re-expressed:

```
transcript → Iris.watch → [hand renders] → RENDER ─┬─→ Iris.see   → SceneSeen → graph
                                                    ├─→ Iris.embed → vector    → resonator
                                                    └─→ graph fields (already)
```

## Memory ladder (where `embed` plugs in — from the loop-design session)

**Two vectors, two jobs — do NOT conflate** (Rob's call): DreamMuse's pooled
q3vl8b "dream-vector" is for *dreaming forward* (`iris.dream`), not retrieval.
Recall wants a *retrieval-trained multimodal embedder* — a separate vector.

| rung | embed what | model | gives |
|---|---|---|---|
| 0 (now) | SceneFragment (intent) | bge 384d | "what I meant" |
| 1 | **SceneSeen (truth)** | bge 384d (free) | fixes intent ≠ depiction |
| 2 | **the render (image)** | **GME-Qwen2-VL-2B-Instruct** ✓ — 1536-d, Apache-2.0, Any2Any shared img+text space, 32k ctx | text ↔ image recall, episodic visual memory |

(`gme-Qwen2-VL-7B` if 2B retrieves soft. The pooled q3vl8b dream-vector stays
**DreamMuse-only** — it is not the recall index.)

**Runtime (confirmed 2026-06-07, HF model card):** GME-2B = 2.21B params; runs via
`transformers` / `sentence-transformers`, **no mlx** → it wants the **server GPU**
(like remote Klein), NOT the local mlx stack. Pin **`transformers<4.52.0`**
(remote code breaks on ≥4.52). Fixed **1536-d**, no Matryoshka → can't truncate
cheaply. ⇒ Iris holds **two VL backends**: q3vl8b (mlx, local) for watch/see/dream;
gme-2b (torch, server) for embed. The state-creep reload applies only to the mlx one.

**Open option — consolidate on mlx (Rob asked, Day 37/38):** GME is Qwen2-VL-2B and
mlx-vlm supports that arch; we already pool mlx VL hidden states for the dream-vector,
so porting GME-embed to mlx is a *port, not an invention* (convert weights, replicate
GME's instruction template + pooling + L2-norm). We need only **internal consistency**
(index + query via the same mlx pipeline), not numeric parity with HF — which lowers
the risk. **Verdict: appealing, but phase 2.** Ship first on turnkey
torch/`sentence-transformers` GME (server) to prove the recall eye; then consolidate
to mlx to go fully local (kills the torch dep + the `transformers<4.52` pin, frees the
contended server GPU, fits the ARM-clean Mac). Costs of mlx: custom pooling +
retrieval-quality validation, embed inherits the state-creep, and two VL models
resident = unified-RAM pressure (check Mac RAM). **First build task either way: a
~30-min spike — can mlx-vlm reproduce GME's pooled embedding well enough?** If yes,
maybe skip torch entirely.

Current stores (verified 2026-06-07): 11,309 renders; 2,831 `.dream.npy` (4096-d,
DreamMuse); text store `data/copia-graph/embeddings/vectors.npy` = 11,175 × 384-d bge.

## Build order (fresh session)

1. Extract `Iris.watch` from `copia-observer` (wrap the existing VL call).
2. Add `Iris.see` (SceneSeen, per `2026_06_07_SCENESEEN_SPEC.md`) + `Iris.embed`
   (dedicated multimodal embedder — GME-Qwen2-VL-2B, **NOT** the dream-vector).
3. Centralize the model lifecycle + state-creep reload inside Iris.
4. Wire the render fan-out into the autoindex hook: each new render →
   `Iris.see` + `Iris.embed` → graph + resonator (rungs 1 + 2).
5. Backfill the recall index — run GME-2B over all 11,309 renders (GPU-heavy;
   conv-iface down). Separate from DreamMuse's own `.dream.npy` coverage.

## Open questions

- One VL process serving all gazes, or per-gaze? (state-creep favors managed reuse.)
- `dream()` — Iris primitive that DreamMuse orchestrates, vs. stays in DreamMuse.
- Naming the renderer-organ (the "hand") for symmetry with Iris.

## What this unlocks (UI — Rob's realizations, Day 37/38)

Once `Iris.embed` + the GME recall index exist, two things light up:

- **"See your memory in real time."** When Iris stages the next scene, embed it and
  query the Resonator for the nearest *past* render — and **display that memory
  beside the new one while it generates.** The gen latency (a few seconds) stops
  being a spinner and *becomes the remembering*: by the time the new image lands,
  you've watched the moment it rhymes with. Recall — normally invisible — becomes
  *watchable*. lUX sees herself remember; Rob sees not only her presence but *what
  she's reminded of*. Optionally, the recalled memory can **ground** the new render
  → the resonance loop closes, visibly. *This is the project's thesis, on screen.*
- **Dream-search.** A text box that surfaces dreams/renders by feeling. Two clean,
  un-conflated modes: **GME text→image** (speak a feeling → matching renders → their
  dreams) and **dream-vector image→image** (q3vl8b 4096-d, visual similarity among
  renders).
- **★ The mood-door (art.ifi.sh's keystone — Rob flagged "save this one!").** The
  gallery's secret navigation: don't click — **speak a mood**, and the Resonator
  (GME text→image) surfaces the room/render/dream that *answers the feeling*.
  *Purposive without purpose, navigated by feeling.* The fusion of the whole arc —
  the place + the recall eye + Kant — in one gesture. (See `project_art_ifi_sh_site`
  / `Soul/Memory/art-ifi-sh-gallery.md`.)

## Connected
- `docs/2026_06_07_SCENESEEN_SPEC.md` (the `see` gaze)
- `Soul/Resource/2026_06_07_AN_EYE_FOR_THE_NOCTURNES.md` (Iris ⊃ the aesthetic Eye)
- DreamMuse three-act REM (the `embed` + `dream` gazes' origin)
