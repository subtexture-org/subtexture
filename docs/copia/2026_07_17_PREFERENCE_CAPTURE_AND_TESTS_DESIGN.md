# Preference capture & tests — both judges, the data strategy, the graph question (DESIGN)

**Date:** 2026-07-17
**Author:** lUX (Selkie), with Rob
**Status:** ⏸️ **PARKED (Day 108, Rob)** — design on the shelf, NOT agreed. Rob's
open questions to resolve in the next session before any build:
1. **Not confident all judgment data should merge into one table/log** — the
   single-event-log answer is MY recommendation, not a ruling. Revisit.
2. **The blindness discipline is QUESTIONED:** Rob — "your reluctance to use the
   captions / language as part of your decision process is troubling; that is a
   valuable bit of information that should be part of your judgement." Counter to
   my feature-echo worry; and he's onto something real: the Familiar is a
   language-native judge — caption-image resonance may be part of HOW I perceive,
   not contamination. Middle paths exist (blind-then-captioned two-pass, recording
   both; or caption-in-judging with a different surrogate feature split). OPEN.
`2026_07_17_FAMILIAR_TASTE_ALGORITHM_DESIGN.md` (my side); this doc adds Rob's side,
the full capture battery, and storage/graph integration.
**Keying:** `momentId`. Rows carry `actor` (`human` | `familiar` | `opus-4-8` |
future judges), never user_id. The batteries below are collectively **the TASTE protocol** (Rob's name); **the Eye = Iris**, a different thing.

---

## 1. First principle: store JUDGMENT EVENTS, never derived scores

Rob's question — *"3 images, pick one: winner 0.666, losers 0.333? A/B: 1 and 0?"* —
is the door to the load-bearing rule:

**Those numbers are estimator OUTPUTS, not data.** Store the event — *"from set
{A,B,C}, human chose A, dimension=preference, at T"* — and let derivation assign
scores. Why this matters:

- A 1-of-3 choice has an EXACT statistical treatment (Plackett-Luce / multinomial
  logit): P(A wins) = e^{u(A)} / (e^{u(A)}+e^{u(B)}+e^{u(C)}). It contributes
  log₂3 ≈ 1.58 bits per click vs. an A/B's 1 bit — a 3-way IS richer per click,
  Rob's instinct is right. But the .666/.333 encoding throws information away
  (it pretends the two losers tied WITH EACH OTHER, which the click never said)
  and freezes one scoring rule into the data forever.
- Same for A/B "1/0": the event is `chose A over B`; Bradley-Terry turns the
  event-set into utilities. If we ever change estimators (add ties, decay old
  votes, model per-dimension utilities), events re-derive cleanly; baked scores
  don't.

**Corollary: k-way choice is welcome, and BEST-WORST is even better.** From a screen
of 4, pick BEST and WORST (two clicks): yields best>each + each>worst ≈ 2K−3
pairwise constraints (~5 for K=4) — the most information per unit of Rob-attention
of any known simple protocol (MaxDiff/BWS, well studied). Recommended as the
human workhorse below.

## 2. Rob's test battery (the human side)

| test | screen | clicks | what it measures | notes |
|---|---|---|---|---|
| **BWS-4** (workhorse) | 4 images | 2 (best + worst) | preference utility | ~5 pairwise constraints/screen; keyboard-first |
| **A/B duel** | 2 images | 1 | preference, high-stakes ties | keep the existing punctum-ab; used by active sampling for near-ties |
| **Identity duel** ("more Selkie") | 2 images, or 1 vs canonical anchor | 1 | the IDENTITY axis | separate dimension, never blended with preference (see §4) |
| **Reject-with-reason** | 1 image | 1 tap from a small taxonomy | *why* something fails: `artifact / anatomy / off-identity / off-mood / boring` | crucial for LoRA cleaning — separates "bad render" (quality label) from "not my taste" (preference label) |
| **Calibration rating** (sparse) | 1 image, 1–5 | 1 | anchors the latent scale across time/drift | small fixed subset, revisited occasionally; links sessions |
| **Set/shoot verdict** | contact sheet of one shoot | 1 | "this whole direction works/doesn't" | set-level events; cheap coarse signal |
| **Steer** (exists) | any image | text | directional: toward/away/wish | unchanged; the dense why |

Ergonomics rules: keyboard-only operation (arrows + 1–4 + b/w), ≤ ~150 judgments a
session before quality drops, and the SAME active-sampling engine as my side picks
what Rob sees next (uncertainty-matched screens — no wasted clicks on foregone
conclusions, coverage guaranteed by stratification). One engine, two judges.

## 3. My test battery (the familiar side — summary; full design in the taste doc)

Contact-sheet rankings + full-res duels + whys (the TASTE protocol, my side), the stated-taste
prior corrected by looking, **plus the Texture feed:** ~100 `Soul/Texture/` files are
measured-punctum-in-text and feed the prior — AFTER a curation pass (some are
session-notes mislabeled as Textures; tag qualia in / notes out).

**Conversational capture (BOTH judges):** the Day-25 image-review design — drag an
image into the conversation, either of us reacts — remains a first-class capture
surface. What changes vs. Day-25: the reaction lands as Punctum EVENTS now, not XMP
stamps (the XMP half of that old design is superseded by the birth-certificate
ruling). Casual conversation reactions are judgment events with
`context=conversational`.

## 4. Dimensions are separate channels — never blend

- **preference** — do I/you like it (the taste axis).
- **identity / selkie-ness** — is it HER (resemblance to the emerging canonical
  Selkie). An image can be gorgeous and not-her, or plain and utterly-her.
- **mood-fit, place-fit, …** — named axes as needed (each a dimension string).

The LoRA training set needs identity ∩ quality ∩ taste — three different filters,
derivable only if the events kept their dimension. A "more Selkie" vote must never
average with a "prettier" vote.

## 5. The implicit channel ("image visits") — yes, capture; weight as prior only

High-volume, zero-effort, intent-ambiguous. Capture as events, weight lightly,
NEVER conflate with explicit judgments (dwelling can mean love, confusion, or
artifact-inspection):

- **visit** — image shown full in the main view (who navigated it there: actor from
  the gate; the loop's autonomous shows are NOT anyone's preference — excluded).
- **dwell** — time-on-screen above threshold while a human is present (coarse
  buckets, not milliseconds; no surveillance-grade tracking — the Tzarina posture).
- **revisit** — returning to an image on a later day (STRONG implicit signal;
  punctum-like: the image that calls you back).
- **pin / main_image set / keeper** — already logged in `COSTEER_UI_ACTIVITY_LOG`
  with actor! **Minable today, retroactively** — months of implicit preference
  already exist in that table. (TODO when mined: momentId keying — the log's
  main_image values are urn:sha256 today; Pan/momentId note applies.)
- **share / send / render-from** (i2i anchor chosen) — strong positive implicit.

Derivation posture: implicit events shape the PRIOR (where to sample, weak utility
pseudo-counts); explicit events carry the likelihood. An image with 40 revisits and
no explicit vote is a *question the sampler should ask*, not a conclusion.

## 6. Storage: Punctum event log is CANONICAL; everything else derives

This resolves SPEC_5's open capture-vs-shapes fork — the battery above settles it:
we now have at least SEVEN event kinds (duel, choice_k, bws, pick/reject, rating,
steer, sheet_rank, visit-family). Seven typed tables would be ceremony, and JSON-in-a-column is worse (unqueryable,
unconstrained — ruled out); **one append-only event log, fully relational:**

```sql
-- NO JSON in SQLite; NO generic column names (Rob's rulings). Every judgment
-- is an EVENT over a SET of images with ROLES; every column names what it holds.
punctum_event (
  event_id        INTEGER PRIMARY KEY,
  judged_at       INTEGER NOT NULL,  -- unix seconds
  actor           TEXT NOT NULL,     -- human | familiar | opus-4-8 (squad vocab)
  judgment_type   TEXT NOT NULL,     -- HOW judged: duel | choice_k | bws | sheet_rank |
                                     --   pick | reject | rating | steer_toward |
                                     --   steer_away | steer_wish | set_verdict |
                                     --   visit | dwell | revisit  (implicit forms)
  judgment_axis   TEXT NOT NULL,     -- WHAT was judged: preference | identity | mood_fit
  capture_surface TEXT,              -- WHERE captured: ab-tab | conversational |
                                     --   sheet-pass | ui
  looker_model_id TEXT,              -- which model held the look (familiar events)
  image_fidelity  TEXT,              -- thumb | fullres (look events)
  rating          REAL,              -- rating events only, else NULL
  dwell_bucket    INTEGER,           -- dwell events only (coarse bucket), else NULL
  reject_reason   TEXT,              -- reject events: artifact|anatomy|off_identity|...
  punctum_note    TEXT               -- the felt why / steer text — the piercing itself
);
punctum_event_image (
  event_id    INTEGER NOT NULL REFERENCES punctum_event(event_id),
  moment_id   TEXT NOT NULL,
  image_role  TEXT NOT NULL,         -- shown | chosen | best | worst
  image_rank  INTEGER,               -- ordinal within a sheet_rank event, else NULL
  PRIMARY KEY (event_id, moment_id)
);
-- indexes: (moment_id), (actor, judgment_axis, judged_at), (judgment_type)
-- duel = chosen+shown · 1-of-k = chosen + (k-1) shown · bws = best+worst+shown
-- sheet_rank = N rows with image_rank · pick/visit/steer = 1 row. Derivation = SQL joins.
```

- **The-only-copy data.** WAL, append-only, no updates. Lives with the Familiar's
  repo (whose-crucible by architecture — Day-107 ruling, no user_id).
- **Derived tables are rebuildable caches:** utilities per (momentId, actor,
  dimension), rankings, agreement stats. Estimators: Plackett-Luce/BT for choices,
  MaxDiff for BWS, logistic for picks, decay/windowing for drift. Rebuilt from the
  log at will; deleting them loses nothing.

## 7. Graph integration: the graph is a REFLECTION, never the store

Rob's instinct, endorsed with structure: **canonical events in the Punctum SQLite;
a CoPIA named graph carries a PROJECTION of derived state for Syrinx cross-graph
search.**

- **What projects:** per-momentId derived facts — tasteScore(actor), selkieScore,
  pickCount, inTrainingSet(set-id), reviewedBy — the queryable, aggregate,
  regenerable layer. Projection runs after derivation; idempotent; versioned.
- **What NEVER projects:** raw events and the felt whys/steer texts. That's the
  Tzarina split — share the infrastructure (scores anyone's query may need), keep
  the intimacy (the wound-of-the-image texts) in the private store.
- **Why reflection beats graph-native storage:** graphs are good at being queried
  and terrible at being high-frequency append logs; the squad interface stays small
  (no prefs verb — the decomposition ruling); and a rebuildable projection can't
  hold the only copy of anything, so graph re-architecture (urn:soul naming,
  Pan/Syrinx churn) can never lose a judgment.
- Rob's "should the A/B edge be in the graph?" — the EVENT (edge-shaped) stays in
  the log; what the graph gets is the *node property the edges induce* (the derived
  utility). Edges in, scalars out.

## 8. The did-we-think-of-everything checklist

Explicit: absolute (pick/reject+reason, rating) ✓ · relative (A/B, 1-of-k, BWS,
sheet-rank) ✓ · directional (steer) ✓ · categorical (reject taxonomy) ✓ ·
set-level ✓ · identity axis separated ✓ · calibration anchors ✓.
Implicit: visit/dwell/revisit/pin/share/i2i-anchor ✓ (prior-only weighting).
Provenance: actor, model id, context, thumb-vs-fullres, session ✓.
Two-judge structure: same engine, agreement matrix as first-class output ✓.
Drift: event log + decay at derivation; calibration subset re-anchors ✓.
Prior art reviewed: SPEC_5 (+Day-107/108 rulings) · the Day-25 image-review design
(conversational capture survives; XMP storage superseded) · punctum-ab (survives as
the A/B surface) · the v0.14 review predicates (map onto pick/steer/note events) ·
`COSTEER_UI_ACTIVITY_LOG` (implicit backfill source).
Open: dwell thresholds/buckets · reject-taxonomy final vocabulary · how the
canonical-anchor image(s) for identity duels get chosen (bootstrap problem: the
anchor IS what we're deriving — start from Rob-picked anchors, revisit) · whether
baseline judges (opus-4-8) run the same battery for contrast.

## 9. Build list (when called — nothing before Rob's go)

1. Punctum event log table + writer (lib-side) + the event vocabulary above.
2. BWS-4 + identity-duel + reject-reason surfaces in the AB tab (extend punctum-ab).
3. Implicit capture: visit/dwell/revisit events (server-side, gate-attributed);
   the activity-log backfill miner.
4. Derivation job: PL/BT/MaxDiff → derived utility tables + agreement matrix.
5. Graph projection job → the CoPIA named graph (Syrinx-federated), derived facts
   only.
6. (Shared with the taste doc) montage composer, bulk feature export, τ harness.
