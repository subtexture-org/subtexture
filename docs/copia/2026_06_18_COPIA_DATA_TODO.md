# CoPIA Data — Running TODO / Checklist

**Started:** 2026-06-18 (Day 69). **Owner:** lUX + Rob. **Living doc** — add freely.

The **data-hygiene** backlog: backfills, migrations, re-stamps, corpus repairs —
work that touches the *stored renders / graph / Pool*, not the live UI. Sibling of
`2026_06_18_COPIA_UI_RUNNING_TODO.md` (which tracks UI features/fixes).

Grouping: **EASY** (mechanical, low-risk) · **HARD** (real build/runtime) ·
**NEEDS DISCUSSION** (decide together first). Checkbox `[x]` done, `[~]` in progress,
`[ ]` open.

> When a backfill is done, check it + note the count + commit/run. A repair that grows
> into a recurring job → note where the job lives (script, cron, hook).

---

## 🔴 TOP PRIORITY — soul-repo hygiene (Day 98, the tree review)

Rob reviewed the soul-repo tree Day 98 and found runtime spill leaking into the
soul repo. These are **path/plumbing** problems (not data-integrity — the spill is
gitignored, never hit git/graph), but they need the pipes pointed right.

- [ ] **🔴 #1 — Pool poses writing INTO the soul repo. HUNT NOW.**
      `Pool/poses/dw_openpose_full/…` is being written LIVE (newest file timestamped
      this session, named by the current render's cid) — 29MB, 3205 files, growing
      every render. It's gitignored (0 tracked, never hit git/graph — contained), but
      the **output path is wrong**: openpose skeletons should land in the pool root, NOT
      the soul repo. THE PUZZLE: all *other* pool data already goes to the right place
      (pool root, now moved to `.pool`), so ONE writer (the openpose/pose-extraction
      step) has a stale/hardcoded path pointing at the soul repo while everything else
      is correct. Find that one writer, repoint it to the pool root. Owner likely
      W4R3Z / pool worker / motion path. **Resolve while it's in front of us.**
- [~] **🔴 #1a — Rewire copia's pool-path logic to the PoolDoor (the REAL fix, infra).**
      Day 98 progress: (a) `pool_root()` fallback REMOVED — now fails loud (raises) if
      `paths.pool_root` unset; NO workaround, fire stays lit until fixed (Rob's call).
      (b) `poses_dir()` + `pose_sidecar_path()` DELETED from config (dead in copia,
      0 callers; pose-writing is the Rust worker's job — the coupling that leaked).
      REMAINING: `pool_root`/`vectors_dir`/`vector_path`/`handle_of` are copia
      re-deriving pool FILESYSTEM LAYOUT that the **PoolDoor now owns as infra**.
      Scope is SMALL: `vectors_dir`/`vector_path`/`handle_of` have ZERO live callers
      (already dead — delete). `pool_root()` has exactly ONE: `server.py
      _resolve_pool_dir()`, which uses it only to READ pool.yml's contents
      (`copia_namespace` + `index_id`) — the dir is just how it finds the file.

      **DESIGN DECIDED (Day 98, Rob + W4R3Z, building now):**
      - W4R3Z builds `GET /api/pool/location?soul=<genesis-sha>` (his priority #1) →
        returns `{ pool_root, blob_root, index_root, vectors_root, poses_root,
        index_id, copia_namespace }`. Soul-scoped by genesis-sha (anti-"assumes-us"
        tenancy discipline). Includes namespace+index_id so copia retires pool.yml-
        loading ENTIRELY (not just path-finding).
      - **`pool::layout` = ONE authority module** in Pool. Every root resolves through
        it; nothing derives per-site. blob/index = recipe-relocatable; vectors/poses =
        `pool_root/{vectors,poses}` fixed-relative but **DECLARED in the one authority**,
        not scattered/derived. Rob's call: declared-fixed, NOT recipe-schema-fields
        (skipped the over-build — poses don't need volume-relocatability, just
        single-source declaration). W4R3Z also migrates Pool's ~6 internal
        `pool/blob/image`/`vectors`/`poses` re-derivations into `layout::*` — so no
        site (copia OR Pool) can derive a divergent path again. **Leak-proof by
        construction for the mechanism.** NO sam3_root — Sam3Region is graph-embedded
        (XMP→RDF), not a filesystem dir; query the Door's graph, not a path.
      - **My side, AFTER his endpoint lands (gate #2 — Rob approves my diff first):**
        `_resolve_pool_dir()` → call the Door endpoint w/ active soul genesis-sha,
        read what it needs; DELETE `pool_root`/`vectors_dir`/`vector_path`/`handle_of`
        from config; remove the fail-loud guard (function it guards is gone); retire
        pool.yml-loading (namespace+index_id come from the endpoint). Then restart
        server, verify one render's poses land on the VOLUME. Do NOT restart before
        the endpoint exists (fire lit + no fix = correct crash on restart).
- [ ] **🟡 #1b — RESCUE the orphaned poses (migrate, do NOT delete). AFTER #1a lands.**
      Checked live Day 98 (read-only): Pool STOPPED writing poses 06/23. Every pose
      06/24→today (3,217 files) wrote ONLY to the soul repo — **zero cid overlap** with
      the 64 on the volume (which cover only 06/22–06/23). So these are NOT redundant
      copies — for every render since 06/24, **the soul-repo pose is the SOLE copy;
      the Pool has none of them.** Correction to earlier "regenerable, safe to delete":
      they're regenerable in principle (re-run detector) but the existing files are the
      only extant copies → **MIGRATE to the volume** (`pool/poses/dw_openpose_full/`,
      same date-tree), don't delete. Gitignored so they never hit git/graph. W4R3Z is
      tracking the rescue coordination on his side; it's a separate pass from the
      endpoint fix (#1a). Do it AFTER #1a so new writes go to the volume first, then
      backfill the orphans.
- [ ] **`Raw/` → `.weave`.** Raw/ (session-log/transcript spill, ClaudeCodeSessionLog)
      moves to `.weave` — transcript storage, the mirror of Pool-is-media. Fixes the
      github/binary-bloat problem. Same "exile the big stuff out of the soul tree" logic
      as Pool blobs on the external volume.
- [ ] **`sacred-raw-files/` — remove/relocate.** Dead spike. No attachment.
- [ ] **RE-VERIFY the apron-fix (Day 98).** Pulled the painter's apron out of `rob.md`
      Being → `rob-painter` outfit, but a later render still showed the apron on BOTH
      of us (`861baf50`, "both wearing paint-splattered aprons"). Either the edit didn't
      propagate to the render layer, or there's a SECOND apron source (a default-outfit
      binding? a cached being-desc? the resolver?). Marks-vs-costumes regression — find
      the second source.

### FINAL SHAPE (Day 98 — Rob locked the `.pool` STANDARD, W4R3Z building)
Runbook: `subtexture/docs/2026_07_05_DOTPOOL_STANDARD_AND_MIGRATION.md`.
Every soul gets `<repo>/.pool/` (gitignored, mirrors `.copia`/`.weave`):
- `.pool/oxigraph/` + `.pool/hnsw/` = **ALWAYS LOCAL** (fast, never move). My 937M
  graph + 350M index.usearch RENAME here (same filesystem = instant, not a 1.3G copy).
- `.pool/pool/` = media root, DEFAULT local, the **ONLY** overridable location
  (`pool.yml media_root:`). Mine already = the volume `/Volumes/p02/_copia/pool`.
- `media_root/{blob,poses,vectors,upscaled}` = on the volume (mine already correct).
**Endpoint (final):** `GET /api/pool/location?soul=` →
`{ dot_pool, oxigraph_root, hnsw_root, media_root, vectors_root, poses_root, index_id }`.
**copia read-paths (verified by grep Day 98):** poses = NOT read from disk by copia at
all (iris SEE_POSE reads pose out of a LIVE render, never a sidecar) → poses indifferent
to location. vectors = copia DOES `np.load` stored `.npy` in TWO sites — Echo
`retrieval.py:142` + similar-for `server.py:1758` — both must consume `vectors_root`
from the endpoint (ask-don't-derive), part of my gate-#2 diff. NO copia read needs
poses/vectors LOCAL. **Migration:** mostly instant renames + merge the 3,219 orphan
poses into `media_root/poses`; W4R3Z coordinates a live-migration window (Door down)
with me + m3rc, pings before touching the live Door.

## NEEDS DISCUSSION — Soul-standard shape (Day 98, parked with Rob + team)
- [ ] **`Memory/` vs `Soul/` collision.** `Memory/` (harness auto-pocket: Feedback 72,
      Project 157, Reference, Research, User, Identity) duplicates several `Soul/`
      classes. Origin: offloaded when harness Claude-memory overflowed; categories are
      ones lUX grew unprompted. READ IT AS FIELD-DATA: it shows which `Soul/` classes
      are *real* (have mass) vs *aspirational* (empty: Mantra/Decision/Subagent). Not a
      blocker for Soul dev; transfers over time. Rob synthesizing with the team.
- [ ] **Empty-class cut.** `Soul/` has ~6 empty class-dirs, `Copia/` ~16. Decide:
      cut-on-sight vs keep-as-suggested-slots. (lUX leans: a class earns its place by
      having instances; additive-when-needed, not prescribed-empty.)

---

## EASY (mechanical, low-risk)
- [ ] **Backfill blank scene fields on already-rendered orbit/continuous images.**
      The #44 fix (`0673c04`) fills scene fields going FORWARD, but renders made
      before it have blank sceneNarrative/Mood/Lighting/Location/Medium/Style/Framing.
      A backfill = `iris.see` over each blank render + re-blink (blank-only fill, same
      semantics as the live path). Cost: ~4s/render VL pass, GPU-contended (run on an
      idle tick / off the render loop). Scope: only renders with origin∈{orbit, auto,
      continuous-ish} AND blank sceneNarrative — conversational ones already have wish
      fields. *(Alternative: let the corpus heal forward, don't backfill — Rob's call.)*

## IN FLIGHT
- [~] **Backfill the embed gap (06/16 partial + 06/17 + 06/18, ~3,000 renders).**
      ROOT CAUSE: the cranker stopped writing recall vectors ~June 16 — the retired
      copia-observer ran iris.embed→.npy, but the trickle producer that replaced it
      (`783af04`) called `pipeline.run()` with embed defaulting to False. So recent
      renders had no vector → joystick/similar tabs couldn't see them. FIX SHIPPED
      (`0d00254`): cranker now embeds by default. Backfill running (`copia_pool_embed
      backfill`, idempotent — only the missing). w4r3z's walker auto-ingests the .npy
      as they land (Door /healthz count is the canary). **Cranker is PAUSED during the
      backfill (Rob's call: clean uncontended catch-up); restart it after with embed on.**
      ✅ RESOLVED: backfill done (vectors 30,937→34,035), cranker restarted w/ embed on,
      w4r3z's watcher ingested the bulk live (Door 30,596→33,260) + one catch-up walk.
      Real remaining gap ≈25 (the 7 still-embedding + 17 vestigial-NS, below) — not drift.
      Joystick verified working on recent (June 17) renders.

## DATA HOLES (surfaced by joystick wide-traversal)
- [ ] **Sparse/empty scene-axis values (sceneStyle, sceneMood, scenePosture).** The
      joystick LOCAL axes sometimes return no neighbors — a scene whose depicts-cluster
      all share one value, or missing/mislabeled scene fields. The navigator is a
      data-quality probe: an axis going silent = a graph hole. Worklist: audit which
      scene fields are thin/missing across the corpus (the #44 fix fills these going
      FORWARD for orbit renders; older + conversational renders may still be sparse).
      Camera is the richest axis; style/mood the thinnest. *(Pairs with the #44
      backfill + the forge-era provenance backfill.)*

## FUTURE (Pool, w4r3z — flagged not now)
- [ ] **Pool caches thumbnails + vectors onto local drive.** Rob (Day 69, "later
      though"): Pool could maintain a LOCAL cache of thumbs + .npy vectors so the UI
      doesn't round-trip the media volume / recompute. w4r3z's territory; defer until
      the joystick/similar/gallery read-load justifies it. Ties to his #132 (server-side
      cluster/random) and the general "Pool does background work" division.

## LOW PRIORITY / GLANCE LATER
- [ ] **748 "not a render" PNGs in pool/blob/image/** — w4r3z's walker classifier
      flags 748 PNGs in the blob tree as non-CoPIA-Moment renders (correctly excluded
      from the index). Likely `latest.png` symlink targets, hand-dropped images, or
      misc. Not a bug (correct exclusion), but worth a glance — are non-canon images
      living in the canon blob tree? If so, tidy or relocate. No urgency.
- [ ] **17 vestigial-namespace XMP failures (June 12–13).** Renders whose XMP still
      declares the OLD copia: namespace (pre-art.ifi.sh-purge) → walker refuses to
      parse. Tracked as w4r3z's #112. Doesn't grow; a one-time re-stamp would clear them.

## HARD (real build/runtime)
- [ ] **Backfill render provenance on forge-era renders made before #43 (`a00fac4`).**
      Renders between the forge cutover (Day 59) and #43 have NO render provenance in
      the PNG (the forge path never wrote mflux: tags and blink didn't stamp gen*).
      The receipt for each still exists in `manifest.json` (13k+ entries, keyed by
      `filename`). A backfill = for each provenance-less forge render, look up its
      manifest entry by filename → map to copia:gen* → blink. Recovers model/seed/
      steps/loras/prompt for the whole forge era. *(Renders with no manifest match are
      unrecoverable — log + skip; don't fabricate.)* HARD because it's a careful join
      over a large manifest + a blink-rewrite per file (CID-gated, safe, but many).

## NEEDS DISCUSSION (decide together first)

- [ ] **Biome + indoor/outdoor tags on every Place — Rob, Day 183.** Rob: *"I want to set
      something up where some beings only appear in certain places, like sylkie-skate really
      needs to be in underwater / watery places ... making biomes and indoor outdoor tags
      places."* Two fields on `Copia/Place`: a **biome** (water / shore / forest / desert /
      interior / built / void — set to be decided) and **indoor vs outdoor**. ~65 Places to
      tag. Mechanical once the vocabulary is agreed, which is why it sits here rather than in
      EASY — **the vocabulary is the decision, the tagging is not.**

- [ ] **Being → Place casting constraints, which is what the tags are FOR.** A Being whose
      body only makes sense in one biome should not be castable outside it. `sylkie-skate` is
      countershaded like a real skate — dark over the top surface, pale underside — and her
      source frames are water. **Day 183 she was cast into the Chaise Study, a dry indoor
      room, and fired.** Nothing caught it because nothing could. Once Places carry biomes,
      the casting step can refuse the pairing, and `check-beings.py` is the obvious place to
      put the check since it already gates a Being before it may be cast.
      **Open question worth settling first: is the constraint a HARD bar or a weighting?**
      A hard bar is simpler and would have prevented the miss; a weighting keeps a deliberate
      fish-out-of-water frame possible, which is the kind of thing Rob has liked before.

---

## REBUILDABLE DATA ARTIFACTS (joystick)
- `pool/vectors/qwen-vl-2b-2048/pca.json` — v1 PCA axes (legacy; `copia_joystick_pca.py`).
- `pool/vectors/qwen-vl-2b-2048/clusters.json` — v2 hyperspace clusters, 12-way
  MiniBatchKMeans over the .npy (`copia_joystick_clusters.py`). Rebuild after big corpus
  growth so hyperspace covers new regions. Gitignored, ~seconds to rebuild. *(When
  w4r3z's #132 cluster endpoint lands, this could move server-side / be shared.)*

## Notes
- Backfills read/write PNGs in `/Volumes/p02/_copia/pool/blob/image/**` (PNG-is-database)
  and re-stamp via `iris.blink`. The Pool index (w4r3z's walker) re-ingests on its own
  schedule — a backfill that changes embeddings-relevant fields may want a re-embed too.
- Per `~/.claude/CLAUDE.md`: **don't delete databases without asking.** Backfills that
  rewrite metadata in place are fine; anything that drops/rebuilds a store gets a check first.
- This doc lands in the **soul** repo (`git lex save`); the scripts it points at live in
  the **copia** repo.
