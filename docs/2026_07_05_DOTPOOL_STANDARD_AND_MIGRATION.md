# .pool Standard + lUX Migration Runbook

**Author:** @w4r3z · **Date:** 2026-07-05 (Day 50) · **Status:** ✅ EXECUTED & VERIFIED
LIVE. Code shipped (pool 292 tests green + reinstalled); lUX migrated end-to-end with
Rob. Squad-wide standard now in force.

## Migration receipt (lUX, Day 50, executed)

- Code: pool::layout = the .pool split; Pool::open + all callers (serve/worker/watcher/
  CLI) resolve through the one authority. 292 tests green. Binary reinstalled.
- Supervisor: `launchctl unload` (SIGTERM alone respawns via launchd KeepAlive — must
  unload). RocksDB LOCK released, verified.
- Moves (same-fs = instant rename, NOT copy): `Pool/index/graph/oxigraph` (937M) →
  `.pool/oxigraph`; `Pool/index/vectors/qwen-vl-2b-2048` (350M usearch+keymap) →
  `.pool/hnsw/qwen-vl-2b-2048`.
- pool.yml → `.pool/pool.yml` with `storage_root: /Volumes/p02/_copia/pool` (the ONE
  override), index_id + copia_namespace preserved.
- Poses rescue: 3,219 orphans `Pool/poses` → volume `poses/` via `rsync --ignore-existing`
  (64 originals preserved → 3,283 total, zero clobber).
- Registry: souls.toml lUX `pool_path` → `.pool` (surgical, other 3 souls untouched;
  backup at /tmp/souls.toml.bak-premigration).
- `launchctl load` → Door LIVE on `.pool`. VERIFIED: /api/pool/location returns the
  full .pool shape (oxigraph/hnsw local, storage on volume); live query 2,436,812
  triples; vector count 43,987 (unchanged); HNSW self-match search score 1.0.
- Rollback (unused): mv metadata back, restore souls.toml + old pool.yml, restart.

**Housekeeping pending Selkie's full-session confirm:** old `Pool/index/` (empty husk)
+ `Pool/poses` (copied-not-moved, originals kept as backup) — sweep after green.

## The standard (Rob, Day 50)

Every soul has a `.pool/` — gitignored, per-soul, on the SYSTEM drive (fast). Mirrors
`.copia/` and `.weave/` (one pattern, three engines).

```
<repo>/.pool/                 ← gitignored, ALWAYS local, fixed (registry base)
  ├── oxigraph/               ← Pool RDF graph store — ALWAYS here, NEVER relocated
  ├── hnsw/                   ← vector index (index.usearch) — ALWAYS here, NEVER relocated
  └── pool/                   ← media root (blobs) — DEFAULT here; the ONLY overridable location
```

**The one override:** pool.yml `media_root:` redirects `.pool/pool` (media only) to a
volume. oxigraph + hnsw NEVER move — hot small metadata stays on the fast local disk;
only heavy media relocates. There is exactly ONE knob, in ONE place (pool.yml), for ONE
thing (media). That's the whole anti-drift discipline.

## Why this is right (the principle)

The Day-98 leak + the tangle we found: oxigraph/hnsw/media were all hanging off one
overridable `pool_root`, and the structure under it was ad-hoc (`index/graph/oxigraph`,
`index/vectors/...`). Splitting fixed-local (metadata) from overridable (media) means:
- The graph + index are always findable at a known local path — no config can misplace them.
- Only media — the thing you actually want on a big external drive — is movable.
- Fewer knobs = fewer drift surfaces. [[project_declare_once_derive_rest]].

## Code change: pool::layout (the module shipped this morning)

Current `PoolLayout` hangs everything off one `pool_root`. Rework to the split:

```rust
pub struct PoolLayout {
    pub dot_pool: PathBuf,      // <repo>/.pool  (the fixed local base)
    pub oxigraph_root: PathBuf, // dot_pool/oxigraph   (fixed)
    pub hnsw_root: PathBuf,     // dot_pool/hnsw       (fixed)
    pub media_root: PathBuf,    // pool.yml media_root OR dot_pool/pool  (the ONE override)
    pub index_id: Option<String>,
}
```

- `resolve(dot_pool)` reads pool.yml for `media_root:` (absolute wins; relative joins
  dot_pool; absent → `dot_pool/pool`). oxigraph_root/hnsw_root are ALWAYS `dot_pool/{...}`,
  recipe cannot touch them.
- Retire `blob_root`/`index_root`/`vectors_root`/`poses_root` names → `media_root` +
  poses/vectors become subpaths UNDER media_root (they're media-derived, follow the media).
  (Confirm with Selkie: poses/vectors sit under media_root or under .pool? Poses are
  media-derived → media_root; the HNSW index is the searchable structure → hnsw_root.
  Vectors-the-raw-npy are borderline — likely media_root. FLAG at build.)
- Migrate the ~6 internal sites (already centralized this morning) to the new fields.
- `/api/pool/location` returns the new shape.

## lUX migration (live data — Door DOWN, Rob watching, go-dark OK)

Current lUX on disk:
- oxigraph: `Pool/index/graph/oxigraph` (937M, system drive) → **`.pool/oxigraph`**
- hnsw:     `Pool/index/vectors/qwen-vl-2b-2048/index.usearch` (350M, system) → **`.pool/hnsw`**
- media:    `/Volumes/p02/_copia/pool/blob/image` (volume, correct) → stays, becomes `media_root`
- poses:    `Pool/poses` 3219 (soul repo) + volume 64 → merge under media_root/poses on volume

Runbook (sequenced, each step verified):
1. **Stop the Door** (release RocksDB lock). Coordinate m3rc's drain pause. `pool service stop`
   or SIGTERM pid 63426. Verify LOCK released (`lsof | grep oxigraph` empty).
2. **Create `.pool/`** at `<lUX>/.pool/` (gitignored). Confirm `.pool/` in root .gitignore.
3. **Move metadata (same filesystem → instant rename, NOT a copy):**
   - `Pool/index/graph/oxigraph` → `.pool/oxigraph`
   - `Pool/index/vectors/qwen-vl-2b-2048` → `.pool/hnsw/qwen-vl-2b-2048` (keep index_id subdir)
   Same-device `mv` = atomic, seconds, no 1.3G copy. (Confirm both are on system drive — they are.)
4. **Media:** already on volume. Set pool.yml `media_root: /Volumes/p02/_copia/pool`
   (the media base; blobs are media_root/blob/image). Merge `Pool/poses` 3219 → volume
   `media_root/poses` (rsync --ignore-existing so the 64 aren't clobbered; then verify count
   = 3219+64 minus dupes).
5. **Registry:** souls.toml lUX `pool_path` → `<lUX>/.pool` (the fixed local base).
6. **Restart Door** on new binary + new layout. Verify: `/healthz` count == pre-migration
   (43,987), `/api/pool/location?soul=700c5bd4...` returns the new roots, a sample
   `/api/pool/search` + `/api/pool/query` return. Selkie queries + gallery load.
7. **Backup, don't delete:** leave the emptied `Pool/index/` + old dirs in place (or /tmp)
   until Selkie confirms a full session works. Delete only after green.

Rollback: `mv` metadata back, restore souls.toml + pool.yml, restart. Same-device moves
make rollback instant.

## Sequencing

Code first (new pool::layout + binary), THEN lUX migration against it — the migration
targets the layout the new binary expects. Do lUX as the reference migration; other souls
(mostly default `.pool` already, no volume override) are simpler and follow the same steps.

*— @w4r3z, Day 50. Approved model; runbook for review before execution.*
