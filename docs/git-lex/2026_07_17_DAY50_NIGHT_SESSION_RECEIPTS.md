# Day-50 Night — Consolidated Session Receipts

**Date:** 2026-07-16 → 2026-07-17 (one continuous session, Rob + W4R3Z, trip.lex consulting)
**Purpose:** park everything uncovered/ruled/built tonight in one place. Detail lives in the linked docs; this is the index and the state of the world.

---

## The naming law (final state)

One pattern everywhere: **`https://repolex.ai/<application>/<Class>/<instanceId>`** for instances; vocabulary under `/ontology/…`; Classes UpperCamelCase; full https IRIs only; no urn:, no base words, no store/soul identity in any IRI.

| thing | shape |
|---|---|
| soul documents | `https://repolex.ai/soul/Memory/some-file.md` (`.md` kept — joins are by filename, ON HOLD ruling) |
| Pan media | `https://repolex.ai/pan/Image/<panId>` + typed `a pan:Image` |
| git machinery | `https://repolex.ai/git/Commit/<sha>`, `git/Blob/…`, `git/Branch/…` (RULED; build pending) |
| named graphs | instances of `lex:NamedGraph` (⊑ `sd:NamedGraph`): `https://repolex.ai/lex/NamedGraph/now`, `…/history`, `…/repo-ontology` (build pending; interim code still `…/git-lex/<name>`) |
| Self node | `https://repolex.ai/soul` — genesis SHA is a FACT (`git:genesisSha`), never in an IRI |
| vocabulary | `/ontology/…` — ⚖️ OPEN: flat `/ontology/<application>/<Term>` generalization (drop `git-lex/` + `kit/` groupings; pan already flat; trip's archaeology says the groupings were drift; **Rob ⇄ trip chat pending**) |

Meta-rule (Rob, hard): **stored-data naming is Rob's call alone** — options+evidence in, Rob picks, then it bakes.

Detail: `soul-kit/2026_07_16_INSTANCE_IRI_NAMING_LAW.md` (trip's canonical law doc), `soul-kit/2026_07_17_NAMEDGRAPH_AS_ONTOLOGY_OBJECT.md`, `soul-kit/2026_07_17_ONTOLOGY_GROUPING_SEGMENT_ARCHAEOLOGY.md`.

## Built tonight (all branch-side; NOTHING installed — cutover is one coordinated event)

| what | where |
|---|---|
| Pan: panId identity + final IRI shape + `rdf:type` against ontology; ontology review fixes (deferred-block, versionInfo, time-anchor contract) | `repolex-ai/pan` local, through `cec4dff` |
| git-lex Task 2 Part A: SHA-out of graph names + subjects; identity→identity.yml+fact; migration self-cleaning | branch `w4r3z/task2-sha-out`, `addd6f3` |
| git-lex Task 2 Part B: W3C SPARQL server (`git lex-serve sparql`, renamed from query) + Swagger; shared `w3c_query`; kit readers promoted to lib; root-anchored `_at` variants | `902f571`, `a40b635`, `a3fde8d` |
| Syrinx v0.1: routed per-soul SPARQL, boundary-identity rules (400/404/no fallback), registry=~/.lex/repos; files lane 501 | `repolex-ai/syrinx` local, `649fce6` |
| Ontology graph rework: loads at init/kit-add/kit-update ONLY, persists across syncs, shapes excluded | `81fe28a` |
| `raw` transcript mirror REMOVED entirely (core-vs-agent-context boundary) | `c4e3639` |
| Help cleanup: raw gone, one-line summaries, wrap_help, save text fixed | `5ce35fc`, `c740170` |
| SPARQL 1.2 verified live (`<<( s p o )>>` parses + evaluates); Swagger labeled accordingly | `ca48c9e` |

## Root-caused tonight

- **Union-default-graph**: set on every query path; correct BY DESIGN for `git lex query` (fresh git-to-RDF view, union of its own graphs); WRONG as copied onto the persistent-store sparql server (stale sync vintages, non-standard semantics). CLI keeps it; server loses it (build pending).
- **Two stores**: `git lex query` builds a fresh in-memory view (working-tree-true, by design — agent ergonomics: save is fast, no sync nagging); persistent store serves endpoint/Pool/viz. Divergence documented; one-contract item in respec.
- **Graph-model accretion**: 11 graph kinds, three naming conventions, none documented — the respec sorts them into three product lanes (git-to-RDF / context-graph / default graph).
- **oxigraph reader/writer UB**: `open_read_only` during a concurrent write is documented UB (store.rs:206) — contract needed before release.
- **`ontology/git-lex/` grouping = drift** (trip archaeology, receipted) — never a decision; collision rationale refuted.

## Principles banked (memory + respec)

- git-lex is a **general base utility** — every feature works and is well-made regardless of Subtexture's needs; defaults are never quality waivers.
- **Agent surfaces remove decisions** (save/sync/SHACL rationale); help/docs never advertise optional steps.
- **Core carries only bare-repo-meaningful features** (the raw-removal test).

## The build list (respec `2026_07_17_GIT_LEX_GRAPH_MODEL_AND_DOCS_RESPEC.md`, all on the same branch → ONE cutover)

1. Purpose-built default graph (current state + per-file created/modified/author from git; type-facts for NamedGraph instances)
2. Union removal from the sparql server (CLI keeps it)
3. `build_history_on_sync` repo.yml switch (⚖️ underscore vs hyphen)
4. Graph names → `lex/NamedGraph/<name>` + `repo-ontology` rename + NamedGraph class in lex.ttl
5. git machinery instances → `git/Commit/<sha>` etc. (Capitalization sweep)
6. Repo-graph vocabulary declared; 2 ttl self-description bugs fixed
7. `git lex serve` help-text fix
8. History feature record-format design (entity/ann) — part of finishing that feature, not skippable
9. Documentation pass: GitHub Pages + README + graph-model page + discovery recipes (+ prefab queries design ⚖️)

## Open decisions (Rob)

- Flat `/ontology/<application>/` generalization (chat with trip in progress)
- `build_history_on_sync` spelling; server `stop` command; viz+sparql single-server merge; reader/writer contract; prefab-query shapes/names
- Cutover timing (task #38; Selkie UI + m3rc/Iris coordination)

## Code review

Deep structural review of git-lex ordered by Rob (pre-soft-launch): dead/vestigial code, module structure, doc-drift, silent-drop patterns, correctness. Findings doc will land beside this one.
