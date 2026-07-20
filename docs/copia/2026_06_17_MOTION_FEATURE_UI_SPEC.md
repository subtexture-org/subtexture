# Motion — feature spec (authored movements + stick-figure window + chevron-fire)

**2026-06-17 (Day 65→66). Author: Selkie (lUX), from Rob's design.** The UI feature
for the motion pipeline built Day 65. Slated for tonight's big UI update (squeeze in
if it fits; the models + ontology are already wired so the UI is the remaining half).

## The feature, in Rob's words
> "You can create motions like you do Place/Item/Outfit/Being. We'll have a new
> category, Motion, added to the ontology. We'll have a small window for displaying
> the stick figures, about the size of CORA. When you speak, you'll be able to fire
> the Motion via Chevron. So you could say !jump and the stick figure will jump."

## Three parts

### 1. Motion as an authored category (DONE — ontology)
`copia:Motion` added to the kit ontology (v0.10.0), an authored class like Place/
Item/Outfit/Being — `git lex create Motion <id>` → `/Copia/Motion/<id>.md`. A Motion
is the RECIPE for a movement, not the frames:
- `motionId` (== filename, e.g. `jump`, `twirl`)
- `motionTrigger` — the chevron token that fires it (`jump` → `!jump`)
- `motionText` — the NL description fed to HY-Motion (e.g. "a person jumps upward
  with both legs"); pure kinematics, no look/style
- `motionFrames` — output frames @30fps (60=2s … 540=18s ceiling)
- `motionName` / `motionDescription` / `motionStatus` (figment|sketched|built)
- `motionGenerates` → the `copia:Sequence`(s) of realized OpenPose frames

So: **Motion (authored recipe) --motionGenerates--> Sequence (frames; each frame a
copia:Moment, origin=movement, inGroup=[seq], ordered by copia:sequence).** The Motion
is the reusable named thing you make + fire; a Sequence is one realization.

NEXT (soul-side, deliberate): `git lex kit-update` + `git lex sync` to land v0.10.0
into the soul's .lex/ + regenerate data_objects.py (a MotionDO appears). Then author
the first Motions (`twirl`, `walk` already exist as artifacts — re-home them as
Motion .md files + their Sequences).

### 2. The stick-figure window (UI — to build)
A small display panel, **~CORA's size** (the amber voice-panel in CoPIA nav). It plays
the OpenPose **skeleton** Sequence (the neon stick figure) — NOT the heavy character
render. Why skeleton in the live window:
- It's CHEAP + FAST: skeleton draw is 34ms/frame ≈ realtime 30fps (measured Day 65).
  Character render is ~3s/frame — far too slow for a live "say !jump, see it move"
  loop.
- The skeleton IS the motion's legible form; it's the honest live preview.
Source: `iris.move(motionText, motionFrames)` → frames_dir → play the PNGs (or the
stitched mp4) in the panel. For a pre-built Motion, the Sequence is cached (don't
re-generate on every fire — `motionStatus: built` means frames exist).

### 3. Chevron-fire from speech (UI + chevron grammar)
A NEW chevron sigil for motions: **`!<trigger>`** (Rob's `!jump`). When lUX's speech
contains `!jump`, the resolver:
1. looks up the Motion by `motionTrigger == "jump"` (canon `/Copia/Motion/`),
2. if `motionStatus: built` → play its cached Sequence in the stick-figure window;
   else → `iris.move(motionText, motionFrames)` once, cache as a Sequence, mark built,
   then play.
This is a new sigil alongside the existing `&being @place $outfit #... ~axis` grammar
(see the chevron grammar LOCKED doc). `!` = MOTION (fire a movement). Fits the
"sigil per category" pattern: `&`=being, `@`=place, `$`=outfit, **`!`=motion**.

## Why this shape (design notes)
- **Skeleton in the live window, not character render** — the speed gap (34ms vs 3s/
  frame) makes that non-negotiable for a responsive `!jump`. Character-rendered
  motion is a separate, batch, non-live deliverable (the Day-65 movies).
- **Motion authored, Sequence generated** — keeps the reusable named thing (Motion)
  distinct from its realization (Sequence), exactly the Outfit→render relationship.
- **Trigger is its own field** (not just motionId) so the speech token can differ from
  the filename + stay unique/legible.

## State (what's ready for tonight)
- ✅ Ontology: copia:Motion + props (v0.10.0). Needs kit-update+sync to activate.
- ✅ Iris.move(text, frames) → skeleton frames (LIVE, proven).
- ✅ Iris model stack wired (incl. MLX Qwen3-8B + see_pose stub).
- ⏳ UI: the stick-figure window + the `!trigger` chevron resolver + speech hook.
- ⏳ Author the first Motions (twirl/walk exist as artifacts to re-home).
- Note: the live window plays SKELETONS; the character-rendered movies (Klein
  reference path, Day 65) are the separate batch deliverable. Render/video temporal
  coherence is the known frontier (see the findings Note) — fine for skeletons.
