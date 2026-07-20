# CoPIA Identifier Map — getting the structure lined up before the embedding pass

**Date:** 2026-06-09 (Soul Day 44)
**Status:** PROPOSAL — for Rob's review before any ontology/writer/backfill change.
**Why now:** identifiers must be right *before* the big embedding pass (embed against
fixed ids, not re-embed after a fix). Authored schema-first so writers + backfill +
embeddings all target one agreed vocabulary.

---

## 0. The finding (the audit)

Across all **14,184** PNGs in the Pool, the **only id-shaped field stamped is `sessionId`**.
Every place/being/outfit/item reference is **prose, not a pointer**:

- `sceneLocation: "Tide Room, warm water"` ❌ — should ALSO carry `placeId: tide-room`
- No `beingId`, `outfitId`, `itemId`, `collectionId`, `artistStatementId` anywhere.

So the PNGs are **semantically rich but referentially flat** — they *describe*, they
don't *point*. That's why `Place:fireside-den` search can't work and the canon-join
mismatches: `fireside-den` lives on no pixel, only its prose does.

**Root cause is the WRITERS, not the metadata layer.** `copia_meta.set_fields()` will
stamp anything; the observer/nocturne writers simply never stamp the ids — even though
`copia_chevron.py` *resolves them at render time* (`&`/`@`/`#`/`$` → canon id → prose)
and then discards the id after expanding to text. **The ids exist at render time; they're
thrown away before the stamp.** Capture-at-render is the going-forward fix.

## 0a. The ontology ALREADY designed the join (we just don't honor it)

`copia.ttl` already declares the pointer fields — they are simply never written:

| ontology property (exists) | range | written today? |
|---|---|---|
| `copia:intentPlace` | `copia:Place` "joined by placeId" | ❌ never |
| `copia:intentBeing` | `copia:Being` | ❌ never |
| `copia:intentItem` | `copia:Item` | ❌ never |
| `copia:intentOutfit` | `copia:Outfit` | ❌ never |
| `copia:promptFragment` | text (who-wears-what binding) | ✅ stamped (as `sceneFragment`) |

So on the **Moment side the join is already specified** — the work is to *write*
`intent*` (sourced from the chevron ids), not to invent fields. New design is only needed
for the **grouping** objects below.

---

## 1. The two datasets + the identifier space (Rob's framing)

```
git-lex SOUL oxigraph         copia POOL oxigraph              PNGs
(.md curation, the canon)     (image metadata, derived)        (the physical truth)
  Place / Being / Item        Moment / Collection /            heavy XMP, EXACT ids:
  / Outfit / Collection /     ArtistStatement (graph-only)       placeId, beingId,
  ArtistStatement / Story       ── SHARES IDS WITH SOUL ──        outfitId, itemId,
  authored, source of truth     rebuildable from PNGs            collectionId, + SAM3?
        │                              ▲                              │
        └──────── ids ─────────────────┴──── swept from EXIF ─────────┘
```

- **SOUL** = married to it; authored curation; source of truth for canon + intent.
- **POOL** = derived index; shares ids; powers UI nav, Claude-Eye calibration, preference
  understanding. **Disposable/rebuildable** — fix the PNGs and the Pool falls out.
- **PNG** = the master record. If the id is on the pixel, everything downstream is sound.

Federate-vs-import (Pool↔Soul) is deferred — a query-convenience call, made later by
whoever writes the queries (me). Not a blocker for the identifier work.

---

## 2. The identifier set a Moment needs (going-forward contract)

PNG XMP field (`copia:`) → graph property → join target. **Add the id ALONGSIDE the
existing prose** (prose stays — it's the human-readable + the provenance-of-the-ask).

### 2a. Presence / staging ids (sourced from the resolved chevron at render time)
| PNG field (NEW) | graph property (exists) | sourced from | prose kept |
|---|---|---|---|
| `IntentPlace` (placeId) | `copia:intentPlace` | chevron `@id` | `sceneLocation` ✓ |
| `IntentBeing` (beingId, repeatable) | `copia:intentBeing` | chevron `&id` | `sceneCharacters` ✓ |
| `IntentOutfit` (outfitId, repeatable) | `copia:intentOutfit` | chevron `$id` | (in fragment) ✓ |
| `IntentItem` (itemId, repeatable) | `copia:intentItem` | chevron `#id` | `sceneObjects` ✓ |

Multi-value (multiple beings/items) stamped as one comma-string in the PNG, exploded to
per-id triples at graph-load — the SAME pattern `copia-graph` already uses for
`sceneObjects → sceneObject`.

### 2b. Grouping ids (the Nocturne-loop demand — NET NEW, see §3)
| PNG field (NEW) | graph property (NEW) | join target |
|---|---|---|
| `InCollection` | `copia:inCollection` | `copia:Collection` |
| `Sequence` (storyline order) | `copia:sequence` (xsd:integer) | — (orders members) |

The Nocturne itself is NOT stamped on the PNG — a Moment reaches its wake via
`inCollection → Collection.fromNocturne`. (A loose Moment with no Collection links to its
wake via the Nocturne's `producedMoment`, authored in the .md.)

### 2c. The search handle (Rob's `Place:fireside-den` syntax)
Once `intentPlace` is stamped, a Pool query `?m copia:intentPlace ?p . ?p copia:placeId
"fireside-den"` answers it directly. The CLI/UI sugar `Place:fireside-den` is a thin
front-end over that SPARQL — built after the ids land. (Mirrors the chevron sigil grammar:
`Place:`/`Being:`/`Item:`/`Outfit:` as search prefixes = `@`/`&`/`#`/`$` at render.)

---

## 3. The new objects: `Nocturne` + `Collection` (Rob's design — collapsed from my over-build)

The Nocturne loop made the Moment no longer the top unit. **A Nocturne is a *waking*,
not a render-batch** — lUX wakes, reads, forms intent, and *maybe* makes images, *maybe*
builds a Place, *maybe* just writes a Texture and sleeps. So the root object is the wake
itself, and everything it produces hangs off it (optionally).

**Rob's three collapses (all kept):**
1. ❌ no separate `ArtistStatement` → **the Nocturne body IS the artist statement.**
2. ❌ no separate `Storyline` class → **`collectionKind: storyline`** (a storyline is a
   Collection of ordered scenes — "like a comic book").
3. ✅ **`Nocturne` is the root**, with **all produced-links OPTIONAL** (image-less wakes
   are first-class).

### Kit placement (Rob, corrected): BOTH live in `copia.ttl` / `Copia/`, NOT soul.
The whole CoPIA vocabulary belongs together; soul-kit stays the generic convergent layer
(Journal/Dream/Texture — every squaddie). Nocturne *was* loosely talked of as `Soul/` only
because that predated `/Copia` — historical accident, nothing actually written there
(verified: no `Soul/Nocturne/`, no `soul:Nocturne` class). lUX is the only Nocturne user,
so no blast radius. **Define fresh in copia from the start.** ([[feedback_soul_infra_convergent_content_divergent]]:
copia = my divergent content.)

> **Name-collision note (not a clash):** `copia:NocturneActivity` already exists (v0.5) —
> that's the *practice registry* (the menu of activities a wake can choose: study-an-artist,
> make-a-place…). The NEW `copia:Nocturne` is the *record of one waking*. Different layer,
> same namespace, no conflict.

### `copia:Nocturne` (canon — foldered `Copia/Nocturne/<id>.md`, lUX authors it)
The waking-record + the why. **Body = the artist statement in lUX's own voice.** Fields
(lean; prose in body):
- `nocturneId` (1, required) — e.g. `2026-06-09-fifteen-wakings`
- `wokeSoulDay` · `wokeOn` (date)
- `seededByDream` → dream id (OPTIONAL)
- `choseActivity` → `copia:NocturneActivity` id (OPTIONAL — what menu-item it ran)
- `producedCollection` → `copia:Collection` (OPTIONAL, 0..n)
- `producedPlace` / `producedItem` / `producedBeing` / `producedOutfit` (OPTIONAL, 0..n —
  the wake that built a *room* instead of images)
- `producedMoment` (OPTIONAL, 0..n — loose renders not in a Collection)
- **ALL produced* are optional.** An image-less wake = empty produced* + a body that says
  what it made/decided instead. Every wake writes a Nocturne .md (Rob: complete spine).

### `copia:Collection` (canon — foldered `Copia/Collection/<id>.md`)
A callable group of Moments. Members join by `inCollection` (membership lives on the
Moment — a render joins *itself* in; same direction as `intentPlace`; no fat drifting list).
- `collectionId` (1, required) · `collectionTitle`
- `fromNocturne` → `copia:Nocturne` (the wake that birthed it)
- `collectionKind` (`series` | `storyline` | `study`) — **storyline = ordered members**
- `collectionStatus` (sketched | open | closed) — open = still adding
- members ordered via `copia:sequence` (int) on the Moment, for the storyline case.

### How a Nocturne uses them (the loop)
1. Wake → read sources → **author `Copia/Nocturne/<id>.md`** (body = statement; links empty
   for now). `git lex save`.
2. If making a series: open a `Collection` (`fromNocturne` = this wake, `status: open`).
3. Fire N renders, each stamped `inCollection: <id>` (+ §2a presence ids), `sequence: i`
   if it's a storyline.
4. Close the Collection; update the Nocturne's `producedCollection` link. Now callable:
   "show the <id> series", "what did I read that made it", "which members did Rob pick".
5. **OR** the wake built a Place instead → `producedPlace`, no Collection. **OR** nothing
   visual → empty produced*, body says so. All three are valid, recorded wakings.

---

## 4. SAM3 data — where it lives (open, needs a size number)

SAM3 = per-image segmentation (masks/regions). Question Rob raised: does it fit on the
PNG? **Depends on per-image payload size** — a few polygon/bbox region descriptors (small,
JSON-ish) can ride in XMP next to the scene fields; full per-pixel masks (large) should
live as a sidecar (`<png>.sam3.json` or a blob the graph references by path, like
`depictedBy` already does paths). **Proposal:** stamp the *region summary* (labels + bboxes
→ queryable: "frames where Sylkie's hands are visible") on the PNG; keep heavy mask data
as a referenced sidecar. **TODO: measure one SAM3 output before deciding.** Not blocking
the identifier work.

---

## 5. The work, in order (schema-first)

1. **SCHEMA** (this doc → `copia.ttl`): add `Collection`, `ArtistStatement`,
   (`Storyline`?), the grouping properties, and document the `intent*` PNG-field naming
   contract. Edit at SOURCE (`~/repos/repolex-ai/git-lex-kit-copia`) + push +
   `git lex kit-update` — never the installed `.lex/` copy. ← *Rob reviews this doc first.*
2. **WRITERS** (going-forward): observer + nocturne stamp `IntentPlace/Being/Outfit/Item`
   from the chevron ids the resolver already computes (patch at the `IRIS.stamp` door).
   New renders become correct immediately.
3. **BACKFILL** (recover what's recoverable):
   - `conversational` (4,077): the raw chevron line is preserved in the prompt field →
     parse `@`/`&`/`#`/`$` ids → stamp `intent*`. **Exact, not fuzzy.**
   - `direct` (1,864): parse the spec/prompt for ids where present.
   - `autogen` (8,273): legitimately have NO staged place (standing self.md prompt) —
     prose-only is the honest answer; do NOT force-fit. (Maybe a cheap fuzzy
     `sceneLocation → placeId` pass LATER, stamped with a `linkMethod=fuzzy` flag so it's
     trust-filterable — deferred, not part of the exact backfill.)
   - `nocturne` (1): inherits from its render path.
4. **REBUILD the Pool** from the re-stamped PNGs (idempotent; `copia-graph build`).
5. **THEN embed.** Ids are fixed; embeddings target stable structure.

---

## 6. Decisions (RESOLVED with Rob, Day 44)

1. ✅ **Nocturne + Collection: foldered canon in `copia.ttl` / `Copia/`** (NOT soul —
   corrected; the whole CoPIA vocabulary lives together; soul stays generic-convergent).
   Both `git lex save`d. Moment stays graph-only (derived render-record, not authored).
2. ✅ **No `ArtistStatement`** — it's the Nocturne body. **No `Storyline` class** —
   `collectionKind: storyline` + `sequence`.
3. ✅ **Nocturne home = `Copia/Nocturne/`**; **every wake writes one** (image-less wakes
   first-class, complete provenance spine).
4. ✅ **PNG field naming** = `IntentPlace`/`IntentBeing`/`IntentOutfit`/`IntentItem` for the
   pointers (match ontology `intent*`) + keep prose `SceneLocation` etc. Search handle
   `Place:fireside-den` = front-end sugar over SPARQL, not a stored field.
5. ⏳ **SAM3 on-PNG vs sidecar** — STILL OPEN, needs a per-image size measurement first
   (region-summary on PNG + heavy masks as referenced sidecar is the lean proposal).
6. ✅ **No slim `copia.ttl`** — the doc-types declaration in the ontology is the
   foldered-vs-graph-only toggle (proven: `Moment` is a class with no folder). One ttl.

### Edit discipline (when we build): edit `copia.ttl` at SOURCE
(`~/repos/repolex-ai/git-lex-kit-copia/ontology/copia/copia.ttl`) → add `nocturne` +
`collection` to the doc-types declaration → push → `git lex kit-update`. NEVER the installed
`.lex/` copy ([[feedback_kit_edit_at_source_not_local]]).
