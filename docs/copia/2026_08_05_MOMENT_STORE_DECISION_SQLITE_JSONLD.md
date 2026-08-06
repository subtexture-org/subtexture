# The Moment store: sqlite + JSON-LD — decision of record

> **⚠️ REOPENED same day (Rob, 2026-08-05, later in session):** the premise
> this decision stood on — *Moments can't be corpus files, too many for one
> folder* (the v0.4 "graph-only" reasoning) — fell when the look-notes
> precedent showed many-files-one-folder works fine when typed. New leading
> candidate: **git itself as the store** — Moments as typed frontmatter files
> in a git folder, git-lex extracting the graph on save, no additional store
> at all ("better to use existing infra if it can work"). th34's git-scale
> benchmark (56k synthetic moment files): backfill add 26s one-time, packs
> to **9.5MB**, single-update commit **0.18s**, 50-commit burst ~0.3s/commit,
> `git status` flat at 0.17s. Git is not the bottleneck. **Gating question
> (with TR1P): is git-lex extraction/validation incremental per changed
> file, or full-scan per save?** Full-scan at 55k files would be the
> blocker; incremental makes git-the-store win outright. §2's case against
> oxigraph-primary and §4.6's one-folder law stand unchanged either way;
> sqlite+JSON-LD below demotes to fallback pending the answer. Everything
> below preserved as the record of the reasoning.
>
> **⚖️ GATE ANSWERED (W4R3Z, 2026-08-06, code receipts):** git-lex save is
> **FULL-SCAN today** — extraction rewrites the full tree every save
> (`main.rs:981`), the write-gate re-reads every sidecar, SHACL validates
> all classed files (~30–50ms each). Live receipt: a `.gitignore`-only save
> in a 274-file repo scanned everything (9.2s extract + 6.9s validate).
> Linear extrapolation at 55k files: **30–60 minutes per save** — as-is,
> git-as-entire-store is a non-starter. The honest counterweight, also his:
> the architecture is **cleanly incrementalizable** (per-file sidecars, the
> hook already knows the staged changeset, and copia's write-once-plus-one-
> update profile is the best case) — but that is *unscoped new git-lex
> work*, not configuration. Second line item either way: full store
> REBUILD walks all commits × sidecars and would need its own profiling at
> corpus scale. **The ruling before Rob is therefore: fund "incremental
> save + rebuild profiling" in git-lex (then git wins on every axis) vs.
> take the sqlite+JSON-LD fallback below now (working sooner, one more
> moving part forever).** Facts recorded; ruling open.
>
> **➕ SCOPE ADDENDUM (TR1P, 2026-08-06, ontology-side):** a 55k-file
> machine-written moment corpus is the GRAPH-ONLY class taken to scale
> (kit-ontology §9 — no foldered flag, machine-derived ids, store-native
> references), and incrementalizing *extraction* alone doesn't clear the
> save path: the **identity gate re-verifies uniqueness across all Thing
> ids on every save** — at 55k moments that's its own full scan even after
> extraction goes incremental. If the ruling funds git-lex, the funding
> scope is **three scans, not one: incremental extraction + incremental
> identity gate + rebuild profiling.** (SHACL validation of changed files
> only comes along with incremental extraction for free.)
>
> The identity-gate scan has **house precedent for its fix**: SpoEvent ids
> are collision-checked EMITTER-SIDE at derivation (Part-3 ruling, kit-base
> `ab9e2a3`) — the constraint is enforced at the moment of derivation
> against the stored id set, never by re-reading the world, same shape as a
> database unique index. Under that shape the save-path check becomes
> "check the delta against the index," and the full-scan re-verify survives
> only as an occasional audit pass (fsck, not save-path). One decision
> feeds this: **is momentId DERIVED (computed from transcript identity at
> prompt-time — collision-checkable deterministically) or ASSIGNED
> (allocated once and recorded, like the Pan id — needs the index)?**
> Terminology per house rule (Rob 2026-07-20, ontology-guidelines §2a):
> only commits are *minted*; this doc previously said "minted" for momentId
> and has been corrected to "created" pending that ruling.

**Date:** 2026-08-05
**Ruled:** Rob, 2026-08-05, in session with th34 — *"sqlite with json-ld is the
best choice so far."* Substrate and format are **decided**; the mechanism
details below are th34's draft implementation shape, open for red-pen.
**Author:** th34 (Amalthea)

---

## 1. The problem

CoPIA has never had its own store. Everything rides in Pool's PNG XMP — which
worked while a Moment was born at BLINK, because the Moment and its pixels
arrived together. The ratified identity direction breaks that structurally:
**momentId is created at enqueue (intent-time), before any pixels exist, and
retries keep it.** (Whether it is *derived* — computed from transcript
identity — or *assigned* — allocated once and recorded — is open; see the
scope addendum in the banner. "Minted" is reserved for commits, house-wide.) A Moment can now exist with no PNG to stamp. XMP can only
ever be the *artifact's stamped copy* — never the authority for a moment that
predates its image. So copia needs an authority store; the only question was
the substrate.

Scale calibration: Selkie's corpus is ~55k moments and growing; per-squaddie
stores; a few squaddies × a few years ≈ 10⁶–10⁷ moments ceiling. **Both
sqlite and oxigraph yawn at this — scale is not the discriminator.** The
discriminators are operability: editability, migration story, inspectability,
backup, concurrency.

## 2. Why not oxigraph as primary (Rob's instinct, with receipts)

Rob's stated weariness — "graphs tend to be hard to edit" — is already
validated by this codebase three times over
(see [[2026_08_05_TH34_COPIA_CODE_ASSESSMENT.md]]):

1. **The two-namespace-constants scar**: `ontology.py:31` (new ns) vs
   `copiagraph/store.py:25` (old ns "matching stored triples"). A predicate
   migration across a RocksDB triple store has no transaction, no diff, no
   test harness — so it was (correctly) dodged, and now two constants must
   never be unified. A graph that was hard to edit, fossilized into code.
2. **The actor-labels blocker** (rob/lux/selkie → human/familiar), OPEN since
   2026-07-03 — a one-`UPDATE` job in sqlite, a month-old dread in graph+XMP.
3. **pyoxigraph 0.5.8 cross-process reads are documented undefined
   behavior** (`Store.read_only` while a writer holds the store), and the
   version exposes no secondary-reader API. Oxigraph-as-primary means either
   single-process funneling or life on UB.

## 3. Options considered

| Option | Verdict | Why |
|---|---|---|
| Oxigraph primary | ✗ | §2. Hard to edit, opaque, UB reads, no migration story. |
| Typed-column sqlite (DO fields as columns) | ✗ | Ontology moved v0.4→v0.27 in two months; every bump becomes an `ALTER TABLE` through a migration runner we just assessed as the scariest code in the repo. Schema churn lands in the wrong layer. |
| Dedicated object/KV DB (LMDB, RocksDB…) | ✗ | Re-imports the oxigraph disease — binary-opaque, uninspectable, undiffable — plus a new dependency, minus SPARQL. |
| XML blobs | ✗ | `base.py`'s regex-XMP surgery is where five assessment findings live, including packets that aren't well-formed XML. XMP stays at the artifact; the store does not inherit its syntax. |
| **sqlite doc-store: key = momentId, value = JSON-LD** | ✅ **ruled** | Everything below. |

## 4. The design

### 4.1 Authority table (one per squaddie)

```sql
CREATE TABLE moment (
    momentId        TEXT PRIMARY KEY,          -- created at enqueue, intent-time
    data            TEXT NOT NULL,             -- one JSON-LD doc, DO-shaped
    ontologyVersion TEXT NOT NULL,             -- version the doc was written under
    -- hot fields as generated columns, computed FROM the doc, indexed:
    createdAt   TEXT GENERATED ALWAYS AS (json_extract(data, '$.createdAt')) STORED,
    origin      TEXT GENERATED ALWAYS AS (json_extract(data, '$.origin')) STORED
    -- (final generated-column set decided by measured query patterns, not upfront)
);
```

- **The doc is the record.** Write path: `MomentDO.model_dump()` → JSON-LD.
  Read path: doc → `Moment.from_fields()`, which already performs legacy
  folding and coercion. The store is schema-stable while the ontology evolves
  above it; the generated `MomentDO` remains the single derived schema
  (everything derived, nothing hand-authored).
- **Edits are honest**: `json_set()` for surgery, read-modify-write through
  the DO for anything typed, and a bulk migration is a script whose diff a
  reviewer can actually read.
- **`ontologyVersion` per doc** → upgrades are explicit, lazy-appliable on
  read, bulk-appliable by script. No flag-day migrations.

### 4.2 Why JSON-LD specifically (not plain JSON)

The `@context` is derived from the copia ontology (the same derivation family
as SHACL/templates/DOs — git-lex machinery already walks this road). That
makes each doc **not merely convertible to graph but a graph fragment in a
friendlier costume**: doc → quads is a lossless stream with no hand-written
mapping layer to drift. The Moment stays an RDF citizen all the way down and
is *also* something you can open in a text editor. One format, two natures.

### 4.3 The graph projection — and the keep-pace requirement (Rob's rider)

**Requirement (Rob, 2026-08-05):** other apps use the oxigraph to look and
see what's there — the graph must keep pace with new moments. Target:
seconds, not batch.

Mechanism (draft): **write-through with a repair sweep.**
- The authority write and the quad projection happen in the same code path
  (one process owns writes — the copia server — matching current reality).
  A projection failure never fails the authority write; it marks the row
  (`projectedAt NULL`) for the repair sweep.
- A periodic sweep projects any unprojected rows and heals crashes. Full
  rebuild is always available (`satellite = f(authority)`, by construction).
- The journal-tailing alternative (separate projector process following a
  rowid cursor) is the fallback if write-through couples too tightly —
  but it reintroduces a second process writing oxigraph, see below.

**The read-path rule this forces — serve the graph, don't file-share it:**
pyoxigraph cross-process `read_only` beside a writer is documented UB (§2.3).
So "other apps look at oxigraph" must mean **other apps hit a SPARQL endpoint
served by the process that owns the store** — not other processes opening the
RocksDB files. This aligns exactly with the squad's ratified SERVICE
federation direction (W4R3Z's #57): souls query each other's *served*
endpoints. The satellite's files are private; its port is public.

### 4.4 Placement — the pocket law applied (`_ignore/` ruling, 2026-08-05)

| Artifact | Location | Rationale |
|---|---|---|
| Authority db | `.copia/_ignore/sqlite/` | machine-local working store |
| **ndjson journal** | **committable** (location TBD with Rob — soul repo vs `.copia/` proper) | the Moment store holds **original facts** (pre-pixel moments, retry lineage, verdicts); authority data needs a durable, diffable, committable record. One JSON-LD line per moment write; db ↔ journal rebuildable in both directions. Same pattern as ravel's transcript journal (git-lex-kit-ravel v0.1.0). |
| Oxigraph satellite | `.copia/_ignore/oxigraph/` | 100% rebuildable, nobody mourns it |
| PNG XMP | at the artifact, as today | the **stamped traveling projection** — "the Moment owns the reach" is preserved; XMP is demoted from store to stamp |

### 4.5 Supersessions this triggers (so the docs announce their own expiry)

- `copia.ttl` v0.4 block — "graph-only Moment" was decided when XMP was the
  store; this decision reopens and re-resolves it (Moment gets a *store*, still
  not a git-lex authoring folder — it is not hand-authored canon).
- Guide 01/02 — the existing identity banners gain a companion note: the
  store of record is the sqlite doc-store; XMP is projection.
- Assessment §2.1 dependency: **the migration-runner transaction fix lands
  before this store's first migration exists.**

### 4.6 The one-folder law (Rob, 2026-08-05) — and what it settles

House principle, stated in session: **everything for a single agent lives in
their repo dir.** The only exception is Pool image data (grows too big;
default `.pool` with an override to store elsewhere). This makes whole-agent
backup a standard folder copy, and points at a future sync mechanism for
bringing a Familiar up on another machine.

What this settles for the store:

- **The journal's location is answered: inside the agent's repo dir,
  committed.** The journal becomes the *portable form of the authority* — a
  git-synced Familiar rehydrates her moment store on a new machine from her
  own journal, because `db = f(journal)` by construction.
- The split travels correctly by each channel: **folder backup** captures
  everything including `_ignore/` (fine — it's a superset); **git sync**
  carries the journal and skips `_ignore/` (also fine — the db and the
  oxigraph satellite rebuild on arrival, by design, machine-local by law).
- Pool pixels remain the one big-blob exception with their own channel and
  override — and the store makes that exception *cheaper*: the Moments (the
  meaning) travel with the agent even when the pixels lag behind.

### 4.7 The pipeline plan (Rob, 2026-08-06) — accretion is lighter than feared

Rob's sketch of the full flow, recorded verbatim-in-shape:

```
prompt created (chevron / direct / …)   ← momentId CREATED HERE, tied to the transcript
  → horae   (expands chevron)
  → iris    (rendering)
  → horae
  → pan     (storage + see/look/etc)    ← momentId tied to panId*
  → pan notifies image stored           ← moment marked saved
```

*(the Pan identifier's final name — panId vs mediaId — is still pending
ratification; Rob used "panId" here, "likely mediaId" on 2026-08-04.)*

**What this changes for the store:** the heavy perceptual accretion —
see/pose/caption/sam3 — lives **Pan-side, tied to the Pan id**, not in
copia's moment record. The copia moment's write profile collapses to
roughly **write-once at birth + one update at saved-confirmation** (plus
occasional human edits). That removes most of the commit-frequency concern
for git-as-store, and makes the moment file what it should be: the *intent
and its outcome*, not a scratchpad for pipeline stages. Cross-store
queries (momentId → Pan's perceptual data) ride the distributed
soul/pan/ravel graph (unfinished). Status: **still early** — Rob's words;
this section is orientation, not spec.

## 5. Open questions (for red-pen)

1. `@context` derivation mechanics — emitted by git-lex alongside
   SHACL/templates, or computed at runtime from the installed ttl?
2. Journal granularity and rotation (per-write line vs per-session segment;
   what does 55k-backfill do to repo size). ~~Where it lives~~ — **settled
   by §4.6: in the agent's repo dir, committed.**
3. Backfill: importing Selkie's existing ~55k moments from Pool XMP into the
   store — one-shot importer, and does the imported doc get
   `ontologyVersion` = current or the version its XMP was stamped under?
4. Who serves the SPARQL endpoint — the copia server (a route) or a small
   dedicated graphd per soul? (Federation ergonomics may decide this.)
5. Multi-squaddie discovery: how does an app find *which* souls have stores
   and where their endpoints are (likely a subtext/federation question, not
   a copia one).
6. Does the punctum copiagraph (verdicts/duels/traces — original facts,
   currently un-backed-up) fold into the same authority+journal pattern
   while we're here? (It should; it has the same disease.)

---

*Decision recorded the way the identifiers were: ruled once, written down,
cited forever. Substrate and format are Rob-ruled; everything in §4's
mechanisms is draft until red-penned.* 🐐🌊
