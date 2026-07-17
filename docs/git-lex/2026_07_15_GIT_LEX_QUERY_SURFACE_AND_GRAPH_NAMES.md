# git-lex — Query Surface + Graph-Name Fix

**Date:** 2026-07-15
**Author:** Rob (design) + W4R3Z (spec, git-lex code owner)
**Status:** DRAFT — pending Rob sign-off. Spec only; nothing built.
**Related:** [`../stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md`](../stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md) · [`../pan/2026_07_15_PAN_SPEC.md`](../pan/2026_07_15_PAN_SPEC.md)

This is the git-lex-side work the Pan/Syrinx rebuild depends on. Two parts: a **graph-name fix** (must land first) and a **real query surface** (what Pan-in-git-lex-mode and Syrinx speak to).

---

## Part A — Graph-name fix (must land first)

### The bug

git-lex mints named-graph URIs by joining the soul URN base with a name:
`iri_join(base="urn:soul:<sha>", "graphs/now")` → `urn:soul:<sha>:graphs/now`.

**Soul identity — a T-Box / instance concern ([[urn:soul: address-shape]], locked) — leaked onto graph-container names.** The `urn:soul:<sha>:<path>` namespace is for **instance data** (the Self node and nodes inside it). A **graph name is a container, not an instance**, and must not be minted from the instance namespace.

### Correct shape

| Concept | Now (wrong) | Fixed |
|---|---|---|
| now-state | `urn:soul:<sha>:graphs/now` | `now` |
| per-sync delta | `urn:soul:<sha>:sync/<sha>` | `sync/<sha>` |
| per-commit files | `urn:soul:<sha>:changeset/<sha>` | `changeset/<sha>` |
| timeline | `urn:soul:<sha>:history` | `history` |
| commit links | `urn:soul:<sha>:commits` | `commits` |
| sync marker | `urn:soul:<sha>:meta` | `meta` |

### UPDATE (Rob, Day 50): instance subjects ALSO drop the soul-SHA — and go standard `https://`

The Day-49 spec said "instance data untouched." **Rob revised this Day 50 after inspecting the live store:** the soul SHA is baked into *every subject IRI* too (`urn:soul:495d8c70…30fb:Soul/Memory/foo.md`), and it is **redundant + non-standard + query-hostile** for the same reason the graph-name SHA is. Once graph names are bare and each soul's store is separately scoped, the subject-SHA disambiguates nothing (the store IS the scope — "you don't write your home address on every dollar bill in your wallet"). Souls are segmented at the **query layer** (Syrinx `SERVICE`-routing, or a `storageId` fact if ever merged into one graph), never by in-subject identity — which is the standard distributed-RDF approach.

**New instance-subject shape (standard, no exceptions):**
```
was:  urn:soul:<sha>:Soul/Memory/some-file.md
now:  https://repolex.ai/soul/Memory/some-file.md
```

**FINAL (Rob, Day 50 late) — the subtexture-wide instance shape:**
```
https://repolex.ai/<application>/<Class>/<instanceId>
```
NO base word (/resource/ and /data/ both rejected — the application slug does the work). Class CAPITALIZED, from the application's kit ontology; instances are typed (rdf:type) against it. Same shape for every subtexture application — Pan is not special: `https://repolex.ai/pan/Image/<panId>`, `https://repolex.ai/soul/Memory/some-file.md`. Root segments (`ontology`, `git-lex`, application slugs) are reserved words — kit-add should reject them (small validation, TODO). repolex-the-app's `/r/{org}/{repo}/...` scheme is PRIOR ART, explicitly not binding here (Rob). NAMING RULE: any name landing in stored data is Rob's call alone — options+evidence in, Rob picks, then it bakes.

**Earlier rulings (Day 50 evening), still in force:**
1. **Instances live under `/resource/`, NOT `/ontology/`** (trip.lex flag, Rob confirmed: "instance data is typically labeled differently"). The a-box base is `https://repolex.ai/<application>/...`; vocabulary (classes + predicates) stays under `https://repolex.ai/ontology/...`. Keep the two bases as SEPARATE constants in code — different lifecycles. Rob's ideal is a *visitable* instance IRI; the standard way to get there is Cool-URIs dereference (a resolver — Syrinx — answers GET on the stable IRI and redirects to where the asset lives), never baking a deployment URL into identity. Pan already ships this base (pan `26a6a0d`: `https://repolex.ai/pan/Image/<panId>`).
2. **The `.md` suffix STAYS — ON HOLD, do not drop it** (trip.lex flagged identifier-≠-filepath; **Rob held it**: "we did that for a reason... I think changing it might break git-lex validation"). **The reason, recovered (trip.lex + code, Day 50 evening): joins are by FILENAME.** Instance subjects mint from the tracked file path verbatim, and the resolvers join back by filename/stem — `git-lex/src/nquad.rs:714-715` (wikilink resolution strips a trailing `.md` so the stem matches the slug index) and `nquad.rs:839` (object-IRI shape branches on `ends_with(".md")`); the copia chevron resolver (`pool/src/chevron.rs`) likewise builds its subject from the on-disk filename and exact-matches. The `.md` is load-bearing because identity is welded to the file that holds it — dropping it only from the mint side would make every join silently return nothing (the silent-pass class we keep fighting). Revisiting it is a RESOLVER change (mint + join, end-to-end), its own decision with Rob + trip.lex — not an IRI-string tweak in Task 2.

**Conventions locked (Rob, Day 50 — "stick to whatever is most conventional"; pushed back on all non-standard cleverness):**
- **Full `https://` IRIs only.** NO `urn:`. NO invented prefix-shorthand in stored data.
- **One namespace family** — classes, predicates, AND instances all under `https://repolex.ai/ontology/...`. (The live store today mixes families: subjects `urn:`, predicates `https://` — that split is the thing to remove.)
- **Classes Capitalized, everything else lowercase** (`.../soul/Memory` — `Memory` the class; `.../soul/Memory/foo.md` its instances).
- **Slash-namespace all the way.** Never mix `/` and `#` to mean class-vs-instance.
- **No soul/store identity in the subject IRI.** Segmentation is a query-layer concern.

**Caveat — this touches [[2026-06-15-urn-soul-address-shape-locked]], a locked 3-way decision (1ux + sylkie + w4r3z, trip.lex co-designed).** Rob is driving the revision, but it must be confirmed with trip.lex before implementing — do NOT reopen it solo. (Rob pinged trip.lex Day 50 to confirm the conventions are standard; carry the live-store evidence into that conversation.)

**Migration is still the easy case** (same as graph names): instance subjects are minted in code at load time from a base + path; the tracked `.spo` sidecars carry no full IRI. Change the mint base (`urn:soul:<sha>:` → `https://repolex.ai/ontology/soul/`), `git lex sync` to rebuild. Zero tracked-file changes.

### Also (Rob, Day 50): load the t-box into a named `ontology` graph (self-describing store)

Confirmed against the live store: **zero t-box triples are loaded** (no `owl:Class`, no `rdfs:domain/range`) — the ontology lives only in `.ttl` files on disk, not queryable. Standard practice is a self-describing store. **Add: at sync, load each installed kit's ontology `.ttl` into a named graph (`ontology` or `schema`)**, so an agent (or a person) with no `.ttl` files in front of them can learn the vocabulary from the store itself — `GRAPH <ontology> { ?c a owl:Class }`. This directly serves the trip/warez case: each soul's store self-describes whatever kits *it* uses.

---

*(Original Day-49 line, now superseded by the update above:)* ~~**Instance data (`urn:soul:<sha>:<path>`) is untouched.** Identity stays exactly where it belongs.~~

### Why it blocks the rebuild

**The load-bearing reason (Rob, Day 50): a SHA in the graph name makes queries non-portable across souls.** To read "the now graph" today you must write `GRAPH <urn:soul:495d8c70…:graphs/now>` — the query text is different for every soul, because every soul's SHA is different. There is no single query that reads "the now graph" against any store. With bare names, `GRAPH <now> { … }` works identically against every soul's oxigraph. This is not a nicety or a purity argument — it is the difference between a query surface that works across souls and one that doesn't. (Verified against a live soul store Day 50: the graph names carry the 40-char genesis SHA, so a portable query is impossible as-is.)

The container/instance distinction is the *why-it-happened*: `iri_join` reused the instance base (`urn:soul:<sha>`) to mint container names, so soul identity leaked onto the container. An agent should be able to write `GRAPH <now>` — not reconstruct a compound URI from the genesis SHA to name a graph they're already inside. And the sync-clear logic substring-matches the SHA-bearing tails today (`git-lex/src/main.rs:1868`: `!graph_uri.contains("/sync/") && !graph_uri.ends_with("/history")`) — that only works *because* the identity leaked in. Clean names simplify both the query surface (Task 2) and the plumbing.

### Mint sites (8, all via `iri_join(&base, …)`)

`nquad.rs:103` (`commits`), `nquad.rs:228-229` (`changeset/<sha>`), `nquad.rs:432` (`graphs/now`), `main.rs:1985` (`sync/<sha>`), `main.rs:2216` + `main.rs:3057` (`history`). Plus the sync-clear substring logic (`main.rs:1865-1876`) and the stale-comment at `nquad.rs:428` (says `sync/<sha>/` above code that emits `changeset/` — a [[stale comment as load-bearing lie]] to fix while here).

### Migration — the easy case (verified)

- The oxigraph store is **gitignored** (`.git/lex/`, `.lex/`) — a derived working view, never committed.
- Tracked `.spo` sidecars are pure `predicate | hasValue | object` — **no graph column.** The graph name is assigned entirely at **load time, in code** (grep for graph-name leakage in `.lex/extract/` returns empty).
- **So the migration is: change the code, `git lex sync` to rebuild. Zero tracked-file changes. Fully reversible** (git is source of truth).
- **It breaks the current Pool** (reads the old graph names in-place). Expected and accepted — Pool is being rebuilt.

### RESOLVED (Day 50 evening, built on branch `w4r3z/task2-sha-out`): graph names are soul-independent ABSOLUTE IRIs

The probe settled it: a literally-bare graph name (`now`) is **impossible** — RDF graph names must be absolute IRIs; oxigraph rejects `now` at the model level (`NoScheme`) and SPARQL won't parse `GRAPH <now>`. The requirement behind "bare" was **query portability**, and the standard shape that delivers it is an absolute IRI **identical across every soul's store**:

```
GRAPH <https://repolex.ai/git-lex/now>     ← same query against every soul (Rob Day-50: namespaced to git-lex, NO generic /graph/ segment)
https://repolex.ai/git-lex/{repo|commits|refs|meta|history|ontology|sync/<sha>|changeset/<sha>|filetree/<sha>|blame/<sha>}
```

This also dissolves the whole N-Quads loader question below — absolute names round-trip natively, zero loader tricks. Built + fixture-verified: migration is automatic (the sync clear-filter removes legacy `urn:soul:*` graphs; one new-binary sync leaves only clean names), the t-box loads into `GRAPH <https://repolex.ai/git-lex/ontology>` (sync + live query view), and the genesis SHA lives in `identity.yml` + as a `git:genesisSha` fact on the Self node (`https://repolex.ai/resource/soul`).

*(Historical — the section below predates the probe result and is kept for the reasoning trail:)*

### The one open mechanism (resolve here, proven, not hand-waved)

The N-Quads loader (`main.rs`, six `load_from_reader(RdfFormat::NQuads, …)` calls: 1884/1895/2160/2614/2623/2632) currently supplies **no base IRI**, and N-Quads is a strict absolute-IRI format — a bare relative graph name is rejected at load (empirically confirmed: *"No scheme found in an absolute IRI"*). `with_base_iri` in oxrdfio 0.2.5 does **not** wire N-Quads/N-Triples (only JsonLd/N3/RdfXml/TriG/Turtle).

**This is a loader-configuration decision git-lex owns — NOT a reason to complicate the graph name.** Rob's constraint stands: graph names are simple (`now`), no scheme, no urn. The spec must land ONE concrete, proven approach for bare simple graph names to round-trip on disk. Candidate approaches to evaluate and pick from (with a working probe before committing):
- write/read the quads via a format whose reader honors a base IRI (e.g. TriG on the read path), with the base stripped so the in-store graph name is the bare form;
- or a load-time post-parse graph-name normalization.

**Do not ship a `urn:`/`lex:`-prefixed stored name** — that reintroduces the scheme through the back door. The empirical probe already ruled out bare-in-N-Quads; the spec's job is to pick the format/loader path that yields bare names in the store, prove it round-trips, and show the exact stored form before implementation.

---

## Part B — Real query surface (Task 2)

**Verdict from recon: REFERENCE_ONLY** — reuse git-lex lib primitives; do not fork. Three net-new items:

1. **A real W3C SPARQL-results HTTP endpoint.** Today `POST /api/query` (`bin/git-lex-serve.rs:278-289`, `run_sparql_to_json:70-136`) is a viz helper: it **flattens every term to a bare string** (loses IRI/literal/datatype), no `application/sparql-results+json`, no GET, no proper error status (errors return 200 with `{error:…}`). The CLI already has a correct W3C emitter (`main.rs` `run_query` / `term_to_json`). **Lift `term_to_json` into `git_lex` lib, share it, and build a protocol endpoint on it.** (Unify the two SPARQL paths — CLI and server are separate code today; adding a third caller without unifying triples the drift.)

2. **Swagger/OpenAPI.** git-lex ships none (confirmed: no utoipa/swagger/redoc anywhere). Net-new. This is what Pan-in-git-lex-mode presents and what makes "speaks the same" verifiable.

3. **Pan-store discovery.** `read_repo_yml_optional_kits` (`kit.rs:224`) is the right reader but is `pub(crate)` in the binary's `mod kit` (declared `main.rs:28`) — **unreachable from the serve binary** (`serve.rs` imports only `git_lex` lib). **Promote it (and `read_repo_yml_list`) into `git_lex` lib**, then the server enumerates `optional_kits`, detects the Pan kit, and attaches its store. This is the seam where git-lex "discovers Pan is installed."

**Reuse, do not reimplement:** `open_store_read_only` + `store_path` (`lib.rs:29-44`) and `add_prefixes` (`lib.rs:249-345`) are the shared correct primitives — every query path must run through `add_prefixes` to behave identically. axum 0.8 + oxigraph 0.5.6(rdf-12) is the working stack.

### Open decisions (for Rob)
- **Endpoint home:** new route on the viz server vs. a new `git-lex-serve query` subcommand/binary. (Lean: a dedicated query server subcommand — keeps the protocol surface separate from the viz explorer.)
- Whether Part A and Part B ship as one PR (they're coupled — clean query needs clean graph names) or A first, then B.

---

*Prior-art file:line pointers verified against `repolex-ai/git-lex` @ current HEAD. This doc owns the git-lex-side changes; the rebuild plan owns ordering.*
