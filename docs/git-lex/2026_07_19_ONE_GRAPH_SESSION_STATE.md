# "One Graph" — Session State (checkpoint, nothing decided)

**Date:** 2026-07-18/19 (late-night session, Rob + W4R3Z)
**Status:** EXPLORATORY. Nothing below is settled — these are facts verified + open questions for Rob. No decisions made.

---

## What was VERIFIED (facts, with receipts)

1. **RDF 1.2 reification, from the W3C standard** (https://www.w3.org/TR/rdf12-concepts/ + /TR/rdf12-turtle/):
   - a triple term `<<( s p o )>>` is **object-only** (grammar [17]/[32]); cannot be a subject.
   - reification is `<reifier> rdf:reifies <<( s p o )>>` — reifier is IRI or blank node; annotations hang off the reifier.
   - the `<< s p o >>` (no parens) and `{| |}` / `~` annotation syntaxes are **sugar that desugars to `rdf:reifies`**. There is no annotation path without `rdf:reifies` in the data.

2. **oxigraph 0.5.9 parse tests** (scratchpad/onegraph-spike/parsetest, all run live):
   - `Quad.subject` is `NamedOrBlankNode` — triple-term-as-subject is NOT representable (parser rejects it).
   - `<< s p o ~ :r >> pred obj .` parses → `:r rdf:reifies <<( s p o )>>` + `:r pred obj` (named IRI reifier).
   - `s p o {| pred obj |} .` parses → implicit **blank-node** reifier + base fact asserted standalone.
   - `~ []` explicit does NOT parse (fails); bare `{| |}` gives implicit blank node.
   - `<< s p o >> pred obj` (as subject) does NOT assert the base fact standalone (only 2 triples); the `[] foaf:name "Alice" .` line-1 pattern shows base facts must be asserted separately.

3. **The spike built a graph from the REAL soul repo** (158 commits) into oxigraph and ran queries:
   - 2095 assertedIn, 1204 retractedIn events; "now" view derivable; JOIN from a fact → its commit's author/date works.
   - git2 `Revwalk` with `Sort::TOPOLOGICAL | REVERSE` gives the oldest→newest commit order natively (no shell).
   - the spike's `.spo`-line→triple resolver is NAIVE (produced garbage predicates like `kit/@SOUL/md`) — the real one must reuse git-lex's ontology-aware resolution (the same step the now-emitter does and the old sync/history emitters skipped).

4. **The old history/sync subsystem, mapped** (companion docs: 2026_07_18_HISTORY_PROVENANCE_SUBSYSTEM_CURRENT_STATE.md, _TEMPORAL_SEMANTIC_MODEL_AND_CONSTRUCTS.md):
   - three undeclared vocabularies live in the store today: `spo:addedIn/removedIn/inFile` (history graph, viz-consumed), `git:Annotation/commitId/retracted` (sync graph, no consumer), `spo:lastHistorySync` (marker). None have an ontology.
   - the old reified subjects were FABRICATED (`propertyname~blobhash`) — they don't join to the now graph. The subject-resolution step was skipped.
   - the old `spo-ann/<hash>` reifier-node skeleton is structurally what RDF 1.2 requires (reifier + rdf:reifies) — it just had fabricated subjects, no doc-resolution, undeclared vocab.

## The shape W4R3Z PROPOSED (NOT approved — Rob has not decided any of this)

A proposal only:
```turtle
Being:warez  soul:eyeColor  "green" .                                  # base fact, asserted standalone
<< Being:warez soul:eyeColor "green" ~ <reifier> >> git-lex:assertedIn  <commitIRI> .
<< Being:warez soul:eyeColor "green" ~ <reifier> >> git-lex:retractedIn <commitIRI> .   # when a fact leaves
```
- subject = the THING's stable IRI (not filepath — so file moves don't churn history; the SOUL.md move demonstrated Thing-identity ≠ filepath).
- `assertedIn`/`retractedIn` objects = commit IRIs (`.../git-lex/git2/Commit/<sha>`).
- retractedIn is needed because a removed frontmatter line / removed tag has no superseding assertion, and tags are multi-valued (per-triple retraction, not per-subject+predicate).
- "now" = per exact triple, the most-recent event (by topo order) is an assertedIn.
- reifier = an IRI (Rob's call), needs a unique-per-event tail; nothing references it by name (queries bind it via the rdf:reifies pattern).

## OPEN — for Rob (nothing here is chosen)

- Whether the whole proposed shape is even the direction.
- Property names (`assertedIn`/`retractedIn` are W4R3Z's words).
- The reifier IRI: class name? content-hash tail? does it need to be addressable at all?
- Where it lives / how it lands in git-lex (spike → real builder with the real resolver).
- The `git:` (git-command-faithful, for `git lex query`) vs `git2:` (library, for oxigraph) ontology question — Rob's framing: `git lex query` must faithfully reproduce git COMMAND output as RDF, using git's own wording; the naming mismatch (`authoredDate` vs git's `AuthorDate` vs git2's `Signature.when`) is a must-fix-before-done but not tonight's blocker. ONE producer feeds both query + store; no second pathway.

## PARKED (real, later, not tonight)
- historical data drift is all over the place (dup namespaces, `@lex.local` identities, `soul.Memory.confidence` reflexive-Claude-ism) — needs validation-against-current-expectations + more rigor on what gets written to `.spo` in the first place.
- git2:Time is modeled as `xsd:dateTime` in git2.ttl but git2's `Time` is (seconds, offset_minutes) — a faithful-vs-pragmatic call, unresolved.
- git2.ttl's Commit/Signature/Branch/Tag may belong in a `git:` command-faithful vocab, not `git2:` (the command-producible vs library-only line).

*Artifacts: scratchpad/onegraph-spike/ (spike + parsetest, both build+run). Real soul repo copy at scratchpad/onegraph-spike/real-soul.*
