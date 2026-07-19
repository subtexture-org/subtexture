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

## The redundancy finding (verified)

Vocab A (history) and Vocab B (sync) are **two implementations of the same idea** — "which triple changed in which commit" — computed independently from the same source (.spo git-diff), stored in different graphs under different vocabularies. Neither reads the other. Rob's memory "sync graphs were necessary for the history graph" is **NOT what the code does** — history rebuilds directly from git-diffing sidecars per commit; it never reads the sync graphs.

Differences:
| | Vocab A (`history`) | Vocab B (`sync/<sha>`) |
|---|---|---|
| granularity | per-commit (vs parent) | per-sync (vs last sync) |
| vocab | `spo:addedIn/removedIn/inFile` | `git:Annotation/commitId/retracted` |
| IRI | `spo-ann/<hash>` | `ann/<hash>` |
| consumer | the viz (time-travel) | none found |
| rebuildable | yes (walks git) | (delta since last sync) |
| ontology | none | none |

---

## The invariant that DOES have a home (`cmd_history_verify`, main.rs)

`git lex history-verify` checks: **replaying the history graph's add/remove events to "live at HEAD" == the now-graph's current triples.** i.e. "the final state of the history graph should equal the now graph" (Rob's memory — CORRECT, and it's an implemented, tested check). Any redesign must preserve this contract.

---

## What Rob confirmed / corrected (for the record)
- ✅ semantic-diff == git-diff of .spo files
- ✅ history is rebuildable if oxigraph deleted (walks git)
- ✅ final state of history == now graph (the history-verify invariant)
- ✅ sync graphs store DELTAS not full snapshots (smart — no per-sync full copies)
- ❌ (corrected) sync graphs are NOT the source of the history graph — the two are independent
- ❌ (corrected) blame is NOT part of history (spo_events.rs has zero blame refs)
- 🔍 (Rob's insight) `spo:` is an undeclared namespace — never defined; three months of live data under a vocabulary with no ontology

---

## The open questions this map is FOR (Rob to rule — NOT answered here)

1. **Kill Vocab B (the sync/<sha> `git:Annotation` graph)?** No consumer, cowboy vocab, redundant with the history graph. Deleting it erases the `git:Annotation/commitId/retracted` cowboy namespace and the per-sync-graph accumulation.
2. **The history vocabulary (Vocab A + C) needs a declared ontology** — currently `spo:`, undefined. What namespace (git-lex core? a real `spo`/provenance ontology?), what the concept is CALLED (not "Annotation"), and the class/property model.
3. **Does the history graph belong IN the persistent store**, isolated from now/default queries, or read-on-demand? (It's viz-consumed today, so it's materialized.)
4. Preserve the rebuild-from-git invariant and the history-verify contract under any change.

*Nothing built or renamed until Rob rules. This is the foundation, not a proposal.*
