# The Latent Joystick — Quincunx Navigator (design)

> **Front-page / living doc:** `2026_06_18_JOYSTICK_PROJECT_LIVING_DOC.md` (what works /
> what we tried / where we're going). THIS doc is the deep design history.

**Date:** 2026-06-18 (Day 69). **Status:** DESIGN — react before building.
**Owner:** Rob (idea) + lUX (design/build). **Repo:** copia (code) + soul (this doc).

A new CoPIA mode: **walk latent space by hand.** One center image, four corner
images, U/I/J/K (or click) to step. Each step *both* navigates the existing
corpus AND fires a new Moment seeded off the choice — so the walk lays down a
**path through latent space** that is itself new test data (for Punctum, for
LoRA curation, for "what lives between these two looks").

---

## v2 REDESIGN (Day 69 PM — Rob's nap-ideas + the 2D-slice diagnosis)

**The bug that forced the rethink:** the ±PC1/±PC2 corners push along TWO FIXED GLOBAL
axes. Proven (Day 69): three totally different start images, each stepped +PC1 ×6, ALL
converged to the identical PC1 projection (0.413) — i.e. every walk slides to the same
corpus-corner regardless of start. The joystick could only reach a 2D slice of the
2048-dim pool → "stuck in the same limited subset of images" (Rob's report). The whole
pool is searchable; the joystick just only LOOKED along PC1/PC2. The fix is to make the
directions LOCAL (where you are) + add long-range JUMPS.

**v2 interaction (Rob, post-nap):**
- **6 thumbnails hugging the center**, layout `t i i t / t i i t / t i i t` — big central
  image, 3 thumbs down the left edge + 3 down the right (tight to the hero).
- **Two travel modes:**
  - **LOCAL** — short-range moves in the current neighborhood. Rob wants these along
    SEMANTIC GRAPH AXES (pose / cameraAngle / sceneStyle / LoRA), not raw embedding:
    "same scene, rotate the camera"; "same pose, different style." Far more intuitive
    than PC1/PC2.
  - **HYPERSPACE** — long-range jump to a DIFFERENT cluster/region. Escapes the 2D
    trap; gives whole-pool reach. Targets: toggle between (a) 4 far/diverse regions
    recomputed per spot, and (b) 4 fixed corpus mega-clusters (k-means) — Rob wants
    BOTH, switchable.
- **The search unlock (w4r3z):** the Door does graph-gate → narrow-by-embedding (the
  "like"/similar direction). It COULD do **graph + DISSIMILAR** (wider search) and
  **graph-vector moves** (gate shared props, vary one — pose/camera/style). lUX asked
  w4r3z for the exact call shapes (graph+dissimilar mode, vary-one-graph-prop, the
  WHERE grammar, cluster centroids) before building. AWAITING his answer.

**Status:** v2 BUILT + shipped (`b3c73ab`), replacing v1 in place. w4r3z's search map
made it clean: **/query = graph-axis, /search = embedding-axis, clustering = client-side.**
- LOCAL travel = `/api/joystick/local` — same depicts, vary one graph axis (camera/pose/
  style/mood) via Door /query + ORDER BY RAND(). No embedding → no 2D-slice trap. Axis
  is a UI toggle (camera+pose primary). NOTE: pose/style/mood can be sparse for a given
  scene (returns empty → "try another axis"); camera is the richest.
- HYPERSPACE = `/api/joystick/jump` — client-side MiniBatchKMeans(12) over the 34k .npy
  (`copia_joystick_clusters.py` → clusters.json), jump to a random image in a DIFFERENT
  cluster. Whole-pool reach. Verified: 6 jumps span 6 clusters, 06/02–06/18.
- UI: 6-thumb `t i i t` layout, mode toggle (local⟷hyper, violet in hyper), axis toggle,
  keys u/j/m (left) o/l/. (right), `h` toggles hyperspace.
- v1 `corners_for` (PCA quincunx + fuzz + novelty) kept server-side for back-compat.
- w4r3z filed 3 forward-compat helpers (#130 antipode /search?mode=wide, #131
  /api/pool/neighbors {center_cid,vary_predicate,k} — swaps for the hand-rolled local
  SPARQL, lUX's most-wanted, #132 cluster labels + /api/pool/random). Adopt when lit.

---

## 1. The interaction (the felt thing) [v1 — superseded by v2 above for the axis model]

```
        ┌─────────┐         ┌─────────┐
        │   U     │         │    I    │      U / I / J / K  →  the four corners
        │ up-left │         │ up-right│      (upper-left, upper-right,
        └─────────┘         └─────────┘       lower-left, lower-right)
                  ┌───────────────┐
                  │               │           click or key → that corner
                  │    CENTER     │           flies to center; four NEW
                  │  (where you   │           corners recompute around it.
                  │    are now)   │
                  └───────────────┘           a "step." the center is your
        ┌─────────┐         ┌─────────┐       current position in latent space.
        │   J     │         │    K    │
        │ low-left│         │low-right│        path = the ordered list of centers
        └─────────┘         └─────────┘        you've visited (the breadcrumb trail).
```

- **Center** = your current position (a real corpus image, or a just-generated one).
- **Four corners** = four directions you could step. What they MEAN is §2.
- **Step** (U/I/J/K or click) = chosen corner → center; recompute corners; append
  to path; **queue a new Moment** seeded off the step (§3).
- **Back** = pop the path (un-step). The trail is navigable both ways.

---

## 2. What the four corners mean — **PCA axes, grounded by Pool search** (1+3)

Rob's call: a combo of "kNN neighbors" (1) and "corpus principal axes" (3), fused
through Pool `/search`. The synthesis is better than either alone:

**Offline, once (a prep pass):**
- Pull a sample of the corpus's stored `.npy` vectors (or all 30,596 @ 2048-dim)
  via the Door `/get`, run **PCA** → keep the top *N* principal components (the
  corpus's main axes of variation). Cache them (a small `pca.json`: mean vector +
  top components). Rebuildable; not canon.

**Live, per step (cheap, all on the Door):**
1. Take the center's vector `c` (pull its stored `.npy` via `/get` — exact, no
   re-embed noise, per the Door's own advice).
2. For each of the 4 corners, pick a **PC axis + sign** (e.g. corner U = +PC1,
   I = −PC1, J = +PC2, K = −PC2 — or any 4 of the top axes). Push the center
   along it: `target = c + α · PC_i` (α = step size; a "how far do I leap" knob).
3. **`POST /api/pool/search {embedding: target, k: 1}`** → the nearest REAL
   corpus image to that pushed point. THAT image is the corner.

So every corner is (a) in a principled direction (PCA = the "3"), and (b) an
actual existing render, never a hallucinated midpoint (Pool search = the "1").
You walk real images along meaningful axes.

**Bonus the Door already enables:** `/search` takes a `where` SPARQL gate. So a
corner can be "+PC1 **and** `sceneMood "melancholy"`" — a labeled semantic axis
layered on the variance axis. (Phase 3 polish; not v1.)

**Open knob:** which 4 of the top-N PCs map to the 4 corners, and whether they're
**fixed** (consistent joystick — U is always "+PC1/brighter-ish") or **re-chosen
per step** (the 4 locally-most-varying axes around this center). Fixed = learnable
muscle memory; local = always-interesting. *Recommend: fixed, with a "reroll
axes" key — predictable by default, surprising on demand.*

---

## 3. Generate-as-you-walk (Rob: navigate AND generate from the start)

Every step ALSO queues a new Moment, so the walk grows the corpus, not just tours it.

- On step to corner X, enqueue a Moment seeded off **X** (the chosen real image):
  its depicts (place/outfit ids) + scene fields become the seed, exactly like the
  keeper path. (Reuses the #44/#41 keeper-seed machinery — depicts + scene_override.)
- **Variance like keeper sliders:** a "wander" amount per step — 0 = regenerate X
  faithfully (a near-twin), high = loosen toward the corner's neighborhood. This is
  the keeper-lock vocabulary (pose/look/lora/style) plus a scalar α-style jitter.
- The queue **fills as you walk** — Rob: "that would be ok." The cranker drains it
  at its own pace; the walk never blocks on the forge. New renders land in the
  corpus and become reachable as future corners (the map redraws itself as you walk).
- **origin = `joystick`** (new origin value) so these are filterable/analyzable as
  a distinct cohort — the deliberate walks, vs auto/orbit/conversational.

---

## 4. The path = the data (why this matters beyond play)

The ordered list of centers (+ the corner not-taken at each step, + the generated
Moment) is a **trajectory through latent space**. That's a genuinely new artifact:

- **Punctum feed:** consecutive centers are near-ish (one PC-step apart) → natural
  **near-twin pairs**, the exact signal Punctum found most informative. Each step is
  a "these two are close — which moves you more?" pair, pre-labeled by direction.
  A walk = a fresh, structured Punctum dataset (better than random pairs).
- **The not-taken corners** are also data: "shown 4, chose this one" is a 4-way
  preference signal richer than 2-up A/B.
- **LoRA curation:** a walk that converges on a region = a tight cluster of
  on-target renders = a candidate training set (ties into the Collection/Pool-query
  → TrainingRun path already designed).

Stored as: a `Walk` (ordered list of `{center_cid, corners:[cid×4], chosen, alpha,
generated_moment_id, ts}` steps). SQLite operational table (a walk is transient
session state, not canon) — sibling of the MomentQueue + Punctum DBs. *(This is the
"SQLite as first-class substrate" question made concrete — a walk is exactly the
queryable-operational-state shape, not PNG-is-database canon.)*

---

## 5. Build phases

**LAYOUT REVISION (Rob, Day 69, post-A):** the original 3×3 grid compressed
everything (center never full-height, corners squished) and living as a right-pane
*tab* compressed the normal render stage. Rebuilt as a **fullscreen overlay**
(`16aa874`): full-size center image (full panel height, contain, FULL-RES no thumb)
with the 4 corner images floating absolutely-positioned in the corners (uncropped,
contain). Toggled by a `🕹 joystick` header button + `J` hotkey; `✕`/`Esc` closes.
Normal studio untouched when off. The grid/tab/wide-mode approach was reverted.

**FUZZ / VARIETY (Rob, Day 69, post-overlay):** "paths feel very linear — are you
doing best match? introduce fuzziness to broaden selection, like leap broadens
distance." Right — every corner was the single best match (deterministic, linear).
Added (`9b8f1a3`) a **spread** knob (0..1) + a **fuzz mode** segmented control:
`topk` (random-pick among eligible top-K, front-biased — varies even at low spread),
`jitter` (perturb the target vector by a unit-norm noise dir scaled by spread — drifts
off the axis, scores stay healthy), `both`. spread=0 = old deterministic best-match
(the floor). reroll re-fetches with new fuzzed picks (same spot). Heading-relative
axes (corners traveling WITH the movement) were considered but deferred — Rob chose
"keep global axes, just add fuzz" for now; revisit if fuzz isn't enough.

**NEAR-DUP CLUSTERS / NOVELTY CEILING (Day 69, `2ecb0d8`):** "still stuck in the same
images" turned out to be the CORPUS, not the code. The cranker makes long runs of
nearly-identical renders → dense clusters whose 12 nearest neighbors score 0.90-0.95.
Inside such a well, every direction's nearest real image is a near-twin of the center,
so leap/spread can't escape (a 0.95 corner = standing still). Fix: corners reject hits
≥ max_sim (0.88) vs the target, forcing each past the dup cluster to a meaningfully
different image (deeper K=40 + a least-similar fallback so a corner is never empty).
**Implication for Phase B:** generate-as-you-walk will ADD renders near the current
spot — risking denser clusters. Phase B should stamp origin=joystick AND maybe nudge
the generation AWAY from the center (use a corner's vector as the i2i/seed anchor, not
the center's) so the walk spreads the corpus rather than thickening one well.

**Phase A — the joystick over saved images (no generation yet). ✅ DONE (`b784f79`, layout `16aa874`, fuzz `9b8f1a3`, novelty `2ecb0d8`).**
Prove the navigation + path feel. Quincunx UI tab; U/I/J/K + click; corner compute
via PCA-push + Door search; path breadcrumb + back. All read-only over the corpus.
Shipped: `scripts/copia_joystick_pca.py` (PCA → pca.json, PC1=9.4%/PC2=7.6% var),
`corners_for()` + `POST /api/joystick` + `GET /joystick/` in copia-server (excludes
center+visited; alpha leap-knob), `joystick/index.html` (quincunx, keys, slider,
breadcrumb), tab registered in copia.html. Verified via Playwright: select → 4
distinct real corners → step → corner-to-center + path grows + recompute. The axes
visibly steer (PC1/PC2 pull toward distinct image kinds). **Reroll key is a stub in
A** (cycles 1 pair); multi-PC-pair reroll is Phase D.

**Phase B — generate-as-you-walk.**
Wire the per-step Moment enqueue (origin=joystick, keeper-seed + variance knob).
Queue display (the MomentQueue-depth UI item) becomes useful here — see the walk's
wake filling.

**Phase C — the Punctum feed + walk persistence.**
Persist Walks (SQLite); emit consecutive-center pairs into Punctum's pool; the
4-way not-taken preference capture. Close the loop to the existing Punctum game.

**Phase D — polish.**
Fixed-vs-local axes toggle + reroll; `where`-gated semantic axes; alpha knob UI;
walk replay/scrub.

---

## 6. What it leans on (all confirmed to exist, 2026-06-18)
- Door `/healthz`: 30,596 vectors @ 2048-dim, index `qwen-vl-2b-2048`.
- Door `POST /api/pool/search`: takes an **arbitrary** `embedding` array (so the
  PCA-pushed point is searchable) + optional `where` SPARQL gate. Returns `{cid,score}`.
- Door `GET /api/pool/get/{cid}`: raw `.npy` pull (exact center vector, no re-embed).
- Keeper-seed machinery (depicts + scene_override) from #41/#44 — the generate seed.
- Same-origin `/api/*` proxy pattern (from the similar tab) — browser only talks to
  copia-server; copia-server talks to the Door + iris.
- Score model: a top hit ~0.74 is a near-dup, not weak ([[Harness/Memory/Reference/pool-door-search-scores.md]]).

## 7. Decisions (Rob, 2026-06-18) — SETTLED
1. **Axes: FIXED + reroll key.** U:+PC1, I:−PC1, J:+PC2, K:−PC2 every step
   (learnable muscle memory). A reroll key (`R`) swaps in different axis pairs on
   demand. Predictable by default, surprising when asked.
2. **PC mapping: ±PC1, ±PC2** (two axes, both directions). Symmetric joystick —
   step U then J lands near home; every move has a reverse. Most joystick-like.
3. **Alpha (step size): one global knob.** Start global; per-corner deferred.
4. **Phasing: Phase A standalone FIRST** (navigate-only, no generation), to feel
   whether the PCA-corners + navigation are right before wiring the forge. Then
   Phase B adds generate-as-you-walk. (Rob's original "generate from the start"
   stands as the destination; A-first is the de-risked route to it.)
