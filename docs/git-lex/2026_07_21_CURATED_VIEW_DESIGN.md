# The Curated View — ontology-vouched materialization (design)

**Date:** 2026-07-21 · **Author:** W4R3Z (from Rob's idea, this session)
**Status:** DESIGN ONLY — not built. Needs two Rob rulings (graph name, filter
base) before it lands.

## The idea (Rob's, verbatim-close)

> "For the data validation 4.5 step: potentially could emit all valid, then
> materialize only ontology-matching to a materialized graph?"

Emission stays open-world (nothing blocked — ruled 2026-07-21: the ontology
evolves; emitting doesn't wait for declarations). Then, at sync end, one more
derived graph materializes: **only the triples whose vocabulary the installed
ontology actually declares** (checked against the store's own
`NamedGraph/repo-ontology` graph).

## Why it's worth it

1. **Dissolves the check-1 policing tension.** Undeclared vocabulary isn't a
   *failure* — it just isn't in the vouched lens yet. When a property gets
   declared later, the next sync's re-materialization includes it
   automatically: no migration, no alarm, no permanent red list. Verify's
   vocabulary checks become *reports* (what's outside the lens), not
   judgments.
2. **A schema-guaranteed consumer surface.** Syrinx, typed viz components,
   external/federated consumers can point at the curated graph and trust, by
   construction, that every predicate in it has a declaration (label,
   comment, datatype) behind it. Documentable v1.0 contract: "this graph is
   self-describing."
3. **Kit-version-skew becomes a queryable shape.** A stale store (old kits,
   unloaded ontologies) produces a thin or empty curated view — a symptom
   consumers can see, not a log line they miss.

## Costs / constraints

- A third derived graph (after the now view). Duplication is bounded and
  sanctioned: views are DERIVED, rebuilt each sync, never edited.
- Requires `repo-ontology` to be populated (init / kit-update). Empty
  ontology graph → empty curated view — loud by shape, arguably correct.

## Mechanics (rides the now-view pattern)

One SPARQL UPDATE at sync end, next to the now-view materialization:

```sparql
DROP SILENT GRAPH <curated> ;
INSERT { GRAPH <curated> { ?s ?p ?o } }
WHERE {
  GRAPH <https://repolex.ai/git-lex/NamedGraph/now> { ?s ?p ?o }
  {
    # predicate is declared…
    GRAPH <https://repolex.ai/git-lex/NamedGraph/repo-ontology> { ?p ?px ?py }
  } UNION {
    # …or it's rdf:type with a declared class
    FILTER(?p = rdf:type)
    GRAPH <https://repolex.ai/git-lex/NamedGraph/repo-ontology> { ?o ?ox ?oy }
  }
}
```

~15 lines of code including comments. Rebuild cost is proportional to the now
view (a thousand-odd triples on a soul repo) — negligible.

## The store's view family (end state under this design)

| Graph | Contents | Derivation |
|---|---|---|
| `LexHistoryGraph` | base facts + SpoEvents — the substance | built by sync (incremental) |
| `NamedGraph/now` | current facts, plain triples | view: base layer, copied out |
| `<curated — name TBD>` | current facts ∩ declared vocabulary | view: now ∩ repo-ontology |

Consumers choose their lens: everything-with-history, everything-current, or
current-and-vouched.

## Rulings needed [ROB]

1. **The graph's name.** (Candidates deliberately not proposed — naming is
   Rob's.)
2. **Filter base.** W4R3Z lean: filter the NOW VIEW (curated = current +
   vouched). Filtering the full one graph would reintroduce event machinery
   into a consumer surface.
3. (Optional, later) whether verify's vocabulary checks re-scope to "report
   what's outside the curated view" once this exists.
