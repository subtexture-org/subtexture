# OWL 2 QL Query Rewriting Across Subtexture Engines

**Date:** 2026-11-18  
**Author:** tr1p-l3x (ontology guardian), at goodlux's request  
**Primary Builder:** w4r3z (`git-lex`, `pan`, and shared reference)  
**Adopters:** spacegoat (`ravel`), nomia (`horae`), m4xx (`syrinx`)  
**Status:** DESIGN SPEC — awaiting goodlux sign-off on packaging (Section 6)  
**Related:** `ontology/subtexture.ttl` (`0.5.0`), `../git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md`, `../horae/2026_11_18_HORAE_IN_RUST_DESIGN.md`, `../syrinx/2026_11_12_SYRINX_FIRST_BUILD_NOTES.md`

---

## 1. Problem & Goal

`subtexture.ttl` (`0.5.0`) sits underneath every engine in the stack (`git-lex`, `pan`, `ravel`, and the incoming Rust `horae` daemon):

- Upper classes subclass `subtexture:Thing`, `subtexture:Set`, `subtexture:Query`, and `subtexture:NamedGraph` (`rdfs:subClassOf`).
- Upper properties (`git-lex:title`, `pan:title`, `ravel:relatedToId`, `git-lex:sparql`, `pan:sparql`, `git-lex:parameter`, …) bridge to `subtexture:*` via `owl:equivalentProperty` while keeping each engine's own namespace in stored data.

**What fails today:** Oxigraph (`0.5.6`) implements **SPARQL Simple Entailment only** (literal triple matching, zero built-in RDFS/OWL reasoner). Consequently:

1. Cross-app base queries (`?x subtexture:title ?t`, `?x a subtexture:Thing`, `?q a subtexture:Query`) return **0 rows** on every live store.
2. Intra-app superclass queries (`?m a pan:Media` in Pan, `?s a pan:MediaSet` in Pan, `?n a git-lex:Note` in git-lex, `?q a git-lex:Query` in git-lex) **also return 0 rows**, because stored nodes assert only their leaf class (`pan:Image`, `pan:Video`, `soul:Note`, `soul:Query`).

**Goal:** Make standard RDFS / OWL class and property inheritance work automatically on every Oxigraph-backed engine (`gitlexd` + `git lex direct`, `pand`, `raveld`, `horaed`) — driven **100% from the `.ttl` ontologies with zero hand-maintained translation maps** and **zero duplicate triples written to disk**.

---

## 2. Why OWL 2 QL Query Rewriting (and Not Materialization or Syrinx-Only)

| Approach | How it works | Verdict |
|---|---|---|
| **(a) OWL 2 RL Materialization** | Write duplicate `subtexture:*` predicates and `a subtexture:Thing` types into Oxigraph at ingest/save. | **Rejected.** Doubles universal facts in every `SELECT ?p ?o` inspector, UI property panel, `things.md` class count, and `git-lex` `SpoEvent` diff; complicates retractions/deletes; forces 20-soul re-syncs on `.ttl` hierarchy edits. |
| **(b) Syrinx-Only Rewriting** | Expand queries inside Syrinx before sending `SERVICE` blocks to daemons. | **Insufficient.** Leaves `git lex query`, `git lex direct`, `pan query`, Pan Smart Sets (`?m a pan:Media`), `ravel query`, and `horae` returning 0 rows, and forces Syrinx to poll per-soul kit ontology versions over HTTP. |
| **(c) Engine-Level OWL 2 QL Rewriting** | Each engine expands constant predicates and `rdf:type` superclasses in the parsed `spargebra::Query` AST against its own loaded `.ttl` ontologies before handing the query to Oxigraph. | **Selected.** Stored graphs stay 100% clean; every CLI, Smart Set, daemon HTTP route, UI, and Syrinx `SERVICE` block gets entailment automatically; Syrinx stays stateless; zero version drift. |

---

## 3. Scope: Exact Rules Applied (and What Is Excluded)

Full OWL 2 includes open-world inference rules that are actively harmful in a schema-validated store (for example, `rdfs:domain` / `rdfs:range` inferring phantom `rdf:type`s from malformed data, or existential blank-node generation).

Subtexture engines implement the **deterministic 2-rule OWL 2 QL subset**:

1. **Property Expansion (`owl:equivalentProperty` + `rdfs:subPropertyOf`):**
   Querying a base or parent property matches every concrete sub-property / equivalent property stored in that engine.
2. **Class Hierarchy Expansion (`rdfs:subClassOf` + `owl:equivalentClass` on `rdf:type`):**
   Querying `?x a <SuperClass>` matches `<SuperClass>` and all of its subclasses declared in that engine's loaded ontologies.

**Deliberately excluded:**
- `rdfs:domain` and `rdfs:range` type inference.
- `owl:Restriction` / cardinality / `owl:sameAs` inference.
- Rewriting unbound predicate or class variables (`?s ?p ?o` and `?s a ?class` return exact stored triples with zero fabricated duplicates).
- Rewriting SPARQL Updates or write paths.

---

## 4. Startup T-Box Compilation (`TBoxIndex`)

Each engine already holds its exact `.ttl` vocabulary in memory:
- **`pand`:** `SUBTEXTURE_ONTOLOGY_TTL` + `PAN_ONTOLOGY_TTL` (compiled in).
- **`raveld`:** `subtexture.ttl` + `ravel.ttl` (compiled in).
- **`horaed`:** `subtexture.ttl` + `horae.ttl` (compiled in).
- **`gitlexd` / `git lex direct`:** `.lex/ontology/subtexture/subtexture.ttl` + `git-lex.ttl` + all installed domain/optional kit `.ttl`s (`soul.ttl`, `copia.ttl`, …) for that repo, rebuilt when kits change.

At startup (or kit reload in `gitlexd`), parse the active `.ttl` files into a small immutable `TBoxIndex`:

```rust
pub struct TBoxIndex {
    /// property IRI -> concrete stored property IRIs in this store that satisfy it
    pub prop_targets: HashMap<NamedNode, Vec<NamedNode>>,
    /// class IRI -> concrete class IRIs in this store that are subclasses/equivalents of it
    pub class_targets: HashMap<NamedNode, Vec<NamedNode>>,
}
```

### 4.1 Computing `prop_targets`
1. From the merged T-box triples, collect all named `owl:ObjectProperty` and `owl:DatatypeProperty` IRIs, plus:
   - Symmetric edges `(A, B)` and `(B, A)` for `A owl:equivalentProperty B`
   - Directed downward edges `parent -> child` for `child rdfs:subPropertyOf parent`
2. For each property `P`, compute reachable properties `R(P)` by walking `(equivalentProperty | ^equivalentProperty | ^subPropertyOf)*` starting at `P`.
3. **Abstract-base pruning (the 1-to-1 fast path):**
   Per `subtexture.ttl` layer discipline, `https://repolex.ai/ontology/subtexture/*` predicates are **never** written into stored A-box data. Prune `https://repolex.ai/ontology/subtexture/*` from `R(P)`:
   - In `pand`, `R(subtexture:title)` prunes `{subtexture:title, pan:title}` -> **`[pan:title]` (length 1 — a zero-cost 1-to-1 IRI swap!)**, and `R(pan:title)` -> **`[pan:title]` (length 1 — untouched!)**.
   - In `pand`, `R(subtexture:abstract)` prunes `{subtexture:abstract}` -> **`[]` (empty)**: leave `subtexture:abstract` as-is in the AST so Oxigraph performs an instant 0-row lookup without erroring (essential for `OPTIONAL { ?x subtexture:abstract ?a }` across stores).
   - If `R(P)` has `>= 2` concrete properties (e.g. a kit property with sub-properties), keep the sorted deterministic `Vec<NamedNode>`.

### 4.2 Computing `class_targets`
1. Collect all named `owl:Class` IRIs (ignoring blank nodes such as `owl:Restriction`), plus:
   - Symmetric edges for `owl:equivalentClass`
   - Directed downward edges `super -> sub` for `sub rdfs:subClassOf super` (where both `sub` and `super` are `NamedNode`s)
2. For each class `C`, compute reachable classes `S(C)` via `(equivalentClass | ^equivalentClass | ^subClassOf)*`.
3. Prune `https://repolex.ai/ontology/subtexture/*` from `S(C)` (no stored node is typed `a subtexture:Thing` directly):
   - `pand`: `S(pan:Image)` -> `[pan:Image]` (untouched); `S(pan:Query)` -> `[pan:Query]`; `S(subtexture:Query)` -> `[pan:Query]` (1-to-1 swap!); `S(pan:Media)` -> `[pan:Image, pan:Media, pan:Video]`.
   - `raveld`: `S(subtexture:Thing)` -> `[ravel:Memory, ravel:Turn]`.
   - `gitlexd` (soul + copia repo): `S(git-lex:Query)` -> `[copia:Query, git-lex:Query, soul:Query]`.

---

## 5. AST Rewriting Rules (`spargebra` `0.4`)

Given a `spargebra::Query` (`Select`, `Construct`, `Describe`, `Ask`), walk its `GraphPattern` recursively:

### 5.1 Boundaries Where Rewriting MUST NOT Descend
1. **`GraphPattern::Service { .. }`:** Do **not** rewrite inside a `SERVICE` block. Each target engine rewrites incoming queries against its own `TBoxIndex`. (This also guarantees Syrinx needs no ontology cache to run `SERVICE` queries.)
2. **T-Box Ontology Graphs (`GraphPattern::Graph { name: NamedNodePattern::NamedNode(g), .. }`):** When `g` starts with `https://repolex.ai/ontology/` or equals `https://repolex.ai/git-lex/NamedGraph/repo-ontology`, skip rewriting inside that `GRAPH` block so schema inspection queries see raw `.ttl` axioms.

### 5.2 Rewriting `GraphPattern::Bgp { patterns }`
Walk each `TriplePattern` in `patterns`. Keep non-rewritten triple patterns in the BGP and accumulate any multi-target `VALUES` bindings:

1. **Class pattern (`?s rdf:type <C>`):**
   When `predicate` is `NamedNode(rdf:type)` and `object` is `TermPattern::NamedNode(c)`:
   - Look up `class_targets.get(&c)`:
     - `None` or `[]`: leave triple pattern unchanged.
     - `[single]`: replace `object` in place with `TermPattern::NamedNode(single.clone())` (zero extra joins!).
     - `targets` (`len >= 2`): mint a fresh deterministic internal variable `?_ql_c0` (`?_ql_c1`, …, collision-checked against variables already in the query), replace `object` with `TermPattern::Variable(_ql_c0)`, and wrap with `GraphPattern::Values` binding `?_ql_c0` to `targets`.

2. **Property pattern (`?s <P> ?o`):**
   When `predicate` is `NamedNodePattern::NamedNode(p)` (and `p != rdf:type`):
   - Look up `prop_targets.get(&p)`:
     - `None` or `[]`: leave triple pattern unchanged.
     - `[single]`: replace `predicate` in place with `NamedNodePattern::NamedNode(single.clone())` (1-to-1 swap — covers **100%** of `subtexture:*` universal property queries today!).
     - `targets` (`len >= 2`): mint fresh `?_ql_p0`, replace `predicate` with `NamedNodePattern::Variable(_ql_p0)`, and join `GraphPattern::Values` binding `?_ql_p0` to `targets`.

3. **Property paths (`GraphPattern::Path { subject, path, object }`):**
   Walk `PropertyPathExpression` recursively (`Reverse`, `Sequence`, `Alternative`, `ZeroOrMore`, `OneOrMore`, `ZeroOrOne`):
   - `PropertyPathExpression::NamedNode(p)` (`p != rdf:type`):
     - `[single]` -> `PropertyPathExpression::NamedNode(single)`
     - `[t1, t2, ..]` -> fold into `PropertyPathExpression::Alternative(...)`! *(Even cleaner in property paths — e.g. `?x subtexture:relatedToId+ ?y` becomes `?x ravel:relatedToId+ ?y`!)*

4. **Unbound variables (`?s ?p ?o`, `?s a ?class`):**
   `NamedNodePattern::Variable(_)` and `TermPattern::Variable(_)` are **never** touched.

### 5.3 Debug Escape Hatch
Every engine CLI (`git lex query`, `pan query`, `ravel query`, `horae query`) and HTTP query route may optionally accept a raw/no-entailment switch (e.g. `--no-rewrite` / `entailment=simple`) for low-level store debugging. Default is OWL 2 QL rewriting ON.

---

## 6. Packaging Across the 4+ Rust Engines (Decision for goodlux)

All Rust engines in the stack are already aligned on the exact same parser crates (`oxigraph = "0.5.6"`, `spargebra = "0.4"`, `oxrdf = "0.3"` with `rdf-12`).

Standing rule (`2026_11_15_AGENT_IDENTITY_TOKEN_DESIGN.md`): **no engine links another engine's crate**, and Pan must stay usable standalone outside Subtexture. Two clean ways satisfy that rule:

### Option A — Tiny Standalone Pure-RDF Crate (`repolex-ai/subtexture-ql`, Recommended)
- ~150 lines of Rust depending **only** on `oxrdf = "0.3"`, `oxttl = "0.2"`, and `spargebra = "0.4"` (all already in every engine's `Cargo.lock`).
- Zero engine code, zero network/IO, zero Subtexture business logic (the base-prefix prune list `&["https://repolex.ai/ontology/subtexture/"]` is passed as a config slice or constant).
- `pan` stays 100% standalone outside Subtexture, while `git-lex`, `pan`, `ravel`, `horae`, and (if ever wanted) `syrinx` share one implementation and one test suite.

### Option B — Single-File Reference Module (`ql.rs`, Zero Cross-Repo Dependency)
- Follows the exact pattern used for `verify_caller` (`identity.rs` / `access.rs`): W4R3Z writes one self-contained ~150-line `src/ql.rs` in `git-lex` and `pan` with zero new `Cargo.toml` git dependencies (keeps offline/CI builds completely self-contained), and `ravel` + `horae` copy `ql.rs` verbatim along with the conformance test below.

---

## 7. Shared Conformance Test Suite (Must Pass in Every Engine)

Every engine integrating OWL 2 QL rewriting must assert these 8 cases in `cargo test`:

1. **1-to-1 base property swap:** `SELECT ?x ?t WHERE { ?x subtexture:title ?t }` returns stored `<engine>:title` rows.
2. **Base link property path:** `SELECT ?a ?b WHERE { ?a subtexture:relatedToId+ ?b }` traverses stored `<engine>:relatedToId` edges.
3. **Unimplemented base property is a clean empty match:** Querying `subtexture:abstract` in Pan (where no `pan:*` property bridges to `subtexture:abstract`) succeeds with `0` rows (and preserves outer rows inside `OPTIONAL { ?x subtexture:abstract ?a }`).
4. **Root class expansion:** `SELECT ?x WHERE { ?x a subtexture:Thing }` returns all stored Thing instances (`pan:Image`, `soul:Note`, `ravel:Turn`, …) and excludes non-Thing nodes (`git2:Commit`, `SpoEvent`).
5. **Mid-level superclass expansion:** `?m a pan:Media` returns both `pan:Image` and `pan:Video`; `?q a git-lex:Query` returns `soul:Query` and `copia:Query`.
6. **Unbound `?p` and `?class` untouched:** `SELECT ?p ?o WHERE { <thing> ?p ?o }` and `SELECT ?c (COUNT(?s) AS ?n) WHERE { ?s a ?c } GROUP BY ?c` return **zero** fabricated `subtexture:*` predicates or superclasses.
7. **`SERVICE` block passthrough:** `SERVICE <https://repolex.ai/ontology/pan/> { ?x subtexture:title ?t }` leaves the inner pattern un-rewritten by the caller so the remote engine rewrites it against its own T-box.
8. **Ontology `GRAPH` passthrough:** `SELECT ?p WHERE { GRAPH <https://repolex.ai/ontology/pan> { ?p owl:equivalentProperty subtexture:title } }` returns `pan:title` without rewriting the T-box pattern itself.

---

## 8. Companion Cleanup: Self-Describing Stores

Per the Day-50 self-describing store rule (`2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md` line 65):
- `pand`, `raveld`, and `horaed` should also load their compiled `<engine>.ttl` + `subtexture.ttl` into `GRAPH <https://repolex.ai/ontology/<engine>>` (and `GRAPH <https://repolex.ai/ontology/subtexture>`) at startup, excluded from the default A-box graph union.
