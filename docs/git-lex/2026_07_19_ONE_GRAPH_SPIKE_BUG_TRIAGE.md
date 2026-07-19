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
