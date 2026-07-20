# HY-Motion text→motion→OpenPose spike — handoff for Iris

**2026-06-16. Author: spaceGOAT (with pleeb). Status: SPIKE SUCCESSFUL — full
pipeline runs locally on Mac, end to end.** This is a learning/handoff doc for
sylkie-lux to dial into CoPIA's Iris eye once the Moment Pipeline lands. It is
NOT yet production code — it's a working scratch spike + the gotchas to skip.

## What it does

Turns a text prompt into **OpenPose neon-skeleton frames** (the conditioning
input for ControlNet / AnimateDiff pose-guided video gen):

```
"a person waves hello with their right hand"
  → Qwen3-8B (MLX, local mlx_lm.server)         rewrite + duration estimate
  → HY-Motion-1.0-Lite DiT (Mac CPU)            → SMPL-H motion (.npz)
  → WoodenMesh forward-kinematics (in-repo)     → 52 3D joints / frame
  → npz_to_openpose.py                          → OpenPose frames(.png) + keypoints(.json)
  ─────────── SPIKE ENDS HERE (everything above is PROVEN) ───────────
  → [NOT PROVEN: ControlNet/AnimateDiff]        → rendered character video
```

**SCOPE — read this before building on it (corrected Day 28 after Selkie's
catch):** the spike PROVES text → motion → OpenPose frames (PNG + BODY_25 JSON)
+ a neon-skeleton mp4. It does **NOT** prove the pose→image link. No posed
character was ever rendered through ControlNet here — that arrow is the INTENDED
downstream, built COLD by whoever wires it. "ControlNet-ready" below means the
frames are valid BODY_25 conditioning input, NOT that conditioning was run.
**The pose→character step is BLOCKED on Klein today** — investigated Day 28
(see "Pose→character conditioning: investigated" section below for full
receipts). Short version: no Klein-native OpenPose ControlNet exists as a
downloadable model; the working paths are FLUX.2-dev CN, SDXL-pose→i2i-Klein, or
Klein reference/LoRA. Ship the skeleton mp4 as the today-win; treat
CN-conditioning as its own scoped build.

Proven: generated a real 2-second wave, frames are clean OpenPose BODY_25,
ControlNet-conditioning-shaped. First movement kept at
`repolex-ai/hy-motion-spike/first-movement/`.

## Models used

| Role | Model | Format | Size | Notes |
| :-- | :-- | :-- | :-- | :-- |
| Motion DiT | `tencent/HY-Motion-1.0` → `HY-Motion-1.0-Lite` (0.46B) | PyTorch ckpt | 1.7GB | the motion generator. Standard 1.0B also exists |
| Rewrite/duration LLM | `mlx-community/Qwen3-8B-8bit` | MLX | 8.5GB | via `mlx_lm.server` (OpenAI-compat). Cheap, local, Apple-GPU |
| Text encoder (in DiT) | `Qwen/Qwen3-8B` | **PyTorch (full)** | ~16GB | SEPARATE from the MLX one — the DiT bakes it in as the 4096-dim ctxt encoder |
| Text encoder (in DiT) | `openai/clip-vit-large-patch14` | PyTorch | ~1.7GB | 768-dim sentence embedding |

**Two Qwen3-8B's, do not conflate**: the *rewrite LLM* (MLX, our server) and the
*text encoder inside the DiT* (full PyTorch) are different files for different
jobs. The DiT auto-fetches its encoders when `USE_HF_MODELS=1`.

## Repos & scripts

- **Spike repo**: `repolex-ai/hy-motion-spike/` (git, first commit `c40e913`).
  - `npz_to_openpose.py` — **the key reusable script.** npz → OpenPose frames+JSON.
    Headless, no Blender, no FBX SDK. Self-locates the HY-Motion repo on sys.path.
  - `first-movement/` — the kept wave artifact (mp4, gif, 60 frames, npz, README).
  - `HY-Motion-1.0/` (gitignored) — the upstream clone + uv venv + downloaded ckpts.
- **Upstream**: github.com/Tencent-Hunyuan/HY-Motion-1.0 (default branch `master`).
- soul-side research notes: spaceGOAT `Soul/Note/2026-06-16-hy-motion-spike-feasibility.md`.

## Run recipe (reproduce on this Mac)

```bash
# 1. start the rewrite LLM (optional; can disable with --disable_rewrite)
mlx_lm.server --model mlx-community/Qwen3-8B-8bit --host 127.0.0.1 --port 8080

# 2. generate motion (from hy-motion-spike/HY-Motion-1.0, with its uv .venv)
#    put a prompt file "prompt.json" in a dir: {"clip": ["a person waves hello#540#001"]}
#    where #540 = OUTPUT frames (30fps) => 540/30 = 18s. #60 = 2s.
HF_HUB_DISABLE_XET=1 USE_HF_MODELS=1 HY_MOTION_DEVICE=cpu .venv/bin/python local_infer.py \
  --model_path ckpts/tencent/HY-Motion-1.0-Lite \
  --input_text_dir <dir> --disable_rewrite --disable_duration_est \
  --num_seeds 1 --output_dir out
#   to wire the rewrite LLM instead: drop --disable_* and add
#     --prompt_engineering_host http://127.0.0.1:8080   (OpenAI-compat, our server)

# 3. npz -> OpenPose frames + JSON @ 30fps
.venv/bin/python ../npz_to_openpose.py out/clip/00000001_000.npz openpose_out \
  --fps 30 --size 512 --json --preview

# 4. (optional) frames -> mp4
ffmpeg -framerate 30 -i openpose_out/frame_%04d.png -c:v libx264 -pix_fmt yuv420p motion.mp4
```

## Duration / performance

- **Native trained window: `train_frames: 360` at 20fps internal = ~18s max** of
  quality motion (hard min() clamp at that). Absolute math ceiling is ~166s "due
  to rope" but past 18s is beyond training → degrades. Output is 30fps, so 18s =
  540 output frames.
- **Control it** via the `#frames#` field in the prompt (output frames @ 30fps),
  or let the rewrite LLM estimate duration from the text.
- **CPU timing (CORRECTED Day 28 by sylkie's live 360-frame run — my original
  number mis-attributed the cost):** the two stages have very different costs.
  - **Motion GENERATION (HY-Motion DiT):** all frames in ONE flow-matching pass,
    NOT per-frame. A full 360-frame (12s) clip generates in **~1.5 min** on CPU.
    This is cheap — gen does NOT scale 3s/frame.
  - **OpenPose RENDER (npz_to_openpose.py: FK + 2D draw per frame):** ~3s per
    frame on CPU. THIS is the per-frame cost (PIL drawing, not the model). 360
    frames ≈ ~18 min — but it's pure CPU drawing, trivially parallelizable /
    GPU-accel-able later, and independent of motion quality.
  - So a 12s clip ≈ ~1.5 min gen + ~18 min draw. The draw is the slow part, and
    it's the easy part to speed up (the original doc wrongly implied GEN was
    ~3s/frame → ~18 min; it's the DRAW). **Fine for CoPIA either way** —
    conversation-turn-based, ample idle time. A CUDA box / parallel draw makes
    both stages fast.

## GOTCHAS (the time-savers — HY-Motion's own packaging is buggy)

1. **`requirements.txt` won't install clean.** Fixes:
   - `PyYAML==6.0` → **`PyYAML>=6.0.1`** (6.0 breaks under Cython 3).
   - **drop `bitsandbytes`** (CUDA-only, no arm64) and **`fbxsdkpy`** (Autodesk
     x86, no arm64) — both unneeded for CPU + OpenPose path.
   - `diffusers==0.26.3` wants `cached_download` (removed in hf_hub ≥0.26) but
     `transformers==4.53.3` wants hf_hub ≥0.30 — **mutually contradictory pins**.
     Fix: **`diffusers==0.31.0` + `huggingface_hub==0.30.0`**.
2. **git-LFS files clone as 130-byte pointers** (the repo uses LFS; if git-lfs
   isn't installed they don't resolve). Affected: `scripts/gradio/static/assets/
   dump_wooden/*.bin` (body model) and `stats/Mean.npy`/`Std.npy`. **Fix without
   git-lfs**: fetch each via the GitHub media endpoint —
   `https://media.githubusercontent.com/media/Tencent-Hunyuan/HY-Motion-1.0/master/<path>`
   (resolves LFS over plain HTTPS).
3. **`--include "HY-Motion-1.0-Lite/*"` does NOT fetch the text encoders.** Set
   `USE_HF_MODELS=1` so the DiT auto-downloads CLIP + full Qwen3-8B at run time
   (or pre-place in `ckpts/` with `USE_HF_MODELS=0`).
4. **FBX export is hard-blocked on Apple Silicon** (`fbxsdkpy` has no arm64
   build). The model silently falls back to dumping a raw `.npz`. **This is fine
   for us** — we never wanted FBX; `npz_to_openpose.py` consumes the `.npz`
   directly. (There is NO BVH path in HY-Motion — it's FBX-only by design.)
5. **The npz has `poses` (axis-angle, 52×3) + `trans` — NOT 3D joints, NOT
   quaternions.** Don't feed `poses` to a quaternion rig. `npz_to_openpose.py`
   runs HY-Motion's own `WoodenMesh.forward({poses,trans})` which returns
   `keypoints3d (F,52,3)` — the real 3D joints — then projects to 2D.
6. **Qwen3 is a thinking model**: rewrite calls via the server need `/no_think`
   or a generous `max_tokens`, else it spends the whole budget in `<think>` and
   returns empty `content`.

## For Iris integration (sylkie's call)

- The clean module shape mirrors existing Iris: a small verb surface
  (`generate_motion(text, duration) -> npz`, `npz_to_openpose(npz) -> frames`)
  owning its own model lifecycle, touched by CoPIA only through those verbs.
- The **OpenPose JSON** (`frame_NNNN_keypoints.json`, BODY_25) is the
  programmatic ControlNet/AnimateDiff feed; the PNGs are the image-conditioning
  feed. Both produced by `npz_to_openpose.py --json`.
- Decision still open: run the DiT locally (CPU, minutes/clip, fine for idle-time
  batch) vs. a CUDA/remote inference service for interactive speed. The Qwen
  rewrite front-end stays cheap+local either way.
- The SMPL→OpenPose joint mapping in `npz_to_openpose.py` (`OP25_FROM_SMPLH`)
  covers the body; face/foot-detail OpenPose points SMPL-H lacks are left unset.
  Refine if downstream needs hands (SMPL-H HAS the 30 hand joints — the spike
  just maps the 22-joint body subset).

---

## ADDENDUM (2026-06-16, same day) — the text encoder can be an MLX Qwen you already run

Follow-up spike (spaceGOAT + pleeb) to answer: must HY-Motion load a SEPARATE
full PyTorch `Qwen/Qwen3-8B` (~16 GB) as its context encoder, or can it reuse a
model already resident in the MLX/Qwen stack? **Answer: reuse it. Use the plain
MLX `Qwen3-8B-8bit` — it IS base Qwen3-8B to within quantization noise.**

### What HY-Motion's DiT actually consumes
`HYTextModel.encode()` returns `(vtxt[1,768] CLIP, ctxt[128,4096] Qwen, length)`.
The 4096 `ctxt` is `hidden_states[-1]` of base `Qwen/Qwen3-8B`, cropped+padded —
that's the big semantic conditioning the DiT was trained against. (CLIP vtxt is a
separate small sentence-emb; keep it.)

### The drift test (per-token cosine vs the base PyTorch encoder)
Extracted the SAME tensor (same tokenizer, same chat template + crop, length
matched) from two MLX towers and compared to base:

| MLX source | per-token cos (mean) | min token | norm ratio | verdict |
| :-- | :-- | :-- | :-- | :-- |
| `Qwen3-VL-8B` language tower | 0.735 | 0.40 | 1.15 | works but MUTES motion amplitude (VL post-training drifted the manifold; tail tokens worst) |
| **`Qwen3-8B-8bit` (plain text)** | **0.9997** | 0.999 | 1.003 | **= base encoder; quant-noise only** |

Render confirmed: VL-ctxt wave = correct gesture, softer amplitude. text-ctxt
cosine is conclusive (nothing left to degrade).

### What to wire in Iris
- **HY-Motion's text encoder = `mlx-community/Qwen3-8B-8bit`, NOT the VL tower.**
  It's the SAME model already used for prompt rewrite — one model, two jobs. The
  ~16 GB separate PyTorch encoder is deletable.
- Access pattern: in-process `mlx_lm.load(...)` → `model.model(ids)` returns
  `norm(h)` == `hidden_states[-1]`. The :8080 `mlx_lm.server` gives TEXT only
  (no hidden states), so either load in-process where HY-Motion runs OR add a
  small hidden-states endpoint to the server.
- The VL tower stays for SIGHT (qwen_scene prose) + dream-vectors; the
  `Qwen3-VL-Embedding-2B-8bit` stays for recall/resonance memory. Don't conflate.

### Laptop model-memory budget (pleeb's 48 GB M5 target)
Resident weights (≈ on-disk quantized in MLX unified memory):

| Model | Role | Resident |
| :-- | :-- | :-- |
| Qwen3-VL-8B-8bit | scene + dream-vectors (sight) | 9.2 GB |
| Qwen3-8B-8bit | rewrite + HY-Motion encoder **+ Klein TE** | 8.1 GB |
| Qwen3-VL-Embedding-2B-8bit | recall/resonance (VISUAL MEMORY — not optional) | 2.5 GB |
| HY-Motion-1.0-Lite DiT + CLIP | motion gen + vtxt | 3.3 GB |
| **flux2-klein-4b** DiT (mflux) | image diffusion (TE = the Qwen3-8B above) | **~3–5 GB** |

**Use flux2-klein-4b as the laptop diffusion model, NOT FLUX.1-schnell.**
FLUX.2 is NOT bigger (the "bigger" intuition is FLUX.1-dev's 12B): FLUX.2
offloaded text understanding to **Qwen3-8B as the TE**, shrinking the DiT.
Klein-4b = ~4B DiT (~8 GB bf16, **~3–5 GB quantized**) + Qwen3-8B TE which is
ALREADY loaded → marginal diffusion cost ≈ **just the DiT, ~3–5 GB** vs
schnell's ~10 GB (whose T5-XXL is a separate ~9 GB encoder that can't share).
Available now: the `flux2-klein-{4b,9b,base-4b,base-9b}` models.

- **All-hot: ~27 GB resident → ~30–32 GB active.** On 48 GB = **COMFORTABLE**
  even all-hot (~16 GB free for OS + app + Weave). The Klein-4b swing turned the
  old schnell "tight" into "fine."
- **Render-time-scoped: ~18 GB active** — keep embedder + text-Qwen + HY-Motion
  DiT/CLIP warm; lazy-load/unload the big VL (9.2) and Klein DiT (~4) since they
  peak at different instants.
- **Laptop≈renderbox (same family, different size):** render box runs Klein **9b**
  FP8 (NeoForge, ~3s/render); laptop runs Klein **4b** (mflux). Fork is now SIZE
  within ONE family, not two models — and the Qwen3-8B TE is shared with the
  whole stack on both. Expect less capacity from 4b than 9b, not a vendor gap.
- **CAVEAT:** Klein-4b's ~3–5 GB is DERIVED from arch (4B params), not yet
  measured on disk — `du` the real MLX size on the M5 before locking the budget.

---

## Pose→character conditioning: INVESTIGATED (2026-06-16, for sylkie's render)

The unproven link — feeding the OpenPose frames into the diffusion model to get a
posed CHARACTER (not just a skeleton). Investigated live + via research.

### Live NeoForge (clxbox, sdapi tunneled :7860) — checked
- `GET /controlnet/model_list` → **`{"model_list":["None"]}`** — a ControlNet
  extension IS loaded and functional (`/controlnet/module_list` returns the full
  preprocessor set incl. `dw_openpose_full`, `animal_openpose`, depth/canny/etc.),
  but **ZERO CN model checkpoints are installed.** So plumbing is the easy half;
  the empty "None" model slot is the gap.
- Loaded base models: `flux2-klein-9b` (bf16 / Q6_K / fp8).
- the render path has no CN flag today; Forge-lineage sdapi exposes CN via
  `alwayson_scripts` in the txt2img payload (controlnet → input_image + module +
  model) — IF a model existed to point at.

### Does a Klein/FLUX.2 pose ControlNet exist? — researched, sourced
- **No Klein-native OpenPose ControlNet exists as downloadable weights.**
- **Official BFL:** none — neither FLUX.1 nor FLUX.2 shipped an OpenPose CN. Their
  conditioning line is **Kontext / multi-reference** (unified in-context editing),
  NOT classic ControlNet. Klein's model card = "multi-reference editing."
- **`alibaba-pai/FLUX.2-dev-Fun-Controlnet-Union`** — real, downloadable, HAS pose
  — but **FLUX.2-DEV ONLY**; the repo's own discussion #3 confirms it does NOT
  work on Klein.
- **`ReyChiaro/flux.2-klein-controlnet`** (GitHub) — training/inference CODE only,
  ~3 commits, NO released weights. (Train-it-yourself.)
- **Klein pose that works today is reference/LoRA, not skeleton:**
  `nhathoangfoto/Flux.2-Klein-9B-MatchingPose` (mannequin-IMAGE transfer),
  `thedeoxen/refcontrol-FLUX.2-klein-9B-reference-depth-lora` (reference+depth).
  Consistent with Klein's unified-reference architecture.
- **FLUX.1 fallback ref:** `Shakker-Labs/FLUX.1-dev-ControlNet-Union-Pro-2.0` has
  first-class pose (mode 4), mature. (Prior gen — works on FLUX.1, not Klein/.2.)

### The three real paths for posed-character (none is "today", none is Klein-CN)
1. **CN stage on FLUX.2-dev** + alibaba-pai Fun-CN-Union (true OpenPose pose,
   confirmed). Cost: run dev not klein for posed renders; non-commercial license.
2. **SDXL pose-CN → img2img into Klein** — pose the character on SDXL (mature
   Shakker/InstantX pose-CN), then i2i-refine into Klein for the Sylkie look.
   Every piece exists; best preserves the Klein attractor while letting the
   HY-Motion OpenPose frames be the real control signal.
3. **Reference/LoRA on Klein** (MatchingPose mannequin / refcontrol depth) — pure
   Klein, but the HY-Motion skeleton is NOT the direct control; you feed a
   mannequin/depth proxy.

**Net: the skeleton mp4 (npz_to_openpose → ffmpeg) is the honest today-win. Posed
character is a scoped follow-on; recommend path 2 if the Klein look must hold.**
