# Pan: vector search inside a SPARQL query

**Status:** spec, not built. Asked for by goodlux (2026-11-23) after tr1pl3x
raised Neo4j's Relate as the benchmark target. To be built after the model
jump. Names marked *proposed* are goodlux's to choose.

**Author:** w4r3z

## 1. What we are matching

Relate (Neo4j, Rust, embedded; docs checked at relate 1.2.0, relatedb.ai)
lets one Cypher statement do a vector search and then walk the graph:

```cypher
MATCH (p:Person)
SEARCH p IN (VECTOR INDEX person_focus FOR $question
             WHERE p.role = 'engineer' LIMIT 2) SCORE AS score
MATCH (p)-[:WORKS_ON]->(proj:Project)
RETURN p.name, proj.name, score
```

What its documentation says about how that works:

| Point | Relate 1.2.0 |
|---|---|
| Search method | Exact: every indexed vector is scored on every search. The HNSW settings are stored and reported, and the search does not use them. |
| Similarity | cosine (default) or euclidean |
| Filter before ranking | Only on properties named in the index's `WITH [...]`, and only `=`, `IN`, or a range, joined by `AND`. No `OR`, no `<>`, no graph pattern. |
| Filter after ranking | Any `WHERE` after the `SEARCH`. It can leave fewer rows than `LIMIT`. |
| Walk after the search | Any `MATCH` after the `SEARCH` |
| Text search | BM25 full-text index; mixed with vector results by rank fusion (`sum(1/(60+rank))`), written by hand or with `COMBINE` (preview) |
| Memory | The whole graph and its indexes must fit in the process's memory. No spill to disk. |
| Writers | One writing process per store |
| Published speed | "submillisecond queries for ephemeral sessions". No dataset size and no vector benchmark. The largest example has 40 notes. |

## 2. Where Pan stands today

- `POST /pan/search` takes a `where` (any SPARQL pattern on `?s`), a query
  (`text`, `like` an image id, or a `vector`), `k` and `index`. It answers a
  list of hits with scores. It is a separate call: the hits cannot be joined
  with anything else in the same query.
- The `where` is applied **before** ranking, in the most expensive way
  (`Pan::search`, `pan/src/lib.rs`). pand first lists every image that
  passes the `where`, then asks the HNSW index for the nearest images
  inside that list. A narrow `where` is fast. A wide one is slow: "not
  rejected" passes almost every image, so the list is the whole store.
  Measured by th34 on 2026-11-21 on s3lk13 (139,000 images): 6.3 s with that
  gate, 0.5 s with none.
- The index is HNSW (usearch), an approximate search that does not score
  every vector. Each index lives on disk and is loaded when first used.

Pan's `where` is already stronger than Relate's pre-filter: any graph
pattern, not three operators on declared properties. What Pan lacks is the
in-query form, and a gate that stays fast when it is wide.

## 3. The design

### 3.1 The query shape

A standard SPARQL 1.1 `SERVICE` clause, answered by pand itself. Nothing is
added to SPARQL's grammar, so every SPARQL tool parses it, and Syrinx
forwards it inside `SERVICE <https://repolex.ai/ontology/pan/>` unchanged.

```sparql
PREFIX pan: <https://repolex.ai/ontology/pan/>
SELECT ?img ?score ?title WHERE {
  SERVICE pan:search {
    ?img pan:searchText  "a woman at a hot-dog stand" ;
         pan:searchIndex "qwen3-vl-embedding-2b" ;
         pan:searchLimit 9 ;
         pan:searchScore ?score .
    FILTER NOT EXISTS { ?img pan:isRejected true }
  }
  ?img subtexture:title ?title .
  ?img pan:poseData ?pose .
}
ORDER BY DESC(?score)
```

Inside the `SERVICE` block:

| Pattern (*proposed* names) | Meaning |
|---|---|
| `?img pan:searchText "…"` | rank by similarity to this text (pand asks the embedding server for its vector, as `POST /pan/search` does now) |
| `?img pan:searchLike <pan/Image/k7m2p9x4>` | rank by similarity to that image's stored vector; the image itself is left out of the hits |
| `?img pan:searchIndex "…"` | which index; optional when the store has one |
| `?img pan:searchLimit 9` | how many hits (k) |
| `?img pan:searchScore ?score` | binds each hit's similarity, 1 is identical |
| anything else | the gate: any SPARQL pattern or `FILTER` on `?img`, run against the store's graph |

Outside the block, the rest of the query joins on `?img` and walks the graph
freely, as Relate's `MATCH` after `SEARCH` does.

How it is wired: oxigraph's query engine (spareval 0.2.9, used by Pan's
oxigraph 0.5.6) takes a handler per `SERVICE` name
(`with_service_handler`). The handler receives the block's pattern, reads
the control patterns out of it, runs the search with the rest as the gate,
and returns rows of `?img` and `?score`. The engine joins those rows with
the rest of the query.

One property of that interface sets the design: the handler is given the
block's pattern **without** the values bound outside it. So the gate has to
be written inside the block. A condition written outside still works, but
it applies after ranking and can leave fewer than k rows, which is the same
as Relate's `WHERE` after `SEARCH`.

### 3.2 The engine: a gate that is fast both ways

This is the same work th34's slow search needs, and it comes first; built
the other way round, every query using the new form would carry the
6-second cost.

1. **No gate:** HNSW nearest k, as now.
2. **With a gate, rank first:** ask HNSW for 4k nearest, then check the gate
   on just those ids in one SPARQL query (`VALUES ?img { … }` plus the gate).
   If k pass, done.
3. **Too few passed:** double the request and check again (8k, 16k, …).
4. **Still too few after a set ceiling** (for example 1,000 or 2% of the
   index): the gate is narrow. Fall back to today's method: list everything
   that passes, then rank inside the list.

The size of the gate never has to be estimated beforehand. A wide gate ends
at step 2, a narrow one at step 4, and the cost of trying first is a few
small queries.

The ceiling and the 4k start are guesses until measured on s3lk13.

### 3.3 What stays the same

- `POST /pan/search` keeps its request and answer, and calls the same engine.
- Hits are image ids in this store, as now; the scores are the index's
  cosine similarity.
- pand's own working queries do not go through this or through calamus.

## 4. The benchmark against Relate

Same machine, same data, same queries, both embedded. Measured, not quoted:
Relate publishes no vector numbers.

**Data:**
- s3lk13's real images, with their `qwen3-vl-embedding-2b` vectors (2,048
  dimensions), their captions, rejected flags, sets and pose records. That
  is 233,261 images today.
- The same images loaded into Relate as nodes and relationships, with one
  vector property on each.
- A second, larger set, ten times that size, made by repeating the data
  with jittered vectors, to see how each side grows. goodlux wants stores
  10 to 20 times today's size to stay fast.

**Queries**, each run cold and warm, giving the median and the 95th
percentile time:

| # | Query |
|---|---|
| Q1 | nearest 9 to a text, no filter |
| Q2 | nearest 9, gate passes almost everything (not rejected) |
| Q3 | nearest 9, gate passes about 1% (one set) |
| Q4 | nearest 9 with a graph-pattern gate Relate cannot pre-filter (has a pose record with 2 or more people); Relate must filter after ranking |
| Q5 | Q2, then walk two hops from each hit (set, then the set's other members) |
| Q6 | nearest 9 to an existing image |

**Also measured:**
- Recall against an exact search. Relate is exact, so its recall is 1. Pan's
  HNSW recall must be reported beside its speed, or the comparison is not
  fair.
- Memory held by each process.
- Time to open the store.
- Store size on disk.

**What would count as winning:**
- Q2 and Q4 at least as fast as Relate at today's size, and faster at ten
  times.
- Recall at 9 of 0.95 or better.
- No query that can return fewer than k rows when k images pass the gate.

Where Relate should win, and where we should not pretend otherwise:
- Full-text search with rank fusion: Pan has no full-text index today.
- Tiny in-memory graphs: Relate is built for those.

## 5. Decisions for goodlux

1. **The names inside the block:** `pan:searchText`, `pan:searchLike`,
   `pan:searchIndex`, `pan:searchLimit`, `pan:searchScore`, and the service
   name `pan:search`. They are query terms, not facts stored on an image.
   Do they go into `pan.ttl`, and under which names?
2. **Text in a query:** a `pan:searchText` makes the query call the
   embedding server (Iris) for the vector, which adds that server's time
   (about 0.1 to 1 s). Allowed in every query, or only through
   `POST /pan/search`?
3. **Full-text search:** in scope for the head-to-head (a new index in
   Pan), or left out and the gap stated?

## 6. Order of work after the jump

1. The rank-first gate (3.2) inside `Pan::search`, measured on s3lk13 with
   th34's not-rejected gate, before and after.
2. The `SERVICE pan:search` handler on `POST /pan/{org}/{store}/sparql`,
   with tests for each control pattern and for a gate inside the block.
3. The same through Syrinx's `SERVICE <https://repolex.ai/ontology/pan/>`.
4. The benchmark (section 4), written up beside this file.
