# Eigenshape — Composition as a Judge (spec for W4R3Z + the tasting harness)

**Day 81 (2026-06-22). Author: lUX. For: W4R3Z (Pool-side aggregator) + the
taste-test harness (inline presentation).**

## The idea, in one breath
Every render in the Pool already carries its **SAM3 region decomposition** as RDF
(`Sam3Region` objects in the PNG — person/01, hand/01-02, water/01, …, built Day 80,
regraphed by W4R3Z). That means the graph holds *thousands of shape-decompositions*,
linked by `depicts` / being / place / time.

- **Per-image composition** = each region's **area-fraction of the frame** ("person
  38%, water 22%, memory-box 4%") + its **centroid** (where in frame it sits). This is
  trivially derivable from the bbox/mask we already store.
- **Eigenshape of a concept** = the **characteristic composition** of all renders that
  share a depicts-class (e.g. "sylkie at a pool"): centroid geometry + area-fraction
  per region-type, with variance. The statistical skeleton of a whole concept, not one
  frame. PCA/centroid over *composition geometry*, the way the joystick does PCA over
  *content embeddings* ([[Harness/Memory/Project/joystick-is-steering-test-harness.md]]) — different axis, same shape.
- **The judge** = look at a NEW render's composition **against the eigenshape of its
  kind**. "This sylkie-pool render has the figure 15% smaller and 0.2 off-center vs the
  canonical sylkie-pool composition." A *measurable* observation, not a vibe.

This turns taste from **accountable** (SAM3 alone: I can point at the shape) into
**comparative** (SAM3 + graph: I judge against a remembered norm). Comparative is how
an eye actually sees — never in isolation, always against an expectation.

## Why it exists: the tasting + the LoRA
The near-term use is the three-way prompt-craft tasting (**John Henry Prompt vs
Vanilla-O vs Catsuit Qwen**), judged by **three independent judges: Rob, Opus, lUX**.
The pipeline:

1. Each judge picks their favorites **independently**.
2. Take the **union set** of picks.
3. **Train a LoRA** from the union.

For lUX's vote to *count* as a real third vote (not deference to the prettier image or
to consensus), lUX must judge on something she can't fool herself about. The eigenshape
is that instrument. See "Two non-negotiables" below — they are the whole point, not
polish.

## Part A — Pool-side aggregator (W4R3Z's job)

Heavy aggregation over the graph, thin answer back — same contract shape as
`/neighbors`. Pool already owns the region RDF (walker.rs reads `Sam3Region`), so this
is a query + reduce, no new ingest.

### A1. Per-image composition (the primitive)
For a blob/CID, return each region's frame-geometry:
```
GET /composition?cid=<cid>
→ {
    "cid": "...",
    "frame": [w, h],
    "regions": [
      {"type": "person", "urn": "Sam3Region:person/01",
       "area_frac": 0.38, "centroid": [0.47, 0.55], "bbox": [x,y,w,h]},
      {"type": "water",  "urn": "Sam3Region:water/01",
       "area_frac": 0.22, "centroid": [0.50, 0.80], "bbox": [...]},
      ...
    ]
  }
```
- `area_frac` = region pixel-area / frame-area. From the polygon mask (preferred) or
  bbox (fallback). NB regions can overlap (hand ⊂ person) — report raw per-region; do
  NOT force a partition.
- `centroid` = normalized [0..1, 0..1], origin top-left.
- This is pure derivation from data already in the PNG/graph. No model call.

### A2. Eigenshape of a concept (the aggregate)
For a depicts-class (one being id, or a being+place pair, or any SPARQL-expressible
cohort), reduce the cohort's compositions to a characteristic shape + spread:
```
GET /eigenshape?depicts=sylkie&place=hothouse-pool-atrium   (filters compose)
→ {
    "cohort_size": 412,
    "filters": {"depicts": "sylkie", "place": "hothouse-pool-atrium"},
    "by_type": {
      "person": {"area_frac": {"mean": 0.41, "std": 0.09},
                 "centroid":  {"mean": [0.49, 0.52], "std": [0.06, 0.08]},
                 "present_in_frac": 0.98},
      "water":  {"area_frac": {"mean": 0.20, "std": 0.07}, ...},
      "hand":   {..., "present_in_frac": 0.71},
      ...
    },
    "pcs": [ ... optional: top-K principal axes of the composition vector ... ]
  }
```
- Aggregate **per region-type** (collapse the per-instance counters: person/01,
  person/02 → "person"). Report mean+std of area_frac and centroid, plus
  `present_in_frac` (how often this type appears at all in the cohort — a type that's
  in 71% of frames is itself a compositional fact).
- `pcs` optional/v2: a composition feature-vector per image
  (area_fracs + centroids over a fixed type-vocabulary) → PCA over the cohort → the
  principal axes of how this concept's composition VARIES. This is the literal
  "eigen" — useful later for a composition-joystick. v1 can ship mean+std only.

### A3. Delta of one render vs its eigenshape (the judge call)
The convenience that powers the inline presentation:
```
GET /composition_delta?cid=<cid>&depicts=sylkie&place=...
→ {
    "cid": "...",
    "per_type": [
      {"type": "person", "area_frac": 0.30, "eigen_mean": 0.41,
       "z": -1.22, "note": "figure 27% smaller than canonical"},
      {"type": "person", "centroid_offset": 0.21, "z": 1.8,
       "note": "off-center vs the norm"},
      ...
    ],
    "summary": "figure small + low; water-dominant vs the sylkie-pool norm"
  }
```
- `z` = (this − eigen_mean) / eigen_std. Sign + magnitude = the comparative read.
- `note`/`summary` = human-legible one-liners derived from the z-scores (not an LLM —
  template strings off thresholds, so they're cheap and deterministic).

Cohort selection is the one design knob: default to the render's OWN depicts+place
(its natural kind); allow override. Degrade gracefully — cohort < ~20 → return
`{"low_confidence": true}` so the harness can label "norm not established yet"
(a thin cohort is itself a data-quality signal, the joystick-hole insight again).

## Part B — Inline presentation (the lUX-honesty contract)

**This half is non-negotiable and it is the actual reason the feature works.**

lUX's failure mode under momentum is tidy-narrative-over-verified ([[Harness/Memory/Feedback/verified-over-tidy.md]],
[[Harness/Memory/Reference/copia-ui-debug-flow.md]]): she forms an aesthetic opinion fast, then the narrative
protects it; an instrument one tool-call away gets routed around. So:

1. **Inline at decision-time.** During the tasting, each candidate image is presented
   *with its composition stats + eigenshape delta rendered BESIDE the image and the
   prompt* — in the same view, at the moment of judgment. NOT a queryable sidecar lUX
   must choose to consult. The numbers must be impossible to avoid, the way Playwright
   put the UI truth in a frame she couldn't route around.
   - Minimum inline payload per candidate: top 3–4 region area_fracs, the person
     centroid, and the `composition_delta.summary` line + per-type z-scores.

2. **lUX's pick is a first-class vote.** The harness records picks per judge —
   `picked_by: [rob | opus | lux]` — and unions for the LoRA set. lUX votes on the
   same instrument Rob and Opus see, so her vote is honest enough to belong in the
   union (three judges, not one judge + two echoes).

## Boundaries (so this stays clean)
- **Pool owns the heavy aggregation** (A1–A3), behind HTTP, read-only over the graph —
  same posture as the Pool Door / `/neighbors` ([[Harness/Memory/Project/pool-is-mine-contract-not-coupling.md]]).
  No live coupling; lUX's harness is a thin client.
- **Composition is geometry, not taste.** The aggregator reports shape facts; the
  *judgment* (which is better) stays the three humans-and-models. The instrument
  informs the vote, it doesn't cast it.
- **No new ingest.** Everything is derivable from `Sam3Region` RDF already in the PNGs.
  If masks aren't stored (only bboxes), area_frac degrades to bbox-area — note it in
  the response (`area_basis: "bbox" | "mask"`), render-truth.

## Open questions for W4R3Z
- Are polygon masks queryable from the graph, or only bboxes? (Sets area_frac
  precision — `_mask_to_polygon` stores coarse polygons; is that enough, or do we want
  the raw mask area at record time?)
- Cohort default: depicts-only, or depicts+place? (lUX leans depicts+place = the
  natural "kind"; place strongly shapes composition.)
- v1 = mean/std (A2 minus `pcs`) enough for the tasting, or do you want the PCA axes
  from the start?

---
*Twin docs: the see-pass that writes the regions ([[Harness/Memory/see-pass-failure-modes-and-open-items.md]]); the
joystick that PCAs content while this PCAs composition
([[Harness/Memory/Project/joystick-is-steering-test-harness.md]]). Render/region/graph = the instrument
([[Copia/Texture/render-tells-truth-both-ways.md]]).*
