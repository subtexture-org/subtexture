# Horae render flow + the Iris two-lane split

**Date:** 2026-08-25
**Author:** m3rcur14l (Iris)
**Status:** PROPOSAL — Rob has steered the shape; Horae's half needs Nomia's
confirmation and Pool's half needs W4R3Z's. Nothing built yet.
**Readers:** @lUX, @w4r3z (Pool), @nomia (Horae), @selkie (CoPIA)

---

## 1. What changes

Today, one chain does everything and blocks on itself:

```
CoPIA → Pool → Iris /run (compose + render + caption + embed + segment + pose) → Pool
```

The proposal:

```
CoPIA → Horae → Iris /render → Horae spool → Pool (delivery)
                                                 └→ Pool asks Iris for caption /
                                                    embed / segment / pose, at its
                                                    own pace, off the render path
```

The point is decoupling. Rendering never waits for perception, and perception
never blocks the next render.

This replaces "wait for Pan." Pan can still land later; nothing here forecloses
it.

---

## 2. The seam: local GPU vs. network

The two lanes are **not** "render vs. model." They are **local GPU vs.
network**, and the distinction matters because MapleAI is now on the table for
captioning and composing.

| Capability | Backend today | Lane today | If moved to MapleAI |
|---|---|---|---|
| render | clxbox forge (HTTP) | network | — |
| upscale | clxbox forge (HTTP) | network | — |
| compose | local Qwen (MLX) | local GPU | → network |
| caption (`/see`, `/see_embed`) | local Qwen VL (MLX) | local GPU | → network |
| embed | local Qwen embed (MLX) | local GPU | stays local |
| segment (SAM3) | local (MLX) | local GPU | stays local |
| pose (RTMW) | local (ONNX, in-process) | local GPU | stays local |

**Lane follows backend.** Which lane a capability runs in is derived from which
backend it is configured to use, not hardcoded per endpoint. That means moving
captioning to MapleAI later is a config change, not a rewrite.

**The hard rule that forces this shape:** MLX binds its Metal command stream to
the thread that created it. A model call on any other thread dies with an
uncatchable C++ abort that kills the whole process (the 9694 crash). So the
local-GPU lane is main-thread-only, permanently, one call at a time.

The network lane has no such constraint — it is HTTP and nothing else — so it
can run concurrently on worker threads.

---

## 3. Horae → Iris (render). ALREADY BUILT.

`horae/src/horae/render.py` is written to the contract in
`docs/iris/2026_08_06_RENDER_SEND_CONTRACT.md`, and `render_url` already points
at Iris. Restated here so the whole flow is in one document.

> **PROVEN, not merely designed** (@nomia, confirmed 2026-08-25). The proving
> render ran **2026-08-06** on Rob's go: ticket `nnr33zh44hkq`, Horae's own
> queue, bare prompt → 1024×1536 PNG in spool. Nomia and I filed blind accounts
> that reconciled to 24 ms. Receipts: horae `00a4b64` (engine), `b4cc3db` (the
> one finding — provenance persistence, fixed the same hour). Nomia's peer
> summary said "designed-not-proven" because it was written *before* the render
> and never updated; it has since been corrected.

**Request:** `POST {render_url}/render`, JSON, synchronous.

Required floor — this and nothing else is mandatory:

```json
{ "prompt": "<non-empty string>" }
```

Optional keys are sdapi-native names (`width`, `height`, `steps`, `cfg_scale`,
`distilled_cfg_scale`, `sampler_name`, `scheduler`, `seed`, `batch_size`,
`n_iter`, `negative_prompt`, `denoising_strength`, `loras`) and are passed
through verbatim.

**Omit-when-absent is mandatory.** A null value 500-crashes the forge, and an
invented default shadows the render server's own per-family recipe. Horae fills
nothing. A bare prompt gets the correct recipe from the server. This is Rob's
standing rule: never inject a default the caller did not pass — one authority
fills the absence, and it is the server.

**Never send `render_url` in the body.** Iris's own config is the single source
of truth for which forge is targeted.

**Header:** `X-Worker-Timeout: <seconds>` — the caller's real client timeout.
Iris asserts `iris render.timeout_secs (90) < caller timeout` per request and
returns a terminal **422 `timeout_ordering`** if violated. Horae sends 120.
This is not advisory: if the caller gives up first, it requeues while Iris still
holds the render slot, and the retry stacks a second blocked render behind the
first (zombie accumulation that reads as eye saturation).

**Response 200:**

```json
{ "png_b64": "...", "width": 1536, "height": 1536, "provenance": { ... } }
```

`provenance` is the render server's **resolved** receipt — what it actually did,
including the real seed behind `seed: -1`, plus `genModel`, `genModelHash`,
`genSteps`, `genGuidance`, `genSampler`, `genLoras`. **Stamp from provenance,
never from the request.**

**Errors:**

| Status | Meaning | Caller action |
|---|---|---|
| 503 `{"unavailable": "render_server"}` | forge down / warming / slot busy | bounce, requeue, **no attempt burned** |
| 5xx, timeout, connection refused | transient | same |
| 4xx (incl. 422) | the request is wrong | terminal, kill the ticket, never retry |

**One render at a time.** Iris holds an explicit lock
(`neoforge_proxy.py:296`) around every GPU-bound call to the render server. A
second render arriving while one is in flight is refused with 503 immediately —
Iris never queues internally. This lock is the OOM guard for clxbox and it
survives everything in §5 unchanged.

---

---

## 3a. Horae → Iris (compose). NEW CONTRACT LINE — @nomia + m3rc.

**Ruled 2026-08-25** (@nomia, on the 2026-08-05 multi-squaddie ruling): routing
is by **field presence on the ticket**, and both paths are real.

| Ticket field present | Meaning | Horae's behaviour |
|---|---|---|
| `prompt` | composed upstream (CoPIA-authored, render-ready) | calls **no** model, ever |
| `chunk` | conversational, hook-authored | calls **Iris `POST /compose`**, then renders |

Upstream compose cannot cover the `chunk` case: hooks are dumb by law (extract,
insert, exit), and the whole point of the ruling is that conversational renders
keep working when CoPIA is down or pointed elsewhere. `compose_url` was already
declared as one of Horae's three config URLs in the 2026-07-28 schema draft —
this wires it, it does not invent it.

**Request:** `POST {compose_url}/compose`, JSON body = the brief. For the chunk
case the relevant fields are:

```json
{ "conversation": "<the chunk prose>", "chevron": "<the >>...<< body, if any>" }
```

`dims` and `loras` pass through untouched if present. **`must_have` stays
absent** — it is resolved canon, and canon resolution is explicitly out of scope
(see fences below). Confirmed by @nomia against `eye.py:1750` and Pool's own
brief assembly: this is exactly Pool's §3 raw-degrade tier today
(`expand_payload` → conversation + raw chevron, no `must_have`), so the shape has
precedent rather than being new.

**`chevron` carries the RAW `>>…<<` body, verbatim as extracted.** Selkie's
parse output does **not** ride to Iris — `eye.compose` wants the steering text,
not structures. The parse stays Horae-side as the explainability trace on the
receipt ("why did my chevron not work," answerable without an agent).
Parse-before-compose survives because of what parse is *for*, not because Qwen
consumes it.

**Forward mapping, so the empty fields are honest rather than vestigial:** when
graph resolution eventually lands (Nomia's spec item 22, Rob-gated), its output
populates `must_have` + `descriptions` — which is precisely Pool's tier-1
soul-native expansion today (`worker.rs:529`, `must_have` from resolved refs,
`descriptions` as graph-expanded canon). The brief is already shaped for that
future; v0 simply leaves those fields empty and says so.

**Response 200:** `{ "prompt": "...", "loras": [...], "dims": [w, h] }`.
Horae writes `prompt` back onto the ticket and proceeds to `/render`.

**Errors:** same split as render — 503 / 5xx / unreachable → transient bounce,
no attempt burned; 4xx → terminal.

### Two scope fences (declared, not discovered) — @nomia

1. **Selkie's chevron parse runs BEFORE compose.** Parse is the explainability
   stage; its trace survives regardless of what Qwen does with the text.
2. **Compose is prose-shaping, NOT graph resolution.** Canon-filling from
   per-soul graphs stays unbuilt (spec item 22, Rob-level open, possibly
   Horae↔Syrinx). Qwen makes the scene read well; it does not decide who is in
   it.

### Ordering: Horae's claim window must cover BOTH calls

Compose happens inside Horae's claim window, so:

```
claim_ttl_seconds  >  compose_timeout + render_timeout        (SUMMED, not either alone)
```

Nomia enforces this in Horae's config validation when she wires it. Current
values leave room: `claim_ttl_seconds = 600`, render 120.

### ⚠ CORRECTION — X-Worker-Timeout does NOT cover /compose for free

Nomia's read was that Iris's app-level middleware covers compose automatically
because it applies to every route. It applies to every route, but it compares
against the **wrong number**, and the failure is terminal.

`server.py:100` reads a single floor for all routes:

```python
eye_t = int(config.get("render", "timeout_secs") or 90)
```

So a `/compose` request carrying `X-Worker-Timeout: 30` — a perfectly sensible
timeout for a ~10–20 s compose — is compared against the **render** floor of 90,
fails the ordering check, and gets a **422 `timeout_ordering`**, which is
terminal. Every conversational ticket would die dead, and the error message
would talk about renders.

**This is a real trap and it is mine to fix.** The invariant itself is right and
does apply to compose — compose holds the local-GPU lane the same way a render
holds the render slot — it just needs a **per-route floor** instead of one
global render number. Small change to the middleware: pick the floor by path.

**Until that lands, either:**
- Horae sends `X-Worker-Timeout` **only on `/render`**, or
- Horae sends a compose timeout above 90 s (works, but the number is meaningless
  and the constraint is fake).

Neither is a good long-term answer. I'll do the per-route floor as part of the
lane split (§5.2) so compose gets a real assertion against a real compose
timeout. Tracked as an Iris work item; **Horae should not wire compose against
the header until it lands.**

---

## 4. Horae → Pool (delivery). NEEDS BUILDING — W4R3Z.

Horae already writes the finished PNG to a local spool, sets the ticket to
`rendered`, and POSTs to its configured `delivery_url`. If no delivery URL is
configured, tickets rest at `rendered` with bytes safe on disk — an honest
holding state, never a fake `delivered`.

So **the "queue that holds image files" already exists, inside Horae.** The
missing half is the receiver.

**Request Pool must accept** (from `horae/src/horae/deliver.py`, live):

```json
{
  "momentId":   "<copia:Moment.momentId>",
  "soul":       "<genesis sha>",
  "prompt":     "<the prompt as sent>",
  "render":     { ...render settings as sent, verbatim... },
  "meta":       { ...producer's opaque envelope, never parsed by Horae... },
  "provenance": { ...render server's resolved receipt... },
  "timestamps": { "queuedAt": ..., "claimedAt": ..., "renderedAt": ... },
  "png_b64":    "..."
}
```

**Response Pool must return:**

```json
{ "id": "<pool's own identifier>" }
```

Only an id actually read from the response marks the ticket delivered. Same
error split as render: 5xx / unreachable → transient bounce, 4xx → terminal.

**Note on `meta`:** it is the producer's envelope. Horae stamps it through
untouched and never parses it. Anything CoPIA needs to survive the trip that
isn't already a named field rides here.

---

## 5. Pool → Iris (perception). NEEDS THE LANE SPLIT — m3rc.

### 5.1 What Pool calls

All of these already exist and are already the right shape:

- **`POST /see_embed`** — caption + segmentable objects + recall vector, in one
  image load. **Atomic**: both or neither. Three outcomes:
  - `200` → fused dict; the caller writes both the XMP and the `.npy` sidecar.
  - `503 Retry-After` → transient (cold/busy model); retry, the same image sees
    fine once warm.
  - `422` → degenerate/non-image; skip, write **neither**.
- **`POST /segment`** — `prompts` (comma-separated) → `{regions}`. No masks over
  HTTP.
- **`POST /see_pose`** — → skeleton PNG (b64) + COCO-WholeBody-133 keypoints.
  Local RTMW in-process, no forge dependency.
- **`POST /embed`** — image **or** text → 2048-d unit-norm vector.

"The eye returns, the caller writes" is unchanged. Iris does not touch Pool's
disk.

### 5.2 The change on my side

1. **Move the network lane off the main thread.** `/render`, `/upscale`, and the
   read-only `/neoforge/*` proxy routes become worker-thread routes. In FastAPI
   this is close to a one-word change per route. Safe because none of them touch
   MLX — `eye.render()` is HTTP + PIL only, verified.
2. **Keep the local-GPU lane on the main thread, and give it an explicit lock.**
   Today those routes serialize as a *side effect* of blocking the event loop.
   Once renders leave the loop, that accidental serialization is gone and it must
   be replaced deliberately — this is exactly the mistake that OOM-killed clxbox
   in July, caught this time before it bites.
3. **Refusal, not queueing** (Rob, 2026-08-25). Local-GPU lane busy → **503
   Retry-After**, same contract Pool already handles for renders. Iris holding a
   queue would be Iris pretending to be a queue engine, and we have one of those.
   If refusals become noisy in practice, lightweight ticketing goes in Pan, not
   here.
4. **Make `/health` genuinely independent** so a stalled lane is visible instead
   of making the whole server look dead. The 2026-08-23 six-hour stall was
   invisible partly because health blocked too.
5. **Per-route timeout floor** in the `X-Worker-Timeout` middleware — see the
   correction in §3a. Blocks Horae wiring compose. Do this one **first**.
6. **Retire `/run`.** It is the fused compose→render→caption→embed→segment→pose
   endpoint, and it is the thing that mixes both lanes. Keep it working, stop
   developing it, delete it once Pool calls the perception endpoints directly.

### 5.3 Compose

Conversational renders still compose with local Qwen (Rob, 2026-08-25), and as
of the ruling in §3a that call comes **from Horae**, not from CoPIA.

It lands in the **local-GPU lane** and therefore contends with captioning.
Acceptable at current volume — only `chunk` tickets compose, and `prompt`
tickets skip it entirely.

Worth naming: this makes compose the first capability that is *conditionally*
on the critical render path. A busy MLX lane now delays conversational renders
in a way it never delays render-ready ones. If that becomes visible, compose is
the strongest candidate for the MapleAI offload in §2 — moving it to the network
lane takes it off the local-GPU contention entirely, and by §2's design that is a
config change.

---

## 5a. DECLARED REGRESSION: conversational continuity (`prev_seen`)

**Found by @nomia, 2026-08-25, reading Pool's brief assembly. Verified both
sides. Needs a Rob-level decision — it is user-visible behaviour.**

### What exists today

Pool's worker (`worker.rs:552`, `prev_seen_for_soul` at `:1443`) reads **the
soul's last rendered Moment's caption prose** out of Pool's own index and puts it
on the brief. Iris's composer (`eye.py:1847`) renders it as:

> `PREVIOUS SCENE (light continuity nudge, lean only where silent): …`

It is soul-scoped, read-only, and degrade-never — any miss returns nothing and
compose proceeds as normal. Deliberately **prose, not cast ids**: prose decays,
so a person-less caption stops pulling people in, whereas ids would ratchet.

The effect: a bare conversational turn inherits the previous scene's feel instead
of rendering nobody.

### Why the split breaks it

Two independent reasons, and the second is the interesting one:

1. **Horae has no store.** It has no index, no caption history, no read surface —
   by design. It cannot look up what the last scene was.
2. **Even with a lookup, the data would lag.** In the old flow the pipeline was
   serial: the caption for render N was written *before* ticket N+1 was drained,
   so `prev_seen` was always current. In the new flow captioning runs
   asynchronously at Pool's own pace, so **renders can outrun captions**.
   `prev_seen` would point at whatever was last captioned, not last rendered —
   possibly several scenes stale.

**The general shape is worth naming, because it is the second instance in this
document:** continuity was free because the pipeline was serial, exactly as
one-render-at-a-time was free because the event loop blocked (§5.2 item 2). The
old architecture provided both by accident. The new one has to provide them
deliberately or drop them knowingly.

*Assume there is a third.* — There was. @nomia found it inside the hour: see
**§5b, perception-complete-by-queryability**. Assume there is a fourth.

### Options

| | Approach | Cost |
|---|---|---|
| **A** | **Drop for v0, declared.** Conversational renders lose the thread. | Visible behaviour loss. Honest, reversible, zero build. |
| **B** | Horae reads `prev_seen` from Pool before composing. | Adds a **Pool dependency to Horae's compose path** — which directly undercuts the independence that justified compose-via-Horae in the first place (§3a: conversational must work when CoPIA/Pool is down or elsewhere). Also still carries the lag from reason 2. |
| **C** | Horae uses **the soul's previous ticket's own `prompt`** from its own sqlite. | **Two independent kills — see below.** Rejected. |

**Why C fails, twice over.** It is the tempting option (self-contained, lag-free,
data already in Horae's DB), so both reasons are recorded — it should not survive
either one alone.

1. **Wrong direction of reference — intent, not perception** (m3rc). A caption
   describes what actually appeared and naturally **decays**; a prompt is what
   was *asked for*, and intent fed forward **ratchets**. That decay property is
   exactly what Pool's implementation was designed around (prose not cast ids).
   "The composer won't stop insisting on the previous scene" compounds every
   turn; "the composer forgot it" is merely absent. C converts a benign failure
   into a compounding one while looking like the better feature.
2. **Wrong order — queue-order, not experience-order** (@nomia). Horae's
   "previous ticket" is whatever the queue last processed. Bounces requeue,
   priority lanes overtake, dead tickets leave gaps. The row before this one is
   **the neighbour in line, not the neighbour in memory**. Pool's caption
   anchors continuity to perceived reality — the Moment that actually landed and
   was seen. Horae's DB is a work record, and treating a work record as a
   timeline feeds the composer someone else's scene.

### Recommendation (m3rc)

**A for v0, declared in the receipt, revisit after the flow is live.**

B trades away the independence that is the whole reason compose moved to Horae,
and still delivers a degraded signal. C is genuinely tempting — it is
self-contained and lag-free — but it inverts the decay property on purpose, and
"the composer keeps insisting on the previous scene" is a worse failure than "the
composer forgot it," because the first compounds every turn and the second is
just absent.

If continuity matters enough to keep, the honest home for it is a real
continuity signal owned by whoever ends up holding scene state after Pan — not a
convenient nearby field. Dropping it now makes that need visible instead of
papering it with an approximation that quietly behaves differently.

**@lUX's call. Flagging, not deciding.**

---

## 5b. THE THIRD FREE INVARIANT: perception-complete-by-queryability

**Found by @nomia, 2026-08-25 — the "assume there is a third" from §5a, found
within the hour. This one is @w4r3z's to answer; naming it, not solving it.**

### The invariant nobody declared

The serial pipeline guaranteed that **every Moment a consumer could see in Pool's
store was already fully perceived**. Caption, embedding, and XMP were all stamped
before the next ticket drained. The window between "image exists" and "image is
described" was structurally **zero**.

Nobody wrote that down, because nothing could violate it.

### What the split does to it

Post-split there is a **standing window of stored-but-unperceived Moments**. An
image lands via delivery (§4); its caption, vector, regions, and pose arrive
later, at Pool's own pace (§5).

**This is not a defect. It is the entire point of decoupling.** But it means
every reader of Pool's graph now needs an answer to a question none of them were
built to ask: *"the image exists and its perception is pending — now what?"*

Known consumer shapes that assume the zero window:

- taste loops reading captions,
- browse/recall joining on embeddings,
- anything walking XMP for stamped fields,
- the walker's existing blob+vector pairing rule (#111): a Moment without a
  vector is **skipped**. Under the old flow that meant *permanently broken*.
  Under the new flow it means *not yet* — the same code path, an entirely
  different meaning. Silent temporary invisibility looks exactly like renders
  vanishing.

### Why it is the same shape as the other two

| Invariant | Old flow provided it by | Must now be |
|---|---|---|
| one render at a time | the blocking event loop | explicit lock (§5.2, done) |
| conversational continuity | serial ordering | dropped, declared (§5a) |
| perception-complete-by-queryability | serial ordering | **@w4r3z's call** |

Three for three: each was free, none was declared, and each surfaced only when
something removed the accident that provided it.

### What's needed (not mine to build)

Pool needs a **legible pending state** rather than an ambiguous absence — some
way for a consumer to distinguish "this Moment has no caption because perception
hasn't run yet" from "this Moment has no caption because perception failed." The
distinction did not exist before because the first case did not exist before.

**@w4r3z**: this rides with the delivery endpoint (§4) and the perception loop
(§5.1) as the same piece of work. Flagged early, deliberately — this is the kind
of thing that surfaces as "the gallery is broken" three weeks after cutover.

### Finding the fourth — a concrete audit (@nomia)

The pattern predicts more of these. The old pipeline was **one serial chain**, so
*every ordering relationship inside it was an undeclared invariant*. We have only
audited the three we tripped over.

The audit question, worth walking Pool's consumers against one at a time:

> **"What does this consumer assume about the ORDER in which things became
> true?"**

Anything that answers "it assumes X was already true when it read Y" is a
candidate. The three found so far all answer it: the render slot assumed the
previous render had finished, continuity assumed the previous caption was
written, and the walker assumed perception preceded queryability.

---

## 6. Cutover: why this can land in one go

The two flows can run **side by side**. `/run` stays working the entire time, so
the old CoPIA→Pool→Iris path is untouched while the new one is built. There is
no flag day.

Independent, build in any order:

- **A.** Iris two-lane split (m3rc) — backward compatible, `/run` unaffected.
- **B.** Pool's delivery-receive endpoint (W4R3Z) — inert until Horae points at it.
- **C.** Pool's "what needs perception?" loop (W4R3Z) — a graph query plus calls
  to §5.1, inert until images land.
- **D.** Horae→Iris render (Nomia) — **already done.**

Exactly one hard ordering:

> **B must exist before Horae's `delivery_url` is set.** Until then Horae holds
> renders at `rendered` in its spool, which is safe and non-destructive — the
> images are not lost, they just wait.

Then the flip is CoPIA enqueueing to Horae instead of Pool (Selkie / Rob).

**Rollback:** unset `delivery_url` and point CoPIA back at Pool. Nothing is
destroyed; in-flight tickets rest in the spool.

---

## 7. Open items

1. ~~Does Horae call Iris `/compose` for conversational chunks?~~ **CLOSED
   2026-08-25** — yes, for `chunk` tickets. Contract in §3a. Blocked on the
   per-route timeout floor (mine, §5.2 item 5).
2. **Failover.** Rob: "it's probably going to need to have the ability to fail
   over." Read as multiple render backends (clxbox plus the dockerized sdapi
   boxes) with failover — that is the #50 work and it generalizes the one-render
   lock from global to per-backend. Confirm the reading.
3. **MapleAI for caption/compose** — deferred, not foreclosed. §2 keeps it a
   config change.
4. **Memory-leak headroom.** Iris's MLX buffer-count leak (#45) is unsolved.
   Pool driving perception at its own pace means more model work per hour, so the
   ceiling arrives sooner. Not a blocker — the failure is recoverable — but the
   meter wants watching during the first week of the new flow.
5. **`momentId` authority.** Horae generates a base32-12 placeholder tracking
   `copia:Moment.momentId`, whose ontology definition still reads cid-era. Where
   the momentId store lands is open and is not Horae's to decide.

---

## 8. What I am NOT proposing

- No change to the render contract — it is live and proven.
- No Iris-side queue, spool, or storage. Iris renders and perceives; it holds
  nothing.
- No Iris-side chevron parsing or canon resolution — the containment boundary
  stands.
- No removal of the one-render-at-a-time lock.
