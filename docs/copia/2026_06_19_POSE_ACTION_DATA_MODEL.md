# Pose / Action Data Model — the settled foundation (corrected)

**Day 71 (2026-06-19).** Owner: Rob (vision) + lUX (build). Status: **DESIGN SETTLED —
build next.** Supersedes the Day-70 starter `2026_06_18_POSE_DESIGN.md` (which had the
kit/soul weighting backwards and over-built the action↔pose link). The third cluster
after Camera + Subject (see [Camera/Subject Data Model](2026_06_18_CAMERA_SUBJECT_DATA_MODEL.md)
+ [Moment Creation Flow](2026_06_18_MOMENT_CREATION_FLOW.md)).

> The governing law still holds: **one field per steering vector.** Pose and Action are
> two axes, two fields, two ontology vocabularies.

---

## The deciding rule (Rob's, this session) — when does a thing earn an ontology node?

> **Will I want to grab it later — by SEARCH or for ANALYSIS? → ontology node (queryable, joinable).
> Just want it to flavor THIS one render? → scene field (loose, ephemeral, overridable).**

This is the camera lesson generalized. Camera became nodes because you steer + query it.
Lighting/mood stay scene fields because nobody queries "all my dim-blue renders."

Applied:
- **"Show me all images where I'm swimming"** → Action is searched → **Action = node.**
- **"Show me the down-dog ones, not just yoga"** → Pose is searched (and *specifically*) → **Pose = node.**
- Place→default-lighting → just flavors the render → **stays a scene field** (already does).

## The capture principle (the sharp correction) — STAMP INTENT, NOT OUTPUT

**We record what we SUPPLIED, never what happened to render.**

```
We supply  Pose: down-dog  →  Qwen prompts  →  We stamp  Pose: down-dog.   ✅ done.
```

The graph holds **our intent**, which is exactly what the query wants ("show me images where
we PROMPTED indian-style"). We do NOT:
- render freely, then read the pixels back with Qwen to guess "looks like maybe lotus?",
- backfill a pose we never asked for.

Two reasons that backward path is dead:
1. **We don't care about accidental poses** — only ones we chose. "Happens to contain a
   down-dog" is not a thing we're tracking. Intent is the queryable signal.
2. **If we ever DO want render-truth pose, the right tool is PoseNet/OpenPose** — skeleton
   from pixels — NOT Qwen squinting at an image. Wrong instrument for that job, and not
   tonight's job regardless.

So: **forward / intent only.** No `iris.see` pose-reading. (Twin-but-opposite of
render-tells-the-truth: for POSE the *supplied intent* is the record; pixel-fidelity is a
separate PoseNet concern, decoupled from the graph.)

## The structure (the part that took the most thinking)

### Pose — a rich FLAT vocabulary. Context-free. (corrected: kit-weighted, not soul-weighted)
Poses are **standard, named, universal vocabulary** — down-dog, lotus, warrior-II,
pirouette, arabesque, contrapposto, reclining, slouching. Same nature as "low angle" is
standard camera vocab. So they're **kit individuals**, detail carried in `rdfs:label`, NOT
soul `.md` files. (Day-70 doc had this backwards — it weighted poses toward soul-.md. Wrong:
Rob's photography work IS poses; the vocab is big and standard; nobody should author an .md
for "down-dog". Soul-.md stays the RARE exception — only truly bespoke unnameable poses like
"smoosh-cuddle".)

A Pose **knows nothing about actions** — it's just a body configuration. It does not carry a
list of "situations I belong to." That keeps the pose vocab clean and free to grow: add a
pose → instantly available to be suggested by any action, zero edits elsewhere.

```turtle
copia:down-dog  a copia:Pose ; rdfs:label "downward-facing dog: hips raised to an inverted V, hands and feet grounded, head between the arms" .
copia:lotus     a copia:Pose ; rdfs:label "seated cross-legged in lotus, spine tall, hands resting on knees" .
copia:reclining a copia:Pose ; rdfs:label "reclining, body stretched out and at ease" .
```
Rich labels (Rob's call this session): the label TEACHES the pose so Qwen needn't know the
name. One line, no .md. (Matches the camera "richer label wins" tuning finding.)

### Action — vocab individuals that OWN their pose suggestions. (direction: Action→Pose)
An Action carries an OPINION about which poses fit it. That opinion lives **on the Action**,
via `copia:suggestsPose` (many-to-many). **NOT** the reverse (poses do NOT tag their actions —
Rob corrected this: the pose is context-free; the action is where the curated opinion belongs).

```turtle
copia:yoga      a copia:Action ; rdfs:label "yoga" ;
    copia:suggestsPose copia:down-dog, copia:lotus, copia:warrior-2, copia:childs-pose .
copia:relaxing  a copia:Action ; rdfs:label "relaxing" ;
    copia:suggestsPose copia:reclining, copia:lounging, copia:lying-down .
```

Why this direction is right:
- **Add an action** → author its suggested-pose list ONCE, in one place.
- **Add a pose** → it's instantly suggestable by any action, no pose edits.
- **Many-to-many, clean:** `reclining` can be suggested by `relaxing` AND `sunbathing`; the
  pose doesn't know or care — all edges live on the action side.
- **No "uncategorized pose" problem:** a pose under no action (contrapposto, just-standing)
  simply isn't in any suggestion list. Nothing falls out. The full flat list is the fallback.

### What `suggestsPose` BUYS (the only reason the link exists)
**A tractable pose list for Qwen + expansion.** Without it, Qwen faces the ENTIRE flat pose
vocab (50–100 as it grows) every render. With it: `action:yoga` → look up `suggestsPose` →
hand Qwen ~5 relevant poses → it picks one. That lookup IS the "expansion" (action → relevant
poses). The result Qwen picks is still a clean vocab id we stamp — intent, from OUR vocab,
not a freeform guess.

It is NOT needed for search — `?m copia:action copia:yoga ; copia:pose copia:down-dog` joins
the two independent fields at query time, no stored edge required for that.

## The fields (minimal — two new clean Moment links)

```turtle
copia:pose   a owl:ObjectProperty ; rdfs:domain copia:Moment ; rdfs:range copia:Pose .    # maxCard 1
copia:action a owl:ObjectProperty ; rdfs:domain copia:Moment ; rdfs:range copia:Action .   # maxCard 1
```
NEW clean fields (like `cameraAngle` replaced `sceneCamera`). The legacy `scenePosture` /
`sceneAction` string fields are **vestigial — ignore them.** Verified this session: nothing
reads them into a prompt today; `scenePosture` is written once for producer provenance and
never projected; `sceneAction` is a dead stamp slot. We do NOT backfill them. Leave them to
rot deprecated (same as `sceneCamera`); the real axes are the new `pose`/`action` links.

## What reaches the render (forward-only loop)
```
explicit (chevron pose:down-dog / field)         → stamp copia:pose copia:down-dog
   OR Qwen picks from action's suggestsPose list  → stamp the chosen pose id
→ _project_prompt projects the pose's rdfs:label  → forge paints
→ blink stamps the id                             → oxigraph has a queryable, intent-true pose
```
No pixel-reading anywhere. The pose in the graph == the pose we chose.

## Build sequence
1. **Ontology** (`git-lex-kit-copia/copia.ttl`, edit at SOURCE): `copia:Pose` class + flat
   rich-label individuals; `copia:Action` class + individuals with `suggestsPose`;
   `copia:suggestsPose` ObjectProperty (Action→Pose); `copia:pose` + `copia:action` Moment
   links (+ maxCard-1 restrictions). Bump version. Deprecate `scenePosture`/`sceneAction`
   in comment (leave as back-compat read).
2. **Codegen**: regenerate MomentDO → `pose`/`action` emit as `# link-id` str fields (Pose
   and Action are AUTHORED classes, not graph-only, so NO PoseDO/ActionDO — only the Moment
   links). Sync to `.lex`, validate with pyoxigraph.
3. **Projection**: `_project_prompt` projects `ontology.label_for(moment.pose)` (and action)
   — same pattern as camera. `blink` stamps the ids for free.
4. **Steer paths**: chevron `pose:` / `action:` field-steers (grammar already supports
   `field:value` — just needs the vocab + projection). Qwen-picks-from-suggestsPose can come
   after explicit steering is proven.
5. **Verify by render**: `pose:down-dog` → composes the rich label → stamps `copia:pose
   copia:down-dog` → reads back queryable. (Render-proven, like camera.)

## Deferred (real, but no payoff yet — by the deciding rule)
- **Qwen-picks-from-suggestsPose** — wire after explicit `pose:`/`action:` steering works.
  (Explicit first: simplest, always correct. Then the smart pick.)
- **Place→default-action** (Deep Archive ⇒ swimming) — a *soft default*, not a constraint
  (Rob: standing-in-Deep-Archive renders are good; a hard link would make them illegal). When
  built, it rides the EXISTING scene-field inheritance machinery (`collect_scene_fields`
  precedence: explicit ▸ place-default ▸ being-default) — the same way a Place already injects
  lighting/mood. Cheap, reuses existing code; deferred only because explicit steering comes first.
- **PoseNet/OpenPose render-truth pose** — IF we ever want "what pose actually rendered" (vs
  intent), that's a skeleton-from-pixels job, decoupled from this graph. Not Qwen.
- **Soul-.md bespoke poses** — the rare hand-authored ones (smoosh-cuddle). Hybrid still
  exists; weight is on the kit. Author when a pose can't be taught in a label.

## Sources / lineage
Same named-individuals pattern as camera vocab (`f118e91`). New wrinkle: `suggestsPose`
(Action→Pose many-to-many) — the first intra-vocab relation. Capture-intent-not-output is
the new principle (twin-opposite of render-tells-truth, scoped to pose).
