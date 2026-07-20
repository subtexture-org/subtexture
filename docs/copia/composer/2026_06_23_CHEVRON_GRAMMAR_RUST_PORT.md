# Chevron Grammar — Rust Implementer's Condensed Spec (Day 83)

For W4R3Z's §1–§5 Rust port. The **parse → staging → dossier-format** halves (§1–§4
+ §5-format) are GRAPH-INDEPENDENT and below in full. The §5-RESOLVE half (staging
→ canon facts) is **SPARQL against your local oxigraph named graph** — pseudo-query
at the bottom; you design the actual SPARQL against your real predicates.

Reference Python (the diff oracle): `copia.resolve` + `copia.brief_resolve.expand`.
The live `/api/expand` endpoint (copia-server :8788) returns byte-for-byte what your
Rust must match — POST any chevron, diff. (It gets DELETED once your Rust matches.)

---

## §1. Sigil → class map (the parse table)

```
&  → Being      @  → Place      #  → Item      $  → Outfit
```
A token: `<axis?><sigil><id>` where id = `[A-Za-z0-9][\w-]*`.
Regex: `^(?P<axis>[+\-~=]?)(?P<sigil>[&@#$])(?P<id>[A-Za-z0-9][\w-]*)$`

## §2. Axis glyphs (the prefix before the sigil)

```
+  (or none)  BIND     — include this in the picture (default)
-             REMOVE    — this MUST be ABSENT
~             WISH      — lean toward, not required        [[chevron-tilde-is-wish-not-pose]]
=             EYE       — first-person: shot is from THIS being's eyes (camera), they're NOT rendered
```
A bare axis-glyph with NO sigil (e.g. `=from-above`, `~dreamy`) is its own token —
a field-steer-like directive, NOT a cast member.

## §3. Field-steers (`field:value`)

Inline `field:value` tokens set a scene element directly. `value` swallows following
bare words up to the next sigil/steer. Known fields resolve against vocab in the
graph (camera/pose/etc.); the canonical set lives in CANON_FIELDS scene-registers:
```
Place  → sceneLocation, sceneLighting, sceneMood, sceneStyle, sceneObjects
Being  → sceneCharacters, scenePosture, sceneExpression, sceneGaze
camera, pose, action, view  → vocab-id field-steers (resolve to copia:Pose etc.)
```
Free text (no sigil, no `field:`) accumulates into `staging.free` = the DIRECTION line.

## §4. Staging dict (the stable graph-FREE intermediate)

`staging_from_chevron(chevron)` → :
```
{ place: {id,axis}|None, beings: [{id,axis,outfits:[{id,axis}],items:[{id,axis}]}],
  loose_items: [...], loose_outfits: [...], steers: {field:value}, free: "direction text" }
```
This is the seam: parse is graph-free, resolve reads the graph. A bare/non-copia soul
can build staging with everything in `free` and skip §5 → free becomes MUST-HAVE verbatim
(§0 degrade-never-filter).

---

## §5-FORMAT. The dossier block (BYTE-FOR-BYTE — this is the contract you match)

`dossier(resolved, authoritative=False)` emits these lines, IN THIS ORDER:

```
--- STAGED SCENE (from >>chevron<<) ---
[if authoritative: a paragraph "AUTHORITATIVE (idle/Nocturne authorship): this staged scene IS the picture …"]
[if camera/eye-axis: "CAMERA: FIRST-PERSON — the shot is from <who>'s eyes. <who> is NOT rendered … looking INTO THE LENS, at the viewer."]
PLACE <id>: <placeDescription or name><axis-note>
    default location: <sceneLocation>
    default lighting: <sceneLighting>
    default mood: <sceneMood>
    default style: <sceneStyle>
    default objects: <sceneObjects>
BEING <id>: <beingDescription or name><axis-note>
    default characters: <sceneCharacters>
    default posture: <scenePosture>
    default expression: <sceneExpression>
    default gaze: <sceneGaze>          [if camera present, gaze rewritten "toward the lens/viewer"]
    outfit <id>: <outfitDescription><axis-note>
        item <id> [worn]: <itemDescription>
STEER <field> → <value>                 [one per resolved field-steer]
DIRECTION (free, no canon): <staging.free>
[trailer paragraph: "Treat these as the cast, props and setting … default … is a PRIOR … STEER sets directly … NEGATE must be ABSENT … ⟨wish⟩ lean toward … DIRECTION is staging to honor."]
--- END STAGED SCENE ---
```

Rules:
- MISSING canon (id not in graph): `PLACE <id> — NOT IN CANON (observer infers the setting)` /
  `BEING <id> — NOT IN CANON (no detail; observer must infer or omit)` / `outfit <id> — NOT IN CANON`.
  **Degrade, never drop** — a missing being still names itself so the steer survives.
- axis-note: `-` REMOVE → " (ABSENT — must NOT appear)"; `~` WISH → " ⟨wish⟩"; etc. (match `_AXIS_NOTE`).
- `desc or name` — prefer the description; fall back to the bare id/name if no canon desc.
- The dossier IS `must_have[0]`. `descriptions` is a SEPARATE looks-only block (descriptions_block).

## expand() return contract (what your Rust produces, = `/api/expand` output)

```
{ must_have: [<the dossier block string>],   # [] only if truly nothing
  descriptions: <looks-only entity canon, string>,
  conversation: <passthrough>,
  chevron_raw: <literal chevron, for the §5b /blink stamp>,
  scene_fields: { depicts:[ids], place:<id>, camera:<id>, chevronDirection:<free>, … } }
```

---

## §5-RESOLVE. staging → canon facts (THE GRAPH HALF — your SPARQL)

For each `{id}` in staging, pull from the local oxigraph named graph:
```
Being  <id> → copia:beingDescription, copia:sceneCharacters/Posture/Expression/Gaze, copia:locatedIn
Outfit <id> → copia:outfitDescription, copia:outfitIncludes → [Item ids]
Item   <id> → copia:itemDescription, copia:affordance
Place  <id> → copia:placeDescription, copia:sceneLocation/Lighting/Mood/Style/Objects
field-steer value → vocab short-description (copia:Pose etc.)
```
The WIN of the graph over file-walk: `outfit→outfitIncludes→items` and `being→locatedIn→place`
are EDGES — one SPARQL with the right OPTIONAL/path traverses the nesting; the markdown
file-walk hand-chases each .md. **Query what Pool already holds.**

⚠️ PREREQUISITE TO VERIFY (Day 83): the canon must actually BE in the indexed graph.
On lUX: `.lex/oxigraph/` is stale (last write Apr 18); the LIVE 539MB graph is
`Pool/index/graph/`. And the worker currently reports `index=null` / no walker running.
So before the SPARQL design: confirm `Copia/Being/sylkie` + predicates are queryable in
`Pool/index/graph`, and resolve the walker/index=null gap — that graph being loaded+current
is the PREREQUISITE for graph-expand. (Don't assume a recent walk populated it.)
