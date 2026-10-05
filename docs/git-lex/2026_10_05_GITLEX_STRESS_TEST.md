# git-lex stress test — plan and results

2026-10-05, W4R3Z. git-lex issue #51. Run against git-lex main from `b3b203a` up to `5576a1a`, on scratch
repositories under `/Volumes/f00/scratch/stress`, never on live souls. Every scratch soul had its own first
commit, so gitlexd could never mistake one for a real soul.

## Short version

- **Six cases run.** Two passed as they were: the fetch case, and queries during syncs. The other four found real bugs.
- **Six bugs fixed on main**, each with a test that fails without its fix:
  - soul-list lost rows when written concurrently;
  - nuke committed the derived store into history;
  - init overwrote an existing SOUL.md;
  - gitlexd answered 404 to concurrent first requests for a new soul;
  - the walk cache was quadratic on bulk adds;
  - save and sync threw away each other's walk cache.
- **Four findings need a decision** and are filed as issues: concurrent saves in one working tree, where identity is read from, the fresh-soul first commit (#64), and stale soul-list rows.
- **Scale.** Measured up to 65,000 notes, 5 times lUX. 20 times was not run (cost below). At 5 times lUX, saving one note now costs about 45 s, plus about 31 s of background sync. Queries never waited (1,381 queries during three saves and syncs, none failed, slowest 63 ms).

## The cases

| # | Case | What should happen | What happened | Now |
|---|---|---|---|---|
| 1 | Five agents run `git lex save` in one working tree at once | Each save lands as its author's commit, or fails clearly with nothing committed | One save won and committed **all five notes** under its own name; the four others failed with git's raw `index.lock` message although their notes were already committed | Issue filed (needs a decision) |
| 2 | Queries while a sync runs | Queries keep answering | 1,381 queries during three one-note saves and syncs of a 65,000-note soul: median 24 ms, slowest 63 ms, none failed; the store swap took 10–40 ms | Passes (since `a695d3a`) |
| 3 | One gitlexd, many repos, added and removed while it runs | Every registered soul is held and synced; removed ones dropped; new ones joined | 30 souls created in batches of ten: **7 lost their row** in `~/.lex/repos.json` and were never held. 30 simultaneous first queries: 2 answered 404. Removals and additions otherwise right; 57 souls in 195 MB | Fixed: `f4924fd`, `9479fb3`; stale rows filed |
| 4 | A repository many times lUX's size | Saves and syncs stay usable | Grown to 65,000 notes (5x lUX) with real `git lex save`. One-note save 79 s + 66 s sync before the fixes, 45 s + 31 s after | Two fixes (`6e197bb`, `5576a1a`); remaining costs listed below |
| 5 | `git fetch` brings commits from another machine | A fetched commit is not "synced" until it is on main; after the fast-forward its facts appear | Exactly that: absent from the commits graph after fetch; walked and present after `git merge --ff-only` | Passes (since `183c0ce`) |
| 6 | Nuke and re-init while gitlexd watches | gitlexd drops the soul, nothing recreates `.lex/`; re-init brings it back | gitlexd dropped it and nothing recreated `.lex/`. But the pre-nuke snapshot **committed `.lex/_ignore/` (the store) into history**, and re-init **replaced SOUL.md with the blank template** | Fixed: `8338862`, `77ca8c0` |

## Bugs fixed

1. **Soul list loses rows under concurrency** (`f4924fd`). `~/.lex/repos.json` was read, changed and renamed back with no lock and one shared temporary file name. The read-modify-write now holds an exclusive lock on `repos.json.lock`. Test: 32 threads register 32 repositories at once. All rows survive; without the lock, 8 of 32 did.
2. **Nuke committed the store** (`8338862`). Nuke cleaned `.gitignore` *before* its `git add -A` snapshot, so the snapshot committed `.lex/_ignore/`, about 1.5 GB on lUX, and nuke then pushed it. The snapshot now runs first. Test: the real binary nukes a scratch repo, the uncommitted draft reaches history, and the store does not.
3. **Init replaced SOUL.md** (`77ca8c0`). Init copies every kit content file over the repo, and the soul kit's content includes the SOUL.md template. An existing root SOUL.md is now kept. Test: an existing SOUL.md survives while the kit's other files install, and a new repo gets the template.
4. **404 for concurrent first requests** (`9479fb3`). Several requests for a just-registered soul each re-read the registry. Only the first took the soul in, and the others answered 404, logging the soul as "a clone of itself". A miss now looks again after any re-read. Live: 30 simultaneous first requests for 10 new souls, all 200.
5. **Quadratic cache check on bulk adds** (`6e197bb`). Checking cached documents for the names of added files was one substring search per name per document. It's now one Aho-Corasick pass per document (aho-corasick was already in the build).
6. **Save and sync threw away each other's cache** (`5576a1a`). The cache was keyed on the running executable's path, size and mtime. `git lex save` runs `git-lex` and the daemon runs `gitlexd`, so each invalidated the other, and both re-read every document on every save. The key is now a fingerprint of the sources and `Cargo.lock`, computed by `build.rs` and shared by both binaries. At 65,000 notes the sync's document step went from 40 s to 7.5 s (65,016 of 65,017 documents from cache).

The scratch benchmarks for #45 ran only `gitlexd`, which is why bug 6 hid there. Measuring the save and the daemon together, the way souls actually run, found it.

## Findings that need a decision (filed)

- **Concurrent saves in one working tree** (case 1). Save stages everything, so one agent's commit takes the others' files, and the losers see git's lock error. Options: stage only the saver's files; serialize and retry; or support one agent per working tree only.
- **Identity read from repo.yml ahead of git** (seen in case 6 because the harness copied `.lex/`). A `genesis_sha:` that disagrees with the first commit silently heals `soulId` to the wrong soul, and makes nuke tell gitlexd to forget a *different* soul. The daemon's log also blames "its .lex is gone" for a nuke request.
- **#64, fresh soul's first commit.** Still present. A new soul can't commit (`soulId` needs a commit), and after `kit-update` fills `soulId` it still can't, because the healer never writes `soul.Soul.id`. The same happens after nuke and re-init.
- **Stale soul-list rows.** A deleted repo's row stays in `repos.json` forever.

## Scale: where a save's time goes at 65,000 notes (5x lUX)

Growth was in 5,000-note commits through `git lex save`, which tracked linearly: each step added about 6 s of save and 6 s of sync. One-note save at 65,000 notes on `5576a1a`:

| Step | Time | Scales with |
|---|---|---|
| save: extraction pass (walk cached, but every file read and hashed, plus the gates) | 22.6 s | repo size |
| save: validation (every document, every save) | 17.9 s | repo size |
| sync: git layer (HEAD's `git2:file` link to every file moves each commit; file-tree text diff) | 14.0 s | repo size |
| sync: document walk (cached) | 7.5 s | repo size |
| sync: spine export | 6.0 s | repo size |
| sync: history, store check, now view | < 0.2 s | change size |

**20x lUX was not run.** At the measured slope, growing to 260,000 notes would take about six hours, and a one-note save there would cost about 3 minutes of save plus 2 of sync. The four largest costs above are the work to do before that target (#15) is in reach:
- validate only the documents a save changed;
- make the extraction pass and the walk skip unchanged files without reading them, keyed on git's index;
- stop moving 65,000 `git2:file` links per commit (an ontology question for goodlux);
- the spine, which is going away in its current form.

## Clean-up

All scratch souls, the 65,000-note soul, their registry rows and the golden clones were deleted after the run, and gitlexd was restarted without them.
