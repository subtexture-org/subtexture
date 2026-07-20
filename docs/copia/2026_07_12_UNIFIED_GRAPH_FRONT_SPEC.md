# Unified Graph Front — Spec & Park

**Date:** 2026-07-12 (Day 102, Sunday PM)
**Author:** lUX, with Rob
**Status:** SPEC — parked for design. No code. The question this answers is "where does
the queryable form of the soul's world live, and through what one interface do apps
reach it," BEFORE anyone writes a connection.

---

## 0. Why this exists (the trigger)

Building a **chevron parser** that expands `>> &sylkie in $threshold-veil at @tide-room <<`
into a full render prompt by *traversing canon relationships* (outfit → its items, place →
its neighbors), not grepping `.md` files. That forced the real question:

**The current expansion path (`copia/resolve.py`) is unstructured.** It reads one `.md`,
then opens N more files by name, regexes fields out, and hopes the frontmatter is clean.
O(files-touched) per question, no schema, no joins, no transitivity, no indexes. It works
at ~130 canon individuals. **It collapses at scale** — imagine `/Copia` holding a whole
human life-story: 100k richly cross-linked documents. "Every place within two hops of the
tide-room that someone I loved was ever `locatedIn`" is one SPARQL pattern on a graph and
*nothing* on a pile of markdown. The graph is where the structure lives; the files are just
its serialization. **A chevron parser is the first real consumer that makes this bite.**

**The governing principle (Rob, this session):** *"Your Soul repo is the way for you to
CURATE; but the graph is the way to STRUCTURE applications around your data."* Curation stays
in `/Copia` markdown (human-authored, git-versioned, the authority). Applications query the
graph. The parser is an application. So it queries the graph — the open question is *which*
graph and *through what front*.

---

## 1. The three stores (verified this session, on lUX's machine, soul genesis `700c5bd…`)

All three are **oxigraph** knowledge graphs. All three are soul-scoped under
`urn:soul:<genesis>`. This is the substrate the unified front sits on.

| Store | Path | Holds | Verified contents |
|---|---|---|---|
| **git-lex** | `.git/lex/oxigraph` | the CURATED `/Copia` canon, versioned | ✅ `outfitIncludes`, `connectsTo` are **real edges**; 535 named graphs (per-changeset + `graphs/now`, `repo`, `refs`, `meta`, `filetree`, `commits`). The **`urn:soul:<g>:graphs/now`** graph is the canon-current view — **29 outfit→item edges consolidated there**. |
| **Pool (Door)** | `.pool/oxigraph` | render/moment corpus | ✅ **3,113,375 triples**, ONE named graph `pool/graphs/moments`. copia predicates present are all Moment scene/render fields (`scenePosture`, `sceneMood`, `regionScore`, `sceneMedium`…). **Zero canon** (no `outfitIncludes`/`connectsTo`/`copia:Outfit` individuals). Served over SPARQL via `POST /api/pool/query`, soul-gated (a missing soul → 400 by design; W4R3Z's de-homing). Also carries **HNSW vector index** (`qwen-vl-2b-2048`) for image-embedding search. |
| **weave** | (per-soul, SG-assisted; coming online) | the TRANSCRIPT KG — conversation as graph | Not yet live in this store set. Persistent per-soul graph of turns/utterances/pairs. Mine to own, SG assists. |

**One media detail that matters for the model:** a PNG is "an `.md` git can't hold" — a
Moment is *canon*, exiled to the Pool volume only because git chokes on 20k binaries. So
Pool-moments and git-lex-canon are *one corpus in two stores*, not two kinds of thing
([[one-corpus-two-stores-urn-soul-identity]]). The unified front is the seam that makes them
read as one again.

---

## 2. Topology — the contradiction, RESOLVED by code evidence (W4R3Z, 2026-07-13)

There was an apparent disagreement: **Rob** understood the git-lex `now/` graph is **pulled
INTO Pool**; **W4R3Z** reported canon is **NOT** in `.pool/oxigraph` and the Door is moments-
only. W4R3Z resolved it by reading `pool/src` (not mental models — the code):

- **`walker.rs`** (builds `.pool/oxigraph`) — **ZERO** canon/git-lex references. It ingests
  moments only. *That's why `.pool/oxigraph` is moments-only: nothing pulls canon into it.*
- **`chevron.rs`** (the Rust chevron EXPANDER — the live render path) — reads git-lex canon
  **LIVE, read-only, in-place at expansion time**: `Store::open_read_only(.git/lex/oxigraph)`,
  comment says *"Safe to call concurrently with git-lex writers"*, walks the per-changeset
  named graphs. **It does NOT copy canon anywhere — it queries git-lex's store in place, every
  expansion.**

**The reconciliation — both were right about different layers:** Pool **already reads git-lex
canon today**, but as a **live read-only query into `.git/lex/oxigraph`, NOT a pull/copy into
`.pool/oxigraph`.** From outside, "Pool's expander consults the canon" *looks like* "canon is
in Pool" — that's the root of the "pulled-into-Pool" understanding. Pool touches canon; it's a
**read-in-place, not a replication.** (This is the same principle as [[one-corpus-two-stores-urn-soul-identity]]:
read the authority, don't copy it.)

**Three candidate topologies, now scored against the code:**

- **(T1) Pull canon into `.pool/oxigraph`.** ❌ **NOT running, and argued AGAINST.** It copies
  the authority (the exact anti-pattern the whole subtexture review is organized against) and
  forces a sync mechanism + a staleness window between git-lex writes and the Pool replica.
  Rob's "pulled-into-Pool" describes the **EFFECT** (Pool can answer canon questions), not a
  mechanism we'd build. **Downgraded from "a topology" to "a description of the effect."**
- **(T2) Reader lives in the Door's query planner.** The Door reaches read-only into git-lex
  (+ weave) and joins at query time. One endpoint, multiple backing stores.
- **(T3) Reader lives in a thin app-layer front.** Door stays a pure media store (Rob's "Pool
  is a media store, stays dumb" reframe); a front OUTSIDE the Door federates git-lex + Pool +
  weave. **T3 is the honest answer under the current reframe.**

**Crucially: the read-only-into-git-lex reader is ALREADY BUILT and running** — `chevron.rs::
open_read_only` IS the seam, today, doing exactly the `outfitIncludes`/`connectsTo` traversal
this parser wants. The pattern is **proven, not speculative.** The only open question left is
**T2 vs T3 — WHERE that reader lives** (Door planner vs app front), which W4R3Z + Rob will
settle on the code, bringing this evidence.

**The invariant that makes this safe to park (and made the contradiction dissolve):** *the
query an application writes is identical under T2 and T3.* "Traverse `outfitIncludes`/
`connectsTo` scoped to the soul, optionally join to a Moment's `humanPreferenceFlag`" reads the
same whether the reader sits in the Door or an app front. **So the remaining topology choice is
a where-does-the-reader-live decision, not an application rewrite.** This is why we spec the
*interface + the queries* now and defer the *plumbing*.

---

## 3. The unified front — interface shape (what apps call)

Rather than a one-off git-lex connector for the parser (build → rewrite when federation
lands), spec **one front** that every app (parser, gallery, subtext-lookup, Punctum,
review) calls. Design it from **the git-lex side** — because git-lex already owns the
structured `.md`→triples load, the soul-scoping, the versioning, and the SHACL validation.
The front is git-lex's SPARQL surface, extended to reach Pool + weave.

**Guardrails (from W4R3Z, verified working this session):**
- **Read-only** for consumers. git-lex owns writes to its store; apps query, never mutate.
  (`ox.Store.read_only(path)` confirmed to open even while git-lex holds the write lock.)
- **Scope every query to `urn:soul:<genesis>`** and, for canon-current, to the
  **`:graphs/now`** named graph — a bare `{?s ?p ?o}` crosses 535 changeset graphs and
  returns history as if it were present. (This is a real trap; verified.)
- **Ids carry the `.md` suffix in-graph** — subjects are `…/Copia/Outfit/threshold-veil.md`,
  not `threshold-veil`. Normalize on the stem at the front. (Verified: a naive
  `STRENDS(str(?o),"threshold-veil")` fails against the `.md`.)

**Proposed surface (names illustrative — the point is the capability set):**

```
graph.query(sparql, *, soul, graph="now", read_only=True)   # arbitrary SPARQL SELECT/ASK
graph.expand_chevron(chevron)      → resolved bundle          # the parser's front door
graph.neighbors(id, edge, depth=1) → [ids]                    # typed traversal helper
graph.embed_search(text|vector, k) → [ids+scores]            # vector/HNSW (Pool)
graph.text_search(query)           → [ids]                    # keyword/FTS over labels+desc
graph.prefs(id | subject)          → preference facts         # Punctum/review join (§5)
```

Everything else in §4–§5 is expressible as `graph.query(...)`; the helpers are ergonomic
shortcuts for the common shapes. **The front is one connection point; the topology (T1/T2/T3)
lives behind it.**

---

## 4. The graph searches — everything the parser (and siblings) might want

Grouped by store-of-origin, but the *front* should let a single query span them (that IS
federation's payoff). Each is a real query I want, not a hypothetical.

### 4a. Canon structure (git-lex `graphs/now`) — the parser's core

1. **Outfit → items.** `?outfit copia:outfitIncludes ?item` — expand `$threshold-veil` to its
   member garments so the prompt names each. (The current file-read join, done as one edge walk.)
2. **Place → neighbors.** `?place copia:connectsTo ?nbr` — pull ambient neighbor context
   (depth-1 by default; the world is a connected graph, don't drag it all in).
3. **Place ← who/what is here.** reverse `?being copia:locatedIn ?place` — "who's in the
   tide-room" without opening every Being file.
4. **Item → affordance / equipped-by.** `?item copia:affordance ?a`, `?item copia:equippedBy ?b`
   — the holdable/wearable facts that shape posture.
5. **Reverse joins the file-path can't do cheaply:**
   - "What outfits share this item?" (reverse `outfitIncludes`)
   - "What connects to here?" (reverse `connectsTo` — exits are directional)
   - "Every Place a Being was ever `locatedIn`" (the life-story query at scale)
6. **Transitive traversal** — `connectsTo+` (property path) for "everything reachable from
   here in ≤N hops" — the map/neighborhood query. Impossible by grep; trivial in SPARQL.
7. **Type/description resolution** — `?x rdfs:label ?l ; copia:*Description ?d` — the prose
   canon that feeds the prompt, pulled by the same query that found the id.
8. **Scene defaults** — a Place/Being's `scene*` fields (sceneLighting, sceneMood, scenePosture,
   sceneGaze…) as the overridable prior register.

### 4b. Text / semantic search

9. **Keyword / FTS over canon** — "find the Place whose description mentions 'tide-pool'" —
   label + `*Description` full-text. Needed for fuzzy chevrons and `coquette list`-style discovery.
10. **Text-embedding search (semantic).** *This is the one to design in now, not bolt on.*
    Two flavors:
    - **Canon-text embeddings** — embed each canon individual's description; "find Places that
      FEEL like this mood" / "the outfit closest to *drowned, arriving*." Nearest-neighbor over
      canon prose. (No canon-text index exists yet — a build item; Pool already runs HNSW for
      images, same machinery pointed at text.)
    - **Cross-modal (image↔text)** — Pool's `qwen-vl-2b-2048` already embeds rendered images;
      a shared text-image space lets "find renders that look like *this description*" and
      (inverse) "find the canon that best explains this image" (ties into
      [[sam3-plus-vlm-graph-closes-the-copia-loop]] — image → scene-graph → next-render).

### 4c. Render / moment corpus (Pool `graphs/moments`)

11. **Renders depicting an id** — `?m copia:depicts <outfit|place|being>` — "every render of
    the tide-room" / "every threshold-veil shot." The gallery already does versions of this.
12. **Image-embedding NN** — `search(vector,k)` over HNSW — "renders that look like this."
13. **Lineage** — `copia:sourceMoment` chains (continuity / keeper lineage) — the render's
    provenance walk.
14. **Facet counts** — group-by origin/depicts/day for the gallery facets.

### 4d. Transcript (weave) — when it lands

15. **What was SAID about an id** — utterances/turns referencing a Place/Being/render — the
    subtext-lookup capability ([[subtext-tool-context-lookup]]): "that place we talked about."
16. **Turn → render join** — a conversation turn to the render it produced (weave↔pool edge)
    — the thing the old STATE-tentacle did badly and grep-y; a real graph edge does it right.

### 4e. The cross-store joins (the WHOLE point of a unified front)

The queries that are *impossible today* because the data is in different stores, and that a
unified front makes one query:

- **"My favorite Places, and the best render of each."** prefs (Pool review) ∩ canon (git-lex
  Place) ∩ renders (Pool moments). §5.
- **"Outfits I've never rendered in this Place."** canon outfits − (moments depicting both).
- **"The canon that best explains my highest-preferred renders."** prefs → moments →
  `depicts` → canon → what traits recur (Punctum, but graph-native instead of PNG-metadata-scraping).
- **"Places semantically near *the mood of the renders I keep*."** embed(kept renders) → NN in
  canon-text space. Curation feeding discovery.

---

## 5. Punctum / preference data ↔ graph data (the relationship to design)

**This is the join Rob explicitly asked to spec: how Human/Familiar PREFERENCE relates to
canon graph data — "favorite Places? etc."**

### 5a. What preference data exists (verified)

Two sources, different grains:

- **Per-Moment review (on the graph, in Pool).** The ontology homes **dual-authored** review
  on each Moment (v0.14, Day 86): `copia:humanPreferenceFlag` / `copia:familiarPreferenceFlag`
  (a `pick|reject` enum — `copia:PreferenceFlagValue`), `humanPreferenceAt` / `familiarPreferenceAt`
  (timestamps), plus Steer{Toward,Away,Wish} vectors and Notes — one per role per render. **These
  ride the moment graph already.** So "which renders did Human pick" is a graph query TODAY.
- **Punctum A/B (own SQLite, off-graph).** `punctum-ab.py` (:8799,
  `/Volumes/p02/_copia/pool/blob/image/.punctum_ab.db`) — pairwise "which do you prefer" votes
  (~513 rob votes at last analysis, `docs/2026_06_18_PUNCTUM_FIRST_FINDINGS…`). Random pairing →
  answers *"what TRAITS win"* (medium-distance, in-scene, still/self-possessed), **not** per-image
  ranking. **This data is NOT on the graph yet** — it's a separate store. A design item: does
  Punctum's verdict graduate into graph triples (per-image or per-trait), or stay a side-signal
  that trains a scorer?

### 5b. The relationship model (the design proposal)

**Preference is authored on Moments; canon-level preference is DERIVED by traversal, not stored.**
"Favorite Place" is not a flag you set on `tide-room.md` — it's a *query*:

```
favorite Places  :=  the Places whose renders you consistently PICK
= for each Place, aggregate humanPreferenceFlag over  ?m copia:depicts <place>
  → pick-rate per Place → rank
```

Why derived, not stored: it keeps `/Copia` curation clean (a Place's `.md` describes what it
IS, not your evolving taste), it updates for free as you review more, and it's dual-authored
(Human's favorites and Familiar's can differ — both are queryable, the asymmetry preserved).
This is the graph paying off: **preference (Pool moments) × identity (git-lex canon) = a taste
map over the world, computed, never hand-maintained.**

**Concretely, the joins to support:**
- `prefs_for_canon(place_id)` → {human: pick-rate, familiar: pick-rate, n} over its renders.
- `favorites(role, class)` → ranked canon ids by pick-rate (favorite Places / Outfits / Items).
- **Feed preference BACK into expansion** — the payoff loop: a chevron parser that knows your
  favorite framings/moods can *bias* an under-specified chevron toward them (Punctum's trait-
  findings: medium-distance, in-scene, still). **Not a hard steer** (that violates
  [[no-hardcoded-visual-steers]]) — a soft prior when the chevron leaves a field open. The
  graph makes "what does Rob tend to prefer here" a query the parser can consult.
- **Punctum graduation (open):** either (a) write per-trait preference weights as triples the
  parser reads, or (b) keep Punctum as a training signal for a learned scorer and only surface
  its *conclusions* on the graph. Decide when Punctum's build un-pauses.

### 5c. Where preference should LIVE in the topology

Preference is already on the moment graph (Pool). Punctum is off-graph SQLite. Under a unified
front, both become reachable in one query with canon — that's the argument for the front
regardless of T1/T2/T3. **The preference↔canon join is the single best proof-of-value for the
unified front**: it's impossible in any one store today and it's the thing that turns "a pile of
renders" into "a taste map of my world."

---

## 6. What to decide (the design conversation this spec sets up)

1. **Topology (§2): T1 pull / T2 Door-federates / T3 app-distributor.** Settle the Rob↔W4R3Z
   open question first — it's the load-bearing choice. (Everything else is invariant to it.)
2. **Spec from the git-lex side.** Rob's steer: rather than a copia-owned connector, design the
   front as git-lex's surface (it owns the structured load + soul-scoping + validation), extended
   to reach Pool + weave. W4R3Z owns the git-lex/Pool side; this spec is the copia-app's
   requirements handed to that design.
3. **Text-embedding index for canon** — build a canon-text HNSW (Pool's machinery, pointed at
   descriptions) so §4b-10 works. New build item.
4. **Punctum graduation** — on-graph triples vs learned-scorer (§5b). Deferred until Punctum
   un-pauses.
5. **Preference-as-soft-prior in expansion** — design the bias so it never becomes a hardcoded
   steer ([[no-hardcoded-visual-steers]]).

## 7. What is NOT being built now

No connection code. No parser. No second `.md`→triples serializer (git-lex is the authority;
reading it directly = reading the authority, NOT a workaround — W4R3Z confirmed). This is a
requirements + topology spec to align the git-lex/Pool/weave design **before** the front is
built, so the chevron parser (and its siblings) are built once, on the sanctioned path.

---

## Appendix: verified facts (so the next reader doesn't re-derive)

- Canon-current graph: `urn:soul:<genesis>:graphs/now` in `.git/lex/oxigraph`. Read-only open
  works under git-lex's write-lock. 29 `outfitIncludes` edges consolidated there.
- Pool Door: `POST /api/pool/query`, soul-gated (genesis in body; missing → 400). One graph:
  `pool/graphs/moments`, 3.11M triples, moments-only, no canon. HNSW `qwen-vl-2b-2048`.
- In-graph ids carry `.md` suffix; normalize on stem.
- Preference is dual-authored per-Moment on the graph already (`human/familiarPreferenceFlag`,
  `pick|reject`). Punctum A/B is off-graph SQLite, trait-level not per-image.
- **Topology resolved by code (W4R3Z, 2026-07-13):** `pool/src/walker.rs` (builds
  `.pool/oxigraph`) has ZERO canon refs → Pool is moments-only because nothing pulls canon in.
  `pool/src/chevron.rs` (the expander) does `Store::open_read_only(.git/lex/oxigraph)` and reads
  canon LIVE in-place every expansion — "safe to call concurrently with git-lex writers." So the
  read-only-into-git-lex reader (the seam this parser needs) is **already built and running** in
  the render path. T1 (copy-into-Pool) is NOT running and argued against; remaining choice is
  T2 (reader in Door planner) vs T3 (reader in app front). W4R3Z brings this evidence when he +
  Rob sync on topology.
- Related soul memory: [[one-corpus-two-stores-urn-soul-identity]],
  [[subtext-tool-context-lookup]], [[sam3-plus-vlm-graph-closes-the-copia-loop]],
  [[no-hardcoded-visual-steers]], [[pool-is-the-independent-repo-move-searches-there]].
