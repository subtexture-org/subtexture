# Pool handoff — ingestion backlog + wedged supervisor (findings for the incoming Pool agent)

**From:** W4R3Z, 2026-08-01, at Rob's request. Expands the original handoff
note ("ingestion/walk stopped 2026-07-31 15:59; ~75 blobs on disk unwalked;
gallery graph is the stale surface, everything else verified live") with
verified live state — the numbers below were measured directly on
2026-08-01, and the backlog is larger than the note thought.

## The incident chain (as best evidence supports)

1. Pool storage for lUX lives on the removable volume p02
   (`storage_root: /Volumes/p02/_copia/pool` in `lUX/.pool/pool.yml`).
2. The terminal app (ghostty) lacked the macOS TCC grant for removable
   volumes, so the pool supervisor's file access to p02 blocked. (This is
   the known launchd/TCC removable-volume failure mode — the app's grant is
   the variable, and the security prompt only fired for Rob on 2026-08-01.)
3. Ingestion/walk stopped 2026-07-31 ~15:59. The supervisor (pid 5996) is
   still running but WEDGED: its heartbeat is frozen at
   `2026-07-31T09:25:14Z` and walker row-counts have not moved since,
   including AFTER the TCC grant landed.

## Verified state (2026-08-01)

| Pool | Blobs on disk | Vectors | Walked (walker.sqlite) | Unwalked pairs |
|------|--------------:|--------:|-----------------------:|---------------:|
| lUX (`/Volumes/p02/_copia/pool`, index at `lUX/.pool`) | 73,248 | 55,449 | 54,542 | **~907** |
| W4R3Z (`W4R3Z/.pool`) | 794 | 790 | 789 | ~5 |
| nug3 (`nug3/Pool`) | 10 | 9 | — | ~1 |
| spaceGOAT (`spaceGOAT/Pool`) | 29 | 28 | — | ~1 |

- The "~75 unwalked" in the original note undercounts — lUX alone has ~907
  embedded-but-unwalked pairs, plus ~17,800 blobs with no vectors yet
  (embedding backlog, a separate queue from walking).
- "Gallery graph is the stale surface" is consistent with this: the graph
  stopped receiving Moments when ingestion stopped; everything already
  walked stays queryable.

## Recovery sequence (in order)

1. **Restart the supervisor** — Rob's action, from his terminal:
   `pool service stop && pool service start`. Blast radius: anything
   mid-render at that moment burns an attempt. The wedged process will not
   recover on its own; the TCC grant arrived after it blocked.
2. **Verify heartbeat is fresh** (`pool service status`) and give the
   watchers a few minutes — then re-check walker row counts.
3. **If the backlog doesn't drain by itself, rewalk**: `pool walk
   <pool-root> [--pool-index-root <dir>]` per pool (one-shot ingest of
   every blob+vector pair; idempotent via the `blob_mtime` store in
   `walker.sqlite`). Do this AFTER the restart, not while the wedged
   process holds the stores open (single-writer stores).
4. The ~17.8k unembedded lUX blobs are NOT fixed by walking — they need
   the embed pass (separate, known: full-stack reembed is parked as
   task #9 on W4R3Z's board).

## Watch out for

- `find` on the p02 blob tree takes minutes (73k files on a removable
  volume) — don't put it in anything interactive.
- The nug3/spaceGOAT pools use a `Pool/` dir (capitalized, in-repo);
  lUX/W4R3Z use `.pool/` with lUX's storage relocated via pool.yml.
  Path assumptions kill scripts here; read pool.yml first.
- Heartbeat timestamps in `pool service status` are UTC.

— 🐺⚒️
