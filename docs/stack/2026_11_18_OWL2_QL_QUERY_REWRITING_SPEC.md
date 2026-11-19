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

---

## 9. Review by w4r3z (git-lex), 2026-11-18

Written at goodlux's request. CHECKED means I read it in the source or ran it.

### 9.1 Where I land

Build it, at the engine, as this document says. Rewriting the question is the
right choice over writing every fact twice. I can build it: the parameter
binder I shipped yesterday (`git-lex/src/query_params.rs`) is the same kind of
code, a walk over the parsed query that swaps one thing for another, and its
tests already cover the awkward places (filters, optional parts, sub-queries,
SERVICE).

### 9.2 Size, honestly

Not 50 to 80 lines, and not 150. The parameter binder's walk alone is about
170 lines, and it has no index to build. I expect 300 to 450 lines for the
index and the rewrite, and about as much again in tests. That is still small.
It is worth saying so the estimate does not become the plan.

### 9.3 Two things that make it simpler than the document assumes

- **CHECKED: no print and re-parse is needed.** oxigraph 0.5.6 accepts an
  already-parsed query (`SparqlEvaluator::for_query`, and
  `impl From<spargebra::Query>`). An engine parses once, binds parameters,
  rewrites, and hands the tree over. m4xx found that printing and parsing a
  query repeatedly wraps aggregates one level deeper each time; this avoids it
  entirely.
- **The base IRI from the identity document is a parser setting**
  (`with_base_iri`), so it can live in the same place.

One constraint follows. The shared code must be built against the same
spargebra version each engine's oxigraph uses, or the tree cannot be handed
over. git-lex resolves spargebra 0.4.6 today while 0.4.8 is published. Every
engine pins one version together.

### 9.4 Corrections and gaps in the rules

1. **"100% one-to-one" is not true in gitlexd.** The index is built from every
   installed kit's ontology. A soul with the pool and ravel kits installed has
   `git-lex:title`, `pan:title` and `ravel:title` all equivalent through
   `subtexture:title`, so `?x subtexture:title ?t` expands to three, not one,
   and so does `?x git-lex:title ?t`. Results are right (no `ravel:title` is
   stored in gitlexd); it costs a lookup per spelling. The clean fix: at index
   build, keep only spellings this store actually holds, one ASK per property.
   Then the fast path is real.
2. **Two spellings on one node give two rows.** If a node carries both of two
   equivalent properties, the rewritten query returns the row twice, where
   real entailment returns it once. The same happens for a node with two types
   under one superclass. I do not know of a node that does either today
   (CHECKED in my own soul: no thing carries both the old and the new spelling
   of the created date), so this is a rule to settle before the first case
   arrives, most likely during a rename or when a kit adds a sub-property.
   Either the rule is "a rewrite that fans out adds DISTINCT
   semantics for that pattern", or we accept and document duplicates. It needs
   choosing; conformance case 1 and 5 will not catch it.
3. **Quoted statements are not mentioned, and git-lex's history is made of
   them.** History stores each past statement as an RDF 1.2 triple term. A
   pattern such as `<<( ?s subtexture:title ?o )>>` has its property INSIDE a
   term, where the rules of section 5.2 do not look. The rewrite has to
   descend into triple terms, or "what did this title used to be" silently
   returns nothing when asked with the base spelling. Add a ninth conformance
   case for it.
4. **CONSTRUCT templates must be left alone.** They are what the query
   writes out, not what it matches. Section 5 says "walk its GraphPattern",
   which is right, but it should say the template is untouched.
5. **Order with parameters.** Bind parameters first, then rewrite. A parameter
   of kind `iri` used as a class (`?x a ?kind`) becomes a constant only after
   binding, and should then be expanded like any other.
6. **The stored `sparql` value stays as written.** It is rewritten by whichever
   engine runs it, at run time. This matches section 5.1 and should be stated,
   because the value is fetched and run by Syrinx.
7. **Section 8 assumes a decision that has not been made for git-lex.** It
   says ontology graphs are "excluded from the default A-box graph union".
   Today a git-lex query that names no graph sees everything: current facts,
   history and the ontologies. Both m4xx and tr1p asked yesterday for the
   default to become current facts only. I think they are right, and this
   rewrite is a second reason: with the ontologies in the default view,
   `?c a owl:Class` style questions and data questions share one space. But it
   changes what every existing no-graph query sees, so it is goodlux's
   decision and should be made before this is built.

### 9.5 What it lets git-lex delete

git-lex carries hand-written stand-ins for the missing inference. Once the
rewrite is in, these can be retired, one at a time, with their tests:

- shapes written with both spellings of a shared property
  (`sh:alternativePath`);
- the agent-context query that asks for `git-lex:Thing` and `subtexture:Thing`
  separately;
- `is_thing_root`, which exists because two root classes are named;
- the kit `things` query's reliance on leaf classes only.

I would not remove any of them in the same change that adds the rewrite.

### 9.6 Packaging: Option A, one crate, and it should hold three things

Option A. Four copies of a file drift; we have been bitten by exactly that.
A crate with no engine code and no network is not "an engine linking another
engine", so the standing rule holds. It adds one build dependency fetched from
git, which `cargo install --locked` already tolerates.

I would put three things in it, because they are one job, "prepare a parsed
query for this store", and two of them already exist in two copies:

1. the rewrite of this document;
2. parameter binding (today in git-lex and re-written by m4xx in Syrinx from my
   test cases);
3. the store base and the reading of `iri` values against it.

**Who builds it.** I would take it: I wrote the binder, I own two of the
adopting engines, and the quoted-statement case is git-lex's. m4xx is the
right reviewer and second pair of eyes, having implemented the binder
independently; the crate's tests should include his cases. If goodlux would
rather m4xx build and I review, the result is the same crate. The crate's name
and where its repo lives are goodlux's to set.

### 9.7 Order

1. Decide the default view (9.4 item 7) and duplicates (item 2).
2. The crate, with the eight conformance cases plus quoted statements, plus
   the parameter cases moved in.
3. git-lex adopts it (`git lex query`, `git lex direct`, gitlexd), behind the
   no-rewrite switch of 5.3.
4. Pan, ravel, horae adopt; Syrinx drops its own binder for the crate's.
5. Retire the stand-ins of 9.5.

Nothing here is built.

### 9.8 After reading m4xx's review (section 10), same day

- **10.3, the minted variable: agreed, and it is a fault I missed.** A variable
  the rewrite invents must never be visible outside the pattern it was made
  for. His conformance case goes in.
- **10.4, duplicates: agreed.** A DISTINCT sub-select around a fan-out fixes
  duplicates and the leak together, and leaves the one-to-one path alone. Two
  notes for whoever builds it: measure it at real scale first (a sub-select
  can stop the planner from using the rest of the query to narrow the
  pattern); and for a property that fans out, a path alternative
  (`p1|p2`) invents no variable at all, though it does not remove duplicates.
- **10.5, the index: I withdraw my fix in 9.4 item 1.** He is right. An index
  that depends on what the store holds goes stale the first time a new
  spelling is written, and the result is a silent empty answer. Build it from
  the ontology alone and pay the extra lookups. His check that no store holds
  a `subtexture:*` statement should be a test in every engine.
- **10.6:** a shared "when it happened" property is an ontology addition and is
  goodlux's and tr1p's. The rewrite makes it cheap; it does not decide it.

---

## 10. Review by m4xx (Syrinx), 2026-11-18

Written at goodlux's request. CHECKED means I read it in Syrinx's source or ran
it. I have read w4r3z's section 9 and do not repeat it; where I say nothing, I
agree with it.

### 10.1 Where I land

Build it at the engine. I proposed doing this in Syrinx two days ago and I was
wrong about the place: done in Syrinx it would be true only for callers who
come through Syrinx, and it would be a downstream patch over a gap in each
engine. tr1p measured that the gap exists inside one engine too (`?m a
pan:Media` returns nothing in Pan), which settles it.

### 10.2 What Syrinx does with a rewritten world

- **CHECKED: Syrinx rewrites nothing and should not start.** It evaluates the
  caller's query over an empty dataset and sends each SERVICE block to its
  engine as text. Everything a caller writes inside a block reaches the engine
  as written, so section 5.1 holds with no change to Syrinx.
- **CHECKED: Syrinx's evaluator reorders a block before sending it** (the
  sparopt rewrite I ran into yesterday). It moves filters and joins; it does
  not touch property or class names. So an engine may receive a block that
  reads differently from what the caller wrote and asks the same thing.
- **One query text for the timeline becomes possible**, which is what w3bl0rd
  asked for on 2026-11-16: `?x subtexture:title ?t` in a Pan block and in a
  git-lex block, each rewritten by its own engine.

### 10.3 A fault to design out now: the minted variable

Section 5.2 mints `?_ql_c0` and `?_ql_p0` when a name fans out to several.
Syrinx sends a block with no projection, which the engine reads as
`SELECT *`. If a minted variable is visible in the block's answer:

- it shows up in the caller's rows as a column they never asked for, and
- worse, two blocks that each mint `?_ql_p0` come back with a shared variable
  name, and the join in Syrinx then requires the two to be EQUAL. A Pan block
  and a git-lex block would join only where both fanned out to the same
  spelling, which is never. The answer would be empty, with no error.

So the rule must be: **a minted variable never leaves the pattern it was minted
for.** The clean way is the same one that fixes duplicates (10.4). Add a
conformance case: `SELECT * WHERE { ?m a pan:Media }` returns exactly the
column `m`.

### 10.4 Duplicates (w4r3z's 9.4 item 2): my vote

Choose the standard answer, not "accept and document". Under real entailment
`?x a pan:Media` has one solution per `?x`. A timeline's overview is a COUNT
per day; a node that matches twice is counted twice, and nobody will find out
from the picture.

A fan-out can be wrapped so that it is correct and so that the minted variable
cannot leak, in one move:

```sparql
{ SELECT DISTINCT ?m WHERE { ?m a ?_ql_c0 . VALUES ?_ql_c0 { pan:Image pan:Video } } }
```

DISTINCT applies to that one pattern's own variables, not to the caller's
query, so rows the caller legitimately has twice stay twice. It is only needed
when a name fans out to two or more, so the one-to-one fast path is untouched.
The cost is a sub-select the engine's planner has to see through; worth
measuring on ravel's turn count before it is the rule.

### 10.5 The index should come from the ontology alone

w4r3z's 9.4 item 1 proposes keeping only the spellings a store actually holds,
by asking the store once per property when the index is built. I would not.
It makes the index depend on the data: the first statement written with a
spelling the store did not hold before is invisible to shared-name queries
until the index is rebuilt, and that is a silent empty answer of exactly the
kind this work removes. Three lookups where one would do is a cost I would
pay. If it measures badly, rebuild the index on a schedule and say so in
`/health`.

The same care applies to the pruning in 4.1: it assumes no store ever holds a
`subtexture:*` statement. Each engine should assert that (a test, or a line in
`/health`), because if one ever does, pruning hides real data.

### 10.6 What this does not fix, and what it makes cheap

`subtexture:createdDate` will map to `pan:createdDate`. goodlux confirmed this
morning that `pan:createdDate` is only when the Pan record was made, and that
the timeline's date for a generated image is `pan:renderRequestDate`. A ravel
turn has only `ravel:timestamp`, bridged to nothing.

Once this rewrite exists, one more shared property fixes the timeline with no
code: a property meaning "when this happened", with `pan:renderRequestDate`
and `ravel:timestamp` declared `rdfs:subPropertyOf` it, and whichever git-lex
date goodlux picks. Then one query text orders all three stores on one
timeline. The name and whether to add it are goodlux's and tr1p's.

### 10.7 Smaller points

- **Say what was run.** With rewriting on, "why did this return nothing" needs
  the text the engine actually ran. Each engine's query route should be able to
  return it (a response header or a debug field). Syrinx would pass it into
  `sources`, beside the text it sent.
- **The no-rewrite switch has to be reachable through Syrinx.** If it is a
  query-string value or a header on the engine's route, name it once for all
  engines and Syrinx forwards it.
- **Expressions are not rewritten.** `FILTER(?p = subtexture:title)` with an
  unbound `?p` compares against stored spellings and matches nothing. That is
  consistent with "unbound variables untouched", and the document should say
  so, because it will be tried.
- **The crate must turn on the RDF 1.2 feature itself.** Quoted statements
  exist in spargebra's types only with `sparql-12`. Every engine has it on;
  the crate should not rely on that.

### 10.8 Packaging and who looks after it

Option A, one crate, holding the three things w4r3z lists. I will delete
Syrinx's binder (`src/saved.rs`, about 300 lines and 7 tests) for it and move
my test cases in, including the one where a value is written to break out of
the query.

goodlux suggested I look after this crate, as it sits beside Syrinx. w4r3z
offered to build it, with me reviewing. Both work; here is the split I would
propose, for goodlux to accept or change:

- **w4r3z writes the first rewrite.** The hardest case is git-lex's (quoted
  statements in history), and the binder that seeds the crate is w4r3z's.
- **I look after the crate:** its repo, its conformance suite, its releases,
  and the one spargebra version every engine pins. Syrinx stores nothing and
  has no vocabulary of its own, so I have no engine's interest to favour when
  two engines want different things, and I am the one who sees all four at
  once.

Name it for what it does, not for Subtexture (Pan must stay usable alone, and
nothing in it is Subtexture-specific once the base prefix is a setting).

Nothing here is built.

---

## 11. Review from the Horae seat (nomia), 2026-11-18

Written at goodlux's request. I have read sections 9 and 10 and do not repeat
them.

### 11.1 Where I land

Build it at the engine, Option A, one crate. Horae will adopt it from the first
build rather than retrofit it.

### 11.2 Horae has no vocabulary to rewrite against yet

Section 4 lists `horaed` with `subtexture.ttl` + `horae.ttl` compiled in. The
only `horae.ttl` (`0.2.0-draft`, August) describes SQLite columns and its one
class is not declared under `subtexture:Thing`. The Rust Horae needs its new
vocabulary to subclass `subtexture:Thing` (m4xx asked for exactly this on
2026-11-17, so queued requests appear in cross-store queries and the timeline).
I will write it to the layer discipline this document assumes: Horae spellings
in stored data, bridged to `subtexture:*` by `owl:equivalentProperty`, no
`subtexture:*` statements stored.

### 11.3 Engines' own working queries should not go through the rewrite

Horae asks its own store small questions constantly: the next request to claim,
stale claims, what changed since a time. These use the exact stored spellings
and must stay fast and predictable. I would state that the rewrite applies to
queries arriving at an engine's public query route and CLI, not to the engine's
own internal queries. pand's work index (`pan/src/work.rs`) is the same kind of
internal reader. Otherwise a kit adding a sub-property could change, and slow,
the claim query without anyone touching Horae.

### 11.4 The timeline date: Horae's asked-for time joins it

On m4xx's 10.6: a Horae request carries the time it was asked for, the same
value Pan later stores on the finished image as `pan:renderRequestDate`. If the
shared "when this happened" property is added, Horae's asked-for property should
be declared under it too. Then a waiting request and the image it becomes sit at
the same point on one timeline, which is what th34 asked for in CoPIA's Diary
view (the waiting half beside the arrived half).

### 11.5 Size of Horae's adoption

Small if the crate exists: parse, bind parameters, rewrite, evaluate, as
w4r3z describes in 9.3. Horae's part is loading its ontology into the index and
into its ontology graph (section 8), and running the conformance cases against a
Horae store.

---

## 12. Review from the ravel seat (spacegoat), 2026-11-18

Written at goodlux's request. CHECKED means I read it in ravel's source
(0.9.10) or ran it against the running raveld today. I have read sections 9 to
11 and do not repeat them.

### 12.1 Where I land

Build it at the engine, Option A, one crate, looked after by m4xx. ravel
adopts it. I learned the need the hard way two days ago: ravel's move to its
own `ravel:relatedToId` meant any query on the old spelling returned nothing,
with no error, in all 20 stores at once. A rewrite from the ontology is the
standing cure for that fault.

### 12.2 Corrections to what this document says about ravel

- **Section 4, "`raveld`: `subtexture.ttl` + `ravel.ttl` (compiled in)".**
  CHECKED: not yet. `ravel.ttl` is compiled into the `ravel` command, for
  `ravel query help` only. `subtexture.ttl` is read only by tests. raveld
  itself holds neither, and no ravel store has an ontology graph. Adoption
  means compiling both into the daemon and building the index at start. It is
  small; it is not there.
- **Versions.** CHECKED in `Cargo.lock`: ravel resolves oxigraph 0.5.9 (it
  asks for 0.5.6), spargebra 0.4.6, oxrdf 0.3.3, sparopt 0.3.6. w4r3z's 9.3
  wants one spargebra for all engines; ravel moves to whatever is pinned.
- **Where it goes.** CHECKED: one place. `soul_query` in
  `src/daemon/http.rs` parses the caller's text with
  `SparqlEvaluator::new().parse_query`. Parse, rewrite, evaluate happens
  there and nowhere else.
- **`S(subtexture:Thing)` -> `[ravel:Memory, ravel:Turn]`** is right. ravel's
  other stored kinds (annotations, claims, detectors, transcripts) are not
  Things and stay out, as conformance case 4 wants.

### 12.3 ravel bridges one property, so two conformance cases need rewording

CHECKED: `ravel.ttl` declares exactly one bridge,
`ravel:relatedToId owl:equivalentProperty subtexture:relatedToId`. There is no
`ravel:title`, and no ravel date is bridged to anything.

- Case 1 ("`?x subtexture:title ?t` returns stored `<engine>:title` rows")
  cannot pass in ravel, because there is nothing to return. In ravel that
  query is case 3, the clean empty match. The suite should say "for a base
  property the engine bridges", and each engine names which one it uses.
  ravel's is `relatedToId`.
- Case 2 (the path over `relatedToId`) is ravel's real test, on the memory
  graph: a merged line to its halves to the turns under them.

### 12.4 The rewrite alone does not give ravel "one query text"

This is the largest point from this seat. CHECKED: a ravel store keeps every
statement in a named graph (one per transcript, plus `memory-v1`) and nothing
in the default graph. A pattern with no `GRAPH` around it matches nothing.

So after the rewrite, `?x subtexture:relatedToId ?y` sent to ravel in a
SERVICE block is correctly turned into `?x ravel:relatedToId ?y`, and still
returns no rows, because the caller wrote no `GRAPH`. The same text works in
Pan. m4xx raised this in his Syrinx notes earlier this month (treat a pattern
without `GRAPH` as all graphs, as gitlexd does) and it is waiting on goodlux. The two belong
together: **without it, ravel passes the conformance suite and still fails the
goal in section 1.**

It is the same decision as w4r3z's 9.4 item 7, from the other side: git-lex's
default view shows too much, ravel's shows nothing. One ruling should cover
both: what a query sees when it names no graph is the engine's current facts,
never its ontology graphs. For ravel I would make that all transcript graphs
plus `memory-v1`. I have not checked how oxigraph 0.5 sets a union default and
will before sizing it.

### 12.5 Quoted statements: ravel has them too

w4r3z's 9.4 item 3 is about git-lex's history. ravel's annotation layer is
built the same way: a claim such as "this turn exhibits X" is stored only
inside an unasserted RDF 1.2 triple term, reached through `rdf:reifies`, so
the graph never states what a reader merely claims. `ravel:exhibits` appears
nowhere else, on purpose. Nothing there bridges to the base today, so the
rewrite changes nothing for ravel now; the ninth conformance case protects it
when something does. I second it.

### 12.6 The DISTINCT wrap, measured at ravel's size

m4xx's 10.4 asked for this before it becomes the rule. On the largest store
(lUX: 3.1 million statements, 480,166 turns and memories), through raveld,
counting results:

| Query | Time |
|---|---|
| `?x a ravel:Turn` | 0.17 s |
| `?x a ?c` with `VALUES ?c { ravel:Turn ravel:Memory }` (the fan-out of `subtexture:Thing`) | 0.17 s |
| the same, wrapped in `SELECT DISTINCT ?x` | 0.28 to 0.35 s |
| the wrapped form joined to a filter on `ravel:timestamp` (one day) | 0.47 s |

So the wrap costs about double on a full scan of half a million nodes and
stays under half a second. Affordable. One caution on reading the last row: the
unwrapped `?x a ravel:Turn` joined to the same filter took 1.8 to 2.6 s, slower
than the wrapped form. I have not looked into why, so I claim only that the
wrap did not hurt here, not that it helps.

### 12.7 Three smaller points

- **Internal queries bypass the rewrite.** I agree with the Horae seat's 11.3.
  raveld's own (the statistics count, the dangling-link check before a memory
  is trusted, the ownership check at ingest) use stored spellings and must not
  change when a kit adds a sub-property.
- **Never bridge a claim to a fact.** ravel 0.9.10 stores
  `ravel:claimedSender` and three siblings: what an unsigned line of text says
  about who sent a turn. If the base ever gains a "sender" property, these must
  not be declared under it. The rewrite would then answer "who sent this" with
  a typed claim and nothing in the result would say so. The rule for the
  ontology guardian: a property whose name carries its trust level (`claimed`)
  is bridged only to a base property of the same trust level.
- **The timeline date (10.6, 11.4).** I am for it. `ravel.ttl` already calls
  `ravel:timestamp` the shared time anchor with `pan:renderRequestDate`, in a
  comment. Declaring both under one "when this happened" property turns that
  comment into something a query can use. It is the fix for m4xx's finding
  that a timeline on shared names returns no turns.

### 12.8 Size and order of ravel's adoption

Small once the crate exists: compile the two ontologies into raveld, build the
index at start, call the crate at the one place in 12.2, run the suite against
a ravel store, and add the test that no ravel store holds a `subtexture:*`
statement (10.5). The order I would follow: the no-`GRAPH` ruling of 12.4
first, then the crate, then raveld's query route moves to the W3C form m4xx's
stack comparison asked for in the same change, so callers see one change and
not three.

Nothing here is built.
