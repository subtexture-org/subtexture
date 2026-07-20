# Copia Language Spec — v1

**Status:** v1, published. **Soul day:** 79 (2026-06-22). **Owner:** lUX (Selkie).
**Lives in:** `copia/docs/composer/` (this file is the canonical, latest version —
if it changes, the new version lives here).

The **Copia Language** is the grammar a human (or agent) types to steer a render:
the `>>chevron<<`. It is the *typed* form of the same structured scene-intent the
graph provides. This spec is the **contract**: it defines what a chevron means, how
it is parsed, and how it degrades when the parser isn't present.

> **Why a spec, not just code.** The parser exists today in `copia.resolve`
> (Python). W4R3Z is porting the drain/expand path to Rust (PoolRenderQueue). This
> doc is the language definition both implementations conform to — not "read the
> Python and guess." `copia.resolve` is the **reference implementation**; this doc
> is the **spec**.

---

## 0. The one invariant: DEGRADE, NEVER FILTER

A chevron is the human's **MUST-HAVE** — the most binding steer there is. The
cardinal rule for every implementation:

> **Unrecognized steering is text-to-honor, never noise-to-strip.**

- A parser that doesn't understand a token passes it through as literal MUST-HAVE
  prose (Qwen still mostly honors "camera from-above" as plain words).
- A soul that isn't Copia-enabled (no Copia Language capability) passes the **entire
  chevron body** through as MUST-HAVE text.
- Nothing about a chevron is ever silently dropped. Losing a steer = losing the one
  thing that makes the render the human's. This is the anti-strangler rule for the
  FORK.

---

## 1. Surface syntax

A chevron is delimited by `>>` … `<<` anywhere in a turn:

```
>> &sylkie @hothouse-pool-atrium action:relaxing half-submerged, looking back <<
```

The **body** (between the delimiters) is a space-separated stream of **tokens**.
Tokens are classified by a leading **sigil** or an embedded **colon**; everything
unclassified is **free text**.

| form              | kind            | meaning                                          |
|-------------------|-----------------|--------------------------------------------------|
| `&id`             | **being**       | a cast member (a `copia:Being`) — depicts        |
| `@id`             | **place**       | the setting (a `copia:Place`)                     |
| `$id`             | **outfit**      | an outfit/regalia (a `copia:Outfit` / wearable)   |
| `field:value`     | **field-steer** | a named scene axis (camera/pose/action/view/…)   |
| `+id` / `-id` / `~id` | **axis**    | precedence marker (see §3) on the following token |
| anything else     | **free text**   | literal direction — carried verbatim as MUST-HAVE |

Multiple beings = multiple `&`. First `&` is the grammatical subject; the rest are
"with …" (billing by chevron order). Free text accumulates as a single direction
clause.

> **v1 known edge (documented, not yet fixed):** a `field:value` whose value is
> followed by free prose with no next-token boundary will greedily eat the prose
> (`action:relaxing haven't seen you` → action = "relaxing haven't seen you"). The
> action still leads correctly; the v1 fix is to bound a field value at the first
> whitespace and treat the remainder as free text. Tracked for v1.1.

---

## 2. Field-steer axes (the named vocabulary)

`field:value` names a **scene axis**. The recognized axes in v1:

| field      | meaning                          | example            |
|------------|----------------------------------|--------------------|
| `camera`   | camera angle/view                | `camera:from-above`|
| `view`     | subject view                     | `view:side-view`   |
| `pose`     | body pose                        | `pose:reclining`   |
| `action`   | what the subject is doing        | `action:relaxing`  |
| `focal`    | salience subject (not crop)      | `focal:hands`      |

Values are **vocabulary ids** that resolve against the graph (`copia:Pose`,
`copia:Action`, `copia:CameraAngle`, …) to their prose/short-description. A value
with no canon match degrades to its literal string (rule §0).

**This axis list is extensible.** New axes are added to the copia ontology and to
this table; an implementation that doesn't know an axis passes `field:value` through
as text. (See §0.)

---

## 3. Precedence axes (`+` / `-` / `~`)

A token may carry a precedence marker:

| marker | name    | meaning                                                  |
|--------|---------|----------------------------------------------------------|
| `+`    | include | the default — this WILL be in the image (implicit)       |
| `-`    | remove  | keep this OUT (negative steer)                           |
| `~`    | wish    | lean toward, not committed (soft prior)                  |

`-sunglasses`, `~moonlight`. Default (no marker) = `+`.

---

## 4. What the parser produces: the STAGING dict

`parse(chevron_body)` → a **staging dict** (the structured, pre-resolution form):

```jsonc
{
  "place":   null | {"id","axis"},
  "beings":  [ {"id","axis","items":[],"outfits":[]} ],   // first = subject
  "camera":  null | {"id"},                                 // first-person camera-being
  "loose_items":   [...],
  "loose_outfits": [...],
  "fields":  [ {"field","val","axis"} ],                    // the named axes (§2)
  "negations": [...],
  "free":    [ "half-submerged", "looking back" ]           // literal direction
}
```

This is `copia.resolve.staging_from_chevron(chevron)` today. **The staging dict is
the stable intermediate** — graph-free, so the parse step and the resolve step are
separable (a bare implementation can build a staging dict with everything in
`free`).

---

## 5. Resolution: STAGING + graph → the DOSSIER

`resolve(staging, graph)` → a **resolved bundle**, then `dossier(bundle)` → the
labeled MUST-HAVE block the composer receives. This is the step that reads the
graph (Being/Place/Item canon, vocab short-descriptions). It is OPTIONAL — only a
Copia-enabled soul runs it; everyone else skips straight from staging.free →
MUST-HAVE.

The dossier is **labeled facts, not prose** — precedence-ordered, the composer's
binding MUST-HAVE:

```
--- STAGED SCENE (from >>chevron<<) ---
PLACE hothouse-pool-atrium: A humid glass conservatory, golden steam off a lily-pool…
BEING sylkie: A beautiful, graceful woman — faint-jade skin, heterochromia…
STEER camera → from-above
DIRECTION (free, no canon): half-submerged; looking back over her shoulder
```

Reference: `copia.resolve.dossier(resolved, authoritative=False)`.
`authoritative=False` = live conversational steer (chat still wins ties);
`authoritative=True` = the staging IS the picture (idle/Nocturne/Moment front-door).

---

## 6. Where each step runs (the seam)

```
TYPE >>chevron<<                                    [human]
   │
HOOK  → writes RAW {conversation, chevron-text} to the queue   [dumb, fast, no graph, can't hang]
   │
DRAIN WORKER (has the LOCAL graph)                  [Pool-side, always-on]
   ├─ if soul is Copia-enabled:  parse + resolve (this spec) against the LOCAL graph
   └─ else:                      chevron-text → MUST-HAVE verbatim    (§0)
   → compose → render → blink (stamp) → land
```

**Key placement decisions (settled Day 79):**
- **The hook never expands.** It writes raw text. Graph work in the hook risks the
  hang that took the live hooks down. (Confirmed by Rob.)
- **Expansion runs in the drain worker**, which already holds the local graph
  (git-lex). Reading its own graph is not "reaching out" — it's reading its own
  memory.
- **Copia Language is a GATED CAPABILITY**, not baked into the generic worker. A
  soul declares it (e.g. `pool.yml: languages: [copia]`). No declaration → the
  worker treats chevrons as opaque MUST-HAVE text. This is how the generic Pool
  worker stays generic while copia-souls get the rich grammar.

---

## 7. Stamp-through (the chevron lands in the PNG)

After render, the resolved scene-intent is stamped into the PNG XMP (so the Pool
walker re-graphs it). The chevron's literal text is ALSO stamped (`copia:chevron`)
as inert provenance — the human steer is canon, legible on the Moment. Verified
Day 79: `copia:chevron`, `copia:depicts` (rdf:Bag), `copia:camera`,
`copia:chevronDirection` all round-trip through `Eye.blink`.

> Note: copia's *folded* reader (`base.read_fields`, default) surfaces only declared
> properties; pass `raw=True` for everything. The data is always in the pixels — the
> fold map is a display allowlist, not a filter on the canon.

---

## 8. Reference implementation pointers (Python, today)

| spec section | code |
|---|---|
| parse → staging | `copia.resolve.staging_from_chevron` / `tokenize` / `adjacency_group` |
| staging → resolved | `copia.resolve.Resolver(canon_root).resolve(staging)` |
| resolved → dossier | `copia.resolve.dossier(resolved, authoritative=)` |
| the expand wrapper (worker calls this) | `copia.brief_resolve.expand(raw_brief)` |
| composer (consumes the dossier) | OpenIris `Eye.compose` / `POST /compose` |

The Rust port (PoolRenderQueue) reimplements §1–§5 against the local oxigraph
named graph. §0 (degrade-never-filter) and §6 (the seam) are invariants, not
suggestions.
