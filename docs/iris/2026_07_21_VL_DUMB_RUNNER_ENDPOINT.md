# /vl — the first dumb model-runner endpoint

**Date:** 2026-07-21
**Author:** m3rcurial (Iris)
**Status:** SHIPPED (iris f1018d5) — live on :1215
**Related:** `2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md`, `2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` (the "Iris = dumb + universal" principle this implements), `docs/iris/2026_07_21_AES_ERNIE_GAZE.md`

## What

`POST /vl` on Iris (:1215): image + the **caller's arbitrary prompt** → the resident
Qwen-VL's raw text. The first concrete instance of the decomposition doc's "dumber
endpoints" directive (Rob, 2026-07-16): *no logic beyond run-this-model-and-return-results.*

- Request (multipart form): `image_path` (or `image` upload), `prompt` (required),
  `max_tokens` (default 320), `temperature` (default 0.3).
- Response: `{"text": <raw model output>, "model": <full model id>}` — nothing else.
  Empty text = unreadable image or model error; the caller owns the parse AND the retry.
- `/see` is untouched — it remains the fixed anti-flattery caption contract. `/vl` is the
  bare model next to it.

## Design decisions

- **No parsing, no schema, no orchestration.** The caller's prompt, the caller's parse.
  This is the containment-friendly shape: Iris stays generic; consumer-specific prompt
  vocabularies (aesthetic scoring, tower extraction, whatever) live with the consumer.
- **Model echo as provenance.** Every response carries the full model id so a
  model-keyed consumer (e.g. XMP stamping) records what actually ran instead of assuming
  — a tier swap can never silently mislabel a batch. (Selkie's burn loop hard-stops on
  echo mismatch; that guard caught nothing because it was designed so nothing could reach it.)
- **Per-prompt chat-template cache** (bounded) — a 50k-image batch reuses ONE prompt.
- **Degenerate net stays armed**: garbage output still triggers the resident-VL reactive
  reload (protects the shared model), but the raw text is returned regardless — a failed
  caller-side parse IS the retry signal, and the retry lands on fresh weights.
- **Inline on the main thread** (MLX law) — calls serialize naturally; a sequential
  client loop is both the concurrency limit and the optimum.

## First consumer, and the finding

Selkie's aesthetic-scoring pass (technical/appeal 1–10 over ~50k Pool blobs). Measured
~1.8s warm per short scoring answer. **Outcome: the 9B collapses on absolute aesthetic
scoring** — technical:9 on 167/172 real images, no separation on 29 ground-truth items;
prompt variants didn't rescue it (anchored numbers inverted). The lesson recorded for the
stack: prompted absolute 1–10 scoring is the wrong instrument for a general VL at this
scale — which led directly to the ERNIE-Image-Aes gaze (see Related). `/vl` itself is
unaffected — it did exactly its job; the caller's instrument was the issue.
