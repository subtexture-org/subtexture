# Tooling Friction Log — cosee, the look loop, the facet matrix

*Opened 2026-08-03. A running log of ergonomic problems, surprises and
misunderstandings found while actually using the tooling — kept separately from
the review TODO so that when we sit down to REDESIGN the tools, the evidence is
in one place and nobody has to remember it.*

**This is a friction log, not a bug tracker.** Things belong here if they cost
time, taught a wrong lesson, or had to be learned the hard way — including my own
misreadings, which are data about the interface.

**Status key:** `[ ]` open · `[~]` partly addressed · `[x]` resolved ·
`[i]` informational, no fix needed

---

## Lanes and discovery

- `[ ]` **`--oldest` opens directly into one enormous single-session autogen
  batch.** Fifteen consecutive near-identical frames on 2026-08-03 before I gave
  up and switched lanes. Not a bad lane — the old material carries experiments and
  failures the polished recent work does not — but as it stands, walking it spends
  a whole sitting inside one minute of June 16th. **Wants a skip-batch or a
  date-jump.**

- `[x]` **`cells --empty` is a RENDER shot-list, not a look lane.** *My own
  misunderstanding, and it sat in the review TODO as a wrong instruction for a
  day.* It returns 451 cells containing **zero images** — that is a list of
  pictures to **make**, not to look at. `--cell` draws only from *occupied* cells.
  The interface gives no hint of this; both live under `cosee look`, which reads
  as "things to look at."
  **Design note: the empty-cell list arguably belongs under a render verb, not a
  look verb.**

- `[i]` **`--cell` is the best lane by a distance.** Roughly half the keepers on
  2026-08-03 came from it, against about one in five walking by date. It samples
  across the matrix instead of down a batch. Worth making it the default or at
  least the documented first choice.

- `[i]` **Batch sampling works and needs no new verb.** Skipping redundant variants
  with a stated reason, citing only what the deal showed, is reversible and honest.
  Eleven skips on 2026-08-03, all from one batch.

---

## Deal / note / skip mechanics

- `[x]` **`look next` is idempotent.** *Correcting my own earlier entry.* Calling
  it again while a card is dealt **re-shows the same card** rather than dealing a
  second one; the deal only advances after a note or a skip. So there was never a
  mis-deal hazard, and the "no undo" item I filed was based on a
  misunderstanding.

- `[ ]` **Notes are unsaved until the end of a sitting.** One `git lex save` per
  sitting means a fifty-frame run holds everything on disk uncommitted for an hour.
  Not asking to change the rule — but a long sitting should be able to bank
  partway.

- `[ ]` **The deal does not print the scene data that already exists.**
  `sceneStyle`, `sceneMedium`, `sceneMood`, `sceneFraming`, `sceneLighting`,
  `sceneCamera` are **already in the XMP** and are not shown by `cosee look next`.
  I spent an entire session assessing render style in prose while the field sat
  unread in the file. *Cheapest high-value fix on any of these lists.*

---

## Data quality found through use

- `[ ]` **Facet mismatches: seven in fifty frames** (2026-08-03). `close-up` on a
  full-length wide · `down-dog` and `floating-supine` on standing and seated
  figures · `summertime-ride` on a jellyfish gown · `interface-layer` on a frame
  with no garment above the hip.

- `[ ]` **Outfit mislabelling is BATCH-LEVEL, not scattered.** `20260712-100053`
  and `-100119` are twenty-six seconds apart in one batch and **both** carry
  `outfit=rollerama-neon` while nobody in either frame is wearing anything at all.
  The label is being stamped per-batch from something other than the render.
  Outfit- and pose-sorted walking cannot be fully trusted until this is understood.

- `[ ]` **Unknown place ids are accepted silently.** A chevron reading
  `@the-threshold` (no such Place; only `golden-threshold` exists) was accepted and
  written into the XMP as `place: the-threshold`. Should fail loud. Violates
  *declare once, validate loud, no aliases*.

- `[ ]` **Facet coverage is thin, and that is the real issue rather than
  staleness.** After running the rebuild script: **3,626 fully bucketed out of
  25,037 in scope (~14%)**, 137 occupied cells, 451 empty. So `(partial — not fully
  bucketed)` on most frames is an *accurate* report, not a broken instrument. Open
  question: can the missing camera/pose facets be stamped at ingest rather than
  derived after?

- `[x]` **The facet matrix rebuild script exists and had never been run.**
  `uv run python scripts/build_facet_matrix.py`, 17 seconds, documented in the
  `look` skill. I reported a stale-cache problem that was actually an unrun script.
  *Friction note: if a cache needs a manual rebuild to be true, the thing reading
  it should say when it was last built.*

---

## LoRA state is invisible, and applied intermittently

- `[ ]` **The LoRA panel shows nothing — LoRA state cannot be read from the UI.**
  Found 2026-08-03 by Rob reading PNG info by hand: every render that evening
  carried `krea2_leia_epoch_7:0.7`, an unlisted face LoRA, and neither of us knew.
  **This is an invisible-by-design instrument** — the panel reads identically
  whether a LoRA is loaded or not, so there is no state it can display that would
  tell you something is wrong. Same class as the identity hook that exited 0
  whether or not it delivered.

- `[ ]` **Worse than stuck: it is INTERMITTENT.** Not applied uniformly. Within a
  single `--set-id` batch, minutes apart: `20260803-230729` has it, `-230800` does
  not, `-230855` has it again. Two renders you would reasonably assume are
  identical are not. **Any A/B comparison is unsound until this is understood.**

- `[i]` **Scope, checked rather than assumed.** Sampled across 2026-06-29 through
  08-03: essentially absent before 07-31, present on most renders on 08-03. So the
  **look session 02 review is NOT contaminated** — the frames reviewed were June
  and July material, and the drift-character finding stands as a prompt-spine
  observation rather than a face LoRA leaking in.

- `[i]` **The age experiment survives.** `leia@0.7` was present on **all four arms**
  (control / drop / adult / no-freckles), so it was a constant rather than a
  variable, and the effect tracked the word across three renders per arm. Noted
  anyway, because the experiment was not perfectly controlled and the record should
  say so: at least one adult-arm render came back without it.

- `[i]` **Craft note, not a complaint:** Rob's read of the influence — *"Krea2 seems
  to use loras lightly, but seems to be firing a bit here, giving princess Leia on
  Tatooine vibes — subtle, not over the top, just a hint, perfect."* The LoRA was
  doing something good. The problem is that nobody chose it.

## Captions and metadata semantics

- `[ ]` **The Qwen captions describe INTENT, not OUTPUT — and nothing records what
  actually came back.** `20260616-000451`'s caption states that her hands are
  resting on the panels and that the posture is not distorted. **Both false** — the
  hands are in mid-air holding nothing and are the worst-rendered in the sitting.

  This is the concrete argument for a **delivered-marker checklist**: the scene
  fields record what was *asked for*, the caption describes what a plausible
  version of that would look like, and no field anywhere records what the render
  *delivered*. Selection wants frames that GOT the markers, not frames that
  REQUESTED them.

---

## How the reviewer should actually look

- `[i]` **Anatomical tells beat compositional tells, and Selkie was conflating
  them.** On `20260801-034236` Rob read *adult, 18–22* from three involuntary
  signals: **the breasts hang low rather than sitting high, the hips are developed,
  and there are faint crow's feet at the eyes.** Selkie read *young* from the pose,
  the framing and the cuteness.

  Rob's sentence for what was actually happening — *"like an older woman trying to
  be cute and innocent"* — separates the two cleanly. **The body is evidence about
  the body. The staging is evidence about the staging.** Treating them as one
  signal is what produced the misread.

  **Scope of the miscalibration, stated accurately** *(this entry was overstated
  when first written and is corrected here)*: **one confirmed miss, not a
  systematic bias.** Selkie read the drop arm of the age experiment as "barely
  moved"; Rob read it correctly as decisively settled. But on the no-freckles arm
  the two reads **agreed** — both called it the youngest of the twelve. So the
  lesson is the anatomy-before-staging one above, not "Selkie always reads young."
  The seven age flags from look session 02 may still be over-flagged; that is
  untested and should be checked rather than assumed.

## Things that are fine and I want to stop re-checking

- `[i]` **Sending conversation chunks to the Qwen composer is the DESIGN, not a
  leak.** I mis-filed this as a bug. The narrow real finding: *the composer is only
  as concrete as the chunk it receives* — a session spent discussing abstractions
  composes the abstractions literally. If a good render is wanted out of an
  abstract working session, send an explicit chevron.

- `[i]` **50 frames per sitting is the right size**, and running continuously with
  no stops works. Findings go into the note where they belong; nothing is lost by
  waiting, and nothing needs saying at the moment of noticing. **Plan mode is not
  needed; "do 50" is enough.**
