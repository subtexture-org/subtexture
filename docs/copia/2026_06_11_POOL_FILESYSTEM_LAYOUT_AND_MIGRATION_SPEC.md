# CoPIA ⇄ Pool: Filesystem Layout & Migration Spec

**Date:** 2026-06-11 (Day 49)
**Authors:** Rob (1UX) + lUX
**Supersedes the bundle-handoff model** (`pool_handoff_bundle.py` was a rehearsal, not the real flow)

---

## STATUS BANNER (read first)

- ✅ **LOCKED — Filesystem LAYOUT (§1, §0, RULES 1–4).** Pool-root = `_copia/pool/`,
  `blob/<media-type>/` tree, `vectors/<index-id>/` mirror tree, sidecar `.npy`,
  pool-root-relative handles. Rob confirmed 2026-06-11. **Build the watcher against
  this; it will not move.**
- ⏸️ **DEFERRED to next session — XMP FIELD ENCODING (the repeated-value problem).**
  Day-49 finding: `copia_meta.py` writes single-value scalars only ("No rdf:Bag, no
  nesting"), so multi-being is faked with role-slots (`copia:Familiar` + `copia:Human`)
  and multi-lora is a `+`-delimited string in `<mflux:loras>`. This is a BESPOKE
  encoding W4R3Z would have to custom-parse → unsustainable. The fix: ontology-driven
  `rdf:Bag`/`rdf:Seq` + `<rdf:li>` (the XMP standard the file already uses for
  `dc:description`), cardinality decided by the `git-lex-kit-copia` ontology. **This
  rides the SAME migration EXIF-rewrite pass** (don't rewrite 15k files twice). The
  exact field/cardinality table + being-model decision (unified `copia:depicts` Bag
  vs role-split repeatable) is the FIRST task of the next session. Until then, treat
  every multi-valuable field's on-disk shape as PROVISIONAL — do not build a reader
  against the current string-jammed encoding.

The LAYOUT is independent of the ENCODING (folder shape doesn't depend on how fields
serialize inside the PNG), so the layout locks now while the encoding settles next.

---

## 0. The core idea (why this is simple)

**The PNG on disk is the source of truth. The Pool is an *index over files that
already exist* — not a store things get loaded into.** Nothing is transmitted,
imported, copied, or renamed *into* the Pool. CoPIA writes files; the Pool reads
files. **The filesystem is the interface.**

This splits cleanly along read/write:

- **Write side (indexing): CoPIA knows NOTHING about the Pool.** It writes a
  stamped PNG (and a sidecar vector) to disk. The Pool watches the filesystem and
  indexes what appears. Zero coupling, zero signal in v0.
- **Read side (retrieval): CoPIA depends on the Pool heavily.** Frequent queries —
  statistical inference ("what images work"), LoRA recommendations, visualization,
  and eventually a SPARQL-driven gallery. The Pool is load-bearing read infra.

The dependency is one-directional and clean: **CoPIA → Pool on reads, nothing on
writes.** The high-frequency must-never-block path (render→disk) has no dependency;
the path where a dependency is fine (a query can retry) is where the richness lives.

---

## RULES (these are invariants, not preferences)

### Rule 1 — All file references are POOL-ROOT-RELATIVE. Never machine-absolute.
A file handle is `blob/image/2026/06/11/<ts>-<cid8>.png` — **never**
`/Volumes/p02/_copia/pool/blob/image/...`. Pool-root (`/Volumes/p02/_copia/pool/`
today) is the ONE machine-specific value; it lives in `copia.config.json` and
NOWHERE else. Every reference everywhere — EXIF self-refs, sidecar paths, ledger,
picks/notes, `depictedBy`, W4R3Z's graph, the gallery — is a relative handle
resolved against pool-root at access time. This makes the entire pool a
**relocatable unit** (different drive / machine / backup / W4R3Z's cwd all just
work), exactly like a git repo is portable because everything inside is repo-root-
relative. **Pool-root = `_copia/pool/`** (handles carry the `blob/image/` or
`vectors/<id>/` segment), so blobs and vectors share one relative-handle namespace.

### Rule 2 — The mirror property.
A vector's path is *derivable* from its blob's path: swap `blob/image/` →
`vectors/<index-id>/` and the extension `.png` → `.npy`. No lookup table, no
manifest. Given any blob you compute its vector path and vice versa. The structure
encodes the relationship so nothing must be kept in sync.

### Rule 3 — One file = one thing.
One `.npy` per image (NOT a packed array). A re-embed or delete touches exactly one
file → surfaces as exactly one watcher event. W4R3Z may pack vectors into any fast
structure on HIS side (his read-optimization); OUR storage stays one-file-per-thing,
debuggable and watcher-friendly.

### Rule 4 — Type lives in the path + metadata, never faked by a directory name.
`blob/image/` (not `blob/png/`) so the tree survives new media (video clips, audio
— C.O.R.A. voice, text-to-motion). Concrete type = file extension + EXIF.

---

## 1. Folder layout (the contract)

```
_copia/pool/                                   ← POOL ROOT (the one configured abs path)
├── blob/
│   ├── image/2026/06/11/<ts>-<cid8>.png        ← all images (replaces _copia/outputs/)
│   ├── video/...                               ← future (motion clips)
│   └── audio/...                               ← future (voice)
├── vectors/
│   └── qwen-vl-2b-2048/2026/06/11/<ts>-<cid8>.npy   ← sidecar, mirrors blob/image path
│       (one mirror-tree per <index-id> = model+modality; multi-model/-modal
│        scales by adding sibling index dirs, no restructure)
└── latest.png                                  ← symlink → newest blob/image/... (kept)
```

- **Filename = `<ts>-<cid8>.png`**: `YYYYMMDD-HHMMSS-` + first 8 hex of the Cid
  (`sha256` of decoded pixels). Cid is the stable join key; it's deterministic from
  pixels and already stamped in every PNG's EXIF (verified 100%, see §3).
- **Vectors are sidecar `.npy`, NOT in EXIF.** EXIF holds *facts*; the vectors tree
  holds *vectors* (big, numeric, model-versioned). Keeps facts/vectors separable and
  multi-model clean. (Decided 2026-06-11.)

#### TIME-ZONE CONTRACT (decided 2026-06-12, Day 50 — Rob + lUX)
Two timestamps exist per render and they are in **different zones, by design** —
no `gmtTimestamp`/`localTimestamp` fields are added (they would be redundant
derived data that must be kept in sync). The relationship:

- **Filename `<ts>` prefix = GMT/UTC** of render-start. (UTC sorts correctly,
  never collides on DST, never goes backwards — the right zone for a filename.)
- **`copia:renderTimestamp` = LOCAL civil time WITH the UTC offset** attached,
  e.g. `2026-06-12T10:08:15-07:00`. The offset *is* the zone — so this field is
  **lossless**: GMT = `renderTimestamp.astimezone(utc)`. Nothing is missing.
- They describe the same render to **within ~a minute** (filename stamped at
  render-start, `renderTimestamp` a beat later at blink — same render, not the
  same captured instant). Don't assume byte-identical seconds.
- `copia:earthDay` = the **local** civil date (`2026-06-12`), matching
  `renderTimestamp`'s local day, NOT the GMT day. (A late-evening Pacific render
  is "today" locally even when it's already tomorrow in UTC.)

Consumer rule: want GMT → normalize `renderTimestamp` to UTC; want local → read
it as-is. The offset-bearing ISO field is the canonical, self-describing form.

---

## 2. The render-time flow (CoPIA side — what we write)

Per render, CoPIA's whole job is:
1. render → PNG to `blob/image/YYYY/MM/DD/<ts>-<cid8>.png`
2. SceneSeen (Qwen-VL describe) → stamp into EXIF
3. stamp facts/origin/cid into EXIF
4. embed (iris.embed, 2048d) → write `vectors/qwen-vl-2b-2048/<mirror>.npy`
5. **done.** No signal to the Pool (v0). The Pool's filesystem watcher sees the new
   files and indexes them.

### v0 = filesystem-only. No signal.
W4R3Z points a watcher (`notify` crate / fswatch / inotify) at `_copia/pool/`,
reads EXIF + sidecar vector on each create/modify event, updates graph + embedding
index. "New" and "changed" (a re-pick re-stamps EXIF → mtime change) are both
watcher events for free. **Loading the existing 15k = pointing the watcher at the
folder and letting it walk what's there.** No bulk transfer.

### The escape hatch (NOT v0 — build only if the watcher chokes)
The one fragile case: a *declared batch* like "add 400 images to a collection"
re-stamps 400 PNGs at once → 400-event burst (thundering herd; watchers can also
coalesce/drop under burst). If/when that hurts: CoPIA writes ONE line to a shared
queue (`{op: collection-add, collection: <id>, manifest: [...handles]}`) and the
Pool reads the queue for that batch. **Filesystem for the common case; queue only
for declared bulk ops.** Don't build it until real pain justifies it.

---

## 3. Migration (existing corpus → this layout)

### Sizing (measured 2026-06-11)
- Total PNGs: **16,849**. Cid in EXIF: **100%**. SceneSeen: **99.8%** (35 holes, all
  today's late renders — fill in the same pass).
- Already cid-named (`<ts>-<cid8>.png`): **1,861 (11%)** — only need the parent move.
- OLD slug-named: **14,988 (89%)** — need full rename + referrer-rewrite. Two
  flavors: very-old `2026-06-01_023905_16mm_film...` (underscores) and middle-era
  `20260603-130840-a-small-mossy...` (dash+slug). Both lack the cid8 suffix.

### The key cost-collapse: NO pixel rehash needed.
Cid is deterministic from pixels AND already stamped in EXIF on 100% of files. So
the new name is **readable from each file's own EXIF** — `read(png)['Cid']` → 8-char
prefix → the new name. The migration's scary axis (re-hashing 15k images) is GONE.
Rename = I/O-cheap. (Safety check first — see Pre-flight C.)

### Migration steps (order: design-doc → review → execute)
1. **Pre-flight checks** (read-only, no mutation):
   - A. ✅ Every old file has Cid + Prompt + SceneSeen in EXIF (verified — renaming
     away the slug destroys nothing; prompt is safe in EXIF).
   - B. **Collision check**: build the full old→new map; assert no two files map to
     the same `<ts>-<cid8>` (a collision = byte-identical pixels = a true duplicate;
     surface these — useful to know, dedup candidate).
   - C. **Trust-the-EXIF check**: on a sample, recompute Cid from pixels and assert
     `stored == recomputed` (proves nothing re-saved a PNG after its Cid was
     stamped, i.e. EXIF isn't stale). If it holds, trust EXIF wholesale; else rehash.
2. **Build + SAVE the old→new map** to a file BEFORE moving anything (reversibility).
3. **Enumerate every referrer** that points at a filename, to rewrite in lockstep:
   - soul canon `depictedBy` (`Copia/**/*.md` — `itemDepictedBy`/`placeDepictedBy`)
   - `nocturne-ledger.json`
   - picks/notes written via `copia-review` (keyed by path)
   - `latest.png` symlink
   - any EXIF self-reference fields
4. **Execute as one pass**: rename file → rewrite all its referrers → to a
   **pool-root-RELATIVE cid handle** (Rule 1 — do the rename AND the relativization
   together; never absolute→absolute then later absolute→relative).
5. **Verify**: count before/after match; zero orphaned references; spot-check a
   sample resolves. Keep the reverse-map for undo.

### Sequencing (Rob's plan + lUX's one swap)
1. ✅ Confirm SceneSeen backfill (done: 99.8%, 35 today-holes to fill).
2. Lock folder layout (THIS doc).
3. Tell W4R3Z the real structure (THIS doc IS the message).
4. Make copia conform: `OUT_DIR` → `_copia/pool/blob/image`; embed step writes
   `vectors/<id>/<mirror>.npy`; emit pool-root-relative handles everywhere.
5'. ✅ **[SWAPPED — DONE Day 51]** Per-render embedding wired + VERIFIED. The write
    path is `scripts/copia_pool_embed.py` (`embed_one` → `.npy` at the mirror path,
    via the proven `iris.embed` fused image+text (2048,) vector). The mirror property
    lives once in `copia.config` (`pool_root`/`vectors_dir`/`vector_path`/`handle_of`).
    LIVE HOOK: `copia-sceneseen.see_and_stamp` embeds the FUSED vector right after it
    stamps the caption (the first moment both halves exist — SceneSeen runs ~10s post-
    render; reuses the same resident Iris, one model load). Verified: `.npy` lands at
    the mirror path on flat + dated-tree blobs, fused (captioned) + pixels-only
    fallback, cosine(stored,re-embed)=1.0000, discriminates (self 1.00 vs cross 0.55),
    stored EXACTLY unit-norm (re-normalized on write → `cosine==dot` is a hard
    guarantee), idempotent/resumable (skip-if-exists). The corpus `migration-day50`
    move (the BIG MOVE) is already done, so this is the per-render path proven on it.
6'. **[SWAPPED — READY, not yet run]** THE BACKFILL: `copia_pool_embed.py backfill`
    embeds the ~15k migrated blobs (idempotent/resumable: skips any blob whose `.npy`
    exists, so a kill/restart resumes free). *(Why swap: prove the vector-write path
    before committing it to 15k — now proven.)*
    → The ONE heavy step: ~15k embeds × ~1.2s = **~5 hrs resident GPU**, contends with
      the live observer → run deliberately (overnight, observer DOWN). Rob's go.
7. Hand off: W4R3Z points his watcher at `_copia/pool/`, reads EXIF + sidecar
   vectors, builds graph + index → then querying, stats, the UI.

---

## 4. Open questions for Rob / W4R3Z
- **Index-id naming**: `qwen-vl-2b-2048` = `<model>-<dim>`. Good enough, or encode
  modality explicitly (`qwen-vl-2b-2048-image`)? Matters once a 2nd modality exists.
- **Vector file format**: raw `.npy` (numpy) assumed. W4R3Z prefers a different
  on-disk float format for his index? (He can transcode on his side; ours stays
  `.npy` per Rule 3.)
- **Collision handling**: if byte-identical dupes exist, keep both files (distinct
  timestamps, same cid8) or dedup to one? Affects whether `<ts>-` prefix is load-
  bearing for uniqueness (it is — two dupes share cid8 but differ by ts).
- **`copia.config.json` key** for pool-root: name it `pool.root`? And does W4R3Z
  read the same config for his watcher's root, or is it passed to him?
