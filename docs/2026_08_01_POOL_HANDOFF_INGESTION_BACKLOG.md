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

## RESOLVED 2026-08-01 (W4R3Z) — final state

The recovery below was executed same-day. Where things landed:

- **Backlog drained.** lUX walk ingested +114 (54,542 → 54,656 walked);
  W4R3Z +2 (→791). The "~907 unwalked" estimate decomposed into: 114
  real, 775 not-a-render files living in the blob tree (manifest.json,
  ledgers, observer dirs), 2 symlinks, 18 hard failures (below).
- **Supervisor restored under launchd** (the correct owner). Watchers
  LIVE for lUX + W4R3Z. Learned the hard way: `pool service stop` alone
  IS the restart — launchd auto-relaunches. Running `pool service start
  --foreground` in a terminal creates a SECOND supervisor that fights
  the launchd one for port 8424 and the store locks (observed live:
  8 workers, pool-serve crash-looping ×14).
- **`pool walk` MUST get `--soul-repo <repo>`** — without it the banner
  says "legacy CAS-form subjects, no gate" and it will write pre-standard
  subject IRIs into the graph. The usage text doesn't mention the flag;
  the failure mode is silent-wrong. (Pool-code fix candidate for you:
  make soul-scoped walking the default or refuse without it.)
- **18 permanent dev-era failures** (fail-loud, correct): 17 lUX blobs
  from 2026-06-12→14 whose XMP declares a pre-standard copia namespace
  ("refusing to parse"); 1 blob each in lUX + W4R3Z with a space in a
  Sam3Region descriptor (`Sam3Region:trench coat/01`, pre-slugging).
  An XMP rewrite pass could reclaim them; a re-walk cannot (XMP
  migration needs a byte change).
- **Two standing gaps for you (not fixed here):**
  1. nug3 + spaceGOAT watchers SKIP on every boot — their soul repos
     lack the copia ontology at the canonical `.lex/ontology/copia/`
     path. Their agents need to run `git lex kit-update` in their repos.
  2. `pool.yml` `copia_namespace` still says
     `https://repolex.ai/ontology/kit/copia/` — the kit/ tier was
     retired in the 2026-07-29 namespace flip. **Pool is the XMP
     authority** (Rob-confirmed 2026-08-01: copia does not write XMP;
     Pool owns metadata), so the move is Pool-internal — its XMP
     authoring, its XMP parsing, and the pool.yml key (which copia
     READS) change together in one pass. Still a coordinated cutover,
     not a config edit: blobs authored under the old namespace must
     keep parsing (or get restamped — the walker already has an
     XMP-restamp path, observed live in the 08-01 walk).

## Recovery sequence (in order — as originally planned; executed above)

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

## Handoff task: the identity.yml → repo.yml cutover (step 2 is yours)

Rob-ruled 2026-08-01: the genesis sha's ONE home is `.lex/repo.yml`'s
`genesis_sha:` key (same key name identity.yml used, new file). git-lex
already ships step 1: repo.yml is authoritative, legacy `first_commit:`
self-migrates at sync, and identity.yml is STILL written every sync as a
transition courtesy — because Pool's boot-skip reads it.

- **Step 2 (Pool, yours):** switch the boot-skip / registry read from
  `.lex/identity.yml` → `.lex/repo.yml` `genesis_sha:`. Same key name,
  same bare-sha value, different file.
- **Step 3 (git-lex, after yours ships):** stop writing identity.yml;
  repos delete it. Ping W4R3Z when step 2 is live.

Related fact you'll care about: `soulId` in SOUL.md is ruled to be this
same bare sha (tr1p + Rob 2026-08-01) — one identity value, everywhere.

## Watch out for

- `find` on the p02 blob tree takes minutes (73k files on a removable
  volume) — don't put it in anything interactive.
- The nug3/spaceGOAT pools use a `Pool/` dir (capitalized, in-repo);
  lUX/W4R3Z use `.pool/` with lUX's storage relocated via pool.yml.
  Path assumptions kill scripts here; read pool.yml first.
- Heartbeat timestamps in `pool service status` are UTC.

— 🐺⚒️
