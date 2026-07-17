# Spec 4 — Deployment & Data seams + the plans

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** ✅ **COMPLETE** (Day 105–107) — all six implementation steps landed; see PROGRESS below. Web-day holes (session lookup, user store, TLS provisioning) stay open by design.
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

**PROGRESS (Day 106):**
- ✅ **Step 1 done** (write gate; copia `c35c769` `0bc61e1` `0e4b7d1` `e5a0cf7`). NOTE:
  SPEC_1 itself is **NOT finished** — private reads + SSE streams still ungated; see
  SPEC_1's status block. Those close with steps 3–4's follow-up.
- ✅ **Step 2 done** (CSP; copia `636e764`) — playwright battery: 7 pages clean, planted
  external img BLOCKED (red check).
- ✅ **Step 3 done** (owner_id; copia `20557d6`) — migration 003 applied + fresh-db path
  verified; per-owner retention; all queries scoped via `sqlstore.OWNER_LOCAL`.
- ✅ **Step 4 done** (copia `eaeab9f` route-independent renames + `6f00056`):
  `/api/*` → `/ui/*` everywhere; `/api` empty (all old routes 404). PLUS Rob's Day-106
  naming rulings: **owner_id → user_id** (migration 004; the value placeholder is now
  `temporary_default_userid`, not "local"), **Identity → UserIdActor**,
  **authorize() → gate_userid_actor()**, OWNER_LOCAL → DEFAULT_USER_ID.
  ⚠️ SPEC_1's read+stream gating did NOT ride along — still open (see SPEC_1 status).
- ✅ **SPEC_1 close-out done** (Day 107; copia `f7f0285`) — /ui/* reads + SSE streams +
  /outputs/* blobs + the PAGES gated (the page-serve token leak closed). Mechanism:
  session cookie set at page serve (web-day shape, landed early) + `?token=` boot URL;
  zero client edits. See SPEC_1's status block for the verify battery.
- ✅ **Step 5 done** (Day 107; copia `46dd6a8`) — `bind_host`/`tls_cert`/`tls_key` in
  machine config (optional keys, laptop defaults; existing configs unchanged). Verified:
  laptop default identical, half-a-TLS-pair boot-refuses (red), self-signed pair serves
  https with the gate intact, config reverted clean.
- ✅ **Step 6 done** (Day 107; copia `6f66a92`) — `server/` vs `lib/` vs `web/` (was
  `ui/`), imports rewritten repo-wide, entry points re-pointed, and the ast-walking
  import guard (`tests/test_import_guard.py`) verified red-then-green. Crown receipt:
  `coquette --dry-run` fired with the copia server process KILLED — seam-map acceptance
  test #1, the standalone tier is real.
- **ALL SIX STEPS COMPLETE (Day 107).** Remaining beyond this spec: the web-day holes by
  design (session lookup in the gate, user store, TLS provisioning) — plugged, exercised
  at N=1, filled later without re-threading.

### Step-1 blast radius, ULTRACODE-VERIFIED (Day 105) — 8 mutating routes through `authorize()`

**These are audited counts, not hand-counts.** Day 105 ran an adversarial fan-out audit
(10 agents, both verdicts CONFIRMED against live `src/copia/api/server.py` in the relocated
repo). The Day-103 hand-count said "~12 routes / 1 inline script" — **both were wrong.** The
corrections below are what the gate wires to.

**The 8 mutating routes (each gets ONE `authorize()` at the top of its `do_POST` branch):**

| # | Route | Line | Write target |
|---|-------|------|--------------|
| 1 | POST `/api/controls/<id>` | 2493 → `_handle_controls_post` 2010 | `_cs.set` — the ONE canonical write-path (8 costeer controls + `hook_verbosity`) |
| 2 | POST `/api/panel/note` | 2496 | broadcast-publish to `PANEL_BROKER` (no DB row — a *publisher*, not a persister) |
| 3 | POST `/api/coview-enabled` | 2513 | `write_coview_enabled` |
| 4 | POST `/api/soul` | 2537 | `switch_soul` → re-points the Door connection (server-global); **no body-actor field** |
| 5 | POST `/api/mode` | 2570 | `write_mode` (+ cursor unlink + UI-render enqueue) |
| 6 | POST `/api/review` | 2733 | `write_review` → PNG XMP |
| 7 | POST `/api/checkpoint` | 2773 | `write_checkpoint` |
| 8 | POST `/api/keeper` | 2795 | `write_keeper` |

**Why the −4 from ~12:** the old list counted **POST-shaped READS as writes** —
`/api/similar` (2656) and the three `/api/joystick*` sub-routes (2673/2693/2712) are
POST-only-because-they-carry-a-body proxies; they mutate nothing. They stay OUT of the gate's
mutating set (they may still scope reads by owner_id, but they don't write).

**ORDERING HAZARD (the gate must not break this):** `do_POST` is a hand-rolled `startswith`
if/elif ladder, first-match-wins. `/api/joystick/local` and `/api/joystick/jump` MUST stay
matched before bare `/api/joystick`; `/api/controls/<id>` is checked first. Inserting
`authorize()` at the top of each branch must NOT reorder the ladder.

**The 6 body-actor reads the gate DELETES** (each replaced by origin-derived actor):
`server.py` lines **2020** (`req.get("actor","human")` — the canonical control path),
**2528** (coview `touched_by`), **2638** (mode `touched_by`), **2744** (review `role`),
**2786** (checkpoint `touched_by`), **2806** (keeper `touched_by`).

**The PATTERN, not the field (match this, not just these 6 names):** *any body field that
decides WHOSE action this is* — `actor` / `role` / `touched_by` / `source` / `reviewer`, or
any future alias — is an **actor-in-disguise** and MUST be origin-derived, regardless of what
it's called. Review's `role` (Human|Familiar) is the exemplar: it doesn't *look* like an
actor field, but it decides whose preference gets stamped on the render. A future builder
adding a route should ask "does this field attribute the action to a hand?" — if yes, the
gate owns it. Pattern-match catches the next disguised actor; field-match won't.

**`_clamp_actor` (L1148) is NOT a defense** — it only downgrades a leaked personal name to
`human`; it still trusts the body's human-vs-familiar claim. The gate supersedes it, doesn't
lean on it. (This finding gets a comment planted right above L1148 in Step 1, so a builder
tempted to keep it hits the warning at the tempting line.) `/api/soul` has no actor field but
still mutates — the gate covers it anyway.

1. **`authorize()` gate + local token** (Spec 1).
   - Add `Identity` + `authorize(request)`; mint/serve/read the 0600 session token.
   - Route the **8 mutating handlers** (listed above) through it; delete the **6 body-actor
     reads** (gate decides actor by origin: cosee→familiar, UI→human). Preserve `startswith`
     branch order.
   - **Verify (concrete):**
     - `curl -X POST localhost:<port>/ui/control/co_seeing -d '{"value":true}'` with NO
       token → **403** (and WITH the token → 200). The check can go red.
     - Load the page in a browser → co-seeing toggle works (token was injected).
     - `cosee <a set command>` → works (reads token file) AND the resulting change logs
       `actor=familiar`; the browser doing the same logs `actor=human`.
     - Confirm the token file is `0600` (`stat -f '%A' ~/.config/copia/session_token`).

2. **CSP header** on all served pages (Spec 2/4) — nonce **7 inline scripts + 7 inline
   styles** (audited count, not "1"). All **7** served pages carry inline blocks:
   `copia.html` (**2** scripts — a plain block + a `type=module` block the hand-count missed),
   `gallery.html`, `similar/index.html`, `joystick/index.html`, `canvas.html`, `cora.html`
   (1 each); `weave.html` (0, retired). Static fallthrough serves `canvas.html`+`cora.html`
   too, so they're in scope. **Zero external hosts, zero inline HTML `on*=` handlers** (every
   `on*` hit is a JS property assignment inside a script block — CSP-safe), no
   `eval`/`Function`/dynamic-`import`/`Worker`/importmap; all fetch/SSE/module-imports are
   same-origin. So no external allowances and no handler rewrites — just nonce the blocks.
   - Emit `Content-Security-Policy: default-src 'self'; script-src 'self' 'nonce-<n>';
     style-src 'self' 'nonce-<n>'` (or `style-src 'unsafe-inline'` for the 26 inline `style=`
     attrs if per-attr noncing is too invasive); stamp `nonce="<n>"` on each inline block at
     serve time.
   - **Verify (concrete):**
     - Open each of the 7 pages (copia/gallery/similar/joystick/canvas/cora; weave is blank);
       each renders + is interactive (no console CSP errors on its own blocks).
     - Devtools Network tab → **zero** requests to any host but self.
     - Add a throwaway `<img src="https://example.com/x.png">` to a page → devtools Console
       shows a **CSP violation** (blocked) → the check goes red. Remove it.

3. **`owner_id` migration + query scoping** (Spec 4). Audited scope: **3 owner-scoped
   tables**, **19 external query sites** (~20 incl. shared helper SQL).
   - The 3 tables (each gets `owner_id TEXT NOT NULL DEFAULT 'local'`): `PUNCTUM_AB_TEST`
     (per-owner votes — schema-only, 0 in-repo query sites today), `COSTEER_CONTROL_STATE`
     (**PK becomes `(owner_id, control_id)`** — 18 query sites in server.py: `control_state_get`
     ×2, `control_state_get_full` ×7, `control_state_set` ×9), `COSTEER_UI_ACTIVITY_LOG`
     (1 external site: `control_logger.append` at `controls/costeer.py:301`; retention cap
     also becomes per-owner). The 4th table (`SQLSTORE_SCHEMA_MIGRATIONS`) is the schema
     ledger — correctly global, no `owner_id`. The `judge`/`actor` columns are ROLES, not
     tenant keys — none substitutes for `owner_id`.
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
