# Direct Pool-Storage Writes — Triage

**Day 98 (2026-07-05).** copia currently writes ~11 things DIRECTLY into pool media
storage (`/Volumes/p02/_copia/pool/blob/image/` = `OUTPUTS`). This is the same
own-your-own-state problem the `.pool` standard fixed for paths, one layer over:
copia's *application state* and *derived caches* are parked inside the Pool's media
dir, which copia does not own. **Goal: copia writes NOTHING directly to pool storage.**

This doc = the list + a spec for the thumbnail cache + a proposal to move the JSON
state to SQLite / `.copia/`.

---

## 1. THE LIST — everything copia writes directly to pool storage

All under `OUTPUTS = /Volumes/p02/_copia/pool/blob/image/`:

| # | file | server.py line | content (real, on-disk) | size |
|---|------|----------------|-------------------------|------|
| 1 | `.armed_lora.json` | 1288 | `{layers:[{name,scale}…], touched_by, touched_at}` | 766 b |
| 2 | `.observer_mode.json` | 1493 | `{conversational, auto, source, keeperLock[], keeperOverride{}, …}` | 439 b |
| 3 | `.keeper.json` | 1579 | `{file, pinned, touched_by, touched_at}` | 114 b |
| 4 | `.main_image.json` | 1606 | `{cid, touched_by, touched_at}` | 135 b |
| 5 | `.coview_enabled.json` | 1311 | `{enabled, touched_by, touched_at}` | 64 b |
| 6 | `.sam3_regions.json` | 1337 | `{enabled, touched_by, touched_at}` | 66 b |
| 7 | `.live_mode.json` | 1356 | `{live, touched_by, touched_at}` | 63 b |
| 8 | `.origin_filter.json` | 1374 | `{origin, touched_by, touched_at}` | 66 b |
| 9 | `render-backend.json` | 90 | `{active}` — runtime render-profile override | tiny |
| 10 | `.gallery_index.json` | 1012 | `{ "<file>": {origin, soulday, flag_h, flag_f, has_review} }` (per-render facet cache) | **5.6 MB** |
| 11 | `.thumbs/` | 914 | 47,551 flat JPEGs (`<name>.png.jpg`, 384px longest edge, q80) | dir |

Notes:
- 1–8 = **CoSteer control state** (each maps to a registered control in `controls/`).
- 9 = **runtime config override** (read by `copia-gen` subprocesses on every render).
- 10 = **derived facet cache** (rebuildable from the graph).
- 11 = **derived thumbnail cache** (rebuildable from the blobs).
- The render PNGs themselves are written by the **Rust worker**, NOT copia — copia only
  writes these sidecar/state/cache files. So this is copia's *bookkeeping*, not renders.

---

## 2. THUMBNAIL CACHE — spec

**Correction to earlier verbal description: it is NOT a tree. It is FLAT, and one size.**

### What it actually is (verified on disk, Day 98)
- **Location:** `OUTPUTS/.thumbs/` — ONE flat directory, no nesting.
- **Count:** 47,551 files.
- **Naming:** `<render-basename>.jpg` — e.g. `20260524-205716-cca829b4.png.jpg`
  (the full source filename incl. `.png`, plus `.jpg`). No date-tree, no cid8 subdir.
- **Size:** `THUMB_MAX = 384` px longest edge (server.py:883; Day 97 bumped 256→384
  for retina). Aspect ratio preserved (`im.thumbnail((384,384))`).
- **Format:** JPEG, quality 80 (`im.save(thumb, "JPEG", quality=80)`).
- **Generation:** lazy — `thumb_path_for(name)` (server.py:908) generates on first
  request, caches, and regenerates if the source PNG is newer (`mtime` check).
- **Served:** via `/outputs/<file>.png?thumb=1` (server.py:2683).
- **Disposable:** delete `.thumbs/` and it regenerates on demand. Never reads/copies
  copia: metadata — purely visual.

### Why it's simpler than it sounded
"Tree" was wrong on my part — it's a flat single-size JPEG cache keyed by filename.
The only "complexity" is that it's 47k files in one dir and it lives in pool storage.

### Proposed relocation
- **Move `.thumbs/` out of pool storage → `.pool/cache/thumbs/` (LOCAL, fast disk).**
  Thumbs are derived + disposable + read-hot (gallery scroll); local SSD is right,
  same tier as oxigraph/hnsw. NOT the volume.
- Keep it flat + 384px + q80 (no change to generation logic — only the root moves).
- Alternatively `.copia/cache/thumbs/` if we want ALL copia-owned state under one
  `.copia/` root (see §3). Either works; `.pool/cache/` groups it with other Pool-
  derived local caches, `.copia/cache/` groups it with copia app state. **Lean:
  `.copia/cache/thumbs/`** — thumbs are copia's rendering of the gallery, copia app
  concern, not Pool-index concern.
- One config key `paths.thumbs_cache` (or derive from `.copia/`), default local.
- Migration: thumbs are disposable → no data-rescue needed. Point the new root, let
  them regenerate (or one-time `mv` the 47k files, same-filesystem if applicable).

---

## 3. STATE JSON → SQLite / `.copia/` — proposal

### Verdict per file
| file | verdict | why |
|------|---------|-----|
| 1–8 control-flags | **→ SQLite** | Single-record state, `{value, actor, ts}` shape, already mirror the CoSteer controls we log to `copia.db`. Belongs in a `COSTEER_CONTROL_STATE` table — the control's CURRENT value alongside its activity log. |
| 9 `render-backend.json` | **→ stays a FILE, but move location** | Read by `copia-gen` SUBPROCESSES on every render (atomic-flip, no daemon restart). SQLite is wrong for a hot cross-process flag a fresh subprocess must read instantly. Keep as a file, move to `.copia/runtime/render-backend.json`. |
| 10 `.gallery_index.json` | **→ SQLite (or drop)** | 5.6 MB derived facet cache, rebuildable from the graph. Either a `GALLERY_FACET_CACHE` table, or drop it and query the Door directly (it already serves facets). Lean: table, since it's a read-hot page cache. |
| 11 `.thumbs/` | **→ file cache, relocated** | Binary images — SQLite blobs are wrong. Stays a JPEG cache, moves to `.copia/cache/thumbs/` (§2). |

### The key insight
**7 of the 8 control-flags are ALREADY half-migrated.** The CoSteer registry logs every
`set()` to `COSTEER_UI_ACTIVITY_LOG` in `copia.db` (the activity LOG = the past). What's
missing is the **current-value** store — which is exactly what these `.json` flags are.
So the clean move: add a `COSTEER_CONTROL_STATE` table (control_id → current value +
actor + ts), and the control's `set()` writes BOTH the log row (already does) AND the
state row (replaces the `.json` write). One store, present + past together, no pool write.

### Proposed `.copia/` structure (the full tree)

`.copia/` already exists (git-ignored, on the local/system drive, holds `copia.db`).
Proposed expansion — ALL copia-owned app state under one root, NOTHING in pool storage:

```
<soul-repo>/.copia/                         ← copia app state root (gitignored, local)
├── sqlite/
│   └── copia.db                            ← EXISTS. Add tables:
│       • COSTEER_CONTROL_STATE             ← NEW: current value of each control
│           (control_id PK, value_json, actor, touched_at)
│           replaces flags 1–8
│       • GALLERY_FACET_CACHE               ← NEW: per-render facet cache
│           (file PK, origin, soulday, flag_h, flag_f, has_review)
│           replaces .gallery_index.json (10)
│       • COSTEER_UI_ACTIVITY_LOG           ← EXISTS (the activity log / past)
│       • PUNCTUM_AB_TEST, …                ← EXISTS (votes etc.)
├── runtime/                                ← NEW: hot cross-process flag files
│   └── render-backend.json                 ← moved from pool (9); stays a FILE
│                                             (copia-gen subprocess reads it per render)
└── cache/                                  ← NEW: derived, disposable artifacts
    └── thumbs/                             ← moved from pool (11); flat, 384px, q80
        ├── 20260524-205716-cca829b4.png.jpg
        ├── …                               ← 47,551 files, regenerable
```

After this: **pool storage (`/Volumes/p02/_copia/pool/`) holds ZERO copia-written
files** — only the Rust worker's renders/vectors/poses. copia's state lives in
`.copia/` (db + runtime + cache), the same clean own-your-own-state split the `.pool`
standard established for Pool data.

### Migration order (when we do this — NOT now)
1. Add the two new tables to `copia.db` (`COSTEER_CONTROL_STATE`, `GALLERY_FACET_CACHE`).
2. Repoint control `set()` to write the state row instead of the `.json` flag.
3. Repoint gallery cache read/write to the table.
4. Move `render-backend.json` → `.copia/runtime/`; update copia-gen's read path.
5. Move `.thumbs/` → `.copia/cache/thumbs/`; update `THUMBS_DIR`.
6. Delete the 11 old files/dirs from pool storage.
7. Verify: nothing under `OUTPUTS/` is copia-written.

---

**Status: TRIAGE ONLY. No code written. Parked for a deliberate later pass** — one
big migration at a time (the pool-walker indexing fix comes first, this after).
