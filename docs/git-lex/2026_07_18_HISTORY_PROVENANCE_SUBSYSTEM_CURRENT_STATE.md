# git-lex History / Provenance Subsystem — Current-State Map

**Date:** 2026-07-18
**Author:** W4R3Z — FACTS ONLY, verified against code. No proposals, no naming, no design. This is the map to decide from.
**Purpose:** Rob asked to solidify the "Annotation / ledger thing" before building the git2 rewrite on top of it. Reading the code revealed it's not one thing — it's an unspecced subsystem with THREE undeclared vocabularies, live for ~3 months, partly redundant, partly consumed. This documents exactly what exists so the model can be ruled.

---

## The core mechanism (verified, `src/spo_events.rs` + `src/main.rs`)

git-lex extracts frontmatter/wikilinks into `.spo` sidecar files (`.lex/extract/<doc>.fm.spo` etc.), one line per `subject | predicate | object` fact. These sidecars are committed to git. **The "semantic diff" is literally `git diff` of these `.spo` files** — added line = new assertion, removed line = retraction. This was verified: `parse_diff_output` (spo_events.rs:608) parses a git unified diff of sidecars. Rob's memory ("semantic diff turned out to be git diff on the .spo files") is CORRECT.

Two independent consumers read this same source (git-diff-of-sidecars) and produce two different graphs with two different vocabularies. They do NOT feed each other.

---

## The three vocabularies (ALL undeclared — no ontology file exists for any)

Grep confirms: **zero `spo` ontology files, zero `@prefix spo:` in any kit, `spo:` not in the `add_prefixes` table.** All three below exist ONLY as string literals in emit code.

### Vocab A — the `history` graph (`spo:`)
- **Source:** per-commit — diffs each commit's `.spo` sidecars against its PARENT commit (`build_commit` → `parse_diff_output`).
- **Predicates:** `spo:addedIn`, `spo:removedIn`, `spo:inFile` (+ `rdf:reifies` of the triple as an RDF-1.2 triple term).
- **IRI scheme:** `spo-ann/<sha256-16>` (content-addressed on `commit|op|s|p|o|file`).
- **Namespace:** `https://repolex.ai/ontology/spo/` — NO ontology defines it. ("spo" = presumably subject-predicate-object; never written down.)
- **Introduced:** Day 8, 2026-04-14 (`f9082d0` spike, `6ecab56` production).
- **Consumer:** **the viz** — `.lex/www/js/main.js` queries `spo:addedIn`/`spo:removedIn` at 6+ sites for the time-travel animation.
- **Rebuildable from git:** YES — walks git (`git show`, `rev-list`, `read_sidecar_at_commit`), never reads the store. If oxigraph is deleted, `git lex sync` rebuilds it. (Load-bearing invariant, Rob-confirmed.)

### Vocab B — the `sync/<sha>` graph (`git:` — the cowboy)
- **Source:** per-SYNC — diffs current `.spo` sidecars against the LAST SYNC's sidecars (`current_lines.difference(prev_lines)`, main.rs). NOT per-commit.
- **Predicates:** `git:Annotation` (rdf:type) + `git:commitId` + `git:retracted` (+ `rdf:reifies`).
- **IRI scheme:** `ann/<sha256-16>`.
- **Namespace:** the `git:` app namespace — WRONG (it is git-lex provenance, not git2 data) and undeclared (this is the "cowboy Annotation" W4R3Z flagged; never in an ontology, never shown to trip).
- **Consumer:** **NONE found** (grep across viz/Pool/copia = zero readers).
- **Stores only the DELTA per sync** (not a full snapshot) — so it does not grow toward "a full copy per sync." Each sync graph holds only what changed since the previous sync.

### Vocab C — the sync marker (`spo:`)
- **Predicate:** `spo:lastHistorySync` on the `meta` graph — records the last commit the history walk reached, so incremental sync knows where to resume.
- **Namespace:** same undeclared `spo:`.

---

## CORRECTED by querying the live store (2026-07-18) — NOT redundant; three complementary roles

**An earlier draft of this doc called sync "redundant with history." Querying W4R3Z's actual persistent store (11k-triple history graph, 5k-triple sync graph, real data) DISPROVED that.** They diff the same source (.spo) but produce DIFFERENT, COMPLEMENTARY structures. Rob's instinct — "the sync graph is where an annotation links back to an actual file; the now graph can't do that" — is CORRECT, confirmed by the data.

The three roles (all real, verified against store contents):

| graph | holds | answers | consumer |
|---|---|---|---|
| **now** (`graphs/now`) | current facts only, no provenance | "what is true now" | queries, Pool |
| **sync/<sha>** | the current facts, EACH reified + tagged `commitId` + `blobHash` + `filePath` | "this fact — what file/blob/commit did it come from?" (the provenance anchor) | none found (but it IS the file-linkage layer) |
| **history** | temporal `spo:addedIn`/`removedIn`/`inFile` events per commit, reifying triples | "how did the graph evolve over time" | the viz (time-travel) |

**Verified store facts (W4R3Z soul repo, synced 2026-07-18):**
- history graph = 11,223 triples; predicates: `spo:addedIn`, `spo:removedIn`, `spo:inFile`, `rdf:reifies`.
- sync graph = 5,118 triples; predicates: the FULL fm: frontmatter vocab (real facts) + `git:commitId` + `lex:blobHash` + `lex:filePath` + `rdf:reifies` (892 reified triples). Example annotation: `filePath "Soul/Memory/my-conversation-sessions.md"`, `blobHash "5d184863"`, `commitId "784d9b90…"`.
- So sync = "facts WITH provenance"; history = "temporal events". Different jobs.

**The real problem is NOT redundancy — it is that all three vocabularies are undeclared and INCONSISTENTLY named:** `spo:` (history), `git:Annotation`/`commitId` + `lex:blobHash`/`filePath` (sync — note it even mixes the cowboy `git:` AND the retired `lex:` namespaces in one annotation), and no ontology for any of it. The work is to DECLARE and NAME them coherently, not delete one.

Differences (mechanism):
| | history (`spo:`) | sync/<sha> |
|---|---|---|
| granularity | per-commit (vs parent) | per-sync (vs last sync) |
| content | events only (add/remove) | the facts themselves + provenance |
| vocab | `spo:addedIn/removedIn/inFile` | `fm:*` facts + `git:commitId` + `lex:blobHash`/`filePath` |
| IRI | `spo-ann/<hash>` | `ann/<hash>` |
| consumer | the viz | none found — but it's the provenance/file-linkage anchor |
| ontology | none | none (mixes `git:` cowboy + retired `lex:`) |

---

## The invariant that DOES have a home (`cmd_history_verify`, main.rs)

`git lex history-verify` checks: **replaying the history graph's add/remove events to "live at HEAD" == the now-graph's current triples.** i.e. "the final state of the history graph should equal the now graph" (Rob's memory — CORRECT, and it's an implemented, tested check). Any redesign must preserve this contract.

---

## What Rob confirmed / corrected (for the record)
- ✅ semantic-diff == git-diff of .spo files
- ✅ history is rebuildable if oxigraph deleted (walks git)
- ✅ final state of history == now graph (the history-verify invariant)
- ✅ sync graphs store DELTAS not full snapshots (smart — no per-sync full copies)
- ❌ (corrected) sync graphs are NOT the source of the history graph — the two are independent code paths
- ❌ (W4R3Z self-correction) sync is NOT redundant/vestigial — querying the live store showed it's the PROVENANCE ANCHOR (facts + file/blob/commit), a distinct role from history's temporal events. Rob's "it's where annotations link to a file" was right.
- ✅ blame is NOT part of history (spo_events.rs has zero blame refs)
- 🔍 (Rob's insight) `spo:` is an undeclared namespace — never defined; three months of live data under a vocabulary with no ontology

---

## The open questions this map is FOR (Rob to rule — NOT answered here)

1. **The three roles (now / sync=provenance / history=temporal) are real — the work is to DECLARE and coherently NAME their vocabularies, not delete one.** Right now one sync annotation mixes `git:commitId` (cowboy) + `lex:blobHash`/`lex:filePath` (retired namespace) + `fm:*` facts; history uses undeclared `spo:`. Needs: one coherent provenance vocabulary, declared, consistently named (not "Annotation"), correct namespace (git-lex core? a real provenance ontology?).
2. **What is the concept CALLED?** "Annotation" says nothing; the sync record is a *provenance-tagged fact*, the history record is a *change event*. Name both honestly.
3. **Do we keep BOTH sync (provenance) and history (temporal), or can one shape serve both?** They overlap (both reify triples) but answer different questions. Open whether they merge or stay two.
4. **Where does each live** — persistent store, isolated from now/default queries? (history is viz-consumed today, so materialized.)
5. Preserve the rebuild-from-git invariant and the history-verify contract (final history state == now) under any change.

*Nothing built or renamed until Rob rules. This is the foundation, not a proposal.*
