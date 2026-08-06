# Pose ↔ Text Options for a 2D BODY_25 Stack — Research Note

**Day 90 (2026-06-26/27).** Rob asked: is there a pose2text model that accepts the OpenPose
poses we already extract (`see_pose` → BODY_25 2D keypoints)? Short answer + the landscape,
from a focused web research pass (June 2026). For the Subtexture vision doc + the LoRA-caption
and motion arcs.

## TL;DR

- **No mature drop-in model takes raw 2D BODY_25 keypoints → general pose description.** Every
  serious option is built on **3D joints / SMPL(-H/-X)**, not 2D image-plane keypoints. The one
  truly-2D system (SkelCap) is sign-language-specific and **unreleased**.
- The recurring blocker is a **2D→3D lift** sitting between our keypoints and the entire 3D
  research ecosystem. That lift (HMR/SMPLify-style fit) is the single biggest dependency
  separating our 2D stack from PoseScript/MotionGPT/etc.
- **Near-term move (no new heavy models): two tiers** — (1) hand-ported **2D posecodes**
  (deterministic rules over BODY_25 for "seated / legs crossed / arm raised"), and (2)
  **Qwen3-VL on the skeleton or original image** for fluent prose. We already run the VL eye.

## Ranked options

1. **VLM-on-image (Qwen3-VL)** — prompt "describe the body pose" on the render or skeleton
   overlay. MLX-excellent, highest drop-in (already in the eye). Tradeoff: "grounded generator,
   not a detector" — vaguer L/R + joint angles than dedicated models, but robust + zero new infra.
2. **PoseScript posecodes (rule-based)** — deterministic joint-angle/distance/relative-position
   rules → template sentences. Input = normalized **3D** SMPL-H joints. No weights, pure Python.
   Drop-in: medium — needs a 2D→3D lift OR (cheaper) re-deriving the coarse posecodes directly in
   the 2D image plane (BODY_25 gives x,y,conf — enough for above/below, bent-vs-straight,
   seated-vs-standing from hip/knee/ankle vertical ordering). **This is the cheap, controllable,
   minimalist path.**
3. **PoseScript neural captioner** — pretrained weights downloadable, fluent output, but needs
   SMPL-H input (→ 2D→3D fit), PyTorch+VPoser, and **CC-BY-NC-SA (non-commercial)**. Skip
   near-term: high cost, marginal gain over tiers 1+2, license unfriendly to our open-source aim.
4. **MotionScript** — posecodes extended to **temporal** 3D motion sequences. The future
   *motion* answer, not static-2D. Deterministic, no weights.
5. **ChatPose / PoseGPT** — multimodal LLM reasoning about/generating SMPL poses; heavyweight,
   more "estimate" than "caption." Low drop-in.
6. **MotionGPT / T2M-GPT / TM2T (HumanML3D family)** — motion↔text on **3D SMPL sequences**, not
   2D, not single pose. **No MLX ports exist.** The future motion-pipeline generation answer.
7. **SkelCap** — the only true 2D-keypoint→text model, but sign-language-specific, poor
   generalization, **no public code/weights.** Interesting precedent, unusable.

## Recommendation

**Near-term (static 2D poses — LoRA captions, graph pose-facts):** two-tier, no new heavy models.
- **Deterministic tier:** port PoseScript-style posecodes into the 2D image plane over BODY_25 →
  free, explainable, structured pose fields ("seated, legs crossed, one arm raised"). Lose
  depth/roll/pitch; keep the qualitative descriptors. Lowest-risk, most controllable, minimalist.
- **Fluent tier:** Qwen3-VL on the skeleton/image for readable prose; use the posecode tier as a
  grounding check / structured field.

**Future (motion / Living Portraits #130):** MotionScript for descriptions + MotionGPT/T2M-GPT
for motion↔text generation — both need **3D SMPL motion** and a **2D→3D lift** + PyTorch porting.
NB: our Day-65 motion pipeline ([[Soul/Note/2026-06-17-motion-pipeline-findings.md]]) already produces SMPL-H
.npz upstream of the OpenPose draw — so for the *motion* arc we may have 3D joints available
BEFORE the 2D projection, sidestepping the lift. Worth checking when we pick up motion.

**Honest caveat on the VLM route:** Qwen-VL is a grounded generator, not a detector — fine for
coarse natural-language pose description; for joint-level precision, lean on BODY_25 posecodes.

## Bookmarks
- PoseScript (code+posecodes+weights, CC-BY-NC-SA): https://github.com/naver/posescript · paper https://arxiv.org/abs/2210.11795
- MotionScript (IROS 2025): https://github.com/pjyazdian/MotionScript · https://arxiv.org/abs/2312.12634
- MotionGPT: https://github.com/OpenMotionLab/MotionGPT · MotionGPT3: https://github.com/OpenMotionLab/MotionGPT3
- T2M-GPT: https://github.com/Mael-zys/T2M-GPT · MG-MotionLLM: https://arxiv.org/pdf/2504.02478
- ChatPose/PoseGPT: https://github.com/yfeng95/PoseGPT
- mlx-vlm: https://github.com/Blaizzy/mlx-vlm · Qwen3-VL: https://github.com/QwenLM/Qwen3-VL
- AutoComPose (pose-TRANSITION descriptions, ICCV 2025): https://arxiv.org/abs/2503.22884 — relevant to Living Portraits edges
- SkelCap (2D-keypoint→text, unreleased): https://arxiv.org/abs/2405.02977
