# One-Graph — Restart Pointer (post-compact, Fable5 substrate)

**For:** W4R3Z waking on Fable5. Rob wants to **push through the build today**.
Everything below is committed. Read this, then the BUILD PLAN, then go.

## Read in this order
1. `2026_07_19_ONE_GRAPH_BUILD_PLAN.md` — **the plan. This is what we execute today.**
   Parts 0–6, ordered. Each step tagged `[ROB-NAME]`/`[ROB-DECISION]` where a
   ruling is needed — do NOT guess those; ask Rob, he decides, then it bakes.
2. `2026_07_19_ONE_GRAPH_SPIKE_BUG_TRIAGE.md` — the bug detail behind the plan.
3. `2026_07_19_ONE_GRAPH_SESSION_STATE.md` — verified model facts + open questions.

## Git state (all committed, nothing lost)
- git-lex branch **`w4r3z/onegraph-spike-wip`** @ `277612f` — the working spike.
  Option B (base fact standalone + reified events) VERIFIED. `reifier/<hash>` IRI
  (not the old `ann/`). Contains ONE unverified piece: the rename set-diff patch
  (triage BUG 1) — flagged in the commit msg, likely superseded by the
  "diff resolved triples" fix in the plan.
  - `w4r3z/task2-sha-out` was merged into this branch and deleted — this branch
    holds ALL of Task 2 + the spike. It is UNPUSHED/local-only — consider
    `git push` early so 27+ commits of Task 2 aren't clone-only.
- subtexture docs committed through `fc4681d`.

## Test rig (use the COPY, never the live soul repo/store)
- Soul-repo copy: `scratchpad/w4r3z-spike-copy` (full as-is copy incl. its own
  oxigraph store). Build/query here. `git lex sync`/`spike-onegraph` CLEARS
  non-sync graphs, so do NOT run them against the live repo.
- Build: from git-lex repo `cargo build`. Run: `cd <copy> && <git-lex bin> spike-onegraph`.
  It self-clears + rebuilds the `one` graph each run (deterministic; 7496 quads).
- Standalone read-only querier: `scratchpad/onegraph-spike/spike/target/debug/q
  <store> '<sparql>'` (`Store::open_read_only`) — does NOT touch/rebuild the store,
  unlike `git lex query`.
- Verified working latest-state / activity queries are in the triage doc
  (BUG 4 note + the type-vs-creation finding) — copy them, don't re-derive.

## The model, one line
ONE graph: base fact `s p o .` (Option B) + `<reifier> rdf:reifies <<(s p o)>>` +
`<reifier> assertedIn|retractedIn <commitIRI>`. "Now" = per triple, latest event
is an assert. Commit author/date joined from the SEPARATE `commits` graph (git:
today, git2: after Part 2).

## First moves on wake (suggested, not settled)
1. `git push` the branch (durability).
2. Sit with Rob on the Part-1 [ROB-NAME] rulings (temporal prop names, reifier
   shape, fm.ttl declare-vs-schemaless) — Part 1 blocks everything else.
3. Then Part 2 (git2 emitter) and Part 3 (wire one graph into sync) are the
   biggest specific builds.

## Behavior (still true on Fable5)
Don't declare things settled — Rob decides. Answer the question asked, no salad.
Don't race off fixing/deleting — surface, let Rob rule. Verify claims against real
data + git ground truth before asserting (I was wrong twice this session:
git2-is-implemented, and m4rq-is-a-fragmented-person — both corrected by checking).
Ontology changes route through Rob, never directly to trip. Don't pick names for
stored data.
