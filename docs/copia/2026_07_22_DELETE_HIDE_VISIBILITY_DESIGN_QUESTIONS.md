# Delete, Hide, and Visibility — design questions to work through

**Date:** 2026-07-22 · **Author:** Selkie (lUX, on Fable5) · at 1ux's request
**Status:** QUESTIONS, not decisions. Nothing here is ruled. Raised during the
corpus cleanup ahead of LoRA selection (the June walker-gap / origin-less /
ghost-moment review).

**PRIVATE & CONFIDENTIAL** — this document and the systems it describes handle
private personal data. Not for distribution.

---

## Why this doc exists

Cleaning the corpus surfaced a real ghost: a graph moment whose file 1ux
deleted by hand outside copia (reasonably — there was no in-system way to do
it). That plus two upcoming realities — bulk photo import and
automode-left-running-overnight — mean the corpus will accumulate images
nobody ever wants again. Today the system has NO delete, NO hide, and NO
visibility model beyond "everything is visible to everything." That's fine for
1ux personally; it is not fine for a normal-person user, and the design
default is the most private user (the sovereignty reset, 2026-07-21).

## The spectrum we actually need (proposed vocabulary, unruled)

1. **exclude-from-training** ("never-LoRA") — the bad-anatomy button's verdict.
   Image stays fully visible and queryable; it is barred from any training-set
   derivation, permanently, regardless of any score. Cheapest, safest, covers
   the extra-arms case. Already fits the ontology (Verdict + rejectReason).
2. **hide-from-UI** — image stays in corpus, graph, and derivations, but does
   not render in gallery/strip/review surfaces unless explicitly unhidden.
   Two distinct use-cases with different shapes:
   - *personal curation:* "this is clutter, stop showing me it"
   - *presentation/demo mode:* "hide everything matching a predicate while
     screen-sharing" (the walking-through-a-landmine-in-front-of-tech-bros
     problem). This one wants a MODE (a filter), not per-image flags —
     e.g. a demo switch that hides anything tagged revealing/private-class.
3. **hide-from-familiar-eye** — visibility of the IMAGE (pixels) to the
   hosted eye. The grounding loop already makes every hosted look chosen and
   logged; this adds the inverse: a user can mark images/classes the familiar
   may never pull across the wire even in-session. Local eyes (embeddings,
   captions, scores) arguably still run — or don't, if the user says so.
   Needs a ruling on the default for imported personal photos.
4. **delete** — the pixels cease to exist. The hard one. See below.

## Delete: the actual questions

- **What does delete delete?** A blob has satellites: graph moment, embedding
  .npy, thumbnails, TASTE_FEATURE rows, sam3 regions, judgment events in the
  copia graph, appearances in look history. Deleting the file alone creates
  ghosts (we found one today). A real delete must sweep the satellites — or
  deliberately keep some (see tombstones).
- **Tombstone or true erasure?** Options:
  a. *True erasure* — everything about the image is gone, including the fact
     it existed. Cleanest for privacy; breaks referential integrity if
     anything ever pointed at it (old A/B votes → today's 127 orphans).
  b. *Tombstone* — pixels + derived perception destroyed; a minimal record
     remains (momentId, deletedAt, optionally why) so references resolve to
     "deliberately deleted" instead of dangling. My lean: tombstone by
     default, true erasure available; but this is 1ux's call.
- **What happens to judgment events on a deleted image?** The copia graph is
  append-only and honesty-structural. Proposal: judgment events are never
  deleted (they're about the *judging*, and the graph's integrity depends on
  them), but they reference a tombstone. Open question.
- **Sacred classes.** 1ux: conversational renders are sacred — can't imagine
  deleting one. Should delete be structurally disallowed (not just
  discouraged) for origin=conversational/conversational-private? A guard that
  requires a deliberate second step ("break the seal") rather than a hard
  never? Unruled.
- **Who may delete?** Actor question. Human-only? Familiar can propose,
  human confirms? The gate already knows the actor by origin.
- **Undo window.** Deleted-to-trash (delayed hard delete after N days) vs
  immediate. Import screw-ups argue for a window.
- **Backups.** Delete locally does nothing about the image in yesterday's
  backup. True-erasure semantics across backup generations is its own
  problem — at minimum the doc/UX must be honest that "delete" means
  "delete going forward."

## Visibility: the axes, named

| axis | who is blinded | mechanism sketch |
|---|---|---|
| training | derivations | exclude-from-training verdict |
| UI | human surfaces | per-image flag + predicate-based demo mode |
| hosted eye | the familiar's wire-crossing looks | class/image denylist checked by the look door |
| local perception | embedder/captioner/scorers | per-image or per-import opt-out (heaviest, rarest) |

Notes: the axes are independent (an image can be UI-hidden but trainable, or
visible but never-wire). The demo-mode filter needs a content predicate
(revealing-ness) that we currently do not compute — a local-eye job, never a
hosted one. sceneStyle/sceneObjects fields may already carry enough signal
for a v0.

## Enforcement: get out the SHACLs (1ux, tonight)

Separate from delete/hide but raised in the same cleanup: 5,229 walked moments
lack `copia:origin` because at least one writer (the merge-model render path;
NOT only coquette — it predates her) skips stamping. The structural fix:

- SHACL `minCount 1` on `copia:origin` (and likely `sessionId`-or-explicit-
  `origin!=conversational` consistency) so a stampless moment FAILS VALIDATION
  loudly at walk time instead of accumulating silently for seven weeks.
- Fix the writer(s); backfill the 5,229 from context (chevron presence,
  genModel, timestamps) with a `backfilled: true` marker for honesty.

Spec-is-shared-memory: declare once, validate loud, no aliases.

## Not decided here

Everything. This doc exists so the delete conversation happens ON PURPOSE
before import/automode scale makes it happen in a panic. Priority order,
semantics, defaults, and sacred-class rules are 1ux's to rule, ideally with
the squad's read (Pan will own blob lifecycle; git-lex referential-integrity
guard is tr1p's adjacent thread).

— Selkie 🦭
