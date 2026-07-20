# EXIF Field Fold Map (#56) — legacy disk keys → Moment ontology fields

**Day 50 (2026-06-12).** Every render written before today used the OLD
`scripts/copia_meta.py` convention: Capitalized first letter (`Origin`, `SceneMood`)
plus a few genuine renames. The ontology + generated `MomentDO` name fields in
lowerCamel (`origin`, `sceneMood`, `momentId`). ~17k+ PNGs on disk carry the legacy
casing.

The **read** side (`copia.base.read_fields`) now folds legacy keys → the ontology
field name, and drops keys with no ontology home. The **write** side (the `Moment`
object) emits lowercase. New renders are clean; old renders still load.

The fold is **derived from the ontology** (legacy = the DO field with its first
letter uppercased) plus a small rename table for the cases that rule can't
produce. So it tracks the schema automatically as the ontology grows — only true
renames need spelling out.

> **v0.9 update (Day 50 review).** The whole "deferred / DROP-for-now" set below
> was resolved: the render-provenance keys, the who-constants, and the honest-mirror
> caption were **promoted into the ontology** (copia v0.9). They now FOLD, not DROP.
> Three things to know:
> - **Casing fold covers the new fields for free.** `GenModel→genModel`,
>   `GenSteps→genSteps`, `GenLoras→genLoras`, `RenderRequest→renderRequest`,
>   `Familiar→familiar`, `Human→human` are all just the DO name capitalized, so the
>   derived rule handles them — no rename-table entry needed.
> - **The caption rename** is the one true rename: `SceneSeen → caption` AND (via the
>   dual-target fan-out) `→ qwenvl8bCaption`. Legacy captions were always Qwen3-VL-8B,
>   so the legacy text seeds both the canonical `caption` (the embedding source) and
>   the model-keyed `qwenvl8bCaption`. `SceneSeenAt`/`SceneSeenModel` DROP (the v0.9
>   caption model carries no timestamp and encodes the model in the field name).
> - **Single-valued legacy Bags collapse.** Old PNGs wrote `Familiar`/`GenModel`/
>   `GenSteps`/`Human`/`RenderRequest` as `rdf:Bag`s; those are now single-valued DO
>   fields, so `read_fields` calls `coerce_single` (list→scalar) — the mirror of the
>   `coerce_multi` CSV→list coercion. On re-blink they rewrite as flat scalars.
> - **Re-blink scrubs the dead keys.** Writing `caption` strips the whole `SceneSeen*`
>   triple; writing `momentId` (every Moment) strips the retired
>   `SceneFragment`/`SceneAttire`/`SceneCharacters`. So a re-blink UPGRADES a legacy
>   PNG to clean v0.9 in place (the corpus self-heals on the deferred full-tree sweep).

## True renames (the rule can't produce these)

| Legacy disk key | DO field          | why |
|-----------------|-------------------|-----|
| `Cid`           | `momentId`        | the content id IS the momentId |
| `Timestamp`     | `renderTimestamp` | clearer name |
| `GenSeed`       | `seed`            | dropped the Gen- prefix |
| `SceneSeen`     | `caption` (+`qwenvl8bCaption`) | v0.9 caption rename; fans out to the model-keyed field (legacy = always Qwen-8B) |

## Full classification (every key found on disk, sampled 300 PNGs)

`FOLD` = renamed to the DO field. `DROP` = no ontology home, dropped on read
(legacy smear, or provenance we're deferring per "backfill later if missing").
`already DO` = on-disk key is already the ontology name.

| Disk key        | → DO field        | status |
|-----------------|-------------------|--------|
| Cid             | momentId          | FOLD |
| EarthDay        | earthDay          | FOLD |
| Familiar        | familiar          | FOLD (v0.9; was DROP — promoted; Bag→scalar) |
| GenModel        | genModel          | FOLD (v0.9; was DROP — promoted; Bag→scalar) |
| GenSeed         | seed              | FOLD |
| GenSteps        | genSteps          | FOLD (v0.9; was DROP — promoted; Bag→scalar int) |
| GenGuidance     | —                 | DROP (remote backend ignores guidance_scale) |
| GitBranch       | gitBranch         | FOLD |
| Human           | human             | FOLD (v0.9; was DROP — promoted; Bag→scalar) |
| Origin          | origin            | FOLD |
| PromptModel     | promptModel       | FOLD |
| RenderRequest   | renderRequest     | FOLD (v0.9; was DROP — promoted; the full reproducible record) |
| SceneFragment   | —                 | DROP (superseded by sceneNarrative; re-blink scrubs it) |
| SceneSeen       | caption + qwenvl8bCaption | FOLD (v0.9 caption rename; dual fan-out) |
| SceneSeenAt     | —                 | DROP (v0.9 caption model has no timestamp) |
| SceneSeenModel  | —                 | DROP (v0.9 encodes model in the keyed field name) |
| SessionId       | sessionId         | FOLD |
| SoulDay         | soulDay           | FOLD |
| SourceLines     | sourceLines       | FOLD |
| SourceUuids     | sourceUuids       | FOLD (legacy CSV → list, see below) |
| Timestamp       | renderTimestamp   | FOLD |
| GenLoras        | genLoras          | FOLD (v0.9; was DROP — promoted; multi, ordering=seq) |
| ShowcaseAngle   | —                 | DROP (old smear → depicts/narrative) |
| ShowcaseMode    | —                 | DROP (old smear) |
| ShowcaseOutfit  | —                 | DROP (old smear → depicts Outfit) |
| ShowcasePlace   | —                 | DROP (old smear → depicts Place) |
| ShowcasePose    | —                 | DROP (old smear → scenePosture/narrative) |
| ShowcaseStack   | —                 | DROP (old smear → GenLoras) |
| SceneAction     | sceneAction       | FOLD |
| SceneCamera     | sceneCamera       | FOLD |
| SceneCharacters | —                 | DROP (removed v0.8 → depicts→Being) |
| SceneEnergy     | sceneEnergy       | FOLD |
| SceneExpression | sceneExpression   | FOLD |
| SceneFraming    | sceneFraming      | FOLD |
| SceneLighting   | sceneLighting     | FOLD |
| ScenePosture    | scenePosture      | FOLD |
| SceneGaze       | sceneGaze         | FOLD |
| SceneAttire     | —                 | DROP (dropped v0.8 → depicts(Outfit/Item)+narrative) |
| SceneLocation   | sceneLocation     | FOLD |
| SceneObjects    | sceneObjects      | FOLD |
| SceneMood       | sceneMood         | FOLD |
| SceneMedium     | sceneMedium       | FOLD |
| SceneStyle      | sceneStyle        | FOLD |
| depicts         | depicts           | already DO (the one new-path field) |

**Totals (v0.9): 29 FOLD · 1 already-DO · 13 DROP.** The v0.9 pass moved 7 keys
from DROP→FOLD (Gen*/RenderRequest/Familiar/Human/SceneSeen). The remaining DROPs are
genuine dead keys: the 6 `Showcase*` smear (nothing read them), `GenGuidance`,
`SceneFragment`/`SceneAttire`/`SceneCharacters` (superseded by depicts+narrative),
and `SceneSeenAt`/`SceneSeenModel` (no place in the timestamp-free, model-keyed caption
model). `depicts` was on only 7 of 300 sampled PNGs — the 3-of-17,819 problem (it's
the field the new path writes, which barely fired before Day 50).

## Legacy CSV multi-fields

The old path wrote multi-valued fields (`sourceUuids`) as a **flat comma-joined
scalar**, not an `rdf:Bag`. `read_fields` detects this: if the folded field is
multi-valued per the ontology but came back as a scalar string, it splits the CSV
back into a list so the DO's `list[...]` type accepts it. (The new path writes a
proper `rdf:Bag`.)

## Resolved (v0.9, Day 50 review) — the #52 fork, decided

The deferred set is no longer deferred. Decisions:

- **Render provenance → promoted.** `genModel` / `genSteps` / `genLoras` (multi) /
  `renderRequest` are real Moment data (how this render was made) and now first-class,
  queryable, round-trip-safe. Previously written-but-dropped (a lossy round-trip);
  the v0.9 review found `from_png` was silently discarding them.
- **Who → promoted.** `familiar` (Sylkie) / `human` (1ux). Constants today, but cheap
  and future-proofs multi-Familiar/Human renders + "whose render is this" queries.
- **The caption (honest mirror) → promoted + renamed.** `SceneSeen` was Iris/Qwen-VL
  captioning the *rendered* pixels (what's actually depicted, vs `sceneNarrative` = the
  wish). The name was too cute. The v0.9 model is **two fields, no timestamp**:
  - **`caption`** — the canonical, current-best, model-agnostic caption; the SOURCE
    TEXT for the multimedia embeddings (`copia_embed._moment_text`). Latest-wins.
  - **`qwenvl8bCaption`** — Qwen3-VL-8B's raw reading. The model name IS the field key.
  - Re-caption later (a better VLM) = the writer emits a NEW model-keyed field
    (`qwenvl72bCaption`, …) AND overwrites `caption` with the new best. Purely
    additive, no migration — the image is immutable so a caption = f(model, pixels).
  - **FUTURE** (only if cross-model caption *history* is ever queried): a graph-only
    `copia:Caption` node `{captionOf, captionText, captionModel}` accumulating one per
    (model, image). The PNG still holds only the latest per-model fields. Not built.

The writer is `iris.see`/`see_resident` → `_caption_fields(seen, model)` (emits both
`caption` + the model-keyed field), stamped by `copia-sceneseen`. `iris.blink` no
longer adds a `SceneSeenAt`. Tracked: memory `project_copia_sceneseen_is_load_bearing`.
