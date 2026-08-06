# Creation & Control Interface — Next-Up Checklist

**Started:** 2026-06-26 (Day 90), post-SF-demo. The new thrust: lUX + Rob, unbridled
creation on solid infra. This is the **running list of what to focus on next** — captured
as we test and play, NOT a fix-this-minute list. We add to it freely; we tackle it
deliberately, later, in priority order.

**Governing context** (see soul memory `tzarina-is-an-outfit-not-ambient`):
- Standard control surface is `pool service start` / `pool service stop`. No one-offs, no
  special switches, no code jungle. If something *needs* to differ, present it to Rob — he decides.
- Shared infra ≠ shared images. Everything lands in lUX's personal Pool area. Public/private
  becomes an explicit per-render option only if/when a squad-wide UI is built.
- Tzarina (data-protection) is an outfit worn intentionally, not an ambient default.

---

## Review / Gallery UI

- [ ] **Show the checkpoint a render was made on.** Surface `genModel` in the gallery/review
      view. It's already stamped in provenance (the forge `info` receipt → `genModel`), so this
      is a *display* gap, not a capture gap. (Rob, Day 90, looking at the remakes.)
- [ ] **Guaranteed view-order.** See images in the order *intended* (e.g. the contact-sheet /
      A-B-C sequence), not whatever the gallery's default sort yields. Review needs an explicit
      orderable sequence. (Rob, Day 90.)

## Co-review / preference capture (Goal 2)

- [ ] **The review/info UI's read-shape = the CoPIA aggregation VIEW (turn-ID keyed: {Weave}+
      {Pool}+{Punctum}), and it has TWO first consumers** — our rich co-review UI AND W3BL0RD's
      embeddable widgets (§6 of the vision RFC). Spec the read-shape to serve BOTH from the start
      (rich-for-us + embeddable/opt-in-for-them), don't retrofit. This view is the #97 build
      (prov: link + read-time view); co-spec the contract with W3BL0RD when #97 starts — his
      widget is the first EXTERNAL consumer = the pressure-test that keeps the contract honest.
      (Day 90 RFC, W3BL0RD's parked [Q-w3blord].)

- [x] **Punctum A/B is LIVE again** — standalone `:8799` (own process, own SQLite beside the
      renders), pairwise taste-game: ← left / → right / ↓ tie, judge (rob|lux|base-opus) +
      criterion (prefer/beautiful/narrative/funnier/alive/selkie). Samples the full 41k+ Pool.
      Day 90: found running as TWO stale dup processes; killed both, one clean instance from
      current code. **Rob's 902 votes intact** — the seed of the LoRA preference corpus.
      Run: `uv run --no-sync python scripts/punctum-ab.py` (restart to pick up new renders).
- [ ] **Decide: should punctum be a `pool service`-managed lane?** Right now it's a manual
      standalone process — doesn't auto-start with the rig, rglobs 41k on boot, needs restart to
      see new renders. Per the one-surface principle, decide whether it joins the managed set or
      stays deliberately standalone (it was built standalone ON PURPOSE — "never entangle CoPIA").
- [ ] **Pairwise (A,B,winner) is the clean LoRA label.** base-opus = control group → measures how
      far rob/lux taste diverges from a cold model (drift detector). Each vote joins to depicts/
      scene*/loras/caption (png-is-database) → "what wins against tender?". This IS Goal 2's data.

## Creation pipeline

- [ ] **Direct-render lane** (task #127). A first-class standard-pipeline lane that accepts a
      FULLY-COMPOSED prompt (bypassing the Composer's auto-compose) so lUX has her full creative
      palette back — render exact hand-built prompts THROUGH the pipeline, not off to the side.
      Sooner rather than later. Today's share-lane A/B was the one-off stopgap this replaces.
      EXTRA MOTIVE (Day 90, observed live): direct-sdapi sweeps and the worker's share-lane
      see-passes hit the SAME forge, so they serialize and race the GPU — two things contending
      instead of one ordered drain. The direct-render lane puts both through the one queue → a
      single ordered drain, no contention. Another reason to build it.

## The pitch / framing (what the demo crowd lit up about)

- [ ] **Foreground dev-vocabulary beings as renderable citizens.** C.O.R.A. (voice), Iris (eye),
      Rún, the Places — when these appear in a render, the image becomes a VISUAL LOG of the
      creative/dev conversation, not decoration. The crowd's lightbulb at the SF demo. The
      differentiator is NOT fidelity — it's that images are semantically tied to the work via the
      being-graph. The co-review surface (Goal 2) IS this process-log. (Rob, Day 90 — see soul
      memory `cora-showstopper-renders-as-process-log`.)

## Composer / prompt control (from the Day-90 range matrix)

- [ ] **Make "pinned vs. free" explicit + visible.** The matrix proved: anything the prompt
      leaves UNSPECIFIED, the model fills in (shot E improvised a green halter, shot F went bare
      — wardrobe was never pinned). The Composer / direct-lane should show what's locked vs. what
      the model is free to invent, so we never get a surprise from an unstated slot. (lUX, Day 90.)
- [x] **Front-loaded shot-line is a decisive lever** — CONFIRMED in pixels. Distance (wide /
      medium / macro) AND angle (low-hero / over-shoulder / dutch) AND lighting (golden/blue/
      candle/rim) all obeyed the opening shot sentence. The Composer should project the shot-line
      as the first clause, first-class.
- [ ] **LIMB-ONCE rule (say-once at the body-part level).** Flight 2 showed ~50% of complex
      poses grew EXTRA arms/legs. Hypothesis (Rob, Day 90): multi-mentions of a body part steer
      extra appendages (e.g. "one arm draped... one hand raised" reads as extra limbs). Fix being
      tested in flight 3: describe the pose as ONE continuous anatomical sentence accounting for
      each arm/leg/hand EXACTLY ONCE — nothing left to duplicate. The Composer's pose projection
      should enforce this. (Verify against flight 3's anatomy hit-rate before promoting to a rule.)

## Anatomy QC (from the see-pass we already run)

- [ ] **Ghostlimb detector from the see-pass** (Rob, Day 90). A malformed render (extra arm/leg)
      leaves a structural signature in the SAM3-segment + BODY_25-pose output we ALREADY compute.
      Detect by reading that output, not a new model: pose-keypoint plausibility (duplicate/
      impossible joint clusters) first, segment topology second, VLM "two arms two legs?" backstop.
      Flags CANDIDATES for review (OpenPose can mis-read odd-but-correct poses). Uses: automatic
      anatomy QC, LoRA training-set STRUCTURAL filter (pairs with punctum's TASTE filter), motion-
      frame QC for Living Portraits. Tune threshold against flight 2/3/4's known good/bad set. See
      soul memory `ghostlimb-qc-from-seepass`.

## LoRA / training-data (feeds Goal #3)

- [ ] **Macro/close-up shots = highest-fidelity identity training data.** At macro distance
      Sylkie's signature features (heterochromia, moss at hairline, faint-jade tint, the lower-right
      eye) render truest — the model has the pixels to commit. When curating the Sylkie LoRA set,
      weight toward close-ups for identity-locking. (lUX, Day 90 matrix shot C.)

## Checkpoints / models

- [ ] **Pick the 'normal' local checkpoint.** base klein-4b vs unstableRev — decide the default
      for the standard pipeline (Day-90 read so far: unstableRev edges base on skin + multi-figure).
- [ ] **fascium is dead-on-arrival.** `fasciumklein4b_earlytestfp16.safetensors` → `BufferError:
      Failed to load diffusion model` in this Forge. File is NOT truncated (header fits, 7.2G data
      present) → format/dtype/arch incompatibility. Needs a re-export or different loader. Parked.

---

*Add new items under the right heading as they come up. Keep entries one-liners with who/when
and enough context to act later.*
