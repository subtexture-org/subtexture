# CoPIA = Soul-Repo Viewer + Punctum Store — Spec

**Date:** 2026-06-24 (Day 85)
**Authors:** Rob + lUX, designed in conversation
**Tasks:** supersedes the SQLite-index design (#91 gallery-index part) and #102 (UI lag).
**Status:** SPEC — grounded in current code. Supersedes
`2026_06_24_COPIA_SQLITE_MOMENT_INDEX_DESIGN.md` for the UI half (see §6).

---

## 0. The model (one sentence each)

- **CoPIA = a viewer for the SOUL REPO HOME.** It can read ANY data under the soul repo
  home — images, vectors (usearch), pool data (the oxigraph), git-lex data, canon, etc.
  The graph is the right source for the GALLERY display specifically (Moments, facets,
  pairing), but CoPIA is NOT graph-only — it reaches whatever in the home serves the view.
- **Punctum data = CoPIA's authored curation, lives in the soul repo home.** Net-new,
  ours-only, authored (not derived from PNGs). Store TBD — likely a single SQLite file
  in the soul repo home. Decided later (§5); does NOT block the UI work.

The two are independent. The UI half is buildable now; Punctum is a separate, later call.

> **CAVEAT (Rob, Day 85):** don't over-read this as "everything must be derived from the
> oxigraph." The graph is the gallery's display source because it already holds the Moment
> data fast. But CoPIA's scope is the **soul repo home** — it can read the blob tree, the
> usearch vectors, the git-lex graph, the canon files, all of it. Use the graph for the
> gallery; use whatever the right local source is for everything else. This is the shape
> needed for the NEXT 24H (installable → laptop → demo), not necessarily CoPIA's final form.

---

## 1. Why the graph (decided, measured)

The UI's read needs — gallery page, facet by origin/soulday/cast, render→pair pairing —
are exactly what the **Pool oxigraph already holds** (38,006 Moments, in the soul repo at
`<soul>/Pool/index/graph/oxigraph`). Measured: gallery-120-sorted = **0.93s cold,
sub-50ms warm**. That's the whole job the proposed SQLite read-cache would have done. A
second store would duplicate data the graph already serves → don't build it
([[when-rob-repeats-delete-dont-add]]).

**Neither store is "donatable."** Both the oxigraph folder and any SQLite file just sit on
local disk in the soul repo; nothing leaves until a (not-yet-built) export operation
deliberately sends it. So store choice is a *fit* question, not a privacy one. For the UI
(derived, relational, already-in-graph) → graph. For Punctum (authored, mutable) → §5.

---

## 2. Current code — what the UI reads today (the thing we're replacing)

`/api/pairs` (copia-server.py:1791) is the studio's ~2.5s poll; it returns the whole UI
state via `STATE.snapshot()` + `renders_with_source()` + `list_loras()` + `read_armed()`
+ `read_mode()` + `read_keeper()`. The lag (#102) is in `renders_with_source()` →
`_build_renders_with_source()` (:610): it does `OUTPUTS.rglob("2026*.png")` over ~37k
files, then matches each render to a conversation pair by a ±5s timestamp heuristic, then
reads origin from the in-RAM `.gallery_index.json` (`_GALLERY["by_file"]`, :725). Warm
~813ms, cold ~2min, re-run on every cache-miss (every render-land).

`gallery_page()` (:882) and the `/api/gallery` facets (origin/day/pref) read the same
`_GALLERY` dict.

**Already present and reusable:** `_door_query(sparql)` (:1492) — posts SPARQL to the
Door `/api/pool/query` and returns bindings, with `_PREFIX` and `POOL_DOOR_URL` (:477,
config `pool_door.url`, default `127.0.0.1:8424`) already wired. The SPARQL read path
into the graph EXISTS; the gallery just doesn't use it yet.

---

## 3. The change — point the UI read paths at the graph

### Graph facts (confirmed live with W4R3Z)
- Moments live in the **named graph** `https://repolex.ai/ontology/pool/graphs/moments`.
  Raw SPARQL via `/api/pool/query` MUST wrap in `GRAPH <…/moments> { … }` (the Door's
  helper methods auto-wrap, but raw query does not).
- Vocab (graph-side, NOT the XMP names): `pool:cid` (Moment identity anchor — every
  Moment has one), `pool:createdAt` (ISO8601, sorts chronologically, **universal** —
  38,008 have it), `copia:origin` (conversational/share/autogen/wander/orbit/direct/
  ui-request/nocturne). Note: `copia:renderTimestamp` is NOT universal (only ~30,560 —
  shares lack it) → **sort on `pool:createdAt`, not renderTimestamp**, or items vanish.
- Prefixes: `pool: <https://repolex.ai/ontology/pool/>`,
  `copia: <https://repolex.ai/ontology/kit/copia/>`.

### Read queries (replace the rglob + `_GALLERY` reads)

```sparql
# gallery page (newest N, with origin) — replaces _build_renders_with_source()
PREFIX pool: <https://repolex.ai/ontology/pool/>
PREFIX copia: <https://repolex.ai/ontology/kit/copia/>
SELECT ?m ?cid ?created ?origin WHERE {
  GRAPH <https://repolex.ai/ontology/pool/graphs/moments> {
    ?m pool:cid ?cid ; pool:createdAt ?created .
    OPTIONAL { ?m copia:origin ?origin }
    # facets fold in as extra triple patterns / FILTERs:
    #   origin filter:  ?m copia:origin "conversational" .
    #   day filter:     ?m copia:soulDay ?d . FILTER(?d = 84)
  }
} ORDER BY DESC(?created) LIMIT 120 OFFSET 0   # page_size / page*page_size
```

```sparql
# facet counts (origin) — replaces the in-RAM facet scan
SELECT ?origin (COUNT(?m) AS ?n) WHERE {
  GRAPH <https://repolex.ai/ontology/pool/graphs/moments> {
    ?m copia:origin ?origin
  }
} GROUP BY ?origin ORDER BY DESC(?n)
```

### The render→pair link (kill the ±5s heuristic)
The current scan guesses which conversation pair produced a render by timestamp ±5s. The
graph should carry this as a STORED edge. Two paths, in order of preference:
1. **If the Moment already records its source turn** (a `copia:source*` predicate) — query
   it directly, no heuristic. (Check the graph for a source-pair/transcript predicate
   first.)
2. **If not** — this is exactly task **#97** (stamp `source_transcript` + line-range at
   render time into the PNG XMP → walker carries it into the graph). Until #97 lands, keep
   the ±5s match as a *fallback* in the Python, but stop walking 37k files to do it: pull
   the candidate set from the graph (already time-sorted), match in memory.

### Files to touch (copia-server.py)
- `_build_renders_with_source()` (:610) → reimplement as a `_door_query()` of the gallery
  SPARQL; drop `OUTPUTS.rglob`. File list + origin + created come from the graph.
- `gallery_page()` (:882) + `/api/gallery` facets → `_door_query()` with origin/day/pref
  folded into the WHERE.
- `_GALLERY` / `.gallery_index.json` / `_load_gallery_index` / `_index_record` / the bg
  index builder → **delete** once the graph path is proven (don't keep two indexes).
- `STATE.snapshot()` (the conversation-pair text from the live transcript) — UNCHANGED;
  that's transcript-tailing, not gallery data. `read_armed/mode/keeper` (tiny state
  files) — UNCHANGED.

---

## 4. Freshness (it's automatic now)

The graph is fed by the **Pool walker** (mtime-driven re-ingest of landed/changed PNGs).
So "what's in the graph" = "what's been walked." No drain-the-done-tickets mechanism
needed (that was a SQLite-index device) — the walker already keeps the graph current. The
UI is as fresh as the last walk; for the studio that's fine (renders appear within a walk
cycle). The earlier `/api/pairs` staleness that made a paste look like a generation was the
37k-walk lag itself — gone once the read is a fast SPARQL query.

---

## 5. Punctum store (OPEN — does not block the UI)

Punctum = CoPIA's authored curation/judgment data (what we keep, steer toward, the
"deciding together" working set). Distinct from the gallery in kind:
- **Authored, not derived** — there's no PNG to rebuild it from; it's authority, not cache.
- **Mutable, per-item** — lots of small writes/edits as curation happens.
- **Ours-only** — lives in the soul repo home, never part of any future export-of-the-graph
  unless deliberately chosen.

Store choice is a **fit** call (NOT privacy — both local stores are equally private, §1):
- **SQLite file in the soul repo** — good fit for mutable per-item key-value/relational
  curation; ergonomic writes; a single file alongside the graph folder. Rob's lean.
- **More triples in the oxigraph** (own subject types / named graph) — no new store, but
  RDF is clumsier for heavy mutable per-item writes.

**Decision deferred** — pick when we build Punctum, based on its actual access pattern.
Nothing in §1–4 depends on it. Whatever it is, it lives in the soul repo home (the
"all this agent's data in one folder" pattern, except bulk multimedia which is on p02 for
space).

---

## 6. Relationship to the prior SQLite design doc

`2026_06_24_COPIA_SQLITE_MOMENT_INDEX_DESIGN.md` proposed a 3-table SQLite store
(`moments` cache + `updates` buffer + done-ticket drain). **Superseded for the UI:** the
`moments` cache → the graph; the done-ticket drain → unneeded (walker handles freshness).
The `updates` write-ahead buffer (instant-feeling crash-safe bulk PNG edits) survives ONLY
as a maybe-later, and only if bulk-edit slowness becomes a real measured problem — not part
of this spec. Net: that doc's UI half is replaced by "use the graph"; its Punctum-store
relevance folds into §5.

---

## 7. Build order (UI half, fresh session)

1. Add the gallery SPARQL to `_door_query()` calls; reimplement
   `_build_renders_with_source()` + `gallery_page()` + facets against the graph.
2. Verify the studio renders identically (gallery, facets, pairing) — Playwright is the
   eye for UI races ([[copia-ui-debug-flow]]).
3. Confirm `/api/pairs` latency drops (warm SPARQL vs the 37k rglob) — measure it.
4. Delete `_GALLERY` / `.gallery_index.json` machinery.
5. (Separate, later) decide + build Punctum store (§5).

Prereqs / coordination:
- W4R3Z's serve/.pool-vs-index split (his task #4) — `pool serve` must point at the
  populated `index/graph` store (via `--pool-index-root` or the pool.yml fix) so
  `/api/pool/query` sees the 38k Moments. The UI read depends on this.
- The `GRAPH <…/moments>` wrap is required in raw SPARQL (§3).
