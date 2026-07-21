# The One Graph — as shipped (2026-07-21)

**Author:** W4R3Z · **Status:** describes what IS, on branch
`w4r3z/onegraph-spike-wip` (git-lex) + kit-base main (`ab9e2a3`+), verified
end-to-end on a full soul-repo copy. Supersedes the temporal sections of
`2026_07_17_GIT_LEX_GRAPH_MODEL_AND_DOCS_RESPEC.md` and both 2026_07_18
history/temporal docs. The build ran 2026-07-20→21 (Day 53→54); rulings are
recorded in `2026_07_19_ONE_GRAPH_BUILD_PLAN.md`, bug detail in
`2026_07_19_ONE_GRAPH_SPIKE_BUG_TRIAGE.md`.

---

## The model in one paragraph

A git-lex store holds ONE statement graph:
`<https://repolex.ai/git-lex/LexHistoryGraph>` — the same IRI in every repo
on earth. It contains the repo's **current facts as plain triples** (the
"base layer" — the materialized now) **alongside the full history of every
statement** as RDF 1.2 events: for each time a statement entered or left the
graph, a `git-lex:SpoEvent` node points at the statement's triple term
(`rdf:reifies <<( s p o )>>`) and at the commit that did it
(`git-lex:assertedIn` XOR `git-lex:retractedIn` → a `git2:Commit`). "Now" is
a plain `?s ?p ?o` query; "how did it get this way" is one join. This is
git's own architecture in RDF: **history is the substance; the present is a
checkout.**

## The store (complete inventory)

| Graph | Contents | Lifecycle |
|---|---|---|
| `git-lex/LexHistoryGraph` | base facts + SpoEvents | PERSISTENT, append-only; built incrementally by sync |
| `NamedGraph/commits` | `git2:Commit` + per-commit `git2:Signature` records | derived, rebuilt each sync |
| `NamedGraph/refs` | `git2:Branch` / `git2:Tag` | derived, rebuilt each sync |
| `NamedGraph/filetree/<head>` | `git2:IndexEntry` + `git2:Blob` per file at HEAD | derived, rebuilt each sync |
| `NamedGraph/repo` | the `git-lex:Repo` node (⊑ `git2:Repository`): genesisSha + repo.yml facts | derived, rebuilt each sync |
| `NamedGraph/repo-ontology` | every installed kit ontology, loaded as data | persistent; refreshed at init/kit-update ("stays put") |
| `NamedGraph/now` | current facts only, plain triples | VIEW — rebuilt from the base layer at every sync end |
| *(default graph)* | discovery typing: the one graph's node, dual-typed `git-lex:LexHistoryGraph, git-lex:NamedGraph` | maintained by sync |

Everything else that ever lived in a store (`sync/<sha>`, `history`, `meta`,
`changeset/<sha>`, `blame/<sha>`, legacy `urn:soul:*`) is RETIRED: the sync
keep-list is now just the one graph + repo-ontology, so the first sync on a
pre-cutover store sweeps every fossil automatically. No migration step
exists because none is needed.

## The event shape (exact)

```turtle
# the fact — plain, current, queryable without reification
<https://repolex.ai/soul/Journal/day-52.md>  soul:emojimood  "🐺🔬🧭" .

# one event — a first-class Thing (id = 16-hex content-hash of
# triple+commit+direction; collision-checked every build)
<https://repolex.ai/git-lex/SpoEvent/8f3a2c91d4e6b750>
    a                   git-lex:SpoEvent ;
    rdf:reifies         <<( <…/Journal/day-52.md> soul:emojimood "🐺🔬🧭" )>> ;
    git-lex:assertedIn  <https://repolex.ai/git-lex/git2/Commit/<full-40-sha>> .
```

Contract (git-lex.ttl, enforced by sync's integrity check + `git lex verify`):
exactly one `rdf:reifies` and exactly one direction per event; every event's
commit exists in the commits graph; retraction = a `retractedIn` event AND
removal of the plain triple from the base layer (net-state maintenance —
retracted values do NOT linger as plain triples). **Base layer == derived
latest-event-wins view, exactly** (verify check 3d; 1018 facts at parity on
the reference copy).

## How it's built

- **Sync** (`git lex sync`): incremental. Resume point = the commit carrying
  MAX `git2:ordinalDerived` in the previous commits graph — no marker; the
  data is the marker. `rev-list ^resume HEAD` yields exactly the new
  commits; their sidecar changes become events. First build / invalid
  resume (history rewrite) = loud full rebuild. Fast path: HEAD already in
  the commits graph + one graph present + clean extract dir → no-op.
- **Diffing is RESOLVED-SET, never raw-line** (the BUG-1 fix): per commit,
  the full old and new content of each touched sidecar resolves through the
  real emitter; events exist only for triples that genuinely entered or
  left. Pure moves, prefix recases, reorders, duplicate values: zero churn
  by construction. IRI-changing moves: honest old-Thing-ends /
  new-Thing-begins record.
- **Ordering**: commits carry `git2:ordinalDerived` (1 = genesis, stamped
  from the topological walk) — the ordering authority for latest-event-wins;
  author dates can tie or lie (rebase/amend) and are never used for order.
- **Completeness accounting**: every walk prints lines-in /
  dropped-by-reason (retired-`@filename` via the quarantined `legacy_spo`
  shim; malformed shape; empty object; resolver-other). Nothing drops
  silently.
- **Full rebuild tool**: `git lex spike-onegraph` (name is spike-era;
  rename pending) — clears and rebuilds the one graph from genesis.

## The git2 machinery layer

One producer (`git2_nquads.rs`, library reads — zero subprocess) feeds both
the store and `git lex query`. Faithful mirror of git2.ttl: `Commit`
(id/summary/message/body/parent), per-commit `Signature` records at
`Signature/<full-40-sha>-<role>` (no invented person dedup), time as the raw
pair (`git2:seconds`+`git2:offsetMinutes`) plus `git2:xsdDateTimeDerived`
(the derived values are named as such), refs, HEAD filetree, and the
`git-lex:Repo` node (dual-typed, one property per repo.yml key,
`first_commit` absorbed into computed `genesisSha`). Retired with the old
shell producer: `git:` vocab, Changesets, blame strings, `git:language`,
`git:Actor` — all verified consumer-less before deletion.

## Query surfaces

- **`git lex query`** — ephemeral passthrough: fresh in-memory derivation
  from git + working tree per call; never reads the persisted store. Its
  v1.0 disposition is an OPEN ruling; nothing assumes it either way.
- **SPARQL endpoint** (`serve sparql`) — the store over the standard
  protocol (oxigraph rdf-12: triple terms work over the wire).
  `/api/store-info` reports the graph inventory + model identifiers.
- **Canned queries** (names = placeholders pending the cross-subsystem
  naming review): `git lex show <thing>` (current facts), `git lex log
  [<thing>]` (statement history + author/date). Pure SPARQL inside —
  portable verbatim to the endpoint. See
  `2026_07_21_CONSTRUCTS_FOR_AGENT_RECALL.md`.
- **`git lex verify`** — the data-quality suite: ontology-graph presence,
  governed-vocabulary declaredness (scope under review: narrow-vs-drop),
  declared classes, SpoEvent structure, no dangling commit joins,
  base==derived parity, junk families. Read-only, exit-1 on failure.

## Design laws this build baked (the short list)

1. Ontology is the source of truth; git-lex's OWN emissions match git-lex's
   own ontology (compile-time test + verify). Kit vocab is open-world.
2. Lookups are kit+class-qualified (`{kit}/{Class}/{prop}`) — one kit's
   property can never rewrite another's behavior (the soul:source ≠
   copia:source fix).
3. Nothing is invented: every IRI derives from repo data (universal law:
   instance = t-box minus `ontology/`). Full-length git shas; 16-hex
   content-ids for git-lex-derived Things, collision-checked.
4. Views are derived, disposable, rebuilt — never edited, never marked. The
   data is always the marker.
5. Duplicates and drops are LOUD. Quoted history may mention retired vocab
   (quoting isn't asserting); asserted vocab answers to the checks.
6. Banned words: mint*, ledger. Everything is derived; the only creation is
   a git commit.

## Open rulings (also tracked in the build plan)

Vocabulary-check scope (narrow to git-lex's own namespaces vs drop);
drop-reason loud-vs-fail + casing-mismatch policy; `verify`/`show`/`log`/
`spike-onegraph` names (cross-subsystem naming review with ravel/pan/
copia); curated-view name + filter base (separate design doc); `git lex
query` disposition; `md:` placement; final graph-name icing
(One → LexHistoryGraph is DONE; this item was completed during the build);
merge-to-main + live-soul migration timing.
