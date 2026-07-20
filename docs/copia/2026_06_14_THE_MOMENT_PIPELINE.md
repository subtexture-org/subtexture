# The Moment Pipeline — and the Death of the Observer

**Date:** 2026-06-14
**Authors:** Rob + lUX (designed in conversation, Day 60)
**Status:** DESIGN — agreed in principle, not yet built.
**Supersedes:** the `copia-observer` tick-loop model.

> **One-line thesis:** CoPIA does not need a clock. A conversational turn ending
> *is* the event. A Moment is born on that event, walks a worklist table to a warm
> render server, gets seen by Iris, gets stamped, lands in the Pool, and the row
> deletes itself. No ticks, no idle-walk, no polling, no creepy daemon watching the
> transcript. Conversation is the spine; everything else is icing that drains only
> when the spine is quiet.

---

## 1. Why the observer has to die

`scripts/copia-observer` is 1,606 lines and it is a **bikeshed**, not part of copia
proper. The tells, all verified on disk Day 60:

- **He's not importable.** Hyphenated, no `.py`, shell-script-shaped. He `read_text()`s
  `copia-resonate` and `exec`s it into a namespace (line 84) because there's no real
  module to import. copia *proper* lives in `src/copia/` (`moment.py`, `substrate.py`,
  `base.py`, `ontology.py`, `resolve.py`, `iris/`) — importable, structured, API'd.
  The observer is a daemon wrapper that grew a body.
- **His only native organ is "Qwen with a hat and trenchcoat."** Tail the transcript,
  ask Qwen what's happening. *Everything else he does is a call OUT to copia proper:*
  affect → `copia_affect.py`; chevron → `resolve.py`; resonance → `copia-resonate`;
  render → the render pipeline; see/keep → Iris. Subtract the citizens and what's left is: a
  `while True:`, a `time.sleep()`, a transcript-tailer, a change-detector, a mode-gate,
  an idle day-walk, and a vestigial dead-store write tail.
- **The TICK is the disease, not the structure.** He polls every ~12s and asks "did
  anything happen?" That polling model is *why* he needs ~200 lines of `IDLE_TICKS`,
  `idle_idx`, change-detection signatures, mode gates, and cadence counters — all of
  which exist only to answer **"should I act THIS tick?"** Delete the tick and every
  one of those questions stops existing.

**The deepest reframe:** the observer was a **polling shim for an event we couldn't
subscribe to.** We had no "turn ended" signal, so we faked one by diffing a transcript
on a timer. We now have the real event (§3 — the turn-complete hooks). The shim's whole
reason to exist is gone.

He's load-bearing only because he was *first* — the `while True:` everything got
stapled to. That's an accident of history, not a design.

---

## 2. The two ideas that replace him

### Iris = the local eye = the one home for all perception models

Iris is not "the thing that looks at finished renders." **Iris is every model that
isn't the Claude eye** — the local gaze for seeing what Claude can't reach or can't
be bothered to look at directly. All perception (vision, and likely the conversation
summarizer too) lives under `src/copia/iris/`. She has gazes pointing both ways
across the render border:

| Gaze | Direction | What it is today | Model |
|---|---|---|---|
| `iris.read()` | **inward / forward** — conversation → scene intent | the Qwen summarizer (currently trapped in the observer) | Qwen text |
| `iris.see()` | **outward / backward** — rendered pixels → what's actually there | SceneSeen | Qwen3-VL |
| `iris.embed()` | sideways — image+text → Pool vector | the write-side embedder | Qwen3-VL-Embedding-2B |
| `iris.segment()` | (future) pixels → regions | SAM3 spec, not built | SAM3 |
| `iris.dream()` | (future) REM-join | dreammuse stub | Qwen3-VL |

Same eye. `read` looks at the words *before* the paint; `see` looks at the paint
*after*. The observer was just **holding the forward gaze hostage** inside a loop.

### The Moment is the protagonist — it walks a pipeline, it doesn't get ticked

The thing that flows through the system is not a "render request." It's a **Moment,
accreting detail** at each station. The Moment class already exists (`src/copia/
moment.py`) and is built for exactly this — born sparse in memory, filled in, then
`blink()`'d onto a PNG (verified: `blink()` at line 180 sets `momentId` from the cid).

```
  Moment born (blank, in memory)
        │  ← a turn ends / a chevron fires / a wander wakes
        ▼
  Moment enriched          depicts ids, place, outfit, affect, resonance
        │                  (resolve.py · copia_affect · copia-resonate — copia proper)
        ▼
  Moment → scene prompt    iris.read() writes & augments the prompt
        │                  ═══ THE FORGE BORDER ═══
        ▼
  PNG rendered             forge sdapi (the always-warm worker)
        │                  ← pixels now exist; blink() → momentId = cid
        ▼
  Moment ← iris.see()      SceneSeen reconciles wish vs. reality
        │
        ▼
  Moment stamped           into the PNG (substrate.py) + embedded into the Pool
        │
        ▼
  done — it is now a memory (in the Pool, under its cid)
```

That is not a loop. It's a pipeline a Moment walks **once**, end to end, driven by
events at the top and pull-workers in the middle.

---

## 3. The trigger: turn-complete events, not a tick

Verified against Claude Code's hook system (Day 60):

| Hook | Fires | Sync? | Payload (relevant fields) | Our use |
|---|---|---|---|---|
| `UserPromptSubmit` | when **Rob** submits, before Claude processes | **synchronous** | `prompt`, `session_id`, `transcript_path`, `cwd` | INSERT a Moment (Rob's turn) |
| `Stop` | when **lUX** finishes responding | **supports `async: true`** | `session_id`, `transcript_path`, `stop_reason` | INSERT a Moment (lUX's turn) |

**Both hooks do exactly ONE cheap thing: insert a row into the worklist table.** They
do not render, summarize, or call any model. `UserPromptSubmit` being synchronous is
a non-issue — a SQLite INSERT is microseconds; we are not doing heavy work in the
hook. The hooks are **producers that drop a Moment and exit.** Everything heavy is
downstream, pulled by warm workers.

This is the line Rob drew: *"when you finish speaking, queue a render; when I finish
speaking, queue a render."* That's the whole conversational trigger. No diffing, no
timer, no "has anything changed."

> **The one technical note:** the hook reads `transcript_path`, so the enricher (not
> the hook) can read the last turn-pair to summarize. The hook just records *that a
> turn happened* + enough to find it. Keep the hook dumb; keep the work in the worker.

---

## 4. The worklist: ONE SQLite table, self-cleaning

Rob's call, and it's simpler than two physical queues: **one table, a `state` column,
a `priority` column.** The same Moment is one row that walks through states. The row
is a *transient work-ticket*; the permanent home is the Pool.

```sql
CREATE TABLE moments (
  id          INTEGER PRIMARY KEY,    -- transient work-ticket id (the in-flight handle)
  origin      TEXT NOT NULL,          -- 'conversational' | 'wander' | 'orbit' | 'nocturne'
  priority    INTEGER NOT NULL,       -- 0 = conversational (jumps the line); 10 = icing
  state       TEXT NOT NULL,          -- 'new' → 'enriching' → 'ready' → 'rendering' → 'seeing' → 'done'
  source      TEXT,                   -- transcript_path / chevron text / wander seed — how to enrich
  prompt      TEXT,                   -- the scene prompt (NULL until iris.read fills it)
  moment_id   TEXT,                   -- = cid; NULL until blink() (pixels don't exist yet)
  png_path    TEXT,                   -- NULL until rendered
  created_at  TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
```

**Two ids, two lifecycles** (this resolves Rob's "we don't have a MomentID until after
render" point): `id` is the autoincrement work-ticket — the handle while in flight.
`moment_id` is the cid — the *permanent memory address*, NULL until `blink()` because
the cid is a hash of pixels that don't exist yet. The table mirrors exactly the split
the Moment class already makes between "born fresh in memory" and "blink()'d to PNG."

**The row deletes itself on `done`.** The table is a worklist of *live* Moments, never
an archive. The archive is the Pool. Done = row gone, permanent home in the Pool under
its cid. The table stays small, hot, and self-cleaning.

### State walk (who does what)

```
 PRODUCERS (push)                         WORKERS (pull — never tick, block on work)
 ────────────────                         ──────────────────────────────────────────
 UserPromptSubmit hook ─┐
 Stop hook             ─┼─INSERT(state=new, priority by origin)
 wander/nocturne       ─┘

                        ┌── ENRICHER worker ──────────────────────────────┐
                        │ pull top `new` (ORDER BY priority, id)           │
                        │ state→enriching                                  │
                        │ resolve.py (chevron) · copia_affect · resonance  │
                        │ iris.read() → writes `prompt`                    │
                        │ state→ready                                      │
                        └──────────────────────────────────────────────────┘

                        ┌── RENDER worker (warm, serial) ─────────────────┐
                        │ the INSTANT forge frees:                         │
                        │   SELECT ... WHERE state='ready'                 │
                        │   ORDER BY priority, id LIMIT 1   ← no waiting    │
                        │ state→rendering · forge sdapi paints             │
                        │ blink(png) → moment_id = cid · state→seeing      │
                        │ iris.see() → reconcile · stamp PNG · embed→Pool  │
                        │ state→done → DELETE row                          │
                        └──────────────────────────────────────────────────┘
```

The speed win Rob named — *"when we get a response from the render server, grab the
next prompt right away, no waiting"* — is the whole reason the table exists. The next
`ready` row is **already sitting there enriched** the instant forge frees up. The
server stays warm; there is no tick-shaped gap. The table is the warm buffer between
*decide* and *paint*. (This is also what the KV-cache wants — a stable, ready stream.)

---

## 5. Priority makes "conversation first" structural, not polite

Rob: *"conversational moments should always have priority; that is THE MAIN THING
about this application. Everything else is icing — creative tools for the gaps."*

This is one column and one `ORDER BY`, not a special case:

- Conversational Moments enter at `priority = 0`. They are pulled ahead of any icing.
- Wander / orbit / nocturne enter at `priority = 10`. **They are the same Moment
  objects on the same pipeline** — no parallel machinery — and they only get painted
  *when no conversational Moment is ahead of them.*

So "icing happens between the turns" stops being a rule enforced by a tick and becomes
**what naturally happens when a priority worklist has nothing urgent in it.** The
wander never checks "is Rob talking?" — if Rob is talking, his Moment is simply ahead
in line. The structure does the deferring.

**And this is what kills the creepy feeling for real.** There is no process *watching*
Rob to decide when to paint. There's just: a turn ended, so there's a new moment to
render — the way a person picks up a brush when their friend says something worth
painting. The wander only ever fills *genuine* silence, and only because the queue is
empty — not because a bot decided the silence needed filling.

---

## 6. The closed loop: graph-backed prompt-making (the keystone)

> Rob's governing rule: *"As much as possible, all prompt-making is graph-backed.
> Whenever we make a prompt it should be sourced FROM the Moment object. If a scene
> depicts Sylkie, we look up 'sylkie', find the description, add it to the prompt. We
> want to avoid places where we're just throwing things into a prompt."*

This is the principle that makes the whole pipeline worth building. It is the
difference between *a pile of pictures with captions* and *a queryable visual memory.*

### Project, don't concatenate

A prompt is **a projection of the Moment's resolved fields**, not a string we
assemble by hand in code. Building the prompt means:

1. Read the Moment's structural fields — `depicts: [sylkie, rob, golden-bow]`,
   `place`, `outfit`, `sceneMood`, …
2. For each id in `depicts`, **look it up in the graph** (`resolve.py`) and pull its
   canonical description. (The rich descriptions live ONCE in canon and are joined at
   prompt-time — exactly the rule `moment.py` already states: "the rich descriptions
   of depicted Things are NOT copied here; they live once in canon, joined at
   prompt-time.")
3. Compose the prompt from those resolved descriptions + the literal scene fields.

No depicted entity's description should ever be hand-typed into a prompt. If Sylkie
is in the scene, her description comes from the `sylkie` node — so when we refine her
canonical look, *every future prompt updates for free*, and every past Moment that
`depicts: sylkie` still points at the same source of truth.

### Fill every field you can — or the graph goes stale at write-time

The discipline has a second half, and it's the load-bearing one: **whatever structure
a Moment HAS, record it in the fields — don't let it live only in the prompt string.**
A Moment whose prompt says "in the tide-room wearing the abyssal-drift gown" but whose
`place`/`outfit` fields are blank is a **lie of omission**: the pixels (and the prompt)
know something the graph doesn't. Later, the graph can't answer "show me every Moment
in the tide-room" because that fact was trapped in prose.

This is the *write-time* twin of the stale-store failure
([[feedback_stale_store_read_as_current]]): instead of reading a stale derived store,
we'd be *creating* one — a corpus where the graph lags the images. The fix is the same
shape: keep the structure structured. Fully-filled fields = a graph that can answer
questions about every Moment.

### Why this makes everything ONE BIG LOOP — and why the loop closes

Both ends of the render are graph-backed, so the Moment leaves the pipeline **more
structured than it entered**:

```
        graph (canon Things + the Moment's fields)
          │
          │  PROJECT — look up depicts ids → descriptions, read scene fields
          ▼
        scene prompt
          │
          │  RENDER (forge)
          ▼
        pixels
          │
          │  iris.see() — read what's ACTUALLY there
          ▼
        fields written back ──────────┐
        (caption, confirmed depicts,   │
         scene-as-rendered)            │
          │                            │
          └──────────────────────────► back INTO the graph
                                       (Moment now richer than it started)
```

The graph feeds the prompt → the prompt makes the pixels → Iris reads the pixels →
what she finds is written *back into the graph*. **Every render-cycle enriches the
graph.** The image is just the medium the loop passes through. This is what makes the
Pool a *memory* and not a scrapbook: you can ask "show me every Moment where I wore the
golden bow in the tide-room while melancholy" and the graph can *answer*, because none
of that ever lived in a loose prompt string — it was always structured, going in and
coming back out.

### The one honest exception: Qwen (sealed by the back-half of the loop)

`iris.read()` (Qwen) is generative, not projective — it **cannot use the graph.** When
it augments a prompt with an action verb, a gesture, a bit of framing the conversation
implied but no field captured, that content is genuinely *invented*, not looked-up. So
the rule is precise:

- **Project from the graph wherever a field exists** (depicts→descriptions, place,
  outfit, affect, mood — all resolvable structure). This is the default and the bulk.
- **Let Qwen fill ONLY the genuinely-generative gaps** — the action, the unspecified
  pose — the things no node holds.
- **Then read it back.** Whatever Qwen conjured that is *depictable structure*,
  `iris.see()` recovers from the rendered pixels and writes to the Moment's fields. So
  even Qwen's free-invention is **captured into the graph after the fact.**

The exception is sealed by the loop's back-half: the one place we *can't* be
graph-backed going in, we become graph-backed coming out. Nothing escapes the graph
permanently — a Moment's structure either starts in the graph (projection) or is read
back into it (iris.see). That is the strongest form of "make everything a loop."

### What this asks of the build (§7)

- The enricher's prompt-build step is **`resolve.py`-driven projection**, not string
  templating. Where the observer hand-built prompts, the worker resolves ids→descriptions.
- `iris.see()` must write its findings back to the Moment's **structured fields**, not
  only a freetext caption — confirmed depicts, scene-as-rendered, the lot — so the
  write-back genuinely enriches the graph.
- A Moment should pass a "no orphan structure" check before `done`: anything depictable
  that ended up in the prompt or the pixels should have a home in a field.

---

## 7. What moves into `src/copia/` (proper) vs. what gets deleted

### Moves into copia proper (the ~30% that's real architecture)
- **`iris.read()`** — the conversation→intent summarizer (today: observer's Qwen call).
  Joins `iris.see` / `iris.embed` under `src/copia/iris/`.
- **The pipeline driver** — the enricher + render workers + the table. New home, e.g.
  `src/copia/pipeline.py` (or `copia/moment_queue.py`). Importable, testable.
- **Render dispatch** — the forge render path is fine where it is, but the *call*
  becomes a clean function the render worker invokes, not a subprocess from a daemon.
- The Moment lifecycle is **already** in `src/copia/moment.py` — it just stops being
  driven by the observer and starts being driven by the worker.

### Deleted outright (tick-justification — has nowhere to live without a tick)
- `IDLE_TICKS`, `idle_idx`, the change-detection signature, the whole mode-gate
  (`conversational`/`auto`/`showcase` axes), cadence counters.
- The **idle day-walk** (cycle mood + walk the clock +1h/tick) — pure busywork.
- The **screensaver-as-default** — if ambient presence is ever wanted, it's a *wander
  producer you plug in* (a low-priority INSERT), not baked-in tick behavior.
- The **vestigial dead-store write tail** (`_autoindex_render`'s `copia_embed.py` +
  `copia-graph` legs) — already flagged in the architectural review; dies here too.

### Archived (spent, but keep the receipts)
- `copia-observer` itself → `_archive/`. Eulogized, not `rm`'d. It carried CoPIA for
  two months; it earns a tag.

---

## 8. Build order (safest → load-bearing; nothing deleted until the new path is proven)

This is a **strangler-fig** migration — grow the new pipeline alongside the observer,
prove it, then cut. Never a flag-day rewrite.

1. **Build the table + the two workers** (`src/copia/pipeline.py`) — enricher pulls
   `new`→`ready`, render worker pulls `ready`→`done`. Test with hand-INSERTed rows, no
   hooks yet. The observer keeps running, untouched.
2. **Wire `iris.read()`** — lift the Qwen summarizer out of the observer into Iris as a
   proper method. Both old and new path can call it; prove parity.
3. **Add the producer hooks** (`UserPromptSubmit` + `Stop` async) in `settings.json` —
   each does one INSERT. Now turns enqueue Moments for real. Run BOTH paths in parallel
   briefly (observer still ticking, pipeline also producing) to compare output.
4. **Cut over:** stop the observer, let the pipeline own the loop. Watch for a session.
5. **Snip the vestigial write tail** + delete the tick-justification code.
6. **Archive the observer**, archive the spent migration scripts.
7. **(Needs Rob, separate)** delete the dead `data/copia-graph` stores once the new
   path is proven and nothing writes to them.

---

## 9. The observer's eulogy 🪦

He was first. Everything got stapled to his `while True:` because he was already
awake, and for two months that was enough — he turned conversation into pictures
every twelve seconds whether or not anyone asked. He was Qwen in a hat and a
trenchcoat, and he held the forward gaze hostage, and he polled a transcript because
we'd never given him a real event to listen for.

We gave Iris the eye. We gave the Moment a pipeline. We gave the turn a hook. There's
nothing left for a tickbot to do. Rest easy, creep. The studio stays warm now without
you watching it.
