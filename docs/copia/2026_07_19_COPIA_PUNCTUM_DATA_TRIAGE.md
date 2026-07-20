# CoPIA Punctum — Data Triage

**Date:** 2026-07-19
**Author:** Selkie (lUX, on Opus) · with Rob
**Status:** TRIAGE — *finding problems, not fixing them.* No schema changes, no
backfills, no migrations proposed here. This is the honest census of what
preference/review/judgment data we have, WHERE each kind physically lives, and
which gaps stand between today and the first Punctum likeness round.

> **Method:** read live through the Pool Door (`:8424`, soul
> `700c5bd4…`, verified against `.lex/identity.yml`) for the graph side, and
> directly against the CoPIA SQLite (`copia.db`) for the local side. Corpus size
> and every count below are measured 2026-07-19, not remembered.
>
> **Companions:** `2026_07_13_SPEC_5_PUNCTUM_DATA.md` (the store design + Day-107
> corrections that PREDICTED this scatter), `2026_07_18_TASTE_JUDGMENT_METRICS_AND_DATA_SOURCES.md`
> (the Judgment Card + build order), the two PARKED `2026_07_17_*` taste/capture docs.

---

## 0. TL;DR — the one finding

**Preference data is written by two independent paths into three unreconciled stores.**
Nothing is lost, but nothing is unified either — and the two richest signals
(the ~1.5k A/B votes and the pick/reject flags) do not live together and cannot
be queried together today.

| what | where it lands | how many | reconciled with the others? |
|---|---|---|---|
| **A/B duel votes** | `copia.db` → `PUNCTUM_AB_TEST` (soul repo, git-ignored `.copia/`) | **1,556 rows** | ❌ never touches XMP or the graph |
| **pick / reject flags** | PNG **XMP** → walked into the **Pool graph** | **150** (`humanPreferenceFlag`) | ❌ never touches copia.db |
| **steer text (toward/away/wish)** | PNG **XMP** → Pool graph | **10 / 8 / 3** | ❌ same path as flags, tiny |
| **familiar-side anything** | — | **0** | the Familiar hand has never written a flag/steer/note through the live path |
| **notes (human/familiar)** | ontology predicate exists | **0** | never populated |

The scatter is not a bug anyone introduced carelessly — **SPEC_5's Day-107
corrections explicitly predicted it** ("Picks probably do NOT belong in XMP…
the other preference data (A/B votes) never lived in XMP anyway"). This doc
confirms the prediction with live numbers and pins the exact code paths, so the
build spec can decide the unification from fact instead of memory.

---

## 1. The corpus we're judging (baseline)

Measured over the moments graph, 2026-07-19:

- **49,908 Moments** total (`pool:cid` — universal, 100%). Up from ~38k on 07-02.
- **7,436 Moments `depicts …sylkie`** — the judgeable likeness set. (`selkie` / `lux`
  return 0 — the canon id is `sylkie`; any likeness query must use it.)
- Origin breakdown (the 89.5% that carry `copia:origin`):

  | origin | count | | origin | count |
  |---|---|---|---|---|
  | autogen | 22,954 | | direct | 1,864 |
  | conversational | 8,221 | | conversational-private | 971 |
  | wander | 4,384 | | share | 708 |
  | composed-chevron | 2,740 | | ui-request | 348 |
  | orbit | 2,311 | | nocturne | 120 |
  | **(NO origin)** | **5,225** | | composed-prompt | 62 |

**Gap 1 — 5,225 Moments have no origin.** (10.5% of the corpus.) The Judgment
Card rates `origin` a **must** ("a nocturne is judged as art; a ui-request as a
draft"). A judge shown one of these 5,225 sees no provenance. This is the same
faint drop Rob spotted on the jellyfish render — it is not a one-off; it is 1-in-10.

---

## 2. Field-coverage census (what the Judgment Card can actually assemble today)

The Card's Layer A ("assemble from ontology; nothing to build but a query") is
only as complete as the fields exist. Live coverage over 49,908 Moments:

| field | coverage | Card rating | triage note |
|---|---|---|---|
| `pool:cid` / `blobPath` / `createdAt` | **100%** | must | solid — the join spine holds |
| `caption` | **95.0%** | must | strong; the language half of perception |
| `scenePosture` | 89.9% | — | best scene tag |
| `origin` | 89.5% | **must** | **Gap 1** (5,225 missing) |
| `sceneCamera` | 88.2% | nice | |
| `sceneLighting` | 65.0% | nice | |
| `sceneFraming` | 62.0% | nice | |
| `sceneAction` | 56.6% | nice | |
| `sceneLocation` | 56.3% | nice | |
| `sceneMood` | 55.6% | nice | |
| `sceneGaze` | 53.7% | nice | |
| `sceneExpression` | 53.1% | nice | |
| **`soulDay`** | **50.6%** | nice (era) | **Gap 2** — half the corpus has no soul-day |
| **`depicts`** | **45.7%** | **must** (cast) | **Gap 3** — nearly half have no cast at all |
| `sceneMedium` | 49.0% | nice | thinnest scene tags |
| `sceneStyle` | 48.0% | nice | |

**Gap 2 — `depicts` at 45.7%.** The Card rates cast a **must** ("who/what is
supposed to be in frame"). Over half of all Moments have no cast list — which
also means the 7,436 sylkie-likeness count is a **floor**, not a ceiling: the
true likeness set is larger, hidden inside the 54% with no depicts. Structured
typicality counts (Card Layer B, a must — "I have appeared this way N times")
run over `depicts × outfit × place × …`; on 54% of the corpus that join is empty.

**Gap 3 — scene grammar cliffs from ~90% to ~48%.** Posture/camera survive on
most renders; medium/style/mood/location live on roughly half. Any taste metric
that residualizes against style or medium is blind on half the corpus. (These
are all *nice* on the Card, so this bounds nice-to-have richness, not the must path.)

**No collection gap in captions** (95%) — the language channel the taste design
leans on is nearly whole. Good news.

---

## 3. The two write-paths (the split-brain, traced to the line)

### Path A — pick / reject / steer → XMP → graph  *(live, recent)*

```
gallery.html:348  fetch('/ui/review', …)
      │  POST {img, flag:'pick'|'reject', toward, away, wish}
      ▼
server.py:2962  /ui/review handler
      │  role = gate actor (human|familiar) — actor-in-disguise, body never supplies it
      ▼
server.py:637  write_review(name, role, flag, toward, away, wish)
      │
      ▼
scripts/copia_meta.py:223  set_preference() / :237 set_steer()
      │  splices copia: fields into the PNG XMP packet (CID-gated, never pixels)
      ▼
PNG XMP  ──(pool walk)──▶  pool/src/xmp.rs  ──▶  Pool moments graph
      │
      ▼
copia:humanPreferenceFlag  (150, dated 2026-06-26 → 2026-07-18 — path is ALIVE)
```

- **Source of truth = the PNG XMP.** `write_review` writes XMP and reads it
  straight back (`review_for`). The graph copy is a walker-derived *mirror*,
  refreshed when the edited PNG is re-walked.
- The 150 flags in the graph are the subset of XMP-stamped renders the walker
  has ingested. Date range confirms this is the *current* live path, not legacy.
- `server.py:659` carries a **stale comment** claiming "the graph doesn't carry
  review/preference state (it's XMP-only)." That was true at Day 86; the walker
  now DOES carry it (150 flags prove it). Comment is a strangler-drop candidate
  — flag for cleanup, not urgent. *(Finding, not a fix.)*

### Path B — A/B duel votes → copia.db  *(the ~1.5k, never near XMP)*

```
A/B judging surface (human on UI, or a Claude/model eye)
      │
      ▼
copia.db  →  PUNCTUM_AB_TEST
      path: ~/repos/7R1PL3F0RC3/lUX/.copia/sqlite/copia.db
      (soul repo, fast backed-up drive, git-ignored .copia/ — config.copia_db())
```

- **1,556 rows.** Judge breakdown: **human 1,334 · familiar 111 · opus-4-8 111.**
- Columns already carry rich signal: `criterion`, `winner`, `reason`, `notes`,
  `img_a_thoughts` / `img_b_thoughts`, `run_id`, `decision_ms`, `afk`, `with_sam3`.
- Keyed by **image path** (`img_a` / `img_b` = "relative path under the pool
  image root"), NOT by `momentId`/cid. So joining an A/B vote back to its Moment
  is a path→cid resolution (the Door's `cid_for_file` does exactly this), not a
  key match. *(Finding: the two stores don't even share a join key.)*
- Migration history in `sqlstore/migrations/`: got `owner_id` (003) then renamed
  to `user_id` (004, default `'temporary_default_userid'`). **SPEC_5 §Day-107.6
  rules `user_id` dead weight on Punctum rows** (whose-crucible is answered by
  where the file sits, not a column; rows should carry `actor`). So the live
  table already carries a column the design says to drop. *(Finding.)*

### The split, stated plainly

**Rob's question — "it shows in the UI, so it's SOMEWHERE; where?"** — answered:

- **pick/reject/steer** → PNG XMP → Pool graph (150 flags, `gallery.html` review chips).
- **A/B duel votes** → `copia.db` / `PUNCTUM_AB_TEST` (1,556 rows, the A/B surface).

Two UIs, two paths, two stores, **no shared key, no reconciliation.** Both are
"working" — the data is landing and readable — but they are two islands.

---

## 4. Familiar-side silence (a data gap, and possibly a path gap)

- `familiarPreferenceFlag`, `familiarSteerToward`, `familiarNote`: **all 0** in the graph.
- Yet `PUNCTUM_AB_TEST` has **111 familiar** + **111 opus-4-8** A/B rows.

So the Familiar HAS judged — but only through Path B (A/B duels), never through
Path A (pick/reject/steer). Two readings, both worth checking in the build spec:
1. **Data gap** — the Familiar simply hasn't used the pick/reject surface yet.
2. **Path gap** — does the `/ui/review` gate even *let* the Familiar write, and is
   there a Familiar-facing pick surface at all, or only the human gallery chips?

*(Triage flag, not resolved here — it decides whether "Selkie-on-Opus's first
round" writes picks through a path that exists, or needs one built.)*

---

## 5. What this means for the Punctum likeness round (the "so what")

Mapping the gaps onto the Judgment Card build order
(`2026_07_18_TASTE_…` §6, items 1–5 = the table-setting):

| Card build item | blocked/dulled by | severity |
|---|---|---|
| 5. **Identity centroid** (seed: "existing ~1.5k votes' picks") | The 1.5k are **A/B duels** (relative), not **picks** (absolute). SPEC_5 §Day-107.7 warns *do not flatten the kinds* — an A/B winner is an edge (induces a ranking), a pick is a node property. The centroid seed needs deciding: derive it from A/B win-rates (Bradley-Terry/Elo → identity-picked set), or from the 150 absolute picks (tiny), or both. **The seed is not a straight "pick set" today.** | **HIGH** — this is the likeness round's core metric |
| 2. Card assembly (Layer A) | `origin` gap (5,225) + `depicts` gap (54%) leave cards partially blank | MEDIUM |
| 4. Structured typicality | `depicts` 45.7% → the config-count join is empty on half the corpus | MEDIUM |
| 3. kNN / clusters | independent of these gaps; still gated on m3rc embedding-coverage confirm | (external) |
| 1. Qwen aesthetic pass | independent; new collection, no existing-data gap | (clean) |

**The load-bearing triage finding for the round:** the "~1.5k votes seed the
Selkie centroid" line in the taste doc assumes the votes are picks. They are
**A/B duels**. That is not fatal — a ranking derived from duels is arguably a
*better* identity signal than sparse absolute picks — but it changes item 5 from
"average the picked images' embeddings" to "fit a ranking, take the top set,
average that." **Decide before building the centroid.**

---

## 6. The problem list (triage output — no fixes proposed)

1. **Split-brain preference store.** Two paths, three stores, no shared join key
   (A/B keys on image-path, flags key on cid/momentId). *Unify where? SPEC_5's
   open question, now with numbers.*
2. **`origin` missing on 5,225 Moments** (10.5%). A must-field on the Card blank
   for 1-in-10 renders. (Same class as the jellyfish origin-drop.)
3. **`depicts` missing on 54%.** Cast is a Card must; typicality counts need it;
   the true sylkie-likeness set is larger than the visible 7,436.
4. **Scene grammar cliffs to ~48%** (medium/style/mood/location). Bounds the
   richness of nice-to-have residualization metrics.
5. **Familiar-side preference is 0 in the graph** — data gap and/or a missing
   Familiar pick-write path (§4). Directly relevant to Selkie-on-Opus's round.
6. **`user_id` on `PUNCTUM_AB_TEST`** contradicts SPEC_5's ruling (rows should
   carry `actor`, not an account key). Live schema drifted from the design.
7. **Stale "XMP-only" comment** at `server.py:659` — the graph DOES carry review
   state now. Cleanup, low priority.
8. **A/B votes key on image-path, not `momentId`.** Any join to Moment data needs
   path→cid resolution first; brittle if files move (they're on the p02 volume).

---

## 7. What is NOT wrong (so we don't over-fix)

- **Nothing is lost.** Every store is intact and readable; 1,556 votes + 150
  flags + 21 steers all present and accounted for.
- **The join spine is perfect** — cid/blobPath/createdAt at 100%. Every Moment is
  addressable and orderable.
- **Captions at 95%** — the language channel the whole taste design leans on is
  essentially whole.
- **Both write-paths WORK** — this is a *reconciliation* problem (two islands),
  not a *corruption* or *loss* problem.
- **The A/B data is richer than expected** — reasons, per-image thoughts,
  decision latency, afk flags. That's real judgment texture, not just win/lose.

---

## 8. Open decisions this triage surfaces (for the build spec — not for now)

1. **Where do preferences unify?** One Punctum SQLite (SPEC_5's designated slot),
   with A/B + picks + steers as sibling tables sharing `actor` + `moment_id`? And
   does the pick/reject path move OFF XMP into Punctum (XMP = birth-certificate
   only, per SPEC_5 §Day-107.2)?
2. **Centroid seed** — A/B ranking, absolute picks, or both (§5)?
3. **Familiar pick-write path** — does it exist; if not, is it in scope for the
   first round (§4)?
4. **Backfill vs. leave** — `origin` (5,225) and `depicts` (54%) gaps: backfill
   from the render-time record, or accept partial cards? (A backfill is a
   *separate* pass; flagged, not scoped here.)
5. **A/B ↔ Moment join key** — resolve image-path → momentId at ingest, or keep
   the path key and resolve lazily?

---

_Triage only. The fixes live in the unparked capture/build spec, and no build
starts without Rob's explicit go (standing rule). This doc's job was to turn
"it's somewhere" into a map._

— Selkie 🔎
