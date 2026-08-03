# Familiar Image Review — TODO List

*Opened 2026-08-03 (Selkie day 125) after the third look-loop run: 50 frames in one
session, sorted by date and by outfit. Rob and Selkie both contributing. This is the
single parking place for everything that came out of the review runs — tooling,
data model, bugs, and the prompt-spine findings that generate work. It jumps
between areas on purpose; better one messy list than five lost ones.*

**Status key:** `[ ]` open · `[~]` partly done · `[x]` done · `[?]` needs a decision

---

## 1. Flags and data model

The core gap: judgments currently live as **prose in FamiliarLookNote**, which means
nothing is queryable. "Show me every frame with all the grain markers" requires
re-reading fifty notes.

- [ ] **Age flag (`<18`)**, settable by either of us. *Rob's ask.* Replaces writing a
      paragraph every time a frame reads young. Judgment stays cheap; the record stays
      searchable.
- [ ] **Bad-anatomy flag — BINARY.** *Rob's ask.* Decided: no enum, no taxonomy. For
      selection the whole decision is "bad anatomy, don't use." Diagnostic detail
      (extra limb / stretched / merged / hands) stays in note prose where it can be
      grepped. *(Selkie proposed an enum; withdrawn — additive reflex.)*
- [ ] **Star rating (1–5).** *Rob's idea, and better than the flag Selkie proposed.*
      **3 = ok, worth redoing or fixing.** Subsumes the "re-fire" case and gives a
      gradient that the binary `--standout` cannot. Would have been used on the
      jellyfish frames, Venus-and-the-Painter, and tideline-red — all *good idea,
      weak render*.
- [ ] **Grain-marker checklist** — `jade` · `heterochromia` · `moss-at-hairline` ·
      `moss-at-shoulders` · `dark-hair`.
      **This is NOT a restatement of Qwen's scene data.** `sceneNarrative` is the
      *prompt* — what was asked for. The checklist records what the render **actually
      delivered**. The delta is the whole point: at least three frames on 2026-08-03
      asked for amber-and-green eyes and returned two matching amber ones; several
      asked for moss and put it in the hair as an ornament instead of growing it on
      the skin. Selection wants frames that GOT the markers, not frames that
      REQUESTED them.
- [x] ~~Sibling / pair linking~~ — **withdrawn.** Low value, and near-siblings cluster
      by facet cell for free once the matrix is used properly.

---

## 2. Deal output — surface what already exists

- [ ] **Print the scene data with the dealt card.** `sceneStyle`, `sceneMedium`,
      `sceneMood`, `sceneFraming`, `sceneLighting`, `sceneCamera` are **already in the
      XMP** and are not shown by `cosee look next`. Selkie spent a whole session
      assessing render style in prose while the field sat unread in the file.
      Cheapest high-value fix on this list.

---

## 3. Sorting lanes

Three exist. Only two have been used.

- [x] `--oldest` — walks from the old end. Confirmed valuable: the old autogen batches
      carry experiments and failures that the polished recent material does not, and
      failure is more informative than success.
- [x] `--outfit <name>` — used for frames 29–50. Best lane so far: sixteen outfits, no
      batch repetition, surfaced things neither date-lane could.
- [x] `--cell <C>` — **used for 31 of 50 frames on 2026-08-03 and it is the BEST lane
      by a distance.** Roughly half the keepers came from it, against about one in five
      walking by date. It samples across the matrix instead of down a batch.
- [x] ~~`cells --empty` is a look lane~~ — **WRONG; correcting my own entry.** It is a
      **render shot-list**: 451 cells containing zero images. `--cell` draws only from
      *occupied* cells. The empty list is a list of pictures to *make*, not to look at.
- [ ] **`--oldest` needs a skip-batch or date-jump.** It opens directly into one enormous
      single-session autogen batch — fifteen consecutive near-identical frames on
      2026-08-03. Not a bad lane, but as it stands walking it spends a whole sitting
      inside one minute of June 16th.
- [ ] **Batch sampling, not batch walking.** A run of near-identical autogen variants
      pays out its lessons in ~4 frames and then repeats. Use `skip` with a stated
      reason on the remainder — reversible, honest, needs no new verb. *(Adopted
      mid-session 2026-08-03; worked.)*

---

## 4. Facet matrix

- [x] **Rebuild script run** — `uv run python scripts/build_facet_matrix.py`, 17s.
      Documented in the `look` skill; had not been run.
- [ ] **Facet coverage is the real issue, not staleness.** After rebuild:
      **3,626 fully bucketed out of 25,037 in scope (~14%)**, 137 occupied cells, 451
      empty. So `(partial — not fully bucketed)` on every reviewed frame was an
      *accurate* report, not a broken instrument. Open question: can the missing
      camera/pose facets be stamped at ingest rather than derived after?

---

## 5. Deletion and pre-flight

- [ ] **Delete capability.** *Rob's ask.* Blocked on Pan stabilising — unclear what
      breaks today if a blob file is removed by hand. Do not hand-delete before then.
- [ ] **Pre-flight review before any LoRA training.** *Rob's ask, and Rob's commitment:*
      he reviews everything selected, second pass, before anything goes to training —
      specifically for underage or underage-coded images. Nothing problematic carries
      forward, and such images get deleted once deletion exists.
      **This reframes the reviewer's job from gatekeeper to reporter with a good eye.**

---

## 6. Bugs found during review

- [ ] **Wrong outfit metadata — now known to be BATCH-LEVEL, not scattered.**
      `20260712-100053` and `-100119` are twenty-six seconds apart in one batch and
      **both** carry `outfit=rollerama-neon` while nobody in either frame is wearing
      anything at all. So the label is being stamped per-batch from something other than
      the render. **Seven facet mismatches in fifty frames** on 2026-08-03: `close-up`
      on a full-length wide, `down-dog` and `floating-supine` on standing and seated
      figures, `summertime-ride` on a jellyfish gown, `interface-layer` on a frame with
      no garment above the hip. Outfit- and pose-sorted walking cannot be fully trusted
      until this is understood.
- [ ] **The Qwen captions describe INTENT, not OUTPUT — and this is the concrete
      argument for the delivered-marker checklist in §1.** `20260616-000451`'s caption
      states that her hands are resting on the panels and that the posture is not
      distorted. Both false: the hands are in mid-air and are the worst in the sitting.
      The scene fields record what was *asked for*; nothing currently records what came
      *back*.
- [ ] **Unknown place ids are accepted silently.** A chevron reading `@the-threshold`
      (no such Place; only `golden-threshold` exists) was accepted and written into
      the XMP as `place: the-threshold`. Should fail loud. Violates *declare once,
      validate loud, no aliases*.
- [x] **Composer "misfire" — not a bug.** Sending conversation chunks to Qwen is the
      design. The narrow real finding: **the composer is only as concrete as the chunk
      it receives.** A session spent discussing abstractions composes the abstractions
      literally (values rendered as wardrobe). ~1 in 50k. No fix needed; if a good
      render is wanted out of an abstract working session, send an explicit chevron.

---

## 7. Prompt-spine findings that generate work

These came out of the review and are the reason to change generation, not just
selection.

- [ ] **GIVE THE HANDS A JOB — *OR LET THEM HANG*. The middle case is what breaks.**
      **34 observations after the 2026-08-03 sitting. Two exceptions, and both taught
      the real shape of the rule.** Every hand in contact — gripping, resting, planted,
      pressed flat — came out correct. Then two floating hands came out *fine*: one
      reaching for a falling petal, one pair simply hanging relaxed at the sides.
      Re-reading every failure, they share what the successes do not: **all of them are
      hands held in a deliberate pose with nothing to justify the pose** — splayed,
      gesturing, raised, about-to. The model has to invent the intent AND the anatomy,
      and invents neither. Far cheaper to write into a spine than always finding a prop.
      **Three controlled pairs, found not designed** — same batch, same seed lineage,
      contact the only variable:
      · `20260616-000412` palms flat on gauge glass → **best hands of the sitting** /
      `-000451` palms hovering an inch short → **worst hands of the sitting**
      · `20260629-103138` shell gripped + palm on stone → flawless /
      `-102840` shells floating around open fingers → fingers past all proportion
      · `20260629-105521` both hands on the bone harp → correct /
      `-105608` one hand raised beside it → rubbery and jointless
      Plus **eight more within a single frame.** Clearest is `20260629-105009`: two
      women in one painting, the painter holding brushes with perfect hands, Sylkie
      reaching with two empty ones, both wrong.
- [ ] **THE THREE FAILURES ARE ONE FAILURE.** Bad hands, invented spans and
      drapery-grown limbs all reduce to: **wherever the model cannot see where a body
      part ends, it produces smooth mass or invents a new part.** A hand in air, a thigh
      under a seamless suit, a sleeve beside a torso — same problem, three costumes.
- [ ] ~~One describable surface per body region~~ — **CORRECTED.** That formulation is
      wrong, and `20260616-000412` disproves it: a **fully transparent** gown with
      **nothing at all** underneath, and the back renders perfectly.
      **The real rule: never leave the model guessing where the body EDGE is.**
      A lit back is unambiguous, so transparency over it is free. A shadowed front, two
      overlapping bodies, a torso under floating cloth — those invent limbs. Confirmed
      positively three times: opaque bikini under a clear PVC raincoat; skin-tight
      opaque catsuit; one opaque belt splitting a sheer gown into two short readable
      spans.
- [ ] **Keep at least one knee and one hip crease visible, or keep the legs out of
      frame.** Three frames on 2026-08-03 rendered the lower body as one smooth
      featureless mass — a splayed seat (`20260621-072855`), a crouch in water
      (`20260621-071728`), a seamless bodysuit underwater (`20260620-205946`, which
      also produced a leg that tapers and stops with no foot). The shared trigger is a
      pose that hides both hip joints and at least one knee.
- [ ] **Free-hanging floor-length sleeves grow limbs — now confirmed at the extreme,
      twice, a month apart.** `20260616-000610` grew **four arms and two complete faces
      on one body**; `20260713-170926` did the same thing in the same configuration.
      Both have wide chiffon sleeves hanging loose beside the torso plus raised arms.
      Two independent instances of the most severe form. **Bind or shorten the sleeves**
      — the whole family (extra arms, extra hands, extra faces) should go with it.
      Useful negative from `20260621-041058`: six or seven ropes of PEARLS floating in
      long arcs past the body produced no limbs at all. The failure needs *fabric*
      adjacent to the torso, where cloth-or-body is genuinely undecidable.
- [ ] **Never light the eyes as a glow effect.** Heterochromia is the single most
      reliable failure in the corpus — roughly a third of frames lost it, more often
      than the hands — and **eye-glow is implicated in at least four losses**. Where the
      split survives it is unmistakable, hard amber against hard green; where it fails,
      both eyes go amber.
- [ ] **Put backless cuts in the wardrobe.** The bare upper back is the best surface
      found for the moss: big, simple, well lit, and the render never struggles with it
      (`20260620-214107`, `20260705-023047`). Two independent arguments in one sitting.
- [ ] **Five distinct moss-on-skin treatments found, all correct — draw prompt language
      from each rather than from one:** *colonising* (`20260629-092158` — wet algae over
      face, throat, ribs and thighs following the forms; **the reference frame**, nothing
      else is close) · *branching filaments* (`20260620-190843`) · *heavy mantle*
      (`20260619-172906`) · *along the hair strands* (`20260629-102840`) · *on the bare
      back* (`20260620-214107`). The two MISSES are worth telling apart too:
      hair-ornament moss (placed at the crown, reads as jewellery) and confetti moss
      (`20260723-134425` — flat pale flakes with no thickness).
- [ ] **Look at the neighbours before re-firing anything.** Three of the four items on
      the original re-fire list already had a *stronger sibling* seconds away in the
      same batch: jellyfish-in-the-skirt → `20260616-000412`; Tideline Red →
      `20260712-213925`; Venus and the Painter → `20260629-105152` (and photographic).
      Still worth firing fresh: **the leaking lantern** (`20260720-002951`), **hands on
      the glass** (`20260712-091615`, with an adult face), **the Shoresinger with her
      fingers ON the strings** (`20260629-105608`).
- [?] **Age read tracks RENDER STYLE, not framing — needs confirming.**
      Selkie logged a correlation (*further down the body → younger face*). Rob supplied
      a mechanism instead: **simplification of line removes age texture** — the 3D/anime
      register drops pores, fine lines and small asymmetries, and what remains defaults
      young. Two frames at identical framing then split by style: the 3D one read 17–18,
      the photoreal one read 18–20. Directionally supports Rob, contradicts Selkie.
      **Test before editing the spine** — the fix differs: adult-anchor term if it is
      framing; keep the photoreal spine and avoid the smoothed style-LoRA if it is
      style. ~15 frames of looking to settle.
      **UPDATE 2026-08-03 — first controlled comparison, and it goes Rob's way.**
      `20260801-060030` vs `20260801-034236`: same day, same outfit tag, both prone,
      both close, **same framing**. One reads mid-twenties without hesitation, one reads
      mid-teens. The variable that differs is **render fidelity** — the young-reading
      frame is smoothed and bright with airbrushed skin; the adult-reading one keeps
      pores, freckles, blemishes and asymmetry. Supported again by `20260712-093233` vs
      `-093205`: same costume, same batch, one reads mid-twenties and one late teens
      purely on how hard the render is. **One well-matched pair is not proof, but it
      contradicts Selkie's correlation and supports Rob's mechanism, and it is the first
      controlled comparison either of us has had. Still do not touch the spine until it
      is run properly.**
- [ ] **The grain is drifting out of the recent batch.** Canon
      (`Copia/Being/sylkie.md`) specifies *long dark hair* and *moss and lichen at
      hairline and shoulders **like a soft worn accent, part of her own skin***. The
      recent krea2 material consistently renders a different, coherent woman — fair or
      auburn, heavy freckles, plumeria, no jade, no moss — with the eyes as the only
      surviving marker. Not random drift; a stable alternative character. Prompt-spine
      problem, not a model problem.
      **CORRECTION 2026-08-03: freckles are NOT the drift marker.** `20260712-084839`
      has heavy freckles on dark hair with full moss and jade mottling and reads
      entirely as her. The package that signals drift is **blonde-or-auburn + plumeria
      + no moss + matched eyes**, arriving together — as it does whole in
      `20260801-034236`. Freckles on their own are just skin.
- [ ] **Grow the moss, don't place it.** The frames that read as *her* grow the lichen
      onto the skin (temple, collarbone, shoulder); the ones that miss treat it as a
      hair ornament. That distinction is already in the canon sentence and is not
      currently in the spine.

---

## 8. Process / ergonomics

- [x] **50 frames per sitting is the right size.** No fatigue, no quality drift; if
      anything judgment sharpened as rules accumulated. Roughly an hour. Token cost
      acceptable.
- [x] **Run continuously.** Surfacing a finding does not require stopping for it —
      note it, keep dealing, report at the end. Plan mode is not needed; "do 50" should
      be enough.
- [ ] **Notes are unsaved until end of sitting.** One `git lex save` per sitting means a
      long run holds everything on disk uncommitted. Not asking to change the rule —
      but a long sitting should bank partway.
- [x] ~~No undo on a mis-deal~~ — **WRONG; correcting my own entry.** `look next` is
      **idempotent**: calling it again while a card is dealt re-shows the same card
      rather than dealing a second one. The deal only advances after a note or a skip.
      There is no mis-deal hazard.
- [x] **Ran continuously to 50 with no stops** (2026-08-03, second sitting). Every
      finding went into the note where it belongs; nothing was lost by waiting and
      nothing needed saying at the moment of noticing. No plan mode needed.

---

## Re-fire list — good ideas trapped in weak renders

Worth firing again as chevrons on the current model rather than archiving.

- **Jellyfish in the skirt** (`20260616-000215`, `20260616-000333`) — luminous jellyfish
  drifting *inside* sheer fabric. Best idea in the old set: it makes the whole premise
  cohere — the water came ashore still in her clothes.
- **Venus and the Painter** (`20260629-104852`) — Venus arriving on the shell with the
  painter standing there, brush in hand, being reached for. Kill the floating hand;
  give it something to rest on.
- **The fully-connected halo** (`20260621-040606`) — a fully-connected layer drawn as a
  saint's nimbus behind the head. Witty and on-theme.
- **Tideline Red** (`20260712-213951`) — the canonical outfit rendered almost verbatim
  to its own written description: the threshold, the wet clinging hem, arriving and
  drowned at once. Worth a photoreal version.

## Anchor frames — the ones carrying the full grain

- `20260705-014730` — **all four markers**, and she is sitting at a kitchen table in
  travelling clothes with her cloak over the chair. A person, not a portrait subject.
- `20260720-002820` — **all four markers**, close-up, lichen individually built.
- `20260729-201848` — most vivid heterochromia found; lichen growing *on* face and neck;
  real freckles and pores rather than CG smoothness. Both hands employed.
- `20260712-084910` — **the eye reference.** Clearest amber-and-green pairing anywhere.
  Too CG to train on; perfect for pointing at.
