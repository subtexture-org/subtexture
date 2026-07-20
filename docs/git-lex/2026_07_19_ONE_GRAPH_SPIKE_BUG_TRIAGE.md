# One-Graph Spike — Bug Triage

**Date:** 2026-07-19 (Day 53)
**Author:** W4R3Z
**Scope:** bugs found while querying the `NamedGraph/one` graph produced by the
`git lex spike-onegraph` command. **Documentation only — no fixes applied here.**
Each bug below is stated with the query that surfaced it and the git ground
truth it contradicts, so it can be fixed deliberately without breaking the
resolver/walker paths it shares with the now-graph and history-graph code.

## Status of the code being triaged

- The spike command lives on branch `w4r3z/task2-sha-out`, committed at
  `7660930` ("Add spike-onegraph command"). NOT installed, NOT merged.
- There are **uncommitted working-tree edits** in `git-lex/src/` made this
  session while investigating. They are **unverified attempts, NOT fixes** —
  they were written mid-investigation and Rob halted the "code around it"
  approach. This doc describes bugs against the **committed** `7660930` state.
  The uncommitted edits should probably be reverted before a real fix so they
  don't mask the bug or half-solve it. They are listed in §"Uncommitted edits"
  at the end.

## Test setup (so results are reproducible)

- Data: a full as-is copy of the W4R3Z soul repo (159 commits) at
  `scratchpad/w4r3z-spike-copy` (its own `.git/lex/oxigraph` store). The LIVE
  soul repo/store must NOT be used — running `sync`/`spike-onegraph` clears
  non-sync graphs, which already mutated the live store once by mistake today.
- Query tool: a standalone read-only reader (`scratchpad/onegraph-spike/spike/src/bin/q.rs`,
  `Store::open_read_only`), so `git lex query` (which re-derives + clears graphs)
  is never in the loop.
- All queries below are scoped to `GRAPH <https://repolex.ai/git-lex/NamedGraph/one>`.

---

## BUG 1 — File rename fabricates retract+assert churn for unchanged facts

**Severity:** HIGH (corrupts the temporal record; makes "did this fact change?"
queries wrong).

**Symptom (query):** for `Memory/lexq-architecture-settled.md`, each of its four
`fm:tags` values shows up BOTH as live and as retracted:

```
tag            state
"architecture" LIVE
"feedback"     LIVE
"lexq"         LIVE
"rust"         LIVE
"architecture" retracted     ← contradictory
"feedback"     retracted
"lexq"         retracted
"rust"         retracted
```

**Git ground truth:** those tags were only ever ADDED. `git log -p` on the
sidecar shows `+tags | hasValue | architecture` (etc.) and **no `-tags` lines**.
Nothing was removed. The doc was RENAMED in commit `c7504fa`:

```
R100  memory/lexq-architecture-settled.md → Soul/Memory/lexq-architecture-settled.md
```

**Root cause:** the spike's rename handler (in `onegraph_walk_engine`,
`spo_events.rs`, committed `7660930` around the `for rename in &c.renames` block)
replays EVERY old-path line as a retract (`-`) and EVERY new-path line as an
assert (`+`). But the subject of every emitted triple is the **stable Thing IRI**
(path-normalized — a move does not change it; the SOUL.md-move principle). So a
pure move retracts `(Thing, tags, "rust")` and immediately re-asserts the
identical `(Thing, tags, "rust")` — spurious churn for a fact that never changed.

**Why it matters:** this is exactly the invariant Rob stated when we moved
SOUL.md — *a file move must NOT churn the graph; only the filepath changed, the
Thing stayed the same.* The spike violates it. Any "what facts changed in commit
X?" or "is this fact currently retracted?" query returns wrong answers for every
renamed doc. Note: the soul repo had at least two mass-rename waves in history
(`c7504fa` folder→`Soul/` migration; `bb04b87` lowercase→Capital class prefixes),
so the blast radius is large.

**This bug is INHERITED from the old history-walker** (`history_walk_engine`'s
rename block does the same replay-all-lines). It predates the Thing≠File
principle. A fix here should be evaluated for whether the history-walker wants
the same treatment — but that is the history graph, which is out of scope for
the one-graph work; flagging only.

**Fix direction (NOT applied — for deliberate implementation):** a pure rename
(content identical old vs new) must emit ZERO events. Only genuinely
added/removed LINES within a rename should assert/retract. The naive approach is
a set-diff of old vs new sidecar lines — but see the caveats: (a) it must run
through the real resolver so old and new resolve to the same Thing IRI before
comparison, (b) it interacts with BUG 2 below (the object of a resolved line can
differ between old and new index states even when the raw line is identical), so
diffing RAW lines vs diffing RESOLVED triples may give different results and the
correct level is a real decision. **Rename→event mapping is a modeling decision
for Rob, not a code default.**

### BUG 1 — real-data findings on `m4rq` (corrected: NOT a Thing-identity bug)

**CORRECTION (Rob, this session):** an earlier draft of this section claimed the
m4rq data showed a "person" fragmented across three IRIs and a "correctness hole."
That was WRONG — it imported a `person` entity the model does NOT have. The model's
Things are `contact`, `friend`, `Friend` — and this record genuinely CHANGED TYPE
(`solo:contact` → `soul:Friend`). Different types are different Things by design,
so they SHOULD NOT carry each other's assertions. The split is correct behavior,
not a defect. Recording the corrected findings:

Investigated by dumping the full raw activity for every `m4rq`-containing subject.
The m4rq record moved `contact/m4rq.md` → `friend/m4rq.md` → `Soul/Friend/m4rq.md`
over history, and its TYPE changed from `solo:contact` to `soul:Friend`.

**Finding A — the multi-IRI split is CORRECT, not a bug.** `contact/m4rq.md` and
`Friend/m4rq.md` are different Things (different types). A query for one IRI
correctly returns only that IRI's assertions. My earlier "fragmented person /
incomplete / correctness hole" framing was my own error and is retracted. There is
no `person` node; nothing is supposed to unify these.

**Finding B — same-commit assert+retract is real, and traces to a real `.spo`
edit (NO-OP churn, not a file move).** For `Soul/Friend/m4rq.md`, commit
`bb04b87` ("B1 sweep: capitalize lowercase soul.<class>. prefixes") shows 6 ASSERT
+ 6 RETRACT of the same triples in one commit. Git ground truth — the sidecar diff
in that commit:
```
-soul.friend.email     | hasValue | m4rq@lex.local
+soul.Friend.email     | hasValue | m4rq@lex.local        (and 4 more, same shape)
```
The PREDICATE PREFIX was recased (`friend.` → `Friend.`), NOT the file path. Both
raw lines resolve to the SAME predicate IRI under the `soul:` kit namespace, so the
diff-walker emits a retract of the old raw line + an assert of the new raw line
whose RESOLVED triples are identical → a net no-op churn. This is exactly the
"resolved-vs-raw-line" caveat in BUG 1's fix-direction above: diffing raw `.spo`
lines produces spurious retract/assert when two different raw lines resolve to the
same triple. The DATA faithfully reflects a real `.spo` edit; the churn is a
consequence of comparing raw lines instead of resolved triples.

**Net of the correction:** the only real BUG-1 artifact confirmed on m4rq is the
no-op churn in Finding B (raw-line diff producing retract+assert of identical
resolved triples). The multi-IRI "fragmentation" is NOT a bug — it is correct
type-change behavior. Whether the no-op churn should be suppressed (diff resolved
triples, not raw lines) is the open rename→event modeling decision, unchanged.

---

## BUG 2 — Wikilink/slug objects resolve differently at walk-time vs now-emit

**Severity:** MEDIUM (a class of facts in the one-graph won't match the same
fact as the now-graph emits it; "now" queries diverge on these).

**Symptom (query):** `soul:source` facts exist in both the now-graph and the
one-graph, but with different OBJECTS for the same subject. Example subject
`Note/2026-04-26-claude-code-plugins-brief.md`:

- now-graph `soul:source` objects: RESOLVED IRIs
  (`soul:plugin-marketplaces.md`, `soul:discover-plugins.md`, …)
- one-graph `soul:source` object: a LITERAL STRING
  (`"Anthropic docs (plugins-reference.md, …) + observed behavior 2026-04-26"`)

**Root cause (hypothesis, needs confirmation):** `soul:source` /
`md:linksTo` objects are resolved by looking a slug/wikilink up in the file
index. The now-graph resolves against the CURRENT index; the history walk
resolves against the index as it reads historical `.spo` lines. When a link
target's filename changed over history (or a bare slug resolved to a literal in
one era and to an IRI in another), the same logical fact produces a different
OBJECT term, so the triples don't match. This is a resolver time-dependence, not
a triple-term-shape bug.

**Why it matters:** it means the one-graph's derived "now" for these facts will
never equal the now-graph's version of them — not because the model is wrong,
but because the resolver is not time-stable. Needs a decision on whether
wikilink resolution should be pinned to the commit being walked, or whether these
ambient-link facts belong in the temporal graph at all.

**Status:** hypothesis. Confirmed the objects differ (queried both graphs).
Have NOT yet traced the exact resolver branch that produces the divergence.

---

## BUG 3 — Historical `.md.spo` body-extract lines produce junk predicates

**Severity:** LOW-MEDIUM (garbage facts in the graph; not a model bug, a data
/ extractor-drift bug the spike faithfully reflects).

**Symptom (query):** the "changed over time" query surfaces predicates like:

```
soul:SOUL.md   git-lex:fm/@SOUL.md               took 14 distinct values
soul:note/w4r3z-identity.md  git-lex:fm/@note/w4r3z-identity.md   took 9 values
```

`git-lex:fm/@<filename>` is not a real predicate. It comes from an OLD
`.md.spo` body-extractor format that keyed extracted content lines by
`@<filename>`. Current `.md.spo` files use a different shape
(`md.externalLink | hasValue | …`), so this only appears for historical commits.

**Root cause:** the spike walks ALL historical `.spo` line-diffs, including the
old body-extract format, and resolves them through the current emitter — which
turns the stale `@filename`-keyed dotted key into a bogus predicate IRI. This is
**historical data drift**, already parked in the restart doc under "more rigor on
what gets written to `.spo`." The spike is honestly reflecting bad historical
data, not producing a new bug.

**Why it matters:** any full-history temporal graph will contain these junk
predicates until either (a) the historical `.spo` data is cleaned, or (b) the
walker skips/normalizes the retired `@filename` body-extract format. Decision
needed on which.

---

## BUG 4 — Malformed source `.spo` lines are dropped; no completeness accounting

**Severity:** MEDIUM (the graph does NOT fully reflect all source `.spo` data;
the amount dropped is unmeasured).

**Symptom:** a full-history spike build printed **361 loud warning/error
messages** in a single run — each one a `.spo` line whose triple (or whose
`rdf:type` triple) did not land. There are also SILENT drops (no message) on top
of that count.

**The drop paths (read from code, `emit_spo_line_nquads` in `nquad.rs` +
`onegraph_event` in `spo_events.rs`):**

| # | Condition | Behavior | Loud? |
|---|-----------|----------|-------|
| 1 | line doesn't split into exactly 3 ` \| `-delimited parts | whole line dropped (`return 0`) | silent |
| 2 | object value empty/whitespace | whole line dropped (`return 0`) | silent |
| 3 | `[[wikilink]]` in a non-`linksTo` frontmatter value | whole line dropped (`return 1`, error printed) | LOUD |
| 4 | comma-split multi-value: an individual empty sub-value | that value skipped (`continue`) | silent |
| 5 | ontology class-casing mismatch (e.g. `soul.decision` vs `soul.Decision`) | the `rdf:type` triple is skipped for that doc | LOUD (warning) |
| 6 | spike-side: resolved S, P, or O is empty | event dropped (`return None`) | silent |

Most of the 361 loud messages are #5 (casing mismatch → type triple skipped).

**Why it matters:** for a temporal knowledge graph you need to know completeness —
"how many source facts exist across history, how many landed, how many dropped
and why." Right now the walker has `events_seen` (3355) and `events_emitted`
(3661) counters, but those don't cleanly answer that question: one line can emit
MULTIPLE triples (comma-split multi-values inflate `emitted`), and dropped lines
aren't separately counted by reason. So the two numbers cannot be reconciled into
a "N lines in, M facts out, K dropped (broken down by cause)" statement.

**Scope note:** these drop paths live in the SHARED emitter `emit_spo_line_nquads`,
which is also called by the now-graph builder (`generate_frontmatter_nquads`, used
by `sync`), the history walker, `history-verify`, AND `git lex query` (which
builds a fresh in-memory now-view from the working tree via
`generate_frontmatter_nquads` on every call). So this is NOT spike-specific — the
same malformed-line dropping affects `git lex query` output today. It predates the
spike; the spike just surfaced it while querying for completeness.

**Fix direction (NOT applied):** decide (a) which of the silent drops should be
loud, (b) whether casing-mismatch type-skip (#5) should hard-fail or auto-correct,
and (c) add a completeness ledger (lines-in / facts-out / dropped-by-reason) so a
build can be trusted as complete. All three are decisions, not code defaults.

---

## Note: "latest state" query orders by authoredDate, not topological commit order

**Not a bug in the data — a precision caveat on the LATEST-STATE query.**

The agreed definition of "now/latest" (session-state doc, 2026-07-19) is: *per
exact triple, the most-recent event by commit order is an assertedIn.* The
working latest-state query implements "most-recent" by comparing the events'
commits on `git:authoredDate`:

```sparql
SELECT ?s ?p ?o WHERE {
  GRAPH <…/NamedGraph/one> { ?ra rdf:reifies <<( ?s ?p ?o )>> . ?ra git-lex:assertedIn ?ca }
  GRAPH ?ga { ?ca git:authoredDate ?da }
  FILTER NOT EXISTS {
    GRAPH <…/NamedGraph/one> { ?rr rdf:reifies <<( ?s ?p ?o )>> . ?rr git-lex:retractedIn ?cr }
    GRAPH ?gr { ?cr git:authoredDate ?dr }
    FILTER(?dr >= ?da)
  }
}
```

On the W4R3Z copy this returns **1003 live facts** and verified correct on a
spot-check (SOUL.md's retired `gitEmail "w4r3z@lex.local"` is correctly ABSENT;
current role/soulEmail/soulId/substrate are present).

**The caveat:** `authoredDate` is NOT the same as topological commit order. The
build ITSELF walks commits in true topo order (`Revwalk` `Sort::TOPOLOGICAL |
REVERSE`), which is correct. But this QUERY re-derives "most recent" from
`authoredDate` timestamps, which can (a) tie when two commits share a second, and
(b) mis-order on rebased/amended/cherry-picked commits where the author date does
not match graph position. For linear soul-repo history the two agree, so the 1003
is right here — but the query is not rigorous in general.

**Options to record (decision, not applied):** either (a) materialize a
monotonic commit-ordinal into the graph at build time (the walker already visits
in topo order, so it could stamp an integer index per commit) and order by that,
or (b) accept authoredDate as good-enough and document the rebase/amend caveat.
Also note this query is the naive-report's counterpart: the spike's built-in
report used "asserted AND never retracted at all" (784), which WRONGLY drops
re-asserted facts; this authoredDate query (1003) is the correct definition and
the 219-fact difference is exactly the assert→retract→assert facts the report
mislabels as dead.

---

## Open design question — commit data lives in a SECOND graph, joined by IRI

**Not a bug — a shape decision to surface, not decide.**

The `one` graph stores each commit ONLY as an IRI: the object of `assertedIn` /
`retractedIn`. It holds ZERO triples describing the commit itself (verified: a
`?p ?o` query on a commit IRI inside `<NamedGraph/one>` returns nothing).

The actual commit records live in a SEPARATE graph, `<NamedGraph/commits>`,
produced by `generate_git_nquads()` (the command-faithful `git:` producer, NOT
the spike). There, each `git:Commit` carries `git:hexsha`, `git:message`,
`git:author`/`git:committer` → `git:Actor`, `git:authoredDate`,
`git:committedDate`, `git:parent`, and `git:changed` → Changeset nodes.

So the current shape is **two graphs joined by the shared commit IRI**:
- `<one>`  — temporal fact layer (references commits by IRI only)
- `<commits>` — git machinery layer (the real commit data)

**Consequence:** the `one` graph is self-contained for "what was asserted/retracted
and in which commit-IRI," but any query needing commit AUTHOR/DATE/MESSAGE — e.g.
the latest-state ordering query, which reads `?commit git:authoredDate ?d` — must
ALSO read `<commits>`. A consumer given only the `one` graph cannot order events
or attribute them to an author/date.

**The question (for Rob, not decided):** is two-graphs-joined-by-IRI the intended
final shape, or should the commit data (or at least the fields the temporal layer
needs to function, like a commit ordinal / date) be folded INTO the one graph so
it is self-contained? Trade-off: folding duplicates git-machinery data already in
`<commits>` (and risks drift), but keeping them separate means the one graph is
not independently queryable for "when/by-whom." No change made; flagging the fork.

---

## FINDING — git2 ontology authored but NOT implemented; commit data still uses old `git:` slop

**Severity:** MEDIUM (pre-existing, NOT introduced by the spike; the spike surfaced
it because the one-graph joins to the commit layer).

**What was expected:** the git2-model redesign was supposed to make the git
machinery layer mirror the git2 LIBRARY object model under the `git2:` namespace
(`git2:Commit`, `git2:Signature`, `git2:when`, `git2:IndexEntry`, etc.). Rob's
recollection: an entire night was spent developing the `git2:` namespace intended
for `git lex query`.

**What actually shipped:** only the ONTOLOGY was authored. The kit-base has
`ontology/git-lex/git2/git2.ttl` (trip, commits `6453793` + `8d213c2`) declaring
the full `git2:` vocabulary (git2:Commit, git2:Signature, git2:author,
git2:committer, git2:when, git2:IndexEntry, git2:path, git2:BlameHunk, …). But
**NO git-lex code emits `git2:`.** Verified:
- `grep` for an emitted `ontology/git-lex/git2` / `git2:` namespace across `src/`
  → ZERO hits.
- no branch (incl. remotes), no stash, no reflog entry, no dangling commit
  contains a git2-emitter change.
- `generate_git_nquads()` — the sole commit-layer producer — still shells out to
  git COMMANDS (`git log`, `git branch`, `git tag`, `git ls-tree`) and emits the
  OLD command-faithful `git:` namespace.

**The old `git:` vocab still in production** (30 predicates emitted by
`generate_git_nquads`): `git:Commit git:hexsha git:author git:committer
git:authoredDate git:committedDate git:message git:parent git:Actor git:actorName
git:email git:changed git:Changeset git:changeType git:Blob git:blobHash git:path
git:Branch git:Tag git:shortName git:Repo git:genesisSha git:blamedAuthor …`.

**Where this bites the one-graph:** the one graph's `assertedIn`/`retractedIn`
objects point at `git:Commit` IRIs, and latest-state ordering reads
`git:authoredDate` — i.e. the one-graph is currently coupled to the OLD `git:`
commit layer. If/when the producer moves to `git2:`, the one-graph's commit IRIs
and the ordering predicate change with it.

**Status:** this is a gap between intent (git2 model) and shipped code (git:
producer). The redesign landed as ONTOLOGY + design decisions, not as emitter
code. Possible causes (undetermined): the emitter was planned/declared "done" but
never written, or written in a working tree that was reset before commit. Either
way the current, verifiable state is: **git2.ttl exists, no code uses it, commit
data is still old `git:` triples.**

**Fix direction (NOT applied):** re-implement `generate_git_nquads` (and blame)
to read via the git2 LIBRARY and emit `git2:` per git2.ttl — the actual work that
was intended. This is its own task, separate from the one-graph; recording it here
because the one-graph rides on top of the commit layer and inherits whichever
namespace it uses.

---

## FINDING — one graph carries the type assertion, NOT the document-creation event

**Severity:** MEDIUM (a whole class of activity — file create/modify/delete — is
absent from the one graph; "all activity for this doc" is incomplete).

**What the one graph HAS for a document** (verified — full activity log for
`Journal/2026-07-18-day-52.md`, joined to commits):

| when | kind | author | property | value |
|------|------|--------|----------|-------|
| 2026-07-19 14:08 | ASSERT | W4R3Z | rdf:type | soul:Journal |
| 2026-07-19 14:08 | ASSERT | W4R3Z | md:linksTo | feedback_never_declare_settled |
| 2026-07-19 14:08 | ASSERT | W4R3Z | md:linksTo | feedback_dedup_hides_errors |
| 2026-07-19 14:08 | ASSERT | W4R3Z | soul:earthDate | 2026-07-18 |
| 2026-07-19 14:08 | ASSERT | W4R3Z | soul:emojimood | 🐺🔬🧭 |
| 2026-07-19 14:08 | ASSERT | W4R3Z | soul:soulDay | 52 |

So the closest thing to "this entity exists" is the `rdf:type soul:Journal`
assertion, which IS in the one graph and IS tied to a commit (author + date via
the join). Good.

**What the one graph does NOT have:** the DOCUMENT-CREATION event — "the file
`Soul/Journal/2026-07-18-day-52.md` was ADDED to the repo in commit X." That is a
git FILE-level fact, and it is NOT the same as the type assertion:
- `rdf:type soul:Journal` = a property derived from the doc's frontmatter.
- "file added" = a git changeset event about the path's existence.

**Where the creation event actually lives:** the separate `<NamedGraph/changeset/<sha>>`
graph (produced by `generate_git_nquads`), e.g.:
```
Changeset/<sha>/Soul/Journal/2026-07-18-day-52.md
    git:changeType "added"
    git:path       "Soul/Journal/2026-07-18-day-52.md"
```
This is UNLINKED to the one graph — the one graph never references the changeset
node, and its walker only emits `.spo`-derived facts (frontmatter + wikilinks +
type), never file-lifecycle events.

**Consequence:** "show me ALL activity for this document" cannot be answered from
the one graph alone. It returns the frontmatter/type/link assert-retract history,
but omits when the file was created, modified as a file, renamed, or deleted. A
complete activity view would need the one graph JOINED to the changeset graph on
the doc path (and note: changeset keys by PATH string, one graph keys by the
stable Thing IRI — those must be reconciled to join, which interacts with the
rename/Thing-identity issue in BUG 1).

**The query used** (one graph events joined to commit author/date — no git
passthrough, all in oxigraph):
```sparql
SELECT ?when ?kind ?author ?p ?o WHERE {
  GRAPH <…/one> {
    { ?r rdf:reifies <<( <DOC> ?p ?o )>> . ?r git-lex:assertedIn  ?c . BIND('ASSERT'  AS ?kind) }
    UNION
    { ?r rdf:reifies <<( <DOC> ?p ?o )>> . ?r git-lex:retractedIn ?c . BIND('RETRACT' AS ?kind) }
  }
  GRAPH <…/commits> { ?c git:authoredDate ?when . OPTIONAL { ?c git:author ?a . ?a git:actorName ?author } }
} ORDER BY ?when ?p
```

**Decision (not made):** should document-lifecycle (created/modified/renamed/
deleted, from the changeset layer) be represented IN the one graph as first-class
temporal events, or stay in the changeset graph and be joined on demand? Either
way "all activity" is currently a two-graph question, and the join key differs
(path vs Thing IRI).

---

## PLANNED REMOVAL — delete the history-graph AND sync-graph code (superseded by the one graph)

**Rob's direction (this session):** once the one graph is the temporal model,
the OLD history-graph and sync-graph code should be **completely removed** — they
won't be needed. Recording the exact surface so the removal is deliberate and
doesn't strand callers.

**Why they're superseded:** both encode the SAME information the one graph does —
assert/retract events tied to commits — but in the three undeclared cowboy
vocabularies (`spo:addedIn` / `spo:removedIn` / `spo:inFile`, `git:Annotation` /
`commitId` / `retracted`, `spo:lastHistorySync`). The `/sync/<sha>` graph is a
per-commit `.spo` line-DELTA (new assertions + retractions vs the previous state)
— structurally identical to the one graph's per-triple assert/retract events,
just keyed by sidecar line and stored per-commit-graph. The one graph replaces
both with one graph + declared vocab.

**Code to remove (git-lex, verified locations at 7660930):**
- `sync_history_phase()` (main.rs ~2303) + its call site (main.rs ~2254).
- `build_history_on_sync()` (main.rs ~2626) + the `.lex/repo.yml` switch + the
  README/scaffold line documenting it (main.rs ~443).
- `HistoryVerify` command variant + `cmd_history_verify()` (main.rs ~2908 / 3386).
- `history_walk_engine()`, `history_annotation()` (spo_events.rs) and the
  `spo:addedIn/removedIn/inFile` emission (spo_events.rs ~955–976).
- The `lastHistorySync` marker read/write (spo_events.rs ~1506; main.rs marker
  query in sync).
- The per-commit `/sync/<sha>` graph builder (main.rs ~2061+), the `git:Annotation`
  sync-diff emission (main.rs ~2164), and the sync-graph enumeration/keep logic
  that treats `NamedGraph/sync/` specially (main.rs ~1869, 1924, 1975, 2266).
- The three undeclared vocab namespaces (`ontology/spo/*`) — 9 references in src.

**Removal caveats (so it doesn't break other things):**
1. `sync_history_phase` and `history_walk_engine` are ONLY reached when
   `build_history_on_sync: true` (OFF by default) — so removing the history path
   is low-blast-radius. The `/sync/<sha>` DELTA path, by contrast, runs on EVERY
   `sync` and is the store's persistent artifact today; removing it means the one
   graph MUST be built by sync first (the spike is a separate command right now).
   Sequencing: wire the one graph into `sync`, verify parity, THEN delete the
   sync/history builders — not before.
2. `cmd_history_verify` is the equivalence checker (history == now). Its intent
   (does the temporal layer faithfully reconstruct now?) is still useful — the
   one graph wants its OWN verify (derived-now == working-tree-now). Don't just
   delete the idea; port the check to the one graph.
3. The one graph is still a spike COMMAND (`spike-onegraph`), not wired into
   `sync`. Removal of the old builders is gated on the one graph becoming the
   sync-time producer. Until then, deleting the sync-graph builder would leave
   sync with no temporal output at all.
4. This is a SEPARATE task from the current spike/triage work; logging here so it
   is not lost. Removal is Rob-directed but sequence-sensitive per the above.

---

## Cross-cutting note: base-fact assertion (Option A vs B)

Not a bug, a spec-conformance gap worth recording. The **committed** spike
(`7660930`) emits **Option A** (reified events only, NO standalone base fact).
The agreed Turtle shape (Rob's example) is **Option B** — the base fact asserted
standalone (`s p o .`) PLUS the reified events, so "what is true now" is a plain
`?s ?p ?o` query. The committed spike therefore cannot answer "now" as a plain
triple query; it forces every reader through the reification. (An uncommitted
working-tree edit added the standalone base fact, but per the no-half-baked-fixes
instruction it is listed below as an unverified attempt, not adopted here.)

---

## Uncommitted edits present in the working tree (unverified — likely revert)

Made this session mid-investigation, then halted. NOT reviewed, NOT approved,
should probably be reverted before a real fix so they don't mask bugs:

1. `onegraph_annotation` (→ renamed `onegraph_event`): added the standalone base
   fact (Option B) + renamed the reifier IRI segment `onegraph-ann/` → `reifier/`.
2. `onegraph_walk_engine`: rename block changed from replay-all-lines to a raw
   old-vs-new line set-diff (an attempted BUG 1 patch — this is the "coding
   around it" Rob stopped; it has NOT been evaluated against BUG 2's
   resolved-vs-raw-line interaction).

Recommendation: `git checkout -- src/main.rs src/spo_events.rs` in the git-lex
repo to return to the clean committed spike before any real fix, so fixes are
made deliberately and don't inherit these unreviewed changes.
