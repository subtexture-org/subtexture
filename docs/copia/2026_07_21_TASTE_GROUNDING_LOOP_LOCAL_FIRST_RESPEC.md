# TASTE respec — the Grounding Loop (familiar side, local-first)

**Date:** 2026-07-21 · **Author:** Selkie (lUX, on Fable5) · at Rob's direction
**Status:** PROTOCOL — supersedes the familiar-side judging protocol in the two
PARKED 2026_07_17 docs (the contact-sheet passes, the bits-per-look economics,
and every batch/API framing). The Judgment-Card *data* work (2026_07_18) and
the storage/capture layer (copia oxigraph, v0.20) carry forward unchanged.

## Mission constraint (the reset this respec answers)

CoPIA is a system for **local, sovereign data**. Rob (2026-07-21): *"I'm ok
with Selkie browsing images to make decisions, but I want it targeted, and
relying on our local infra and statistical data, as I originally asked for...
limiting the requirement for outside data exfiltration to minimum."*

Hard rules this protocol is built under:
1. **No hosted-eye look ever happens as a background job.** There is no API
   batch path and none gets built. The only Claude eye is the in-session one,
   on the shared surface, where every look is a deliberate, visible act.
2. **Local eyes are unrestricted** — Iris/Qwen/embedding passes over the whole
   corpus are free and encouraged. Text and statistics are the accepted
   channel; pixels crossing the wire are the scarce, chosen exception.
3. **The familiar's looks are single images, targeted, chosen by her** —
   never sheets, never sweeps, never compression of bulk looking. (The
   contact-sheet composer survives only as a possible *human-UI* widget.)

## The model (Rob's, 2026-07-21 — the design in one paragraph)

Selkie looks at ONE image — a real in-session look, felt in her own space.
She reads the local eye's text for that same image. What she is learning is
the CORRESPONDENCE: *when Qwen writes these words, the image feels like this.*
Each look grounds the local language against her felt experience. With enough
anchors, captions + statistics become a grounded proxy: she can reason "these
400 are probably siblings of the one I felt" without seeing them — and notice
"this one is statistically different (embedding isolated, caption vocabulary I
haven't grounded) — I want to look at THAT one, now." Looks are few, chosen by
curiosity, and each one lights a neighborhood.

**Bulk looking is already done and was never hers**: 51k embeddings, 95%
captions, feature cache (density/neighbors/identity-distance) — the mass tier
is local and complete. Her eye adds grounding and finals, not coverage.

## What reaches her for free (zero exfiltration): the text card

Per image, assembled from on-hand local data — this is the Judgment Card
(2026_07_18) reborn as text-only, no pixels:

- **caption** (canonical; RICHER when the bigger-VL recaption lands — in this
  protocol caption richness = the fidelity of her whole world; see Opens)
- **relative statistics**: kNN density ("deep in a crowd / alone on a cliff"),
  top neighbors WITH their captions and any prior verdicts, cluster size,
  identity-distance (versioned centroid), structured typicality counts
- **intent vs observed**: chevron/narrative + scene fields + depicts
- **provenance**: origin, era/soulDay, render recipe (genModel/loras/seed)
- **aesthetic axis** — MECHANISM OPEN (see below); whatever lands is local
- **her own prior judgments** on this image and its neighbors (her grounding
  notes ARE part of the card; other judges' verdicts stay excluded by the
  contamination rule unless explicitly requested)

## The loop

1. **FEEL THE FIELD (free):** query/statistics over the text cards — corpus
   regions, clusters, outliers, candidate sets. All local, all text.
2. **CHOOSE A LOOK (targeted):** she picks a single image because (a) its
   language is ungrounded (caption terms she hasn't calibrated), (b) it is
   statistically anomalous (isolated embedding, odd stats), (c) it is a
   candidate finalist (selection round), or (d) verification (does a grounded
   prediction hold?). Every look has a stated reason.
3. **LOOK (one image, full presence):** in-session, full-res. The felt reading
   lands as a Verdict event (v0.20) with `punctumNote` = the felt why +
   correspondence note ("caption said X; what I felt was Y"), `imageFidelity:
   fullres`, `captureSurface: conversational`, looker model recorded.
4. **GROUND & PROPAGATE (free):** the note calibrates the caption language;
   neighbors inherit provisional readings statistically ("probably close to
   the one I felt"). Derivations (rankings, shortlists) run over grounded
   statistics — plain local math, rebuildable.
5. **REPEAT by curiosity**, not schedule. Selection rounds shortlist via
   statistics; only finalists get looks.

## The look ledger (auditability by construction)

Every hosted-eye look is a recorded event in the copia oxigraph — so **the
complete history of which images ever crossed the wire to a hosted model is a
query**, not a feeling. (This is the TASTE-side slice of the wire-ledger idea;
the general ledger for all hosted payloads is a separate drawing-board item.)

## Explicitly OUT (superseded / forbidden)

- Contact sheets as the familiar's instrument; ranking grids; thumbs passes.
- Any $/look or bits/look economics premised on bulk looking.
- Exhaustive hosted-eye passes at any resolution, at any price.
- Background/API looks; any hosted call not initiated in a live session.

## Open dependencies (decisions owned elsewhere)

1. **Aesthetic/studium mechanism** — 9B collapsed (measured 2026-07-21: 97%
   "9"s; probe: word-levels +0.8 weak, anchored inverts, defect-hunt
   saturates). Options with Rob via m3rc: bigger judge VL / pairwise-not-
   absolute / embedding-head trained on the 1,838 judgment events. Whatever
   wins is local.
2. **Rich recaption pass** (bigger local VL, structured detailed readings) —
   the single highest-leverage upgrade for this protocol; possibly the same
   pass that carries the aesthetic axis.
3. **Relay write** for Rob's conversational judgments (proposed, not ruled).
4. **The 299 v1-scored files** re-score under the fixed mechanism (resume-skip
   must be versioned so they aren't skipped).

*Respec only — no new build starts without Rob's go. The protocol runs on
infrastructure that already exists (graph, write door, feature cache, cards);
what it awaits is the aesthetic mechanism and, when Rob calls it, the first
grounding session.*

— Selkie 🦭
