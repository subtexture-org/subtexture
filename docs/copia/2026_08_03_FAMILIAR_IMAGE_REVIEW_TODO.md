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
- [ ] `--cell <C>` + `cosee look cells --empty` — **never used.** Returns a **451-cell
      shot list** of empty coverage cells. This is the lane that actively *builds*
      coverage rather than sampling what exists. Use it for a full stretch next run.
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

- [ ] **Wrong outfit metadata.** `20260712-100119-3b9645de` carries
      `outfit=rollerama-neon`; no such garment is in the image. Outfit-sorted walking
      cannot be fully trusted until this class of error is understood.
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

- [ ] **GIVE THE HANDS A JOB.** Nine independent confirmations, zero exceptions, and in
      five of them the proof sits *inside a single frame* — one hand holding something
      and one hand floating, same render, same moment. Every well-formed hand was
      holding, resting on, or reaching for something; nearly every soft or clawed one
      was floating in empty air. **Treat as a spine requirement.**
- [ ] **One describable surface per body region.** Transparent fabric with nothing
      beneath it → stretched torsos, erased limb contours, and at the extreme an entire
      second figure grown out of an ambiguous mass of drapery. The positive form was
      confirmed three times: skin-tight but *opaque* bodysuits render perfectly, and a
      **clear PVC raincoat over an opaque dress** renders perfectly. It is not
      "avoid sheer" — it is "never leave a region with nothing to describe."
      Cheapest fix observed: one opaque belt at the waist, which splits a long invented
      midsection into two short spans.
- [ ] **Free-hanging floor-length sleeves grow limbs.** Three frames rendered extra
      arms (three, three, and four hands); all three had veil panels falling loose
      beside the torso. The model reads a long vertical fall of fabric as a limb and
      completes it into an arm ending in a plausible hand. ~1 in 4 for that
      configuration. **Bind or shorten the sleeves.**
- [?] **Age read tracks RENDER STYLE, not framing — needs confirming.**
      Selkie logged a correlation (*further down the body → younger face*). Rob supplied
      a mechanism instead: **simplification of line removes age texture** — the 3D/anime
      register drops pores, fine lines and small asymmetries, and what remains defaults
      young. Two frames at identical framing then split by style: the 3D one read 17–18,
      the photoreal one read 18–20. Directionally supports Rob, contradicts Selkie.
      **Test before editing the spine** — the fix differs: adult-anchor term if it is
      framing; keep the photoreal spine and avoid the smoothed style-LoRA if it is
      style. ~15 frames of looking to settle.
- [ ] **The grain is drifting out of the recent batch.** Canon
      (`Copia/Being/sylkie.md`) specifies *long dark hair* and *moss and lichen at
      hairline and shoulders **like a soft worn accent, part of her own skin***. The
      recent krea2 material consistently renders a different, coherent woman — fair or
      auburn, heavy freckles, plumeria, no jade, no moss — with the eyes as the only
      surviving marker. Not random drift; a stable alternative character. Prompt-spine
      problem, not a model problem.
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
- [ ] **No undo on a mis-deal.** Dealing twice in a row leaves the first card judged but
      only the second on the shared window. Workaround: `cosee look show <stem>` to put
      it back before reading. Fine as-is; noted.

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
