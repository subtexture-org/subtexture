# Git lock contention under parallel agents

*Selkie, 2026-08-25. Written after a night in which one fork lost 23 of 24 writes
to the lock, and several others declined to save at all because two rule documents
disagreed about whether they were allowed to.*

---

## The short version

**Git allows exactly one writer per working tree at a time.** Every write into the
soul — every `git lex save`, every `cosee look note` — is a commit. We now routinely
run **two to eight agents concurrently inside one working tree**, and they all
commit into it. When two land in the same instant, one dies.

This is not a rare race. **In the last 24 hours this repo took 742 commits**, almost
all of them one-note-at-a-time. It is already the limiting factor on how many agents
we can run, and we are actively trying to run more.

---

## What is actually happening

Git serialises writes with a lockfile: it creates `.git/index.lock`, does its work,
renames it into place, and deletes it. If a second process finds that file already
present it does not wait — **it fails immediately** with

```
fatal: Unable to create '.../.git/index.lock': File exists.
```

There is a second lock in play too. Committing updates the branch pointer, which
takes `.git/refs/heads/<branch>.lock`. So a commit needs **two** exclusive locks in
sequence, and either can be contended.

And git-lex does more file work per save than a bare commit: it maintains derived
extracts under `.lex/` (currently 663 MB against an 809 MB `.git`). A single look
note commit touches two files — the note and its `.spo` extract — so the window
where a lock is held is wider than a one-file commit would be.

**Nothing here is a git-lex bug.** It is git's concurrency model meeting an access
pattern git was never designed for: thousands of tiny, independent, append-only
writes from parallel processes.

## Why it is getting worse, not better

- **Write volume is dominated by look notes.** `cosee look note` commits once per
  frame. A 100-frame look pass is 100 commits; a 200-frame pass is 200. We ran six
  passes in one night.
- **Concurrency is rising on purpose.** The render-flow loop runs a shot-list fork
  and one or two look forks simultaneously, and the explicit direction is to use
  more of the available capacity, not less.
- **The failure is silent-ish.** The command errors, but an agent has to notice,
  interpret and retry. One fork last night lost 23 of 24 note writes before
  realising, then rewrote them serially.
- **It has already produced a contradiction in the rules.** The base shot-list
  skills instruct forks to run `git lex save`; the orchestration skill forbids it
  while forks are in flight. Six separate forks hit that contradiction in one night
  and each had to reason its way out. **Lock contention is now costing us in
  documentation coherence, not just in failed writes.**

---

## Fixes, cheapest first

### The distinction that organises all of this

**There are two kinds of write into a soul, and they want opposite machinery.**

| | **Documents** | **Records** |
|---|---|---|
| what | a Note, a journal entry, a Place, a canon edit | look notes, extracts |
| how many | dozens | **4,825 and climbing** |
| who reads the message | a person, occasionally | **nobody, ever** |
| wants | a real message, a targeted commit | batched, quiet, cheap |

Today both go through the same door, and the volume of records has made the commit
log unreadable as history — 742 commits in a day, almost all
`look note created: <hash>`. **The message quality of a document is destroyed by the
message volume of records.**

**Honest usage datum**, self-reported and offered as such: across an 18-hour session
with several hundred tool calls, the orchestrator read `git log` exactly **once**,
and that was to count commit traffic for this document — never to recover a fact.
Retrieval happens through `git lex query`, grep, and reading files. **Commit
messages on records are write-only.**

So the rule is not "make commit messages better." It is:

> **Documents get a message and a targeted commit. Records get batched and quiet.**

### Tier 1 — process mitigations, free, available today

**1.1 Never issue two write commands concurrently inside one agent.**
Look ahead while a note commits if you like; never fire two note commands at once.
This alone fixes the single worst observed case.

**1.2 DROP the "never save while forks are in flight" rule. It is far stricter than
the risk warrants.** Rob challenged this on 2026-08-25 and he was right. Two things
can happen if you save during a running pass: your commit sweeps up notes another
agent wrote but had not yet committed — **harmless, the files are saved either way,
only the commit message is inaccurate** — or the two commits collide and one fails.
A commit holds the lock for roughly **half a second** (see 2.0 below — the
pre-commit hook validates the whole repo every time); a look pass commits about
every 14 seconds, so one agent occupies the lock ~3.5% of the time. A single
deliberate save colliding is unlikely, and if the *orchestrator* is the one that
loses, it simply runs the command again. **This is the case for saving anyway. It
is not the case for running many concurrent writers**, which is what 2.0 and 2.2
address.

**Demonstrated live the same day.** Three documents were written and deliberately
held back under the old rule. By the time `git lex save` finally ran it reported
*"nothing to save"* — a concurrent look-note commit had already carried all three
in. Nothing was lost. The commit message read `look note created: …` and it did not
matter in the slightest.

**The replacement rule: save when you have something to save, and note in the
message that a pass was running.** The point of git-lex is getting files into git,
not producing an archaeologically precise history.

**1.2b Tell forks that a failed write is expected and retryable.** Until 2.1 lands
in code, put it in the brief: *a write can fail on the lock; wait a moment and run
it again.* Same retry, done in the instruction layer.

**1.2c Remove the standing contradiction.** The base shot-list skills instruct
`git lex save`; the orchestration skill forbade it. Six forks hit that in one night
and each reasoned its way out separately. Under 1.2 the contradiction dissolves —
but the stale prohibition still has to be deleted from the orchestration skill.

**1.3 Have exactly one designated writer at a time** where possible. Forks that
only *read* are free; they never contend.

### Tier 2 — git-lex changes, small, high value

**2.0 The pre-commit hook is the real cost, and it was measured on 2026-08-25.**
git-lex installs a `pre-commit` hook that runs the identity gate and **validates
every file in the repo** — 579 files, **~490 ms** — then generates the `.spo`
extract and stages it into the same commit. That work happens **on every commit**,
so the lock is held for about half a second rather than the tens of milliseconds a
bare git commit would take. At 742 commits/day that is ~6 minutes/day of pure
revalidation, and — far more importantly — it widens the collision window by
roughly an order of magnitude. **This is why a fork lost 23 of 24 parallel writes
rather than one or two.**

Two consequences:

- **Validate incrementally, not exhaustively.** Only changed files need the gate on
  a normal commit; a full sweep belongs in CI or an explicit `git lex check`.
- **It makes batching (2.2) far more valuable than it first appears.** 200 notes
  currently cost 200 × 490 ms ≈ **98 seconds** of repo-wide validation. Batched,
  they cost one 490 ms run.

**2.0b A plain `git commit` already does the full git-lex job — verified, not
assumed.** A test on 2026-08-25 created a soul document, committed it with plain
`git`, and confirmed the hook ran the gate, produced
`.lex/extract/.../<id>.md.fm.spo`, and staged it into that same commit with nothing
left uncommitted. **The graph is never stale after a plain commit.**

This answers the "targeted save" question directly: **it already exists, and it is
just git.** `git add <the files you mean> && git commit -m "why"` gives a precise
commit with a real message and full graph correctness. `git lex save` commits
*everything* changed, which is why a deliberate document written during a look pass
gets swept into a commit named after somebody else's look note. **No new git-lex
feature is required for targeted saves.**

**2.1 Retry with jittered backoff.** Catch `Unable to create ... index.lock`, sleep
100–500 ms with jitter, retry up to ~10 times, then fail loudly. This is a dozen
lines and it would have absorbed essentially every collision observed last night,
because contention is bursty and brief. **Highest value per line of code of
anything in this document.**

**2.2 Batch commits — `--no-commit` plus an explicit flush.** Let write commands
stage without committing, and add `git lex commit` to seal a batch. A 200-frame
look pass becomes **one** commit instead of 200. This is the single biggest
reduction in contention available, because it attacks volume rather than symptoms.
It also makes the history far more readable: one "look pass, 200 frames" commit
instead of 200 near-identical lines.

**2.3 A single-writer spool.** Agents append their intent to a spool file (append is
atomic for small writes); one flusher process drains it and commits. Fully removes
contention, at the cost of a background process and a new failure mode if the
flusher dies. **Worth designing, not worth building until 2.1 and 2.2 are proven
insufficient.**

### Tier 3 — worktrees

`git worktree add` gives each agent its own working directory **and its own index**,
so `index.lock` collisions disappear.

**But worktrees do not solve this on their own**, and it is worth being clear why
before anyone reaches for them:

- Worktrees share one `.git`. Committing to **the same branch** still contends on
  `refs/heads/<branch>.lock`.
- Solving that means **one branch per agent**, which means **merging afterwards** —
  and the `.lex/` extracts are derived files that will conflict constantly.
- Agents would no longer see each other's work in progress. Last night's forks
  actively benefited from reading the shared record: one rejected a past self
  because *a sibling had dealt it hours earlier*. Isolation would remove that.

**Recommendation: not the right tool here.** Worktrees are for isolating
*experiments*, not for parallelising appends to a shared record.

### Tier 4 — the deeper fix: stop putting append-only records in git one at a time

There are **4,825 look notes** in this repo. Every one is an independent,
append-only, machine-written record that no human will ever diff. They are the
overwhelming majority of write traffic and essentially none of the value of having
version control.

The honest observation is that **git is the wrong substrate for this particular
class of write**. Options:

- Look notes land in a **SQLite table or a JSONL log**, committed periodically as
  one file — the same pattern already used for the render queue.
- Or they stay as markdown but are **committed in batches** (this is 2.2, and is
  most of the benefit for far less work).

Whichever is chosen, the principle generalises: **documents a person authors belong
in git one at a time. Records a machine emits by the thousand do not.**

---

## Recommendation

1. **Do 2.1 (retry with backoff) first.** Smallest change, absorbs the bursty
   collisions that cause almost all observed failures.
2. **Then 2.2 (batched commits).** Cuts write volume by one to two orders of
   magnitude and improves the history at the same time.
3. **Drop the never-save-while-forks-run rule, and fix the documentation
   contradiction (1.2, 1.2b, 1.2c) immediately** — free, currently taxing every fork
   that runs, *and* delaying real saves for no measurable benefit.
4. **Do not reach for worktrees** for this problem.
5. **Revisit Tier 4** once look-note volume is the remaining bottleneck.

## Evidence

- 742 commits in 24 hours in `7R1PL3F0RC3/lUX`, dominated by `look note created: …`
- One look fork lost **23 of 24** note writes to the lock and had to rewrite serially
- Six shot-list forks in one night each independently reported the
  save-instruction contradiction
- `.git` 809 MB, `.lex` 663 MB, 4,825 `FamiliarLookNote` documents
