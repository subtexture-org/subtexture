# One-Graph Build — Restart Pointer (post-compact)

**For:** post-compaction W4R3Z. This is the "pick up and build" doc. The GOAL is to build the one-graph and **try it on for size** — see if it works as expected. NOTHING is settled; the model is a PROPOSAL Rob hasn't ruled on. Do not declare anything settled — present, let Rob decide.

## Read these first (in order)
1. `2026_07_19_ONE_GRAPH_SESSION_STATE.md` — the facts verified + open questions (same dir).
2. `2026_07_18_HISTORY_PROVENANCE_SUBSYSTEM_CURRENT_STATE.md` — what the OLD subsystem is (3 undeclared vocabs, fabricated subjects).
3. `2026_07_18_TEMPORAL_SEMANTIC_MODEL_AND_CONSTRUCTS.md` — the query modes + CONSTRUCT idea.
4. Memory: [[feedback_never_declare_settled]], [[feedback_dedup_hides_errors]], [[feedback_ontology_is_source_of_truth]], [[feedback_no_peer_ontology_requests_without_rob]].

## The working spike (it BUILDS + RUNS)
- `scratchpad/onegraph-spike/spike/` — the builder. `cargo build && ./target/debug/onegraph <repo>`.
- `scratchpad/onegraph-spike/parsetest/` — the oxigraph 1.2 syntax matrix (A/B/E/G/H forms).
- `scratchpad/onegraph-spike/real-soul/` — a copy of the real W4R3Z soul repo (158 commits) to build against.
- Spike RESULT on real history: 2095 assertedIn, 1204 retractedIn, join fact→commit→author works.

## The PROPOSED model (Option B — NOT approved)
```turtle
Being:warez  soul:eyeColor  "green" .                                   # base fact, asserted STANDALONE
<< Being:warez soul:eyeColor "green" ~ <reifierIRI> >> git-lex:assertedIn  <commitIRI> .
<< Being:warez soul:eyeColor "green" ~ <reifierIRI> >> git-lex:retractedIn <commitIRI> .
```
- Option A (reified-only, no standalone base fact) was REJECTED by W4R3Z's own analysis — "now" would need reification syntax. B keeps "what's true now" a plain triple query.
- subject = the THING's stable IRI (not filepath — file moves must not churn history).
- assertedIn/retractedIn objects = git2:Commit IRIs (`.../git-lex/git2/Commit/<sha>`).
- "now" = per exact triple, most-recent event (topo order) is an assertedIn.
- VERIFIED: oxigraph 0.5.9 parses `<< s p o ~ :r >> pred obj` → reifier + rdf:reifies + event, with the base fact standalone (parsetest form B/G2/H).

## Exact next build steps
1. **Replace the spike's NAIVE resolver.** The spike's `.spo`-line→triple resolution produces garbage predicates (`kit/@SOUL/md`). The real builder must reuse git-lex's ontology-aware resolution — the SAME step the now-emitter does correctly and the old sync/history emitters skipped. This is THE core reuse.
2. **Emit via the model API, not N-Quads text** (build Quads directly — the git2-rewrite principle). The spike already does reifier+rdf:reifies+event through `store.insert(Quad::new(...))`.
3. **Commit ordering = git2 `Revwalk` with `Sort::TOPOLOGICAL | REVERSE`** (verified native, no shell).
4. **Land it as a `one` graph in oxigraph** (spike uses `https://repolex.ai/git-lex/NamedGraph/one`).
5. Then look at real output WITH Rob before wiring into git-lex proper.

## OPEN (Rob decides — do NOT pick)
- Is the whole shape even the direction? (proposal only)
- Property names (assertedIn/retractedIn = W4R3Z's words).
- Reifier IRI: class name? content-hash tail? addressable at all? (nothing references it by name today — queries bind via rdf:reifies).
- "Existence/base assertions don't change" thread — `warez a Being` is base, shouldn't get temporal churn; how to distinguish base-existence from mutable-property facts. UNRESOLVED, Rob raised it last.
- The `git:` (command-faithful, for `git lex query`) vs `git2:` (library, for the store) ontology split. ONE producer feeds both. git lex query must reproduce git COMMAND wording faithfully — must-fix-before-done, not the blocker.

## Also parked (real, later)
- historical data drift (dup namespaces, @lex.local, reflexive `confidence`) → needs validation-vs-current-expectations + rigor on what gets written to .spo.
- git2:Time modeled as xsd:dateTime but git2 Time = (seconds, offset) — faithful-vs-pragmatic, unresolved.
- On the branch, still pending from earlier: trip retiring the 4 flat author props from git.ttl already done (bd6173e); www/js/main.js seam (fm:path→git:path + lex:linksTo→md:) coordinated with Selkie; foldered tags on squad/pool/lab/claude-code kits before cutover (#38 gated).
