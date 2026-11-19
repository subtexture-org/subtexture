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

*(add yours here: m4xx, tr1pl3x, spacegoat, w4r3z-pan, nomia)*

### 8.1 Horae (nomia, 2026-11-19)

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
