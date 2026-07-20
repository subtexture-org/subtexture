# Pipeline simplification — kill the locks (Day 76)

> **Historical record.** The render step described here (then a standalone render shell)
> has since been retired — renders now go through `poolqueue` → the Rust pool worker.
> The lock teardown below is kept for the reasoning; the "render step" it refers to no
> longer exists as a separate script.

**Rob's call, and he's right:** "Pushing a button should not cause the pipeline to crash.
We are ~90% too complex. What are we even using a lock FOR?"

This is the honest teardown. No defending the architecture. The pipeline breaks constantly,
hangs the UI for 5 minutes, and hides locks in directories you can't find without 45 minutes
of spelunking. Here's exactly why, and exactly what to rip out.

---

## The core finding: we have 3 locks doing 1 job the database already does

`MomentQueue.claim_next()` does an **atomic SQLite claim**:

```sql
UPDATE moments SET state=? WHERE id = (
  SELECT id FROM moments WHERE state=? ORDER BY priority, id LIMIT 1
) RETURNING *
```

Its own docstring: *"two concurrent workers can never select the same row — whichever commits
first wins, the other picks the next."* **That single statement IS mutual exclusion.** The
database guarantees exactly one worker gets each ticket. That is the entire job of a lock.

Then, on top of that already-correct primitive, we stacked **two more file-locks that
reinvent the same thing, worse**, plus in-process threading locks — none of which know about
each other:

| # | Lock | Where | Mechanism | Dir | What it "protects" | Verdict |
|---|---|---|---|---|---|---|
| 1 | `claim_next` atomic UPDATE | `queue.py` | SQLite RETURNING | queue db | one worker per ticket | ✅ **the only one we need** |
| 2 | `.running.lock` | `moment_pipeline.py:574` | `O_CREAT\|O_EXCL` + PID-liveness | `queue_db.parent/` | "single cranker" | ❌ redundant w/ #1 |
| 3 | `.render.lock` | the render step | `flock` + **5-min busy-wait** | `outputs_dir/` (diff dir!) | "one render in flight" | ❌ redundant + **the UI-hang cause** |
| 4 | `threading.Lock()` ×3 | `copia-server.py` | in-process | n/a | server caches | ⚠️ probably fine, separate concern |

**Three concurrency mechanisms (O_EXCL, flock, threading), in three directories, that don't
coordinate.** #2 and #3 are the entire source of the pain. (#4 `keeperLock` in the grep is a
RED HERRING — that's UI lock-*state* for the keeper panel, not concurrency. Bad naming
collision that itself adds to the confusion.)

---

## Why each redundant lock HURTS

### `.render.lock` (the render step) — the UI killer
The render step opens `.render.lock` with `flock`, and if it's held, **busy-waits up to 5 minutes**:
```python
deadline = time.time() + 300
while True:
    try: flock(...); break
    except BlockingIOError:
        if time.time() > deadline: sys.exit(1)
        time.sleep(1)
```
When the lock-holder PID dies (a crash, a `pkill`, a button that restarts a daemon
mid-render), the lock file is never released. **Every subsequent render waits the full 5
minutes, then fails.** That is *exactly* what "pushing a button hangs the UI" is. It has no
PID-liveness check (unlike `.running.lock`), so a dead holder jams everything for 5 min.

### `.running.lock` (pipeline) — the invisible one
Lives at `queue_db.parent/` = `~/.../lUX/Pool/queue/`, NOT the outputs dir. So when you go
looking for "the lock" in the Pool outputs (where `.render.lock` is), you don't find it.
**This is the one that took 45 min to locate.** It DOES have PID-liveness (better than #3),
but it's still redundant — its whole purpose ("only one cranker drains at a time") is already
true if every worker just calls `claim_next` and lets the DB arbitrate.

### Both together — the "continuous on = hooks bow out" confusion
With continuous on, the producer holds `.running.lock`, so every hook-fired crank logs
`ran: False, another cranker holds the lock`. That LOOKS like a failure but is "working."
The fact that **normal operation produces alarming failure-shaped log lines** is itself a
symptom of over-locking — the system can't tell you what's actually wrong because its healthy
state looks broken.

---

## The disease, in one sentence

> We built `MomentQueue` to coordinate work through atomic state transitions, then **didn't
> trust it** and wrapped it in two hand-rolled file-locks that duplicate its job, use
> different primitives, live in different directories, fail differently, and don't know about
> each other.

Every lock bug this year (Day 71 dead-lock reclaim, Day 74 ~300× wedge, today's 5-min hang)
has been a symptom of this one root cause: **redundant coordination layers fighting.**

---

## The fix: ONE coordinator (the queue), zero file-locks

**Principle:** the SQLite worklist is the single source of truth for "who is doing what."
Concurrency is expressed ONLY as atomic state transitions. Delete every file-lock.

### Step 1 — delete `.render.lock` from the render step
The render step should just render. It's already only ever invoked by ONE worker that already
claimed the ticket via `claim_next(READY, RENDERING)`. The DB already guaranteed exclusivity
*before the render step is even called.* The flock is pure redundancy + the 5-min-hang risk.
**Remove lines ~225-340's lock logic entirely.** The render step becomes: read payload → POST to
forge → write PNG → exit. (If we ever truly need to cap concurrent forge calls, that's a
forge-side concern — a semaphore on the render WORKER count, not a file-lock in the shell.)

### Step 2 — delete `.running.lock` from the pipeline
Replace "become the cranker if no one holds the lock" with "just drain": call `claim_next` in
a loop; if it returns None, there's nothing to do, exit. Two crankers running at once is now
HARMLESS — the DB hands each a different ticket. No lock needed. The whole `_acquire` /
`_holder_dead` / `run()`-lock dance (~60 lines) deletes.
- *Optional* if we want strictly one cranker for resource reasons (one forge, one VL): use a
  **DB-based** singleton — a `SELECT ... claim a 'cranker' sentinel row` with the same atomic
  UPDATE pattern, so there's still exactly ONE locking mechanism (the DB), not two.

### Step 3 — the worklist self-heals, period
`reclaim_stale` already requeues crash-wedged tickets via PID/age. With no file-locks, a
dead worker leaves only a half-done ticket, which `reclaim_stale` (called at the top of
`claim_next`) fixes automatically on the next pull. **No lock file can ever be orphaned
because there are no lock files.** A button that kills a daemon mid-render → the ticket goes
back to READY → the next worker repaints it. No 5-min hang, no manual `rm`.

### Step 4 — collapse the worker model
Today: producer daemon + 2 turn-hooks + manual cranks all racing, each trying to "become the
cranker." Simpler: **ONE long-lived worker process** that loops `drain()`; everything else
(hooks, UI, producer beats) only ever *enqueues* (one INSERT) and never tries to drain.
Enqueue is lock-free and instant; draining is one worker's job. This is the original
design-doc §3 intent ("a turn-end hook does ONE INSERT and exits") — we drifted from it by
letting hooks also crank.

---

## Target architecture (the 90%-simpler version)

```mermaid
flowchart LR
    H["hooks / UI / producer"] -->|INSERT only<br/>lock-free| Q[(MomentQueue<br/>atomic claim_next)]
    Q -->|claim_next<br/>DB arbitrates| W["ONE worker loop<br/>drain()"]
    W --> F["render step → forge<br/>(no lock, just render)"]
    F --> P[(Pool)]
```

- **Producers** (hooks/UI/beats): only `enqueue()`. Never drain. Never touch a lock.
- **Queue**: the ONE coordinator. Atomic claim = the ONE lock.
- **Worker**: one loop, `drain()`. If two ever run, the DB makes it safe.
- **render step**: dumb renderer. No flock, no wait, no orphan.
- **Pool**: archive.

Net: **zero file-locks, one coordination mechanism, self-healing on crash.** A button can't
hang anything because nothing waits on a file that a dead process forgot to delete.

---

## What "done" looks like (acceptance)
1. `grep -rn "flock\|O_EXCL\|\.running\.lock\|\.render\.lock" src/ scripts/` → **zero hits**
   (except the queue's atomic UPDATE).
2. `kill -9` the worker mid-render → next render proceeds in seconds (ticket requeued), NOT
   5 minutes.
3. Pressing any UI button (backend flip, keeper change, arm LoRA) → never blocks a render.
4. Normal operation produces NO failure-shaped log lines ("another cranker holds the lock"
   is gone — there's no cranker lock).
5. Restarting a daemon by hand can't leave the system wedged (no lock to orphan).

---

## Migration order (safe, incremental)
1. **render-step flock removal first** — biggest pain, lowest risk (the DB already serialized
   upstream). Kills the 5-min hang immediately. Verify with acceptance #2.
2. **Pipeline `.running.lock` removal** — switch `run()` to plain drain-loop; delete
   `_acquire`/`_holder_dead`. Verify two concurrent `turn` cranks don't double-paint (the DB
   prevents it).
3. **Collapse to one worker** — make hooks enqueue-only; run one persistent `drain()` worker
   (or keep the producer as the sole worker). Verify acceptance #3/#4.
4. **Rename `keeperLock`** → `keeperAxes` or `lockedAxes` so "lock" only ever means
   concurrency. (Cosmetic but kills a real confusion source.)

Each step is independently shippable and independently verifiable. Do #1 today — it's the one
that's actively hurting the live experience.

---

## Related
- Supersedes the lock-tuning crumbs in
  `docs/2026_06_21_LORA_FLOW_DEBUG_AND_CRUFT.md` #3 (PID-liveness on the render lock) — the
  real fix isn't a better lock, it's NO lock.
- The Day-71/74 lock fixes were treating symptoms; this removes the cause.
- Tasks filed: see #124 (render-step flock removal), #125 (pipeline lock removal), #126 (one-
  worker collapse), #127 (rename keeperLock).
