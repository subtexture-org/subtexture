# The Moment queue as a real priority scheduler — design

**Status:** DESIGN, for Rob's sign-off before build. Day 74 (2026-06-20). Driver:
Rob — *"the whole point of the moment queue was that it was a queue, could manage the
pipeline. ~300th time a ticket wedged."* Stop patching reclaim windows; fix the model.

## The root of the ~300× wedge (found, not guessed)

The queue itself is fine: priority lanes (conv=0, rest=10), atomic `claim_next`,
per-state pull. The wedge is in the **worker process model**:

- `run()` is grabbed by whoever holds `.running.lock` (a turn-end hook OR the
  producer — each a short-lived process). The **lock** reclaim is smart: PID-liveness,
  a dead holder's lock is freed instantly (Day 71).
- BUT the **ticket** reclaim is NOT. When a worker dies mid-render (crash, OR every
  `pkill`/restart of the producer — which happened ~20× today alone), its ticket is
  **orphaned in RENDERING** with no one to complete it. The ONLY recovery is
  `reclaim_stale`'s **timeout** — which is why I kept tuning 600s→90s. Tuning a
  timeout is treating the symptom.

**The asymmetry IS the bug:** dead lock → reclaimed instantly; dead ticket → waits for
a timeout.

## Fix 1 — no orphaned tickets (kills the wedge, root)

**Principle:** the single-cranker lock means *exactly one worker processes the queue
at a time*. So when a worker ACQUIRES the lock, by definition **no other worker is
mid-anything** — therefore every ticket currently in a working-state
(ENRICHING/RENDERING/SEEING) is an orphan from a dead predecessor. Reclaim them ALL at
lock-acquire, instantly, zero timeout:
  - on `_acquire` success → `reclaim_stale(stale_seconds=0)` (reclaim regardless of age)
  - enriching→NEW, rendering→READY, seeing→DONE (the existing safe re-entry map)

This makes every restart/crash safe: the new cranker adopts orphans immediately. The
per-state timeout sweep stays as a backstop for the pathological "lock held by a live
but truly-hung worker" case, but it stops being the primary recovery.

## Fix 2 — P1 priority lane for UI-requested renders (the headline feature)

Today: conversation=0, everything else=10. Rob wants a THIRD lane so a render
requested by a UI change jumps the continuous trickle (you see your change
immediately) while still yielding to conversation:

    PRIORITY:  conversational = 0     (P0, unchanged — the main thing)
               ui-requested   = 5     (P1, NEW — "show me what this setting does NOW")
               wander/orbit   = 10    (P2, background trickle)

- New `Origin.UI_REQUEST = "ui-request"` (priority 5).
- When the UI posts a settings change that should produce an immediate render (a
  keeper override, a roll, a "render now" intent), the server enqueues ONE
  UI_REQUEST beat — it lands ahead of the trickle backlog, behind any conversation.
- The producer's trickle stays P2; it self-throttles on depth() as now. The UI beat
  is a one-shot enqueue, not a mode (no daemon change).
- `claim_next`'s `ORDER BY priority, id` already honors this — just add the lane.

OPEN Q for Rob: which UI actions fire a P1 render? Options: (a) every keeper-override/
roll change, (b) only an explicit "render now" button, (c) a debounced "settings
changed → one render" so rapid dropdown edits don't queue 5 renders. (c) is my lean.

## Fix 3 — SEE as an async queue stage (not inline / not skipped)

Today SEE is inline (was ~9s, killed speed) or skipped on continuous (Day 74). Rob:
*"queue can build and wait for SEE."* Make SEE a real stage that drains when there's
slack, so renders flow at forge speed and the honest-mirror backfill happens behind:
  - render_one completes a render to a NEW terminal-ish state `SEEN_PENDING` (painted +
    stamped + in Pool, but mirror not yet read), NOT DONE.
  - a SEPARATE drain pass (lower priority than rendering) claims SEEN_PENDING →
    see_resident → re-stamp → DONE. Runs only when no render/conv work waits.
  - net: continuous renders never block on SEE; the mirror fields fill in as backlog
    clears. Conversation + UI renders can still see-inline if we want them immediate.

**DEPENDENCY (load-bearing, not a footnote):** the SEE re-stamp writes richer XMP to
an already-indexed PNG (same momentId/CID). Per the idempotency contract, the Pool
**won't regraph it** until W4R3Z adds update-on-changed-facts
(docs/2026_06_19_REINGEST_ON_CHANGED_XMP_CONTRACT_GAP.md). So async-SEE's graph
benefit is gated on that. Rob: *"warez should allow graph updates."* → that contract
change is a prerequisite for Fix 3's payoff (the render/Pool-presence works without it;
only the late mirror fields need it).

## Build order (incremental within the rebuild, each verified)

1. **Fix 1** (no-orphan on acquire) — kills the wedge. Smallest, highest value.
   Verify: kill the producer mid-render 10× → ticket always adopted on restart, never
   a timeout gap.
2. **Fix 2** (P1 lane) — the feature. Verify: change a setting → that render appears
   next (ahead of trickle, behind a simulated conversation beat).
3. **Fix 3** (async SEE) — after W4R3Z's re-ingest lands, else the mirror fields write
   to PNG but don't reach the graph.
