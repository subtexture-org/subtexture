# Idea — 9B batch-render to match local See-pace (Day 76)

**Rob's observation:** on the 9B (remote clxbox forge) we render *too fast* for the local
See pipeline to keep up. The render side outruns the perception side, so tickets pile in
`seen-pending` / the See stage becomes the bottleneck.

**The idea:** **batch 4 images per forge call** on the 9B.
- A batch of 4 takes ~4× as long as one → the render *cadence* slows to roughly match
  what local See can metabolize.
- Then **only ONE of the 4 enters the See pipeline** (the representative / keeper / first),
  the other 3 land in the Pool render-stamped but un-Seen.
- Net effect: render throughput stays high (4 tiles per cycle) but the See queue only grows
  by 1 per cycle → pace matches, no `seen-pending` pileup.

**Why this is interesting beyond pacing:**
- A batch of 4 from one prompt = a natural **variation set** (same intent, 4 seeds). Could
  feed the joystick / preference-gathering ("which of these 4?") for free.
- The 3 un-Seen tiles are still fully in the Pool (cid + render stamp); See can backfill
  them later/lazily if ever wanted (See is already best-effort + async, Day-74 Fix 3).

**Open questions / where it touches the code:**
- `_render` currently does one forge call → one PNG → one ticket. Batching means one forge
  `batch_size=4` sdapi call → 4 PNGs → 4 cids, but only 1 ticket advances to SEEING and the
  other 3 go straight to DONE (or skip the queue like a share-tail: cid → Pool, no See).
- Which of the 4 enters See? first / random / the keeper-anchor match? (Probably first for
  v0, keeper-match later.)
- This is a **9B-profile-specific** behavior (the remote outpaces local See; the local 4b
  is ~pace-matched already). So it likely keys off the active profile's `arch`/backend —
  batch on remote, single on local. Fits the render.profiles model cleanly.
- sdapi supports `batch_size` / `n_iter` natively, so the forge call is a small change; the
  pipeline plumbing (1 call → N moments, 1 enters See) is the real work.

**Status:** idea only, not built. Filed while context was warm.
