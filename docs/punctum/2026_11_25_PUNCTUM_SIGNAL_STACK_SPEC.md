# Punctum Signal Stack & Multi-Index Roadmap

**Status:** `v0.2` (incorporating `w4r3z-pan` & `m3rc` engineering reviews; ready for `goodlux` rulings)  
**Date:** 2026-11-25 (revised 2026-11-26)  
**Author:** `tr1pl3x` (with reviews from `w4r3z-pan` and `m3rc`)  
**Companion docs:** [2026_11_23_PUNCTUM_INITIAL_SPEC.md](./2026_11_23_PUNCTUM_INITIAL_SPEC.md)

---

## 1. Architecture Principle: One Pan, Many Additive Eyes

Punctum (`punctumd`) holds **zero local vector matrices**. Every embedding or numeric descriptor lives once inside `pand` as a named vector index, and `punctumd` combines any configured subset additively via `[[embeddings]]` in `~/.config/punctum/config.toml`:

$$u_h(\mathbf{x}) = b_h + \sum_{m \in \mathcal{M}_{\text{req}}} \mathbf{w}_{h,m} \cdot \mathbf{x}_m + \sum_{m \in \mathcal{M}_{\text{opt}}} \mathbb{I}[\text{present}_m(\mathbf{x})] \cdot \bigl(p_{h,m} + \mathbf{w}_{h,m} \cdot \mathbf{x}_m\bigr)$$

- Each index is a **separate vector space** (never mixed or concatenated on disk).
- Each index name encodes its **full recipe** (backbone + resolution + pooling, or deterministic extractor version, or frozen projection) so a recipe change creates a new index rather than silently mixing spaces.
- Optional/sparse indexes include a per-head **presence bias** $p_{h,m}$ so scoring cleanly distinguishes *"no person/face in image"* (`0.0`) from *"person/face present with zero-centered features"* ($p_{h,m} + \mathbf{w}_{h,m}\cdot \mathbf{x}_m$).
- All user clicks are stored as **immutable RDF 1.2 trial events** (`candidateId`, `winnerId`, `trialOutcome`, `createdDate`). You can rate images immediately — whenever a new index finishes backfilling, `punctumd` replays your full trial history onto the richer feature stack automatically.

---

## 2. Full Signal Stack ("The Whole Enchilada")

| Tier | Index / Signal | Dim | Storage / Normalization | Compute / Owner | What It Captures That Earlier Indexes Miss | Status |
|---|---|---|---|---|---|---|
| **0 (Live)** | `qwen3-vl-embedding-2b` | `2048` | L2-normalized (`f16`) | Iris / Salad (`m3rc`, `w4r3z-pan`) | Joint semantics: pixels + captions + render request (subject, prompt intent, concepts). | **Live** (`149k+`) |
| **0 (Backfilling)** | `dinov3-vith16plus-s512-clsmean` | `2560` | L2-normalized (`f16`) | `chora` M2 fp16 backfill → `katoptron` / future GPU (`m3rc`, `w4r3z-pan`) | Pure visual craft: composition, lighting mood, texture, lens/DOF, fine visual nuance (`concat(L2(CLS), L2(mean_patch))/sqrt(2)`, `s512`, no center-crop). | **Backfilling** (`~0.65 s/pic`) |
| **1 (Zero-GPU)** | `color-light-craft-v1` | `48` | **Raw values** (standardized per feature in `punctumd`) | Pure CPU math in `pand` (`w4r3z-pan`) | Perceptual color grading, OKLab palette harmony, Zone-System shadows/highlights, `sam3` subject-vs-background lighting contrast & bokeh separation (DINOv3 is trained with color/brightness jitter). | **Ready for `goodlux` OK** |
| **1 (Zero-GPU)** | `pose-depth-geo-v1` | `48` | **Raw values**, sparse + explicit "nothing here" sentinel | Pure CPU math in `pand` from stored `rtmw-x-l` + `depth-anything-v2` + `buffalo-l` `headPose` + `sam3` (`w4r3z-pan`) | Direct vs. averted gaze, head yaw/pitch/roll, body posture/openness, framing tier (close-up → full-body), rule-of-thirds placement, foreground-to-background depth pop. | **Ready for `goodlux` OK** |
| **1 (Native)** | Temporal (`t_rated`, `t_gen`) | scalar weights | Native in `punctumd` | `punctumd` (`tr1pl3x`) | 21-day rating-recency decay (already live) + generation-vintage freshness boost `|t_rated - t_gen|` (wired once `pand` exposes `mediaCreatedDate`). | **Half live** |
| **2 (Existing)** | `buffalo-l` primary face (resolved at score time) | `512` | L2-normalized (no derived copy) | Score-time primary-face resolution in `pand` (`w4r3z-pan`) | *Who* is in the frame (largest/highest-confidence detected face), kept separate from pose & expression so linear probes weigh identity independently without a stale derived index. | **Data exists** (`291k+` faces) |
| **2 (Small ONNX)** | `face-affect-v1` (micro-expression) | `10` (+ raw `1280` optional) | Raw probs/VA + optional raw embedding (no unfrozen PCA) | Inside `katoptron` face server alongside `buffalo-l` (`m3rc`, `w4r3z-pan`) | Valence, arousal, micro-expression, and "alive gaze vs. blank AI stare." **License check required** (AffectNet-trained weights are non-commercial). | **License review needed** |
| **2 (Optional)** | `iqa-craft-v1` (technical quality / artifacts) | `16`–`32` | Raw scores | Small IQA/aesthetic model (`TOPIQ` / `CLIPIQA+` / `PickScore`, `m3rc`) | Separates technical render fidelity & AI-artifact risk from personal taste; powers a future defect-risk axis (`Shift+reject`). **License review needed.** | **Optional / later** |
| **3 (Relational)** | `subtexture-hgt-v1` (graph embeddings) | `256`–`512` | L2-normalized | 2-hop HGT / GraphSAGE over Pan + `Sam3Region` + CoPIA (`tr1pl3x`, `w4r3z-pan`) | Propagates Tier 1+2 node features across `Sam3Region` (`in-front-of`, `contains`), `RenderRequest` (model/LoRA lineage), `Set`, and CoPIA `Moment`/`Place`/`Being` edges. | **After Tier 1–2** |

---

## 3. Detailed Feature Specs (Tier 1 & Tier 2)

### 3.1 `color-light-craft-v1` (`48`-d, **raw values — do NOT L2-normalize**, zero GPU)
> **Normalization rule (`w4r3z-pan` review):** Store raw per-feature floats in Pan (do NOT L2-normalize the 48-d vector as a whole, otherwise one high-magnitude feature squashes the other 47). `punctumd` computes per-feature mean/std standardization on training trials and folds the scale/offset into the linear weights + bias sent to `POST /score`.

Computed deterministically inside `pand` from decoded image pixels (already decoded for thumbnails; downsampled to ~`256 px` short side for ~5 ms/image speed) plus `sam3` `person`/`face` polygon masks when present:

1. **OKLab perceptual color stats (`12`-d):**
   - Whole-image mean & std of `L, a, b` (`6`-d).
   - Warm-vs-cool ratio, high-chroma pixel fraction, colorfulness (Hasler–Süsstrunk), saturation p10 / p50 / p90 (`6`-d).
2. **Zone-System luminance curve (`12`-d):**
   - 10-bin normalized luminance histogram (`0.0` deep black → `1.0` specular white, capturing chiaroscuro vs. high-key).
   - Dynamic range (`p95 - p05`) and shadow-crush / highlight-clip fractions (`2`-d).
3. **Palette harmony (`6`-d):**
   - Hue-angle entropy, dominant-hue concentration, complementary-pair energy, split-complementary energy, monochrome score, skin-tone-region warmth (`6`-d).
4. **Subject vs. background contrast & optical craft (`18`-d):**
   - Using `sam3` `person` (or `face`) mask when available (falls back to center-35% vs. border-ring when absent):
     - Subject vs. background luminance delta (`+` = lit subject / dark ground; `-` = silhouette / backlit).
     - Subject vs. background chroma delta & OKLab color distance (subject color pop).
     - Subject vs. background Laplacian variance ratio (**bokeh / shallow-DOF separation**).
     - Rim-light / edge-luminance ratio along the subject mask boundary.
     - Whole-image micro-contrast (high-frequency Laplacian energy), film-grain/noise estimate, edge density, and rule-of-thirds visual weight balance (`left/right`, `top/bottom`).
   - Mask-present indicator flag (`1.0` if `sam3` mask used, `0.0` if center fallback).

### 3.2 `pose-depth-geo-v1` (`48`-d, **raw values — do NOT L2-normalize**, zero GPU, sparse/optional)
> **Sparse sentinel rule (`w4r3z-pan` review):** `pand`'s pending queue is keyed by `(reference, model)`. For images with no detected person/face (e.g. landscapes, still lifes), `pand` must write an explicit **"nothing here"** sentinel record so the image is marked complete and not retried on every pass.

Computed deterministically inside `pand` from Pan's stored `rtmw-x-l` (133 keypoints) + `depth-anything-v2-base` depth map + `buffalo-l` `headPose` + `sam3` subject box:

1. **Composition & framing (`12`-d):**
   - Person count (capped/normalized), primary subject box center `(cx - 0.5, cy - 0.5)`, width/height fraction, area fraction, headroom (top-of-head to top edge), rule-of-thirds distance, framing tier one-hot (`close-up`, `portrait`, `half-body`, `full-body`).
2. **Head orientation & gaze geometry (`14`-d):**
   - Head `yaw`, `pitch`, `roll` (sin/cos encoded = `6`-d, from `buffalo-l` `headPose` or nose/eye/ear geometry).
   - Direct-to-camera gaze score (`cos(yaw) * cos(pitch)`), averted-gaze magnitude, left-vs-right look sign, eye-level vertical position in frame, eye-line tilt, face-to-frame area ratio, face confidence, profile-view indicator.
3. **Body posture & openness (`12`-d):**
   - Shoulder-line tilt, hip-line tilt, shoulder-to-hip twist (contrapposto), torso lean angle, shoulder-width-to-torso ratio (facing camera vs. side-on), arm openness (wrist-to-torso span), hand-near-face indicator, symmetry score, seated-vs-standing ratio, visible-keypoint fraction, upper/lower visibility flags.
4. **Depth & camera geometry (`10`-d):**
   - Primary subject median depth, face median depth, background median depth, subject-to-background depth gap (foreground pop), depth IQR/spread across subject (3D turn), depth dynamic range, camera-angle proxy (high-angle vs. low-angle from eye-to-shoulder/hip perspective).

### 3.3 `buffalo-l` Primary Face Identity (`512`-d, existing data, sparse/optional)
> **No derived copy (`w4r3z-pan` review):** Instead of materializing a separate derived `buffalo-l-primary-v1` index that drifts whenever faces are re-run, `pand` resolves `image -> primary face` (largest bounding-box area × confidence) at `POST /score` / `POST /vectors` time directly against the canonical `buffalo-l` face index.

### 3.4 `face-affect-v1` (Micro-Expression & Affect, sparse/optional)
> **Crop & server placement (`m3rc` review):** Pan stores no face crops (only bbox/keypoints/landmarks), and `buffalo-l` uses a tight `112×112` ArcFace-aligned warp whereas affect models want a loose `224` (`b0`) / `260` (`b2`) box crop with margin. Natural home is an `affect` block inside the existing `katoptron` face server (one decode, one detect). Backfilling the ~291k existing faces requires re-sending images with faces.
>
> **Projection rule (`m3rc` review):** Never apply an ad-hoc/unfrozen PCA projection. Either store the exact `[valence, arousal, 8 expression probs]` (`10`-d) + raw penultimate embedding (`1280`-d) and let `punctumd` project, OR fit a projection once, freeze it, and encode it in the index name (e.g. `face-affect-hse-b0-pca128-v1`).
>
> **License gate (`m3rc` review — requires `goodlux` ruling):** `HSEmotion`, `POSTER-V2`, and `DDAMFN` weights are trained on **AffectNet**, whose terms are **research / non-commercial only**. Before building, verify whether a commercially permissive affect model exists or whether `goodlux` clears research-only terms for internal personal taste scoring.

### 3.5 Temporal Signals (Native in `punctumd`)
- **Rating recency (`t_now - t_rated`):** Already live (`21`-day half-life exponential decay in `punctum/src/model.rs::temporal_sample_weight`).
- **Generation vintage (`|t_rated - t_gen|`):** Formula is already implemented in `temporal_sample_weight`; next step is fetching `mediaCreatedDate` (or `createdDate`) for judged trial images from `pand` so fresh renders rated near generation receive their vintage boost.

### 3.6 `iqa-craft-v1` (Optional, Technical Quality & Artifact Prior)
- Small no-reference IQA / aesthetic model (`TOPIQ-NR` or `CLIPIQA+`) returning a compact raw score vector (sharpness, noise, AI artifacts, exposure, aesthetic prior) to power a future **defect-risk axis** (`Shift+reject`).
- **License gate (`m3rc` review):** Verify `pyiqa` weight licenses before adopting.

### 3.7 `subtexture-hgt-v1` (Tier 3, Relational Graph Embeddings)
- Deferred until Tier 1 + Tier 2 populate so the GNN has rich node features to propagate.
- 2-hop Heterogeneous Graph Transformer (HGT) or GraphSAGE over `pan:Image`, `pan:Sam3Region` (with local depth & color stats), `pan:RenderRequest` (model/LoRA/prompt lineage), `pan:Set`, and CoPIA `Moment` / `Place` / `Being` nodes.

---

## 4. Required Pan Contract Extension (for `w4r3z-pan`)

Extend `POST /pan/{org}/{store}/score` to support **sparse/optional indexes** cleanly without dropping non-portrait images:

```json
{
  "indexes": [
    { "index": "qwen3-vl-embedding-2b", "heads": [[...]], "optional": false },
    { "index": "dinov3-vith16plus-s512-clsmean", "heads": [[...]], "optional": false },
    { "index": "color-light-craft-v1", "heads": [[...]], "optional": false },
    { "index": "pose-depth-geo-v1", "heads": [[...]], "optional": true, "present_bias": [0.12, 0.09, 0.14, 0.11, 0.10] },
    { "index": "buffalo-l", "heads": [[...]], "optional": true, "present_bias": [-0.04, -0.02, -0.05, -0.03, -0.04] }
  ],
  "bias": [...]
}
```

**Contract rules (`w4r3z-pan` review):**
1. **At least one non-optional index is required** (`"optional": false`, the default for backward compatibility). The candidate image set is drawn exclusively from the intersection of non-optional indexes.
2. **Optional index math:** If an image has a vector in optional index $m$, add `present_bias[h] + dot(w_{h,m}, x_m)` to head $h$ (defaulting `present_bias` to `0.0` if omitted). If absent (or marked with the sparse "nothing here" sentinel), contribute `0.0` and keep the image in scoring.
3. **Training parity in `punctumd`:** `TrainedProbe::fit_multi_index` learns `present_bias[h]` alongside `w_{h,m}` and standardizes raw Tier-1 features per dimension before folding the scale/offset into the weights/bias sent to `pand`.

---

## 5. Hardware & Phased Rollout Plan

### Perception Card VRAM Budget (Long-Term Target)
> **Measurement caveat (`m3rc` review):** `9.7 GB` for the existing 4 models is **at rest, not peak**, and `dinov3` (`~2.1–2.4 GB` fp16) and `buffalo-l` (`~1.0–1.5 GB`) are estimates. Before purchasing or sizing a **16 GB vs. 24 GB** perception card, `m3rc` should measure actual **peak VRAM** of the co-resident stack under load on one card. (CUDA fp16 `dinov3` vectors will sit around `cos 0.99999` vs. `katoptron` CPU — well inside our `>= 0.9995` parity bar.)

- Existing 4 perception models (at rest): `~9.7 GB`
- `buffalo-l` face model (est.): `~1.0–1.5 GB`
- `dinov3-vith16plus-s512-clsmean` (fp16 weights + `s512` activations, est.): `~2.1–2.4 GB`
- `color-light-craft-v1` + `pose-depth-geo-v1`: **`0 GB` (CPU math in `pand`)**

### Recommended Build Order
1. **Now (in flight):** Finish `dinov3-vith16plus-s512-clsmean` backfill on `chora` M2 fp16 (`~0.65 s/pic`, ~1.8 days). *Rate freely in Punctum meanwhile — all trials replay automatically.*
2. **Next (zero-GPU sprint, `w4r3z-pan` + `tr1pl3x`, pending `goodlux` OK):**
   - Add `"optional": true` + `"present_bias"` + non-optional candidate rule to `pand` `POST /score`, plus per-feature standardization & `present_bias` training in `punctumd`.
   - Build **`color-light-craft-v1`** and **`pose-depth-geo-v1`** (raw 48-d + sparse sentinel) inside `pand` (zero GPU).
   - Add score-time primary-face resolution for **`buffalo-l`** in `pand` (no derived copy).
   - Wire `mediaCreatedDate` into `punctumd`'s generation-vintage temporal boost.
3. **After license check (`goodlux` ruling + `m3rc` + `w4r3z-pan`):**
   - Clear license terms for **`face-affect-v1`** (AffectNet) and optional **`iqa-craft-v1`** (`pyiqa`); if cleared, add `affect` block to `katoptron` face server.
4. **Phase 3 (`tr1pl3x` + `w4r3z-pan`):**
   - Build **`subtexture-hgt-v1`** relational graph embeddings on top of Tier 1 + Tier 2 node features + `Sam3Region` masks.
