# Spec 3 — Repo structure: server vs lib vs web

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** ✅ **BUILT** (Day 107; copia `6f66a92`). `server/`+`lib/`+`web/` landed as
specced (62 renames); the import guard is `tests/test_import_guard.py` (ast-walk, verified
red-then-green); `coquette --dry-run` fired with the server killed — acceptance test #1's
receipt. One naming note: the static home is repo-root `web/` (was repo-root `ui/`), not
inside `src/copia/` — it's data the server serves, not package code.
**Related:** `2026_07_13_ARCHITECTURE_SPECS_INDEX.md`; seam-map acceptance test #1;
`../2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` (Door → "Door-thing": separate opt-in
install, identical query interface).

_Rob's rule: code that requires the CoPIA server RUNNING must be separated, by folder, from
code that does not — and the static UI files get their own folder distinct from server code._

**Door-thing note (per the decomposition doc):** the "Door" is becoming the **Door-thing** —
a separate opt-in install exposing the identical query interface (SPARQL + embeddings). This
spec's `lib/` "Door client" modules address that interface; whether it's Pool-local today or
a separate install tomorrow is behind the client, unchanged. The "serve results/bytes, not
paths" discipline holds identically.

## The three homes

```
src/copia/
  server/    ← needs the CoPIA server process. imports may reach anywhere.
  lib/       ← standalone. Door/store clients, pure libs. NO server dependency.
  web/       ← static UI files (was ui/). served BY server/, but not code.
```

The hard rule, enforced (not remembered):

> **`lib/` may NOT import `server/`.** A module in `lib/` must be importable and runnable
> with the CoPIA server dead. Verified by an import guard (below) that goes RED on violation.

`server/` may import `lib/` freely (the server is built ON the libraries). The dependency
arrow points ONE way: `server → lib`. `web/` is data, imports nothing.

## Which existing module goes where (from the live dependency trace, Day 103)

**`lib/` — standalone (server dead → still works):**
- `poolqueue/` (producers + client) — enqueues to the Door over HTTP. coquette's backbone.
- `pooldoor/` — the Door query client.
- `flows/` (drift, orbit, fireworks) — Door clients.
- `moment.py`, `retrieval.py`, `sqlstore/` — Door/store clients.
- `controls/`, `hookcomposer/` — pure libraries (the server imports them; they don't need it).
- `config.py`, `resolve.py`, `prompt_compose.py`, `ontology.py`, `substrate.py`, `base.py` — pure libs.
- `cli/coquette.py` — talks to the Door, not the server → standalone. **Lives in `lib/` side.**

**`server/` — needs the CoPIA server running:**
- `api/server.py` — IS the server.
- `cli/cosee.py` — POSTs to the server's routes; server dead → cosee dead.
- the `authorize()` gate (Spec 1), the control/panel brokers.

**`web/` — static UI (rename of today's `ui/`):**
- `copia.html`, `weave.html`, `gallery.html`, `similar/`, `joystick/`, css/js/assets.

## The import guard (the red-capable check)

A test / CI check that fails if any `lib/` module imports from `server/`:

```
for module under src/copia/lib/:
    for each import in module:
        assert not import.startswith("copia.server")   # RED on violation
```

This is the structural-not-remembered enforcement: the boundary can't rot silently, because
a violating import turns the check red. (A check that can't go red is a null signal — this
one goes red exactly when the boundary is crossed.)

## Why coquette in `lib/` proves the design

coquette runs with the CoPIA server completely dead — it needs only the Door (`:8424`).
Verified Day 103 (`poolqueue/client.py` line 1: "the ONE HTTP enqueue against the Pool
Door"). Putting it in `lib/` and having the guard PASS is the proof that the standalone
tier is real, not aspirational.

**This IS the receipt for seam-map acceptance test #1** ("conversational renders run with
the CoPIA UI dead"). The render enqueue path (`poolqueue` → Door-thing) lives entirely in
`lib/`, with zero `server/` dependency — so killing the CoPIA server cannot stop a render.
The verify step (Spec 4, step 6) fires `coquette --dry-run` with the CoPIA server process
killed; a landed green there is the attached proof test #1 asks for.

## The web-day payoff

`lib/` is the tier that a *future non-CoPIA consumer* (the Subtexture-Door era) can depend
on without dragging the server in. When enqueue/Door-client code needs to become a shared
package pulled OUT of copia (same extraction as the Door leaving Pool), `lib/` is already
the clean, server-free unit to lift. The reorg now IS the pre-work for that extraction.

## Migration note

This is a mechanical file-move + import-rewrite across the repo. Big blast radius, low
conceptual risk. Sequenced LAST in the implementation plan (Spec 4) so the security seams
land first and nothing leaks while files shuffle.
