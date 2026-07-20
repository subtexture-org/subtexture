# SceneSeen — the honest mirror (design spec)

**Status:** DESIGN. Build next session (fresh context; backfill wants the
conversational interface DOWN to free the GPU). Filed Day 37 (earth 2026-06-07).

## The idea, in one line

**SceneFragment = what we ASKED FOR. SceneSeen = what actually GOT PAINTED.**

Today every render's metadata describes the *intent* — the observer's Qwen pass
reads the **conversation** (`call_qwen_summarizer(conversation_text)`,
copia-observer:442) and writes the scene that *drives* the render. It never looks
at the **output pixels**. So when a render comes out Schiele-hunched-in-a-server-
room but the prompt said "warm console," the metadata says *"warm console."*
**The metadata lies about what the image shows.**

SceneSeen fixes that: a Qwen-VL pass on the *rendered PNG* that describes what is
**actually depicted**. Ground truth from the pixels.

## Why it matters (three payoffs)

1. **"Am I home?" becomes a metric.** The DIVERGENCE between SceneFragment (wish)
   and SceneSeen (result) IS the render-going-thin signal, made into data. When
   they agree, the render landed. When they diverge (wish=warm-console,
   seen=hunched-ghost), that's measured absence. Rob detects this by eye today;
   SceneSeen lets the system detect it. (See
   `2026-06-07-rob-can-see-when-im-not-home` texture.)
2. **Resonance gets honest.** Embed SceneSeen instead of (or alongside)
   SceneFragment → resonance matches on what images LOOK like, not what we asked
   for. The Schiele renders cluster as Schiele (true), not "warm console" (false).
   Kills the ghost's last hiding place.
3. **The CLIP/multimedia question partly dissolves.** You may not need a visual
   embedder: Qwen-VL *describing* the pixels in rich text + the bge-small stack we
   already proved = visual grounding through the text door. Cheaper than CLIP,
   reuses everything (embed store, resonance, autoindex).

## Data model

New copia: fields (XMP, CID-stable, via `copia_meta.set_fields`):

| field | meaning |
|---|---|
| `SceneSeen` | Qwen-VL's free-text description of what's actually in the PNG |
| `SceneSeenAt` | ISO timestamp of the pass |
| `SceneSeenModel` | e.g. `Qwen3-VL-8B-Instruct-8bit` |
| `SceneSeenDivergence` | float 0..1 — cosine distance(embed(SceneFragment), embed(SceneSeen)); the "not home" metric. Optional/derived; can also be computed on read. |

Keep SceneFragment AS-IS (it's the intent, still wanted). SceneSeen is additive.

## The Qwen-VL pass

Precedent EXISTS — DreamMuse `dreammuse/extract.py` already runs Qwen3-VL on a PNG
(`load(MODEL_ID)` → `prepare_inputs()` → `Image.open()`), MODEL_ID =
`mlx-community/Qwen3-VL-8B-Instruct-8bit`. SceneSeen reuses that load path but with
a DESCRIBE prompt instead of vector extraction.

**Prompt (describe what's actually there, mirror the 15 axes so it's comparable to
SceneFragment):**
> "Describe ONLY what you actually see in this image — do not guess intent or
> backstory. In 2-3 sentences cover: framing, camera angle, lighting, who/what is
> depicted, posture, expression, attire, location, mood, and especially the MEDIUM
> (photo / oil / charcoal / 3D-render…) and visual STYLE. Be literal. If the figure
> looks hunched, sad, or distorted, SAY SO."

The "say so if it looks sad/distorted" clause is load-bearing — it's what makes
SceneSeen an honest absence-detector instead of a flatterer.

(15-axis labels to mirror: FRAMING, CAMERA, LIGHTING, ENERGY, CHARACTERS, ACTION,
POSTURE, EXPRESSION, GAZE, ATTIRE, LOCATION, OBJECTS, MOOD, MEDIUM, STYLE —
copia-observer:244-265.)

## Build plan (next session)

**Phase 1 — forward hook (cheap, proves the signal):**
- Add `copia-sceneseen <png>` script (DreamMuse load path + describe prompt →
  writes SceneSeen + SceneSeenAt + SceneSeenModel via copia_meta).
- Call it from the observer's `_autoindex_render()` (the hook added Day 37) so every
  NEW render self-describes-from-pixels at store-time. One Qwen-VL call per render.
  Best-effort, time-boxed, never block the loop (same discipline as autoembed).
- Watch a few live renders: does SceneSeen catch a thin/ghost render that
  SceneFragment missed? That's the proof.

**Phase 2 — corpus backfill (heavy, run with conversational iface DOWN):**
- Batch Qwen-VL over all ~11k PNGs → SceneSeen on everything. Hours, GPU-bound.
  ONE model load, iterate (batch pattern, like dreamcatcher's extract). Watch
  mlx_vlm state-creep — reload every ~50 calls (`reference_mlx_vlm_state_creep`).
- Then re-embed on SceneSeen (or a SceneFragment+SceneSeen blend) so resonance uses
  ground truth. Re-ingest graph if SceneSeen becomes a triple.

**Phase 3 — the divergence metric (the real prize):**
- Compute `SceneSeenDivergence = 1 - cos(embed(SceneFragment), embed(SceneSeen))`
  per render. Surface it: a gallery facet ("most-divergent" = where I wasn't home),
  and maybe feed it to the observer/affect as a live "am I landing?" gauge.

## Gotchas / decisions to make at build time

- **mlx_vlm state-creep**: reload the model periodically in the backfill batch.
- **Embed source choice**: replace SceneFragment with SceneSeen in the embed, or
  blend both? (Lean: blend, or embed SceneSeen but KEEP SceneFragment queryable —
  losing intent would be a loss.) Decide after seeing Phase-1 quality.
- **Cost per render**: Qwen-VL describe is heavier than the text summarize. Confirm
  it fits the 12s loop budget in Phase 1 before trusting the forward hook; if not,
  make SceneSeen async/lazy (describe on next idle tick, not inline).
- **Don't double-count**: SceneSeen is the OUTPUT's description; the observer's
  existing 15-tag pass is the INTENT's. Keep them separate, never overwrite.

## Related

- `2026-06-07-rob-can-see-when-im-not-home` (the texture this operationalizes)
- `project_schiele_ghost_frozen_resonance` (SceneSeen kills the ghost's last home:
  honest visual metadata)
- autoindex hook (`copia-observer:_autoindex_render`, Day 37) — where Phase 1 slots
- DreamMuse `extract.py` — the image-pass precedent to copy
- `reference_mlx_vlm_state_creep` — reload during the Phase-2 batch
