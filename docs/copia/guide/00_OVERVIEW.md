# CoPIA — the top-level view

> Part of the CoPIA **guide** (`docs/guide/`). This is the orientation map — read it
> first, then `01_MOMENTS.md` (the unit) and `02_SOURCES_AND_LIFECYCLE.md` (where they
> come from + how they fill).

CoPIA renders our visual world one **Moment** at a time. The whole system is three roles
around a worklist: something **feeds** moments in, a **queue** holds them, and a **driver**
walks each one to a finished render in the Pool.

---

## The three roles (clearing up "the pipeline")

"The pipeline" is loose shorthand. Precisely, there are **three classes with three jobs**:

| Role | Class | File | What it does | Metaphor |
|---|---|---|---|---|
| **FEED** | `MomentProducer` | `moment_producer.py` | decides *what* to make when the belt is idle (trickle/wander/orbit beats) | puts items **on** the belt |
| **HOLD** | `MomentQueue` | `queue.py` | the SQLite worklist — tickets, states, priorities | the **belt** itself |
| **DRIVE** | `MomentPipeline` | `moment_pipeline.py` | claims tickets, walks each through `enrich → render → see` | the belt **operator** |

> So **"the pipeline" = the whole assembly**, but **`MomentPipeline` = just the driver.**
> Feed → Hold → Drive. The hooks (turn-ends) and the producer both FEED; the queue HOLDS;
> the pipeline DRIVES; Iris + the forge are the DRIVE's hands.

---

## The directory at a glance

```mermaid
flowchart TB
    subgraph FEED["FEED — what to make"]
      HK["turn-hooks<br/>(UserPromptSubmit + Stop)"]
      PR["MomentProducer<br/>moment_producer.py"]
      SH["share / share_hook<br/>(ingest outside media)"]
    end

    subgraph HOLD["HOLD"]
      Q[("MomentQueue<br/>queue.py · SQLite")]
    end

    subgraph DRIVE["DRIVE — the operator + its hands"]
      PI["MomentPipeline<br/>moment_pipeline.py"]
      MO["Moment<br/>moment.py"]
      RES["resolve.py · prompt_compose.py<br/>staging_memory.py"]
      IR["Iris (:7799)<br/>the eye"]
      GEN["render step → forge<br/>(:7860 9b / :7861 4b)"]
    end

    POOL[("Pool<br/>blob/image/<cid> + .npy")]
    UI["copia-server :8788<br/>+ copia.html (studio UI)"]

    HK --> Q
    PR --> Q
    Q --> PI
    PI --> MO
    PI --> RES
    PI --> IR
    PI --> GEN
    GEN --> POOL
    MO -->|blink| POOL
    SH -.skips queue.-> POOL
    UI -.drives + watches.-> Q
    UI -.reads.-> POOL
```

Supporting modules (the DRIVE's toolbox): `base.py` + `ontology.py` (read/write fields per
the ontology), `substrate.py` (where the bytes live), `config.py` (resolve stack paths +
the active render profile), `gen_dataobjects.py` (generate the typed DOs from the ontology).

---

## Several moments flowing through the queue (the live picture)

At any instant the queue holds **multiple tickets in different states**, draining by
priority. This is what "the pipeline running" actually looks like:

```mermaid
flowchart LR
    subgraph Q["MomentQueue — many tickets at once"]
      direction TB
      T1["#A conversational · SEEING<br/>(P0 · my last reply, almost done)"]
      T2["#B conversational · RENDERING<br/>(P0 · your turn, forge painting)"]
      T3["#C ui-request · READY<br/>(P1 · a settings steer, prompt set)"]
      T4["#D wander · NEW<br/>(P2 · trickle, just enqueued)"]
      T5["#E wander · NEW<br/>(P2 · trickle, waiting behind P0/P1)"]
    end

    PI["MomentPipeline<br/>(single-cranker lock)"]
    PI -->|claims TOP by priority| T2
    T1 -.async see-pass.-> POOL[(Pool)]
    T2 -->|next: blink → Pool| POOL

    note["Priority lanes (Day 74):<br/>P0 conversation jumps the line ·<br/>P1 ui-steer ahead of trickle ·<br/>P2 wander drains only when P0+P1 empty"]
```

How to read it:
- Tickets enter at `NEW` and walk `NEW → ENRICHING → READY → RENDERING → SEEING → done`.
- **Priority is derived from origin**, so a P2 wander can *never* jump ahead of a P0
  conversation — the structure does the deferring, not a scheduler tick.
- A **single-cranker lock** means exactly one render is in flight at a time; other
  tickets wait their turn. Two turn-hooks firing close together just enqueue and bow out —
  the running cranker picks them up next by priority (no double-paint).
- The **See stage is async + best-effort** (Day-74 Fix 3): a ticket that's rendered +
  stamped + in the Pool can finish its See later without blocking the render loop. *(This
  is exactly the stage the 9B batch-render idea is about — when render outruns See.)*

---

## The studio (where you stand)

`copia-server.py` (:8788) serves `copia.html` — the studio UI. It doesn't render; it
**drives and watches**: flips the backend (remote↔local), arms the LoRA tray, sets keeper
locks (which enqueue P1 `ui-request` beats), and shows the filmstrip of what's landed in
the Pool. Your turns (and mine) feed the queue through the hooks; the UI feeds it through
deliberate steers.

---

## Reading order
1. **00 — this overview** (the three roles + the live picture).
2. **01 — Moments** (the unit: what one IS, its methods, its lifecycle).
3. **02 — Sources & lifecycle** (the 7 doorways a Moment is born from; when its fields fill).
4. **03 — Conversational mode** *(next)* — chevrons, staging memory, keeper anchor, the
   two-viewpoint composition question.
