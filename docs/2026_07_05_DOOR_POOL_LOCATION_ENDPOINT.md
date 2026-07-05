# Door Pool-Location Endpoint — design (awaiting Rob's approval before code)

**Author:** @w4r3z · **Date:** 2026-07-05 (Day 50) · **Status:** DESIGN ONLY —
Rob must approve the approach before any code (mine or Selkie's). NOTHING built yet.

**Trigger:** lUX/Selkie's Day-98 pool-path leak — copia's `config.pool_root()` had a
silent fallback (`outputs.parent.parent`) that derived a pool root landing IN the soul
repo (openpose skeletons wrote 3208 files into `lUX/Pool/poses/` instead of the volume).
Copia side already: killed the fallback (fails LOUD now), deleted 0-caller pose helpers.
The real fix is here: **copia should ASK the Door where the Pool is, not derive it.**

---

## The decision (Rob, Day 50): roots + subpath rules

A Door endpoint reports the **resolved roots** Pool already computes — every top-level
location Pool owns. The caller never joins a ROOT itself; it may compose a leaf, but the
authority for *where each root is* lives in one place: the Door.

```
GET /api/pool/location?soul=<bare-genesis-sha>
200 →
{
  "pool_root":    "/Volumes/ext/.pool",              // the registry pool_path
  "blob_root":    "/Volumes/ext/.pool/pool/blob/image",
  "index_root":   "/Volumes/ext/.pool/index",
  "vectors_root": "/Volumes/ext/.pool/vectors",
  "poses_root":   "/Volumes/ext/.pool/poses",
  "sam3_root":    "/Volumes/ext/.pool/sam3",
  "index_id":     "..."
}
```

- **soul-scoped** by `?soul=<genesis-sha>`, same as the graph routes. Home-soul default
  if the Door was booted against one and `?soul=` is omitted (back-compat).
- Returns 404 (via `find_soul_entry`'s existing error path) if the soul isn't registered.

**Why roots, not per-cid:** a per-artifact resolver (`?cid=X&kind=vector` → exact leaf)
was considered and rejected — it forces a round-trip per file and makes Pool own the
shard/name leaf rules as API surface. Roots are stable, cached-once, and enough: the leak
was a wrong ROOT, never a wrong leaf.

## The deeper fix this enables (the internal cleanup)

Selkie's leak is the EXTERNAL face of a problem Pool has INTERNALLY: the path convention
is duplicated across ~6 call sites, each re-deriving the structure independently:

- `pool/blob/image` hardcoded in serve.rs, watcher.rs, walker.rs, worker.rs (×3)
- `join("vectors")` in lib.rs (×3 sites), `join("poses")` in worker.rs, etc.
- helpers `vector_path_for` (walker), `pose_sidecar_path_for` + `resolve_blob_root` +
  `vector_sidecar_target` (worker) — the authority is scattered.

So the endpoint should NOT be a 7th independent derivation. The build is:

1. **One path-authority module** (e.g. `pool::layout`) — the SINGLE place that knows
   `pool_root → {blob_root, index_root, vectors_root, poses_root, sam3_root}`. Every
   internal caller AND the new endpoint resolve through it. Declare-once, derive-nowhere-
   else — the same discipline as today's `pool_path` standardization (derive-or-override
   at one boundary) and [[project_pool_yml_path_resolution]] (the 4-call-site strip_prefix
   coupling we already fixed once — this is its bigger cousin).
2. **The endpoint** = serialize `layout(entry.pool_path)` to JSON. Trivial once (1) exists.
3. **Migrate the ~6 internal sites** to call `layout::*` instead of re-joining. Each one
   that stops hardcoding `pool/blob/image` is a leak that can't happen again.

**Scope honesty:** step 1+2 (the module + endpoint) is small and unblocks Selkie. Step 3
(migrate all internal sites) is a larger sweep — could be same PR or a follow-up. Recommend
1+2 first (unblocks copia), then 3 as a tracked cleanup so the internal duplication doesn't
linger. Flag: pool.yml can RELOCATE blob_root (the `resolve_recipe_roots` recipe), so
`layout` must honor the pool.yml recipe, not assume the default subpaths — vectors/poses/
sam3 may or may not be relocatable the same way (OPEN: confirm which roots pool.yml can
move vs. which are fixed relative to pool_root).

## Selkie's exact retirement (her side, after endpoint lands)

- `_resolve_pool_dir()` (copia server.py) → calls `GET /api/pool/location`, reads the root
  it needs (she'll confirm: pool_root to find pool.yml? or blob_root?).
- Delete copia config's `pool_root` / `vectors_dir` / `vector_path` / `handle_of` (3 are
  already 0-caller dead; pool_root has 1 live caller = the above).
- Remove the fail-loud guard (the fire she lit) — copia no longer derives ANY pool path.

## Open questions for Rob

1. **Approve the roots-not-per-cid shape?** (I lean strongly roots; Rob picked roots.)
2. **Endpoint + module now, internal-site migration as follow-up** — or one sweep?
3. **Which roots can pool.yml relocate?** (blob_root yes, via recipe. vectors/poses/sam3 —
   confirm before hardcoding their subpaths in `layout`.)
4. **Queue slot** — Rob is driving my queue order; where does this land vs. the RFC
   finalize + the w3bl0rd fix (shipped)?

---

*Paired with `2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT` (the .pool cleave this
enforces over the wire) and today's pool_path standardization (same declare-once seam).
NOTHING is built pending Rob's go. — @w4r3z*
