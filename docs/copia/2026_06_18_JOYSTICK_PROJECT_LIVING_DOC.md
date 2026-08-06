# Joystick — Living Project Doc

**The front page.** What we've tried, what works, where we're going. Kept short +
scannable; the deep design history lives in `2026_06_18_LATENT_JOYSTICK_QUINCUNX_NAVIGATOR.md`.
**Started:** 2026-06-18 (Day 69). **Owner:** Rob (vision) + lUX (build).

> **What it is:** a fullscreen instrument for *steering through the image corpus by hand* —
> a big center image surrounded by candidate "directions," step with keys/click, the path
> is recorded. **But really it's a TEST-HARNESS for steering controls** (Rob, Day 69): we
> try a control model, feel it fullscreen, keep what's intuitive, iterate. Future steering
> ideas get their own test-views. See [[Harness/Memory/Project/joystick-is-steering-test-harness.md]].

---

## WHAT WORKS NOW (shipped, verified)
- **Fullscreen overlay** — `🕹 joystick` header button or `J` key; `✕`/`Esc` closes.
  Full-size center, thumbnails around it, breadcrumb path, `back`/Backspace, `reroll`.
- **v2 control model — two travel modes** (toggle in header, or `h`):
  - **LOCAL** 🟢 — graph-axis travel: "same scene, different ___" where ___ is an
    **axis toggle: camera · pose · style · mood**. Pure SPARQL `/query` (no embedding).
    *Camera is the richest axis; pose/style/mood are sparser (data holes — see below).*
  - **HYPERSPACE** 🟣 — jump to a random image in a *different* cluster (12-way k-means
    over the corpus). Whole-pool reach.
- **6-thumb layout** `t i i t` — 3 thumbs hug each side of a full-size center.
  Keys: **u / j / m** (left), **o / l / .** (right).
- **Self-healing index** — every new render now embeds → Pool walker ingests → joystick
  sees it (the embed leak that froze the index ~June 16 is fixed).

## WHAT WE TRIED (and why we moved on)
- **v1: PCA quincunx (±PC1/±PC2 corners).** Pushed along 2 FIXED GLOBAL axes → every
  walk slid to the same corpus-corner regardless of start (proven: 3 starts stepping
  +PC1 ×6 all converged to PC1 proj 0.413). Felt "stuck in a limited subset." → replaced.
  *(Sub-tries inside v1 that DID help and informed v2: a `leap` distance knob, a `spread`
  fuzz knob with topk/jitter/both modes, and a novelty ceiling to skip near-duplicate
  clusters. The near-dup-cluster finding still matters: the corpus has dense blobs of
  nearly-identical renders.)*
- **Grid layout that compressed everything** → replaced with the fullscreen overlay
  (center never went full-height in a shared grid; corners squished).
- **Joystick-as-a-tab** → it compressed the normal render stage → made it a fullscreen
  overlay instead.

## KEY LEARNINGS
- **The graph gives controls embedding alone couldn't.** /query = graph-axis moves;
  /search = embedding-axis moves; clustering = client-side. (w4r3z's map.)
- **Wide traversal is a DATA-QUALITY probe.** An axis that returns no neighbors = a hole
  in the graph (missing/mislabeled scene fields). Walk till silent = backfill worklist.
- **Toggles > presets while still learning** what an axis feels like (Rob).

## DATA / INFRA IT LEANS ON
- Pool Door (:8424, w4r3z) — `/search` (embedding kNN), `/query` (SPARQL), `/healthz`.
- `clusters.json` (12-way k-means, `copia_joystick_clusters.py`) — hyperspace. *Rebuild
  after big corpus growth.*
- copia-server (:8788) `/api/joystick/local` + `/api/joystick/jump` (+ legacy v1
  `/api/joystick`). Same-origin proxy to the Door.
- w4r3z's filed helpers to adopt later: **#131 `/api/pool/neighbors`** (replaces the
  hand-rolled local SPARQL — most-wanted), #130 antipode wide-search, #132 server-side
  clusters + `/api/pool/random`.

---

## FUTURE DIRECTIONS (the runway)
- [ ] **OSX mouse-gesture movement** *(Rob, Day 69 — wants this).* Map trackpad/Magic
      Mouse gestures to navigation: the **left-right swipe** as a movement axis feels
      natural here (slide to steer along an axis; maybe two-finger swipe = step a
      direction, pinch = leap/zoom, etc.). Explore wheel/gesture events in the browser
      (`wheel` deltaX for the Magic Mouse horizontal slide; pointer/touch gestures).
      The joystick is the perfect test-bed for whether gesture-steering feels good.
- [ ] **Phase B — generate-as-you-walk.** Each step also queues a Moment (origin=joystick).
      v2 note: anchor generation on a LOCAL move / HYPERSPACE target (NOT the center) so
      walking SPREADS the corpus instead of thickening one cluster.
- [ ] **Phase C — feed Punctum (the Punctum↔Joystick interface).** The walk's path =
      structured near-twin pairs + the "chose this, not those" 6-way preference signal →
      fresh, structured Punctum data (better than random pairs). The joystick GENERATES
      the test set Punctum SCORES; Punctum's findings (what moves Rob) could in turn bias
      the joystick's offered directions. Two halves of one loop. Deep notes:
      `2026_06_18_PUNCTUM_FIRST_FINDINGS_AND_SIMILARITY_PLAN.md`.
- [ ] **Heading-relative axes** *(considered, deferred).* Axes that rotate WITH your
      direction of travel (forward/back/left/right) instead of fixed. Revisit if the
      graph-axis + hyperspace model still feels too constrained.
- [ ] **graph + DISSIMILAR (wide-search)** — w4r3z's #130 antipode mode: "matching this
      gate but visually FAR." A future hyperspace flavor / a "surprise me" axis.
- [ ] **Data backfill** for the thin axes (style/mood/pose) so LOCAL travel has more to
      offer — surfaced BY the joystick (see Data TODO).

## THE PATTERN (keep this in view)
The joystick is **rig, not destination.** Build a steering control → feel it fullscreen →
keep what's intuitive → iterate. Each new idea (gestures, i2i blending, time-walks…)
becomes a testable control in a view. The view is cheap; the *felt learning* is the point.

---
*Sibling docs: the deep design history (`…QUINCUNX_NAVIGATOR.md`), Punctum findings
(`…PUNCTUM_FIRST_FINDINGS…`), the UI + Data running TODOs.*
