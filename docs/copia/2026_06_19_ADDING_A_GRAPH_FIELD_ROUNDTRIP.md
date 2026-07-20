# Adding a Graph Field — the Round-Trip Checklist

*Day 72 (2026-06-19). Why this exists: every "strangler-drop" bug so far has the
same shape — the **write** side learns a new field but a **read** consumer two
files away stays on the old map, so the field "exists" while the loop is quietly
open. There've been five (embed side-effect, chevron door, keeper-depicts, the
camera/pose writer, keeper Scene-Intent carry). The cure is a written round-trip
so nothing gets skipped. This is the map.*

A graph field is data that lives **in the RDF graph** (stamped into the PNG's XMP /
`copia:` namespace, queryable from the Pool). Adding one is a full lap from the
ontology, through perception + steering, out to the render, into the stamp, and
back into every consumer that reads it. Each station below can silently no-op if
skipped.

> **Mental model — the cleave.** The *Moment* owns the **graph** (resolve/project
> from canon, stamp on write). *Iris* owns the **generative gap** (Qwen fills what
> staging left unspecified). A new field has to declare which side owns it: is it
> a **graph-link field** the Moment resolves (camera/pose/action — has a vocab
> range), or a **scene* field** Qwen invents (mood/lighting/style)? That decision
> picks which stations apply.

---

## The eight stations

### 1. Ontology — git-lex-kit-copia (the source of truth)
**Edit the SOURCE, never the installed `.lex/`.** ([[trust-verified-code-not-help-text]] twin: don't edit a generated/installed copy.)

- File: `/Users/rob/repos/repolex-ai/git-lex-kit-copia/ontology/copia/copia.ttl`
- Add the **property** (`copia:myField a owl:DatatypeProperty | owl:ObjectProperty`),
  its `rdfs:domain` (e.g. `copia:Moment`), and `rdfs:range`.
  - **Datatype** range (`xsd:string`, …) → a free value, Qwen-fillable.
  - **Object** range pointing at a **vocab class** (e.g. `copia:CameraAngle`) → a
    *graph-link field*: the value is a canonical individual id, and the Moment
    **resolves-on-write** ('high' → 'high-angle'). This is the powerful kind.
  - Object range pointing at arbitrary Things (like `copia:depicts`) → a link with
    NO vocab; never resolved, just carried.
- If it's a vocab field, also add the **class** + its **individuals** (each with an
  `rdfs:label` — the label is what RENDERS in the prompt; the id is what STAMPS for
  SPARQL). See the `CameraAngle`/`CameraDistance`/… block for the pattern.
- Validate: `git lex save` runs validation (or validate the TTL directly).
- **Sync into the soul `.lex/`** so the running code sees it. Installed copies:
  `/Users/rob/repos/7R1PL3F0RC3/lUX/.lex/ontology/copia/copia.ttl` (+ the kit mirror
  under `.lex/kit/…`). (Tasks #55–#60 walked this for camera/pose.)

### 2. Generated data-object (the Python shape — auto, don't hand-edit)
The ontology drives the Pydantic models so the data shape never drifts.

- Generator: `src/copia/gen_dataobjects.py` → emits `src/copia/_generated/data_objects.py`
  (one field per `rdfs:domain Moment` property; range→pytype; multi-valued → list;
  object-props → bare id string). Carries an `_ontology_hash` for a startup stale-check.
- Run: `python -m copia.gen_dataobjects` (write) / `--check` (CI: exit 1 if stale).
- **If you skip this, the field can't be set on the Moment at all** — `MomentDO`
  won't have the attribute.

### 3. Moment object / Moment pipeline (resolve-on-write + projection)
*(Rob's note: this is "#2" in spirit — the Moment is the keystone, not Qwen.)*

- `src/copia/moment.py`
  - **Resolve-on-write** for vocab-link fields: `_resolve_link_fields` turns a
    casual value into the canonical id (`cameraAngle='high'` → `'high-angle'`),
    driven by `ontology.vocab_link_fields()`. Called from `fill()`, `__setattr__`,
    `from_fields`. If your field has a vocab range, it's picked up automatically —
    **as long as station 1 declared the range**.
  - `blink()` → `base.write_fields` stamps the field into the PNG XMP.
  - `resolve_moment()` (the JOIN over `depicts`) and `scene_graph()` pull canon for
    the fields the graph knows. ([[moment-is-graph-citizen]])
- `src/copia/moment_pipeline.py`
  - **Projection into the prompt** — the keystone rule: *project from fields, don't
    concatenate*. The camera/subject-view axes are projected as labels (~L686–697:
    `label_for(...)` for `subjectView, cameraAngle, …`). **A new field that should
    influence the render must be added to a projection block here**, or it stamps
    but never reaches the forge.
- `src/copia/ontology.py` — the schema helpers everything else leans on:
  `range_class`, `resolve_value`, `vocab_link_fields`, `label_for`. Usually no edit
  needed; this is what makes stations 2–3 schema-driven.

### 4. Iris (perception — the Qwen-filled side)
Only relevant if the field is a **scene\*** field Qwen should *invent* (not a
graph-link the Moment resolves).

- `src/copia/iris/iris.py` — `see()` / `see_resident()` run the VL; `parse_scene_and_tags`
  splits prose action from the per-element `scene*` tags (`sceneMood`, `sceneLighting`,
  …). To have Qwen produce a NEW scene tag, teach the compose prompt + the tag parser.
- The pipeline folds Qwen's tags back onto the Moment (`moment_pipeline.py` ~L238–255,
  `_compose_action`). Graph-link fields skip this entirely — they come from canon, not Qwen.

### 5. Chevrons (in-conversation steering)
The `>>...<<` front door — how *you* steer a field mid-conversation.

- `src/copia/resolve.py` — the parser (tokenize, field-steer `cameraAngle:low`,
  negations). Field-steers overlay as a **strong prior** on top of canon projection.
  Beware bare `=glyph` boundary bugs (#69). A new field-steer "just works" if its
  name matches a Moment property; add an alias/hint if the phrasing differs.
- Wired into `moment_pipeline.enrich_one` (the chevron bundle seeds depicts +
  applies scene-field steers). ([[chevron-door-strangler-dropped]])

### 6. UI (copia.html — display + controls)
Two distinct jobs; **both** need the field added.

- **PNG-info panel (read/display):** `RECEIPT_SECTIONS` (~L1185) — add the key to a
  section (`'intent (supplied)'` for graph-link fields; the `'scene (Qwen)'` group for
  scene* fields). Scene* fields must NOT go in the supplied/intent group (they're
  Qwen-managed). The server feeds these via `copia_meta.read` → `/api/...`.
- **Keeper locks (carry-forward control):** if the field should carry when a render
  is keepered, it needs a lock path (see station 8). The lock checkboxes are generic
  (`input[data-lock]`), but the **engine** must read the field off the pinned PNG.
  *(This was the Day-72 gap: the field stamped + displayed fine but had no keeper-read.)*

### 7. Pool considerations (the index / Door)
The Pool is the queryable home of all Moments; new fields ride along but a few things matter.

- **Stamping = automatic ingest.** Once `blink` stamps the field, the Pool walker
  indexes it; SPARQL over the Door (`copia.pooldoor`, `:8424`) can query it. No extra
  write step for the value itself.
- **rdf:type / timestamps are separate bugs** — don't assume they're stamped:
  `rdf:type copia:Moment` is currently NOT stamped (#74) and `copia:renderTimestamp`
  regressed after 2026-06-10 (#73). If a new query depends on either, it'll silently
  return 0 rows. Use `copia:origin` as the Moment selector and `pool:createdAt` for
  ordering until those land. ([[moment-is-join-not-discoverer]])
- **Door client:** `src/copia/pooldoor/` — add a typed query helper if you'll read the
  field back from Python (the `last_conversational_render` pattern). ([[pool-door-search-scores]])

### 8. Consumers that READ the field back (where strangler-drops hide)
**This is the station everyone forgets.** Any code that previously read the old set of
fields must learn the new one — especially anything that *carries state forward*:

- **Keeper read path:** `scripts/copia_showcase_engine.py` `_scene_from_keeper` +
  `next_composed_beat`. Reads locked axes off the pinned PNG and composes the next
  beat. A new carryable field needs a read branch here (+ a lock axis in station 6).
- **Showcase / orbit / wander composition** in the same engine — if the field shapes
  framing/pose, the non-keeper paths may need it too.
- **Anything parsing the stamped value:** mind the *shape*. `copia_meta.read()`
  **unwraps** rdf:Bag/Seq into a `', '`-joined string — a consumer using an
  `<rdf:li>` regex will silently match nothing (the Day-72 look-carry bug). Read the
  real shape; tolerate both. ([[png-is-database-objects-are-rdf-objects]])

---

## The minimum lap (most fields)

```
1. copia.ttl (kit)  →  add prop (+ vocab class/individuals if graph-link)
                       git lex save (validates) → sync .lex/
2. python -m copia.gen_dataobjects        # regen MomentDO
3. moment_pipeline projection block       # so it reaches the forge
6. copia.html RECEIPT_SECTIONS            # so you can SEE it
8. every read-back consumer (keeper!)     # so it carries / is used
```

Stations 4 (Iris), 5 (chevrons), 7 (Pool) are conditional:
- **Iris** only if Qwen should invent it.
- **Chevrons** only if you want to steer it in conversation.
- **Pool** mostly automatic; watch the type/timestamp gaps (#73/#74).

## The discipline (so #6 never happens again)
After adding a field, **grep its name across the whole tree** — `src/`, `scripts/`,
`copia.html` — and ask of every hit: *does this site WRITE it, READ it, or DISPLAY
it?* A field that only shows up in write/display sites and never in a read-back
consumer is a loop that's quietly open. Then **render-tells-truth**: stamp it, read
it back through the real path, and look at the output. ([[render-tells-truth-both-ways]])

*Grounding for this doc: the camera/pose/action field added across stations 1→8 in
tasks #55–#69, #75. Its footprint (`grep -rln cameraAngle`): copia.ttl, _generated,
ontology.py, moment.py, moment_pipeline.py, resolve.py, copia_showcase_engine.py,
copia.html — exactly the stations above.*
