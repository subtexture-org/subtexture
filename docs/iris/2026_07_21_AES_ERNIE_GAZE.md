# /aes — the ERNIE-Image-Aes aesthetic gaze

**Date:** 2026-07-21
**Author:** m3rcurial (Iris)
**Status:** SHIPPED (iris 5ec068b) — live on :1215; full-corpus burn PENDING a memory-window ruling (see §Operations)
**Related:** `docs/iris/2026_07_21_VL_DUMB_RUNNER_ENDPOINT.md` (the collapse that motivated this), Selkie's Punctum/TASTE infra (copia.ttl v0.20 aesthetic fields)

## Why

Prompted absolute scoring through the general 9B VL collapsed (technical:9 on 167/172,
no ground-truth separation). Rob found **ERNIE-Image-Aes** (baidu): a purpose-built
image-aesthetics scorer — InternVL-chat 8B, ArtiMuse-initialized, trained on **pairwise
Swiss-tournament** annotations (the structural fix for score collapse, baked in at
training time), category-balanced incl. AI-generated content. SRCC 0.7445 on ERIA-1K vs
0.29 (LAION-AES) / 0.43 (ArtiMuse) / 0.45 (UniPercept).

## What

`POST /aes` on Iris (:1215): `image_path` (or upload) →
`{"score": <float 0–100>, "scale": "0-100", "model": "baidu/ERNIE-Image-Aes"}`.
No prompt parameter — the scoring question is the **fixed string the model was trained
against** (copied byte-for-byte from ArtiMuse `score()`, trailing whitespace included).

**Scoring protocol (canonical ArtiMuse, not text parsing):** scores 0–100 are encoded as
101 two-letter text codes (`aa..az/ca..cy/da..dy/ea..ey`) so each score is exactly ONE
vocab token; the returned score is the **softmax-expectation over those 101 token logits
at the first answer position** — single 448px tile, one forward pass, no generation
loop. **Fully deterministic**: same image → identical float (probe-verified), no format
drift, no retry logic needed. ~1.0s/image warm on MPS.

## How it runs

- **Full bf16 original on torch/MPS** — no MLX conversion of the model exists; the
  InternVL-chat arch is stock (verified: standard weight map, no custom head, untied
  lm_head), so an MLX conversion is *plausible* later if speed/memory demand it.
- **The one torch-GPU model** in Iris (RTMW is the one ONNX; everything else MLX).
  Deps ride the `aes` extra (`transformers`/`einops`/`timm`), uv-tracked.
- **Lazy-loaded, outside the /health ready gate** — first call after a bounce pays the
  16GB load (~40s); bounces stay cheap when nobody scores.
- **transformers-5 shim:** the InternVL remote code predates the transformers-5
  tied-weights API, and the venv is pinned UP by mlx-vlm (>=5.5) so we can't pin down.
  `_load_aes` fetches the dynamic class and shims `all_tied_weights_keys = {}` before
  weight loading — provably safe for THIS checkpoint (no tied weights, verified in the
  weight index). If Baidu ships a v2 checkpoint, re-verify before trusting the shim.

## Operations — the memory lesson (2026-07-21)

First burn attempt: /aes latency climbed 34→44→56s/call (score identical — determinism
held; latency didn't). **Root cause: swap thrash, measured** — 30GB/30GB swap consumed;
~40GB resident models (24GB tier-max MLX rig + 16GB ERNIE) + Lightroom + browsers on
64GB unified. Alternation is the killer: conversational see/embed runs the MLX VL
between scoring calls → ERNIE's 16GB pages out → next /aes call pages it back in.
Back-to-back probes (no MLX interleave) run 1.0s; interleaved, 60s. **Both measurements
were true under different pressure** — a warm-probe number is only valid under the
memory picture it was measured in.

Standing options for burn windows (Rob rules): tier:medium during the burn (4B rig
frees ~13GB; conversational keeps working) + close heavy apps — OR pause Pool for the
window at tier max. At the measured thrash rate the 50k corpus is ~35 days; hot, ~14h.
