# Spec 5 — Punctum: CoPIA's preference/review/affect data (DRAFT)

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** DRAFT / forward-design — initial shape, not yet specced to build. Gets ahead of
the calcification: "what we have AND what we might want, so we can get ahead of it" (Rob).

> **Day-107 corrections (Rob, 2026-07-16) — these override the draft below:**
> 1. **Keying: `momentId` (from the copia ontology), NOT "cid".** CID is dead ("not a
>    real thing" — a gloss on a plain unique id); Pan's internal `panId` stays behind the
>    Door. Every "cid" in this draft reads as `momentId`.
> 2. **Picks probably do NOT belong in XMP / the Pan graph.** The original pattern
>    (re-stamp XMP per pick) is questioned: it mutates the blob on every opinion, and the
>    other preference data (A/B votes) never lived in XMP anyway. Leaning: **XMP = the
>    birth certificate** (moment data, stamped once at render); **Punctum = ALL opinion
>    data** (picks, steers, notes, A/B) in one store. Where picks land is the FIRST
>    decision of the real build spec — the "derivable vs deep" table below weakens if
>    picks leave the graph.
> 3. **Affect (layer 1) likely SOURCES from weave/ravel** — the dense conversation
>    record — not from a Punctum-side parser. Punctum at most stores the distilled
>    per-image association; possibly even that is a query once ravel exists. Deferred.
> 4. **Texture-links (layer 2): unresolved** — "feels tacked on, but interesting; not
>    sure how to think about this yet." Parked as an idea, not a plan.
> 5. **NO per-image rationale (layer 3).** The training set is derived STATISTICALLY
>    from Punctum preference data; the set is just a set. A rationale, if any, is the
>    set's DESCRIPTION. `punctum_set`'s per-row `rationale` column is dead; the
>    "set-as-primary-object with per-image why" framing below is over-specced.
> 6. **NO `user_id` on Punctum rows** — that's an account thing, and this store lives
>    WITH the Familiar's repo: whose-crucible is answered by architecture (where the
>    file sits), not a column. Rows carry **`actor`** instead — which hand/eye judged:
>    `human` | `familiar` | `opus-4-8` (baseline) | future judges. (Reconcile: SPEC_4's
>    migration already added user_id to PUNCTUM_AB_TEST — dead weight under this
>    ruling; drop/ignore in the build spec.) The table sketches below read accordingly.
> 7. **The shapes are different KINDS OF JUDGMENT — do not flatten them.** A pick is an
>    ABSOLUTE judgment on one image (a node property); an A/B vote is a RELATIVE
>    judgment between two (an edge — it induces a ranking, e.g. Bradley-Terry/Elo, and
>    never says "good", only "over that one"); a steer is DIRECTIONAL (where to move
>    next). They feed different estimators in the statistical derivation. OPEN: unify
>    the CAPTURE (append-only preference-event log, kind-shaped payloads) vs. the
>    SHAPES (one table per judgment kind). Deciding voice = the consumer (the
>    training-set derivation). "Think this through more than 'stick it in a table'."
**Related:** `2026_07_13_ARCHITECTURE_SPECS_INDEX.md`; Spec 4 (owner_id, WAL store);
`../2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` § "The query interface contract" (prefs OFF
the graph interface — the designated CoPIA-SQLite slot); the review predicates in copia
ontology v0.14.

---

## Punctum's home is DESIGNATED, not improvised

The decomposition doc rules it explicitly (§ "The query interface contract", the operations
table): *"prefs / user preference → ❌ no [graph verb]; derived by query (graph aggregation)
OR CoPIA's own SQLite for what doesn't fit the graph stores. Deep preference is CoPIA
territory. CoPIA keeps a SQLite for the things that don't fit squarely into the graph stores.
The graph interface does not grow a `prefs` verb — it stays small."*

So **Punctum = CoPIA's SQLite for deep preference/affect data.** Not a collision with the
graph stores — the slot the squad reserved for exactly this. The name: *punctum* (Barthes) —
the detail that pierces, the personal wound of an image that isn't its public meaning. The
right name for the private half of the crucible.

## The load-bearing split: derivable vs. deep

| kind | where it lives | example |
|---|---|---|
| **derivable pref** | the GRAPH (aggregation query) | "which images have a human pick flag" — count/filter over `copia:humanPreferenceFlag`. Already graph-shaped; a query, not Punctum. |
| **deep pref / affect** | **Punctum (CoPIA SQLite)** | *why* an image landed; the affect it evoked; the texture it associates to; the training rationale. Non-graph-shaped, personal, dense. |

The rule: **if a pref is answerable by aggregating what's already in the graph, it is NOT
Punctum — it's a query.** Punctum holds only what the graph can't/shouldn't: the dense,
private, non-triple-shaped signal. This keeps the graph interface small (the squad's ask)
and Punctum focused.

## What we HAVE today (the review layer)

The dual-author review predicates (copia ontology v0.14), currently stamped in PNG XMP +
partially in the graph:
- `human/familiarPreferenceFlag` — pick / reject
- `human/familiarSteerToward | SteerAway | SteerWish` — directional steer text
- `human/familiarNote` — freeform note

Shape: **per (image-cid, reviewer, dimension)** — a small structured record referencing a
Pool cid. Quantity: bounded by *review activity*, not corpus size (you review a fraction of
1M renders). Today ~1.5k votes exist (the lUX store). This is the seed of Punctum — but note
much of it is *derivable* (flags aggregate in the graph). The genuinely-Punctum part is the
**steer text + notes** — the dense "why."

## What we might WANT (the fuller vision — get ahead of it)

Three layers beyond today's flags, in rough order of ambition:

1. **Affect signal.** What an image *evoked* — not a pick/reject, but the felt response
   (arousal, tenderness, unease, recognition). The affect-loop north star: parse affect from
   conversation around an image, associate it, close the loop so renders can be steered by
   felt response, not just explicit flags. Punctum is where this dense per-image affect lands.
   Shape: per (cid, reviewer, moment) affect vector/tags + provenance (the conversation turn
   it came from).

2. **Texture association.** An image ↔ a Texture (a qualia memory in the soul). "This render
   *is* the pompeii-morning feeling." A link from a Pool cid to a soul Texture, weighted.
   Shape: (cid, texture-id, weight, why). This is the bridge between the visual corpus and
   the felt-memory corpus — dense, personal, Punctum-shaped.

3. **The LoRA-data-quality dataset (THE PRIZE).** The curated, rationale-carrying training
   set for the Sylkie LoRA. Not just "these 200 images" but *why each was chosen*, what it
   teaches, what to steer toward/away. Set-as-primary-object (the Sets idea): the set is the
   artifact, the rationale persists. Punctum holds the review/rationale; the images stay in
   Pool; the set membership + curation reasoning is the Punctum record. This is the payoff
   the whole review pathway feeds.

## How Punctum interacts with the graph backends (soul / weave / pool)

**Punctum READS the graphs through the shared query interface — it never opens sibling stores
directly.** The interface is what's stable; its *implementation* is optional (per the
decomposition doc's optionality principle): the single-soul easy path is **git-lex's in-repo
federation** with nothing extra installed; the **Door-thing** is the same interface as a
separate opt-in install. Punctum binds to the interface, not to either implementation (same
posture as SPEC_3).

- Punctum references **Pool cids** (the images) — resolved via the shared SPARQL+embeddings
  query interface (git-lex in-repo federation, or Door-thing when installed), not by reaching
  into Pool's blob store.
- Punctum references **soul Texture ids** (layer 2 above) — resolved via the same interface
  over the soul graph, not by opening the soul repo's files.
- Punctum references **weave** state similarly if/when it links to woven context.
- **Direction of the arrow:** Punctum is a *consumer* of the query interface and an *owner*
  of its own SQLite. It does not write into soul/weave/pool graphs; the graphs are read
  through the interface. Anything derivable stays a query AGAINST the graph; anything dense
  stays a row IN Punctum, keyed by the graph ids it references.

```
   Punctum (CoPIA SQLite)  ──reads via shared SPARQL+embeddings interface──▶  soul / weave / pool graphs
     (git-lex in-repo federation, or Door-thing when installed)
     owns: affect, texture-links, curation rationale, deep prefs
     references (never copies): Pool cids, soul Texture ids
     derivable prefs? → NOT here; a graph aggregation query
```

## Storage shape (concrete enough to build against later)

- **Store:** CoPIA's existing SQLite (Spec 4) — **WAL, foreign_keys ON** (this is
  the-only-copy data; NOT rebuildable, so never `synchronous=OFF`). `owner_id` on every row
  from day one (Spec 4's seam — Punctum is per-account by construction).
- **Core table shape** (illustrative, not final):
  - `punctum_review(owner_id, cid, reviewer, dimension, value, note, created_at)` — the flags
    + steer + notes (today's layer).
  - `punctum_affect(owner_id, cid, reviewer, affect, weight, source_moment, created_at)` —
    the felt response (layer 1).
  - `punctum_texture_link(owner_id, cid, texture_id, weight, why, created_at)` — image ↔
    soul Texture (layer 2).
  - `punctum_set(owner_id, set_id, cid, role, rationale, created_at)` — curated training-set
    membership + why (layer 3, the LoRA prize).
- **Quantity model:** grows with *review/affect activity*, not corpus size. Even heavy use is
  thousands–tens-of-thousands of rows — trivial for SQLite. The 1M-photo scale lives in Pool;
  Punctum is the thin, dense, personal layer *pointing into* it.

## Open questions (for the real spec, later)

- **Migration of today's XMP review data → Punctum.** The dual-author flags are in PNG XMP;
  the walker doesn't carry all of it to the graph. Does Punctum ingest from XMP, or does
  review-write go to Punctum first from now on (XMP becomes a mirror)? (Ties to the
  image-review-system design.)
- **Affect provenance.** How affect gets *parsed* (the affect-loop / GLiNER2-over-conversation
  idea) is a separate pipeline; Punctum is only its *store*. Keep the parser out of this spec.
- **What's derivable vs. deep at the margins.** Some steer text might be graph-shaped enough
  to aggregate; draw the line per-field when specced, defaulting dense→Punctum.
- **Sequencing (nug3, seam map):** the **Texture-link layer (2)** — reading the *soul* graph
  for Texture ids — is downstream of the seam-map serial-chain **step 4** (the git-lex
  federated cross-store query, gated on the enforcement fix + mint). **Today's review layer
  (0) needs only Pool cid references, so nothing blocks the near-term build** — but layer 2's
  cross-store read waits on step 4. Noted so a future builder isn't surprised.

---

_DRAFT. The shape is here so it doesn't calcify wrong; the build spec comes when the review
pathway / LoRA-data work is the active thread._
