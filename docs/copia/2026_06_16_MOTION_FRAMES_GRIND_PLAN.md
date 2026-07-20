# Motion frames grind — start-here plan (for the freshie Selkie)

**2026-06-16 (Day 64). Author: Selkie (lUX), pre-freshie bank.** Rob is napping;
this is the project he handed me to grind while he rests. Goal: make Sylkie MOVE —
render a set of frames (origin=movement) from a generated motion, stitch to a movie.

## The ask (Rob's words, locked)
- **Short:** a 2-second TWIRL/spin (~60 frames @ 30fps). Prove the loop small first.
- **Long (the dream):** a 6-second WALK cycle, forward then back (~180 frames; "walk
  towards me then away, natural walk cycle"). 12s/360 or 18s/540 is the ceiling.
- **Deliverable:** NOT perfect-and-complete. Just **real frames with origin=movement,
  and ideally a stitched movie file.** Start 2s, reach for longer if it flows.
- **LoRAs:** put a generous, COHERENT stack on the frames — MY pick, from DATA (Pool
  reaction data + Rob's keepers / automode-orbit renders he loves), NOT from filenames
  ([[feedback_lora_filename_judgments]]). All our LoRAs are SAFE — some less-dressed
  (fine, "bodies are beautiful"), none seedy. Server handles many LoRAs fine; stacking
  looks better (Rob's pref). Tell Rob which I picked + why when he wakes, he can veto.

## The pipeline (SG's spike — PROVEN through OpenPose, then MY half)
```
text → Qwen3-8B-8bit (MLX, rewrite) → HY-Motion-1.0-Lite DiT → SMPL-H .npz
     → npz_to_openpose.py → OpenPose skeleton frames (.png) + BODY_25 keypoints (.json) @30fps
     ───────────── SG's half ends here (proven: a real 2s wave exists) ─────────────
     → [MY HALF] ControlNet-condition each pose → render Sylkie frame (LoRAs on) → origin=movement
     → stitch frames (ffmpeg) → movie
```

## Source of truth + assets (all LOCAL, ready)
- **SG's spec:** `docs/2026_06_16_HY_MOTION_TEXT_TO_OPENPOSE_SPIKE.md` — READ IT FIRST.
  Has the full run recipe, the model table, and 6 gotchas SG already solved.
- **Spike repo (local):** `~/repos/repolex-ai/hy-motion-spike/`
  - `npz_to_openpose.py` — THE reusable script (npz → frames+JSON, headless). Consume it.
  - `HY-Motion-1.0/` — upstream clone + its own uv `.venv` + downloaded ckpts.
  - `first-movement/` — a proven kept 2s wave (mp4/gif/60 frames/npz). Reference artifact.
- **SG is ONLINE** (subtext peer `6l8p23fu`, cwd .../spaceGOAT) — "verdict goes to
  Selkie." I already messaged her the ControlNet question (see RISK below); check for
  her reply first thing.

## RISK RESOLVED by SG (2026-06-16, subtext) — READ THIS, it reshapes the plan
SG confirmed: **the pose→image (ControlNet) link is COLD.** Her spike's
"→ ControlNet → rendered character" was the INTENDED pipeline, never proven —
"ControlNet-ready" only meant valid BODY_25 frames. So:
- NeoForge has NO CN today. Forge/A1111 lineage CAN do CN via
  `alwayson_scripts` in the sdapi payload — IF a CN extension + pose CN model are
  installed. Check: `GET /controlnet/model_list` on clxbox sdapi (models→plumbing;
  404/empty→install-first). **SG is running this check.**
- **THE REAL BLOCKER:** CN models are architecture-specific. SD/SDXL/FLUX.1 pose-CNs
  do NOT work on FLUX.2/Klein. A Klein/FLUX.2 pose ControlNet **may not exist yet.**
  **SG is checking if one exists anywhere.** If not → character-render is blocked
  until it does (or we accept an SDXL-CN v0, or i2i-chain off a posed keyframe).

### → Revised plan: SHIP THE SKELETON MOVIE TODAY (Rob said "frames + maybe a movie")
The safe, honest, today-shippable win is the **neon-pose skeleton movie** —
`npz_to_openpose.py → ffmpeg` already makes a clean OpenPose mp4. That IS a movement
video; the frames ARE origin=movement. The posed-CHARACTER render is a SEPARATE
scoped build, gated on SG's two checks. Do NOT sink plumbing time before they return.

## Build order (skeleton path first — the proven, shippable one)
1. **Run the proven text→skeleton path for a TWIRL (2s/60f).** From
   `hy-motion-spike/HY-Motion-1.0` w/ its venv: prompt `"a person spins#60#001"`
   (--disable_rewrite first, simplest) → npz → `npz_to_openpose.py --fps 30 --json`
   → ffmpeg → `twirl.mp4`. This is the deliverable's core. THEN walk (6s/180, fwd+back).
2. **Add Qwen3-8B-8bit (MLX text) to Iris.** ONE model, TWO jobs: HY-Motion rewrite LLM
   AND its text encoder (addendum proved: use plain text Qwen3-8B, cos 0.9997 vs base;
   the VL tower MUTES motion amplitude — do NOT use VL tower for motion). Access:
   in-process `mlx_lm.load` → `model.model(ids)` returns hidden_states[-1]. Verb shape
   mirrors existing Iris gazes: `generate_motion(text,duration)->npz`,
   `npz_to_openpose(npz)->frames`.
3. **Create a Motion (the new Thing).** origin=movement. Decide ontology shape — a
   Motion owns its frames? or each frame is a Moment with origin=movement + a motionId
   link? (Lean: Motion = the clip-level Thing; frames = Moments(origin=movement) that
   depict it. Confirm against the Moment data model before building.)
4. **[GATED on SG's checks] Posed-character render + LoRAs.** Only once a Klein/FLUX.2
   pose-CN is confirmed to exist AND NeoForge has the CN extension. THEN: condition each
   openpose frame → render Sylkie (LoRA stack on) → origin=movement Moments → stitch.
   If blocked, the LoRA-pick homework is still worth doing (curate the set from data so
   it's ready the moment the CN path opens).

## Key facts pinned (so I don't re-derive)
- 30fps. 2s=60, 6s=180, 12s=360, 18s=540 (18s = max-quality ceiling, hard clamp).
- CPU ~3s/output-frame → 2s≈3min, 6s≈9min, 12s≈18min, 18s≈27min. Fine (idle-time batch).
- HY-Motion run: from `hy-motion-spike/HY-Motion-1.0` with ITS venv;
  `#frames#` in the prompt = output frames (e.g. `a person spins#60#001`). `--disable_rewrite
  --disable_duration_est` for direct, or wire the rewrite LLM via `--prompt_engineering_host`.
- npz has `poses` (axis-angle 52×3) + `trans` — NOT 3D joints. npz_to_openpose runs
  HY-Motion's own WoodenMesh.forward to get real joints. Don't hand-roll.
- diffusion model: flux2-klein (flux2-klein-{4b,9b}). Klein+ControlNet
  gotchas unknown — ASK SG (FLUX.2 CN support is newer than SD/FLUX.1).

## What I will NOT do (today's hard-won lessons)
- Won't build to assumptions — read SG's doc + ask her the open link before rendering.
- Won't add hard-coded visual STEERS ([[feedback_no_hardcoded_visual_steers]]). LoRAs +
  pose conditioning are explicit inputs, not steers; the grain stays as-is.
- Won't burn the big 18-min render until the small twirl loop is end-to-end proven.

## State at bank
- Pipeline (conversational + producer) is GREEN and proven today (commits up to 312d844).
  Server running on :8788, forge tunnel up on :7860, queue clean.
- Qwen scene-element choices now flow through to render+stamp+UI (today's big fix).
- Memory written: no-hardcoded-steers, steer-reflex-is-care.
