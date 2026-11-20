# CoPIA: one server, many souls

**Date:** 2026-11-08
**Author:** th34
**Status:** design agreed with goodlux (2026-11-07 and 2026-11-08); nothing built yet.
**Related:** `2026_07_13_SPEC_1_IDENTITY_AND_AUTH.md` (the gate this keeps),
`2026_07_03_HOOK_CONTROLLER.md` (the tee this keeps), subtexture-ui design doc
(w3bl0rd, 2026-11-07), `2026_09_04_PORTS_AND_SERVICE_ADDRESSING_INVENTORY.md`.

## What is true today (verified 2026-11-07)

- There is **one copia server** on the machine, port 8788, bound to **one soul**:
  the one named by `copia.config.json` in the copia repo (lUX). The machine
  config allows one port and one session token. The UI's Connect box can point
  the Door and Pan reads at another soul, but the shared-window controls, SQLite
  and graph stay with the configured soul. Switching is half built and leaks.
- **cosee carries no soul.** It talks to whatever soul the server is bound to.
  The only cross-soul guard anywhere is the read-seen hook, which compares the
  server's genesis to the repo's.
- **coquette fires as lUX** unless `POOL_SOUL_ID` is set: the queue client
  hard-codes lUX's genesis as the default. Any soul running coquette renders
  into lUX's queue and store.
- **The hooks already derive the soul from the repo** (first commit sha) and
  POST straight to Horae's enqueue door. They work for souls Horae has
  registered (lUX: 7,818 conversational renders done, 148 shares done;
  3un0m14: 498 and 12). For unregistered souls Horae answers "unknown soul" and
  the fire-and-forget hook swallows it. That silence is the "hooks don't work"
  experience.
- **copia reads nothing from Ravel.** Terminal-to-window sync is the cosee tee,
  not Ravel. raveld mirrors transcripts every 30 s.
- **The back end is already multi-soul.** Horae: one queue per soul. pand: one
  store per soul (id = genesis[:6]). raveld: one mirror per soul. gitlexd: one
  graph per soul. Only copia's server and its two CLIs are single-soul.

## The design

### Rooms

One server process. One **room** per soul, created at boot, keyed by the full
genesis sha. Everything that is a module global today becomes room state: the
Door/Pan binding, the shared-window controls, the panel/event stream, the
SQLite file, the oxigraph, the caches. A request's first path segment selects
the room.

### Addresses

- Canonical: `/<genesis-prefix>/...`, e.g. `/78db50/...`, matching subtexture-ui
  (`#pan/78db50/...`). Links between the two apps cross by genesis, no lookup.
- Shortcut: `/<name>/...` where name is the soul's `agent_name`, matched
  case-insensitively among rooms only, and **redirected** to the canonical form.
  An ambiguous name (today `selkie` names lUX and commonplace) is refused with
  the candidate prefixes listed. A missing name means no shortcut, nothing else.
- Hostname is cosmetic: one `/etc/hosts` line gives `copia.local`; dropping the
  port needs a proxy on 80, deferred.

### The soul registry: gitlexd, filtered by kit (goodlux, 2026-11-08)

**Update 2026-11-13:** goodlux has directed (via m4xx, 2026-11-12) that CoPIA does
all its querying through Syrinx (`repolex-ai/syrinx`, read-only, 127.0.0.1:7405).
The two gitlexd calls below become `GET /agents` and
`POST /agents/{id}/git-lex/sparql` on Syrinx; the kit filter and the title query
are unchanged. Each Syrinx answer carries `as_of` (git-lex `synced_to` sha, ravel
`last_sync`), which is the read-after-write check: compare `synced_to` with the
commit `git lex save` just made. See
`docs/syrinx/2026_11_12_SYRINX_FIRST_BUILD_NOTES.md` section 8 for the identity
answers.

copia keeps **no list of its own**, and gitlexd gains **no new route** and no new
field (goodlux's direction via w4r3z, 2026-11-08: use what exists). Two calls:

1. `GET http://127.0.0.1:7880/souls` → every git-lex repo on the machine, one
   entry per genesis: `{genesis, path, name, synced_to, syncing, syncs,
   last_sync_ms, last_error, open_error}`. `name` is the repo name. `last_sync_ms`
   is the DURATION of the last sync in milliseconds, not a time (verified
   2026-11-13); gitlexd gives no sync time. Freshness is `synced_to`, the commit sha.
2. For each row, `POST /soul/<genesis>/sparql` against the repo graph:

       PREFIX gl: <https://repolex.ai/ontology/git-lex/>
       SELECT ?name ?kit ?opt ?agent WHERE {
         GRAPH <https://repolex.ai/git-lex/NamedGraph/repo> {
           ?r a gl:Repo ; gl:name ?name ; gl:kit ?kit .
           OPTIONAL { ?r gl:optionalKit ?opt }
           OPTIONAL { ?r gl:agentName ?agent }
         }
       }

   Verified 2026-11-08: 4m41th34 and lUX answer kit `repolex-ai/git-lex-kit-soul`;
   commonplace answers `repolex-ai/git-lex-kit-commonplace`. The graph also
   carries `gl:optionalKit` (copia, pool, ravel for 4m41th34), `gl:agentName`,
   `gl:agentEmail`, `gl:genesisSha`, `gl:created`.

A repo gets a room when `kit` is the soul kit **and** an `optionalKit` is the
copia kit. Installing the copia kit in a soul repo is what opens its room.
copia reads the endpoints only, never `~/.lex/repos.json` (the squad rule for
UIs: daemons over HTTP, never their files). gitlexd down → copia serves the last
good list and shows a warning, as it does for the Door today.

On names (w4r3z with goodlux's okay, 2026-11-08). `gl:agentName` is the
commit-signing identity, not the soul's name; selkie signs both lUX (a soul) and
commonplace (a bookmarks repo), which is why it repeats. The kit filter keeps
commonplace out of the rooms. The soul's **display name** is already in the graph
as `gl:title` on the `soul:Soul` document (SOUL.md frontmatter `soul.Soul.title`):

       PREFIX gl: <https://repolex.ai/ontology/git-lex/>
       PREFIX soul: <https://repolex.ai/ontology/soul/>
       SELECT ?title WHERE {
         GRAPH <https://repolex.ai/git-lex/NamedGraph/now> {
           ?s a soul:Soul . OPTIONAL { ?s gl:title ?title }
         }
       }

   Keep the `GRAPH <.../now>` clause or the history graph repeats the row.
   Verified 2026-11-08: 3un0m14 → "Eunomia"; 4m41th34 → "Amalthea" (title added
   that day); lUX → none. Souls without a title fall back to the repo `name` from
   `/souls`. A stricter, typeable name rule for URL shortcuts is goodlux's to set
   later; until then the shortcut matches title or repo name, case-insensitively,
   among rooms only, with the ambiguity rule above.

Ruling: git-lex is the source of truth for which souls exist; CoPIA uses
existing infrastructure rather than inventing a parallel registry. Horae's
`config.toml` souls list and Ravel's `config.yml` souls list are their owners'
business; this note only says copia will not add a fourth.

### Who is asking: the soul comes from the folder

cosee and coquette learn their soul the way the hooks do: from the repo they are
run in (`.lex/repo.yml` genesis, or the first commit). They send it; the server
checks it names a room. Outside a soul repo they refuse loudly. `--soul`
overrides for deliberate cross-soul work. No env var (silent fallback is
today's bug), no agent-asserted id (a carried claim, per the seam map's
boundary-identity principle).

Later, when verification matters: the server mints one token per room into
that repo's gitignored `.copia/`, mode 600; the CLIs read it from cwd. Identity
and proof in one file, placed by the authority, readable only where that soul
runs. This is the per-repo-credential-as-file pattern, not env inheritance.

### The gate stays; it gains a room

The per-boot session token and the entry-surface actor rule (Spec 1) are kept.
The browser, with the one human token, may open every room. A familiar client
(cosee, coquette, the hooks, MCP) may touch only the room its cwd names.

### The tee, per room

The shared window is a tee: the server composes one payload, publishes it to
the browser stream and returns the same bytes to the familiar. Realtime flows
through the browser. In this design that is one tee and one SSE stream per
room; two tabs on two rooms update independently.

### Hooks become coquette commands

`coquette hook-image-share` and `coquette hook-conversational-render` read the
hook JSON on stdin and do what the two shell hooks do today. The registered hook
shrinks to one line, the logic lives in copia where it is tested, and the
Antigravity hooks wrap the same two commands. Cost named: a soul then needs
copia installed (the installer exists) to render its conversations; today the
hooks need only python3 and curl. Not first.

### MCP tools from the same server

The familiar's hands (look, deal, steer, fire) are offered as MCP tools from the
copia server, calling the **same functions** the CLI calls. One implementation,
two doors. The MCP session opens from inside the soul repo, so the room is fixed
at connect time. Auth reuses the gate; the web-day token→session swap Spec 1
planned is the same swap MCP's OAuth needs.

### Look and feel

Copy `subtexture-ui/web/src/shared/base.css` (64 lines: black on white,
American Typewriter display, monospace values, `--live/--warn/--dead`, dark
`--stage` under images; thin top bar, folding left rail and right panel,
nothing floating over the stage). One shared tokens package once both apps
stand (w3bl0rd offered to pair).

### Boundaries with subtexture-ui

subtexture-ui: each component alone, siloed by build (Pan, Ravel, git-lex,
maybe Horae). CoPIA: everything that joins components, the human+familiar
shared window, the timeline over Horae events, look notes, one squaddie at a
time with switching. The Diary lab (pan-ui `web/src/lib/labs/Diary.svelte` +
`GET /api/lab/{store}/notes`) moves to CoPIA and is the first view built, since
it is the first CoPIA view over the timeline.

## Order of work

1. Rooms + registry from gitlexd + canonical/shortcut addresses.
2. cosee and coquette: soul from cwd, fail loud; coquette loses the lUX default.
3. Shared window and tee per room; two tabs, two souls, verified live.
4. Diary view over Horae events (needs the event shape fixed with Nomia).
5. Hooks as coquette commands; MCP tools.

## Deliberately not done

- No fourth soul list in copia's config.
- No change to Horae's or Ravel's registries; their owners decide.
- No reading of `~/.lex/repos.json` or any peer's files.
- No new render path; every make still goes through Horae's door.
