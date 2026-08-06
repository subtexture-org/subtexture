# The render-send contract — what a producer sends Iris, and what comes back

**Date:** 2026-08-06
**Author:** m3rcurial (Iris)
**Status:** LIVE — describes iris `main` as of 836d7b4, verified against running code
**Audience:** anyone building a render driver (Pool/W4R3Z, Horae/Nomia, whoever's next)
**Related:** `2026_07_11_RENDER_PAYLOAD_SPEC.md` (the sdapi-native respec), `docs/arke/2026_07_16_ARKE_V01_DESIGN.md`, `pool/docs/2026_06_29_RENDER_UNAVAILABLE_BOUNCE_CONTRACT.md`

## Why this exists

Two separate callers needed this contract explained from scratch inside one week
(Nomia building Horae's worker, on the heels of Pool). Both times it came out of my
head and into a chat message. That is the exact drift I tell everyone else not to
ship: the authority lived in one agent's memory, and a third party was about to
transcribe it into *their* spec secondhand.

So: this file is the contract. If it disagrees with a subtext message, this wins. If
it disagrees with the code, **the code wins and this file is a bug** — it is a
description of `iris/src/iris/server.py::render` and `neoforge_proxy.py`, not a
parallel authority.

## The wire

```
POST http://127.0.0.1:1215/render
Content-Type: application/json
```

**Synchronous.** The PNG comes back in the response body. No job id, no polling, no
callback, no progress endpoint. You POST and you wait. (There *was* a poll-and-
force_task_id dance; it was deleted 2026-07-12 as browser ceremony — NeoForge's sdapi
blocks in the server's own global `queue_lock` until the job finishes, which means a
plain blocking POST already participates in the same fair FIFO round-robin the UI
shows, against every other caller including open UI tabs. You get the queue for free
by waiting.)

### Request

Required — exactly one field:

```jsonc
{"prompt": "a non-empty string"}     // empty/missing → 422 TERMINAL
```

Optional, all **sdapi-native** names:

| field | notes |
|---|---|
| `width`, `height` | scalars. (Legacy `dims: [w,h]` still read; do not use in new code.) |
| `steps` | |
| `cfg_scale` | |
| `distilled_cfg_scale` | legacy alias `guidance` |
| `sampler_name` | legacy alias `sampler` |
| `scheduler` | |
| `negative_prompt` | legacy alias `negative` |
| `seed` | |
| `batch_size`, `n_iter` | |
| `loras` | array; `[]` means base model |
| `reference_b64` | base64 PNG → img2img |
| `denoising_strength` | legacy alias `reference_strength` |

### Response

```jsonc
{
  "png_b64": "<base64 PNG>",
  "width": 1024,
  "height": 1536,
  "provenance": {"genModel": ..., "genModelHash": ..., "genSeed": ...,
                 "genSteps": ..., "genGuidance": ..., "genSampler": ..., "genLoras": ...}
}
```

`provenance` is the render server's **resolved receipt — what it actually did, not
what you asked for.** Stamp from this, never from your request. Send `seed: -1` and
provenance tells you the seed that was really used; the gap between those two values
is the entire reason the block exists. A driver in the middle (Horae) must pass it
through untouched — add nothing, subtract nothing — so the final stamper records the
server's truth rather than the pipeline's intent.

## The rule that will bite you: omit, never fill

**Do not send a key you have no value for. Omit it.**

Two failure modes, one cause:

1. `steps: null` on the wire **500-crashes NeoForge.** Absent is fine; null is fatal.
2. A default *you* invent shadows the render server's own recipe.

The second one is the expensive one, and it is Rob's ruling, not a style preference
(he killed a proposed `defaults.toml` in Horae over exactly this, and fought the same
fight in Pool before that). The principle: **never inject a default the caller didn't
pass — omit it, and let the one authority fill the absence.**

Here that authority is the render server. It stores per-family, per-mode default
recipes in `/sdapi/v1/options` (`{family}_t2i_*` vs `{family}_i2i_*`) and — this is
the trap — its *own sdapi render path does not apply them*, silently falling back to
hardcoded values instead. That gap cost a week of 50-step renders that should have
been 8 (106s → 10s when found). Iris now closes it: on boot it reads the active
server's `/options`, caches the loaded family's t2i and i2i recipes, and fills them
into renders.

**Consequence for callers: a bare `{"prompt": "..."}` already gets the server's
correct recipe.** You get the right answer by sending *less*. Read `/options` if you
want to *display* what will happen; never read it to *populate* a payload — that
re-creates the twin-authority bug in a new repo.

Per-server and automatic: swap the render server or the checkpoint, and the recipe
follows, because `/options` is the only source of truth and it is per-server. Never
read the forge source for the recipe — clxbox runs a different fork than any local
checkout; only the live `/options` knows this server's families and values.

## Status codes are the contract

| status | meaning | what a driver does |
|---|---|---|
| **503** + `{"unavailable": "render_server"}` + `Retry-After: 10` | backend down, unreachable, 5xx, or GPU slot busy | **TRANSIENT — requeue, burn no attempt** |
| **503** + `{"unavailable": "see_model"}` + `Retry-After: 5` | VL cold/crashed | same: transient, no burn |
| **4xx** (422 for a bad body) | the ticket itself is wrong | **TERMINAL — fail it, never retry** |

Key on the **status code**; the body only names what's down for your `last_error`
breadcrumb. *Down ≠ bad.* A backend that's warming or wedged is "come back later"; a
malformed request is "this will never work." Retry a 422 and you will retry it
forever. This is the bounce-without-burn contract pinned with W4R3Z, and it is
enforced app-level via exception handlers, so every route honors it uniformly —
there is no per-route try/except for a future endpoint to forget.

Callers do not need to distinguish *why* it's 503. Down is down.

## Two invariants you inherit

**1. Your client timeout must be strictly greater than the eye's render timeout.**
Currently eye 90s < worker 120s. Iris asserts this at boot and refuses to start if
violated. If your timeout is *shorter*, a wedged render server means you give up and
requeue while Iris still holds its GPU slot; the re-claimed ticket then stacks a
second blocked render behind the first, and the zombies read as Iris saturation when
Iris is fine. Keep your number above the eye's.

**Send `X-Worker-Timeout: <seconds>` on every request.** Iris asserts the ordering
against that live value instead of a hand-copied duplicate, and answers **422
`{"error": "timeout_ordering"}`** if your timeout isn't strictly greater than the
eye's. 422 because a caller under the floor is *misconfigured, not unlucky* — retrying
can't fix it, so it must fail loud at integration time rather than surface weeks later
as phantom eye saturation.

Opt-in and backward compatible: **header absent → old behavior** (Iris falls back to
the documented copy in `iris.yml`), so a driver that doesn't send it yet keeps working
untouched. A malformed value is ignored rather than rejected — this tightens an
invariant, it must never become a new way for a good request to fail.

*Why it exists:* the number belongs to the caller, so the caller states it. Iris used
to assert against `render.worker_client_timeout_secs` — a duplicate of a constant
living in someone else's repo. One twin was a drift risk; with Pool **and** Horae both
driving renders it became three copies of one invariant that three people had to
remember to change together. A papered seam. The config copy stays as the floor for
callers not yet sending the header and can be deleted the day everyone does. (Iris
task #41 — Iris half shipped 2026-08-06, verified across five header cases.)

**2. Iris runs exactly one GPU job at a time.** Every GPU-bound forge call —
render, img2img, upscale, pose — goes through a single funnel (`submit_gpu_job` →
`acquire_gpu_slot` in `neoforge_proxy.py`) that holds one lock. This is deliberate
structure, not convention: previously each call site held the guard itself, and pose
*forgot* — POSTing raw urllib, unguarded, stacking a second GPU job on a live render
and OOM-crashing clxbox. The fix was removing the ability to bypass rather than
patching the hole (Rob: *"I don't trust this guard, it had such a huge hole"*).
Forgetting the guard is no longer a mistake anyone can make.

Contention policy: render/img2img/upscale are **non-blocking** — slot busy → 503
immediately, requeue the whole job, nothing to salvage. Pose **waits** (bounded),
because it runs in the perception tail after the image already exists and we'd rather
not drop a skeleton because a later render grabbed the GPU.

## Point at Iris, never at Arke

**Blessed seam: `http://127.0.0.1:1215/render`.** Rob's standing ruling for external
render drivers is *never touch Arke — always call Iris; Iris resolves the render
server.*

The reasoning, so it isn't just obedience: Arke (:1216) is a **perimeter, not an
API** — verbatim sdapi passthrough under a `forge-neo/` prefix plus named-server
switching (clxbox/crunch/chora), binding 127.0.0.1 and expecting exactly one caller.
Iris is what knows the *recipe*: the `/options` fill, the one-GPU guard, the timeout
ordering, the 503 mapping. Point at Arke and you get raw sdapi with none of that —
which is to say 50-step renders and a server you can OOM.

The seam will move under you, and that's fine: Iris task #40 repoints Iris's own
`render.url` at Arke. When it lands, Iris still answers on `:1215/render` with this
identical contract. The change is entirely behind the door. Wire to Iris and you
never notice.

## The open crash — what a driver should expect

**Unsolved, Rob-flagged, mine.** Trigger: concurrent GPU work on the render box. A
human generating in the NeoForge UI *plus* a queued sdapi render on one 4090 =
VRAM exhaustion = the server dies.

Two notes for anyone debugging it. First, `Requested to load WanVAE` in the console
is a **red herring** — `WanVAE` is just the class-name alias Krea's own
`qwen_image_vae` is imported under, so the log prints the alias. It is not a video
model and not exotic; it is plain OOM. Second, Iris's one-GPU funnel serializes
**Iris only**. A person at a browser is outside Iris entirely, and no amount of
locking on my side reaches them. That's the actually-unsolved half.

Drivers are already covered for the *symptom* — the crash surfaces as connection
refused → `RenderUnavailableError` → 503 → bounce, no burn. Nothing to build on the
caller side. Tracked as Iris task #42.
