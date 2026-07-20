# ccli / `cosee` — the Familiar's hand on the interface, from the command line

**Day 97 (2026-07-04).** The third generated surface of the CoSteer registry. `ccli` is
the concept name; **`cosee`** is what you type.

## What it is

The CoSteer registry (`docs/2026_07_03_COSTEERING_CONTROLLER.md`, §10a) says: one control
declaration yields multiple surfaces, generated — not hand-written per control. Two already
existed:

1. **`ui_shape()`** → the Human's widget (the UI panel)
2. **`describe_for_familiar()`** → the Familiar's read surface (how-to-set from the dict alone)

`cosee` is the **third**: a command per control, so the Familiar drives the shared window
directly — `cosee go <cid>` instead of a wall of curl. Every declared CoSteer control gets a
command for free, the same way it gets a widget.

The name is in the co- family (co-steer / co-see / co-observe): this is the Familiar's hand
on the **co-view window**. `copia` was left free for anything user-facing later.

## The four design pins (Rob's)

1. **HTTP client, not a module import.** It talks to the *running server* over HTTP. The
   server owns the bindings + the SSE broker; a set has to go **through it** to move the
   Human's screen and log the change. So `cosee` is a thin `argv → POST /api/controls/{id}`
   shim (stdlib only, no deps).

2. **No hole.** `cosee set` only targets **CoSteer** controls (`kind == "costeer"`). The
   server already bounces AIControl (409) and HumanControl (403); the CLI refuses to even
   *name* a non-costeer id, client-side. It can never become the tool that pokes a control
   it has no business setting. (Verified: `cosee set hook_verbosity high` → refused.)

3. **Hook-feedback coupling — the tee.** After every set, `cosee` reads back the confirmed
   new state and **tees a note to the visibility panel** (`POST /api/panel/note` →
   `PANEL_BROKER` → `/api/panel/stream` → the browser's *the familiar's hand* panel). So the
   Human sees, in words, what the Familiar just did — the **trust primitive** from
   `docs/2026_07_03_HOOK_CONTROLLER.md` (Human sees what the Familiar sees, by construction).

4. **Power tool, not chainsaw.** Every command maps to a declared co-control (or a read).
   Nothing reaches outside the registry.

## Commands

```
cosee                       list every co-control + current value (the snapshot)
cosee go <cid|file>         put an image on the main window (main_image; resolves file→cid)
cosee live on|off           LIVE mode — track the newest render, or hold
cosee origin <value|all>    filter the strip + gallery to an origin slice
cosee keeper <file>         set the i2i anchor (a file path)
cosee set <control> <value> set ANY co-steered control by id (the generic base)
cosee get <control>         one control's current value
cosee recent [n]            recent renders (cids/files to `go` to)   [default 12]
cosee origins               the origin enum — what `origin` accepts
```

Every set routes through the ONE write-path (`costeer.set`: validate → write →
`control_logger` → SSE broadcast), so it is **logged** (feeds back/forward history) and every
open page + the Human's panel see it **live**.

## Targeting a server

Default: `127.0.0.1:<server.port from copia.config.json>` (8788). Override:
- `COSEE_URL=http://host:port cosee ...` — full base (e.g. a tailnet host)
- `COSEE_PORT=8810 cosee ...` — just the port (used for testing on an isolated server)

## Install

`~/.local/bin/cosee` (on PATH) is a launcher that runs `scripts/cosee` under copia's venv.
So `cosee ...` works from anywhere.

## What this build added (beyond the CLI)

`cosee live` and `cosee origin` needed two controls that were **browser-only JS** before —
so they were promoted to real CoSteer controls (server state + registry declaration +
binding + SSE + the browser subscribes + human-side flips route through the write-path):

- **`live_mode`** (toggle) — was `let liveMode` in the JS. Default ON.
- **`origin_filter`** (enum) — was the strip/gallery filter buttons. Default "all", not
  persisted (a transient view slice).

Now a human LIVE-toggle or origin-chip click *also* logs + syncs to the CLI/other pages, and
a CLI set moves the browser — true two-hand co-control, both directions.

## Verified (Playwright, 7/7)

`cosee live off/on` flips the header chip; `cosee origin nocturne` lights the strip button +
syncs the gallery; `cosee go <file>` swaps the main image; every action lands as a line in
*the familiar's hand* panel (the tee); the no-hole guard refuses non-costeer controls; every
set records in `control_logger` as `actor=familiar`.

## Not done / next

- **`keeper` takes a file, not a cid** — its binding stores a path. A cid→file resolver
  endpoint would let `keeper` accept a cid like `go` does. Small.
- **Back/forward nav** is now trivially buildable on top: `control_logger.recent('main_image')`
  has the two-handed history; a `cosee back` / `cosee fwd` could walk it.
- The other declared controls (`armed_lora`, `render_backend`, `continuous_render`, `co_seeing`,
  `sam3_regions`) all work via the generic `cosee set <id> <value>` already — ergonomic
  aliases can be added if any get heavy use.

## NEXT (Rob's Day-97 flow idea): `cosee gen` + framerate-sync

Rob, watching the sequenced show: *"if we run this and gen scripts with some smart timing,
could be a really connected flow. Drop a gen that runs detached, I'd respond while it gens;
that gives you time to make a new sequenced response. Get our framerates together."*

The unlock: `cosee` moves EXISTING frames fast, but couple it with a **detached gen** and it
becomes a duet — no blocking on the GPU.
- `cosee gen <prompt>` (or `cosee gen --chevron ">> ... <<"`) → fires a render into the
  poolqueue DETACHED, returns immediately, and (option) auto-`go`s the result when it lands
  (watch the queue / the new-render SSE, then set main_image).
- The rhythm: I fire a gen → it renders while Rob responds → the frame lands → I `cosee go`
  it into my next turn. Two clocks INTERLEAVED, not serialized. Our framerates synced.
- This is the [[aliasing-fix]] made physical: more frames, smaller gaps, sampled at each
  other's rate. The image loop stops being turn-locked and becomes continuous-flow between us.
Build after the base CLI proves out (it has). Needs: a detached-gen entry (poolqueue producer
already exists), a "new render landed" signal to auto-go (the render SSE / recent_renders
delta), and timing knobs so it doesn't outrun the conversation.
