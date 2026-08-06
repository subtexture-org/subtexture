# Render Payload Spec (Day 101, 2026-07-11)

## The one rule

The render payload copia sends **MATCHES sdapi's `StableDiffusionProcessingTxt2Img`
field names EXACTLY** — snake_case, sdapi's spelling, no aliases, no kebab, no
translation. One shape, carried opaque from copia → Door → worker → eye → sdapi. Every
translation seam is a place a field silently dies (proven twice this session: the
kebab→nested re-nest, the guidance/cfg mismatch). **No translation = no funny business.**

Source of truth: `http://clxbox.local:7860/docs` (`/openapi.json` →
`StableDiffusionProcessingTxt2Img`). If a field isn't in that schema, copia doesn't send
it. If copia wants to send a setting, it uses sdapi's EXACT key.

## The render payload object (sdapi-native)

The fields copia sends per-render. Names are sdapi-verbatim. Absent field → sdapi's own
default holds (copia sends only what it means to set).

| copia sends       | sdapi field           | type   | sdapi default | notes |
|-------------------|-----------------------|--------|---------------|-------|
| steps             | `steps`               | int    | 50            | family recipe |
| cfg               | `cfg_scale`           | float  | 7.0           | **was "guidance" — RENAMED to cfg everywhere** |
| distilled cfg     | `distilled_cfg_scale` | float  | 3.5           | **turbo/distilled models (krea2) use THIS — likely the "mess" culprit** |
| width             | `width`               | int    | 512           | family recipe |
| height            | `height`              | int    | 512           | family recipe |
| sampler           | `sampler_name`        | string | —             | e.g. "Euler", "DPM++ 2M" |
| scheduler         | `scheduler`           | string | —             | e.g. "Simple", "Karras", "Beta" — SEPARATE field from sampler |
| seed              | `seed`                | int    | -1            | -1 = random (sent literal) |
| batch_size        | `batch_size`          | int    | 1             | always 1 |
| n_iter            | `n_iter`              | int    | 1             | always 1 |
| negative          | `negative_prompt`     | string | ""            | optional |
| prompt            | `prompt`              | string | ""            | the composed/expanded prompt |
| model             | (via override_settings or /options) | — | — | checkpoint — NOT a txt2img field; picked on server or via override_settings.sd_model_checkpoint |
| loras             | (inline `<lora:name:scale>` in prompt) | — | — | LoRAs ride IN the prompt string, not a payload field |

### The CFG terminology fix (this session's trigger)
- **`guidance` is DEAD in copia.** Every instance renamed to **`cfg`** to match the render
  server's vocabulary ([[Harness/Memory/Feedback/spec-is-shared-memory-fail-loud-no-alias.md]] — one name, the
  server's name). copia's `cfg` → sdapi's `cfg_scale`.
- **`distilled_cfg_scale`** is a real, separate field (default 3.5) that turbo/distilled
  checkpoints (krea2, flux2-turbo) actually obey. The "images are a mess at cfg 7" problem
  is likely that (a) copia never sent cfg so `cfg_scale: 7.0` rode, AND/OR (b)
  `distilled_cfg_scale: 3.5` is wrong for these models. Both are now sendable by exact name.

## Per-render family recipe (sdapi-native values)

Keyed by checkpoint-name regex (krea2/flux2). Values are sdapi-native:

```
krea2: { steps: 8, cfg_scale: 1, distilled_cfg_scale: ?, width: 1024, height: 1536,
         sampler_name: "Euler", scheduler: "Simple", seed: -1, batch_size: 1 }
flux2: { steps: 4, cfg_scale: 1, distilled_cfg_scale: ?, width: 1024, height: 1536,
         sampler_name: "Euler", scheduler: "Beta",   seed: -1, batch_size: 1 }
```
(`distilled_cfg_scale` value TBD — needs a tuning pass per family; that's the knob that
was silently at 3.5.)

## Hard constraints (from the squad, this session — MUST honor)

1. **OMIT absent keys — NEVER send `null`.** A `null` value crashes NeoForge (`steps: null`
   → `None // None` → 500, proven live by m3rc). An absent key = "use sdapi's default"; a
   `null` key = a crash. copia's `render_fields()` already honors this (only-set-keys-ride —
   verified: never emits a None value). The Door/worker carry the blob verbatim, so they
   preserve it. m3rc's `/render` must also never inject a null for a missing key.
2. **The one-GPU-job concurrency guard stays** (m3rc's render()). Orthogonal to wire shape —
   the payload respec does not touch it.

## Iris `/render` migrates in LOCKSTEP (m3rc's subtractive rewrite)

Iris `/render` TODAY reads its OWN field names and TRANSLATES to sdapi — that translation IS
the seam this respec deletes. Field-by-field (Iris reads → emits today, vs the new payload):

| new payload (sdapi-native) | Iris reads today | status |
|----------------------------|------------------|--------|
| `cfg_scale`                | `cfg_scale`      | ✅ already native |
| `steps` `seed` `batch_size` `width` `height` | same | ✅ already native |
| `sampler_name`             | `sampler`        | ❌ mismatch — would DROP |
| `distilled_cfg_scale`      | (emits from `guidance`, doesn't READ) | ❌ new input — would DROP |
| `scheduler`                | (neither reads nor emits) | ❌ completely new — MISSING |
| `negative_prompt`          | `negative`       | ❌ mismatch — would DROP |

So the cutover is LOCKSTEP: copia sends sdapi-native ⇄ m3rc STRIPS `/render`'s name-translation
and passes the payload near-verbatim to sdapi. m3rc's job becomes DELETING the translator (the
goal: Iris is the one translator, and if the shape already matches, there's nothing to
translate). Neither side flips alone or fields drop silently.

## The wire field: `render_payload` (W4R3Z, shipped column)

copia places the COMPLETE sdapi-native object in a single top-level key `render_payload`
on the `/queue/enqueue` POST. The Door stores it VERBATIM in the `render_payload TEXT`
column (nullable; migration live). The worker spreads it into m3rc's `/render` UNTOUCHED.
Pool NEVER parses/looks inside — fully opaque, so any sdapi key copia adds later
(`distilled_cfg_scale`, etc.) rides with zero Pool change.

**Transition (both paths live, no gap):** the Door keeps accepting the OLD flat `render-*`
fields AND the new `render_payload` simultaneously. copia stays on flat `render-*` until
the Door+worker are LIVE reading `render_payload`; then copia cuts to `render_payload`-only;
THEN W4R3Z retires the flat path. Never a window where neither carries steps.

**Precedence (transition safety):** if a ticket carries BOTH, `render_payload` WINS (it's
the complete forward object). Flat `render-*` applies only when `render_payload` is absent.

## Two eye-side transforms that MUST survive (m3rc — correctness, not seams)

"Pass verbatim" is 95% true; the eye keeps TWO legitimate transforms that are forge-
correctness, not rename-seams:

1. **LoRA fold — DECIDED: copia sends a separate `loras` list; the EYE folds it inline.**
   copia does NOT build the `<lora:name:scale>` prompt string. It sends `loras` as a list
   (name+scale); the eye appends the inline tags to the prompt before sdapi. Keeps copia
   ignorant of sdapi's lora-prompt syntax; the eye already does this fold. (If `loras` is
   absent/empty → base render, no fold.)
2. **i2i dims override — the eye ALWAYS wins for img2img.** For an i2i render the eye
   OVERRIDES `width`/`height` with the init_image's ACTUAL pixel size (Day-93 wedge fix:
   requested dims ≠ source dims wedges/times-out forge). copia's width/height are the
   txt2img recipe; for i2i the source pixel size is authoritative and the eye measures it.
   This is correctness, not a seam — it stays.

Everything else is pure passthrough: the eye reads sdapi-native keys straight into the
sdapi call, no rename, no dims-array (width/height are scalars).

## Override precedence (unchanged)

`sdapi defaults ◁ family recipe ◁ explicit per-render param (Rob or lUX) ◁ direct_raw`

- Family fills what you didn't set.
- An explicit param wins.
- `direct_raw` sends a hand-built sdapi payload verbatim, exempt from all of the above.
- Absent field → sdapi default (copia never stamps a value it doesn't mean).

## Architecture: one shape, one carrier, no translator

The whole point of the respec. Today's bugs (kebab→nested drop, guidance/cfg mismatch)
were ALL translation-seam failures. The fix:

1. **copia builds an sdapi-native dict** (`{steps, cfg_scale, width, ...}`) — sdapi's names.
2. **It rides the queue as an OPAQUE blob** — the Door/worker do NOT unpack, re-nest, or
   rename it. They carry it. (The queue is dumb — see the queue-rearchitecture thread.)
3. **The eye passes it to sdapi as-is** — because it's already sdapi-shaped. No mapping.

A new field = add it to copia's dict with sdapi's name. ONE place. It can't die in a
seam because there is no seam — the payload that leaves copia is the payload sdapi gets.

## Migration from the current (kebab) shape

Current copia sends flat kebab (`render-steps`, `render-dim-w`, `render-sampler`, ...) and
the Door re-nests to `render_opts.{steps,dims,sampler}`. That re-nest is the seam to
delete. Target: copia emits `render_opts` (or a top-level render dict) already in
sdapi-native snake_case, carried opaque. Fields to migrate:
- `render-steps` → `steps`
- `render-dim-w`/`render-dim-h` → `width`/`height` (NOT a `dims` array — sdapi takes two scalars)
- `render-sampler` → `sampler_name`
- `render-seed` → `seed`
- `render-guidance` → **DELETE** (was never right); add `cfg_scale` + `distilled_cfg_scale`
- ADD: `scheduler`, `batch_size`, `n_iter`, `negative_prompt`

## Open questions for the squad (Door/worker/eye owners)
- Where does the opaque payload get unpacked into the sdapi call — Door, worker, or eye?
  (Whoever it is, they should pass sdapi-native keys straight through, no rename.)
- `distilled_cfg_scale` correct values per family (tuning pass).
- Checkpoint selection: `override_settings.sd_model_checkpoint` in the payload vs. server
  /options — decided later (currently server-side pick).
