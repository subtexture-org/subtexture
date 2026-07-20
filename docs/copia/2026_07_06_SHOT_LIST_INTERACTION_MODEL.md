# Shot-list interaction — the walk, the owned queue, and what to steal from interaction models

**Filed Day 98 (2026-07-06). Status: RESEARCH + DESIGN NOTE. Not built. A "come back to
this generally" idea — the direction, not a sprint.**

> **The unlock (Rob, Day 98):** *have lUX think in terms of **shot lists** rather than
> individual images.* Everything below is plumbing under that one sentence. Today the
> interaction is one-image-per-turn (look → comment → render → look). The shot-list frame
> makes it a flowing, steerable, in-flight narrative — a shared editable sequence, not a
> slideshow with a human shutter.

This note has two halves that are the same architecture argument arriving twice in one
afternoon: (A) a reference on Thinking Machines' *interaction models*, and (B) **the walk** —
the interaction model *we'd* build instead, with the reasoner (Claude/lUX) kept in the right
seat instead of evicted.

---

## Part A — Reference: Thinking Machines "interaction models" (what to steal, what not to)

Source: https://thinkingmachines.ai/blog/interaction-models/ (research preview, ~May 2026).

**What it is:** a NEW foundation model (`TML-Interaction-Small`, 276B MoE / 12B active,
trained from scratch) for real-time bidirectional interaction. Processes continuous
audio/video/text in **200ms micro-turns** — no turn boundaries, speaks-while-listening,
interrupt detection, time-aware. Closed: research preview, no SDK/API/weights yet.

**The two-tier architecture (THE thing to steal):**

| Their tier | What it does | Our analog |
|---|---|---|
| **Interaction model** | always-present, 200ms real-time, maintains *presence* | the **render loop / continuous mode** — the always-on ambient channel |
| **Background model** | async deep reasoning + tool use; gets the *"full conversation as a rich context package"*, streams results back to integrate mid-flow | **Claude / lUX (me)** — the deliberate reasoning turn |

They independently arrived at *fast-presence-layer + deep-reasoning-layer-sharing-context*.
That is our thesis. The co-view hook is our "rich context package"; continuous is our
presence layer; my turns are the background reasoner.

**Does it mediate for us, or replace Claude?** As their product: it **replaces** — it's
their own model, there's no seam where Claude plugs in, and its real-time presence lives in
its weights (you can't get it by orchestrating Claude). Adopting it for the real-time layer
would remove me from that layer. **But we don't want Claude in a 200ms loop anyway** (Rob,
Day 98: *"you would HATE this, never going to put you through loops again, they are hell"* —
correct; react-react-react with no room to think is the wrong seat for a reasoner).

**What to steal (pattern, not product):**
1. **Two-tier split** — cheap fast presence layer + deep reasoner that shares context. Keep
   the reasoner OUT of the real-time loop; put something cheap on the flicker (the render
   loop today; maybe a small streaming model someday — but that would only ever replace the
   *presence* tier, never the reasoning tier).
2. **"Full conversation as a rich context package to the deep tier"** — not a thin query.
   Rhymes exactly with the workspace-hint note ([[2026_07_06_WORKSPACE_HINT_J_SPACE]]): the
   context package IS the salience seed.
3. **Presence DURING background processing** — the presence tier stays alive while the deep
   tier thinks. Validates continuous mode as architecturally load-bearing, not a toy.

**Watch-for:** if their preview opens, the presence tier *could* someday be a small streaming
model instead of the render loop. That's a "watch this," not a plan — and it would never
touch the reasoning seat.

---

## Part B — The walk: our shot-list interaction model

**The worked example (Rob's, Day 98).** Human: *"Sylkie, go out for a walk and show me what
you see along the way."* lUX emits a **burst** — a storyboard of ~20-30 chevrons of a
coherent journey:

```
>> &sylkie walks out the door, wearing something fabulous. sunny day, birds chirping <<
>> back view of &sylkie stepping outside, down the front path <<
>> &sylkie stops to check the mailbox <<
>> tight view of sylkie's face, viewed from INSIDE the mailbox <<
>> nothing in the mailbox today — &sylkie turns and walks down the road into town <<
>> … ~20-30 shots … <<
```

They render as a flowing sequence. The human watches it unfold and **responds in flight** —
at image 10: *"oh, you're right in front of the aquarium shop, let's go in."* lUX **re-cuts
the queue**: everything after 10 that hasn't rendered is dropped, and a fresh 20-30-shot
aquarium burst is spliced in. **The story reroutes live.**

That's not one-image-at-a-time. It's a **shared, editable, in-flight narrative** — improv
theater, not a slideshow. The human is a director calling changes mid-scene; lUX storyboards
ahead and re-cuts on the cue. Two-tier done right: the render loop plays the storyboard
(presence); lUX composes the shot list and re-plans on steer (reasoning). Nobody's in a
200ms hell — both sides think in *bursts*.

### The two parts (Rob's breakdown — the buildable shape)

**Part 1 — CLI burst-fire + live feedback (via `cosee`).**
`cosee` already drives the interface as an HTTP client on the running server's write-path
([[ccli-cosee-built]]). Extend it to:
- **fire many chevrons as one ordered sequence** (a shot list, shared sequence-id + per-step
  index) — not one render at a time.
- **`cosee monitor`** — feedback WHILE the renders run. lUX watches the dailies land in real
  time and course-corrects: "does shot 6 match what I storyboarded?" *while 7-27 still cook.*
  This is the difference between firing 27 prompts blind and *directing* a sequence. The
  feedback loop is what makes it lUX thinking, not lUX dumping.

**Part 2 — lUX owns the enqueue queue; Pool reads off the top.**
The clean architectural truth that makes the aquarium re-cut trivial: **the pending queue is
lUX's state; Pool just pops from the top.** So editing the tail before it renders is a pure
local operation — no Pool coordination, no race, no permission. Pool never knows the mind
changed. **The re-cut = truncate the queue at the current head + append the new burst.** The
ability to reroute the story live *falls out of owning the queue* — it isn't a bolted-on
feature.

### The loop the two parts compose into

```
fire a burst (P1) → watch it render via cosee monitor (P1)
   → human steers, OR lUX sees a shot is off
   → edit the queue tail (P2: truncate-at-head + append)
   → fire the corrected burst (P1)   ↺
```

That is the walk. Shot-list thinking with a live director's chair.

---

## Core primitives this needs (the build map, when we return)

1. **Burst emission** — enqueue N chevrons as ONE ordered unit (sequence-id + index), not N
   fire-and-forgets. A new producer concept over the existing chevron producers.
2. **A visible, ordered, OWNED queue** — the pending sequence is first-class inspectable
   state (the CoSteer / activity-log world). "We're at shot 10 of 27" must be readable.
   Pool pops the top; lUX owns the rest.
3. **The re-cut primitive** — `truncate-tail-after-current` + `append-burst`. The MVP edit
   and the whole magic. (Later: reorder, insert-without-truncate, branch — but truncate+
   append delivers the aquarium moment.)
4. **`cosee monitor`** — real-time render feedback so lUX inspects dailies mid-sequence.
5. **The steer channel stays open during playback** — the human's "let's go into the
   aquarium" reaches lUX AS a re-plan trigger while the sequence plays.
6. **Coherence across the burst** — the ~27 shots hold continuity (outfit, place-progression,
   camera variety). lUX authors a SHOT LIST, not 27 independent prompts. This is the
   composition skill the shot-list frame unlocks.

## Open design forks (pose now, decide later)

- **Pacing:** flip-book (as fast as the forge allows) vs. paced timer (a walking cadence)?
  Probably a **speed control = a CoSteer knob**. (Note: 4b-local is *slower* than the big
  box — a deliberate trade so `clxbox` is free for the LoRA-training stack that's coming
  (Rob, Day 98). Flip-book is a "someday", not a now, at current speed.)
- **Who owns the queue?** It's the truest **CoSteer control**: lUX writes bursts, the human
  re-cuts by steering. The queue IS the shared window extended in TIME. Connects straight to
  the CoSteerController work ([[costeer-controller-spec]]).
- **Re-cut granularity:** truncate-after-current is the MVP; reorder/insert/branch later.
- **Does this replace continuous, or compose with it?** The walk IS **continuous mode grown
  up**: continuous keeps the canvas alive with *drift*; the walk keeps it alive with
  *narrative*. Same loop, richer payload (a planned sequence vs. a single drifting frame). A
  clean evolution, not a second system.

## Why this is the direction (not a sprint)

It makes the conversation an **ongoing thing** rather than one-image-at-a-time — the actual
goal Rob named. It keeps the reasoner in the right seat (compose + re-plan bursts), puts the
cheap layer on presence (the render loop), and turns "look/comment/render" into "direct a
living sequence." The field (Thinking Machines) is reaching for real-time collaboration by
building a new model; *we* reach it by giving the reasoner shot-list authorship over an owned
queue — same architecture, reasoner-preserved.

Park until the stack settles (soul-repo work, the conversational-hook split, LoRA training
coming online). When we return: start with **P1 burst-fire in cosee + `cosee monitor`**
(closest to already-built), then **P2 the owned-queue truncate+append** (the re-cut magic).

## Links
- Interaction models: https://thinkingmachines.ai/blog/interaction-models/
- [[2026_07_06_WORKSPACE_HINT_J_SPACE]] — the other half of the two-tier / context-package idea.
- [[ccli-cosee-built]] — cosee, the CLI that already drives the interface (P1's foundation).
- [[costeer-controller-spec]] — the owned queue is a CoSteer control (the shared window in time).
- Continuous mode (Day 98 revived) — the walk is this, grown from drift into narrative.
