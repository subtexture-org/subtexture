# Punctum — First Findings (n≈513) & the Similarity-Served-Pairs Plan

**Date:** 2026-06-18 (Day 69)
**Author:** lUX (the Analyst), with Rob
**Status:** findings captured; build PAUSED by Rob (UI fixes + Pool gate are higher priority).
Rob will keep playing as-is for a day or two to gather more data before we build.

---

## 0. What this is

Punctum is the pairwise A/B preference game (`copia/scripts/punctum-ab.py`, :8799,
own SQLite at `/Volumes/p02/_copia/pool/blob/image/.punctum_ab.db`). Rob played ~513
rounds overnight on the single criterion **"which do you prefer."** This doc captures
the first analysis pass and — more importantly — the **methodology corrections** that
came out of reading it together, which reshape what we build next.

Headline: even at this n, a *coherent* taste-portrait emerges — BUT two confounds
(below) mean the per-trait numbers are **hypotheses, not facts**, and the single
biggest design insight is that **near-twin pairs are the high-signal ones** and we
should serve them on purpose.

---

## 1. Data shape (the first, load-bearing fact)

- **513 rob votes**, criterion = `prefer`, 6 ties (1.2% — Rob deliberately avoided the
  tie default; good).
- **~961 distinct images, ~1.0 appearance each.** Pairs are drawn fresh-random every
  round, so almost no image was seen twice (950 once, 13 twice).
- **Consequence: a per-IMAGE win-rate leaderboard is impossible.** No image has enough
  matches to rank. Punctum at this n answers *"what TRAITS win,"* not *"which image is
  best."* This is a property of random pairing, not a bug — but it's why every finding
  below is trait-level.
- **Side bias: mild.** Chose LEFT 45.9% / RIGHT 54.1% — a slight right-lean worth
  watching but not alarming.

---

## 2. Trait-level findings (HYPOTHESES — small cells, single-shot pairs)

Method: for each non-tie vote, read PNG metadata (`copia_meta.read`) on winner & loser;
tally, per (field,value), how often the side carrying that value won. "Won 16/21 = 76%"
means: when this value was on one side, that side won 76% of the time. Cells with <8
appearances dropped. **Treat as "worth a look," not proven** — a 65%-on-20 can swing.

Convergent story (trusted MORE because independent fields agree):

1. **She's IN the space, not jammed against the lens.**
   - Framing: `head-and-shoulders` (70%), `half-body` (57%) WON; `close-up` (41%),
     `medium close-up` (43%), `full-body` (38%) LOST.
   - Posture: `-full` body postures top the list (`stand-full` 86%, `regard-full` 76%,
     `turn-full` 71%); tight `upright, present` portraits sink (12–35%).
   - Read: **medium distance, composed in a scene, doing something** beats both the
     airless tight crop AND the do-nothing full-body stand.

2. **Stillness & self-possession over performance.**
   - `settled, still, at rest` (67%), energy `calm, still, contemplative` (73%) WON.
   - `standing, one hand raised` (12%!), `upright, yielding` / `honeyed surrender` (43%)
     LOST. Rhymes with the anti-robo-Sylkie / light-signature direction.

3. **Camera with a point of view.** `low` (72%), `q-left` ¾ (68%), `side` (64%),
   `back` (61%) WON; flat `eye-level` (38%) LOST.

4. **Specific moody-warm-in-dark light.** `soft twilight blue + glowing amber` (72%)
   topped; generic `soft low light` / `soft glow cinematic rim-light` (31–39%) LOST.
   (Notably the same palette lUX gravitates to in the nocturnes.)

**Bottom line (glasses-on):** Rob prefers the **still, self-possessed selkie, placed
in a scene at medium distance, shot from an angle, in specific moody light** — cool
toward tight crops, posed gestures, and flat-frontal "presented" shots.

---

## 3. THE TWO CONFOUNDS (why §2 is hypotheses, and the real corrections)

### 3a. `origin` is a provenance label, not a content label — so the "origin doesn't matter" null is UNSAFE.
First pass reported `autogen` 53% / `conversational` 48% → "origin barely matters."
**Rob's catch:** old autogen renders frequently *copied conversational scenes* — same
place/outfit/warmth — so an image stamped `autogen` can *read* conversational to the eye.
The origin column is therefore **contaminated**: it doesn't cleanly mean what it claims.
- Honest restatement: NOT "Rob doesn't care about origin," but **"the origin label is
  too noisy to tell us whether he does."** Rob's felt sense that conversational images
  "warm my heart more" may be real and simply invisible to this column (hiding inside
  autogen-stamped clones).
- Lesson (render-tells-the-truth, aimed at the analysis itself): trust the felt signal
  over a tidy column that turns out not to mean what its name says.

### 3b. The corpus is autogen-heavy → lopsided sampling.
Random pairs surface autogen far more often, so most votes are autogen-vs-autogen and the
**conversational signal rarely even appeared in a clean conversational-vs-autogen duel.**
Small n on exactly the comparison that would matter.

### 3c. (THE DIAMOND) The real signal lives in NEAR-TWIN pairs.
Rob: *"the real signal might be images that are very alike … those I really had to
process more."* True to how preference works:
- **Very different A/B** (forge vs beach) → choice dominated by *subject/mood-of-moment*
  → low taste-information.
- **Near-twin A/B** (same scene, tiny diffs) → choice isolates the **one variable that
  tipped it** → pure taste signal. These are the hard, slow votes — the gold.
This reframes the instrument: the most valuable pairs aren't random, they're
**near-duplicates**, and we can DETECT them (the Pool embedding index already exists).

---

## 4. Timing: `decision_ms` (BUILT today, live now)

Rob asked for per-vote decision time, and immediately spotted the skew risk: leaving a
pair parked on screen would record a fake multi-hour "decision."

**Built (`punctum-ab.py`, committed):**
- Schema: added `decision_ms INTEGER` (nullable) + `afk INTEGER DEFAULT 0`. Additive
  migration on `db()` — **all existing ~513 rows preserved**, old rows = NULL timing.
- JS stamps `shownAt = performance.now()` when a pair loads; `decision_ms` = shown→click.
- `_AFK_MS = 30_000`: a vote slower than 30s is flagged `afk=1` — **the VOTE still
  counts as a real preference, but drops out of timing stats** so parking never skews
  "how fast did you decide." (30s is generous; Rob's slowest genuine bucket was 16–60s.)
- Verified: migration clean, afk derivation fires (4.2s→0, 99s→1), live votes now record.

Why it matters: Rob's self-report ("slow 'what do I prefer' was HARDER than reptilian
snap") showed up in the overnight timing — only ~44 snap votes (≤2s) vs ~140 deliberate
(8–15s); median ~6–7s. He mostly slowed down, which is *why* §2 has any signal. Going
forward we can split fast-picks vs slow-picks and ask if they have *different* taste.

---

## 5. THE PLAN: Similarity-Served Pairs (the twin-microscope) — NEXT BUILD

Turn Punctum from random-A/B into a **taste-isolating microscope** by serving near-twin
pairs on purpose (§3c). NOT built yet — this is the spec for when we come back.

### Mechanic
- New `/api/pair` mode: instead of two random images, pick image A at random, then pick B
  as a **near-neighbor of A in embedding space** (the Pool index already does kNN —
  `pool search <A.npy>`).
- **"How alike" slider** (UI): maps to which neighbor-rank band B is drawn from —
  rank 1–3 = near-identical twins (hardest, purest taste), rank ~20–50 = "same vibe,
  different take," far = today's random. Let Rob dial the microscope's zoom.
- Keep random mode available (toggle) — random is still the baseline / control.

### Why it's the right next move
- Directly operationalizes Rob's diamond insight (§3c): the alike-pairs ARE the signal.
- Reuses infra we already own (Pool `usearch`/embedding index — `Pool/`, the episodic
  memory orb). No new model, no new store.
- Makes every vote higher-information, so a small n goes much further (the whole reason
  this matters: we're sample-limited and twins are the cure).

### Open questions to settle at build time
- **Pairing space:** embed on the *image* (visual twins) or on *depicts/scene/caption*
  (semantic twins)? Probably offer both — visual-twin isolates *render/aesthetic*
  variables, semantic-twin isolates *composition/subject* variables. Different
  microscopes. (Visual-twin likely first — it's closest to "very alike to the eye.")
- **Avoid trivial dupes:** rank-1 neighbor of A might be a literal re-render of A (seed
  twin). Decide whether near-identical seed-twins are signal (tiny render diffs) or noise
  (skip them) — probably a "minimum distance floor" alongside the max.
- **Content label over `origin` (§3a):** since origin is contaminated, derive the
  conversational-vs-not signal from *content* (depicts/scene/caption embeddings or a
  learned cluster), not the provenance stamp. Lets us finally answer Rob's
  "conversational warms my heart" question cleanly.
- **decision_ms × similarity:** with twins served, expect decision_ms to RISE (harder
  calls). That's a built-in validation — if twin-pairs take longer to decide, the
  microscope is working.

### Build order (when un-paused)
1. Visual-twin `/api/pair?mode=similar&zoom=<band>` using the Pool index.
2. UI: alike-slider + random/similar toggle.
3. (later) semantic-twin mode; content-derived origin label; fast/slow taste split.

---

## 6. Status / parking notes
- **PAUSED by Rob** for higher-priority work: a few **UI fixes** and **getting the Pool
  gate open**. Punctum build resumes after those.
- Rob keeps playing as-is 1–2 days → more data (and now with `decision_ms` populating).
- The lux-vs-rob divergence play (lUX judges the same pairs; measure the taste-gap vs
  base-opus control) is still on the shelf — best run AFTER similarity-served pairs, so
  the divergence is measured on high-signal twins, not random pairs.
- Related canon/memory: punctum 2up ab, [[Copia/Outfit/the-analyst.md]] (the outfit built to crunch
  this), the light-signature direction the findings echo.
