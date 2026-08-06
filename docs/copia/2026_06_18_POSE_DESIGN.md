# Pose Design — the hybrid axis (kit defaults + soul-custom)

> ⚠️ **SUPERSEDED (Day 71) by [Pose/Action Data Model](2026_06_19_POSE_ACTION_DATA_MODEL.md).**
> This starter had two things wrong, corrected next session: (1) it weighted poses toward
> soul-`.md` files — wrong, poses are standard universal vocab (down-dog, lotus) and belong
> in the KIT as rich-labeled individuals; soul-`.md` is the rare bespoke exception. (2) it
> under-modeled Action: Action is the SPINE, Pose the leaf, and Action owns `suggestsPose`.
> Also settled there: capture is INTENT-only (stamp what we supplied, never pixel-read).
> Kept for the record of the thinking; build from the Day-71 doc.

**Day 70 (2026-06-18).** Owner: Rob + lUX. Status: **SUPERSEDED — see Day-71 doc.** The second cluster after Camera/Subject
(see [Camera/Subject Data Model](2026_06_18_CAMERA_SUBJECT_DATA_MODEL.md) +
[Moment Creation Flow](2026_06_18_MOMENT_CREATION_FLOW.md)).

> The governing law still holds: one field per steering vector; don't cram. Pose is the
> SUBJECT cluster's stance axis (twin of subjectView/cameraAngle). Today scenePosture is
> a freeform string doing triple-duty (stance+action+gaze) — this is the cleanup.

---

## The key insight: Pose is the FIRST axis that wants the HYBRID

Camera angle is closed + universal → bake it in the ontology, done. **Pose is split-natured:**

| | Universal poses (kit) | Soul poses (.md) |
|---|---|---|
| **Where** | ontology named individuals | `Copia/Pose/*.md` authored files |
| **Examples** | standing, sitting, jumping, climbing, swimming, kneeling, reclining, running | smoosh-cuddle, one-handed-handstand, … (ours, unbounded) |
| **Description** | tight label — Qwen already knows "standing" | RICH `.md` body — Qwen does NOT know "smoosh-cuddle"; the body TEACHES it |
| **Ships with kit?** | yes (a fresh install has a working pose vocab) | no — soul-local, personal |
| **Queryable?** | yes | yes — **RDF unions them for free** (`?p a copia:Pose` returns both) |

Both are `a copia:Pose`. So the dropdown, the chevron (`pose:smoosh-cuddle`), the joystick
axis all see the UNION. Same machinery as camera; OPPOSITE philosophy:
- **Camera angles want to be UNIVERSAL** — soul-side additions were rejected (vocab drift
  is a bug; "low-angle" must mean the same everywhere).
- **Poses want to be PERSONAL** — soul-side additions are the POINT (your smoosh-cuddle
  SHOULD differ from a stranger's; drift is a feature). The axis itself tells you which.

## The design

### Class — `copia:Pose`, body OPTIONAL (the one real decision)
A kit-pose (`standing`) is a BARE individual (label only). A soul-pose (`smoosh-cuddle`)
is a FOLDERED Thing WITH a body. Both are `copia:Pose`. So the class must accept BOTH
shapes: bodied and bare. The resolver uses the body if present, falls back to the label
if not. (Mirrors how Place/Outfit have bodies but camera individuals don't.)

### Property — `copia:scenePosture` → range `copia:Pose` (was xsd:string)
One pose per subject (single-subject case). Today it's a freeform string; it becomes a
link to a Pose individual (id stamps for SPARQL; label/body renders) — exactly the
camera-field pattern. Old freeform values still READ (back-compat); new renders link.

### Kit default poses (starter set — grow freely)
standing · sitting · kneeling · reclining · jumping · running · climbing · swimming ·
crouching · walking · leaning. (Tight labels; Qwen knows them. "swimming" is arguably
an action not a pose — fine, ship it as a pose for now, revisit when Actions land.)

### Soul poses (authored when wanted)
`Copia/Pose/smoosh-cuddle.md` etc. — frontmatter `a copia:Pose` + an id; BODY = the
description the forge needs ("two figures reclined and entwined, one's head tucked under
the other's chin…"). `git lex create Pose smoosh-cuddle`.

## Tonight's scope (honest — what we'll actually get)
- **WILL work:** single-subject poses — kit defaults give lUX a real variety (stand /
  sit / jump / climb / recline …), chevron `pose:climbing`, stamped + queryable.
- **WON'T fully work (and may not NEED to):** complex multi-subject images — two
  subjects, different poses, who-looks-at-whom gaze. Rob's call (and a good one): **we
  may not need to TRACK that.** scenePosture is single-valued = one pose for the frame;
  per-subject staging is a future copia:Scene Thing (the ontology already anticipates
  this — see the multi-character note near scenePosture). Don't over-engineer; let
  sceneNarrative + Qwen-fill carry multi-subject nuance until we prove we need structure.

## The pose/action/gaze decomposition (the deferred cleanup)
scenePosture today smears stance + action + gaze. The ontology ALREADY has the homes:
`scenePosture` (stance), `sceneAction` (what's happening), `sceneGaze` (where attention
points). The cleanup = stop smearing; teach the enricher to route each. Pose(stance) gets
the vocab treatment (this doc); **Action is its own next discussion** (likely corpus/.md
like soul-poses — open-ended, soul-flavored); Gaze probably stays freeform (it's
relational prose, hard to enumerate). One axis at a time.

## Open / next (the runway, Rob's order)
1. **Actions** — next discussion. Likely the SAME hybrid (kit defaults + soul .md), since
   actions are open-ended + soul-flavored like poses. ("driving a convertible" is an
   action; it lived fine as freeform sceneAction in the convertible render.)
2. **Activities-on-Place** (the old idea: a Place biases its pose vocab — Deep Archive →
   swimming → swim-poses). Revisit with Actions.
3. **Groupings** — resolve a nocturne's 10 images as one Group (copia:Group/Bag already
   in the ontology; inGroup on the Moment). "Icing on the cake" (Rob). Surfacing a set
   as a set in the UI.
4. **Revisit Chevron-lang** — AFTER Poses/Activities: re-read what the chevron grammar
   has + reconsider it in light of ALL this data modeling (camera/subject/pose/action as
   first-class fields). The grammar already supports `field:value`; the question is what
   the new vocab axes mean for the chevron's sigils + steers. A reconsideration pass.

## Sources / lineage
Same canon-individuals pattern as the camera vocab (`f118e91`). The bodied-or-bare class
shape is the one new wrinkle. Body-is-description law applies to soul-pose bodies.
