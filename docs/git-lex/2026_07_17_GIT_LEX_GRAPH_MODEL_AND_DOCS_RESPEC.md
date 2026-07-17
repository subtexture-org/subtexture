# git-lex — Graph Model Respec + Documentation Pass

**Date:** 2026-07-17 (Day-50 night session)
**Author:** Rob (design) + W4R3Z (spec, code owner)
**Status:** DRAFT — decision sheet for Rob where marked ⚖️. Builds on the Task-2 branch (`w4r3z/task2-sha-out`); ships in the same cutover so souls migrate ONCE.
**Trigger:** the union-default-graph dig (Day-50 night). Root finding: the graph model accreted during the hackathon era and was never re-examined; the union switch was a patch over an empty default graph that turned poisonous as more graphs arrived. Rob: "ALMOST fully baked, not quite" — this respec + docs is the path to releasing git-lex publicly.

---

## FRAMING (Rob, Day-50 late — supersedes any "Subtexture doesn't need it" reasoning below)

**git-lex is a GENERAL base utility, usable on any repo. It is not a Subtexture tool.** Subtexture is one consumer. Therefore: every feature must WORK and be WELL-MADE regardless of whether Subtexture uses it day-to-day. "We don't need query" ≠ query may be undocumented. "We don't need history immediately" ≠ history may stay slop. Config defaults (like history off) are performance/UX defaults, never quality waivers. We have a responsibility to make good code here.

## The three product lanes

git-lex is not one feature. It is three, and the confusion came from them sharing one undocumented graph model:

### Lane 1 — git-to-RDF passthrough ("git features, results as RDF")
The ORIGINAL git-lex: walk a git repo, emit its structure as RDF — commits, file trees, blame, changesets. Where the project started. Not what Subtexture needs day-to-day, but a legitimate standalone capability someone will want ("RDF output from git").
- **Ruling (Rob):** lives on as a documented feature. Does not die.
- **Ruling (Rob):** it is currently misnamed — `git lex query`'s live-view generation is this lane wearing the most generic possible name. It should be its own named thing.
- **RULED (Rob):** keep the name `query` for now — no rename churn today; document it fully as-is. Revisit naming later if it earns it.
- **First deliverable: documentation** — what it produces (each graph kind + vocabulary), how to invoke it, example output. "This is base git-lex functionality; should not need re-discovering."

### Lane 2 — the context graph (history/sync machinery)
The hackathon showpiece: track every semantic change from the start of a repo (RDF 1.2 annotated triples), watch a knowledge graph evolve through time (the viz). Real wow factor; expensive; not needed for Subtexture souls.
- **Ruling (Rob):** becomes a **config-gated feature, OFF by default**. Safe to gate because it is entirely derived from git history — can be rebuilt any time (slow on big repos, acceptable).
- Covers: `history`, `meta` (its marker), `sync/<sha>`, and the per-SHA `changeset/` family. (Exact set to confirm during build.)
- With the default OFF, the per-SHA graph-growth problem disappears for Subtexture souls. For enabled repos, v1 policy = keep everything (documented); retention is future work.
- **RULED (Rob):** home = `repo.yml`; key = `build-history-on-sync` (⚖️ spelling: repo.yml's existing keys are snake_case — `build_history_on_sync` would match; Rob confirms hyphen or underscore). Scaffold with an inline comment: "builds history on every sync, but can be slow on first sync with large repos". Default: absent/false = OFF.
- **VERIFY BEFORE BUILDING (Rob's caution):** whether history-graph creation depends on the `now` graph existing (and on its NAME). Initial code read says the history walker re-emits from `.spo` sidecars via the shared emitter and does NOT read `now` — but this must be proven with a test before any change to `now` semantics.
- VERIFIED Day-50 night: viz IS operational (starts via MCP or `git lex-serve viz --port 7878`; serves from `.lex/www/` on disk — assets NOT embedded, that debate settled April: binary = server only, kit installs/updates the pages). No hardcoded graph names (queries use `GRAPH ?g`). BUT it is UNFINISHED (Rob, live inspection): node connections/edges don't render, only one class shows. **RULED (Rob): finishing the viz is a git-lex feature we keep — it's great, finish it.** Own workstream after the graph-model build; its union usage stays private to its endpoints.

### Lane 3 — the default graph (current state of any repo)
A **purpose-built DEFAULT graph: everything about the repo, at current.** This is what `now` was supposed to be, and what ad-hoc agent queries should hit with zero graph knowledge. Standard SPARQL semantics — a bare `?s ?p ?o` reads exactly this.
- **Union switch: DELETED** from both query paths (CLI + endpoint). It was a patch over the empty default graph; with a real default graph it has no job. (Root-caused Day-50 night: for CLI queries the union merged ~1,500 knowledge rows with ~10,000 rows of commit/filetree/blame/changeset plumbing — the "finding the right graph" pain agents kept hitting.)
- **Contents (draft — extends what `now` holds today):**
  - everything `now` emits today: kit-typed frontmatter facts (typed literals per kit ontology), wikilinks (`lex:linksTo`), `rdf:type` (kit classes + `lex:Document`), `fm:path`, `git:blobHash`
  - **NEW per-file git facts (RULED, Rob: "feels basic"):** creation date (first-commit author date of the path), last-modified date (last-commit author date), author name. (Author = wrote the change; committer detail stays in Lane-1's `commits` graph.) Derived from git log at sync; cache by blobHash/path so unchanged files don't re-walk.
  - **RULED (Rob): the `repo` graph KEEPS its named-graph home** — it is Lane-1 in spirit ("return the repo.yml settings via RDF"). But it was tacked on unspecced: the git-lex ontology must DECLARE what it emits (`git:Repo` class exists; `genesisSha` + the repo.yml-field properties need declarations). Spec the repo-graph vocabulary as part of this pass.
- **RULED (Rob, leaning-keep, pending verification):** `now` COEXISTS with the default graph — they will differ (now = extracted knowledge view; default = the purpose-built current-state view). Final confirm after the history↔now dependency check.
- `ontology` graph stays named (deliberate scoping: `GRAPH <…/git-lex/ontology> { ?c a owl:Class }`), as shipped Day-50.
- `commits`, `refs`, `filetree/`, `blame/` remain Lane-1 named graphs (generated when Lane 1 is invoked / config-gated at sync — exact wiring in build).

### One contract across both query doors
Today `git lex query` (fresh in-memory build) and the persistent store (endpoint/Pool/viz) can answer the same question differently — proved Day-50 night (CLI view had no sync/history; store did). **The contract after this respec: both doors serve the same graph model; the CLI's only privilege is working-tree freshness for the default graph.** How the CLI achieves that (read persistent store + overlay, or regenerate-to-same-shape) is an implementation choice inside the contract.

---

## NamedGraph — graphs become typed ontology objects (Rob, Day-50 late; trip.lex receipts in soul-kit/2026_07_17_NAMEDGRAPH_AS_ONTOLOGY_OBJECT.md)

**RULED (all Rob):**
- Named graphs get a CLASS in the base ontology: **`lex:NamedGraph`** in `lex.ttl` (ns `https://repolex.ai/ontology/git-lex/lex/`; ships via git-lex-kit-base). `rdfs:subClassOf sd:NamedGraph` (`http://www.w3.org/ns/sparql-service-description#` — hash ns, http, verbatim). UpperCamelCase confirmed standard (rdfs:ContainerMembershipProperty precedent).
- **Application slug for lex-minted instance data = `lex`** ("git-lex" is only the binary name required by git-extension naming). Graph names become instances under the universal pattern `application/Class/instance`: `https://repolex.ai/lex/NamedGraph/now`, `.../NamedGraph/history`, `.../NamedGraph/repo-ontology`. (Supersedes the interim `https://repolex.ai/git-lex/<name>` base — one-constant change + fixture re-verify at build.)
- Each NamedGraph instance carries `sd:name` = the IRI of the graph it names. TWO RESOURCES: the description object (`.../lex/NamedGraph/now`) vs the graph itself — never collapse them (ttl comment).
- **Ontology graph renamed `repo-ontology`** (was `ontology` — too confusable). **SINGLE merged graph, full stop** — all installed kit TTLs load into it. trip's "index hybrid" (NamedGraph objects as a resolution layer for cross-repo scripting) was presented and **DECLINED (Rob): no complicated index scheme; add complexity only if plain proves insufficient.** NamedGraph instances exist as queryable objects, nothing built on top.
- Type-facts (`?g a lex:NamedGraph`) live in the default graph.
- NOTE for the lex.ttl writer (trip): `lex` is now BOTH a t-box vocab prefix (https://repolex.ai/ontology/git-lex/lex/) AND an a-box application slug (https://repolex.ai/lex/) — two different namespaces sharing a short name, correct and intended; one-line ttl comment so nobody unifies them.

**RULED (Rob): the git machinery is the `git` application, using the existing git ontology (git-lex-kit-base ontology/git/git.ttl).** Its instances follow the universal pattern under the `git` slug with the git.ttl classes: `https://repolex.ai/git/Commit/<sha>`, `.../git/Blob/<hash>`, `.../git/Branch/<name>`, `.../git/Tree/<sha>/<path>` (replacing the current `.../soul/commit/...` lowercase forms). `git` joins the reserved root segments. Folds into the Capitalization sweep. (entity/ann stay separate — history-feature design debt, ruled earlier.)

**Parked drift (trip receipts, fix in passing):** git.ttl's owl:Ontology subject drops its own `git/` segment; trailing-slash inconsistency across the 4 base ttl ontology subjects.

## Agent-ergonomics principle (Rob, Day-50 — governs all help text + docs)
git-lex's agent-facing surface REMOVES decisions from agents: `save` exists so agents don't deliberate commits; sync is deliberately un-advertised (an agent told about it will ritual-run it); SHACL exists so agents can't bend rules per-doc. Rule for every doc/help sentence: never suggest an optional step, never present a choice the system can make — ask "what will an agent loop DO with this line?"

## The documentation pass (Rob: "this is probably the best time")

Started once, derailed by CoPIA. Scope for this pass, written against the POST-respec model:
1. **README refresh** — what git-lex is (the three lanes), install, 5-minute path.
2. **The graph model** — one page: every graph, its contents, its lifecycle, which lane owns it, worked example queries. (The page this whole night was missing.)
3. **Lane 1 doc** — the git-to-RDF passthrough: invocation, vocabularies (git:/lex:/fm: namespaces), output formats.
4. **Lane 2 doc** — the context graph: what it is, the config switch, rebuild cost, the RDF 1.2 annotation model, viz.
5. **Query surface doc** — `git lex query`, the SPARQL endpoint (`git-lex-serve query`), Swagger pointer, prefix injection, worked examples against the default graph.
6. **Kits doc** — pointer set; kits are documented in their own repos.

**RULED (Rob): public documentation ships via GitHub Pages** (robust docs site with how/when/why + examples per feature) plus a refreshed README. Design docs stay in `git-lex/docs/` per convention; the Pages site is the user-facing surface.

---

## FOUND Day-50 night: the reader/writer contract (must resolve before release)
oxigraph docs (0.5.9, verbatim): "Opening as read-only while having an other process writing the database is undefined behavior." Our read-only holders — viz (opens ONCE at startup and holds a frozen snapshot), the SPARQL endpoint (per-request), Syrinx (per-request) — can all overlap a `git lex sync` write. Documented-UB class. ⚖️ Contract options: (a) readers detect/retry around sync (lockfile handshake); (b) writes go through a server that owns the store; (c) accept + document for localhost-solo, fix for multiagent. Also: viz should reopen per request (or on sync signal) instead of serving a startup snapshot.

Also ⚖️: `git-lex-serve query` name collides with `git lex query` (Rob: "SUPER CONFUSING") — rename candidates `sparql` / `endpoint`; zero users, free change.

`listen` (7879) clarified: standalone SSE relay (POST /notify → SSE /events), squad plumbing, not viz-related; its startup store-check is vestigial.

## Prefab queries (Rob, Day-50 late — design item)
Discovery today requires knowing SPARQL idioms (SELECT DISTINCT ?p with counts, DISTINCT ?type — both verified usable). Rob: make them PREFABS — canned named queries so discovery is zero-knowledge, e.g. types / predicates / vocabulary / docs. Open design: invocation shape (`query @types` vs subcommands vs flag), table vs CONSTRUCT-RDF output (RDF fits the git-to-RDF identity), expose on the sparql server too?, and fold `git lex list` in (it's a prefab already, but reads shape FILES not the graph — unify). ⚖️ names + shape = Rob.

## Server surface cleanup (Day-50 night, Rob live-triage)
- `git lex serve` help text is misleading: "Start servers (viz, listen). Delegates to git-lex-serve" reads as if it starts BOTH. FACT: it is a pure passthrough (`git lex serve viz` starts exactly one server). Fix the help text to say so, and list all three subcommands (viz 7878 / listen 7879 / sparql 7880).
- Naming confusion: `git lex serve` (passthrough) vs `git-lex-serve` (the binary) — document clearly; consider whether the passthrough earns its keep.
- **No stop command exists** — killing servers is `pkill -f git-lex-serve` today. Same gap Pool hit (pool start/stop spec). ⚖️ add `git lex-serve stop`?
- `git-lex-serve sparql` (renamed from `query` — Rob: two "query" things was SUPER CONFUSING; shipped a3fde8d).
- `git lex raw` help text unclear (Rob triage): it is the RAW TRANSCRIPT MIRROR (harness session .jsonl -> Raw/ in the soul repo; live on every save, `raw backfill` = one-shot rescue). Rewrite help text + document.
- `git lex display` with no viz server running: clean error + exit 1, tells you how to start it (verified). Fine as-is; document.
- ⚖️ merge viz + sparql into ONE server (pages at /, protocol at /sparql) so the viz consumes the real endpoint and its flattened /api/query dies — pending Rob.

## Folded-in open items
- **`o:` prefix review** (task #39): examine as we walk the system during this respec (Rob: not a standalone decision, review in context).
- **Machinery-kind capitalization — RESOLVED (Rob): Classes Capitalized everywhere**, but the sweep covers GIT-DERIVED kinds only (`Commit/`, `Tree/`, `Branch/`, `Tag/`, `Blob/`). **RULED (Rob, Day-50 late): `entity/` and `ann/`/`spo-ann/` do NOT enter the core ontology as-is** — history-feature artifacts that were never designed. BUT off-by-default is NOT the fix (the artifacts return the moment anyone enables history). **The real item: finishing the history feature INCLUDES properly designing its record format** — typed, vocabulary-backed (feature-scoped ontology), documented. That design work stays on the list as part of the history feature's completion.
- Second-sync display quirk ("Total sync graphs: 2") — fix in passing.

## Ordering
1. Verifications (history↔now dependency; viz operability) — evidence before decisions.
2. Rob rules on the ⚖️ items.
3. Build on the Task-2 branch; fixture-verified like everything else this session.
4. Documentation pass against the built reality.
5. One cutover (existing task #38 checklist), then release prep.

*Spec owner: w4r3z. Nothing here installs before Rob calls cutover.*
