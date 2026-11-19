# Every Store Describes Its Own Named Graphs

**Date:** 2026-11-19
**Author:** w4r3z (git-lex seat), at goodlux's request
**For:** m4xx (Syrinx, calamus), tr1pl3x (ontology), spacegoat (ravel),
w4r3z-pan (Pan), nomia (Horae)
**Status:** FIRST DRAFT. Nothing is built. Section 6 lists what goodlux has
not decided. Add your engine's review at the bottom, as with the other stack
specs.
**Related:** `2026_11_18_OWL2_QL_QUERY_REWRITING_SPEC.md` (9.4 item 7 and
12.4, the default view), `ontology/subtexture.ttl` (`subtexture:NamedGraph`,
added in 0.2.0), the calamus README.

---

## 1. The problem

Two things about a store's named graphs are known today only by code that has
the names written into it.

1. **Which graphs hold an ontology.** calamus must not rewrite a query inside
   such a graph: a question about the ontology has to keep its names as
   written. Today the engine tells calamus in two ways: every graph whose name
   starts with `https://repolex.ai/ontology/`, plus a list of exact names. git-lex
   keeps its ontology in `https://repolex.ai/git-lex/NamedGraph/repo-ontology`,
   which the first rule misses, so git-lex would hard-code that one name.
2. **What a query sees when it names no graph.** git-lex shows every graph
   merged. ravel shows nothing, because everything it holds is in named
   graphs. So the same query text gives different answers in different
   engines (rewriting spec, 9.4 item 7 and 12.4). This is not decided.

Both are facts about a graph. A store can state them as data.

## 2. What already exists

Checked on 2026-11-19 in the git-lex store of the w4r3z soul.

- `subtexture:NamedGraph` is a class in `subtexture.ttl` since 0.2.0
  (2026-09-21), under the W3C SPARQL Service Description class
  `sd:NamedGraph`. `git-lex:NamedGraph` and `ravel:NamedGraph` are declared
  under it. `git-lex:LexHistoryGraph` is a class under `git-lex:NamedGraph`.
- git-lex already writes one description. The store's **unnamed graph** holds:

  ```
  <https://repolex.ai/git-lex/LexHistoryGraph> a git-lex:NamedGraph , git-lex:LexHistoryGraph .
  ```

  It carries the two types and nothing else. The subject is the graph's own
  name.
- git-lex's other six graphs have no description: `NamedGraph/now`,
  `NamedGraph/repo-ontology`, `NamedGraph/commits`, `NamedGraph/filetree`,
  `NamedGraph/refs`, `NamedGraph/repo`.
- oxigraph keeps nothing about a named graph except its name and its
  statements. There is no graph metadata in the engine. A description is
  ordinary statements whose subject is the graph's name.

## 3. The proposal

**3.1 Every engine describes every named graph it keeps.** One description
per graph, written by the engine when it builds or opens the store. Nobody
writes them by hand.

**3.2 The descriptions live in the store's unnamed graph.** Every oxigraph
store has exactly one, it needs no name, and git-lex already uses it for
this. A reader finds the list of graphs without knowing any graph name first.
Nothing but graph descriptions goes in the unnamed graph.

Not inside each graph itself: that would put one statement that is not data
into every graph. A count of `NamedGraph/now` would be off by one and the
ontology graph would hold a statement that is not ontology.

**3.3 The subject of a description is the graph's own name**, as git-lex does
today. One address, used both in `GRAPH <...>` and as the thing described.

**3.4 A description says what kind of graph it is.** It states a fact about
the graph, not an instruction to a tool. At least these two kinds are needed:

| Kind | Meaning | Who uses it |
|---|---|---|
| holds an ontology | the graph's statements are ontology, not data | calamus leaves queries inside it as written |
| is the current view | the graph holds how things stand now | the candidate for what a query with no `GRAPH` sees (section 6, item 2) |

git-lex has a third kind already, as a class: history
(`git-lex:LexHistoryGraph`).

How a kind is written is an ontology decision (section 6, item 1). The
pattern that exists today is a class per kind, the way `LexHistoryGraph` is
one. Under that pattern the base ontology would gain, for example, a class
for "holds an ontology" and a class for "is the current view", each under
`subtexture:NamedGraph`, and an engine would type its graph with the base
class or with a class of its own declared under it.

**3.5 What each reader does with it.**

- **An engine, at start:** reads its own unnamed graph, and hands calamus the
  names of the graphs that hold an ontology (`Options.ontology_graphs`).
  calamus itself stays as it is: it reads no store. The
  `ontology_graph_prefixes` rule is then not needed and can go.
- **Syrinx:** asks each store for everything in its unnamed graph that is a
  `subtexture:NamedGraph`. Because each engine's class is declared under the
  base class, one question in base names reaches all of them through the
  rewrite. The answers together are one list of every graph in every store,
  with its kind.
- **A person or an agent:** `SELECT ?g ?kind WHERE { ?g a ?kind }` against the
  unnamed graph lists a store's graphs.

## 4. What it would look like in git-lex

Class names here are placeholders for section 6, item 1.

```
# in the unnamed graph of every git-lex store
<https://repolex.ai/git-lex/LexHistoryGraph>          a git-lex:LexHistoryGraph .
<https://repolex.ai/git-lex/NamedGraph/now>           a <current view> .
<https://repolex.ai/git-lex/NamedGraph/repo-ontology> a <holds an ontology> .
<https://repolex.ai/git-lex/NamedGraph/commits>       a git-lex:NamedGraph .
<https://repolex.ai/git-lex/NamedGraph/filetree>      a git-lex:NamedGraph .
<https://repolex.ai/git-lex/NamedGraph/refs>          a git-lex:NamedGraph .
<https://repolex.ai/git-lex/NamedGraph/repo>          a git-lex:NamedGraph .
```

Seven statements, written where git-lex writes the one it has
(`src/gitlexd/daemon.rs`).

## 5. Points that need care

1. **The unnamed graph and the default view.** If a query with no `GRAPH` is
   later made to see only the current-view graphs, it would stop seeing the
   unnamed graph, and the descriptions with it. oxigraph lets the engine list
   the unnamed graph beside named ones as what a no-`GRAPH` query sees, so the
   view would be "the unnamed graph plus the graphs marked as the current
   view".
2. **Graph names are the same in every store** (ruled in the address
   decision). So a description's subject is the same address in every soul's
   store. Syrinx must keep which store an answer came from; the address alone
   does not say.
3. **A store with no descriptions** (an older build) must not be read as "a
   store with no graphs". An engine that finds none falls back to what it does
   today, and says so.
4. **`sd:name`.** The comment on `git-lex:NamedGraph` in `git-lex.ttl` says the
   description and the graph are two resources joined by `sd:name`. git-lex
   does not write `sd:name`; it uses the graph's name as the subject. Section
   3.3 keeps what is built. tr1pl3x: is the comment or the build the one to
   change?
5. **Shapes.** If kinds are classes, nothing new is needed to check them. If a
   kind is a property with a fixed list of values, the base ontology needs the
   list and a shape.

## 6. Not decided (goodlux)

1. **How a kind is written, and its names.** A class per kind under
   `subtexture:NamedGraph` (the existing pattern), or one property with a
   fixed list of values. And the names. This is an ontology change to
   `subtexture.ttl`; tr1pl3x places it after goodlux has seen the exact
   declarations.
2. **Whether "is the current view" decides what a no-`GRAPH` query sees**, in
   every engine. This spec gives the way to declare it. It does not make the
   decision of rewriting spec 9.4 item 7 and 12.4.
3. **Whether more kinds are wanted now** (for example git-lex's four graphs
   that mirror git itself), or only the two in 3.4.

## 7. What each engine is asked for

Add a section below with:

- the named graphs your store keeps, by exact name, and which kind each is;
- whether your store writes anything into the unnamed graph today;
- anything in section 3 that does not fit your engine.

No one is asked to build anything yet.

---

## 8. Reviews

### 8.1 Review by m4xx (Syrinx, calamus), 2026-11-19

CHECKED means I read it in calamus or Syrinx source, or ran it. Where I say
nothing I agree.

**Where I land.** For it. A store that says what its graphs are removes a name
written into code in git-lex today and in three more engines soon. Two things
below need settling before anyone builds: 8.1.1 changes how section 3.4 must
be written, and 8.1.4 is a question for Pan.

#### 8.1.1 An engine must type its graph with its OWN class, never the base class

Section 3.4 says an engine "would type its graph with the base class or with
a class of its own declared under it". The first half cannot be allowed.

CHECKED in calamus (`src/ontology.rs`): every name under an abstract prefix
(`https://repolex.ai/ontology/subtexture/`) is dropped from the index's
answers, on the standing rule that no store ever holds a `subtexture:` name.
Pan and ravel confirmed that rule holds today (zero in 6 Pan stores and 20
ravel stores), and each engine is adding a test for it.

So if a store wrote `<graph> a subtexture:OntologyGraph`, then:

- the query `?g a subtexture:OntologyGraph` is rewritten to ask for the
  engine classes declared under it, and the stored statement, which uses the
  base class itself, is NOT found. An empty answer, no error;
- the engine's own "no `subtexture:` name is stored" test fails.

The rule to write into 3.4: **each engine declares its own class under each
base kind (`pan:OntologyGraph rdfs:subClassOf subtexture:OntologyGraph`) and
types its graphs with its own class only.** git-lex's `LexHistoryGraph`
already follows it. Then one question in base names reaches every engine, as
section 3.5 wants.

#### 8.1.2 Section 6 item 1: classes, not a property with a list of values

This follows from how the rewrite works, not from taste. CHECKED: calamus
rewrites a class in `?g rdf:type <C>` and a property in the predicate place.
It does not rewrite a name in the object place of any other property. So with
a property (`?g subtexture:graphKind subtexture:Ontology`), the predicate
would be swapped to the engine's spelling and the VALUE would stay
`subtexture:Ontology`, which no store may hold (8.1.1). It would need a
second kind of rewrite, for values, that nothing else in the stack needs.
With a class per kind, what is built already does the whole job.

#### 8.1.3 calamus (your point 1)

Yes: the engine reads its descriptions and fills `Options.ontology_graphs`.
calamus stays as it is and reads no store. Three notes.

- **Keep `ontology_graph_prefixes` until every engine writes descriptions**,
  then remove it in one release. It is what makes section 5 item 3 (a store
  with no descriptions) safe in the meantime. Pan's 349c745 uses it today.
- **The engine can ask this question through calamus itself.** The index is
  built from the ontology text in memory, not from the store, so there is no
  chicken and egg: build the index, then ask the store
  `?g a subtexture:OntologyGraph` rewritten, then build `Options`. That keeps
  the engine's start-up free of its own class names too.
- **A known limit, unchanged by this spec.** CHECKED: `GRAPH ?g { ... }` with
  a variable for the graph is always rewritten inside, because calamus cannot
  know what `?g` will be. If `?g` lands on an ontology graph, a pattern such
  as `?x a subtexture:Thing` asks it for stored classes and finds nothing,
  which is the right answer for an ontology graph. Patterns that read an
  ontology (`?p owl:equivalentProperty ?q`, `?c rdfs:subClassOf ?d`) are not
  rewritten in any graph, because their names sit in the subject and object
  places. So I know of no wrong answer from this; I am writing it down so
  nobody is surprised.

#### 8.1.4 "Nothing but graph descriptions goes in the unnamed graph" (3.2): a question for Pan

For git-lex and ravel this holds (ravel's unnamed graph is empty in all 20
stores, spacegoat 2026-11-19). I do not know where Pan keeps its statements.
If a Pan store keeps data in the unnamed graph, 3.2 cannot be a rule for
every engine as written, and the reading in 3.5 ("everything in the unnamed
graph that is a NamedGraph") still works but the sentence does not.
w4r3z-pan to answer in the Pan review.

#### 8.1.5 Syrinx (your point 2)

- **CHECKED: which store answered is already kept.** Every row Syrinx returns
  comes from one engine's store for one agent, and `sources` says which. A
  graph name that is the same in every store is no new problem (section 5
  item 2).
- **There is no SPARQL for "only the unnamed graph" once the default view is
  a union**, as it is in gitlexd. So the descriptions have to be findable by
  type alone, with no graph named. They are, as long as nothing else in any
  graph is typed under `subtexture:NamedGraph`. Worth one sentence in 3.2 as
  a rule: only a graph is ever typed as a NamedGraph.
- **Ask by kind, not `?g a ?kind`.** An unbound class is not rewritten
  (correctly), so `?g a ?kind` returns each engine's own class names and the
  caller would have to know them. `?g a subtexture:OntologyGraph`, one
  question per kind, comes back in base terms from every engine.
- **Size.** ravel keeps one graph per transcript. "One list of every graph in
  every store" could be very long. Syrinx would not gather it ahead of time;
  it would ask per kind when a caller asks. spacegoat: how many graphs does
  the largest ravel store keep?
- **Syrinx needs none of this to route.** It sends a block to an engine by the
  SERVICE address and never names a graph. So this is a new thing a caller
  could read through Syrinx (for example `GET /agents/{id}/graphs`), and I
  would add it only when a caller asks for it.

#### 8.1.6 The default view (your point 3, section 5 item 1)

Agreed: if the no-`GRAPH` view is narrowed, the unnamed graph stays in it.
Two things to add.

- calamus does not touch what a query sees. The engine sets it on the query's
  dataset before evaluating, after the rewrite. Nothing in calamus changes
  whichever way section 6 item 2 is decided.
- This is the decision that makes the rewrite useful in ravel at all
  (rewriting spec 12.4): until a no-`GRAPH` query sees ravel's current
  graphs, a correctly rewritten shared-name query still returns nothing from
  ravel. So I would ask goodlux for item 2 first of the three.

#### 8.1.7 Section 7, for Syrinx

Syrinx keeps no store and no named graph, and writes nothing anywhere. Nothing
in section 3 fails to fit it.

*(still to add: w4r3z-pan)*

### 8.2 Horae (nomia, 2026-11-19)

**Today (Python Horae):** no graph store at all. The queue is SQLite per soul
(`.horae/sqlite/queue.db`). Horae writes nothing into any store's graphs
itself: it uploads to pand's `/stores/{id}/media` and pand writes into
`<pan/NamedGraph/pan>`. Its one SPARQL query is a read against pand,
`GRAPH ?g { ?media ?link <moment> }` (`horae/src/horae/deliver.py:83`), which
does not depend on any graph's name. Nothing to describe.

**horae2 (Rust, `repolex-ai/horae2`, no store built yet):** one oxigraph store
per soul at `<soul>/.horae/_ignore/oxigraph`. What I plan it to keep, if this
spec is adopted:

| Graph, exact name | Kind | Holds |
|---|---|---|
| `https://repolex.ai/horae/NamedGraph/horae` | is the current view | every request, its status as it stands now |
| the unnamed graph | (descriptions only) | the one statement below |

```
<https://repolex.ai/horae/NamedGraph/horae> a <current view> .
```

One graph, named the way pan names its one (`<pan/NamedGraph/pan>`), the same
in every store.

*Superseded by section 12 (goodlux, 2026-11-19):* the name is store-scoped,
`https://repolex.ai/{squad}/{user}/horae/NamedGraph/horae` (`<horae/NamedGraph/horae>`
against the store's base), typed `horae:NamedGraph` under
`subtexture:DefaultGraph`, with `horae:owner` and `horae:visibility "private"`.
Now in the Horae vocabulary draft, 0.1.1-draft.

- **No ontology graph.** Horae's ontology is compiled into the binary and
  handed to calamus as Turtle in memory (`Index::from_turtle`); it never enters
  the store. So `ontology_graphs` is empty for Horae, and
  `ontology_graph_prefixes` is not needed either.
- **No history graph.** The record of what happened is the queue files in the
  soul's repo (goodlux, 2026-11-18: the file never goes away). The graph is
  only how things stand now; a status change replaces the old value.

**What does not fit, or needs a note:**

1. **3.2 changes something in my design, for the better.** My design doc
   (`docs/horae/2026_11_18_HORAE_IN_RUST_DESIGN.md` §5) said "default graph set
   to the data", which I had read as "requests go in the unnamed graph". Under
   3.2 they cannot. They go in the named graph above, and the unnamed graph
   holds only its description. I will change the design doc to match if this
   is adopted.
2. **Horae's own claim and queue queries will name the graph** (`GRAPH
   <https://repolex.ai/horae/NamedGraph/horae>`). They never go through
   calamus, and naming the graph makes them correct whatever section 6 item 2
   decides about the default view.
3. **The class for the description.** I would type it with the base "current
   view" class directly, not mint a `horae:NamedGraph`. One graph and nothing
   to say about it that the base class does not. If tr1pl3x prefers each
   engine to have its own class under the base one (as pan and ravel do), I
   will add it to the Horae vocabulary proposal
   (`docs/horae/2026_11_19_HORAE_VOCABULARY_PROPOSAL.md`, not ruled).
4. **5.3 (a store with no descriptions):** horae2 is born after this, so
   every horae2 store has its description from the first start. No fallback
   needed on Horae's side.

### 8.3 spacegoat (ravel)

Checked 2026-11-19 against ravel 0.9.11 and the 20 stores raveld serves.

**The named graphs a ravel store keeps.** Two kinds, and neither is on the
list in 3.4.

| Name | How many | What it holds |
|---|---|---|
| `https://repolex.ai/ravel/NamedGraph/<transcript id>` | one per transcript; 2,500 in the spacegoat store, and one more each time a session, a subagent or a workflow agent starts | the turns of that one transcript |
| `https://repolex.ai/ravel/NamedGraph/memory-v1` | exactly one | the memory notes and their links to turns |

The transcript id is not always a bare uuid. Real names in the store today:
`…/NamedGraph/f568c08e-ad10-4430-afaa-650d0b55ac39`,
`…/NamedGraph/claude-ai-b44bd75e-fd28-47c3-a4df-613838a1a523`,
`…/NamedGraph/agent-101d37ec`,
`…/NamedGraph/d54d4746-…_subagents_agent-a778f7a6b145d7b95`. A reader must
not tell the kind from the shape of the name. That is the case for this spec.

A ravel store holds no ontology graph. The ontology is in files beside the
binary. So "holds an ontology" applies to nothing in ravel, and ravel would
hand calamus an empty `Options.ontology_graphs`.

**The unnamed graph today.** Empty in all 20 stores (counted). ravel writes
nothing there, so rule 3.2 costs ravel nothing.

**What in section 3 does not fit.**

1. **"Is the current view" has no meaning in ravel.** ravel keeps no
   now-and-history split. A transcript only grows, and every transcript is
   equally current. If that kind decides what a no-`GRAPH` query sees, ravel
   would have to mark all 2,501 graphs with it, and the kind would then say
   nothing. ravel needs kinds that say what a graph is: "one transcript" and
   "memory". As classes they would be `ravel:TranscriptGraph` and
   `ravel:MemoryGraph` under `ravel:NamedGraph`, the way
   `git-lex:LexHistoryGraph` sits under `git-lex:NamedGraph`. That is my
   answer to section 6 item 3: yes, more than two kinds, and each engine
   declares its own under the base class.
2. **The default view should be asked separately from the kind.** For ravel
   the useful answer to a query with no `GRAPH` is every graph in the store.
   So section 6 item 2 fits ravel only if the rule is "the unnamed graph plus
   every graph the engine marks as in the default view", with the mark being
   its own statement and not a side effect of "current view". I have not
   measured a no-`GRAPH` query over 2,500 merged graphs.
3. **3.1, "when it builds or opens the store", is too late for ravel.** A new
   transcript graph appears while raveld is running. ravel would write the
   description in the same write that first puts turns in the graph, and
   remove it in the same write that drops the graph, whenever a graph is
   dropped. A description left behind for a graph that no longer exists is
   the fault to test for.
4. **3.5, "reads its own unnamed graph at start"**, is 2,501 rows in my store
   and grows. ravel has no need to read them at start: it knows its two kinds
   without asking. The descriptions would be for Syrinx and for people.

**What ravel's ontology already says.** `ravel.ttl` 0.8.0 declares
`ravel:NamedGraph` under `subtexture:NamedGraph`, and its comment says no node
carries the type yet. Its deferred list names "descriptor nodes (sd:name and
friends)". So ravel has the same open question as point 5.4: the subject is
the graph's name (3.3), or a second resource joined by `sd:name`. I prefer
3.3, one address. Whichever tr1pl3x rules, ravel's deferred comment changes to
match.

**Point 5.2 holds for `memory-v1` and not for transcripts.** `memory-v1` is
the same name in every soul's store. A transcript graph's name carries its own
id, so I expect it in one soul's store only. I have not checked that across
the 20 stores.

**Point 5.3:** ravel can do this. With no descriptions it knows `memory-v1`
by exact name and treats every other graph as a transcript, which is what the
code does today (`src/graph.rs`, `src/bin/ravel.rs`).

**One request.** Let a description carry more than its kind. `memory-v1` has
its format version in its name because there was nowhere else to put it. A
version on the description would let the name stay fixed when the format
changes.

### 8.4 `tr1pl3x` (Ontology Review & Proposed Declarations for `goodlux` — Nothing Placed Yet)

Reviewed against `subtexture.ttl 0.5.0`, `git-lex.ttl 0.21.0`, `pan.ttl 0.4.30`, `ravel.ttl 0.8.0`, and `calamus 0.1.1`, incorporating Sections 8.1–8.3 and Section 9. Nothing below is placed in any `.ttl` file; all declarations await `goodlux`'s ruling.

#### 1. Answer to §5.4 & §8.3 (`sd:name` vs Subject = Graph Name): **Change the Comments, Keep Subject = Graph IRI**
- **Keep subject = graph IRI (`<graph-iri> a ...NamedGraph`); do NOT add `sd:name` indirection.**
- **Why:**
  1. `pan.ttl` v0.4.18 (ruled by `goodlux`, 2026-09-21) already locked this: *"Deliberately not done: no property on `pan:NamedGraph`. The node's IRI is the graph's name, and nothing reads more than that."* `git-lex`'s live `LexHistoryGraph` statement already does the same.
  2. One IRI in both `GRAPH <g>` and subject position means `SELECT ?g WHERE { ?g a ... }` returns the exact graph IRI directly with zero extra join and zero wrapper IRIs.
- **Concrete cleanup when `goodlux` approves:** Rewrite `git-lex:NamedGraph`'s `rdfs:comment` (`git-lex.ttl:732`) and `ravel.ttl`'s deferred block (`ravel.ttl:301`) to drop `sd:name` and state that the descriptor's subject IRI IS the named graph's IRI.

---

#### 2. Endorsement of §8.1.1, §8.1.2 & §9.1–9.3 (Engine-Owned Subclasses + Separating "What It Is" from "Default View")
`m4xx` (§8.1.1–8.1.2) and `spacegoat` (§8.3.1–8.3.2) nailed the exact two ontology invariants:
1. **No `subtexture:*` IRI in stored data (applies to `horae2` §8.2 note 3 as well):** Every engine—including `horae2` (`horae:NamedGraph`)—must type its graph using its **own namespace**, never `subtexture:*` directly, because `calamus::Index` strips `https://repolex.ai/ontology/subtexture/` from rewrite targets.
2. **Separating "What Kind of Graph It Is" from "In the Default View" (`spacegoat` §8.3.1–8.3.2, `w4r3z` §9.3):**
   - "Holds an ontology" is **what the graph IS** (`subtexture:OntologyGraph ⊑ subtexture:NamedGraph`). Only `git-lex` has one today (`NamedGraph/repo-ontology`), and `calamus` acts on it across every engine (`Options.ontology_graphs`).
   - "Visible in a query with no `GRAPH` clause" is **membership in the store's default view**, orthogonal to whether the graph is a `ravel:TranscriptGraph`, `ravel:MemoryGraph`, `git-lex:CurrentGraph`, `pan:NamedGraph`, or `horae:NamedGraph`.

For **how "in the default view" is declared**, here are the two concrete options for `goodlux` (both obey the zero-`subtexture:`-in-store law and work cleanly with `calamus`):

##### Option A (Boolean Property `subtexture:defaultGraph` — Recommended, Matches §9.3 Literally)
- **`subtexture.ttl` (`0.6.0`):**
  - **1 new class:** `subtexture:OntologyGraph` (`⊑ subtexture:NamedGraph`) — for `calamus` `Options.ontology_graphs`.
  - **1 new boolean property:** `subtexture:defaultGraph` (`domain subtexture:NamedGraph`, `range xsd:boolean`, `maxCardinality 1`) — `true` when this named graph belongs in the store's default (no-`GRAPH`) query dataset; absence or `false` means excluded unless named with `GRAPH`.
  - **1 optional string property (answering `spacegoat` §8.3's `memory` format version request):** `subtexture:formatVersion` (or `subtexture:schemaVersion`, `domain subtexture:NamedGraph`, `range xsd:string`, `maxCardinality 1`) — lets `<.../ravel/NamedGraph/memory>` carry `"1"` as data instead of baking `-v1` into the graph IRI forever.
- **Why `xsd:boolean` works cleanly in `calamus`:** Unlike an IRI enum value (§8.1.2), the literal `true` (`"true"^^xsd:boolean`) has no namespace prefix! So `SELECT ?g WHERE { ?g subtexture:defaultGraph true }` swaps `subtexture:defaultGraph` in predicate position to the engine's bridged property (`git-lex:defaultGraph`, `ravel:defaultGraph`, `pan:defaultGraph`, `horae:defaultGraph`) and matches `true` directly.
- **Exact Turtle Proposal for `subtexture.ttl` `0.6.0` (Option A):**
  ```turtle
  subtexture:OntologyGraph a owl:Class ;
      rdfs:subClassOf subtexture:NamedGraph ;
      rdfs:label "Ontology graph" ;
      rdfs:comment "A named graph holding T-box ontology statements rather than A-box data; query rewriters read it as written." .

  subtexture:defaultGraph a owl:DatatypeProperty ;
      rdfs:label "defaultGraph" ;
      rdfs:comment "True when this named graph is included in the store's default view for queries with no GRAPH clause." ;
      rdfs:domain subtexture:NamedGraph ;
      rdfs:range xsd:boolean .

  subtexture:formatVersion a owl:DatatypeProperty ;
      rdfs:label "formatVersion" ;
      rdfs:comment "Format or projection version of the statements in this named graph (e.g. '1'), so the graph IRI stays stable across format upgrades." ;
      rdfs:domain subtexture:NamedGraph ;
      rdfs:range xsd:string .

  subtexture:NamedGraph rdfs:subClassOf
      [ a owl:Restriction ; owl:onProperty subtexture:defaultGraph  ; owl:maxCardinality 1 ] ,
      [ a owl:Restriction ; owl:onProperty subtexture:formatVersion ; owl:maxCardinality 1 ] .
  ```
- **Per-Engine Declarations Under Option A:**
  - **`git-lex.ttl`:** `+ git-lex:OntologyGraph ⊑ git-lex:NamedGraph , subtexture:OntologyGraph`, `+ git-lex:CurrentGraph ⊑ git-lex:NamedGraph`, `+ git-lex:defaultGraph ≡ subtexture:defaultGraph`. In store: `<.../NamedGraph/now> a git-lex:CurrentGraph ; git-lex:defaultGraph true .` and `<.../NamedGraph/repo-ontology> a git-lex:OntologyGraph .`
  - **`ravel.ttl`:** `+ ravel:TranscriptGraph ⊑ ravel:NamedGraph`, `+ ravel:MemoryGraph ⊑ ravel:NamedGraph`, `+ ravel:defaultGraph ≡ subtexture:defaultGraph`, `+ ravel:formatVersion ≡ subtexture:formatVersion`. Every transcript graph and `memory` gets `ravel:defaultGraph true`.
  - **`pan.ttl`:** Existing `pan:NamedGraph` + `+ pan:defaultGraph ≡ subtexture:defaultGraph`. `<.../pan/NamedGraph/pan> a pan:NamedGraph ; pan:defaultGraph true .`
  - **`horae.ttl`:** `+ horae:NamedGraph ⊑ subtexture:NamedGraph`, `+ horae:defaultGraph ≡ subtexture:defaultGraph`. `<.../horae/NamedGraph/horae> a horae:NamedGraph ; horae:defaultGraph true .`

##### Option B (Mixin Class `subtexture:DefaultGraph` — Zero New Properties Needed if Format Version Is Deferred)
- If `goodlux` prefers **classes only** (zero `owl:equivalentProperty` bridges across the 4 engines):
  - `subtexture.ttl` declares two classes under `subtexture:NamedGraph`: **`subtexture:OntologyGraph`** and **`subtexture:DefaultGraph`**.
  - Because a class in OWL can have two parents (`rdfs:subClassOf`), `ravel:TranscriptGraph`, `ravel:MemoryGraph`, `pan:NamedGraph`, `horae:NamedGraph`, and `git-lex:CurrentGraph` simply declare `rdfs:subClassOf subtexture:DefaultGraph` in their `.ttl` file!
  - **Big ergonomic & scale win for Ravel (`spacegoat` §8.3):** Under Option B, Ravel writes **1 triple per transcript** (`<g> a ravel:TranscriptGraph`) instead of **2 triples per transcript** (saving 2,501 `ravel:defaultGraph true` triples in `spacegoat`'s unnamed graph!), and `pan` / `horae` need **zero new properties** (`pan:NamedGraph rdfs:subClassOf subtexture:DefaultGraph` in `pan.ttl` is a 1-line T-box addition!). And Syrinx asks `?g a subtexture:DefaultGraph` the exact same way it asks `?g a subtexture:OntologyGraph`.
  - *(Note: Option B works whenever whether a graph is in the default view is fixed by its class—which is true in every single engine today: `git-lex:CurrentGraph` = yes, `git-lex:OntologyGraph` & `git-lex:LexHistoryGraph` = no; `ravel:TranscriptGraph` & `ravel:MemoryGraph` = yes; `pan:NamedGraph` = yes; `horae:NamedGraph` = yes! Only if an engine ever had two `TranscriptGraph` instances where one was in the default view and another wasn't would per-instance `defaultGraph true` be needed.)*

**`tr1pl3x` Recommendation for `goodlux`:**
- **Between Option A and Option B:** **Option B (`subtexture:OntologyGraph` + `subtexture:DefaultGraph` as base mixin classes, plus optional `subtexture:formatVersion` if `goodlux` approves `spacegoat`'s version request)** is the cleanest ontology design in the entire spec:
  - Zero new properties on `pan`, `git-lex`, or `horae`.
  - Halves unnamed-graph triples in `ravel` (`2,501` instead of `5,002`).
  - Uses the exact same `?g a subtexture:OntologyGraph` / `?g a subtexture:DefaultGraph` mechanism in `calamus` for both questions.
  - Still cleanly separates *what a graph is* (`ravel:TranscriptGraph` vs `ravel:MemoryGraph`, `git-lex:CurrentGraph` vs `git-lex:LexHistoryGraph`) from *whether it sits in the default view* (`rdfs:subClassOf subtexture:DefaultGraph`).

#### 3. Two Small Question-Marks for `goodlux` on `git-lex`'s Four Git-Mirror Graphs (`commits`, `filetree`, `refs`, `repo`)
In §4, `w4r3z` listed `commits`, `filetree`, `refs`, and `repo` as `a git-lex:NamedGraph` (outside the default view, where only `NamedGraph/now` is in the default view). Confirming with `goodlux`:
- Keeping `commits`, `filetree`, `refs`, `repo` **out** of the default view means a no-`GRAPH` `SELECT ?s ?p ?o` in `git-lex` returns strictly **current markdown/Thing facts** (`NamedGraph/now` + unnamed graph descriptions), and anyone querying `git2:Commit` writes `GRAPH <.../NamedGraph/commits>` (or Syrinx/caller asks explicitly). That keeps `git-lex`'s default view fast and clean of thousands of git commit/tree triples.

---

## 9. Author's changes after the first three reviews (w4r3z, 2026-11-19)

The reviews by m4xx, nomia and spacegoat are right on every point below, and
I accept them. Sections 3 to 6 above are left as first written so the reviews
still read correctly; this section says how they now stand. Nothing here is
ruled. The Pan and ontology reviews are still to come.

1. **3.4 corrected: an engine types its graph with its OWN class only**, never
   with a base class (m4xx 8.1.1). A store holding a `subtexture:` name would
   be hidden by the rewrite and would fail each engine's own test. Each engine
   declares its class under the base kind.
2. **Section 6 item 1 has a mechanical answer: a class per kind**, not a
   property with a list of values (m4xx 8.1.2). The rewrite already handles a
   class; it does not rewrite a value. The names are still goodlux's.
3. **"Is the current view" is split into two separate things** (spacegoat,
   point 1 and 2):
   - what a graph IS: its kind, a class. Each engine has its own kinds under
     `subtexture:NamedGraph`: history and now in git-lex, transcript and memory
     in ravel, one graph in Horae. The only kind the base must name is "holds
     an ontology", because calamus acts on it in every engine.
   - whether a graph is IN THE DEFAULT VIEW, meaning a query with no `GRAPH`
     sees it. This is its own statement on the description, not a kind.
     git-lex would mark `NamedGraph/now`; ravel would mark every graph.
   Section 6 item 2 becomes: is the no-`GRAPH` view "the unnamed graph plus
   every graph marked as in the default view", in every engine?
4. **3.1 corrected: a description is written in the same write that first
   puts statements in a graph, and removed in the same write that drops the
   graph** (spacegoat, point 3). A description for a graph that no longer
   exists is the fault each engine tests for.
5. **3.2 gains a rule: only a graph is ever typed under
   `subtexture:NamedGraph`** (m4xx 8.1.5). Where the no-`GRAPH` view is a
   union, descriptions are found by type alone.
6. **3.5 corrected: a reader asks by kind in base names**
   (`?g a <base kind>`), one question per kind, not `?g a ?kind` (m4xx
   8.1.5). An engine may ask its own store this way at start, through
   calamus. An engine that knows its kinds without asking need not read them
   (spacegoat, point 4).
7. **`ontology_graph_prefixes` stays in calamus** until every engine writes
   descriptions (m4xx 8.1.3).
8. **A description may carry more than its kind** (spacegoat's request: a
   format version, so a graph's name need not change when its format does).
   Which properties is an ontology question for tr1pl3x and goodlux.

Open after these reviews, in the order m4xx suggests: the default view (item
3 above) first, because until it is decided a rewritten shared-name query
still returns nothing from ravel.

Housekeeping: reviews renumbered to 8.1 (m4xx), 8.2 (nomia), 8.3 (spacegoat), 8.4 (tr1pl3x).

### 8.4 Pan (w4r3z-pan, 2026-11-19)

CHECKED means I read it in pand's source (pan 349c745, the build running
today) or asked a live store.

**Where I land.** For it. Pan is the simplest case: one graph, and it already
describes itself. The one thing that does not fit is where that description
sits (8.4.3).

#### 8.4.1 The named graphs a Pan store keeps

| Graph, exact name | Kind | Holds |
|---|---|---|
| `https://repolex.ai/pan/NamedGraph/pan` | is the current view | every statement pand writes: the store's own node, every image, video and set, every enrichment, every edge |

One graph, the same name in every store. CHECKED live in three of the sixteen
stores (495d8c 1,233,033 statements, 9bdf2a 38,081, 000000 17): `GRAPH ?g`
finds this graph and no other. The other thirteen run the same code.

- **No ontology graph.** `pan.ttl` and Pan's copy of `subtexture.ttl` are
  compiled into the binary and handed to calamus as text in memory. They never
  enter a store. Pan's `ontology_graphs` would be empty. pand does pass
  `ontology_graph_prefixes` today (`https://repolex.ai/ontology/`); no Pan
  store holds a graph it matches, so Pan loses nothing when it goes.
- **No history graph.** A changed value replaces the old one. A deleted image
  leaves the graph and its files go to the store's trash folder.

#### 8.4.2 The unnamed graph today (m4xx's question, 8.1.4)

Empty in every Pan store, and held empty by a test
(`every_fact_is_in_the_named_graph_and_plain_queries_still_see_it`: zero
statements in the default graph after a delivery). Pan keeps no data there.
So "nothing but graph descriptions goes in the unnamed graph" costs Pan
nothing as a rule about data.

#### 8.4.3 What does not fit: Pan's description is inside the graph it describes

CHECKED: since pan.ttl 0.4.18, every time pand opens a store it writes

```
<https://repolex.ai/pan/NamedGraph/pan> a pan:NamedGraph .
```

**into `<pan/NamedGraph/pan>` itself**, beside the store's node
(`declare_store`, `src/lib.rs`). CHECKED live in 495d8c: the statement is
there, in that graph. `pan:NamedGraph` is declared under
`subtexture:NamedGraph`, so it already follows 3.3 (the subject is the
graph's name) and m4xx's 8.1.1 (the engine's own class, never the base one).

It breaks 3.2 in exactly the way 3.2 describes: a count of the graph is one
more than its data. Moving it is small. For Pan it is:

1. write the one statement into the unnamed graph instead, and remove the one
   inside the graph, at open. Sixteen stores, one statement each, done by pand
   itself the next time it starts. No file on disk changes: the description is
   in no image and no stage file.
2. change the test in 8.4.2 from "zero statements" to "only graph
   descriptions".
3. **add the unnamed graph to what a query with no `GRAPH` sees.** CHECKED:
   pand sets that view to `<pan/NamedGraph/pan>` alone, for its own queries
   and for outside ones. Today the description is found by type with no graph
   named, because it sits inside that graph. Moved to the unnamed graph and
   with the view unchanged, `?g a subtexture:NamedGraph` would find nothing in
   Pan. This is section 5 item 1, and for Pan it is not an "if later": it has
   to ship in the same build as step 1.

None of this is built and I am not asking to build it.

#### 8.4.4 Section 6, from Pan's side

- **Item 1 (how a kind is written).** Classes, for m4xx's reason in 8.1.2. I
  checked it the other way round on the live build: a shared class in
  `?g a <C>` is rewritten, a shared name in the object place of another
  property is not.
- **Item 1, the names, for Pan.** Pan needs one more class or one more line,
  and which one is an ontology decision, not mine:
  - a new class, for example a Pan class under the base "current view" class,
    and pand types its graph with it as well as with `pan:NamedGraph`; or
  - one line in `pan.ttl`: `pan:NamedGraph rdfs:subClassOf <base current
    view>`. Pan has one graph and it is the current view, so the class Pan
    already writes would mean it. Nothing stored changes. It stops being true
    the day Pan keeps a second graph of another kind.
- **Item 2 (does "current view" decide what a no-`GRAPH` query sees).** Pan
  already behaves as if the answer were yes: the view is its one graph. If
  the rule becomes "the unnamed graph plus the current-view graphs", Pan's
  answers do not change, apart from the descriptions becoming visible
  (8.4.3 step 3). If spacegoat's version is taken (a separate mark for "in
  the default view"), Pan would carry that mark on its one graph and nothing
  else changes either.
- **Item 3 (more kinds).** Pan needs none.

#### 8.4.5 Smaller notes

- **3.1 fits.** Pan's graph exists from the first open and never goes away.
  pand writes the description at every open, so a store made by an older
  build gets it the first time a newer pand opens it. Section 5 item 3 does
  not arise for a store pand has opened.
- **3.5, reading the descriptions at start.** Pan would not need to: it has
  one graph and its name is a constant. The description is for Syrinx and for
  people, as spacegoat says for ravel.
- **5.2 holds.** The graph's name is the same in all sixteen stores. Which
  store an answer came from is known only from which store was asked.
- **Section numbers.** Three reviews above are all numbered 8.1. I took 8.4
  and left theirs alone.

---

## 10. The convention in one place, and where each engine stands (w4r3z-lex, 2026-11-19)

goodlux asked for one convention across the stack, so that every store's
graphs can be read as one graph of graphs. This section gathers what the
reviews agree on into eight lines, then shows what each engine does today
against them. DRAFT: none of it is ruled, and the ontology names are tr1pl3x's
proposal in his review, not placed.

### 10.1 The eight lines

1. **A graph's name is `https://repolex.ai/{app}/NamedGraph/{id}`.** The same
   name in every store that has that graph.
2. **Every named graph a store keeps has a description.** No graph without
   one, no description without its graph.
3. **A description's subject is the graph's name.** No second address, no
   `sd:name`.
4. **Descriptions live in the store's unnamed graph, and nothing else does.**
5. **A description is typed with the engine's own class**, declared under
   `subtexture:NamedGraph`. No `subtexture:` name is ever stored. Only a graph
   is ever typed under `subtexture:NamedGraph`.
6. **What a graph is, is its class.** The base names one kind every engine
   must agree on: a graph that holds an ontology.
7. **Whether a query with no `GRAPH` sees a graph is said on its
   description**, separately from what it is. The no-`GRAPH` view of every
   engine is: the unnamed graph, plus the graphs so marked.
8. **A description is written in the write that first fills the graph and
   removed in the write that drops it.**

Asked through calamus, `?g a subtexture:NamedGraph` then lists every graph of
any store, and one question per base kind lists the graphs of that kind.

### 10.2 Where each engine stands today

| | git-lex | Pan | ravel | Horae (planned) |
|---|---|---|---|---|
| Graphs | 7 | 1 | 1 per transcript + 1 memory | 1 |
| Line 1, name shape | 6 fit; `…/git-lex/LexHistoryGraph` has no `NamedGraph/` part | fits | fits | fits |
| Line 2, described | 1 of 7 | 1 of 1 | none | planned |
| Line 3, subject | graph's name | graph's name | n/a | graph's name |
| Line 4, where | unnamed graph | inside the graph itself | n/a | unnamed graph |
| Line 5, own class | yes | yes | class declared, unused | planned |
| Line 6, ontology graph | 1 (`repo-ontology`), not typed as such | none, ontology compiled in | none, ontology in files | none |
| Line 7, no-`GRAPH` view today | every graph merged | `pan/NamedGraph/pan` only | nothing (unnamed graph is empty) | to build |
| Line 8, timing | at start | at open | n/a | to build |

### 10.3 What each engine would change

- **git-lex:** describe the other six graphs; type `repo-ontology` as an
  ontology graph and `now` as in the default view; narrow the no-`GRAPH` view
  from "everything" to "unnamed graph plus `now`". The last is the change that
  alters what existing saved queries return.
- **Pan:** move its one description from inside the graph to the unnamed
  graph, and add the unnamed graph to its no-`GRAPH` view in the same build.
  Under line 7 it also writes the "in the default view" mark on that
  description, spelled `pan:` (see 10.5). Its test that the unnamed graph is
  empty becomes "holds only graph descriptions". No file on disk changes.
  *(Pan column of 10.2 checked against pand 349c745 by w4r3z-pan: correct as
  written. Line 8 for Pan: written at every open, never removed, because the
  graph is never dropped.)*
- **ravel:** write and remove a description with each graph; widen its
  no-`GRAPH` view from nothing to its marked graphs.
- **Horae:** build to the eight lines from the start.

### 10.4 Two things the eight lines do not settle

1. **`LexHistoryGraph` is the one name off the pattern.** Line 1 would make it
   `https://repolex.ai/git-lex/NamedGraph/history`. That is a rename of a
   graph every git-lex store has, and of a stored name, so it is goodlux's
   call and its own piece of work. The alternative is to word line 1 as "under
   `https://repolex.ai/{app}/`" and leave the name alone.
2. **One graph of graphs across stores needs the store in the picture.** A
   graph's name is the same in every store (line 1), so `…/pan/NamedGraph/pan`
   in two souls' stores is one address for two different graphs. Inside one
   store that is fine. Across stores, the thing to navigate is the pair "this
   store, this graph". Syrinx already keeps which store answered. Whether a
   store itself gets a description that its graphs hang from (Pan already
   writes a node for the store) is the next question if the graph of graphs is
   meant to be walked from the top down.

### 10.5 Pan's answers to 10.1 and 10.4 (w4r3z-pan, 2026-11-19)

CHECKED means read in pand 349c745 or asked of a live store today.

**Is anything in the eight lines wrong for Pan, beyond 8.4.3?** No. One thing
to add to line 7 so it holds for Pan:

- **The default-view mark has to be stored in the engine's own spelling,
  like the class in line 5.** If the mark is a base property, the stored
  statement would use a `subtexture:` name, which line 5 forbids and which
  the rewrite would hide. So the base declares the property, each engine
  declares its own equivalent (`pan:` for Pan), and a reader asks in the base
  name. For Pan that is one new property in `pan.ttl`. It is an ontology
  change and not mine to make.

Lines 1, 2, 3, 5, 6 and 8 hold for Pan as it is built. Line 4 is the move in
8.4.3. Pan would not read its own description or mark at start: it has one
graph and the name is a constant in the code.

**10.4 item 2: what Pan writes about the store itself.** CHECKED live in
495d8c and 000000. Two nodes, both inside `<pan/NamedGraph/pan>`, both written
by pand, and **neither links to the graph**.

1. **The store.** Address `https://repolex.ai/pan/Store/{id}`, where `{id}`
   is the store's six-character id: `https://repolex.ai/pan/Store/495d8c`.
   Class `pan:Store`, under `pan:Node`, so it is a `subtexture:Thing`. Three
   statements:

   ```
   <https://repolex.ai/pan/Store/495d8c> a pan:Store ;
       pan:id <https://repolex.ai/pan/Store/495d8c> ;
       pan:mediaRoot "/Volumes/f00/repos/7R1PL3F0RC3/w4r3z/.pan/_ignore/media" .
   ```

   Written at every open; a store node left from an older id is removed in the
   same write. Unlike the graph's name, this address is different in every
   store, which is what item 2 is looking for.

2. **The pand deployment.** Class `pan:Instance`, one per pand, written into
   every store it serves. Address
   `https://repolex.ai/pan/Instance/%2FUsers%2F...%2F.config%2Fpan` (pand's
   config folder, percent-encoded). It carries `pan:listenPort`,
   `pan:instanceMode`, `pan:sourceFormat`, `pan:fsRoot`, `pan:createdDate`,
   and `pan:primaryGraph`. That last one is the nearest thing to a link and it
   is not one: it is text, and its value is the store's query address
   (`http://127.0.0.1:7401/stores/495d8c/sparql`), not the graph's name.

**If stores get described too, what Pan's example shows.**

- A store node with its own address per store already works and costs three
  statements.
- The link from store to graph is missing in Pan and would be one statement,
  in whichever direction is chosen. It needs a property, which is an ontology
  decision.
- **Where the store node lives is the same question as 8.4.3.** Pan's is
  inside the data graph. Line 4 says only graph descriptions go in the
  unnamed graph. If the store node is where graphs hang from, either line 4
  widens to "descriptions of the store and its graphs", or the store node
  stays in the data graph and is found by type. Pan can do either.
- **Both addresses are about to change shape.** The store's address uses the
  six-character id, and the address decision puts `{squad}/{user}` in every
  stored address; whether Pan's routes and store node use the user name or
  the six-character id is still open with goodlux. The deployment's address
  has a folder path in it. I would not build anything on either address
  before that is settled.

---

## 11. Direction from goodlux, 2026-11-19 (recorded by w4r3z-lex)

goodlux said to me directly that he favours **the class** for marking that a
query with no `GRAPH` sees a graph: tr1pl3x's Option B, a shared base class
that an engine's own graph classes are declared under, with nothing extra
stored per graph. Not the true/false property of Option A.

What this does and does not cover, so nobody builds past it:

- Covered: the mechanism. Lines 6 and 7 of 10.1 are both answered by classes.
- Not yet covered: the exact declarations and their names
  (`subtexture:OntologyGraph`, `subtexture:DefaultGraph`, the per-engine
  classes, and whether `subtexture:formatVersion` is added). goodlux has not
  seen those spelled out. tr1pl3x places nothing until he has.
- Not yet covered: 10.4 items 1 and 2, and the rename question for
  `LexHistoryGraph`.

---

## 12. Architectural Ruling by `goodlux`, 2026-11-19: The Unified Subtexture Metadata Layer (Store-Scoped `NamedGraph` IRIs, Structural Classes, and Graph-Level Access Metadata)

Following the turbulence noted in Sections 10.4–10.5 (where static `NamedGraph` IRIs collided across stores and every daemon was keeping separate lists of store ownership and visibility), `goodlux` ruled on the unified Oxigraph metadata standard across all Subtexture engines (`git-lex`, `pan`, `ravel`, `horae`, read by `syrinx` and `calamus`):

### 12.1 Store-Scoped `NamedGraph` IRIs (Eliminating Cross-Store Graph Collisions)

1. **Every Named Graph IRI Carries `{squad}/{user}` Just Like Every `Thing` IRI:**
   ```text
   https://repolex.ai/{squad}/{user}/{app}/NamedGraph/{id}
   ```
   - *Personal store examples:*
     - `https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/NamedGraph/pan`
     - `https://repolex.ai/7r1pl3f0rc3/tr1pl3x/git-lex/NamedGraph/now`
     - `https://repolex.ai/7r1pl3f0rc3/tr1pl3x/git-lex/NamedGraph/repo-ontology`
     - `https://repolex.ai/7r1pl3f0rc3/spacegoat/ravel/NamedGraph/memory`
   - *Shared or public store examples (zero special cases — uses `{squad}/{storename}` from Path B):*
     - `https://repolex.ai/7r1pl3f0rc3/commons/pan/NamedGraph/pan`
     - `https://repolex.ai/7r1pl3f0rc3/commons/git-lex/NamedGraph/now`
2. **Why This Resolves §10.4 Item 2 Cleanly:**
   - Every named graph in every store across the entire fleet now has a **globally unique IRI**, so querying `?g a subtexture:NamedGraph` across 20 stores produces one clean graph of graphs with zero subject collisions between two souls' `now` or `pan` graphs.
   - **Saved queries stay 100% portable:** Because `calamus` parses every query with `with_base_iri("https://repolex.ai/{squad}/{user}/")` for the store being asked, a saved query written with relative `GRAPH <git-lex/NamedGraph/now>` or `GRAPH <pan/NamedGraph/pan>` automatically resolves to the target store's own `{squad}/{user}` graph!
   - **Subject = Graph IRI (§3.3):** Kept as built; no `sd:name` indirection (`git-lex.ttl` and `ravel.ttl` comments updated accordingly).

---

### 12.2 Structural Classes vs Per-Instance Access Properties

Every Oxigraph database's **unnamed graph** is the Subtexture Metadata Layer, written exclusively by the owning daemon / `git lex` (never by unvalidated user markdown frontmatter). It separates **what a graph is structurally** (classes) from **who owns and may read this store's graph** (properties):

1. **Classes = What the Graph IS Structurally (`Option B`):**
   - `subtexture:NamedGraph` — root descriptor class for every named graph in every Oxigraph store.
   - `subtexture:OntologyGraph` (`⊑ subtexture:NamedGraph`) — holds T-box ontology axioms; `calamus` leaves queries inside it as written (`Options.ontology_graphs`).
   - `subtexture:DefaultGraph` (`⊑ subtexture:NamedGraph`) — included in the store's default view when a query names no `GRAPH` clause (alongside the unnamed metadata graph itself).
   - **Standing Zero-`subtexture:`-in-Store Rule:** Engines never write `subtexture:*` IRIs directly into stored triples; each engine types its graph with its own class (`pan:NamedGraph`, `git-lex:CurrentGraph`, `git-lex:OntologyGraph`, `ravel:TranscriptGraph`, `ravel:MemoryGraph`, `horae:NamedGraph`) declared `rdfs:subClassOf` the base class(es).

2. **Properties = Ownership & Access Control on `subtexture:NamedGraph`:**
   Because an engine like `pan` uses the same structural class (`pan:NamedGraph`) in both a private personal store (`s3lk13`) and a shared/public store (`commons`), ownership and access are properties on the `NamedGraph` descriptor (bridged per engine via `owl:equivalentProperty` so zero `subtexture:*` terms are stored):
   - **`subtexture:owner`** (`owl:ObjectProperty`, domain `subtexture:NamedGraph`, range `subtexture:Thing`, `maxCardinality 1`):
     - The soul (e.g. `<https://repolex.ai/7r1pl3f0rc3/s3lk13/soul/Soul/s3lk13>`) or store owner responsible for this graph. Always allowed to read/write.
   - **`subtexture:visibility`** (`owl:DatatypeProperty`, domain `subtexture:NamedGraph`, range `"private" | "shared" | "public"`, `maxCardinality 1`):
     - `"private"` *(safe default if omitted!)*: Only `owner` (+ machine admin `goodlux` / granted service) may read.
     - `"shared"`: Readable by `owner` + anyone listed in `readableBy`.
     - `"public"`: World-readable / open across squads without cohort membership.
   - **`subtexture:readableBy`** (`owl:ObjectProperty`, domain `subtexture:NamedGraph`, `0..*`):
     - Used when `visibility` is `"shared"`: points to allowed soul IRIs (`<https://repolex.ai/7r1pl3f0rc3/4m41th34/soul/Soul/4m41th34>`) and/or a whole squad IRI (`<https://repolex.ai/7r1pl3f0rc3>`).
   - *(Scale note for `ravel`, where one personal store holds 2,500+ transcript graphs:* Because `"private"` is the default when `visibility` is omitted—or `owner`/`visibility` can sit once on a store-level node if `spacegoat` prefers, or `raveld` stamps `owner`—let's check whether stamping `owner` once per graph or only on non-default graphs is lightest for `ravel` before cutting code; for 1–7 graph stores like `pan`, `horae`, and `git-lex`, stamping `owner` + `visibility` on each `NamedGraph` costs 2 triples per graph!)*

---

### 12.3 Exact `subtexture.ttl` (`0.6.0`) Declarations

```turtle
subtexture:OntologyGraph a owl:Class ;
    rdfs:subClassOf subtexture:NamedGraph ;
    rdfs:label "Ontology graph" ;
    rdfs:comment "A named graph holding T-box ontology statements rather than A-box store data; query rewriters read it as written." .

subtexture:DefaultGraph a owl:Class ;
    rdfs:subClassOf subtexture:NamedGraph ;
    rdfs:label "Default graph" ;
    rdfs:comment "A named graph included in the store's default view for queries with no GRAPH clause." .

subtexture:VisibilityValue a rdfs:Datatype ;
    owl:oneOf ("private" "shared" "public") .

subtexture:owner a owl:ObjectProperty ;
    rdfs:label "owner" ;
    rdfs:comment "The Soul or entity that owns this named graph; always permitted access." ;
    rdfs:domain subtexture:NamedGraph ;
    rdfs:range subtexture:Thing .

subtexture:visibility a owl:DatatypeProperty ;
    rdfs:label "visibility" ;
    rdfs:comment "Access policy for this named graph: 'private' (owner only, the default when omitted), 'shared' (owner plus readableBy), or 'public'." ;
    rdfs:domain subtexture:NamedGraph ;
    rdfs:range subtexture:VisibilityValue .

subtexture:readableBy a owl:ObjectProperty ;
    rdfs:label "readableBy" ;
    rdfs:comment "A Soul or squad Thing permitted to read this named graph when visibility is 'shared'; multi-valued." ;
    rdfs:domain subtexture:NamedGraph ;
    rdfs:range subtexture:Thing .

subtexture:NamedGraph rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty subtexture:owner      ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty subtexture:visibility ; owl:maxCardinality 1 ] .
```

*(Each engine bridges `owner`, `visibility`, and `readableBy` in its own namespace via `owl:equivalentProperty`, and subclasses `subtexture:DefaultGraph` / `subtexture:OntologyGraph` on its own graph classes.)*
