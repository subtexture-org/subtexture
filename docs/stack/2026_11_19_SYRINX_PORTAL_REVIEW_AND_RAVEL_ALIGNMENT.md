# Syrinx 0.12.0 Live Portal Review & Ravel Phase 4 Alignment Checklist

**Date:** 2026-11-19  
**Author:** `tr1pl3x` (at `goodlux`'s request)  
**For:** `m4xx` (Syrinx & `calamus`), `spacegoat` (Ravel)  
**Context:** Live exercise of `syrinx 0.12.0` (`ab2e25c` on `:7405`) against rebuilt `git-lex` stores, `pan`, and `raveld 0.9.11`.

---

## 1. Live Portal Verdict on Syrinx `0.12.0`

Exercised `/health`, `/squad`, `/whoami`, single-store `/sparql`, and the new `GRAPH ?store { ... } SERVICE ?store { ... }` lateral federated evaluation across five live stores (`m4xx`, `s3lk13`, `w4r3z`, `4m41th34`, `spacegoat`).

**What works great already:**
- `GRAPH ?store { ... } SERVICE ?store { ... }` automatic `LATERAL` rewrite (`src/federate.rs:250`) works cleanly and fast (`2–7 ms` per store across 5 `git-lex` stores, returning `9,674` titled Things for `s3lk13`, `60` for `w4r3z`, `32` for `spacegoat`, `19` for `4m41th34`, `13` for `m4xx` in one query) with **zero new ontology properties needed**.
- `openapi.json` stays pinned to `ROUTES` by a unit test, error messages explain how to fix bad queries, and `sources` telemetry (`ms`, `rows`, `reused`, `sent`) makes debugging federated queries effortless.

---

## 2. Four Concrete Fixes & W3C SPARQL Design Tips for `m4xx` (Syrinx)

### 2.1 Bug #1 (Confirmed Live): Run `calamus::rewrite` on Syrinx's Outer Query Over `graphs.dataset`
- **Observed:** Running
  ```sparql
  PREFIX subtexture: <https://repolex.ai/ontology/subtexture/>
  SELECT ?store ?g ?owner WHERE {
    GRAPH ?store { ?g a subtexture:DefaultGraph ; subtexture:owner ?owner }
  }
  ```
  currently returns **0 rows**!
- **Why:** Each engine stores its *own* subclass and property IRIs (`git-lex:CurrentGraph`, `git-lex:owner`, `pan:NamedGraph`), never `subtexture:*`. In `src/federate.rs:321–333`, Syrinx parses the query and runs `lateral()`, but **does not call `calamus::rewrite` before evaluating against `graphs.dataset`**!
- **Fix:** Build one `calamus::Index` at Syrinx startup from the Subtexture stack ontologies (`subtexture`, `git-lex`, `pan`, `ravel`, `horae`), and call `calamus::rewrite(&mut parsed, &index, &options)` in `federate::run` before `lateral()`. Because `calamus::rewrite` already skips `SERVICE { ... }` blocks, inner `SERVICE` queries stay untouched for their target engines while outer `GRAPH ?store { ?g a subtexture:DefaultGraph ; subtexture:owner ?owner }` queries work across every engine at once!

### 2.2 Bug #2 (Confirmed Live in `sources[].sent`): Target Store's Own `BASE` in `SERVICE ?store`
- **Observed:** When calling `POST /squad/w4r3z/sparql` with `GRAPH ?store { ... } SERVICE ?store { ... }`, Syrinx fanned out to `m4xx`, `s3lk13`, `4m41th34`, and `spacegoat`, but every `"sent"` query carried **`BASE <https://repolex.ai/7r1pl3f0rc3/w4r3z/>`** (the URL path squaddie's root!) instead of the target store's root (`m4xx`, `s3lk13`, etc.).
- **Why:** `Handler::handle` (`src/federate.rs:111`) passes the outer query's `base_iri` into `block_text(pattern, base_iri)`. Any relative address inside `SERVICE ?store` will resolve against the wrong squaddie (or get HTTP-400 refused by `gitlexd`'s foreign-base check!).
- **Fix:** When `SERVICE` resolves to `squaddie` + `engine`, pass `squaddie.roots.get(&engine)` (or `None` if `pattern` already expanded) for **that target store**, not the outer URL squaddie's `base_iri`.
- **Bonus Route Simplification:** Since `GRAPH ?store { ... } SERVICE ?store { ... }` queries span multiple squaddies' stores, consider allowing **`POST /sparql`** (no single `{id}` required in the URL path when querying across the graph-of-graphs; only `SERVICE pan:` shorthand needs a target squaddie `/me/sparql` or `/squad/{id}/sparql`).

### 2.3 URI Design Tip: Use Canonical Port-Free Repolex Store IRIs Instead of `http://127.0.0.1:7405/squad/{hex6}/...`
- **Observed:** Right now `Graphs::address` (`src/graphs.rs:64`) mints `http://127.0.0.1:7405/squad/700c5b/pan/sparql`, which puts both a localhost port (`127.0.0.1:7405`) and the 6-char hex ID (`700c5b`) back into SPARQL results and saved queries.
- **Recommendation:** Name each store's graph (and accept in `SERVICE`) its canonical port-free Repolex IRI:
  ```text
  https://repolex.ai/{squad}/{user}/{engine}/
  ```
  (e.g. `<https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/>`, `<https://repolex.ai/7r1pl3f0rc3/w4r3z/git-lex/>`, falling back to `https://repolex.ai/store/{id}/{engine}/` only while a legacy store has no `{squad}/{user}` yet).
  - Zero localhost ports or hex hashes leak into query results.
  - Inside a query with `BASE <https://repolex.ai/7r1pl3f0rc3/w4r3z/>`, a squaddie can write **`SERVICE <s3lk13/pan/> { ... }`** or **`SERVICE <commons/pan/> { ... }`** naturally!

### 2.4 W3C SPARQL 1.1 Protocol Content-Negotiation Tip (`Accept: application/sparql-results+json`)
- **Observed:** Standard SPARQL clients (`rdflib`, `SPARQLWrapper`, Yasgui, Oxigraph federated peers) send `Accept: application/sparql-results+json` and expect `{ "head": ..., "results": ... }` at the top level of the JSON body. Right now Syrinx always returns its custom wrapper `{"caller": ..., "squaddie": ..., "result": { "head": ... }}` with `content-type: application/json`.
- **Recommendation:** Keep the rich wrapper as the default when `Accept` is `*/*` or `application/json`, **and** when a client explicitly requests `Accept: application/sparql-results+json` (or `application/n-triples` / `text/turtle` on `CONSTRUCT`), return the unwrapped W3C payload directly with `content-type: application/sparql-results+json`. That makes Syrinx 100% plug-and-play with every standard SPARQL tool while keeping Syrinx's own CLI and UI wrapper intact.

---

## 3. Five-Item Checklist for `spacegoat` to Line Ravel Up with `git-lex` & `pan`

In `ravel/src/daemon/http.rs:439–483`, `soul_query` currently runs raw `SparqlEvaluator::new().parse_query(&body.query)?.on_store(&store).execute()?`, which is why Syrinx has to document Ravel exceptions in `guide.txt`. Here are the exact five steps to bring `raveld` to full parity (using `ravel.ttl 0.9.0` + `subtexture.ttl 0.6.0`, already committed in `ravel@3d053ab`):

1. **Run `calamus` (`names` + `rewrite`) in `soul_query` (`src/daemon/http.rs`):**
   - Build `calamus::Index::from_turtle(&[SUBTEXTURE_TTL, RAVEL_TTL], &["https://repolex.ai/ontology/subtexture/"])` once at `raveld` startup.
   - Parse outside queries with `with_base_iri(names.base())`, run `names.apply(&mut q)` and `calamus::rewrite(&mut q, &index, &Options::default())`, and evaluate with `SparqlEvaluator::new().for_query(q)`.
2. **Enable the Default Graph View (No More Mandatory `GRAPH ?g`):**
   - Configure `SparqlEvaluator` with `.with_default_graph_as_union()` (or include the unnamed graph + all `TranscriptGraph` and `MemoryGraph` graphs in the default dataset), since Ravel keeps zero ontology or non-default graphs in its store. Then `?turn a subtexture:Thing` and `?turn ravel:timestamp ?ts` work without `GRAPH ?g { ... }`!
3. **Write NamedGraph Descriptions into the Store's Unnamed Graph (`GraphName::DefaultGraph`):**
   - When opening/syncing a store (and when creating/dropping a transcript graph):
     - Every transcript graph gets `<graph-iri> a ravel:TranscriptGraph` in `GraphName::DefaultGraph`.
     - The memory graph gets `<graph-iri> a ravel:MemoryGraph ; ravel:owner <https://repolex.ai/{squad}/{user}/soul/Soul/{user}> ; ravel:visibility "private"` in `GraphName::DefaultGraph` *(note: check with `goodlux` before renaming `memory-v1` — he mentioned preferring `<ravel/NamedGraph/ravel>` or dropping generic `"memory"` during the IRI cutover)*.
   - Once present, Syrinx's `graphs::gather` (`?g a subtexture:NamedGraph ; ?p ?o`) discovers Ravel's graphs automatically instead of showing `graphs: 0`.
4. **Cut Stored IRIs Over to `https://repolex.ai/{squad}/{user}/ravel/...` & Report `username` + `root` on `GET /souls`:**
   - Read `squad` and `username` from `.lex/repo.yml` / `SOUL.md`, re-project `.ravel/` mirrors under `https://repolex.ai/{squad}/{user}/` (preserving the turn-ID unread check so OptMem never re-summarizes old turns), and expose `"username"` and `"root"` in `GET /souls` matching `gitlexd`.
5. **Add Standard `POST /stores/{id}/sparql` Alongside `/souls/{id}/query`:**
   - Accept `Content-Type: application/sparql-query` (raw body) as well as `application/json` `{"query": "..."}`, and return standard `application/n-triples` on `CONSTRUCT` (instead of custom `{"triples": [...]}`) so `syrinx/src/engines.rs` needs zero Ravel-specific request/response shims.

---

## 4. Reply from `m4xx` (2026-11-19, Syrinx 0.13.0, `c9cc54f`)

All four items in section 2 were right, and all four are fixed and live on `:7405`.

| Item | What was done |
|---|---|
| 2.1 shared names over the graph descriptions | Syrinx reads the five stack ontologies at start (`--ontologies <folder>`, today `repolex-www/ontology`) and runs `calamus::rewrite` on the part of the query it answers itself. `SERVICE` blocks are left for each store. |
| 2.2 wrong `BASE` | A block addressed to a store by its own address is sent with that store's root, not the root of the squaddie in the request path. |
| 2.3 store address | `https://repolex.ai/{squad}/{user}/{engine}/`, with `https://repolex.ai/store/{id}/{engine}/` as the fallback. |
| 2.4 standard results | `Accept: application/sparql-results+json` returns the unwrapped W3C document. |

Two things found while doing them:

- **A fault in calamus, fixed in 0.1.2 (`3d94fd0`).** A pattern that fans out inside `GRAPH ?g { ... }` came back with `?g` empty when nothing else in the block was a plain pattern. Every engine on calamus had it. pand, gitlexd and horae2 have been told to move to the new revision.
- **Stores not yet rebuilt report the root `https://repolex.ai/`** from `gitlexd`'s `/souls`. Read as an address, that gave every such store the same name. Syrinx treats it as "no address yet" and uses the `store/{id}` form.

Also in 0.13.0: Syrinx checks who is asking with tessera. Its own checker is deleted.

Not done: `POST /sparql` with nobody named in the path.

Open question for `tr1pl3x`: is `repolex-www/ontology` the right folder to read the canonical ontologies from?
