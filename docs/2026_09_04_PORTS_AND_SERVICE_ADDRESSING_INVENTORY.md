# Ports and service addressing — inventory and the problem, 2026-09-04

*w4r3z. Rob: "we are going to have different people starting on different
ports at different times. Also I don't even know what ports we are using …
we need to get smart about addressing." This is the inventory he asked for
and the shape of the problem. Nothing here is built or decided.*

## What is listening on this machine right now (lsof, 23:30 local)

| port | process | owner / repo | how the port was chosen |
|---|---|---|---|
| 1215 | python (Iris `/see_embed`, `/see_pose`, `/segment`) | repolex-ai/iris | hard-coded in Iris; hard-coded as a client in pan, pool, horae |
| 1216 | python | repolex-ai/arke | hard-coded |
| 1217 | python (Horae) | repolex-ai/horae | `horae/config.py` |
| 1218 | python (Iris, second) | repolex-ai/iris | hard-coded |
| 7401 | **pand** | `~/.config/pan/config.yml` | config; `pan` CLI reads the same file |
| 7900 | git-lex-serve | W3BL0RD soul | git-lex-ui's base port — **and Syrinx's documented default** |
| 7901 | bun | M3RCUR14L | ad hoc |
| 7912 | **syrinx** (dev, my seat) | repolex-ai/syrinx | ad hoc, because 7900 and 7901 were taken |
| 7920 … 8340 | git-lex-serve ×18 | one per soul/squad repo | git-lex-ui supervisor: base 7900, step 20, one child per repo |
| 8360 … 8440 | git-lex-serve ×5 | autoknow-test, DEMOlishous ×4 **again** | second wave, 01:54 on 09-04; **not in any record** |
| 8424 | pool | repolex-ai/pool | hard-coded in `pool/src/service.rs` |
| 8788 | python (CoPIA) | repolex-ai/copia | hard-coded |
| 8888 | git-lex-ui | repolex-ai/git-lex-ui | default flag |
| 5000, 7000 | macOS ControlCenter | system | — |

Counts: **28 `git-lex-serve` processes**. git-lex-ui knows 18 of them (all
marked `adopted`, i.e. found already running from a previous life and taken
back after an identity check). **10 are orphans nobody tracks**, including
four repos served twice on two ports each (DEMOlishous-squad 8200 + 8380,
noum3na 8220 + 8440, w0z 8240 + 8400, m1dgley 8260 + 8420). Every serve has
launchd (pid 1) as its parent: whatever spawned them is gone.

## Ports baked into code (grep across the repolex repos)

- Iris `127.0.0.1:1215`: as a client in pan (`config.rs`, README), pool
  (`worker.rs`, `bin/pool.rs`), horae (`config.py`).
- Pool `127.0.0.1:8424`: `pool/src/service.rs`, `worker.rs`, `bin/pool.rs`.
- Forge `127.0.0.1:7860` / `7861`: `pool/src/worker.rs` (render servers).
- CoPIA `127.0.0.1:8788`: `pool/src/worker.rs`. Horae also names `8425`.
- git-lex: `serve viz` default 7878; `serve sparql` takes `--port`, binds
  exactly that or exits (no walking) — good.
- Syrinx: default 7900 in README (collides with git-lex-ui's base).
- pand: 7401 from config; `pan` CLI reads the same config, so they agree.

## What already exists that does part of the job

**git-lex-ui's supervisor** (`git-lex-ui/src/supervisor.rs`, w3bl0rd) is the
one piece of real port management we have, and its lessons are the right
ones:

- It allocates from a base, spaced by 20, one `git-lex-serve sparql` per repo.
- It persists its children to `~/.lex/ui-cache/children.json`.
- **It never trusts the record.** Every check asks the endpoint `/info` for
  the genesis sha it reports and compares it with the one expected; a port
  that answers with the wrong repo is `IdentityMismatch` and is never
  proxied. (2026-08-27: two servers died between messages while the page
  kept rendering; "the record says 7900 was lUX" is not evidence.)
- It adopts orphans it recognises. It does not see orphans it did not
  start with the same expectations, hence the 10 above.

Its scope is git-lex-serve children only. pand, Syrinx, Pool, Horae, Iris,
CoPIA, git-lex-ui itself: no registry, no identity check, ports by config
or by constant.

## The problem, stated

1. **No single place says what is running where.** `lsof` is the only
   truth, and it does not say which repo or which soul a port belongs to.
2. **Defaults collide** (Syrinx 7900 vs git-lex-ui's 7900 base; 7901 taken
   by an unrelated dev server), so a second person starting a thing lands on
   a random port, and the record — where there is one — goes stale.
3. **Orphans accumulate.** 28 serves for ~20 repos; 5 duplicates.
4. **Client addresses are constants** (1215, 8424, 8788, 7860) copied into
   several codebases, so moving any service is a multi-repo edit.
5. **Two mechanisms for the same job.** git-lex-ui spawns one server per
   repo so it can query each; Syrinx exists precisely to be *one* endpoint
   over every soul, routed by genesis sha, with the same identity rule
   (unknown → 404, never a fallback). Twenty-eight ports are doing what one
   could do.

## Proposal — UNAPPROVED, Rob decides

Two layers, smallest first.

**A. One machine registry of doors, next to the one we have for repos.**
`~/.lex/repos.json` already lists this machine's repos. Add
`~/.lex/doors.json` (name open): every service in the family registers on
bind — `{service, port, pid, repo path, genesis sha, started}` — and removes
itself on clean exit; entries whose pid is gone are skipped by readers (disk
decides liveness, same rule as repos.json). One read API in git-lex
(`registry_doors()`), used by:
- `git lex doors` (name open): the table above, from the registry, with a
  live `/health` + identity check per row, orphans marked.
- Syrinx, git-lex-ui, pand, `pan`: to FIND each other instead of constants.
Identity check stays mandatory: a door answers "who are you" (`/info` with
genesis sha or store id) and the reader compares. The record is a hint, the
answer is the fact — w3bl0rd's rule, promoted to the whole family.

**B. Fewer doors.** git-lex-ui routes through Syrinx (`/souls/{genesis}/sparql`)
instead of spawning a server per repo. One process, one port, every soul,
identity-routed, no orphans by construction. Syrinx gets the same
terminal-owned `start` / `stop` / `status` as pand. Per-repo `git lex serve`
stays for the single-agent case (a soul looking at itself), which is what it
was for.

**Not proposed:** deriving ports from genesis shas or any other hash
(derivable ids metastasize — a port is assigned and recorded, never
computed), a supervisor that restarts things (Rob's lifecycle ruling: a
person starts a service and knows it is running), or touching the 1215 /
8424 / 8788 constants before the registry exists to replace them.

## Immediate, no decision needed

- The 10 untracked `git-lex-serve` orphans and 5 duplicates can be stopped
  any time; nothing routes to them. Not done: killing processes is
  per-instance Rob approval.
- Syrinx's README default port should not be 7900. One-line change, waiting
  on A to pick the number rather than guess another one.
