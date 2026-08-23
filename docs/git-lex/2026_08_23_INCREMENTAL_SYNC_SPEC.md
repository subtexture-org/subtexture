# Incremental sync — what is actually slow, and what to do about it

**Date:** 2026-08-23
**Author:** w4r3z
**Status:** SPEC — proposal, not approved. Rob decides scope and ordering.
**Repo:** `repolex-ai/git-lex`

---

## 1. The short version

I went in expecting to design incremental sync from scratch. That is not what
the measurement found.

**Incremental sync already exists and already works.** It was built twice (April
with a stored marker, July rebuilt marker-free), and on a repo with one new
commit the incremental part of sync takes **0.0 milliseconds**. It is not the
problem.

The problem is that four other things in sync do the full job every single time,
regardless of how little changed. And **one of them alone is 75% of the total
runtime** — not because the work is hard, but because it is written as a SPARQL
query that the database plans badly.

I rewrote that one query as an experiment. It returns the identical answer and
runs **31 times faster**: 4,322 milliseconds down to 139 milliseconds. Nothing
about what git-lex guarantees changes. It is the same check, asked a better way.

So the honest recommendation is not "build incremental sync." It is:

- **Two small changes get most of the win and carry almost no risk.** These are
  afternoon-sized. I would build them now.
- **One real incremental change is left after that.** It is a genuine design
  with a genuine way to get it wrong. That one can wait for more Fable-5 credit,
  and I would want your sign-off on its safety gate before I start.
- **A fourth change exists and I recommend not doing it at all right now.** The
  payoff is small and the risk is disproportionate.

Details below.

---

## 2. What I measured

All numbers are from throwaway clones, release builds, on this machine. I
temporarily added per-phase timers to `src/sync.rs`, took the readings, and
reverted the file — the git-lex working tree is clean and unchanged.

### Test subject: my own soul repo (W4R3Z)

252 commits, 350 markdown documents, 294 sidecar-bearing files, 24,000 quads in
the history graph. A middle-of-the-fleet repo.

| Scenario | Time |
|---|---|
| First sync on a fresh clone (full rebuild) | **26.0 s** |
| Sync with nothing changed at all (fast path) | **0.09 s** |
| Sync with **one new commit** | **5.7 s** |

That middle row is the healthy case and it is fine — sync correctly notices
there is nothing to do and exits in under a tenth of a second.

That bottom row is the problem. One commit that produced **zero** new facts
still cost 5.7 seconds.

### Where those 5.7 seconds go

```
PHASE preamble + genesis                  15 ms
PHASE open store                          12 ms
PHASE resume point                        26 ms
PHASE clear derived graphs               103 ms
PHASE heal ontology                        0 ms
PHASE git2 layer: generate                44 ms
PHASE git2 layer: load into store         98 ms
PHASE build resolver context              33 ms
PHASE working-tree walk                  724 ms   <-- 13%
PHASE   one-graph: rev-list               17 ms
PHASE   one-graph: read commit diffs      12 ms
PHASE   one-graph: THE ACTUAL WALK         0 ms   <-- the incremental part
PHASE   one-graph: integrity check        122 ms
PHASE   one-graph: dangling check          31 ms
PHASE   one-graph: base count              62 ms
PHASE   one-graph: derived count        4,295 ms  <-- 75%
PHASE materialize now view               100 ms
PHASE store flush                         41 ms
                                       --------
                                        5,735 ms
```

Read that middle line again. The part of sync that is *supposed* to be the
expensive part — walking the new commits and turning their changes into
history — did its whole job in under a millisecond. Everything above and below
it is fixed overhead that grows with the total size of the repo and does not
care how little changed.

### The big repo — this is the one that matters

The same benchmark on Rob's own soul repo (lUX): 2,160 commits, 5,039 markdown
documents, 5,840 sidecars. The history graph holds 479,387 quads across 132,456
events, describing 82,019 currently-true facts.

| Scenario | Time |
|---|---|
| First sync on a fresh clone (full rebuild) | **22 min 15 s** |
| Sync with nothing changed at all (fast path) | **1.3 s** |
| Sync with **one new commit** producing **zero** new facts | **14 min 44 s** |

That last row is not a typo. On Rob's repo, adding a single commit costs nearly
fifteen minutes of sync, and the commit contributed nothing to the graph.

Two-thirds of a *full rebuild's* cost is paid again for one commit. That is the
clearest possible statement of the problem: sync's cost is almost entirely fixed
overhead, and the delta term is close to invisible.

**And the fix holds at this scale.** I ran both formulations of the expensive
check against that 479,387-quad store, head to head:

```
derived count  (current formulation)   14 min  4.4 s  →  82,019
derived count  (new formulation)              1.56 s  →  82,019
base count     (cheap half, cross-check)      1.09 s  →  82,019
```

**541 times faster. Identical answer.**

That single query accounts for 14 of the 14 minutes 44 seconds a one-commit sync
costs on this repo. Everything else in sync — the git layer, the walk, the
sidecars, the now view, the other three checks — shares the remaining 40 seconds.

---

## 3. What "incremental" already means in git-lex today

Worth stating plainly, because it is easy to assume none of this exists.

`git lex sync` already:

- **Knows where it left off without storing a bookmark.** The resume point is
  "the newest commit already in the store that is also an ancestor of where we
  are now." The data is the bookmark. This was your ruling in July and it holds
  up.
- **Walks only the new commits.** `rev-list ^resume HEAD` gives exactly the
  commits nobody has processed yet, and nothing else is touched.
- **Notices when history was rewritten and rebuilds honestly.** If you
  `git reset --hard` or rebase, sync detects that the graph remembers commits
  the branch no longer has, says so out loud, and rebuilds from the branch that
  exists now.
- **Exits immediately when nothing changed.** 90 milliseconds.

None of that needs replacing. This spec is about the four things that sit
*around* it.

---

## 4. The four things that do full work every time

### 4.1 The coherence check — 75% of runtime

**File:** `src/sync.rs:713-724`

At the end of every sync, git-lex proves the store is honest. Your ruling on
2026-07-29 was that every sync proves coherence or aborts, and I agree with it —
it is the strongest corruption detector in the program and it should stay.

The check works by asking two questions and comparing the answers:

- **base count:** how many facts does the store currently say are true?
- **derived count:** if I replay the entire history from the beginning, how many
  facts *should* be true right now?

If those two numbers disagree, the store is corrupt and sync aborts.

The problem is entirely in how the second question is written. The current query
says, in effect: *"for every fact ever asserted, go and check whether any later
event retracted it."* The database runs that inner check once per fact, and each
run is itself a join across two graphs. On 24,000 quads that costs 4.3 seconds.

There is a way to ask the identical question that a database can answer in one
pass: *"for each fact, what is the latest moment it was asserted, and what is
the latest moment it was retracted? It is true now if the assert is later."*
Same truth, computed as two grouped aggregates and a comparison instead of
thousands of nested lookups.

I ran both against real stores, at two scales:

```
W4R3Z  (24,000 quads, 7,237 events)
  current formulation:   4,355 ms  →  2,275 live facts
                         4,322 ms  →  2,275 live facts
  new formulation:         138 ms  →  2,275 live facts
                           139 ms  →  2,275 live facts     31x

lUX    (479,387 quads, 132,456 events)
  current formulation:  844,446 ms  →  82,019 live facts
  new formulation:        1,560 ms  →  82,019 live facts    541x
  (base count, for cross-check: 1,089 ms → 82,019 — they agree)
```

**Identical answers at both scales**, on real corpora that contain real
retractions — which is the case the equivalence argument turns on.

Note what the two blocks say about scaling. The graph grew roughly twentyfold
between them. The new formulation went 139 ms → 1,560 ms, which is about
proportional — what a one-pass aggregate should do. The current formulation went
4.3 s → 844 s, which is about 200x for a 20x input. That is the correlated
subquery compounding, and it is why this looked fine on every repo we measured
until the corpus got big.

The two formulations are equivalent, and it is worth writing out why, because
"equivalent" is a claim that has to survive review:

> A fact is live under the current query when *some* assertion of it has no
> retraction at or after it. A fact is live under the new query when its latest
> assertion is later than its latest retraction. If the latest assert is later
> than the latest retract, that assert has nothing at-or-after it, so it is live
> both ways. If the latest assert is at or before the latest retract, then every
> assert has that retract at-or-after it, so it is dead both ways. Same
> boundary, including the case where an assert and a retract land in the same
> commit, which both treat as dead.

**Scope:** one query string in one file. Plus test fixtures that pin the
equivalence — including the same-commit edge case, which is exactly the kind of
thing that gets broken later by someone who does not know it mattered.

**What could go wrong:** if I got the equivalence wrong, git-lex would either
abort on a healthy store (loud, obvious, safe) or fail to notice a corrupt one
(quiet, bad). The mitigation is the fixture set, and the fact that the two
formulations can be run side by side on every fleet repo before the change
ships. That is a cheap and total verification: if they agree on all sixteen
squad repos and on the fixtures, they agree.

**This changes no guarantee, no data, no file format, and no command.** It is a
faster way to compute the same number.

### 4.2 Rewriting sidecars that did not change

**File:** `src/nquad.rs:35-46` (`write_sidecar_loud`)

Every sync regenerates and **writes to disk** every `.fm.spo` and `.md.spo`
sidecar in the repo, without ever checking whether the new content differs from
what is already there. On W4R3Z that is 294 file writes per sync. On lUX it is
5,840 file writes per sync, virtually all of them writing bytes identical to the
bytes already on disk.

The fix is to read what is there first and skip the write when it matches.
Roughly three lines.

**Scope:** one function. Every caller benefits automatically.

**What could go wrong:** almost nothing. The one thing to be careful about is
that "file is missing" must still write, and any write error must stay as loud
as it is today — an unwritten sidecar is a permanent hole in history, which is
why that function shouts and exits rather than carrying on.

**Note:** this does not make the *walk* incremental. git-lex still reads and
parses every document to find out whether the sidecar changed. It only stops the
pointless disk writes. The parsing is section 4.3.

### 4.3 The working-tree walk — the real incremental change

**File:** `src/nquad.rs:653-915`

**Cost today:** 724 ms on W4R3Z; grows with the number of documents, not with
what changed.

Every sync reads, YAML-parses and tree-sitter-parses **every** markdown document
in the repo to regenerate its facts. This is the piece that genuinely deserves
the word "incremental," and it is the piece I have deferred twice — most
recently on 2026-08-11, where I wrote that the pressure was off because the full
scan had gotten cheap, and named the safety gate that any incremental version
would need.

That gate is the whole design, so here it is properly.

**A sidecar is a function of three inputs.** If none of the three changed, the
sidecar cannot have changed, and regenerating it is wasted work:

1. **The document's own bytes.** Obvious. Git tells us this for free — the
   changed set is `git diff --name-only <resume> HEAD` for committed changes,
   plus `git status --porcelain` for uncommitted ones. No bookmark file, no
   invented state; git already knows.

2. **The installed ontology and shapes.** The frontmatter lane turns keys into
   typed facts by consulting every installed kit's vocabulary. If a kit changes
   — a property gains a range, a datatype narrows, a key is deprecated — then
   **every document's output can change**, even documents nobody touched. So:
   if any file under `.lex/ontology/` changed in the same range, the pass must
   be total. Also derivable from git.

3. **Which documents exist.** This one is the subtle one and it is why I want to
   write it down rather than discover it in production. Markdown links resolve
   against an index of every document path in the repo. A link in file A that
   points at file B emits a resolved link fact only *because B exists*. Delete
   B and A's sidecar changes — without A being touched. So: if any `.md` or
   `.txt` file was **added or deleted** in the range, the link lane must be
   total. Content edits to other files do not matter; only the existence set
   does. Also derivable from git, from `--name-status`.

Two of those three gates are cheap and total. The third is the one that would
silently corrupt derived state if I got it wrong, which is precisely the risk I
flagged in August and why I did not build it then.

**The acceptance test writes itself, and it is strong:** for every repo in the
fleet, run the full walk and the incremental walk over the same commit range and
diff the resulting sidecar trees byte for byte. If they differ anywhere, the
gate is wrong. I used exactly this test on the day-62 walk restructuring and it
caught real differences, so I trust it.

**Scope:** the walk function, a new changed-set resolver, the three gates, and
the byte-identical fleet receipt. This is the one item here that is a real
project rather than a fix — call it a day of work, most of it verification.

**A note on ordering:** this only becomes the dominant cost *after* 4.1 lands.
Today it is 13% of sync. After the query fix it would be roughly half. That is
an argument for doing 4.1 first and then re-measuring before committing to this.

### 4.4 The git2 layer, the now view, and the rest — recommend NOT doing now

Three smaller things also do full work every sync:

- **The git2 layer** (`src/git2_nquads.rs`) deletes and rebuilds facts about
  every commit from every ref, every sync. ~250 ms combined on W4R3Z.
- **The now view** (`src/sync.rs:486-502`) drops and rebuilds the entire
  current-state graph. ~100 ms.
- **Three more whole-graph checks** — integrity, dangling, base count. ~215 ms
  combined, and unlike the derived count these are honestly cheap.

Together that is about 10% of sync, and making them incremental means touching
commit ordinals and the current-state graph — the two things in git-lex that
everything else is derived from. **The payoff does not justify the risk right
now.** Revisit after the lUX full-rebuild number comes in; if the git2 layer
turns out to scale badly at 2,000 commits, that changes the calculation and I
will say so.

### 4.5 One thing that is not a speed issue but showed up while looking

Worth flagging separately because it is bug-shaped rather than
performance-shaped.

**File:** `src/spo_events.rs:1263-1294`

The retract guard — the mechanism that stops a fact from being retracted while
another file still asserts it — keeps a lookup cache that it **creates empty on
every invocation**. So on a one-commit sync where anything at all retracts, it
lists every sidecar in the repo and reads each one it has not seen during that
single run. On lUX that would be thousands of git subprocess calls to service
one commit.

This is a delta-sized phase carrying corpus-sized cost, and it does not show up
under a phase name — it hides inside the walk. It did not fire in my benchmark
because my probe commits retracted nothing. **It needs its own measurement
before I claim anything about its real-world cost**, and I have not done that
measurement yet. Filing it here so it is not lost.

---

## 5. Blast radius, stated plainly

**What the tests cover.** The crate has 230 tests. The modules underneath sync
are well covered: 30 tests on the history event engine, 24 on link resolution,
13 on the walk, 4 on extraction. **`src/sync.rs` itself has zero tests.** The
orchestrator's correctness currently rides entirely on the runtime coherence
checks and on the module tests below it.

That matters for this work in two directions:

- It is an argument **for** 4.1: the check that catches everything is the
  expensive one, so making it cheap enough to keep on every sync is the opposite
  of a corner cut.
- It is an argument for **adding sync-level tests as part of any of this**,
  rather than after. Section 4.3 in particular should not land without them.

**What ships to whom.** git-lex is one binary in one `~/.cargo/bin`, so anything
that lands is fleet-wide the moment it is installed. There is no staged rollout
and no per-repo opt-in. That is normally a feature; here it means the fleet
receipt has to come *before* install, not after.

**What each change can break, worst case:**

| Change | Worst case if wrong | How it would show |
|---|---|---|
| 4.1 coherence query | A corrupt store passes as healthy | Silent. Mitigated by side-by-side fleet comparison + fixtures |
| 4.2 skip identical writes | A sidecar that should have been written isn't | Loud — the next sync's coherence check catches it |
| 4.3 incremental walk | Stale derived facts for untouched files | Silent. This is the real risk; the byte-identical fleet diff is the gate |
| 4.4 git2 / now view | Wrong commit ordinals → wrong history ordering | Loud — coherence check aborts |

---

## 6. What I recommend

**Build now (small, safe, most of the win):**

1. **4.1 — rewrite the coherence query.** 4,295 ms → ~139 ms on a mid-size repo,
   same answer, no guarantee changed. This is the single highest-value change in
   the whole document and it is not really an "incremental sync" feature at all.
2. **4.2 — stop rewriting identical sidecars.** Three lines. Matters most on the
   biggest repos, which is where the pain is.

Together those take a one-commit sync on my repo from 5.7 s to roughly 1.5 s, and
they need no ruling from you — they change nothing about how git-lex behaves,
only how fast it computes the same thing.

**On your repo the effect is not an optimisation, it is the difference between
usable and not.** A one-commit sync there costs 14 minutes 44 seconds today, and
the single query responsible now answers in 1.6 seconds. I no longer think this
is a "build it when there's credit" item — the tool is currently unusable on the
largest repo in the fleet, and the fix is one query string.

**Build when there is credit for it (real project, needs your gate):**

3. **4.3 — the incremental working-tree walk.** This is the actual incremental
   sync feature. It is a day, most of it verification, and it has a real way to
   go wrong. I want the three gates in section 4.3 reviewed before I start, not
   after.

**Do not build now:**

4. **4.4** — 10% of runtime for disproportionate risk to the foundations.
   Revisit if the lUX numbers change the picture.

**Measure first, then decide:**

5. **4.5** — the retract guard's per-run cache. Needs its own benchmark before
   anyone claims it matters.

---

## 7. Where the earlier promises landed

For the record, since you asked what already existed. The trail is honest but it
has one gap.

- **2026-03-26** — first filed: *"Incremental sync (don't rebuild everything,
  diff the changes)."* Never checked off.
- **2026-04-10** — I deferred it with the line *"incremental is the fast path,
  not a correctness requirement,"* and noted it was *"fiddlier than it looks."*
- **2026-04-16** — **shipped**, marker-based (`30fd9de`).
- **2026-07-21** — **rebuilt** marker-free after your ruling that the data is
  the marker (`d1612f4`).
- **2026-08-07** — a real bug found and fixed: the resume point was being read
  from a graph containing all refs while the walk only covered the main line, so
  a stray branch tip could make sync silently skip commits (`22981ce`).
- **2026-08-08** — a worse one: incremental append was **completely dead in
  every repo** because of an emitter bug, so every sync was a full rebuild.
  Fixed.
- **2026-08-11** — I looked at incremental *save* and chose to make the full
  scan cheap instead (1,800 documents, 99 s → 2.2 s), writing that *"the
  pressure is gone"* and that this was the one item that *"can silently corrupt
  derived state if the gate is wrong."* That judgment is the direct ancestor of
  section 4.3, and I still think it was right at the time.

**The gap:** on 2026-07-18 I wrote down an open question and never answered it —
*"Rebuild cost (STILL OPEN, never resolved): rebuild walks EVERY commit, heavy
to reconstruct and persist. Is incremental-from-marker enough, or does full
rebuild need optimization? Not urgent, not solved."* Five weeks later the answer
is: incremental-from-marker was always enough for the walk, and the cost was
never in the walk at all. It was in a verification query nobody had timed.

I did not find anywhere that I told you incremental sync "wouldn't be a problem."
What I did say, more than once, was that sync was fast enough — and that was
true of the repos I was measuring at the time and stopped being true as the
fleet grew.

---

## 8. Open questions for Rob

1. **Do 4.1 and 4.2 now, or hold everything until there is credit for the whole
   set?** They are independent of 4.3 and they are the bulk of the win.
2. **Section 4.3's three gates** — the document's bytes, the ontology, and the
   set of files that exist. Does that list look complete to you? A missing
   fourth input is the failure mode that matters.
3. **The fleet receipt for 4.1** — running both query formulations across all
   sixteen squad repos means reading every squaddie's store. That is read-only
   and touches nothing, but it is other people's repos, so I am asking rather
   than assuming.
