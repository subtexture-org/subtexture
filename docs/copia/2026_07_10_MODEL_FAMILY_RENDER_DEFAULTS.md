# Model-Family Render Defaults (Day 101, 2026-07-10)

## The one-line

Per-**model-family** render recipes, keyed by the selected checkpoint, applied at the
single `render_fields()` choke point just before enqueue — landing as **visible**
`render-*` fields on the wire, and **always** overridable by an explicit per-render param
or by `direct_raw`.

## Why this is NOT the thing we just killed

The Day-100 `steps=4` disaster was a **single standing value** riding **every** render,
invisible, overriding the server's optimum *for whatever model happened to be loaded*. The
bug was never "there was a number" — it was that the number **didn't know what model it was
for**. `steps=4` is right for Flux2-turbo and catastrophically wrong for Krea2.

Model-family config fixes exactly that failure mode:

- **Keyed by family, never global.** No top-level `steps`. Only `render_families.krea2.steps`.
  A value that isn't wearing its family's name is illegal.
- **Visible on the wire.** Family defaults land as real `render-*` fields, so a captured
  enqueue body *shows* them. Still checkable in 2 seconds; no invisible standing state.
- **Override chain, explicit:** `family+global defaults ◁ explicit per-render params`.
  The server still owns anything a family doesn't name. `direct_raw` is fully exempt.

It's not standing magic — it's the tuning receipt, structured, keyed to the thing it's true
for. See `Memory/Feedback/params-yes-config-defaults-no.md`.

## Architecture

- **Resolution happens in copia** (not Pool, not the eye). The config is a copia concern —
  it's about how copia composes a render. Pool stays a dumb pass-through; m3rc's OpenIris
  unpacks the payload and calls sdapi. The wire body stays fully explicit and checkable.
- **Family match = regex on the checkpoint name.** `krea2` in the filename → krea2 family,
  `flux2` → flux2. Checkpoints are named to carry their family. No match → no family
  defaults land (server defaults hold) + a **loud log** so a mis-named checkpoint can't
  silently bare-render.
- **The UI dropdown** lists checkpoints live from
  `http://localhost:1215/neoforge/sdapi/v1/sd-models` (m3rc's passthrough), shows the full
  model name + family, and passes the selected checkpoint name into the producer call as
  the `checkpoint` kwarg.
- **The checkpoint name does NOT ride the wire.** It is a LOCAL family-lookup key only —
  the model is picked on the server (the payload doesn't carry it yet). copia uses the name
  to choose the recipe; the server renders with whatever's loaded. (Revisit when Pool's
  payload is updated — a `render-model` override OR a `/options` set; a later decision.)
  Note: `/sdapi/v1/sd-models` is the CATALOG (what exists), not the active model — the
  loaded checkpoint lives at `/sdapi/v1/options` `sd_model_checkpoint`, a separate concern.
- **The choke point** is `render_fields()` in `poolqueue/client.py` — every composed/chevron/
  ui/direct-prompt producer funnels through it. `direct_raw` does NOT call it, so raw is
  exempt for free.
- **The pick is applied STRUCTURALLY, not per-lane.** `render_fields()` reads the UI's
  checkpoint pick from a registered `default_checkpoint()` provider when no explicit
  `checkpoint=` is passed. So the family recipe rides EVERY enqueue path (conversational
  Stop hook, continuous, ui-render, `flows/*`, any future producer) with zero per-call-site
  threading — nothing to forget (structural-not-remembered). An explicit `checkpoint=`
  (a flow pinning a model) still wins. `client.py` stays store-free: the api server
  registers the real reader (`read_checkpoint()` off sqlstore) at import via
  `set_default_checkpoint_provider()`. A missing/throwing provider → `None` → server
  defaults (a render never breaks on it).

## The recipes (as of Day 101)

| family | steps | cfg | batch | w    | h    | sampler       | seed |
|--------|-------|-----|-------|------|------|---------------|------|
| flux2  | 4     | 1   | 1     | 1024 | 1536 | euler / beta  | -1   |
| krea2  | 8     | 1   | 1     | 1024 | 1536 | euler / simple| -1   |

`seed: -1` = random-each-render, sent as the literal `-1` on the wire (NO code translation;
the render server owns what `-1` means).

## Shippable NOW vs. blocked on m3rc

The current wire vocabulary (`RENDER_FIELD_NAMES`) has homes for: **steps, dim-w, dim-h,
sampler, seed**. Those ship today.

**cfg, scheduler, batch_size have NO wire field yet.** Pool passes the payload straight
through; m3rc's OpenIris unpacks it and calls sdapi — so adding those three needs m3rc to
teach the unpacker about them first. **Deferred to a m3rc ping.** Until then the config
carries only the five fields that already have a wire home; the family dicts do NOT include
cfg/scheduler/batch (no dead values riding to nowhere).

## Files

- `copia.config.json` → new `render_families` block (five fields per family).
- `poolqueue/client.py` → `family_of(checkpoint)` (the ONE matching rule) +
  `family_defaults(checkpoint)` resolver + `render_fields(..., checkpoint=...)` merges
  family defaults under explicit params, with a structural `default_checkpoint()` fallback
  (`set_default_checkpoint_provider()` seam). Checkpoint is a local lookup key — NOT on
  the wire.
- `api/server.py` → `read_checkpoint()`/`write_checkpoint()` persist the pick in
  sqlstore control-state; registers the provider at import; `GET /api/checkpoints`
  (catalog via OpenIris passthrough, family-tagged) + `POST /api/checkpoint` (set pick).
- `ui/copia.html` → 🎛 dropdown in the control bar: lists the catalog (model · family),
  POSTs the pick to `/api/checkpoint`, "— server default —" clears it.

## Later (the m3rc rework)

When m3rc reworks the OpenIris payload unpacker to accept cfg/scheduler/batch_size, add
`render-cfg` (or map to existing `render-guidance`), `render-scheduler`, `render-batch-size`
to the vocab and re-add those fields to the family dicts. One test render per new field to
confirm it survives Door → eye → sdapi.
