# git-lex Temporal-Semantic Model + CONSTRUCTs — Design Working Doc

**Date:** 2026-07-18
**Author:** W4R3Z, with Rob (design). Grounded in LIVE QUERIES against W4R3Z's real store (158 commits, 11k-triple history graph, 5k-triple sync graph), not speculation.
**Companion:** `2026_07_18_HISTORY_PROVENANCE_SUBSYSTEM_CURRENT_STATE.md` (the facts). This doc is the PROPOSED model + the CONSTRUCT offering, still for Rob to rule.
**Headline finding:** the storage shape is CORRECT — it answers every temporal-semantic query we tested. The real gap is query ERGONOMICS (the answers are locked behind SPARQL-1.2 triple-term syntax nobody writes by hand). The product move is CONSTRUCTs, not a graph restructure.

---

## What the live queries proved (all run against the real store)

| Query | Result | Verdict |
|---|---|---|
| **Q1** history of one file (day-48 → its add/remove events → commits) | ✅ works | file→events→commits path is sound |
| **Q2** see the reified triple's s/p/o | ✅ triple term returns `{subject,predicate,object}` structured | RDF-1.2 reification preserves + exposes the meaning |
| **Q3** semantic churn ranking (most-changed files) | ✅ clean ranking: SOUL.md=69, w4r3z-identity=44, … | temporal AGGREGATES work today |
| **Q4** meaning-across-files via string-match on the term | ❌ 0 rows | you can't string-match INTO a triple term (wrong approach) |
| **Q5** same, via SPARQL-1.2 `?ann rdf:reifies <<( ?s ?p ?o )>>` | ✅ every file where confidence=certain, repo-wide | the RIGHT way works perfectly |

**Conclusion: the shape supports the queries. Q4's failure was wrong SPARQL, not a topology flaw.**

## Does combining the graphs (now/sync/history → one) buy anything? — NO (data-backed)

Everything worked with the three graphs SEPARATE. Nothing failed because of the split. Q4 (the only failure) fails IDENTICALLY in a combined graph — it's a triple-term-query-ergonomics issue, not a topology one. Rob's instinct ("not clear what combining buys us") is confirmed. **Recommendation: keep the graphs separate; the 1:many (file:triples) and 1:many (triple:commits) relations are cleanly expressed as-is.** Revisit only if a concrete query emerges that the split genuinely blocks — none found.

---

## The proposed vocabulary (Rob's names, to be ruled + then trip declares)

Three roles, three record types. Names are Rob's leads, refined:

1. **now graph** — current typed facts. Carries BOTH the `soul:`/kit CLASS markers (`a soul:Journal`, `a soul:Memory`, `copia:Being`, `squad:Brief` — verified in store) AND `fm:` field values. "What is true now." (This is the git2-rewrite's target + the default graph.)

2. **`GitFileState`** (sync role) — the provenance anchor. Per reified FACT: the typed triple + `filePath` + `blobHash` + `commitId`. Answers "this fact — what file/blob/commit did it come from?" The 1(file):many(facts) binding. OPEN: is the node per-FACT ("StatedFact") with a file link, or per-FILE ("GitFileState") containing facts? Store shows currently per-fact (each reified triple tagged individually).

3. **`SemanticEvent`** (history role) — the change event. Per reified fact: `addedIn`/`removedIn` a commit. History = the collection of SemanticEvents. The 1(triple):many(commits) binding. "How the graph evolved."

**Shared join:** both `GitFileState` and `SemanticEvent` reify the SAME triple. Potential unification (Rob's "if there's a way to combine"): one reified-fact node with BOTH provenance edges (inFile/blob) AND temporal edges (addedIn/removedIn). NOT required by any tested query — flag as optional simplification, not a driver.

**Namespace:** currently a mess — `spo:` (undeclared, history), `git:commitId` (cowboy), `lex:blobHash`/`filePath` (RETIRED namespace). All must move to ONE coherent, declared vocabulary. Candidate home: git-lex core, or a dedicated provenance ontology. Rob to rule the namespace + the concept names (NOT "Annotation").

---

## The CONSTRUCT offering (the real product gap — Rob endorsed)

The tested queries WORK but require SPARQL-1.2 triple-term syntax (`<<( ?s ?p ?o )>>`) — expert-only. Ship them as NAMED CONSTRUCTs so the value isn't locked behind syntax. Seed set (each proven by a live query above):

- **`history-of-file <path>`** — every semantic event on a file, chronologically (Q1)
- **`semantic-churn`** — files ranked by count of meaning-changes (Q3)
- **`meaning-across-files <predicate>`** — every file where a given predicate changed, + values (Q5)
- **`state-at-commit <sha>`** — reconstruct the knowledge graph as it was at commit X (replay events ≤ X) — the time-travel primitive the viz already does manually
- **`provenance-of <triple>`** — for a fact, its file/blob/commit origin (GitFileState lookup)

These become git-lex base functionality: "pre-conceived next-level temporal-semantic queries, one call, function's right there" (Rob). Invocation shape (`git lex construct <name>` vs a query library vs SPARQL endpoint canned queries) = ⚖️ open, folds with the earlier prefab-queries design item.

---

## Real bugs surfaced (independent of the redesign — fix regardless)

1. **History-graph commit IRIs are TRUNCATED** — the walker emits `commit/0`, `commit/5` (short/mangled) instead of full-SHA commit refs. So SemanticEvents can't reliably join back to real Commit nodes. Verified in Q1. Defect in the history emitter.
2. The naming incoherence (documented in the current-state map): one sync annotation mixes `git:`/`lex:`/`fm:` namespaces.

---

## Open questions for Rob (refined by the query evidence)

1. ✅ SETTLED by data: keep graphs separate (combining buys nothing tested).
2. Names: `GitFileState`/`StatedFact` (provenance) + `SemanticEvent` (temporal) — confirm + pick the per-fact-vs-per-file node shape.
3. Namespace: one declared home for the whole provenance/temporal vocabulary (git-lex core? dedicated ontology?). Retire `spo:`/`git:Annotation`/`lex:filePath`.
4. CONSTRUCT set + invocation shape (the base offering).
5. Rebuild cost (STILL OPEN, never resolved): rebuild walks EVERY commit (158 here → 3350 events), heavy to reconstruct+persist. Is incremental-from-marker enough, or does full-rebuild need optimization? Not urgent, not solved.
6. Fix the truncated-commit-IRI emitter bug.

*Nothing built or named until Rob rules. The shape works — this is about making its power reachable + coherent.*
