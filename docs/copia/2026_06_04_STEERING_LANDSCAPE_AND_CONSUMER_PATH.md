# Steering Landscape & CoPIA's Consumer Path

*Research, 2026-06-04 (Day 27). The consumer-side question §4c deferred: given our
three-axis steering data (`+toward` / `−away` / `~wish`, dual-authored, pick/reject),
how does it become better renders? Answer below. Private — CoPIA context lives here;
the squad Brief is the neutral landscape only.*

## TL;DR

The consumption path is a **ladder, and rung 1 needs zero training.** Our `+toward`/`−away`
words feed **SEGA at inference today**; our picks-vs-rejects feed a **Concept Slider LoRA** with
only ~6 pairs. We do NOT need 851K labels to start steering — the research validated the spec
instead of forcing a change, and our `~wish` axis is cleaner than anything the SOTA collects.

## Two worlds (cleanly separable)

**World 1 — LLM activation steering** (RhizoNymph's work). Inject vectors into the *transformer
residual stream* at `pre_attn`/`post_attn`/`post_mlp`. Vectors from contrastive pairs (RepEng:
mean activations of set-A minus set-B) or SAE decoder directions. RhizoNymph's contributions:
(a) a production **steering runtime** in a vllm fork (~2.7% overhead @ batch 32, fixed-size GPU
tables to preserve CUDA graphs, steering-config hash in the prefix-cache key, mixes steered +
unsteered in continuous batching); (b) the **manifold insight** ("Manifold Emotions Explorer"):
*linear* steering cuts a straight line through low-density dead space where no coherent output
lives; *manifold/pullback* steering routes along the data surface through intermediate centroids,
and **measurably wins** (their demo: Δ +0.219, "winner: manifold"). **All LLM-only** — operates on
language-model internals, not a diffusion renderer. Refs: repeng (vgel), TransformerLens, nnsight,
Anthropic Sonnet 4.5 card (eval-awareness suppression via steering).

**World 2 — Diffusion / image steering** (ours). Mature. Three rungs:

| Method | What | Our-data fit | Maturity |
|---|---|---|---|
| **SEGA** (semantic guidance, arXiv 2301.12247) | inference-time, **zero training**; steer toward/away from concepts inside classifier-free guidance; **add/subtract multiple concepts** | `+toward`/`−away` *words* map ~1:1 to SEGA terms — **the cheap immediate consumer** | mature, in `diffusers` |
| **Concept Sliders** (arXiv 2311.12092, `rohitgandikota/sliders`, Bau Lab) | a trained **LoRA** = one direction; from text OR **~4-6 image pairs** (before/after); composable/stackable; low-rank disentanglement avoids collateral attribute drift | **the bridge** — picks vs rejects = the image pairs → a "Rob's-taste" slider LoRA | mature |
| **Diffusion-DPO** (arXiv 2311.12908) | fine-tune the model directly on preference pairs (preferred vs rejected, same prompt); ELBO-based DPO objective, no separate reward model | exactly our pick/reject shape **but** used 851K pairs (Pick-a-Pic) — a few thousand is *underpowered* | mature, data-hungry |

**Reward models** — `PickScore` (CLIP-based, superhuman pref prediction), `HPSv2` (798K choices /
430K pairs), `ImageReward` (137K expert comparisons, 0-7 scoring w/ alignment+fidelity dims). Don't
need to *train* one; could *use* one to auto-score the corpus, or fine-tune on our labels later.

## The three insights that matter for CoPIA's spec

1. **Our three-axis `~wish` design was right; the field has nothing better.** SEGA does toward/away;
   *nobody* cleanly separates "present-want-more" from "absent-want-added." `~wish` is a cleaner
   signal than the SOTA collects. Consumer research **validated** §4c rather than changing it —
   exactly why we researched before collecting 6,000 reviews in a format we'd regret.
2. **The consumption path's rung 1 needs zero training.** `+toward`/`−away` → **SEGA at inference,
   today.** No model surgery, no dataset threshold. The data is useful *immediately*. We could feed
   steer-words into SEGA on the next render.
3. **RhizoNymph's manifold insight transfers as a *principle*, not code.** When we train a
   "Rob's-taste" Concept Slider from picks: don't average all picks into one centroid (linear →
   muddy void; the average of two good faces is often an uncanny non-face). Route through *clusters*
   of picked exemplars (manifold → coherent). Picks aren't one direction; they're a populated region.

## Honest gaps

- Steering **Flux's own activations** (World-1-on-Flux) — *nobody in any of this is doing it.* Flux
  is a transformer w/ a residual stream, so it's *possible*, but a research project, not a config.
  SEGA / Concept Sliders are the pragmatic substitutes that already work on diffusion.
- A few thousand labels: great for SEGA (~0 needed) and Concept Sliders (~6 pairs!), underpowered
  for full Diffusion-DPO (~100K+).

## Next-step menu (for CoPIA)

- **Rung 1 — SEGA from our words:** wire `+toward`/`−away` (and test `~wish` as added concepts) into
  the copia-render call. Works tonight, zero training. The fastest proof the data steers.
- **Rung 2 — Rob's-taste Concept Slider LoRA:** once we have a handful of picked/rejected pairs,
  train a slider from them (manifold-aware: cluster, don't average). Stack it in the LoRA tray.
- **Later — reward-model scoring:** run PickScore/HPSv2/ImageReward over the corpus for an
  auto-baseline, or fine-tune one on our dual-authored labels.

Refs: rhizonymph.com/blog/activation-steering · arXiv 2301.12247 (SEGA) · arXiv 2311.12092 +
github.com/rohitgandikota/sliders (Concept Sliders) · arXiv 2311.12908 (Diffusion-DPO) ·
ImageReward / PickScore / HPSv2.
