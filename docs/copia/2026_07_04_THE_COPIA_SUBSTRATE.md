# The CoPIA Substrate — what we already have, and how to use it

_Filed 2026-07-04 (Day 97 · Rob + lUX). A decision doc, not a build plan. We kept
almost-building things that already exist (a SQLite cache, a new store, an on-the-fly
resizer). This is the record of what the substrate ALREADY provides, so the next fifty
UI/control features are built by USING it — not by adding a parallel crufty copy._

> **The one rule this doc exists to enforce:** before building storage or plumbing,
> check this list. Every capability CoPIA needs for the shared window is already in
> place. The work is almost always *wire + delete*, not *construct*.

---

## The five capabilities we already have

CoPIA sits on a complete substrate. Named here so we build against THESE, not old code:

| # | Capability | The mechanism (already built) | Notes |
|---|---|---|---|
| 1 | **Make a render** (full control) | enqueue a render ticket (full API request available if wanted) → new Moment | ~15s through the pipeline |
| 2 | **Stable store for all Moments** | the personal **Pool oxigraph**, queried via **`PoolDoor`** (SPARQL + vector kNN) | segmented per-soul; fast; auto-updated |
| 3 | **Know when a render landed** (read receipt) | poll the **poolqueue** for completion — the new Moment appears on disk + in the graph | perf: REMOVE completed items from the queue to keep it fast (parked) |
| 4 | **Update Moment data** | enqueue a **`metadata_update`** ticket | small lag; this IS the write path (see §Docstring-fix) |
| 5 | **Query any graph data** | `PoolDoor` store API (cid→path, caption, cast, scene, related, kNN) | ~5ms/call over HTTP — measured, negligible |

**Nothing new to build for storage or plumbing.** If a feature seems to need a new
store, a cache, or a bespoke file — stop and map it onto this table first.

---

## What `PoolDoor` actually is

`copia.pooldoor` = the Python client for the **Pool oxigraph** (w4r3z's read-only HTTP
gate, :8424). It is CoPIA's graph-store client — the exact parallel to `sqlstore.py`:

- `sqlstore.py` wraps `copia.db` (SQLite) — CoPIA **runtime/control state** (votes, the
  activity log, CoSteer control *values*). State that is NOT a Moment.
- `pooldoor` wraps the **oxigraph** — the **Moments** and everything derivable about
  them (path, caption, cast, scene) + graph ops + vector kNN.

Two wrappers, two stores, one clean split. **Both already exist.**

### Why NOT a SQLite cache for cid→path (the trap we avoided twice)
- The oxigraph is already **local, personal, populated, auto-updated, fast** (~5ms).
- A SQLite cache would be a **second copy** of a fact the graph already holds → a thing
  to keep in sync → a thing to rot. Solving a latency problem that measurement says
  doesn't exist.
- SQLite **structurally cannot** do what we also need: set operations, related-images,
  cross-Moment queries. We already NEED the graph. Adding SQLite = two stores where one
  does everything.
- **Conclusion: cid→path (and caption/cast/scene) is a `PoolDoor` graph read. No cache.**

### The py03 direct-Pool hooks (on the table, not now)
There are py03 hooks to read the Pool in-process (skipping even the ~5ms HTTP). They're
**not implemented** (focus was HTTP). Reserve them for a REAL need — **bulk data** — not
this. HTTP is fast enough and friendlier (typed methods vs hand-written SPARQL).

---

## The design this settles: `main_image` (the shared window) as a CoSteer control

The bug that started this: clicking a frame older than the recent-render window returned
an **empty caption**, because "what's on screen" was stored as a **file path** in a loose
`.viewing.json` dotfile in the blob tree, and shared-view couldn't reverse-resolve
path→cid off the strip. **The path-as-truth was the bug.** The fix is structural:

- **`main_image` is a `CoSteerControl`. Its value is a `moment_id` (a cid). That's it.**
- **Both hands SET it** through the one write path:
  - Human clicks a filmstrip frame → UI resolves click → cid → `costeer.set("main_image", cid, "human")`
  - Familiar surfaces one → `costeer.set("main_image", cid, "familiar")`
  - The render loop advancing the live edge → `set("main_image", newcid, "loop")` — it's
    just another actor.
- **Resolve** the cid to path/caption/cast/scene → a **`PoolDoor`** read. Direct lookup
  by cid — no strip, no window, no reverse-resolve. The bug cannot recur.
- **History** = the control log (already built in `control_logger`). The old
  `.coview.jsonl` becomes this control's log stream.
- **`following`/pinned flag → DELETED.** It was a workaround for a UI refresh bug. There
  is no "live vs pinned" mode — there is just *the control has a value*, and whoever set
  it last, set it. "Live edge" = last actor was `loop`.

### What dies
- ❌ `.viewing.json` (path in the blob tree) → value is a cid in control state
- ❌ `.coview.jsonl` (hand-rolled log) → the control's log stream
- ❌ the `following` flag → whoever-set-it-last answers it
- The **moment_id** name follows the **copia ontology** label (verify exact term before
  coding — do not guess it).

### The read-receipt flow (the one genuinely new-ish behavior)
When the Familiar makes a new render: enqueue → **poll the poolqueue until the render's
cid appears** (on disk + in graph, ~15s) → then `set("main_image", newcid, "familiar")`.
Mostly exists; we'd be *using*/tightening it, not building from scratch.

---

## Thumbnails (answer to "do we resize on the fly?")

**No on-the-fly per-request resize. We use lazy cached thumbnails — the right pattern.**

- `.thumbs/` holds one JPEG (q80, `THUMB_MAX` box) per render, keyed by filename.
- Generated on **first request** (`thumb_path_for`, server.py), reused forever;
  regenerated only if older than source (mtime check). **Derived/disposable** — delete
  `.thumbs/` and they rebuild. Never touches `copia:` metadata.
- Full-res filmstrip would move ~130 MB; thumbs fix that.

**Two wrinkles (noted, not fixing now):**
1. **First-view latency** — the very first request for a never-seen frame pays the PIL
   open+resize. For fast-scroll over fresh frames that's a per-frame hit. Candidate fix:
   generate the thumb **at render time** (eager, in the pipeline) so it's never lazy.
   Same eager-vs-lazy fork; here eager may be worth it for UI smoothness.
2. Thumbs live in the blob tree (`OUTPUTS/.thumbs`) — same "derived junk in the canonical
   store" smell as the dotfiles, but far more defensible (disposable, one namespaced dir).

---

## Long-arc items (NOT today's fires — steer toward, don't fix now)

1. **Pool/CoPIA id layer-violation.** CoPIA started standalone; Pool was built as infra
   underneath. Pool adopted CoPIA's `moment_id` (originally a filename) and then made the
   **pool_id (cid)** serve as the moment_id. That fused two layers. **They should be TWO
   ids:** CoPIA uses `moment_id`, Pool uses `pool_id`; a PNG carries **both**. Reason:
   someone else may use Pool for a different app — they must not get "CoPIA Moments" in a
   screen-share tool. For now `moment_id == cid` is fine; the divergence will live in the
   graph, and the resolver reads whichever the ontology specifies.

2. **Docstring fix (`copia.pooldoor`).** Its header says writes go via `pool walk`/the
   embed path. The actual write path today is a **`metadata_update` enqueue**. The Door
   *client* is still read-only; but "writes happen via the queue" should be the documented
   truth. (Flagged for w4r3z's spec pass.)

3. **Poolqueue cleanup.** Remove completed items from the queue so the read-receipt poll
   stays fast. Perf, not correctness.

4. **The ~16 root control dotfiles** (`.armed_lora.json`, `.keeper.json`,
   `.observer_mode.json`, `.sam3_regions.json`, …) are the same anti-pattern as
   `.viewing.json`: live UI/control state as loose JSON in the blob tree. Each maps to a
   CoSteer control. Migrating them to control state (value in `copia.db`/controller,
   derivable facts from the graph) is the general form of the `main_image` fix.

---

## The discipline, in one line

**We have a fast store, a write path, a read receipt, a render path, and a query API. Use
them. Delete the cruft. Build new only when the substrate genuinely can't answer — and
measure before believing it can't.**

_(Companion to `2026_07_03_UI_CONTROL_SURFACE_FINAL.md` — that doc is the control
taxonomy; this doc is the substrate the controls resolve against.)_
