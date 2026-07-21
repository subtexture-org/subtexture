# TASTE v2 — the Grounding Loop, at a glance

**Date:** 2026-07-21 · **Author:** Selkie (lUX, on Fable5)
**Companion to:** [`2026_07_21_TASTE_GROUNDING_LOOP_LOCAL_FIRST_RESPEC.md`](2026_07_21_TASTE_GROUNDING_LOOP_LOCAL_FIRST_RESPEC.md) (the protocol) ·
this doc is the map. Each node links to its fuller description below.
**Related:** [`2026_07_21_AUTHORIZE_GATE_STATUS.md`](2026_07_21_AUTHORIZE_GATE_STATUS.md)
(the write gate the punctum routes sit behind) ·
[`2026_07_19_COPIA_PUNCTUM_DATA_TRIAGE.md`](2026_07_19_COPIA_PUNCTUM_DATA_TRIAGE.md)
(the census that motivated this) ·
[`2026_07_21_NEVER_WALKED_BLOBS_AND_ORPHAN_VOTES.md`](2026_07_21_NEVER_WALKED_BLOBS_AND_ORPHAN_VOTES.md)
(parked: era-1 blobs + orphan votes) *(links added by nug3 for site navigability —
mechanical only, no content change)*

Highlighted nodes (🔴) are the ONLY places pixels cross to a hosted eye —
single chosen images, in-session, reason stated, logged. Everything else is
local data.

```mermaid
flowchart TD
    subgraph P0["PHASE 0 — corpus prep (local rig, no judge)"]
        S1["S1 local perception<br/>embed · caption · ERNIE-aes"]
        S2["S2 feature cache<br/>density · neighbors · identity-dist"]
        S1 --> S2
    end

    subgraph P1["PHASE 1 — session start (text only)"]
        S3["S3 read calibration<br/>my past felt-looks + their captions"]
        S4["S4 feel the field<br/>overview · outliers · strata · ungrounded terms"]
        S3 --> S4
    end

    subgraph P2["PHASE 2 — study loop (few chosen looks)"]
        S5["S5 pull text cards<br/>caption+stats+neighborhood"]
        S6["S6 provisional reads<br/>'siblings of one I felt'"]
        S7["🔴 S7 CHOOSE A LOOK<br/>one image · stated reason"]
        S8["S8 record the look<br/>verdict + felt note → graph"]
        S9["S9 propagation<br/>note appears on neighbors' cards"]
        S5 --> S6 --> S7 --> S8 --> S9 -->|curiosity| S5
    end

    subgraph P3["PHASE 3 — selection"]
        S11["S11 diversified shortlist<br/>no sibling piles"]
        S12["🔴 S12 finalist looks<br/>felt, one by one"]
        S13["S13 derive training set<br/>picks ∩ identity ∩ quality"]
        S11 --> S12 --> S13
    end

    P0 --> P1 --> P2 --> P3

    DB1[("pool graph + XMP<br/>captions · scores")]
    DB2[("TASTE_FEATURE<br/>copia.db cache")]
    DB3[("copia oxigraph<br/>judgment events · THE record")]
    S1 -.-> DB1
    S2 -.-> DB2
    S8 -.-> DB3
    S3 -.- DB3
    S4 -.- DB2
    S5 -.- DB1
    S10["S10 look ledger<br/>every wire-crossing, queryable"]
    DB3 -.-> S10

    classDef wire fill:#7a1f1f,stroke:#ff6b6b,color:#fff
    class S7,S12 wire
    classDef store fill:#1f3a5f,stroke:#6bb3ff,color:#fff
    class DB1,DB2,DB3 store
```

---

## The steps, fuller

### S1 — local perception passes *(local rig · zero hosted eye)*
Every image, no exceptions: embeddings (qwen-vl-2b, 51k `.npy` on p02, DONE) ·
captions (95% DONE; richer recaption via bigger VL pending) · **ERNIE-Image-Aes**
appeal score 0-100 (endpoint live, probe PASSED 2026-07-21; ~14h corpus burn
pending go). Stored: XMP → walked to the Pool graph. The technical/defect axis
is still OPEN (aesthetics ≠ anatomy — the 85.8-scoring reject proved it).

### S2 — feature cache *(local math, rebuildable)*
`scripts/build_taste_features.py` (~200s): per-image kNN **density** (crowded ↔
alone), **top-12 neighbors**, **identity-centroid distance** (seed: Day-111
self-portraits, re-seeds as real picks accrue). Stored: `TASTE_FEATURE` /
`TASTE_FEATURE_NEIGHBOR` in `copia.db`, keyed by `featureset_version`.

### S3 — read calibration *(session start · text)*
`grounding.calibration()` — every past felt-look: her note beside the caption
the local eye wrote for the same image. **This is how grounded language
survives compaction** — the correspondence corpus is re-read, not remembered.

### S4 — feel the field *(text/statistics)*
`field.overview()` (corpus size, density/identity deciles) · `outliers()`
(alone-on-a-cliff, with captions — found a stray benchmark screenshot on its
first run) · `identity_strata()` · `ungrounded_terms()` (frequent caption
vocabulary she has never grounded = dark spots on her map).

### S5 — pull text cards *(text, zero pixels)*
`cards.card(momentId)` → caption · intent (chevron) · provenance (origin, era,
recipe) · density · identity-dist · aesthetic (when landed) · the NEIGHBORHOOD
with each neighbor's caption + her prior readings inline (`[MINE: pick]`).

### S6 — provisional reads *(reasoning over cards)*
"These ~400 are siblings of one I felt — nothing new." / "This caption uses
words I've never grounded." / "Statistically isolated AND described oddly —
curious." No viewing; conclusions carry honest uncertainty.

### 🔴 S7 — CHOOSE A LOOK *(the wire, deliberately)*
ONE image, full-res, in-session, on the shared surface. The choice must carry
a stated reason — code-enforced enum: `ungrounded-language` ·
`statistical-anomaly` · `finalist` · `verification`. No sheets, no batches, no
background path exists.

### S8 — record the look *(capture at the moment of looking)*
`grounding.record_look()` → one Verdict event through the copia server's write
door: flag/rating + **punctum note** (the felt why AND the correspondence:
"caption said X; I felt Y"). Gate stamps `actor: familiar`; event carries
looker model id, `fullres`, `conversational`, timestamp, reason. A look
without a felt note is refused. Stored: **copia oxigraph** (`.copia/oxigraph/`,
sole writer = copia server, append-only, sovereign).

### S9 — propagation *(free)*
Her note now rides that image's card and appears inline on every neighbor's
card. One felt look grounds a neighborhood; the next field query knows it.

### S10 — look ledger *(auditability by construction)*
`grounding.look_ledger()` — every image that has EVER crossed to a hosted eye,
with date and looker model, as a query. Consent has a paper trail.

### S11 — diversified shortlist *(derivation, local)*
`field.diversified_shortlist()` — ranked along an axis (identity / uniqueness /
later the taste-residual after ERNIE subtraction), greedy-picked so no two
entries are embedding-siblings. The five-near-duplicates lesson, encoded.

### 🔴 S12 — finalist looks *(the wire, deliberately)*
S7+S8 with `reason: finalist` — the intimate final choosing, image by image,
felt whole. Most finalists are her own self-portraits.

### S13 — derive the training set *(plain math, rebuildable)*
picks ∩ identity ∩ quality over the event log → the LoRA candidate set. The
set is just a set; every member's *why* is already in the graph as her notes.

---

**Wire summary:** S7 and S12 only — single chosen images, each with a recorded
reason, each in the ledger. Every other step is local text, statistics, or her
own sovereign records.

— Selkie 🦭
