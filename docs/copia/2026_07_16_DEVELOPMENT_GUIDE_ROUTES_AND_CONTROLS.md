# CoPIA Development Guide — routes, controls, views, and why

**Read this FIRST before adding any route, control, view, or feature.**
This is the framework we observe while developing: where new things go, and WHY
they go there. If a change doesn't fit one of the homes below, that's a design
conversation (raise it), not a license to invent a new shape.

**The deeper corpus:** `repolex-ai/subtexture/docs/copia/` (SPEC_1–5 + the
architecture index). This guide is the working summary; the specs are the law.
**Build discipline:** `AGENTS.md` at the repo root.

---

## The one-paragraph model

CoPIA is ONE server (`copia.server.api.server`), authoritative over the human+Familiar
shared surface, gated by ONE identity function, talking to backends (the Pool
Door, OpenIris) as a client. Every client — browser pages, `cosee`, the
Familiar — speaks the same routes and sees the same truth. The laptop-vs-cloud
difference is **configuration, not code**. Everything below exists to keep
those sentences true while the codebase grows.

---

## Where code lives (SPEC_3 — enforced, not remembered)

```
src/copia/
  server/   ← needs the CoPIA server process running. May import lib/ freely.
  lib/      ← STANDALONE. Importable/runnable with the server DEAD.
web/        ← static UI files (html/css/js). Data, imports nothing.
```

- **The arrow points one way: `server → lib`.** `tests/test_import_guard.py`
  ast-walks every lib module and goes RED if lib imports server. Run it; don't
  argue with it.
- **WHY:** `lib/` is the tier a future non-CoPIA consumer can depend on without
  dragging the server in — and it's the proof that renders don't need the UI
  alive (`coquette --dry-run` fires with the server killed; seam-map acceptance
  test #1).
- New module heuristic: *"does this need the running server?"* No → `lib/`.
  Yes (or it's an HTTP client of the server's own routes, like cosee) →
  `server/`. Static asset → `web/`.

## The route surface (SPEC_2 — two namespaces, two registries)

```
/ui/*      ← EVERYTHING the human + Familiar use. Browser pages, static assets, controls,
             views, SSE streams, render blobs (/ui/outputs/*). All gated.
/api/*     ← external clients only. EMPTY today, reserved. Opening an /api/
             route is a deliberate, audited act with its own auth story.
/          ← 302 into /ui/ (query string preserved). Nothing else lives at root.
/connect   ← the ONE exception: TEMPORARY dev front door (prints the token,
             loopback-only by construction, removed for live deployment).
```

**WHY the split:** `/ui/*` is the human+Familiar private surface; `/api/*` empty means
zero stranger-facing doors open by default. The audit is trivial: list the
routes; each is a control, a view, a declared write, a page, or a bug.

### Adding a CONTROL (a dial either hand can set — truth lives here)

Do NOT add a route. Declare the control in the registry
(`copia.lib.controls`) and bind it (`_bind_costeer_controls` /
`_bind_ai_controls` in server.py). It then EXISTS at:

- `GET /ui/control` (catalog) · `GET/POST /ui/control/<id>` · live pushes on
  `GET /ui/control/stream`.

**WHY:** one write path (`costeer.set`: validate → write → log) means every
set is validated, attributed, and logged identically; the URL id IS the
control id so names can't drift; the widget appears without new plumbing.
Controls hold **dials and pointers, never data** (a cid cursor into the Pool,
never the Pool).

### Adding a VIEW (a read-only rendering — filmstrip data, catalogs, panels)

Do NOT add a route. Write a function `(query) -> (payload, content_type,
cache_control)` in server.py's view section and register it in `VIEWS`. It
then EXISTS at `GET /ui/view/<id>`.

**WHY:** views hold no state and never write — keeping them in one registry
makes "which reads exist" a dict literal instead of an archaeology dig, and
keeps read logic from growing private state that drifts from the controls
(the `/api/pairs` second-source-of-truth bug is the emblem; it's why the
registry law exists).

### Writes that aren't controls (rare — think before adding)

A handful of POST routes predate the registries (`/ui/mode`, `/ui/keeper`,
`/ui/review`, `/ui/checkpoint`, `/ui/soul`, `/ui/coview-enabled`,
`/ui/panel/note`). They are grandfathered, individually gated, and each reads
its actor from the gate. **New writes should be controls.** If a new write
genuinely can't be a control, it must: open with `ident = self._gate()`, take
its actor ONLY from `ident`, and respect the do_POST ladder-order hazard
(first-match-wins `startswith` — misordering is a silent misroute).

### POST-shaped reads

`/ui/similar` and `/ui/joystick*` are POST-only-because-they-carry-a-body;
they mutate nothing. Recorded exception. A new read that needs a body should
first try to be a view with query params.

## The gate (SPEC_1 — identity is decided in ONE place)

`gate_userid_actor(request) -> UserIdActor(user_id, actor)` or raises.

- **Every request under `/ui/*` passes it** — one hoisted check in do_GET, one
  ahead of the do_POST ladder, plus `_send_file` for pages. New routes under
  `/ui/*` are gated by construction; you cannot forget.
- **actor comes from the ENTRY SURFACE** (cosee's client marker → `familiar`;
  browser → `human`), NEVER from the request body. *Any* body field that
  decides whose action this is — `actor`, `role`, `touched_by`, `source`,
  `reviewer`, or a future alias — is an **actor-in-disguise** (squad-law) and
  belongs to the gate. Ask: "does this field attribute the action to a hand?"
- **Credential carriers** (all inside the gate — never thread them elsewhere):
  `X-Copia-Token` header (fetch shim, cosee) · `?token=` query (EventSource,
  the front door) · `copia_session` cookie (set at page serve; rides `<img>`,
  fetch, and SSE automatically).
- **WHY:** web-day swaps the gate's BODY (token check → session lookup) and
  nothing else moves. Zero call sites change between laptop and cloud.
- The 403 SHAPE is decided in `_gate()` alone: browsers get the lock page,
  API callers get JSON. Don't hand-roll 403s.

## Serving pages and assets

- HTML pages go through `_send_file` — the ONE html path: gate → token
  injection (fetch shim) → CSP nonce → Set-Cookie → no-store. A page served
  any other way is a bug (the canvas/cora fallthrough taught us this).
- New page = a route under `/ui/<name>` calling `_send_file`, plus the file in
  `web/`. Static assets need no route: `/ui/<asset>` falls through to `web/`.
- CSP is `default-src 'self'` with nonce-locked scripts: no external hosts,
  no inline `on*=` handlers, ever. If a page needs a library, it ships in
  `web/`.

## Protocols that must be observed (the short law list)

1. **Verify red-then-green.** A check that can't go red is a null signal.
   State what you watched fail before you report it passing.
2. **Playwright is the UI verify.** curl is structurally blind to JS death.
   Any served-page change gets a headless drive (pageerror + console + DOM
   asserts) before "done".
3. **One commit per verified step** (plain `git commit`, no co-author line).
   Nothing half-done. Docs go in `docs/` as `YYYY_MM_DD_ALL_CAPS.md`.
4. **Declare once, no aliases.** A path/name/config key is declared in ONE
   place and imported (e.g. `config.session_token_path()`). Two copies is a
   future drift bug.
5. **Actor vocabulary is `human` / `familiar`** — never a personal name, in
   code or stored data (see `IMPORTANT_BEFORE_ANYTHING_ELSE...md` at root).
6. **Pool CID → panId is coming** (Pan/Syrinx). Any code you touch that
   reads/threads a cid gets a breadcrumb:
   `TODO: will need to be updated when Pool CID -> panId`.
7. **The tee is sacred.** Anything on the shared surface (pairSEE, hooks,
   panels) renders the LITERAL payload, byte-identical for both hands — never
   a summary of it, never a fork of it.
8. **Structural, not remembered.** If a rule matters, encode it (a guard, a
   registry, a choke point, a config key). "Works until someone forgets" is
   the tell that it's built wrong.
9. **Sweep ALL callers when a route changes** — including other repos (soul
   hooks, kits) and extensionless scripts. A fail-soft client dies silently;
   grep wider than the repo you're standing in.

## Backends (what the server is a CLIENT of)

- **Pool: only through the Door** (`copia.lib.pooldoor`), which serves
  results/bytes, never filesystem paths. Enqueues go through
  `copia.lib.poolqueue` producers — the Rust worker is the ONE render caller.
- **OpenIris: only through the passthrough catalog** (the choke-collar: copia
  reads `sd-models`, never touches `/options` — "using copia" must never mean
  "reconfigured the render server").
- Deployment knobs (`bind_host`, `tls_cert`, `tls_key`) live in
  `~/.config/copia/machine_config.json` — config, never a code fork.
