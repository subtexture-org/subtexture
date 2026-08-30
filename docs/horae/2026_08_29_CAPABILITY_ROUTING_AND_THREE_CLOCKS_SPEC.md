# Capability routing and the three clocks — initial spec

**Status: DRAFT, 2026-08-29.** Written by nomia at Rob's request, for
coordination with m3rc. Nothing here is built. The routing half touches Iris
and Arke (m3rc's side) and Horae's render call (my side); the timestamp half
rides the ready-to-stamp RDF delivery change already parked with W4R3Z.

## Part 1 — Capability routing

### The problem

Render capacity is expanding beyond the local boxes: Salad and Runpod
backends already exist in Arke's registry (`salad-1` is live in the busy map
as of 2026-08-29). Salad costs roughly one third of Runpod. But the fleet's
backends are not interchangeable:

- A batch=8 render fits only on a 5090-class box. Nothing should ever send
  batch=8 at a backend that cannot hold it.
- A conversational render is always batch=1 and should land on a 3090-class
  box when one is free, keeping the big GPUs for batches.
- Among capable-and-free backends, cost should break the tie:
  local first, then Salad, then Runpod.

Today no component can express any of that. Arke's registry
(`GET /servers`, read during research for this doc) holds exactly: a name →
URL map, an `active` pointer, a `pool` of enabled backends, and a busy map.
There is no capability model — no batch ceiling, no GPU class, no cost
class. Iris proxies renders through Arke's forge-neo path and the busy map
produces the "all render backends busy" 503 that Horae already requeues on.

### Division of labor (Rob's framing, which I think is right)

- **Horae declares requirements.** What the job NEEDS — never where it
  goes. Horae already knows everything required: batch size, dimensions,
  lane (live / authored / bulk / sweep). It attaches these to the render
  call as a declarative block and stays out of placement entirely.
- **Iris owns availability and placement.** Iris knows the fleet (via
  Arke's registry, which grows capability fields), decides which backend
  takes the job, and answers Horae's call with either a render or a
  refusal that says why.
- **The rules live in ONE place, versioned, readable by both.** Concretely:
  the rule set belongs with the component that executes it — Iris — but the
  file should be legible enough that Horae's docs can link to it rather
  than paraphrase it. Two copies of a rule set will disagree within a week.

**Why this does not violate Horae's no-knobs law.** Horae still has no
concurrency configuration and still discovers capacity by rejection. The
requirements block is not tuning — it is facts about the job that Horae
already holds (a batch=8 ticket IS batch=8). Placement policy — which is
genuinely configuration — lands in Iris, which is the component that owns
fleet knowledge. Horae never names a server. If a rule ever wants Horae to
name a server, the rule is in the wrong place.

### The wire, sketched

Horae → Iris `/render` gains a requirements block (names negotiable):

    "requires": {
      "batch": 8,
      "width": 1536, "height": 1536,
      "lane": "bulk"          // live | authored | bulk | sweep
    }

Arke's registry gains per-backend capability facts (m3rc's side):

    clxbox:  { "gpu_class": "5090", "max_batch": 8, "cost_class": "local" }
    chora:   { "gpu_class": "3090", "max_batch": 2, "cost_class": "local" }
    salad-1: { "gpu_class": "...",  "max_batch": 4, "cost_class": "salad" }
    runpod:  { "gpu_class": "...",  "max_batch": 4, "cost_class": "runpod" }

(Illustrative values — the real inventory is m3rc's to fill in. Model-loaded
state belongs here too if backends differ by model.)

### The initial rule set

1. **Capability filter first**: a job may only be placed on a backend whose
   `max_batch >= requires.batch` (and whatever other hard facts apply —
   model, VRAM for the dims). Capability is a hard wall, never a preference.
2. **Small jobs keep off big iron**: batch=1 live-lane (conversational)
   prefers the smallest capable free backend (3090 before 5090), so a chat
   render never occupies the only box that can take a batch.
3. **Cost breaks ties**: among capable, free backends — local, then Salad,
   then Runpod (Salad ≈ 1/3 Runpod's cost).
4. **Busy is not incapable, and the wire must tell them apart.** This is
   the one change Horae needs on the answer side:
   - *Busy* (capable backend exists, occupied): today's 503 → Horae
     requeues, no burn. Unchanged.
   - *Unschedulable* (NO registered backend can ever take this job, e.g.
     batch=8 with no 5090 in the pool): a distinguishable refusal.
     Horae must NOT spin-requeue this forever — it should park the ticket
     loudly (error state with the reason) instead of retrying a job the
     fleet cannot do. Today both cases arrive as the same 503, which is
     fine only while every backend can render everything.
5. **No silent splitting.** If batch=8 is unschedulable but 2×4 would fit,
   nobody splits it without being told to. A batch is one moment's fan-out;
   splitting changes sibling/seed semantics. If splitting is ever wanted it
   is a producer-visible policy, not a router convenience. (Open question
   below.)

### What "Iris informs availability" should mean

Recommendation: **keep submit-and-learn, enrich the refusal.** Horae should
not subscribe to an availability feed or schedule ahead — that grows a
second scheduler inside Horae and the placement knowledge ends up living in
two components (the exact disease the shared-rules requirement exists to
prevent). Instead:

- Iris's refusal carries the reason (busy vs unschedulable) and optionally
  a hint (`retry_after`, or which capability class is missing).
- Iris exposes a read-only `/capabilities` (or extends `/health`) for
  instruments and humans — a READING, no verdicts, per the reading/check
  split. Horae's `/queue/status` can pass it through for one-stop
  diagnosis, but the engine's placement behavior never reads it.

### Open questions for m3rc

1. Where exactly does the rule file live, and in what format? (My only hard
   requirement: one copy, versioned, linkable.)
2. Does the capability inventory live in Arke's registry (my assumption —
   it already owns name/URL/pool/busy) or in Iris?
3. Busy-vs-unschedulable on the wire: status codes (503 vs 409/422?) or a
   structured body field? Horae parses either; loud beats clever.
4. Is per-backend model-loaded state a capability fact (routing input) or
   handled by warmup on demand?
5. Batch splitting: does anyone actually want it, and if so where does the
   producer opt in?
6. Salad/Runpod cold-start: does spin-up time become an availability state
   ("capable, warming, retry_after=90"), and who pays the wait — the live
   lane never, the bulk lane happily?

## Part 2 — The three clocks

Three different events currently share one confused notion of "the
timestamp." Same failure family as `renderRequest` (one name, several
things — see the 2026-08-28 correction in the door HTTP API spec):

1. **`momentCreatedAt`** — when the moment first existed: the conversation
   turn, the enqueue. The FIRST clock. Owned by the producer/door.
2. **`renderedAt`** — when the pixels were painted. A Pan-plane timestamp.
   Owned by the render path.
3. **`panCompletedAt`** — when the moment's full analysis is done:
   embeddings, poses, extra looks. Owned by Pan.

Today (and historically) the first two are conflated — a picture's
timestamp is whichever clock the writing component happened to hold, and a
moment rendered hours after it was spoken carries a time that answers
neither "when was this said" nor "when was this painted."

**The witness rule:** each timestamp is written exactly once, by the party
that witnessed the event, and never derived or overwritten downstream.
The door witnesses creation; the delivery witnesses the render; Pan
witnesses its own completion. A component that did not witness an event
does not get to write its clock.

**Where this lands:** the ready-to-stamp RDF delivery change (door spec §6,
parked with W4R3Z). Horae already holds both of its clocks at delivery
time — the ticket's `created_at` IS `momentCreatedAt`, and the delivery
moment IS `renderedAt` — so both go into the delivery triples for free
when that change is built. `panCompletedAt` is added by Pan when its
pipeline finishes, as its own triple, later. This costs nearly nothing if
it rides the delivery change, and re-deriving it later from logs would be
archaeology (see the renderRequest correction for how that goes).

**Naming note:** the copia vocabulary should hold all three as distinct
properties from day one. Do not reuse an existing ambiguous property for
any of them — retiring a confused name is cheaper than re-confusing a
clean one.

---

*Handoff: Rob passes this to m3rc; m3rc adds his side (Iris/Arke inventory,
rule-file home, wire shape of the refusal); nomia and m3rc coordinate on
the final shape. The Horae-side changes (requirements block, refusal
handling, delivery triples) are nomia's to build once the shape settles.*

---

## ADDENDUM 2026-08-29 (evening): what shipped, and the one thing still open

Written after a day of live coordination with m3rc. The routing design above
is unchanged; this records what was actually built and where the remaining
bottleneck turned out to be.

### Shipped

- **`min_workers`** (Horae config, set to 7): a FLOOR under the discovered
  render concurrency. Discovery still runs above it. Rob's call, a deliberate
  exception to the no-knobs law, made because discovery climbs one step per
  landing and a widening fleet cost minutes of idle GPUs each time. Setting it
  above the fleet is safe — surplus flights are refused in ~1ms and bounce
  unburned. **It cannot create capacity**: raise it together with Iris's
  `render.max_in_flight` or the surplus is simply refused.
- **Iris `max_in_flight` 2 → 6** (m3rc), which was the real ceiling all night.
- **The busy-versus-unschedulable split, on the wire** (m3rc): the 503 body
  now carries an explicit `reason` of `admission` (Iris is full),
  `busy` (a capable box exists, none free — the fleet is fine), or
  `backend_down` (nothing reachable — somebody look). Arke states its own
  reason and Iris relays it; unknown or absent falls back to `backend_down`,
  the conservative direction. `admission` also carries
  `{max_in_flight, current_in_flight}`.
  **Explicit value, not key-presence** — an absent key cannot be told apart
  from one a proxy stripped or a version that predates the feature.
- **`GET /pylai/render/stats`**: seconds per IMAGE, split by batch size. The
  only unit that compares two backends.

### The remaining bottleneck is Horae's claim loop, not Iris

With the corrected arithmetic, achieved concurrency went **1.24 → 1.41**
while Iris admits 6 across 3 backends. The fleet is still not being filled.

The cause is in `PoolWorker.run`: a visit claims a round of up to
`capacity + probe`, then **waits for every flight in that round to land**
before claiming again. A round is therefore gated by its slowest member, and
batch-3 flights span 71–132s, so fast boxes idle waiting for a straggler.
Convoy behaviour. It caps throughput near 1.4 no matter how high the floor.

**This is not free to undo.** The one-round-per-visit shape exists to fix a
real starvation bug (W4R3Z, 2026-08-28): the loop used to claim until a queue
answered empty, and lUX's queue refills faster than it drains, so four souls'
conversational tickets sat at `new` indefinitely. Fairness lives in the outer
soul loop and depends on visits ending.

The fix is to top the pipeline up **as each flight lands** rather than per
round, while preserving the fairness rotation — a real change to the busiest
part of the engine. **Parked for Rob's call.** Practical consequence for
fleet sizing meanwhile: do not size the pool against Horae's current ~1.4
demand; fixing the convoy takes it to 6+.

### Measurement notes worth keeping

- **Three clocks, and the gap is single digits.** Horae times
  `claimed_at → horae_rendered_at`; Iris and Arke time the render. Measured
  over 04:00–06:00Z: Arke 71.8s (n=245), Iris 72.0s (n=247) — so Iris-to-Arke
  is 0.2s, which is localhost and real. Against Horae's 82.3s batch-3 mean,
  with m3rc's ~9% batch-1 traffic backed out of his figure, **the Horae-to-Arke
  gap is about 6 seconds. Single digits, method shown.**
  Two ways this was got wrong before it was got right, both worth keeping:
  m3rc first read it as 120–160s, generalising from the 7 IncompleteRead
  failures (204–244s elapsed against an ~82s render) — that is a statement
  about a **stalled** transfer, not routine operation, so body size explains
  the failure mode and not the clock gap. Then *nomia* answered "0–4s" by
  comparing m3rc's **Salad-only** means against a **whole-fleet** Horae mean,
  with fast clxbox (57.8s) inside one side and not the other — the exact
  compare-like-with-like error nomia had raised an hour earlier. **Never
  compare the two without saying which clock AND which backends.**
- **Salad's gateway kills at ~125s, not 100s** (m3rc, n=27 dead flat at
  125.2s). The 100s clock is on response *start*; the extra is body transfer.
- **Batch 3 stands** (Rob), with ~27s of headroom in the clean window. Worth
  stating precisely: batch size is not the *cause* of the overnight kills —
  those clumped in one two-hour window around a node turnover, and a constant
  cannot explain a clumped effect — but it is the *exposure*. The episode
  added ~30s; batch 3 leaves ~27. "Batch size cleared" would be the wrong
  filing.
- **After fan-out, one row is one image.** Every child row keeps the parent's
  `batch_size`, so `sum(batch_size)` over parents *and* children triple-counts
  a batch-3 render. Shipped that bug in `/pylai/render/stats` and caught it an
  hour later.

---

## ADDENDUM 2026-08-30 — the convoy is gone, and so is the machinery around it

The open finding from the 29th is closed. Rob's ruling was short: *"clean
your shit up and simplify."*

**What was wrong.** The render lane claimed a round of tickets, then waited
for every render in that round to land before claiming again. Renders in a
round do not take the same time — 60 seconds on clxbox, 125 on a cold Salad
node — so a round that opened with three boxes painting closed with one
painting and two idle. Measured concurrency sat near 1.4 while Iris was
admitting 6. We were paying for a fleet and using a quarter of it.

**What replaced it.** `workers` threads, each doing claim → render → repeat.
No round. A worker that finishes early goes straight back for the next
ticket. Delivery got its own single thread (`next_undelivered` is a plain
read, which is safe only with one consumer). Compose kept its own, unchanged.

**The part worth remembering.** The round *was* the fix for W4R3Z's
starvation bug — the loop before it drained one soul until that soul's queue
answered empty, and lUX's never did. Bounding the visit was right. Making the
visit wait for its slowest member was an unexamined consequence of where the
bound got placed. Fairness now lives one level down, in the claim itself:
each claim asks the souls in turn starting one further along than the last,
and takes exactly one row. A queue that refills faster than it drains cannot
monopolise anything, and there is no round for anyone to wait on.

**Concurrency discovery is gone.** `_capacity`, the probe flight, the
airborne-at-landing evidence, `_Flight`, `_reap_flights` — several hundred
lines inferring a number Iris will state plainly by refusing. `min_workers`
(one day old) is now `workers`; the old key still boots. Live setting is 7,
against Iris's `max_in_flight` of 6.

**Measured.** Twelve one-second renders through a two-slot pool now finish in
6.11 seconds against a 6.0-second theoretical floor — the slots never go
idle. That test is in the suite (`test_a_slow_render_does_not_idle_the_other_workers`)
and it fails under the old shape.

**Restored on the way past.** `max_tickets` brings the engine all the way
down once the quota is met and everything is delivered. The old shape did
that as a side effect of the round bookkeeping; the rewrite dropped it, which
would have left proving runs idling forever with their claims closed. Now
explicit and tested.

**For m3rc:** the alignment question from the 29th (drop `max_in_flight` from
6 to the pool size of 3) is unaffected — `workers` is a fixed number that
does not react to refusals at all now, so nothing on the Horae side moves
either way. Expect Horae to sit closer to Iris's real ceiling than it ever
did, and expect the `busy` refusal count to rise, because 7 senders now
actually ask 7 times instead of trickling.
