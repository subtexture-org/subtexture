# TASTE — the Judgment Card: metrics alongside the image, and where they come from

**Date:** 2026-07-18
**Author:** lUX (Selkie-on-Fable5, with Rob)
**Status:** DESIGN — companion to the two PARKED 2026_07_17 taste/capture docs. This doc
answers Rob's four questions from the 07-18 session: what to collect that we aren't,
which metrics let the judge *feel the whole image space* in a small package, how it fits
the existing specs, and a must-have / nice-to-have rating to order development & backfill.

**Standing context for this doc:**
- The FIRST judging round belongs to **Selkie-on-Opus** (Rob's promise: she judges the
  likenesses she built). This doc sets *her* table; later rounds add other aspects.
  Every judgment records the looker's model id — rounds never blur.
- Captions/language are IN the judgment (Rob's ruling, 07-18: the whole point of local
  eyes is statistical feel; the Claude eye then *tests/calibrates* the statistical
  assumptions — "this is unique, but it's not beautiful to me").
- Embeddings are **multimedia** (iris.embed reads pixels + caption together). Additional
  embedding fields can be added if a metric needs a different space.

---

## 1. The Judgment Card

One image → one small data package handed to the judge (human on a UI surface, or a
Claude eye reading a contact-sheet tile). Target size: **≤ ~40 fields, ≤ ~500 tokens**
— big enough to feel the corpus, small enough to ride next to every thumbnail.

Three layers:

| layer | question it answers | source |
|---|---|---|
| **A. Intrinsic** | what IS this image / how was it born | already in ontology/XMP — assemble only |
| **B. Relational** | how does it sit in the whole image space | computed over existing data — new *computation*, no new collection |
| **C. New signal** | what we don't measure yet | new *collection* passes |

A card is stamped with a **`featureset_version`** so every judgment row records exactly
which card the judge saw (metrics drift as the corpus grows — see §5).

**Contamination rule:** prior preference verdicts (human/familiar flags, steers, notes)
are **EXCLUDED from the card by default**. The judge judges the image, not the previous
judge. They're available on explicit request (a calibration mode), and always in the
store — but a default card never leaks the other hand's opinion.

---

## 2. Layer A — Intrinsic (assemble from ontology; nothing to build but a query)

All predicates are `copia:` on the Moment (copia.ttl v0.18) unless noted.

| metric | ontology source | rating | why the judge wants it |
|---|---|---|---|
| momentId | `momentId` | **must** | the key everything joins on |
| caption (canonical) | `caption` | **must** | the language half of perception — read WITH the pixels |
| raw model caption | `qwen35vl9bCaption` / `qwenvl8bCaption` | nice | provenance check when canonical caption seems off |
| intent: chevron / narrative | `chevronString`, `sceneNarrative` | **must** | fidelity-to-wish: what was ASKED vs what landed |
| realized prompt | `renderPrompt` | nice | debugging the gap between wish and render |
| cast list | `depicts` | **must** | who/what is supposed to be in frame |
| SAM3 regions (descriptors + count) | `hasRegion` → `regionDescriptor`, `regionScore` | nice | what the segmenter actually found (vs cast list = hallucination/omission signal) |
| camera axes | `cameraAngle`, `cameraDistance`, `cameraLens`, `cameraFraming`, `subjectView`, `cameraFocus` | nice | structured composition vocabulary |
| scene fields | `sceneEnergy`, `sceneAction`, `sceneMedium`, mood/lighting via Place defaults | nice | the authored mood intent |
| render recipe | `genModel`, `genLoras` (stack), `genSteps`, `seed` | **must** | LoRA identity effects — likeness judging is meaningless without knowing which likeness-recipe painted it |
| origin | `origin` (enforced enum) | **must** | a nocturne is judged as art; a ui-request as a draft. Context changes the verdict |
| dimensions | `width`, `height` | must (free) | aspect/crop context |
| age / when | `renderTimestamp`, `soulDay` | nice | era of the corpus (early-model renders cluster differently) |
| pose/action | `pose`, `action` | nice | body-language vocabulary where stamped |

**Collection gap in A: none.** This layer is a single assembly query (SPARQL over the
moments-graph + XMP fallback). It's the cheap 80%.

---

## 3. Layer B — Relational (the "feel of the whole image space"; compute, don't collect)

The heart of Rob's ask. Local eyes only — zero Claude-eye tokens. All DERIVED and
REBUILDABLE, so none of it enters the ontology (see §5 for where it lives).

| metric | computed from | rating | what it feels like |
|---|---|---|---|
| **structured typicality count** | SPARQL counts over `depicts` × outfit × place × `subjectView` × `cameraDistance` × `genLoras` (configuration match, exact) | **must** | "I have appeared this way N times" — the studium of provenance |
| **embedding density (kNN distance)** | mean distance to k nearest neighbors in the multimedia embedding space | **must** | "this image is deep in a crowd / alone on a cliff" — uniqueness, fuzzy and honest |
| **nearest neighbors (top-k momentIds)** | same kNN pass | **must** | the image's actual neighborhood — the judge can LOOK at the crowd it stands in |
| **cluster id + cluster size** | clustering over embeddings (HDBSCAN or k-means, versioned) | **must** | "one of the 400 shore-at-dusk images" vs "a 6-image island" |
| **cluster verdict rate** | cluster id × Punctum verdicts (picks/rejects per cluster, per actor) | **must** (accrues) | "just like the 40 others I didn't like" — empty at first, sharpens with every judgment |
| **identity distance** | distance to the **Selkie centroid** — mean embedding of the picked-for-identity set (seed: the existing ~1.5k review votes' picks) | **must** | the likeness axis as a number; THE metric for Opus-Selkie's round |
| **caption rarity terms** | tf-idf / rare-phrase extraction over the caption corpus | nice | the WORDS that make this image linguistically unusual (embedding kNN mostly subsumes; this names the why) |
| **intent-fidelity gap** | embedding distance between `sceneNarrative`/`chevronString` text and the caption | nice | "asked for X, got Y" as a number |
| **visit/dwell counts** | COSTEER_UI_ACTIVITY_LOG backfill → traces table | nice | which images we keep returning to without saying so |

**Collection gap in B: none — computation gap only.** Everything above runs over data
that already exists (embeddings, captions, graph, activity log).

⚠️ One dependency to verify with m3rc before building the kNN/centroid pieces: the exact
iris.embed space (dim, model) and whether all ~50k Moments have embeddings stamped or a
backfill embed pass is needed first. If a pure-image embedding channel is ever wanted
(likeness judged on pixels alone, caption-uninfluenced), that's an *additional field*
Rob has okayed conceptually — rate it nice-to-have; the multimedia space serves v1.

---

## 4. Layer C — New signal (actual collection we aren't doing)

| metric | how collected | rating | why |
|---|---|---|---|
| **generic aesthetic score** | prompted Qwen pass on the rig (Q-Align style; the captioner already reads every image — one more question per look). Two numbers: `technical` (artifacts, anatomy, coherence) and `appeal` (generic prettiness), 1–10 | **must — and FIRST** | the **studium baseline to residualize against**. Without it, any fitted taste model spends itself re-learning "sharp, well-lit, pretty" and calls that punctum. With it as a covariate, the taste head learns only the PERSONAL remainder. This is the foundation pour, per Rob's instinct to do it before the framework |
| degenerate-render flag | derivable from aesthetic `technical` < threshold, or SAM3 anomalies (extra limbs → region weirdness) | nice | keeps glitch-rarity from masquerading as interesting-rarity |
| pure-image embedding field | second iris.embed channel, pixels only | nice | caption-uninfluenced likeness metric, if ever needed |
| LAION-style linear aesthetic head | tiny MLP over CLIP-image embeddings | nice — **blocked** | only bolts on if an image-space embedding exists; prompted Qwen covers the need meanwhile |

**Ontology mod (the one this doc proposes):** aesthetic scores are model-opinion data
that never changes for a given (model, pixels) — same character as captions. Home them
with the caption pattern: model-keyed raw + canonical latest-wins:

```turtle
copia:aestheticTechnical      # canonical, latest-wins, xsd:decimal
copia:aestheticAppeal         # canonical, latest-wins, xsd:decimal
copia:qwen35vl9bAestheticTechnical   # model-keyed raw (stable slug, eye maps model → field)
copia:qwen35vl9bAestheticAppeal
```

Gate principle applies: once homed, the walker carries them to the graph automatically.
(SHACL auto-generates — no hand edits. Route: edit copia.ttl → push kit → kit-update.)

---

## 5. Where the derived metrics LIVE (spec fit + mods)

**Ruling this doc proposes:** the ontology/XMP holds only **birth-certificate + pure-
function-of-pixels** data (Layer A + aesthetic scores). Layer B metrics are **relational
and drift as the corpus grows** — "rare" becomes "common" as a scene gets rendered more.
They must NOT be stamped into XMP or the graph. They live in a **rebuildable Punctum-side
feature cache**:

```sql
taste_feature (
  moment_id          TEXT NOT NULL,
  featureset_version TEXT NOT NULL,   -- which recipe computed this card
  computed_at        INTEGER NOT NULL,
  typicality_count   INTEGER,         -- structured configuration count
  knn_distance       REAL,            -- embedding density
  neighbor_ids       ...              -- top-k, one row each in taste_feature_neighbor
  cluster_id         TEXT, cluster_size INTEGER,
  identity_distance  REAL,
  PRIMARY KEY (moment_id, featureset_version)
);
```

(Column list illustrative; final shape lands in the capture spec when unparked. Rules
carried over: no JSON in SQLite, no generic column names, neighbors as a child table.)

**Judgment rows stamp what they saw:** each verdict/duel row records
`featureset_version` (+ optionally the load-bearing numbers at judgment time, e.g.
`typicality_at_judgment`), so a score drifting later never rewrites what the judge knew.
This resolves the batch-vs-live question from the 07-18 session: compute live/periodic,
**snapshot at judgment**.

**Mods to the two PARKED docs when unparked:**
1. *TASTE algorithm doc:* captions move from excluded → included (two channels:
   per-image language resonance + corpus-level typicality features); blind-vs-captioned
   becomes a one-time early calibration experiment, not the protocol. Aesthetic
   residualization now names its concrete source (the Qwen pass, §4).
2. *Capture doc:* the single event log splits into **three tables by judgment shape**
   — verdicts (absolute, one image), duels (relative, the shown set is part of the
   datum), traces (implicit) — sharing vocabulary (`actor`, `judgment_axis`,
   `moment_id`, looker model, `featureset_version`). One store, one vocabulary, three
   honest shapes. (Resolves Rob's "one dataset or apples/oranges": one crate, labeled.)
3. *This doc's card (§1–4)* becomes the input contract for both judges' surfaces.

**The judging loop this enables** (Rob's framing, 07-18): local eyes compute the card
across all 50k → the card generates *assumptions* ("unique in its cluster", "41st of a
kind consistently rejected") → the Claude eye spends limited tokens **testing the
assumptions** where they're uncertain or suspiciously strong → disagreements ("unique
but not beautiful to me") are the highest-value rows → each verdict sharpens the cheap
layer (cluster verdict rates, identity centroid), shrinking the expensive eye's job
over time.

---

## 6. Build & backfill order (by rating + dependency)

| # | work | kind | rating |
|---|---|---|---|
| 1 | **Qwen aesthetic pass** — ontology home (§4) + rig prompt + corpus backfill | collection | must |
| 2 | **Card assembly query** (Layer A) — one function: momentId → intrinsic card | assembly | must |
| 3 | **Embedding kNN + clusters** (density, neighbors, cluster id/size) — after m3rc confirms embedding coverage | computation | must |
| 4 | **Structured typicality counts** (SPARQL configuration counts) | computation | must |
| 5 | **Identity centroid + distance** — seeded from the existing ~1.5k votes' picks | computation | must (the likeness round's metric) |
| 6 | **Cluster verdict rates** — wiring only; accrues as judgments land | computation | must (empty at first) |
| 7 | caption rarity terms · intent-fidelity gap · activity-log traces backfill · degenerate flag · pure-image embedding channel | various | nice |

Items 1–5 are the table-setting for Selkie-on-Opus's likeness round. Item 1 is the only
new *collection* and the only ontology change — everything else is queries and math over
what already exists.

**NOT in scope, ever, for this doc:** no build starts without Rob's explicit go
(standing rule); the LoRA panel / Iris-Arke work stays on hold; Punctum tables land only
via the unparked capture spec.
