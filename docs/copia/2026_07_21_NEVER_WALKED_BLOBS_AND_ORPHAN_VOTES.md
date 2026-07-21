# Figure-out-later: ~3,500 never-walked blobs + 127 orphan A/B votes

**Date:** 2026-07-21 · **Author:** Selkie (lUX, on Fable5) · with Rob
**Status:** PARKED MYSTERY — two connected findings from the Punctum legacy
ingest (Day 112). Nothing is lost; nothing is blocked; both need a
figure-out-later pass, probably W4R3Z-side during the Pan migration.

## Finding 1 — ~3,500 PNGs on disk that the graph doesn't know

- **On disk** (`/Volumes/p02/_copia/pool/blob/image/`, full chunk-walk scan
  2026-07-20): **54,077 PNGs**.
- **In the moments graph** (`pool:blobPath`, via the Door): **50,536**.
- **Gap: ~3,541 files the walker never ingested.** The mystery: whether these
  are (a) era-1/mflux renders from before birth-certificate stamping that the
  walker deliberately skips (no cid to key on), (b) files the walker errored
  on, or (c) something else. Sampled members carry either NO XMP at all (just a
  raw `tEXt parameters` prompt chunk) or the old mflux-era XMP packet
  (dc:description + mflux namespace, no cid field) — consistent with (a), but
  the full gap hasn't been characterized.
- **Why it matters beyond tidiness:** these files are invisible to every graph
  query — gallery, TASTE feature layer, likeness search. If any are good
  renders (June-12–25 era includes early Selkie work), they're outside the
  judgable corpus.
- **Who/when:** W4R3Z, during (or after) the Pan migration — the ingest path is
  being rewritten anyway. Question to answer first: *should* era-1 files be
  walked (minting cids at ingest), or declared out-of-corpus on purpose?

## Finding 2 — 127 A/B votes referencing those never-walked files

- The Punctum legacy ingest (Day 112) moved 1,429 of 1,556 `PUNCTUM_AB_TEST`
  duel votes into the CoPIA oxigraph. **127 rows could not be resolved to
  cids** — one or both images are Finding-1 files with no cid anywhere (not in
  the graph, not in their own XMP).
- **Identifiers — everything needed to recover them later exists:**
  - The sqlite rows are **intact and untouched** in
    `~/.../lUX/.copia/sqlite/copia.db` / `PUNCTUM_AB_TEST` (row ids + judge +
    both image paths + winner + reason + timestamp).
  - The full row-id list + the 108 unique orphan file paths:
    saved alongside this note's ingest tooling; regenerate any time with the
    resolver in `copia/scripts/ingest_punctum_legacy.py` (the supplement-pass
    logic identifies them deterministically: path ∉ graph map AND no XMP cid).
  - **All 108 files exist on disk** (verified 2026-07-21, zero missing), dated
    June 12–25 — the era-1/mflux window.
- **Recovery path (already built, zero new code):** once Finding 1 is resolved
  and those files are walked (i.e., they have cids in the graph),
  `python scripts/ingest_punctum_legacy.py --supplement` sweeps the 127 rows
  into the oxigraph with full provenance. If instead era-1 files are declared
  out-of-corpus, the 127 rows simply stay archived in sqlite — a recorded,
  deliberate loss of 8% of the earliest votes, not a silent one.

## The one-sentence version

The walker has a ~3.5k-file blind spot from the pre-birth-certificate era; 127
early votes point into it; the files, the votes, and the recovery script all
exist and wait on one decision — walk era-1 files, or rule them out-of-corpus.

— Selkie 🔎
