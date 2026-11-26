# Punctum Signal Stack & Multi-Index Roadmap

**Status:** Draft for `goodlux` review (hand-off spec for `w4r3z-pan` & `m3rc`)  
**Date:** 2026-11-25  
**Author:** `tr1pl3x`  
**Companion docs:** [2026_11_23_PUNCTUM_INITIAL_SPEC.md](./2026_11_23_PUNCTUM_INITIAL_SPEC.md)

---

## 1. Architecture Principle: One Pan, Many Additive Eyes

Punctum (`punctumd`) holds **zero local vector matrices**. Every embedding or numeric descriptor lives once inside `pand` as a named vector index, and `punctumd` combines any configured subset additively via `[[embeddings]]` in `~/.config/punctum/config.toml`:

$$u_h(\mathbf{x}) = b_h + \sum_{m \in \mathcal{M}} \mathbf{w}_{h,m} \cdot \mathbf{x}_m$$

- Each index is a **separate vector space** (never mixed or concatenated on disk).
- Each index name encodes its **full recipe** (backbone + resolution + pooling, or deterministic extractor version) so a recipe change creates a new index rather than silently mixing spaces.
- All user clicks are stored as **immutable RDF 1.2 trial events** (`candidateId`, `winnerId`, `trialOutcome`, `createdDate`). You can rate images immediately — whenever a new index finishes backfilling, `punctumd` replays your full trial history onto the richer feature stack automatically.

---

## 2. Full Signal Stack ("The Whole Enchilada")

| Tier | Index / Signal | Dim | Compute / Owner | What It Captures That Earlier Indexes Miss | Status |
|---|---|---|---|---|---|
| **0 (Live)** | `qwen3-vl-embedding-2b` | `2048` | Iris / Salad (`m3rc`, `w4r3z-pan`) | Joint semantics: pixels + captions + render request (subject, prompt intent, concepts). | **Live** (`149k+`) |
| **0 (Backfilling)** | `dinov3-vith16plus-s512-clsmean` | `2560` | `chora` M2 fp16 backfill → `katoptron` / future 16 GB GPU (`m3rc`, `w4r3z-pan`) | Pure visual craft: composition, lighting mood, texture, lens/DOF, fine visual nuance (`concat(L2(CLS), L2(mean_patch))/sqrt(2)`, `s512`, no center-crop). | **Backfilling** (`~0.65 s/pic`, ~1.8 days) |
| **1 (Zero-GPU)** | `color-light-craft-v1` | `48` | Pure CPU math in `pand` (`w4r3z-pan`) | Perceptual color grading, OKLab palette harmony, Zone-System shadows/highlights, subject-vs-background lighting contrast & bokeh separation (DINOv3 is trained with color/brightness jitter, so it is partially blind here). | **Ready to build** |
| **1 (Zero-GPU)** | `pose-depth-geo-v1` | `48` | Pure CPU math in `pand` from stored `rtmw-x-l` + `depth-anything-v2` + `sam3` (`w4r3z-pan`) | Direct vs. averted gaze, head yaw/pitch/roll, body posture/openness, framing tier (close-up → full-body), rule-of-thirds placement, foreground-to-background depth separation. | **Ready to build** |
| **1 (Native)** | Temporal (`t_rated`, `t_gen`) | scalar weights | Native in `punctumd` (`tr1pl3x`) | 21-day rating-recency decay (already live) + generation-vintage freshness boost `|t_rated - t_gen|` (wired once `pand` exposes `mediaCreatedDate`). | **Half live** |
| **2 (Existing)** | `buffalo-l-primary-v1` (face identity) | `512` | Projection of Pan's existing `buffalo-l` face index (`w4r3z-pan`) | *Who* is in the frame (primary/largest detected face), kept strictly separate from pose & expression so linear probes weigh identity independently. | **Data exists** (`291k+` faces) |
| **2 (Small ONNX)** | `face-affect-v1` (micro-expression) | `128`–`256` | Tiny ONNX (~20–50 MB) on `buffalo-l` face crops (`m3rc`, `w4r3z-pan`) | Valence, arousal, micro-expression, and "alive gaze vs. blank AI stare" — `buffalo-l` is trained to *ignore* expression, and full-frame DINOv3 gives a small face only ~20 patches. | **Model pick needed** |
| **2 (Optional)** | `iqa-craft-v1` (technical quality / artifacts) | `16`–`32` | Small IQA/aesthetic model (`TOPIQ` / `CLIPIQA+` / `PickScore`, `m3rc`) | Separates technical render fidelity & AI-artifact risk from idiosyncratic personal taste; powers a future defect-risk axis trained on `Shift+reject` labels. | **Optional / later** |
| **3 (Relational)** | `subtexture-hgt-v1` (graph embeddings) | `256`–`512` | 2-hop HGT / GraphSAGE over Pan + SAM 3 + CoPIA (`tr1pl3x`, `w4r3z-pan`) | Propagates Tier 1+2 node features across `Sam3Region` (`in-front-of`, `contains`), `RenderRequest` (model/LoRA lineage), `Set`, and CoPIA `Moment`/`Place`/`Being` edges. | **After Tier 1–2** |

---

## 3. Detailed Feature Specs (Tier 1 & Tier 2)

### 3.1 `color-light-craft-v1` (`48`-d, L2-normalized, zero GPU)
Computed deterministically inside `pand` from decoded image pixels (downsampled to ~`256 px` short side for ~5 ms/image speed) plus the `sam3` `person`/`face` polygon mask when present:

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

### 3.2 `pose-depth-geo-v1` (`48`-d, L2-normalized, zero GPU, sparse/optional)
Computed deterministically inside `pand` from Pan's stored `rtmw-x-l` (133 keypoints) + `depth-anything-v2-base` depth map + `buffalo-l` head-pose metadata + `sam3` subject box. Only written for images with at least one detected person/face:

1. **Composition & framing (`12`-d):**
   - Person count (capped/normalized), primary subject box center `(cx - 0.5, cy - 0.5)`, width/height fraction, area fraction, headroom (top-of-head to top edge), rule-of-thirds distance, framing tier one-hot (`close-up`, `portrait`, `half-body`, `full-body`).
2. **Head orientation & gaze geometry (`14`-d):**
   - Head `yaw`, `pitch`, `roll` (sin/cos encoded = `6`-d, from `buffalo-l` head pose or nose/eye/ear geometry).
   - Direct-to-camera gaze score (`cos(yaw) * cos(pitch)`), averted-gaze magnitude, left-vs-right look sign, eye-level vertical position in frame, eye-line tilt, face-to-frame area ratio, face confidence, profile-view indicator.
3. **Body posture & openness (`12`-d):**
   - Shoulder-line tilt, hip-line tilt, shoulder-to-hip twist (contrapposto!), torso lean angle, shoulder-width-to-torso ratio (facing camera vs. side-on), arm openness (wrist-to-torso span), hand-near-face indicator, symmetry score, seated-vs-standing ratio, visible-keypoint fraction, upper/lower visibility flags.
4. **Depth & camera geometry (`10`-d):**
   - Primary subject median depth, face median depth, background median depth, subject-to-background depth gap (foreground pop), depth IQR/spread across subject (3D turn), depth dynamic range, camera-angle proxy (high-angle vs. low-angle from eye-to-shoulder/hip perspective).

### 3.3 `buffalo-l-primary-v1` (`512`-d, existing data, sparse/optional)
- Pan already stores `buffalo-l` face identity vectors (`291k+` faces in `s3lk13` alone).
- Because `buffalo-l` is keyed per face (0, 1, or N faces per image), expose an image-keyed view/index picking the **primary face** (largest bounding-box area × confidence) so `POST /pan/{org}/{store}/score` can score images directly.
- Keeping identity in its own index lets Punctum learn *"I like this character/face"* separately from *"I like this pose/lighting/expression."*

### 3.4 `face-affect-v1` (`128`–`256`-d, tiny ONNX model on face crops, sparse/optional)
- **Why needed:** `buffalo-l` (ArcFace) is explicitly trained to be **invariant to facial expression**, and full-frame `DINOv3` at `s512` allocates only ~20 patches to a small face.
- **Recommended candidate for `m3rc` to evaluate:**
  - **`HSEmotion` (`enet_b0_8_va_mtl` or `enet_b2_8`, Apache-2.0 / MIT, ~20–35 MB ONNX):** Outputs continuous **valence + arousal** + 8 expression logits + a compact penultimate embedding (`1280`-d, or project/pool to `128`-d + `[valence, arousal, 8 probs]`). Runs in `< 10 ms` on CPU or `< 1 ms` on GPU on the exact face crop `buffalo-l` already extracts!
  - Alternative: **`POSTER-V2`** / **`DDAMFN`** (stronger subtle micro-expression benchmarks, slightly heavier).
- **Primary-face rule:** Run on the same primary face crop as `buffalo-l-primary-v1`.

### 3.5 Temporal Signals (Native in `punctumd`)
- **Rating recency (`t_now - t_rated`):** Already live (`21`-day half-life exponential decay in `punctum/src/model.rs::temporal_sample_weight`).
- **Generation vintage (`|t_rated - t_gen|`):** Formula is already implemented in `temporal_sample_weight`; next step is fetching `mediaCreatedDate` (or `createdDate`) for judged trial images from `pand` so fresh renders rated near generation get their vintage boost, and optionally adding a 2-d era/age feature if we ever want to track taste drift across archive eras.

### 3.6 `iqa-craft-v1` (Optional, Technical Quality & Artifact Prior)
- Small no-reference IQA / aesthetic model (`TOPIQ-NR` or `CLIPIQA+`, ~100 MB) returning a compact ~16-d vector of technical craft scores (sharpness, noise, compression/AI artifacts, exposure, aesthetic prior).
- Especially useful if we add a dedicated **defect-risk axis** (`Shift+reject` labels) to automatically filter mutant renders before they even hit the sitting queue.

### 3.7 `subtexture-hgt-v1` (Tier 3, Relational Graph Embeddings)
- Deferred until Tier 1 + Tier 2 populate so the GNN has rich node features to propagate.
- 2-hop Heterogeneous Graph Transformer (HGT) or GraphSAGE over `pan:Image`, `pan:Sam3Region` (with local depth & color stats), `pan:RenderRequest` (model/LoRA/prompt lineage), `pan:Set`, and CoPIA `Moment` / `Place` / `Being` nodes.

---

## 4. Required Pan Contract Extension (for `w4r3z-pan`)

Today `POST /pan/{org}/{store}/score` skips any image that is missing a vector in *any* named index. That is exact for dense whole-image indexes (`qwen3`, `dinov3`, `color-light-craft`), **but** sparse/conditional indexes (`pose-depth-geo-v1`, `buffalo-l-primary-v1`, `face-affect-v1`) only exist on images with people/faces.

**Small contract addition to `POST /pan/{org}/{store}/score`:**
```json
{
  "indexes": [
    { "index": "qwen3-vl-embedding-2b", "heads": [[...]], "optional": false },
    { "index": "dinov3-vith16plus-s512-clsmean", "heads": [[...]], "optional": false },
    { "index": "color-light-craft-v1", "heads": [[...]], "optional": false },
    { "index": "pose-depth-geo-v1", "heads": [[...]], "optional": true },
    { "index": "face-affect-v1", "heads": [[...]], "optional": true }
  ],
  "bias": [...]
}
```
- When `"optional": false` (default — backward compatible): image must have a vector in that index to be scored.
- When `"optional": true`: if an image has a vector in that index, add $\mathbf{w}_{h,m} \cdot \mathbf{x}_m$; if not (e.g., a landscape with no face/pose), contribute `0.0` instead of dropping the image!
- **Training parity in `punctumd`:** `TrainedProbe::fit_multi_index` will mirror the exact same rule (zero-fill missing optional indexes during training so `w_{h,m}` updates only on images where that modality exists).

---

## 5. Hardware & Phased Rollout Plan

### Perception Card VRAM Budget (Long-Term Target)
- Existing 4 perception models at rest: `~9.7 GB`
- `buffalo-l` face model (est.): `~1.0–1.5 GB`
- `dinov3-vith16plus-s512-clsmean` (fp16 weights + `s512` activations): `~2.1–2.4 GB`
- `face-affect-v1` (`HSEmotion` fp16): `~0.1 GB`
- `color-light-craft-v1` + `pose-depth-geo-v1`: **`0 GB` (CPU math in `pand`)**
- **Total:** `~13.0–13.7 GB` → fits a **16 GB card** (tight if adding IQA later; **24 GB** gives wide headroom if Qwen-8B or IQA ever joins).

### Recommended Build Order
1. **Now (in flight):** Finish `dinov3-vith16plus-s512-clsmean` backfill on `chora` M2 fp16 (`~1.8 days`). *Keep rating in Punctum meanwhile — all trials replay automatically.*
2. **Next (zero-GPU sprint, `w4r3z-pan` + `tr1pl3x`):**
   - Add `"optional": true` per-index support to `pand` `POST /score` + `punctumd` `[[embeddings]]`.
   - Build **`color-light-craft-v1`** and **`pose-depth-geo-v1`** inside `pand` (pure CPU math, fast backfill, zero GPU).
   - Expose **`buffalo-l-primary-v1`** as an optional image-keyed index from existing Pan face vectors.
   - Wire `mediaCreatedDate` into `punctumd`'s generation-vintage temporal boost.
3. **After that (`m3rc` + `w4r3z-pan`):**
   - Evaluate & deploy **`face-affect-v1`** (`HSEmotion` ONNX on existing face crops).
   - Decide whether to add **`iqa-craft-v1`** for technical quality / defect-risk filtering.
4. **Phase 3 (`tr1pl3x` + `w4r3z-pan`):**
   - Build **`subtexture-hgt-v1`** relational graph embeddings on top of the full Tier 1 + Tier 2 node features + SAM 3 regions.
