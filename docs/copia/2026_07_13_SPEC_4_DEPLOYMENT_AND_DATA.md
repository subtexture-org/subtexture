# Spec 4 — Deployment & Data seams + the plans

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** SPEC/RFC
**Related:** `2026_07_13_ARCHITECTURE_SPECS_INDEX.md`; Specs 1–3; seam-map acceptance tests
#1 and #6; `../2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` (Door-thing).

_The laptop-vs-cloud difference is CONFIGURATION, not code. Plus: owner_id in the store from
row one, and the implementation + deployment plans._

**Acceptance test #6** ("same code, three deployments: GPU-poor user points at hosted
perception/render with config") IS this spec's deployment model — one artifact, two (three)
configurations. The deployment plan below is that test made concrete for CoPIA.

## Deployment seam: bind / cert / host in machine config (one place)

`config.py` already has the right home — `~/.config/copia/machine_config.json` (this
machine's wiring: `iris_url`, `pool_door_url`, `server_port`). The deployment knobs go HERE,
one place, no code fork between laptop and cloud:

```
machine_config.json
  server_port    : (exists)
  bind_host      : "127.0.0.1"      # laptop. cloud: "0.0.0.0"
  tls_cert       : null             # laptop: null (plain http on loopback).
  tls_key        : null             #         cloud: paths to cert/key → server serves https.
```

- **Laptop:** `bind_host=127.0.0.1`, `tls=null`. Loopback, plain http, local token gate.
  Safe because nothing off-machine can reach loopback.
- **Cloud:** `bind_host=0.0.0.0`, `tls_cert`/`tls_key` set. The SAME server binds public +
  terminates TLS. (Or, common real-world: bind loopback behind a TLS-terminating reverse
  proxy — also just config, the app still binds loopback.)

**The server reads these and configures its listener. No code path differs** — the listener
is parameterized by config. That's the transport seam: flip config, not code.

## Data seam: `owner_id` in the store from row one

Every owner-scoped table gets an `owner_id` column NOW, defaulting to `"local"`. Every
read/write filters by the caller's `owner_id` (from `authorize()`, Spec 1). One user today;
the column and the filter are already there, so N users web-day inserts rows with different
owner_ids and touches nothing else.

- **New migration** (`migrations/NNN_owner_id.sql`), append-only per the existing system
  (ledger-stamped, IF NOT EXISTS-safe). Adds `owner_id TEXT NOT NULL DEFAULT 'local'` to the
  owner-scoped tables (control state, votes/reviews, any per-pair data).
- **Every query** gains `WHERE owner_id = ?` bound to `identity.owner_id`. At N=1 it's
  always `"local"` → no behavior change, but the seam is real and exercised.
- Store durability is already correct: **WAL + foreign_keys ON** (verified — NOT the
  reckless `synchronous=OFF`; this store holds the-only-copy data like Punctum, so WAL is
  right). Rebuildable preview caches, if separated later, may use the fast PRAGMAs — see the
  route-architecture doc.

## Pool access seam (already specced, restated)

CoPIA reaches Pool ONLY through the Door; the Door serves results/bytes, never paths.
Remote/cloud Pool = point the Door at cloud storage; CoPIA is unchanged. (The one gap: the
Door serving preview BYTES by cid — a Pool-side/W4R3Z build, not copia. Named, not owned.)

## CSP (transport-independent, build now) — RISK SIZED (Day 103 measurement)

Every page served with `Content-Security-Policy: default-src 'self'`. No external asset, no
phone-home, same on laptop and cloud. The private surface can't leak that it exists.

**The inline-script risk, MEASURED (not guessed) against `ui/copia.html`:**
- **1** inline `<script>` block · **0** external `<script src>` · **0** inline `on*` event
  handlers · **0** external asset hosts.
- So `default-src 'self'` breaks exactly ONE thing: the single inline script. Fix = a
  **per-page-load nonce**: server generates a random nonce, emits
  `script-src 'self' 'nonce-<n>'` in the CSP header, and stamps `nonce="<n>"` on the one
  `<script>` tag at serve time. That's it — no refactor of inline handlers (there are none).
- The other pages (weave/gallery/similar/joystick) get the same header; verify each loads
  (they may have their own inline blocks — nonce them identically). Sized as small because
  the main page is clean; confirm the others during Step 2.

---

# Implementation plan

Each step: **change → verify live → commit** (plain `git commit`, no co-author). One commit
per step. Nothing half-done. Order chosen so the security seams land before the mechanical
reorg (nothing leaks while files move).

### Step-1 blast radius, COUNTED (Day 103) — the ~12 mutating routes through `authorize()`

`/api/checkpoint`, `/api/controls/<id>`, `/api/coview-enabled`, `/api/joystick`,
`/api/joystick/jump`, `/api/joystick/local`, `/api/keeper`, `/api/mode`, `/api/panel/note`,
`/api/review`, `/api/similar`, `/api/soul`. (Plus the private-data GET reads that scope by
owner_id.) This is the exact handler set Step 1 touches — no more, no surprise.

1. **`authorize()` gate + local token** (Spec 1).
   - Add `Identity` + `authorize(request)`; mint/serve/read the 0600 session token.
   - Route the ~12 mutating handlers (listed above) through it; stop trusting body `actor`
     (gate decides actor by origin: cosee→familiar, UI→human).
   - **Verify (concrete):**
     - `curl -X POST localhost:<port>/ui/control/co_seeing -d '{"value":true}'` with NO
       token → **403** (and WITH the token → 200). The check can go red.
     - Load the page in a browser → co-seeing toggle works (token was injected).
     - `cosee <a set command>` → works (reads token file) AND the resulting change logs
       `actor=familiar`; the browser doing the same logs `actor=human`.
     - Confirm the token file is `0600` (`stat -f '%A' ~/.config/copia/session_token`).

2. **CSP header** on all served pages (Spec 2/4) — nonce the one inline script.
   - Emit `Content-Security-Policy: default-src 'self'; script-src 'self' 'nonce-<n>'`;
     stamp `nonce="<n>"` on each page's inline `<script>` at serve time.
   - **Verify (concrete):**
     - Open each page (copia/weave/gallery/similar/joystick); it renders + is interactive.
     - Devtools Network tab → **zero** requests to any host but self.
     - Add a throwaway `<img src="https://example.com/x.png">` to a page → devtools Console
       shows a **CSP violation** (blocked) → the check goes red. Remove it.

3. **`owner_id` migration + query scoping** (Spec 4).
   - New `migrations/NNN_owner_id.sql`; add `WHERE owner_id=?` to owner-scoped reads/writes,
     bound to `identity.owner_id` (`"local"`).
   - **Verify (concrete):**
     - `.venv/bin/python -c "from copia.sqlstore import ...; ensure_current()"` → migration
       applies; ledger stamps NNN.
     - Existing controls/reviews still read (data carried forward unchanged).
     - A newly written row: `SELECT owner_id FROM <table> ORDER BY rowid DESC LIMIT 1`
       returns `local`.
     - `PRAGMA journal_mode` still `wal`.

4. **Route namespace split** `/api/*` → `/ui/*` (Spec 2).
   - Rename prefixes in `server.py` dispatch; update `cosee` (`BASE + /ui/...`) + browser JS
     (fetch paths) together; `/api/*` left empty/reserved.
   - **Verify (concrete):**
     - Browser: full smoke (toggle, keeper, gallery, pairsee panel updates).
     - `cosee` set/get commands work on new paths.
     - `curl localhost:<port>/api/controls/co_seeing` → **404** (the `/api/*` surface is
       empty now).

5. **Deployment config** (Spec 4).
   - Add `bind_host`/`tls_cert`/`tls_key` to machine config; server reads them; laptop
     defaults (`127.0.0.1`, tls null).
   - **Verify (concrete):**
     - Laptop unchanged: server binds `127.0.0.1`, plain http, everything works.
     - Generate a self-signed cert, set `tls_cert`/`tls_key`, restart → server serves
       **https** locally (`curl -k https://localhost:<port>/ui/...` → 200). Revert.

6. **Repo reorg** `server/` `lib/` `web/` + import guard (Spec 3). LAST — mechanical.
   - Move files; rewrite imports; add the guard check.
   - **Verify (concrete):**
     - `.venv/bin/python -c "import copia.server.api.server"` and
       `import copia.lib.poolqueue.producers` both resolve.
     - Guard: plant `from copia.server... import x` in a `lib/` module → guard check goes
       **RED**; remove it → **GREEN**.
     - Server boots; `cosee` fires; **`coquette --dry-run` fires with the copia server
       process killed** (proves the standalone tier — needs only the Door).

---

# Deployment plan

**One artifact, two configurations. No separate builds.**

## Laptop (today, and forever the dev/personal mode)
- `machine_config.json`: `bind_host=127.0.0.1`, `tls=null`, one account (`owner_id=local`).
- Local token gate. CSP-sealed. Pool Door local.
- `copia-install` writes the machine config (already does; extend it with the new keys).

## Cloud / web-day (the SAME code)
- `machine_config.json` (or its cloud equivalent): `bind_host=0.0.0.0`, `tls_cert/key` set
  (or loopback behind a TLS reverse proxy).
- `authorize()` body swapped: local token → session/account lookup (the ONLY code change,
  one function).
- Accounts inserted; `owner_id` varies per account — the column + filters are already there.
- Pool Door pointed at cloud storage; Door serves signed URLs / bytes.
- Per-account data isolation is automatic: every query already filters by `owner_id`.

## What web-day requires that we do NOT build now (the deferred infra, plugged holes)
- A user store + login flow → fills the `authorize()` hole + inserts account rows.
- TLS cert provisioning → fills the config hole.
- Session management → the gate's new body.

**None of these re-thread the app.** They fill holes that already exist and are exercised at
N=1. That is the one-build promise: laptop → cloud is config + filling known holes, never a
rewrite. A product that ships this way is fundable; one that "breaks everywhere" on the
cloud step is not.
