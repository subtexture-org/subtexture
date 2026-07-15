# Pan / Syrinx Rebuild — Integration & Build Plan

**Date:** 2026-07-15
**Author:** Rob (design) + W4R3Z (spec), in-person session
**Status:** DRAFT — pending Rob sign-off. Spec only; nothing built.
**Scope:** the *ordering*, the *decision*, and the *salvage boundary* for pulling Pool apart into Pan (media store) + Syrinx (router) + git-lex changes. Points OUT to the per-tool specs; does not restate them.

**Reads:**
- [`../pan/2026_07_15_PAN_SPEC.md`](../pan/2026_07_15_PAN_SPEC.md) — Pan media store (modes 1 & 2)
- [`../syrinx/2026_07_15_SYRINX_SPEC.md`](../syrinx/2026_07_15_SYRINX_SPEC.md) — Syrinx router (mode 3)
- [`../git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md`](../git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md) — git-lex-side changes
- [`2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md`](2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md) — the plain-language stack overview (context)
- Prior art source: `repolex-ai/pool` (~20.8k LOC, 18 modules) and `repolex-ai/git-lex`

---

## Why rebuild (the decision, on the record)

Pool began as one thing: **a standalone media store, companion to git-lex.** That thing was never actually shipped. Instead Pool accreted a queue, workers, a distributed-query surface, a security model, overcomplex identifiers, and a bolted-on ontology — each rational in the moment, but the sum is a corner we cannot build forward from. Rob's ruling (2026-07-15): *"we've built ourselves into a corner … we can't let the cruft dictate development, and we certainly shouldn't be defending it."*

**Decision: rebuild, salvaging the crown jewel.** Not massage-in-place, and not from-zero either. The reasoning:

- The thing making Pool unworkable is **entanglement**, not bugs. Queue + store + router + security + identity are fused. Massaging means *unweaving in place* — every cut risks the parts worth keeping, and often costs more than rebuilding the clean thing.
- The new design is genuinely *simpler* — three thin modes over one core, no queue, no security model, models-behind-URLs. A clean thing this small is faster to write than the equivalent is to carve out of 20.8k lines.
- Rob's own framing already decided it twice. Massaging *is* letting the cruft set the shape.
- **But** the RDF+vector search engine — the crown jewel — is proven and works on real data. It is worth **porting intact, not reimplementing.**

So: **rebuild the skeleton clean, lift the vector core across intact.** New binary, new clean modes, the proven search engine comes along as a lifted module.

*(Downtime is not a reason to preserve Pool as-is: the git-lex graph-name fix (below) breaks Pool regardless, so "avoid downtime" is already moot.)*

---

## The salvage boundary (verified against Pool source)

Read-only recon of `repolex-ai/pool` pinned each concern to a verdict. This is the contract for what crosses into the rebuild vs. what stays behind.

| Concern | Verdict | What it means for the rebuild |
|---|---|---|
| **Vector search core** | **LIFT_INTACT** | The jewel. `lib.rs:1201-1308` (`fn search`), `VectorIndex` (`lib.rs:1430-1489`), `add_vector` (`965-1003`), `npy.rs:38-153`. Deps: oxigraph 0.5.6 + usearch 2.25. **Zero queue/router/security in the read path.** Port as a unit. |
| **Filesystem layout** | **LIFT_WITH_CHANGES** | `layout.rs:41-124` (`PoolLayout`) — keep the three-root shape (`oxigraph_root`/`hnsw_root` local, `storage_root` overridable). Simplify Pool's overcomplications. |
| **XMP + ontology model** | **LIFT_WITH_CHANGES** | Lift the two-tier packet (`xmp.rs:558-627`: own block + opaque app passthrough) + pixel-cid stability. **Swap the regex-over-RDF/XML engine for a real RDF parser.** |
| **Detector/model calls** | **LIFT_WITH_CHANGES** | Lift the optionality pattern (`see_pass` best-effort) + the file-based write-back seam (detectors write files, walker ingests). **Replace hardcoded single `openiris_url` with a `{role → Option<endpoint>}` map.** |
| **HTTP/CRUD/SPARQL surface** | **REWRITE_CLEAN** | `serve.rs:153-171` (16 routes) is mostly queue/render cruft + the old `?soul=`/registry routing. Keep the *store operations*, rewrite the surface around Swagger. |
| **git-lex interface** | **REFERENCE_ONLY** | Reuse git-lex lib primitives (`open_store_read_only`, `add_prefixes`); do not fork. Three net-new git-lex items (below). |

**LEAVE BEHIND explicitly:**
- The **silent allowlist security gate** (`lib.rs:91-110` `facts_into_filtered_quads`) — silent-drop-on-name-mismatch + couples ingest to installed-kit-version. (Keep `resolve_predicate` and `load_enum_values` — those are vocabulary, not security.)
- The **queue lifecycle** welded to model-calling (`worker.rs:439` `drain_once` mode-switch, attempt-burn, backoff).
- **Dead strangler weight** (`copia_expand_url`, `worker.rs:77-91`).
- The **`?soul=`-with-home-fallback routing** (the old Door bug shape).

---

## The three build tasks (Rob's decomposition)

Ordered by **risk**: task 1 has none of the hard problems; each later task adds exactly one hard thing.

### Task 1 — Pan standalone (Mode 1)
The base case. Store + ontology + graph + vector index + CRUD + SPARQL(+vector), own server, Swagger from commit one. **No git-lex, no identity handshake, no mesh.** Ship and test this *completely* on its own before anything else exists. This is where the vector-core lift lands and gets proven in isolation (Pool's own `pool search` CLI already proves the engine runs with zero router/security context — the litmus).
→ spec: [`../pan/`](../pan/)

### Task 2 — git-lex single-soul query (Mode 2 + the git-lex fixes)
git-lex's server queries across a single soul's oxigraphs (canon + Pan), in-process. **Prerequisite inside this task: the urn: graph-name fix** (see below) — you cannot cleanly query across a soul's graphs while graph names carry soul identity. Three net-new git-lex items:
1. A **real W3C SPARQL-results HTTP endpoint** (today's `/api/query` flattens terms and loses IRI/literal/datatype; lift the CLI's `term_to_json` W3C emitter into lib and share it).
2. **Swagger/OpenAPI** (git-lex ships none today).
3. **Pan-store discovery** — promote `read_repo_yml_optional_kits` from the binary's `mod kit` (`kit.rs:224`, currently `pub(crate)`, unreachable from the serve binary) into `git_lex` lib, so the server can detect Pan is installed and attach its store.
→ spec: [`../git-lex/`](../git-lex/)

### Task 3 — Syrinx (Mode 3)
The routing daemon, own binary. Hash-addressed: a request names a `storage_id`, Syrinx routes it to that one soul's Pan/git-lex, relays query results **and** file bytes (so callers need no filesystem access). **Speaks the same interface as git-lex.** This is where the one hard boundary-identity problem lives (validate the `storage_id`, never trust a caller-asserted one, never fall back to a home store). Explicitly **not** a cross-soul federated query engine — that is a separate later project.
→ spec: [`../syrinx/`](../syrinx/)

---

## The urn: graph-name fix (folds into Task 2)

**Bug:** git-lex mints graph names via `iri_join(base, name)` where `base = urn:soul:<sha>`, producing `urn:soul:<sha>:graphs/now`. **Soul identity (a T-Box/instance concern) leaked onto graph-container names.** Instance data (`urn:soul:<sha>:<path>`) is correct and stays; graph *names* must be simple and identity-free (`now`, `sync/<sha>`, `changeset/<sha>`, `history`, `commits`, `meta`).

Why it blocks clean cross-graph query: an agent shouldn't need the genesis SHA to name a graph they're already inside, and the sync-clear logic currently substring-matches the SHA-bearing tails (`git-lex/src/main.rs:1868`) to decide what to wipe. Clean names simplify the query *and* the plumbing.

**Migration is the easy case (verified):** the oxigraph store is gitignored (derived working view); the tracked `.spo` sidecars are pure `predicate|hasValue|object` with **no graph column** — the graph name is assigned entirely at load time, in code. So the fix is: change the code, `git lex sync` to rebuild. **Zero tracked-file changes, fully reversible** (git is source of truth). It *will* break the current Pool (reads old graph names in-place) — expected and accepted, since Pool is being rebuilt.

**One open mechanism** (to resolve inside the git-lex spec, with a proven approach, not hand-waved): the N-Quads loader (`main.rs`, `load_from_reader(RdfFormat::NQuads, …)`, no base IRI) currently rejects a bare relative graph name (empirically: *"No scheme found in an absolute IRI"*). The git-lex spec must land the concrete way bare simple graph names round-trip on disk — this is a loader-configuration decision git-lex owns, not a reason to complicate the name.

---

## Cross-cutting principles (the anti-Pool discipline)

- **Default solo install is the base case.** Mode 1 works with zero complexity; modes 2/3 are strictly additive. Never bake mesh/identity/router concerns into the core.
- **Swagger IS the interface spec.** Self-documenting, live, verifiable against a running server — no prose API doc to drift. This is how "speaks the same" is *enforced* across Pan-standalone / Pan-in-git-lex / Syrinx rather than hoped.
- **One identity concept: `storage_id`** (= repo_id = first_commit_hash = soul_id in git-lex/Syrinx modes; a config default in standalone). Validated at boundaries, never asserted-and-trusted.
- **Pan ships no models.** Detectors are configured endpoints, all optional; Pan degrades cleanly to graph-only.
- **Specs stay separated by tool from day one** (`docs/pan/`, `docs/syrinx/`, `docs/git-lex/`, `docs/stack/`) — the doc structure mirrors the tool structure, no lumping.

---

## Build execution note

Rob has greenlit running the build on **Fable 5 substrate with ultra-code** — this is the profile it fits: a long, well-specified, multi-module build with a clear conformance target (the Swagger spec). The stronger these specs are, the better that hand-off. The **rebuild-with-salvage decision and this salvage boundary are IN the spec** precisely so the build inherits them explicitly and does not re-derive them. Specs finalize on the current substrate; the build hands to Fable 5 with these docs as the contract.

---

## Open decisions (for Rob)

1. **Name confirmation:** Pan (media store) + Syrinx (router). (Confirmed distinct-from-Pool; fine as any.)
2. **Task-2 SPARQL endpoint home:** a new route on the existing viz server, vs. a new `git-lex-serve query` subcommand/binary. (git-lex spec will recommend.)
3. **Detector config shape:** per-detector-type endpoints vs. one Iris-like multi-endpoint. (Pan spec leans per-type.)
4. **`storage_id` cross-mode rebinding:** v1 requirement or documented-future?

---

*Prior-art file:line pointers are verified against `repolex-ai/pool` @ current HEAD via read-only recon. This doc owns ordering + the salvage boundary; per-tool docs own their designs.*
