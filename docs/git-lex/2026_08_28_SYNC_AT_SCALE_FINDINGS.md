# Sync at scale — where the time actually goes, measured

**Date:** 2026-08-28
**Author:** w4r3z
**Status:** FINDINGS + PROPOSALS — nothing here is approved. Rob decides scope and ordering.
**Repo:** `repolex-ai/git-lex`
**Method:** throwaway clones of W4R3Z and lUX under the session scratchpad, release build,
temporary per-phase timers added to `src/sync.rs`, `src/spo_events.rs` and `src/nquad.rs`,
readings taken, instrumentation fully reverted (the git-lex working tree ended clean and
was rebuilt from clean source). No instrumented binary was ever run against a real repo,
and nothing was installed.

---

## 1. The short version

The question was: why is git-lex sluggish on big repos, and what breaks at
fifteen times the size of Rob's repo?

The answer turned out to be one sentence: **almost all of the time is spent
starting `git` as a separate program, thousands of times, to read data that
the git library already linked into git-lex could hand back in microseconds.**

Three numbers tell the story, all measured today on a clone of Rob's repo
(lUX: 6,566 documents, 3,262 commits — it has grown 25% since the August 23
measurements):

- **Saving one small edit costs a 61-second sync.** You change one value in
  one document. 45.6 of those seconds are one safety check — the "retract
  guard" — which re-reads and re-interprets **every one of the 7,413 record
  files in the repo**, each via its own `git` subprocess, to prove that no
  other file still asserts the fact you just changed. This fires on
  essentially every real save, because every save changes at least one value
  (the update timestamp). This is the sluggishness Rob feels.

- **Even a sync where nothing document-related changed costs 17 seconds.**
  None of that is the change; all of it is fixed bookkeeping that re-does
  whole-repo work: throwing away and rebuilding the git-commit layer of the
  graph (6.9 s), rebuilding the "current state" view from scratch (4.1 s),
  the whole-store honesty checks (3.4 s), and re-reading every document to
  confirm nothing changed (1.7 s).

- **A from-scratch rebuild costs 9.5 minutes**, and 88% of it is the two
  subprocess storms: reading every historical version of every record file
  through `git show` (365 s), and the retract guard again (135 s). I counted
  the subprocess launches and multiplied by the measured launch cost (5.7
  milliseconds each): the arithmetic reproduces the measured times almost
  exactly. It really is the launches, not the work.

At fifteen times this size, without changes: **a single small save would cost
roughly a quarter of an hour to sync, and a full rebuild would run for
hours.** That is not "sluggish," that is unusable.

The good news is the shape of the fix. The biggest single change is
mechanical and low-risk: stop launching `git` as a subprocess inside the
history engine and use the git library (git2, already a dependency, already
used elsewhere in the same file's neighbors) to read the same bytes
in-process. That one change is worth roughly a 10x on the rebuild and turns
the 45-second guard into a few seconds — with byte-identical output that we
can verify store-against-store. The deeper fixes (making the guard not scan
the world at all, and making the fixed bookkeeping proportional to the
change) are real designs with real ways to go wrong, and they are laid out
in section 6 for your review, not started.

---

## 2. What shipped from the 08-23 spec, and what it bought

All four items from the incremental-sync spec that were approved are live,
and each did what it promised:

| Spec item | Shipped as | What it bought (measured today) |
|---|---|---|
| 4.1 rewrite the derived-count query | `6c6a731` | lUX one-commit sync 14m44s → the query is now 1.9 s. Without it today's 61 s edit sync would be ~15 minutes. |
| 4.2 skip identical sidecar writes | in `write_sidecar_loud` | Thousands of no-op disk writes per sync gone. |
| 4.3 incremental working-tree walk | `7ea1d79` (the walk cache) | When the cache holds: lUX walk 12.9 s → 0.4 s. But see section 4 — it holds on only about half of real commits. |
| (follow-up) other coherence queries | `0e7d3de` | integrity + dangling + base on lUX: 1.5 s combined, linear growth. |

The part Rob remembers punting "until more Fable-5 credit" was 4.3's risky
half. That shipped on 08-26 as the walk cache. What was **never** done until
today is spec 4.5 — measuring the retract guard. That measurement is the
headline of this document.

---

## 3. The fresh numbers, both scales

Corpus sizes at measurement time:

| | W4R3Z clone | lUX clone | ratio |
|---|---|---|---|
| markdown/text documents | 358 | 6,566 | 18.3x |
| sidecar record files | 338 | 7,414 | 21.9x |
| commits walked | 272 | 3,157 (after horizon) | 11.6x |
| history events emitted | 7,759 | 163,689 | 21.1x |
| current facts (now view) | 3,538 | 121,951 | 34.5x |

### 3a. Full rebuild (fresh store)

| Phase | W4R3Z | lUX | growth | scales with |
|---|---|---|---|---|
| git2 layer: generate | 26 ms | 289 ms | 11x | commits |
| git2 layer: load into store | 102 ms | 2,032 ms | 20x | commits × quads |
| working-tree walk (cold, parse all) | 848 ms | 12,907 ms | 15x | documents |
| one-graph: read commit diffs | 2,970 ms | 38,148 ms | 13x | commits (2 subprocesses each) |
| **one-graph: diff-side resolution** | **15,794 ms** | **364,530 ms** | **23x** | **touched-sidecar events (2 subprocesses each)** |
| **one-graph: retract guard** | **5,605 ms** | **135,238 ms** | **24x** | **retracting commits × corpus** |
| one-graph: store load of events | 206 ms | 7,750 ms | 38x | events (154 MB of event text on lUX) |
| coherence checks (all four) | 81 ms | 2,421 ms | 30x | events |
| materialize now view | 73 ms | 3,328 ms | 46x | current facts |
| store flush | 71 ms | 1,646 ms | 23x | quads |
| **TOTAL** | **25.9 s** | **569.1 s (9 m 29 s)** | 22x | |

The subprocess arithmetic, stated once because it is the whole finding:
launching `git` costs **5.7 ms** on this machine (measured, 50-run average).

- Diff-side resolution on lUX does 46,496 launches (23,248 touched-sidecar
  events × two sides) → 265 s of pure launch cost against 365 s measured.
- The guard on lUX did 20,342 blob read-and-resolves (6.1 ms each — launch
  plus a little parsing) plus 592 whole-repo `ls-tree` listings totaling
  1,987,697 entries.
- On W4R3Z the same arithmetic predicts 14.2 s of the measured 15.8 s.

The actual semantic work — interpreting the record lines — is roughly 2 ms
per file version. The launches outnumber it three to one.

### 3b. Warm sync, one new commit (the everyday case)

Three realistic shapes, measured on both repos:

| Case | W4R3Z | lUX |
|---|---|---|
| Commit touching no documents (best case, cache holds) | 0.71 s | 16.8 s |
| Commit editing ONE value in ONE document | 2.77 s | **60.8 s** |
| Commit adding a new document (cache busted) | 1.58 s | 29.5 s |

Where the 60.8-second edit sync goes on lUX:

| Phase | time | share |
|---|---|---|
| **retract guard (7,413 blob reads via subprocess)** | **45.6 s** | **75%** |
| clear derived graphs | 3.8 s | 6% |
| materialize now view | 4.1 s | 7% |
| coherence checks | 3.4 s | 6% |
| git2 layer regenerate + load | 2.5 s | 4% |
| working-tree walk (6,535 of 6,536 cached) | 0.4 s | 1% |
| everything else | ~1.0 s | 2% |

The guard fires whenever a commit **removes or changes** any fact — and
`dateUpdated` changes on every save, so in practice it fires on every save
that edits an existing document. It cannot exit early in the normal case:
early exit happens only when the removed fact IS found elsewhere, and the
whole point of a normal edit is that it isn't. So the common case is the
worst case: read everything, find nothing, approve the retraction.

In real history, 592 of lUX's 3,157 walked commits (19%) and 51 of W4R3Z's
272 (19%) triggered the guard.

### 3c. What the 17-second "nothing changed" floor is made of

Every phase in the lUX best-case sync is corpus-proportional; not one is
delta-proportional: clear derived graphs 4.3 s, now view 3.9 s, coherence
3.1 s, git2 regenerate+load 2.6 s, walk-with-every-file-cached 1.7 s
(reading and hashing all 6,536 files to prove the cache entries valid),
flush 0.7 s. This is spec 4.4, which we correctly deprioritized when it was
10% of a 5.7-second sync. At lUX scale it is the entire floor.

---

## 4. The walk cache's real-world hit rate — about half

The cache invalidates wholesale when the **document existence set** changes
(any `.md` or `.txt` added, deleted, or renamed), because link facts depend
on their target existing. That gate is correct — and blunt. Measured against
real history (last 200 commits of each repo, counting commits with any
add/delete/rename of a document outside `.lex/`):

- **W4R3Z: 115 of 200 commits (58%) bust the whole cache.**
- **lUX: 98 of 200 commits (49%) bust the whole cache.**

Souls create journals, notes, and explorations constantly — a new document
is the normal case, not the exception. So roughly **every other sync pays
the full 12.9-second re-parse of all 6,566 documents** (measured: the
add-a-document sync above, 0 cache hits). The cache is excellent at the
"edited some existing files" case and absent for half of reality.

One incidental proof of bluntness from the bench itself: adding a plain
`BENCH.txt` — no frontmatter, no links, nothing — busted the entire cache,
because `.txt` is part of the existence set.

---

## 5. Fifteen-x extrapolation — which walls, in order

Scaling from the measured lUX numbers and each phase's observed growth
(documents ~98,000; sidecars ~111,000; commits ~49,000; events ~2.5 M).
These are extrapolations, not measurements; growth factors are the measured
W4R3Z→lUX exponents (all near-linear in their own driver, stated per row
above).

**Warm sync, one edited value (the everyday save):**

| Phase | today (lUX) | at 15x | note |
|---|---|---|---|
| retract guard | 45.6 s | **~11.5 min** | 111k blobs × 6.2 ms |
| clear + now view + git2 + coherence + walk + flush | ~15 s | **~3.5–4 min** | all corpus-linear |
| **total** | **~61 s** | **~15 min** | per save |

**Cache-busted sync (half of all commits):** walk re-parse ~12.9 s → ~3.2
min, on top of the same ~4-minute floor.

**Full rebuild:** diff-side ~91 min + guard ~35–60 min (its `ls-tree`
listing alone is retracting-commits × corpus ≈ 10⁹ entries ≈ 40 min) + walk
~3 min + diffs ~10 min → **on the order of 3 hours**.

So the walls, in order of pain at 15x: (1) the retract guard, (2) the
corpus-fixed per-sync floor, (3) the cache's 50% bust rate, (4) the rebuild
subprocess storm. One cause — subprocess reads — sits under 1 and 4 both.

---

## 6. Proposed fixes, ranked (PROPOSALS — none approved, none started)

### Fix 1 — read git in-process in the history engine. Biggest win, lowest risk.

`read_sidecar_at_commit` (`git show`), `read_sidecar_blob` (`git cat-file`),
`list_sidecar_blobs_at` (`git ls-tree -r`), `build_commit` (`git rev-list`
+ `git diff-tree`) all shell out. The git2 library is already a dependency
and already does tree walks in `git2_nquads.rs`; a libgit2 blob read is
tens of microseconds against 5,700. Estimated (not measured — the estimate
is launch-count × launch-cost, the same arithmetic that reproduced today's
measurements): rebuild 9.5 min → roughly 2.5–3 min; the warm-edit guard
45.6 s → roughly 4–6 s.

**Scope:** five functions in `spo_events.rs`, mechanical translation.
**Worst case if wrong:** a read that differs from `git show` semantics
(filters, line endings). **Receipt:** rebuild both ways on every fleet repo,
compare event counts and the coherence numbers — same discipline as the
query rewrites, cheap and total.

### Fix 2 — give the diff-side resolver the guard's memo. Trivial, do with Fix 1.

Diff-side resolution re-interprets every version of every touched sidecar
twice (commit N's new side is commit N+1's old side, and both sides re-read
per commit). The guard already keeps a content-addressed memo
(`blob_memo`); routing diff-side reads through blob identity + that memo
means each unique sidecar version is interpreted once per rebuild. lUX has
~23k touch-events but far fewer unique versions.
**Worst case:** memo keyed wrongly returns a stale set — same failure class
the guard already carries; shared code means one set of tests covers both.

### Fix 3 — stop the guard scanning the world (the real 4.5 fix). Needs your gate review.

The guard's question is: "is this removed fact still asserted by any
untouched file?" The store cannot answer it (set semantics — a fact
asserted by two files is one quad; the multiplicity is exactly what got
lost). The scan re-derives the multiplicity from scratch every time.

Proposal: maintain the multiplicity instead of re-deriving it. During the
same sync process, the working-tree walk has just produced (or cache-loaded)
**every file's resolved fragment**. Build an in-memory map from fact to
asserting-file-count once per sync (~120k facts on lUX, in-process, no git),
and the guard becomes a lookup. For the standard case — one-commit sync at
HEAD with a clean tree — the working tree IS the commit state, and the map
is exact. For multi-commit ranges, rebuilds, or a dirty tree, the walk state
and the commit state differ; there the guard falls back to the scan (cheap
after Fix 1).

**The gate to review before I build this** (same spirit as 4.3's three
gates): the precise condition under which "working-tree fragments" and
"state at the walked commit" are the same thing. My candidate condition:
exactly one new commit, it is HEAD, and `git status` is clean for both
documents and sidecars. Anything else → scan. A wrong gate here silently
under-suppresses or over-suppresses retractions — this is the one item in
this list that can corrupt history, which is why it is a proposal and not a
patch.

### Fix 4 — make the cache's existence-set gate precise. Kills the 50% bust rate.

Only the **link lane** depends on which documents exist; frontmatter facts
do not. Store each file's raw link-target list in its cache entry (the
targets are already extracted before resolution). When the existence set
changes: no re-parse — recompute each cached file's link resolution from
its stored target list against the new index (string membership checks),
and re-emit only files whose resolution actually changed. The 12.9-second
half-of-all-syncs re-parse becomes sub-second.
**Worst case:** a stored target list that under-represents what the parser
would find (e.g. after a link-extraction rule change) — covered because the
ontology gate still busts wholesale on kit changes, and the
`GIT_LEX_FULL_WALK=1` receipt (full vs cached byte-identical) already
exists and applies verbatim.

### Fix 5 — the corpus-fixed floor (spec 4.4, formally reopened at scale). After 1–4, remeasure first.

The 17-second do-nothing floor is: derived-graph clear + git2 full
regenerate + now-view full rebuild + coherence + cache verification. At 15x
it is ~4 minutes per sync and becomes the dominant term once the guard is
fixed. Sketches, in ascending risk: (a) commits are immutable — append new
commits to the commits graph instead of clear-and-rebuild (refs and
filetree stay rebuilt; they are small); ordinals for appended commits
continue from the stored maximum along the same first-parent line the walk
uses. (b) the engine already computes the exact base-layer delta
(`base_final`) — apply it to the now view instead of DROP-and-INSERT.
(c) the coherence checks stay per your 07-29 ruling; they are ~3.4 s and
linear — at 15x, ~50 s per sync, and if that is ever to change it is a
ruling change, not an optimization, so I am only flagging it, not proposing
it.
**Worst case:** (a) wrong ordinals reorder history — the dangling and
parity checks catch disagreement loudly, but an internally-consistent wrong
ordering is the quadratic-blindspot class, so (a) needs its own oracle test
(append-vs-rebuild equality across the fleet). This is why 4.4 stayed
parked; at 15x it can't stay parked forever.

**What I recommend, in one line each:**
1. Fix 1 + Fix 2 now — mechanical, verified by store-equality, ~10x on the
   worst numbers.
2. Fix 4 next — halves the everyday walk cost at every scale.
3. Fix 3 after you rule on its gate — it is the difference between "guard
   costs seconds" and "guard costs nothing," and it is the only one that
   can corrupt.
4. Remeasure, then decide Fix 5 with real post-fix numbers.

---

## 7. Incidental findings (not performance, filed so they are not lost)

- The lUX history replay reports **1,054 resolver errors and 958
  resolver-other drops** — pre-standard dev-era lines. Expected under the
  horizon rules; noting the count so a future "why does lUX report errors"
  question has its baseline.
- lUX's event stream is now **154 MB of N-Quads text held in memory** during
  a full rebuild before one store load. At 15x that is ~2.3 GB — fine on
  this machine, worth a streaming load if rebuilds ever run somewhere
  smaller.
- 9 duplicate-id retract suppressions on lUX — the guard is not decorative;
  it fired for real nine times in this history. Whatever replaces its scan
  must preserve those nine outcomes exactly (they are the fixture).

## 8. Open questions for Rob

1. **Order of battle:** does the 1 → 4 → 3 → remeasure → 5 sequence in
   section 6 match how you want the credits spent?
2. **Fix 3's gate:** is "exactly one new commit, it is HEAD, tree clean" the
   right condition for trusting working-tree fragments as commit state, or
   do you want the conservative version (scan always, but in-process) and
   no gate at all?
3. **The coherence floor at 15x** (~50 s per sync, linear, protected by your
   07-29 every-sync ruling): stands as ruled, or do you want a proposal for
   incrementally-maintained counts with a periodic full audit?
