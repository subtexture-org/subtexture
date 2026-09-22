# ravel becomes ravel + raveld

2026-09-22. Ruled by goodlux; built by spacegoat. Issues repolex-ai/ravel #2–#8.

## The rulings

- ravel follows the pan/pand shape: one crate, two programs. `raveld` is the
  daemon and the only writer; `ravel` is a thin client.
- **No hooks.** The SessionEnd hook the ravel kit shipped is retired. raveld
  watches the transcript folders itself, every 30 seconds by default.
- `ravel <anything>` starts raveld when it is not running, detached, logging
  to `~/.config/ravel/raveld.log`. Nobody has to remember the daemon.
- Port 7881 for now.
- Only soul repos are registered. Transcripts that predate the souls
  (the Time Machine restore, 675 of them) go into spaceGOAT's store.

## Why a daemon, in two facts from the first pass

Both came out of the first pass raveld made over the six souls that had ravel,
at 09:33 on 2026-09-22:

- lUX: 12 sessions and 60,190 turns that were on disk and not in the graph.
- W3BL0RD: 4 sessions, 16,895 turns. 3un0m14 and 4m41th34: one session each.

The hook ran only when a session ended cleanly through Claude Code's
SessionEnd. Sessions that ended any other way, and sessions still open, never
fired it. The daemon does not depend on being told.

## What changed in the repo

| before | after |
|---|---|
| five binaries: ravel-sync, ravel-ingest, ravel-stats, ravel-emojikey, ravel-spike | two: raveld, ravel |
| each binary opened the store directly | only raveld writes; reads open the store read-only |
| `ravel-sync <repo>` from a hook, per session end | raveld passes over every registered soul every 30 s |
| `ravel-sync --diagnostic <repo>` | `ravel health [<soul>]` |
| no list of souls anywhere | `~/.config/ravel/config.yml` |
| no `--version` on anything | both answer `--version`; CI checks it |

The sync logic itself (`sync::sync_soul`, `sync::diagnose`) is unchanged: the
daemon calls what the hook used to call.

### Modules added

- `src/daemon/config.rs` — the config file. A missing file is reported by
  name, never treated as "zero souls".
- `src/daemon/registry.rs` — soul id from the genesis commit, six characters,
  same as pan. A path that does not resolve is a named problem on every
  `/health`, not a reason for the daemon to refuse to start.
- `src/daemon/mod.rs` — the daemon: per-soul state, one pass at a time, the
  schedule.
- `src/daemon/http.rs` — the routes, listed in its header.
- `src/client.rs` — what `ravel` and `raveld status` share, including
  autostart.

### The diagnostic's hook check inverted

`diagnose` used to flag a MISSING hook as attention. Now:

- hook present and `~/.cargo/bin/ravel-sync` still installed → **attention**:
  two writers to one store. Delete the binary.
- hook present, binary gone → a note. The hook is inert; the kit will stop
  shipping it.
- no hook → nothing to say.

## Deployment on this machine

`cargo install --path . --locked` installs the two new binaries but does NOT
remove the five old ones. They were deleted by hand. Until git-lex-kit-ravel
stops shipping the hook, every soul with the kit has an inert hook file that
`ravel health` mentions.

Config on this machine lists the six souls that had a `.ravel/` directory:
spaceGOAT, lUX, W3BL0RD, 3un0m14, 4m41th34, kira.

## Open

- **Kira's agy sync fails** on one conversation with a duplicate
  `step_index`, and that failure stops the whole soul's pass. The refusal is
  right (never merge two turns silently); the blast radius is wrong. One bad
  conversation should be reported and skipped, and the rest of the soul
  synced. Being fixed.
- git-lex-kit-ravel still ships the hook (issue filed on that repo).
- Issue #1 (a moved soul repo loses its Antigravity conversations) is not
  addressed by the daemon; it needs the mirror-as-evidence rule.
- Readers as stages inside raveld (#6) — later.
- The `~/repos` → `/Volumes/f00/repos/` move: edit the config, `raveld
  restart`. Close sessions first (see the earlier note on slugs).

## Addendum, same day: the whole fleet, and the transcripts under the transcripts

With every other soul spun down before the `~/repos` move, all 20 soul repos
on the machine were registered: the 8 in 7R1PL3F0RC3 that had never had ravel
(W4R3Z, M3RCUR14L, TR1P.L3X, LSPy, m4rq, 4RX, nug3, m4xx), multivac-adell and
multivac-lupov, and the four DEMOlishous souls with transcripts (h4nk, m1dgley,
noum3na, w0z). `git lex kit-add` in each for the pocket gitignore; a line each
under `souls:`; `raveld restart`.

The first sweep exposed two more holes in the mirror, both fixed in
ravel@29ff722:

- **Nested transcripts were never mirrored.** Claude Code writes subagent and
  workflow transcripts under a session's directory
  (`<session>/subagents/*.jsonl`, `<session>/wf_*/*.jsonl`). The mirror listed
  one level. W4R3Z had 21 top-level sessions and 411 nested files (114 MB);
  lUX turned out to have 1,429. The recursive sweep mirrored 2,529 files and
  ingested 225,937 turns that had existed in exactly one place.
- **Dots in a repo name.** Claude Code files `TR1P.L3X` under `TR1P-L3X`;
  ravel derived `TR1P.L3X` and reported "no source dir". Now `.` → `-` like `/`.

End state, 2026-09-22 12:30: 20 souls, every verdict OK, 12 GB of transcript
mirrors inside the repos, moving with them. m4rq's pre-rename directory
(`--M4RQ`, 11 sessions) brought home with `ravel sync <id> <dir>`.

Before the move: close every session (none open — the fleet is down), move,
edit the 20 paths in `~/.config/ravel/config.yml`, `raveld restart`, `ravel`.
