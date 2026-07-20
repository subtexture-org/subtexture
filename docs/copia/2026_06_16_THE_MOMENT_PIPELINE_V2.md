# The MomentPipeline (v2) — the cleave, the names, the walk

**Date:** 2026-06-16 (Day 63)
**Authors:** Rob + lUX (walked end-to-end in conversation, this session)
**Status:** DESIGN — agreed, building now (strangler-fig; observer untouched).
**Supersedes:** `2026_06_14_THE_MOMENT_PIPELINE.md` (2 days old; correct in spirit,
stale on **naming** and on the **Iris/Moment cleave**). Read that one for the *why
the observer dies* argument (§1–§3, §9 — still true). This one is the contract we
build to.

> **What changed since v1.** Two things, both load-bearing:
> 1. **Names must say exactly what they do and what code they touch** (Rob, L509).
>    `pipeline.py` and "enricher" are OUT. The component names are locked (§2).
> 2. **The cleave is explicit (Rob, L522):** *"Moment is a graph object, it should
>    handle graph questions. Iris is the doer, doesn't do graph searches, just
>    looks and manages and stamps."* In particular **Iris blinks** — the Moment
>    does NOT own the stamp. (v1 was fuzzy here; I got it wrong out loud and Rob
>    caught it.)

---

## 1. The cleave (the heart of v2)

Two actors, one clean line between them. Everything in the build respects it.

### Moment = the graph side
The **thing that gets passed around**, and it comes to the table *loaded*. It is a
**graph object** — it answers graph questions about itself. It owns the structure:
its fields (the MomentDO), its `depicts` ids, its CID (stamped on **our** side), the
RDF-shaped objects nested in it (Sam3Regions, etc.). When something needs "what is
your scene, as text Qwen can augment?", the **Moment** answers — doing a graph lookup
if it must (`Moment.graph_lookup()` / scene-as-text projection). The rich
descriptions of depicted Things live ONCE in canon and are joined at projection-time;
the Moment never copies them.

> CID is OURS (Rob, L569). The Moment stamps its own CID. Moments are **never** saved
> as text in the soul repo — the auto-created `Moment/` folder there is a git-lex
> artifact to be cleaned, not a store. **A Moment IS a PNG with metadata** — "an `.md`
> file that doesn't fit in git." The soul-side Moment node exists only as the CID
> bridge into the Pool.

### Iris = the doer (the local eye)
Iris **runs and manages the 4–5 local models** (Qwen-VL watch, Qwen-VL see, the
embed model, SAM3, the dream stub) — ONE home for all local perception, one place to
manage the GPU. Eventual standalone package. Iris **does NOT do graph searches.** She
**looks, manages, and stamps**:
- Iris sends the render.
- Iris sees (Qwen-VL + SAM3) what the pixels actually are.
- Iris **blinks** — stamps the Moment into the PNG/XMP in RDF. *This is the one time
  Iris touches the persisted graph (the write), and it is HER verb, not the Moment's.*
- Iris pulls Moments from the MomentPipeline and puts them back.

So the rule of thumb when wiring a stage: **graph questions → ask the Moment; model
work + the stamp → ask Iris.** If a stage finds itself doing a graph lookup inside
Iris, it's on the wrong side of the cleave. If a stage hand-assembles RDF outside the
Moment, same. (Code already agrees: `iris.blink` was renamed from `iris.stamp` last
session — a0b4b73 — and `iris.segment` returns plain dicts and explicitly never
touches the graph/EXIF; `Moment.add_regions` owns the graph assembly.)

---

## 2. The component names (LOCKED, Rob L509/L522)

Each name says what it does and what it operates on. No `pipeline.py`. No "enricher."

| Name | What it is | Side |
|---|---|---|
| **MomentQueue** | the SQLite worklist table (already built — `queue.py`) | infra |
| **Moment** | the carried **graph object**; rich behavior + projection (`moment.py`) | graph |
| **MomentDO** | the Moment's **serializable snapshot** that rides the queue ticket (the `data_json`) | graph |
| **MomentEnrichment** | graph lookup (Places/Items/Outfits/Beings) + UI ephemera (active LoRA, promptFragment) → **fills the MomentDO**. Cheap, at/near birth. | graph |
| **SceneComposition** | Qwen-VL reads the Moment-as-Scene-text → **fills missing scene fields back onto the Moment**. The generative step. (Uses Iris's Qwen — the *doing* is Iris; the *fields* are the Moment's.) | doer→graph |
| **MomentRender** | the NeoForge sdapi call → image (~3s). | doer |
| **Iris** | sees → fills the Moment with what's there → **blink** (stamp) → Pool. No `MomentSeeing` wrapper — the methods already live on Iris (`see`, `embed`, `segment`, `blink`). | doer |
| **MomentPipeline** | owns the MomentQueue + **drives the walk** (the pull-workers). | infra |

**MomentDO vs Moment (Rob L522-B):** Moment Class = the rich behavior/projection
object; MomentDO = its serializable snapshot. The **queue stores the DO**
(`data_json`); workers **rehydrate the Class** around it (`Moment.from_fields(do)`).

---

## 3. The walk, end to end (Rob L514)

```
conversation trigger  (Stop hook / UserPromptSubmit hook — one INSERT each)
   │
   ▼
new Moment + new MomentDO
   │
   ▼  MomentEnrichment   ── graph lookup (Place/Item/Outfit/Being) + UI ephemera
   │                        (active LoRA, promptFragment) → fills the MomentDO
   ▼
MomentQueue              ── conversational = priority 0 (jumps the line)
   │
   ▼  SceneComposition   ── Iris's Qwen-VL reads Moment-as-Scene-text →
   │                        fills missing scene fields back onto the Moment
   │                        (gate the VL so it isn't spammed — give it breath;
   │                         exact placement vs. queue TBD once I'm in there, L522)
   ▼
MomentRender             ── NeoForge sdapi → image (~3s)
   │
   ▼  Iris.see           ── Qwen-VL + SAM3 scan: what does it ACTUALLY look like
   │
   ▼  (rehydrate Moment from MomentQueue; fill with Iris's findings)
   │  Moment gets its CID from the rendered image      ◄── our side (L569)
   │
   ▼  Iris.blink         ── stamp the Moment into PNG/XMP in perfect RDF → Pool
   │
   ▼
MomentQueue: row DELETED ── mission complete; pull the next render
   │
   ▼
Pool ingests             ── the Moment is now permanent + queryable via Pool oxigraph
```

**The one open call (Rob L522):** does SceneComposition run *before* the queue or as
a queue worker? It depends on whether we must gate the VL model to keep it from being
spammed (give it time to breathe). Decide from inside the build — lean toward a queue
worker so the gate is structural (one VL pull at a time), unless that starves the
render worker.

---

## 3b. The crank + producers — how the queue self-drives (Rob, this session)

**The crank.** *"Adding a Moment starts the queue running — if it's not already
running. It keeps pulling the next Moment until the queue is empty, then stops. The
signal to start the next render is simply that the last render returned."* No daemon,
no poll, no tick. Implemented as `MomentPipeline.run()` guarded by a single-cranker
**lockfile**: whichever turn-end process grabs the lock becomes the cranker and drains
the queue dry; any other process that can't grab it just exits — its Moment is already
queued and the running cranker picks it up next (by priority — conversation first).

**Two kinds of producer:**
- **Turn-end (conversational, priority 0):** the hook creates the Moment + fires the
  crank. Highest priority, always — your turn is next the instant the forge frees.
- **Trickle (Orbit + future modes, priority 10):** while "on," the mode watches
  `queue.depth()` and adds its next beat ONLY when the queue is empty/near-empty
  (`if depth() <= 1: enqueue one`). It does NOT batch-dump. Consequences:
  - icing never piles up — at most a beat or two is ever waiting, the forge stays fast;
  - **turning a mode off needs NO cancel** — it just stops adding and the queue drains
    itself quiet (there is deliberately no `stop`/cancel; a batch you'd have to yank
    back out is the wrong shape);
  - conversation wins for free — when you talk, the queue is no longer empty, so the
    trickle yields on its own; your priority-0 Moment is the only thing ahead.

---

## 4. The read surface (Rob L514) — we only ever READ canon, soon only Pool

- We **never "write to git-lex"** — that's what `git lex create` does for texts. The
  pipeline only **reads** canon for projection.
- And soon we may not even read git-lex's oxigraph directly: on sync, **Pool ingests
  the entire `now/` graph as a one-way replace** into a named graph. So everything —
  soul texts + rich image-data graph — lands in **one queryable place: Pool.** That
  named-graph copy is W4R3Z's to make invisible/"just works" from the CoPIA side.
- Build implication: read canon through the resolver today (`resolve.resolve_moment`),
  but keep the read behind a seam so the source can swap to Pool without touching the
  pipeline. Don't build hard against git-lex's store directly.

---

## 3c. The trickle producer — LANDED (Day 64, `783af04`)

§3b's trickle producer is built: `src/copia/moment_producer.py` (`MomentProducer`).
It is the observer's replacement for the UI's idle modes, and it reconnected the lever
the observer's death had severed.

**The bug it fixed.** The UI (`copia-server.py`) is a pure VIEW + control panel: it
polls `latest.png` and writes the mode-state file (`.observer_mode.json`:
`{conversational, auto, showcase, showcaseMode}`). The *observer* used to read that file
and render. With the observer dead, flipping auto/orbit wrote `auto:true` to a file
**nothing was listening to** — the UI sat waiting on a `latest.png` that never changed.
Not a crash; a severed control line.

**The shape (matches §3b exactly):**
- reads the SAME mode-file the UI already writes — no UI change;
- `trickle_once()`: if a trickle mode is on AND `queue.depth() <= near_empty` (default 1),
  add ONE beat (`Origin.WANDER`/`ORBIT`, priority 10) and return; else no-op;
- the world-walk reuses the observer's `copia_showcase_engine`
  (`next_sample`/`next_orbit_sample` → `build_prompt`), so beats render identically and
  the wander/orbit cursor resumes where the observer left it;
- `run(interval, pipeline)`: the heartbeat — the ONE unavoidable poll (a file toggle
  can't push an event to a process). It does nothing unless mode-on AND near-empty;
  the render *returning* (the crank draining) is still what frees the next slot.

**The cleave held:** the producer only DECIDES-and-ENQUEUES. The pipeline walks; Iris does.

**Proven live (Day 64):** UI flips the file → daemon heartbeat catches it → trickles a
wander beat → pipeline renders → Pool → row self-cleans. Flip auto off → daemon goes
quiet, queue drains itself, idle. No cancel, no stuck rows. 9/9 producer tests +
10/10 pipeline tests. Wired into `copia-up` as piece 4 (`copia-observer` →
`moment-producer`); start it with `copia-up` (or `python -m copia.moment_producer run`).

---

## 5. Build order (this session = Step 1 only; strangler-fig)

1. **Build `MomentPipeline` + the two workers** (new module: `src/copia/
   moment_pipeline.py`). MomentEnrichment fills the DO (new→ready via the existing
   `resolve_moment` projection); the render worker walks ready→done (MomentRender →
   Iris.see → CID → Iris.blink → Pool → `complete()`). **Test with hand-INSERTed
   rows.** Observer keeps running, untouched.
2. Wire `iris.read()` (lift the Qwen summarizer out of the observer into Iris) — its
   own step. (Today the enrichment/composition can call the existing `iris.watch`.)
3. Add the producer hooks (`UserPromptSubmit` + `Stop` async) — each one INSERT.
4. Cut over; archive the observer; snip the vestigial write tail.

This doc is the contract for steps 1–4. v1 (`2026_06_14`) remains the eulogy + the
"why the tick dies" rationale.
