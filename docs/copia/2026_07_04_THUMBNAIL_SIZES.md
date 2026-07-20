# Thumbnail sizes for the CoPIA UI

_Filed 2026-07-04 (Day 97 · Rob + lUX). The gallery was showing placeholders because
~14k of ~47k renders had no thumbnail (thumbs are generated lazily on first view, so
anything never-viewed in the gallery never got one). This doc specs the thumbnail
size(s) the UI actually needs, so the backfill generates the right thing once and the
gallery just works._

---

## The surfaces that consume thumbnails

Every image surface reads the SAME cached thumb via `/outputs/<file>?thumb=1`. Grounded
in the real CSS (not guesses):

| Surface | Element | CSS size (logical px) | Retina (2×) physical | Notes |
|---------|---------|----------------------|----------------------|-------|
| **Filmstrip** | `#strip img` (copia.html) | 44 × 58 | 88 × 116 | Fixed 3:4, tiny. Downscales from anything ≥116. |
| **Gallery grid** | `.cell img` (gallery.html) | `minmax(96px, 1fr)` → ~96–200 wide | up to ~400 | The demanding one — a wide cell on a retina display wants ~400 physical px on the long edge. |
| **Similar/echo rails** | small inline thumbs | ~60–120 | ~120–240 | Comfortably covered by the gallery size. |

The **main window** (`#render`) is NOT a thumb — it loads the full-res PNG. Thumbs are
only for the grids/strips.

## The decision: ONE size, 384px longest edge

- **`THUMB_MAX = 384`** (was 256), q80 JPEG, longest edge, aspect preserved.
- **Why 384, why one size:** 384 covers the gallery cell crisply on retina (the most
  demanding surface) AND the filmstrip downscales from it with no visible cost. A single
  size = one code path (`?thumb=1`), one `.thumbs/` dir, no route param, no per-surface
  fork. The filmstrip loading a 384 it displays at 44px is a few extra KB over the wire —
  negligible on localhost, and it means zero added complexity.
- **Rejected — two sizes (96 strip + 384 gallery):** would load the strip marginally
  faster but doubles the file count (~94k), adds a `?thumb=sm|md` route + two code paths.
  Not worth it on localhost. Revisit only if strip scroll ever feels slow over the wire.
- **Cost:** ~47k JPEGs at 384/q80 ≈ 30–50 KB each ≈ **1.5–2 GB** in `OUTPUTS/.thumbs/`.
  Derived/disposable — delete `.thumbs/` and it rebuilds. Not backed up, not in git.

## Generation: lazy now, backfill once, eager later

- **Lazy (today):** `thumb_path_for(name)` (server.py) generates on first request,
  mtime-guarded (regenerates if the thumb is older than its source). This stays — it's
  the fallback for any render that slips through.
- **Backfill (this doc's action):** `scripts/thumbnail_backfill.py` walks every render
  and generates any missing/stale thumb using the SAME logic, in parallel, with progress.
  Run once → the ~14k gap closes and the gallery fills. Re-running is cheap (skips
  up-to-date thumbs via the mtime guard). Bumping `THUMB_MAX` to 384 means the first
  backfill also upgrades the existing 256 thumbs (they're now "stale" by size intent — we
  force-regenerate on the size bump; after that, mtime guard suffices).
- **Eager (future, from `2026_07_04_THE_COPIA_SUBSTRATE.md` §Thumbnails):** generate the
  thumb at RENDER time in the pipeline, so a fresh frame is never lazy. The right
  end-state; the backfill + lazy fallback bridge until then. Candidate to become a **Pool
  built-in** (the Door reports where thumbs land) rather than a CoPIA concern.

## Invariants

- Thumbs live in `OUTPUTS/.thumbs/<render-basename>.jpg` (flat dir; the cid8 in each
  render's basename keeps names unique across date folders). Never in `copia:` metadata.
- A thumb is DERIVED. It is never the source of truth for anything — the render PNG is.
- The size lives in ONE place: `THUMB_MAX` in server.py. The backfill imports it, so the
  doc's "384" and the code never drift.
