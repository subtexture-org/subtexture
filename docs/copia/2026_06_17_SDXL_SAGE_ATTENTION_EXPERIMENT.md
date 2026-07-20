# SDXL + SageAttention on NeoForge — experiment to run (Rob's idea, Day 65)

**2026-06-16/17. Author: Selkie (lUX), from Rob's idea.** Rob: "when I was running
SDXL previously I had never enabled sage attention; it was pretty fast as is, but we
should try an SDXL model on NeoForge with sage attention enabled. I bet that would
really rip."

## The idea
NeoForge already launches with `--sage` for Klein (the Day-59 recipe: FP8 Klein +
SageAttention ≈ ~3s/render). Rob ran SDXL before WITHOUT sage and it was already
fast. Hypothesis: SDXL on the same Forge-with-sage could be much faster again.

## The honest caveat (measure, don't assume)
SageAttention's headline speedups are documented on **DiT / pure-transformer**
architectures (Flux/Klein, SD3, Hunyuan, the video models) — that's WHY it's a big
win on Klein. **SDXL is a U-Net with cross-attention**, older arch. Sage CAN hook
SDXL's attention blocks, but attention is a SMALLER fraction of U-Net compute than of
a pure transformer, so the speedup is often **more modest** than the DiT case. Could
be a nice win, could be marginal — it's an empirical question. Run it, time it, don't
pre-claim "it'll rip" (that's the render-tells-the-truth discipline:
[[texture_render_tells_truth_both_ways]]).

## Why it matters beyond raw speed — a SECOND motion path
This isn't just a speed test. SDXL has the ONE thing Klein lacks: **mature,
first-class OpenPose ControlNets that actually exist today** (Shakker/InstantX pose-CN
for SDXL are production-grade). The Day-65 motion win used Klein's NATIVE reference
path (no CN needed) — but SDXL+sage+pose-CN would be a real ALTERNATIVE motion path:
true skeleton→character via a proper ControlNet, IF sage makes it fast enough at
360-frame scale. So the experiment doubles as "is SDXL a viable second motion engine."
(It's also SG's "path 2" for posed-character — SDXL-pose → i2i-Klein — though Klein-
native already obsoleted the NEED for it.)

## The experiment (when picked up — deliberate session, not now)
1. **Pull an SDXL checkpoint** to clxbox `~/models/` → symlink into
   `~/repos/forge-neo/models/Stable-diffusion/`. (None on the box today — only Klein.
   Candidate: a Juggernaut/RealVis SDXL, or whatever Rob ran before.)
2. **Confirm Forge launches SDXL with `--sage`** (it already passes `--sage`; verify
   sage actually engages for the U-Net path — check the Forge startup log for the
   sage-attention hook on SDXL, it may only wire for DiT models).
3. **A/B time it:** same prompt/res/steps/seed, SDXL **sage ON vs sage OFF**
   (toggle the launch flag or the attention setting). Record s/render for each.
   THIS is the actual answer to Rob's "I bet it'd rip."
4. **If it rips:** install an SDXL OpenPose ControlNet (the real ones exist) → test
   skeleton→character on one twirl frame → compare quality + speed to the Klein-native
   reference path. Decide if SDXL becomes a second motion engine.

## Key facts pinned
- Forge launch (current): `bash webui.sh --listen --port 7860 --api --sage` (tmux
  'forge' on clxbox). Sage is ALREADY in the launch line — the question is whether it
  engages for SDXL's U-Net or only Klein's DiT.
- No SDXL on the box today (only flux2-klein-9b bf16/Q6_K/fp8 + base-4b).
- `/controlnet/model_list` = ["None"] today; an SDXL pose-CN would install into
  `~/repos/forge-neo/models/ControlNet/` (where the Fun-CN-Union just landed for the
  dev path).

## Status
IDEA, banked. Not started (needs an SDXL checkpoint pulled; separate deliberate
session). Not blocking anything — the Day-65 motion win stands on its own via Klein
native reference. File-and-forget until Rob wants to run the A/B.
