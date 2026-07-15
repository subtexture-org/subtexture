# Photo-Catalog Application Architecture — Research for CoPIA

**Date:** 2026-07-13
**Purpose:** Inform CoPIA's design as a corpus browser that moves through 1M+ PNG renders as fast as Lightroom moves through a RAW catalog. CoPIA today = localhost Python HTTP server serving an HTML/JS UI, talking to a "Pool Door" image backend over a SQLite-backed store.
**Sources:** Prioritized primary/authoritative sources — actual source code of open tools (darktable, digiKam) over blog speculation about closed Adobe internals. Every claim tagged **VERIFIED** (from source / official docs / spec) or **INFERRED** (reasoned guess), with URLs.

---

## Executive summary — the load-bearing findings

1. **The catalog and the pixels are two different systems.** Every fast browser separates an *indexed metadata DB* ("which images, what order") from a *pre-rendered preview cache* ("show me this image"). Sub-100ms browsing = **the hot path never decodes the original file** — it reads a pre-baked JPEG/PGF keyed by image id. CoPIA already has the two halves (SQLite store + Pool Door); the discipline is: browse path reads previews only.

2. **darktable's whole approach is directly copyable and open.** Mip-level JPEG pyramid on disk (`~/.cache/darktable/mipmaps-<sha1>.d/<mip>/<imgid>.jpg`, quality 10–100), aggressive SQLite PRAGMAs (`synchronous=OFF`, `journal_mode=MEMORY`, `page_size=32768`), composite indexes tuned to each sort, and — the key trick — **the current filter+sort is materialized into an in-RAM `memory.collected_images` temp table, and the grid is a windowed `WHERE rowid < N LIMIT …` query over it.** That is a virtualized list whose backing store is SQLite, not a JS array. This maps 1:1 onto what CoPIA needs.

3. **The complex UIs are native (GTK/Qt/Adobe-proprietary), scripting is a fenced-off sandbox.** darktable = GTK3 + Cairo + two homegrown widget layers (bauhaus, dtgtk); digiKam = Qt6 + KDE Frameworks + Qt Model/View (gets list virtualization for free); Lightroom = Adobe native C/C++ with **Lua only as the plugin SDK, never the core UI**. All three embed a scripting VM for third-party reach but keep it walled off from the engine.

4. **darktable is a realistic integration partner via `darktable-cli` (headless export), and PNG is a first-class input** — you can hand it a PNG and run the full non-raw develop pipeline. But **the SQLite catalog cannot be shared** (PID lock files; darktable "terminates immediately" if a lock exists), and there is **no supported way for an external process to drive a live darktable** (Lua runs *inside* darktable, event-driven; no RPC/socket). Integration = per-image CLI invocations with isolated config dirs, not a shared DB.

5. **HTML/JS is sufficient for a browse-and-steer corpus UI over 1M PNGs — if you window everything (DOM, data, thumbnails, tiles).** The boundaries where you'd be forced native/offload cluster around: RAW develop, color-accurate ICC proofing, huge-single-image 1:1, heavy on-device ML, orchestrated multi-monitor, and USB tethering — **none of which are core to a corpus browser**, and all of which the existing native stack (darktable / OpenIris / Pool) already covers.

---

# AREA 1 — Performance / caching architecture

## The core principle (VERIFIED): the fast browse path NEVER decodes the original

All three tools separate a *catalog database* (fast, indexed metadata → answers "which images, in what order") from a *preview/thumbnail cache* (pre-rendered pixels → answers "show me this image"). Browsing at sub-100ms is achieved by **never touching the source file on the hot path** — the UI reads a pre-baked JPEG/PGF preview keyed by image id, and only decodes/renders the original when the user explicitly zooms to 1:1 or enters the develop/darkroom editor.

### darktable mip-level dimensions (VERIFIED from src/common/mipmap_cache.c)
```
mip0  180 x 110      mip5  2560 x 1600
mip1  360 x 225      mip6  4096 x 2560
mip2  720 x 450      mip7  5120 x 3200
mip3  1440 x 900     mip8  6144 x 3456
mip4  1920 x 1200    mip9  7680 x 4320
mip10 = full-res "zoomed in thumbnail"
```
Plus two float buffers not on disk: `DT_MIPMAP_F` (downscaled float, for the preview pixelpipe) and `DT_MIPMAP_FULL` (full-res float, for the full/export pixelpipe). The `mip0..mip9` levels are 8-bit downscaled thumbnails for the lighttable.
Source: https://github.com/darktable-org/darktable/blob/master/src/common/mipmap_cache.h and https://github.com/darktable-org/darktable/blob/master/src/common/mipmap_cache.c

### darktable disk thumbnail cache layout (VERIFIED from mipmap_cache.c)
- Location: `$HOME/.cache/darktable/mipmaps-<sha1>.d/` where `<sha1>` = `SHA1(absolute path of the library db file)` — so the cache is bound to a specific library.
- Per-thumb path: `<cachedir>.d/<mip>/<imgid>.jpg` — one subdirectory PER mip level, filename is the integer image id.
- Format: **JPEG**, quality = `dt_conf_get_int("database_cache_quality")`, clamped to `MIN(100, MAX(10, q))`.
- Two-tier: an in-RAM primary cache (recommended ≥512 MB) loaded at startup + an optional on-disk "disk backend" (unbounded, never evicted, only as large as disk).
- Docs: https://docs.darktable.org/usermanual/4.2/en/lighttable/digital-asset-management/thumbnails/

### The caching backend design (VERIFIED from darktable.org dev blog)
- Hashtable with **hopscotch hashing** → O(1) for all ops, high fill rates, CPU-cache-friendly, "almost lock-free."
- Concurrency: multiple concurrent readers, one exclusive writer, enforced by the type system (no non-const pointer without write lock). Per-segment CAS spinlocks.
- One-time aligned memory allocation at startup (no fragmentation).
- Author claims viability "up to around 500 million images."
- Source: https://www.darktable.org/2011/10/a-new-caching-backend/

### Lightroom preview pyramid (VERIFIED, Lightroom Queen / Adobe)
- `<Catalog> Previews.lrdata` package contains `previews.db` + `root-pixels.db` and the JPEG pyramid.
- **Standard previews**: Adobe-RGB JPEGs; one preview holds a *pyramid* of sizes from thumbnail up to a max long-edge (user-set: 1440 / 2048 / 2880 / Auto — chosen to match monitor long edge so no upscaling at Fit). Used in every module EXCEPT Develop. Never discarded (that's what you look at).
- **1:1 previews**: full-resolution JPEGs, only needed at 100% zoom, auto-discardable (1 day / 1 week / 30 days / never).
- **Smart previews**: lossy DNG, 2560px long edge, partially-processed raw → act as stand-in originals for offline edit / faster face-rec / mobile sync.
- Sources: https://www.lightroomqueen.com/lightroom-performance-previews-caches/ , https://helpx.adobe.com/lightroom-classic/kb/optimize-performance-lightroom.html

### digiKam thumbnail cache (VERIFIED, digiKam docs)
- Separate DB `thumbnails-digikam.db`, thumbnails stored as **PGF** (Progressive Graphics File — wavelet, JPEG-2000-like, tuned for speed over ratio).
- Default max thumb 256×256, optional 512×512.
- Sources: https://docs.digikam.org/en/getting_started/database_intro.html , https://www.digikam.org/news/2009-08-31_digikam_1.0.0-beta4_released/

## SQLite catalog + indexing at scale (VERIFIED from darktable src/common/database.c)

Two DBs: `library.db` (schema v57 — images, film_rolls, history, tags-links) and `data.db` (schema v13 — presets, styles, tag definitions). ATTACHed as `main` and `data`.

**Runtime PRAGMAs set at DB open (database.c ~line 4430 — applied every launch, not just migration):**
```
PRAGMA synchronous = OFF        -- trades crash-durability for speed
PRAGMA journal_mode = MEMORY    -- rollback journal in RAM, not on disk
PRAGMA page_size = 32768        -- large pages (fewer, bigger reads)
PRAGMA foreign_keys = ON
```
Note: `synchronous=OFF` + `journal_mode=MEMORY` is a deliberate *speed-over-durability* choice — acceptable because the DB is a rebuildable cache of on-disk images/XMP, not the source of truth. (CoPIA should weigh the same trade: WAL is the safer modern default if the DB holds anything not reconstructable.)

**Indexes (exact CREATE INDEX statements from database.c) — note the COMPOSITE indexes tuned to each sort/filter:**
```
images_filename_index   ON images (filename, version)
images_film_id_index    ON images (film_id, filename)
images_group_id_index   ON images (group_id, id)
images_latlong_index    ON images (latitude DESC, longitude DESC)
image_position_index    ON images (position)          -- custom manual ordering
history_imgid_op_index  ON history (imgid, operation)
history_imgid_num_index ON history (imgid, num DESC)
tagged_images_tagid_index    ON tagged_images (tagid)
tagged_images_position_index ON tagged_images (position)
metadata_index          ON meta_data (id, key)
film_rolls_folder_index ON film_rolls (folder)
```
The schema is **normalized**: `images` carries `film_id`/`camera_id`/etc. foreign keys into lookup tables (`cameras`, `makers`, `models`, `lens`, `whitebalance`, `flash`, `exposure_program`, `metering_mode`), so string values are de-duplicated and joins are integer-keyed.
Source: https://github.com/darktable-org/darktable/blob/master/src/common/database.c ; schema overview: https://deepwiki.com/darktable-org/darktable/4.2-database-and-image-cache

**The virtualized-list-over-SQL trick (VERIFIED — the single most important architectural insight):**
- The current filter+sort is materialized into an in-RAM temp table `memory.collected_images` (collection.c: `DELETE FROM memory.collected_images; INSERT INTO memory.collected_images (imgid) SELECT … ORDER BY … [LIMIT ?1,?2]`). Each result row gets an implicit `rowid` = its position in the collection.
- The lighttable grid (dtgtk/thumbtable.c) is a **windowed view over rowid**: it maps screen position ↔ rowid ↔ imgid (`SELECT imgid FROM memory.collected_images WHERE rowid=?`), and loads thumbs by `SELECT … FROM memory.collected_images WHERE rowid < N ORDER BY rowid DESC LIMIT <nb_to_load * per_row>`, explicitly noting "we don't load invisible thumbs." So **filtering is a single SQL rebuild; scrolling is a bounded rowid-window query.** A virtualized list whose backing store is SQLite.
- Sources: https://github.com/darktable-org/darktable/blob/master/src/common/collection.c , https://github.com/darktable-org/darktable/blob/master/src/dtgtk/thumbtable.c

**In-memory image-metadata cache (VERIFIED from src/common/image_cache.c):**
- `dt_image_cache` is a write-through LRU cache of `dt_image_t` structs, hard-capped at **50 MB** (~75,000 images at current struct size). Populated by a prepared SELECT that JOINs `images` with the normalized lookup tables. Write modes: SAFE (sync to SQLite + XMP immediately) vs RELAXED (SQLite now, XMP deferred to shutdown/background).
- Source: https://github.com/darktable-org/darktable/blob/master/src/common/image_cache.c

## Async decode / background render queue (VERIFIED from darktable src/control)

darktable runs a **worker thread pool** draining a set of **priority job queues** (control/job.h):
```
DT_JOB_QUEUE_USER_FG    (0)  gui actions
DT_JOB_QUEUE_SYSTEM_FG  (1)  thumbnail creation — "may be pushed out of the queue"
DT_JOB_QUEUE_USER_BG    (2)  imports
DT_JOB_QUEUE_USER_EXPORT(3)  exports — only ONE ever scheduled at a time
DT_JOB_QUEUE_SYSTEM_BG  (4)  lua etc — may NOT be pushed out
DT_JOB_QUEUE_SYNCHRONOUS(1000) run inline, block till done
```
- Mipmap requests carry flags: `DT_MIPMAP_BEST_EFFORT` (return a *smaller* cached level immediately if the exact one isn't ready — so the grid **never blocks on a cold thumb**), `DT_MIPMAP_BLOCKING` (wait), `DT_MIPMAP_PREFETCH` (enqueue a background load job, no lock). Full-res decode + pixelpipe run off the UI thread as jobs; the grid shows the best-available level meanwhile, and thumbnail-creation jobs can be evicted from the queue under pressure.
- Source: https://github.com/darktable-org/darktable/blob/master/src/control/job.h , mipmap_cache.h

Lightroom's analogue (VERIFIED, Lightroom Queen): it **preloads photos on either side of the current one** in Develop, and keeps the **Camera Raw (ACR) cache** of partially-processed raw (post decode/linearize/demosaic — the deterministic front of the pipeline) as compressed `.dat` files (~a few hundred KB each since LR 3.6) so returning to an image builds the preview in ~half the time. Source: https://www.lightroomqueen.com/lightroom-performance-previews-caches/

## Cache invalidation (VERIFIED)
- **darktable**: a thumbnail is (re)generated when (a) image first imported, (b) image edited in darkroom, (c) the cached level is missing. The float preview pixelpipe re-runs whenever the history stack changes; the resulting mip is rewritten. The disk backend is never auto-evicted — cleared manually (delete the mipmaps dir) or rebuilt via `darktable-generate-cache`. Source: https://docs.darktable.org/usermanual/4.2/en/lighttable/digital-asset-management/thumbnails/
- **Lightroom**: previews rebuilt on edit; 1:1 previews aged out by policy; standard previews kept; corrupt cache → discard whole `Previews.lrdata` and rebuild.
- General model: previews keyed by (image id [+ edit/history hash]); an edit bumps the key/marks stale, and the background queue re-renders lazily on next view. (**INFERRED** that CoPIA's PNG renders — immutable outputs — make invalidation trivial: previews only ever need generating once, never re-rendered on edit.)

---

# AREA 2 — UI framework & how they achieve a highly functional, complex UI

## 1. GUI framework / toolkit per app

### 1.1 Lightroom Classic — native core (C/C++, Adobe's own frameworks) + embedded Lua for the SDK layer only

**VERIFIED — Lua is the *scripting/plugin* layer, not the UI implementation.** Adobe's SDK Programmers Guide states the SDK "is a scripting interface to Lightroom Classic that allows you to extend and customize Lightroom functionality," providing "a Lua scripting environment, which extends the Lua language with an object-oriented infrastructure." The documented plug-in surface is narrow: menu items, export/publish, metadata, HTML web engines — not the core UI. (SDK Guide 2020; https://developer.adobe.com/lightroom-classic/ )

**VERIFIED — the Lua environment is a restricted sandbox on a native host.** Plug-ins "cannot define either namespaces or classes"; only a subset of Lua built-ins is exposed (`collectgarbage`/`getfenv`/`setfenv`/`module`/`package` removed; `os` cut to `clock/date/time/tmpname`). Lua pinned to 5.1.4. Plug-in code runs *cooperatively on Lightroom's main UI thread* via `LrTasks`, with long ops pushed to background tasks — it borrows the UI thread, never owns it.

**INFERRED — the core UI/rendering is Adobe's own proprietary native C/C++ (AGM-family), not a public toolkit.** Adobe never open-sourced the Lightroom Classic UI stack, and the SDK exposes zero widget-tree/window APIs for the main app. The exact framework name is unverified.

### 1.2 darktable — GTK 3 + Cairo, with two homegrown custom-widget layers

**VERIFIED — toolkit is GTK 3** (GTK4 migration is an open *assessment* issue, ~205 files / 14–18 wks — not underway). `src/gui/gtk.c` includes `<gtk/gtk.h>` and drives the whole GUI. (https://github.com/darktable-org/darktable/blob/master/src/gui/gtk.c ; GTK4 issue #20433: https://github.com/darktable-org/darktable/issues/20433 )

**VERIFIED — Cairo is used directly for 2D drawing** (`dt_cairo_image_surface_create`, `cairo_create`, path/fill ops); icons rendered programmatically via Cairo in `src/dtgtk/paint.c`.

**VERIFIED — darktable builds a *second* widget layer on top of GTK** because stock GTK widgets were rejected on design/interaction grounds. Confirmed from source: `bauhaus.h` declares `DtBauhausWidget` via `G_DECLARE_FINAL_TYPE(..., GtkDrawingArea)` — i.e. custom widgets subclassing `GtkDrawingArea`.
- **bauhaus** (`src/bauhaus/`): custom sliders + comboboxes — click/drag anywhere, double-click reset, right-click fine-control "loupe mode", type-to-set, filter-as-you-type comboboxes. (https://www.darktable.org/2012/03/bauhaus-widgets/ )
- **dtgtk** (`src/dtgtk/`): custom icon buttons, range selectors, and the thumbnail table (§2).

The upshot: "darktable is not a typical GTK application: it has built an entire second layer of custom widgets on top of GTK … and its main canvas relies on hand-crafted event handling for pixel-accurate interactions." (https://deepwiki.com/darktable-org/darktable/5.3-theming-and-css-styling )

### 1.3 digiKam — Qt (Qt6, Qt5-compat) + KDE Frameworks, using Qt Model/View

**VERIFIED — Qt6 core with KDE Frameworks 6, Qt5/KF5 still supported.** digiKam 9.0.0 (2026-03-08) "fully ported to Qt 6.10.1"; retains Qt 5.15.x + KF 5.116 for legacy bundles. (https://www.digikam.org/news/2026-03-08-9.0.0_release_announcement/ )

**VERIFIED — thumbnail/catalog views are standard Qt Model/View.** The categorized icon view is `DCategorizedView` composing a `DCategorizedSortFilterProxyModel` + `DCategoryDrawer` over a `QAbstractItemModel`. digiKam gets huge-list handling, sort/filter/categorize largely **for free** from Qt's model/view/proxy/delegate stack. (https://lxr.kde.org/source/graphics/digikam/core/libs/widgets/itemview/dcategorizedview_p.h )

**VERIFIED — extensibility is compiled C++ `DPlugins`** (Generic / Editor / Bqm / Image Loader / RAW Import) — **no embedded scripting VM**.

| App | Core UI toolkit | 2D/render | Custom widget layer | Scripting/plugin VM |
|---|---|---|---|---|
| Lightroom Classic | Adobe native C/C++ (proprietary; *INFERRED*) | GPU-accelerated develop canvas (*INFERRED*) | n/a (native) | Embedded **Lua 5.1.4**, sandboxed (*VERIFIED*) |
| darktable | **GTK 3** (GTK4 assessed only) | **Cairo** direct drawing | **bauhaus** + **dtgtk** (*VERIFIED*) | Embedded **Lua** (*VERIFIED*) |
| digiKam | **Qt 6** (Qt5 compat) + **KDE Frameworks** | Qt/QPainter + Qt Model/View | Qt widgets + `DCategorizedView` (*VERIFIED*) | C++ **DPlugins** (no scripting VM) |

## 2. View stack: filmstrip + grid (lighttable) + loupe + develop (darkroom)

### 2.1 darktable — one "view" system + a virtualized thumbnail table
**VERIFIED — views are pluggable modules under `src/views/`** (lighttable, darkroom, map, tethering, slideshow, print). The develop context `dt_develop_t` holds the edited image, its history stack, and the pixelpipes.

**VERIFIED — thumbnails draw through a single virtualized widget `thumbtable` (`src/dtgtk/thumbtable.h`), shared by lighttable AND filmstrip**, with three modes: FILEMANAGER (grid), FILMSTRIP (single row), ZOOM (zoomable grid). It is **windowed**: the struct keeps `GList *list` containing "only the images drawn at screen (even partially)," plus `offset` (rowid), `thumbs_per_row`, `rows`, `thumb_size`. A 50k-image collection only materializes the on-screen thumbnails; scrolling shifts the window by rowid/offset.

**VERIFIED — culling is a distinct lighttable mode** for side-by-side comparison (fixed/dynamic N). (https://docs.darktable.org/usermanual/development/en/lighttable/lighttable-modes/culling/ )

**VERIFIED — the darkroom center view renders the FULL pixelpipe output; a smaller PREVIEW pipe feeds the navigation thumbnail** (`DT_DEV_PIXELPIPE_FULL` vs `DT_DEV_PIXELPIPE_PREVIEW`). **INFERRED**: the processed buffer is blitted to the GTK drawing area via Cairo.

### 2.2 digiKam — Qt Model/View gives virtualization for free
**VERIFIED** — the grid is `DCategorizedView` over an `ItemFilterModel` proxy. **INFERRED** — because it derives from Qt's `QAbstractItemView`/`QListView` family, it inherits Qt's viewport virtualization (only visible delegates painted) — a different route to darktable's hand-built windowing. Thumbnails cached in `thumbnails-digikam.db` as PGF.

### 2.3 Lightroom Classic
**VERIFIED (product docs)** — Library Grid + Loupe + bottom Filmstrip + separate Develop module. The SDK exposes catalog/collection/photo objects but **no** grid/loupe/develop rendering internals. **INFERRED** — virtualized grid rendering is a certainty at 100k+ scale; exact impl is proprietary.

## 3. GPU / rendering pipeline for the editing surface

### 3.1 darktable — OpenCL-accelerated pixelpipe (VERIFIED, cross-checked against source)
- **The "pixelpipe" is the editing engine**: a directed chain of IOP (Image OPeration) modules where each module's output feeds the next (`src/develop/pixelpipe_hb.c`, `src/develop/imageop.c`; ordered via versioned `iop_order`).
- **Five simultaneous pipe instances** at different resolutions so editing feels live: FULL (center), PREVIEW (navigator), PREVIEW2 (2nd window), THUMBNAIL (lighttable), EXPORT.
- **OpenCL gives most IOP modules a `process_cl` GPU path** (verified in source: `piece->process_cl_ready`, `pipe->opencl_error`). Kernels compiled at runtime, cached as binaries in `~/.cache/darktable/`.
- **CPU fallback is automatic and per-module**: a non-zero `process_cl` return (e.g. `CL_MEM_OBJECT_ALLOCATION_FAILURE`) transparently falls back to CPU for that module — a pipe can mix GPU + CPU stages.
- **Tiling handles images larger than GPU (or CPU) memory** (`src/develop/tiling.c`, `PIXELPIPE_FLOW_PROCESSED_WITH_TILING`): splits into overlapping ROIs; tile size = device memory − ~600 MB headroom, using each module's declared `factor_cl`/`maxbuf_cl`/`overlap`/`align`.
- **Pipeline caching**: modifying a module mid-pipe only reprocesses downstream; upstream results cached.
- Sources: https://deepwiki.com/darktable-org/darktable/2.5-opencl-acceleration , https://darktable.gitlab.io/doc/en/darktable_and_opencl_activation.html , https://github.com/darktable-org/darktable/blob/master/src/develop/pixelpipe_hb.c

### 3.2 digiKam
**VERIFIED** — editor works in 16-bit color; GPU is used via OpenCV DNN for AI features (face/similarity), **not** documented as the interactive edit-canvas renderer. **INFERRED** — core editor filters are CPU (multi-threaded) DImg ops.

### 3.3 Lightroom Classic
**INFERRED** — Develop uses GPU acceleration (OpenGL/DirectX/Metal by platform), but no primary/SDK source documents the internal renderer.

## 4. Plugin / extensibility model

### 4.1 Lightroom — Lua SDK (VERIFIED)
A plug-in = Lua scripts + `Info.lua` manifest. Four extensible surfaces: menu items, export/publish services, metadata (custom fields + panel layout), HTML web engines. API namespaces include `LrCatalog`/`LrCollection`/`LrPhoto`, `LrExportSession`/`LrExportRendition`, `LrView` (declarative widget factory — **for plug-in dialogs only, not the main app UI**), `LrTasks`/`LrHttp`/`LrFileUtils`, etc. Plug-ins inject UI only into defined dialog slots (`sectionsForTopOfDialog(...)`). Examples: https://github.com/Jaid/lightroom-sdk-8-examples

### 4.2 darktable — Lua scripting API (VERIFIED)
Scripts load at startup from system + user `luarc` in `~/.config/darktable/`. Core capabilities: `darktable.register_event(...)` (hook import/export/mouse/shortcut events), `darktable.register_storage(...)` (add a Lua export storage — how scripts pipe exports to external tools), `darktable.register_lib(...)` (add a persistent side-panel module), `darktable.register_action(...)`, widgets via `darktable.new_widget(type){...}`, preferences, image/DB access, and `darktable.control.execute(...)` to call external programs. Scope: extends the C core, cannot rewrite it. Scripts: https://github.com/darktable-org/lua-scripts

### 4.3 digiKam — C++ DPlugins (VERIFIED)
Five compiled-plugin families, no scripting language.

## Cross-cutting takeaways for CoPIA's UI
- **Two proven routes to "don't render thousands at once":** (a) hand-rolled viewport windowing (darktable's `thumbtable` keeps only on-screen thumbs in a `GList`); (b) inherit it from a mature model/view toolkit (digiKam via Qt). **For an HTML/JS UI, a virtualized-grid library is the direct equivalent — don't reinvent windowing.**
- **Multi-resolution pipe instances decouple "interactive" from "final"** — separate a cheap thumbnail path from an expensive full-res path.
- **A device-independent thumbnail cache with eviction is the standard scaling trick** (AdobeRGB thumbs converted at display; PGF-compressed thumb DB).
- **Extensibility: embed a sandboxed scripting VM for reach, keep the core native** — both Lightroom and darktable fence the script VM off from the engine.

---

# AREA 3 — Integrating WITH darktable from an external app

Four realistic surfaces: (1) `darktable-cli` headless export, (2) embedded Lua API, (3) PNG-as-input develop, (4) the shared SQLite catalog.

## 3.1 — darktable-cli: the headless export/processing binary (VERIFIED)
darktable ships a true GUI-less binary `darktable-cli` that "does not open any display — it works in pure console mode," recommended "for servers running background jobs." It is fundamentally an **export/render tool**, not remote control:
```
darktable-cli <input file or folder> [<xmp file>] <output file or folder> [options] [--core <darktable options>]
```
Key options (all VERIFIED from the darktable-cli manual / man page):
- `--width <px>` / `--height <px>` — limit exported dimensions.
- `--hq <0|1>` (default true) — high-quality resampling; `--upscale <0|1>` (default false).
- `--style <name>` / `--style-overwrite` — apply a `.dtstyle` already imported into `data.db`.
- `--apply-custom-presets <0|1>` (default true) — whether to load `data.db`. **Disabling it is the only way to run multiple CLI instances — at the cost of `--style`.**
- `--out-ext <jpeg|tiff|png|openexr|…>` — output format (also J2K/PDF/WebP/JXL).
- `--icc-type` / `--icc-file` / `--icc-intent` — output color management.
- `--core …` — pass core options (`--configdir`, `--library`, `--cachedir`, `--conf key=value`). Per-format settings go through `--core --conf plugins/imageio/format/<FMT>/<OPT>=<VAL>`.

Sources: https://docs.darktable.org/usermanual/development/en/special-topics/program-invocation/darktable-cli/ , https://www.mankier.com/1/darktable-cli

**Headless / no X server: yes on current versions** (the display dependency was removed). Historical caveat: very old versions needed `xvfb-run` (bug #9473). The current "no X needed" state is VERIFIED via the official manual; the exact fix version is INFERRED (redmine was unreachable).

**XMP/style application:** passing `<xmp file>` applies that darktable-native history stack during export. **Limitation (VERIFIED):** Lightroom/ACR XMP sidecars are NOT converted headlessly — output is pixel-identical to no sidecar; the Lr→darktable conversion only happens when the image is opened in the GUI (issue #20953).

## 3.2 — The Lua API for external control (VERIFIED)
**The model: Lua runs INSIDE darktable, event-driven — NOT an external RPC server.** At startup darktable runs the two `luarc` scripts; "this is the only time darktable will run Lua scripts by itself," after which scripts react to registered event callbacks. **There is no built-in RPC/socket/named-pipe server** an external process can connect to. An external app cannot, out of the box, command a live darktable.
- Lua CAN import programmatically: `darktable.database.import(location)` (nonblocking for directories; pair with a `post-import-film` callback). Plus `duplicate`/`move_image`/`copy_image`/`delete`.
- Hookable events: `post-import-image`, `post-import-film`, `pre-import`, `intermediate-export-image`, `pixelpipe-processing-complete`, `exit`, etc.
- Lua can call OUT: `darktable.control.execute(command)` (non-blocking shell). `luasocket` could in principle open a listener in a background loop, but this is **DIY/unsupported** — no official socket/RPC script exists.
- **Bottom line:** supported model is *darktable drives Lua*, not *external app drives darktable*. Clean integration = the CLI, not live Lua RPC.

## 3.3 — PNG as a "rawish" input (VERIFIED)
**PNG is a first-class INPUT format.** darktable "natively reads … JPEG, 8-bit/16-bit PNG and 8-bit/16-bit TIFF" plus the full raw set. The pixelpipe runs on non-raw input **minus the raw-only modules**: demosaic, raw black/white point, and raw-sense white balance are inherently N/A for an already-demosaiced PNG (VERIFIED that these modules are raw-only in scope; INFERRED that they're simply inactive for PNG). All non-raw modules (exposure, tone/filmic/sigmoid, color balance, crop, sharpen, output ICC, export) apply normally. So "treat PNG rawish" is true for everything except the raw-reconstruction stages — which are correctly N/A because a PNG has no mosaic. Source: https://docs.darktable.org/usermanual/development/en/overview/supported-file-formats/

## 3.4 — Realistic integration surface (assessment)
- **(d) Shared SQLite catalog — NOT safe / NOT supported (VERIFIED).** darktable writes its PID to `library.db.lock` / `data.db.lock` on start and **"will terminate immediately"** if a lock exists. An external app must **not** read/write darktable's live DB, nor run against a DB a GUI/CLI holds. Source: https://docs.darktable.org/usermanual/development/en/special-topics/program-invocation/darktable/
- **(a) Watched-folder import — no native watcher.** Import is manual (GUI) or Lua (`database.import`). A watched-folder pipeline needs an external watcher (inotify/fswatch).

**Realistic-path ranking (INFERRED, grounded in the verified facts):**
1. **BEST — `darktable-cli` per-image/per-folder export**, each invocation given an **isolated `--core --configdir/--library/--cachedir`** to avoid the lock. Headless, deterministic, supported.
2. **GOOD — external watcher (inotify/fswatch) + `darktable-cli`** for "watched folder → develop → export."
3. **SITUATIONAL — Lua callbacks inside a running darktable** to post-process exports (in-process only).
4. **AVOID — concurrent access to `library.db`/`data.db`; and relying on live external control** (no supported socket/RPC).

**Net for CoPIA:** darktable is a viable *develop/export worker* driven by per-image CLI calls with isolated config dirs — treat it like a render backend, not a shared database. PNG-in works. Do not couple the catalogs.

---

# AREA 4 — The HTML/JS ceiling (the boundary question)

**Scope:** browse, filter, sort, loupe/zoom, and steer 1M+ PNG renders — *not* a RAW develop engine.

## 1. What a browser HTML/JS app CAN do WELL
- **Virtualized grids (VERIFIED):** windowing renders only visible DOM nodes + small overscan; live-node count stays constant regardless of total (typically ~10–15). A 1M-image grid scrolls like a 1K grid *for the DOM portion*. Libraries: react-window, virtua, TanStack Virtual, AG Grid (2-axis DOM virtualization). **Caveat (INFERRED):** a naïve single giant spacer div hits browser scroll-geometry limits (~16.7M–33.5M px) — use a library that does fractional scroll mapping. And virtualization fixes *DOM* cost only — you must also window the data + thumbnails.
- **Canvas/WebGL/WebGPU (VERIFIED):** WebGPU is now baseline across all major browsers (Chrome 113+, Firefox 141 Win / 145 macOS, Safari 26). Compute pipelines make GPU tiling/resample/color/histogram practical. Canvas 2D is fine for grid + simple loupe.
- **IndexedDB / OPFS (VERIFIED quotas):** shared per-origin quota is a large fraction of disk — Chrome ≤60% of disk/origin; Firefox best-effort min(10% disk, 10 GiB); Safari ~60%. `localStorage` is the tiny one (5–10 MiB) — never use it for the catalog. **Sizing (INFERRED):** 1M metadata records @ ~1–2 KB ≈ 1–2 GB — comfortable everywhere. For complex filter+sort, layer **SQLite-in-WASM (wa-sqlite/sql.js) on OPFS** (synchronous access handles in Workers) for real indexed queries. `navigator.storage.persist()` protects against eviction (Safari evicts script-written data after 7 days idle).
- **Off-main-thread (VERIFIED):** OffscreenCanvas renders in a Worker; `createImageBitmap()` decodes async; `transfer*ImageBitmap()` is zero-copy. Decode + thumbnail-gen + color transforms run in a worker pool while the grid stays responsive. PNG decodes natively and fast.
- **Local files:** File System Access API (`showDirectoryPicker`) is **Chromium-only** (Firefox/Safari refuse it). **But CoPIA already serves via localhost HTTP, so the server reads the FS and the browser just fetches URLs — this limitation is sidestepped entirely.**

## 2. What it CANNOT do well / at all (vs native)
- **RAW decode:** browsers can't natively; WASM (LibRaw) is ~2× slower + memory-fragile. **Irrelevant here** (corpus is PNG); if RAW is ever added, decode server-side.
- **Memory ceilings (VERIFIED — the hardest wall):** V8 JS heap ~**4 GB/tab** (pointer compression); ArrayBuffer max ~**2 GB** on 64-bit. **Consequences (INFERRED arithmetic):** can't hold 1M rich metadata objects live (→ IndexedDB/OPFS, windowed); **can't hold 1M decoded thumbnails** (a 256×256 RGBA = 256 KB; 1M = **256 GB**) → decode only the visible window, `ImageBitmap.close()` on scroll-away; a single 500 MP image decoded = 2 GB (at the wall). **Memory forces a strictly windowed architecture — not optional.**
- **GPU/ML compute:** WebGPU is the ceiling (no CUDA/Vulkan/Metal direct); measured up to ~10× slower than native CUDA for LLM decode, WGSL matmul is float-only. Fine for image ops; **for heavy on-device ML, offload to native OpenIris/Pool.**
- **Multi-window/monitor:** Window Management API (`getScreenDetails`) is Chromium-only + permission-gated; Firefox/Safari can't. App-orchestrated grid-on-monitor-1 + loupe-on-monitor-2 needs native for cross-browser.
- **Color management (VERIFIED):** Canvas 2D supports `{colorSpace:"display-p3"}` and sRGB, `color-gamut` media query, WebKit wide-gamut canvas — but **no arbitrary ICC-profile rendering** (WICG declined it) and no full 10/16-bit end-to-end pipeline. Enough for browse + rough steer on P3 displays; **not** for color-critical soft-proofing.
- **True 1:1 on very large images (VERIFIED):** canvas max dims differ by browser — Chrome/FF 32,767 px (area ≤268M/473M px), **Safari desktop ≤16.7M px area, iOS ≤4096²**. A 100 MP image exceeds Safari's area limit and blows iOS's — **tiling (OpenSeadragon/deep-zoom) is mandatory** for outlier-large renders, lowest threshold on Safari/iOS. Most PNG renders (≤ a few thousand px/side) fit in one canvas everywhere — loupe is trivial.
- **Hardware (USB tethering):** WebUSB is Chromium-only. Non-feature for a corpus browser.

## 3. Verdict
**For a browse-and-steer corpus UI over 1M PNG renders — virtualized grid + loupe + filter/sort — HTML/JS is sufficient.** Every core need maps to a browser strength: virtualized grid (constant DOM cost), IndexedDB/OPFS (or SQLite-WASM) catalog well inside quota, native PNG decode + OffscreenCanvas workers, Canvas 2D loupe (tile only outliers), WebGPU steer preview (now baseline), and the localhost server that neutralizes the File System Access split. **1M scale is handled not by the browser being fast, but by discipline: window everything (DOM, data, thumbnails, tiles).**

**Concrete boundary list — where you'd be FORCED native / offload to darktable/OpenIris:**
1. **RAW ingest/develop** → server-side (darktable/native).
2. **Color-accurate proofing** (arbitrary output ICC, true 10/16-bit pipeline) → native. Canvas caps at sRGB/Display-P3.
3. **Very-large single-image 1:1 without tiling** (>4096² iOS, >16.7M px Safari, near 2 GB/4 GB walls on Chrome/FF) → tile in-browser, or native if you refuse to tile.
4. **Holding the full corpus in memory** → impossible; window or use a native process.
5. **Heavy on-device ML** (embeddings/upscalers/steering at scale) → offload to native OpenIris/Pool (WebGPU up to ~10× slower).
6. **Orchestrated multi-monitor layout** → Chromium-only/permission-gated; native for cross-browser.
7. **Tethered capture / USB** → Chromium-only; native.
8. **Persistent silent arbitrary-path FS access across all browsers** → Chromium-only; the localhost server covers *serving*, but cross-browser direct-FS writeback is a native/server job.

**Everything else — the actual browse-filter-sort-loupe-steer loop over 1M PNGs — stays comfortably inside the HTML/JS ceiling given a windowed architecture.** The real boundaries cluster around RAW develop, color-critical proofing, huge-single-image, heavy ML, multi-monitor, and hardware — none core to a corpus *browser*, all covered by the existing native stack.

---

## Direct implications for CoPIA (synthesis)

1. **Keep the browser UI.** For browse-and-steer over 1M PNGs, HTML/JS is the right tool. The one non-negotiable is **window everything** — grid DOM, the data window (query the store per visible range), and thumbnails (decode visible, discard on scroll). This is exactly what darktable does with `memory.collected_images` + `thumbtable`.

2. **Adopt darktable's catalog pattern in the SQLite store.** Materialize the current filter+sort into a temp/materialized result set with a positional rowid, and have the UI request bounded rowid windows — not offset-paginate a live join on every scroll. Use composite indexes matched to each sort order (the `(film_id, filename)`, `(group_id, id)` pattern). Consider WAL (safer than darktable's `synchronous=OFF` unless your store is purely a rebuildable cache) and a large page size.

3. **Build a two-tier PNG-preview cache like the mip pyramid.** Pre-render each PNG to a small JPEG/WebP thumbnail (content-addressed on disk, one dir per size level) so the browse path fetches previews, never full PNGs. Since renders are immutable, invalidation is trivial — generate once. Serve the exact preview level the grid/loupe needs. A background job queue (with best-effort "return smaller level now, upgrade later") keeps the UI non-blocking.

4. **If you want develop/export, wire darktable as a render worker — not a shared catalog.** Drive `darktable-cli` per image with isolated `--configdir`/`--library`/`--cachedir`; feed PNGs directly (they develop fine minus raw-only modules); apply darktable-native XMP or pre-imported `.dtstyle`. Never share the SQLite catalog, never rely on live external control of a running darktable.

5. **Offload the hard-native cases to the stack you already have.** Heavy ML/embeddings/steering → OpenIris/Pool. Color-critical proofing, RAW, huge-single-image beyond tiling → out of browser scope; don't build them in JS.

---

### Verification confidence
- **Strongest (source-verified from code/official docs):** darktable's mip pyramid dims + JPEG disk cache + SHA1 addressing; the exact PRAGMAs and CREATE INDEX statements; the `memory.collected_images` rowid-windowing; the 50 MB image cache; the priority job-queue model; GTK3+Cairo+bauhaus/dtgtk; the OpenCL pixelpipe + tiling + CPU fallback; the full Lua API; `darktable-cli` options + the two lock mechanisms; PNG as supported input; digiKam Qt6/KF6 + Model/View + PGF thumbs; Lightroom's Lua-only SDK; and all Area-4 web-platform limits (quotas, canvas/heap/ArrayBuffer caps, WebGPU/FS-Access/WebUSB/Window-Management support).
- **Inferred (no primary source):** Lightroom's exact native UI framework and Develop GPU internals; the precise Cairo blit in darktable's darkroom; digiKam's `DImg` naming and CPU/GPU edit split; the exact darktable version that dropped the X-server dependency; demosaic/raw-WB *runtime* behavior on PNG (module *scope* is verified raw-only). These are reasoned from adjacent verified evidence, flagged inline.
