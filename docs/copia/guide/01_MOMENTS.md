# Moments — the unit of CoPIA

> Part of the CoPIA **guide** (`docs/guide/`): evergreen reference, kept in sync with
> the code. Dated session logs live one level up in `docs/`.

A **Moment** is one rendered instant of our visual world — a single PNG, but really a
graph citizen: an RDF object that happens to be stored *as* an image. The PNG's XMP
packet holds its structure (who's in frame, where, the camera, the lineage); the pixels
are the body. Everything CoPIA does is born, walked, and archived as a Moment.

This guide walks its life: how one is **instantiated**, how it enters the **MomentQueue**,
**what it can do** (its key methods), and then the **full lifecycle** end to end.

---

## 1. What a Moment is

```mermaid
flowchart LR
    M["Moment (the DO)"] -->|depicts| C["cast: Being(s), Place, Outfit"]
    M -->|camera/pose/action| V["scene vocab (graph ids)"]
    M -->|source| S["prior Moment (lineage)"]
    M -->|blink| P["PNG-XMP (RDF) — the body"]
    P -->|cid| Pool["Pool — archive of record"]
```

The governing idea, repeated in nearly every method's docstring:
> **The Moment owns the reach** — it answers questions *about itself* by going to the
> graph, the Pool, or its own render receipt. The engine (`resolve.py`, the pipeline)
> just calls it. A Moment isn't a passive bag of fields; it's the thing that knows how to
> project its own scene, stamp itself, and find its own ancestors.

---

## 2. How a Moment is instantiated

There are three ways one comes into being — same class, different doorways:

| Constructor | Born from | When |
|---|---|---|
| `Moment()` / `__init__` | nothing (empty DO) | a fresh blank, filled field by field |
| `Moment.from_fields(data)` | a dict of fields (legacy or DO-canonical keys) | **the live path** — rehydrating the Moment that rode a queue ticket |
| `Moment.from_png(png)` | an existing PNG's XMP | reading a Moment back off disk (gallery, re-keep, lineage) |

`from_fields` is the workhorse: it folds legacy Capitalized keys to DO-canonical names,
drops keys with no ontology home onto `.extras` (so nothing is silently lost), and skips
empties. `from_png` is the inverse — it reads the copia: XMP back into a live DO and sets
`momentId` from the cid.

**Instantiation is cheap and structural.** A born Moment knows *who* it is (its fields)
but hasn't yet reached out to the graph or the forge — that happens in the lifecycle.

---

## 3. How it enters the MomentQueue

A Moment doesn't render itself. It rides a **ticket** through a self-cleaning SQLite
worklist (`Pool/queue/moments.db`) — the queue holds in-flight working-state; the Pool is
the archive. Tickets are INSERTed from two sources, and **conversation enqueues on BOTH
sides of every exchange**:

```mermaid
flowchart TD
    U["You submit (UserPromptSubmit hook)"] -->|turn-cranker| Q[(MomentQueue)]
    L["I finish a turn (Stop hook)"] -->|turn-cranker| Q
    P["Producer (trickle daemon)"] -->|keeps queue non-empty| Q
    Q --> E["enrich → render → see → row deletes"]
```

- **The two turn-hooks are twins.** A conversation turn *ending* is the event — and a turn
  ends twice per exchange: `UserPromptSubmit-copia-moment.sh` fires when **you** submit;
  `Stop-copia-moment.sh` fires when **I** finish a reply. Each reads the event's
  `transcript_path` and fire-and-forgets the same cranker (`copia.moment_pipeline turn`),
  detached so the ~3s render never blocks the conversation. Conversational tickets are
  **priority 0** (they jump the line). *Every beat from both speakers births a render —
  that's why the flow feels alive when we talk.*
- **The producer** (`moment_producer run`) trickles wander/continuous beats so the queue
  never starves when you're quiet, then drains everything to pixels.

> **Why two fire-and-forget crankers don't collide:** a single-cranker lockfile. If a
> render is already in flight when the second hook fires, that second `turn` just enqueues
> its Moment and bows out — the running cranker picks it up next by priority. Two turns in
> quick succession never double-paint.

A ticket carries the Moment's fields as a serialized DO. Its life is a small state
machine: **`NEW → ENRICHING → READY → RENDERING → SEEING → done`** (the row deletes when
the Moment is safely in the Pool).

---

## 4. What a Moment can do (the pivotal methods)

These are the methods that matter — each one is the Moment *answering a question about
itself*:

- **`scene_graph(canon_root)`** — projects its scene from the graph: resolves its
  `depicts` ids → each Thing's description + scene defaults, returning the bundle the
  render path uses. *Graph for structure, file-body for description.* This is the Moment
  reaching into the canon to assemble what it depicts.

- **`blink(png)`** — the keystone. Writes its whole graph into the PNG's copia: XMP (each
  field serialized per the ontology — scalar vs rdf:Bag/Seq), and sets `momentId` from the
  cid. *The eye blinks → the moment is committed.* **The one place the doer writes graph.**
  Only non-empty fields are written, so a sparse Moment stamps only what it has.
  *(⚠ Supersession, 2026-08-04: "sets `momentId` from the cid" is current-code-true and
  retired by the ratified Horae direction — identity moves to intent-time minting; blink
  keeps stamping the graph, but `momentId` will pre-exist it and cid demotes to a derived
  fact, its addressing role replaced by Pan's identifier (likely `mediaId`). Full notice +
  receipts: `02_SOURCES_AND_LIFECYCLE.md` §"The key invariant". — th34)*

- **`gather_provenance(png)`** — gathers its own render receipt (model / loras / steps /
  seed / dims) from the **one authoritative source**: the `<png>.request.json` sidecar
  the render step wrote next to the pixels. Same shape as `scene_graph()` — the Moment owns the
  reach. (This replaced a two-decoupled-reads bug where provenance was assembled from the
  manifest + the live LoRA tray, stamping the wrong stack.)

- **`source_records()` / `source_image()`** — pulls its **lineage** live from the Pool:
  the prior Moments it descends from, fetched lazily by their cids. Best-effort — a missing
  ancestor is skipped, never raises. Lineage is a hint, not a hard dependency.

- **`fill(**fields)`** — folds new fields onto the DO (blank-only by convention in the
  pipeline, so a render-receipt never clobbers a pre-set scene field).

- **`from_fields` / `from_png` / `to_md` / `cid`** — the in/out edges: rehydrate from a
  ticket, read back from a PNG, serialize to markdown, compute the content id.

---

## 5. The full lifecycle

One Moment, from your turn to the Pool:

```mermaid
sequenceDiagram
    autonumber
    participant U as Turn ends (you OR me)
    participant Q as MomentQueue
    participant Pi as Pipeline
    participant M as Moment
    participant I as Iris (the eye)
    participant F as forge
    participant Pool as Pool

    U->>Q: turn-hook (UserPromptSubmit / Stop) INSERTs ticket (NEW)

    Note over Pi,M: ENRICH  (NEW→READY)
    Pi->>Q: claim NEW
    Pi->>M: from_fields + scene_graph (project scene)
    Pi->>I: compose the generative gap (fill UNSPECIFIED)
    Pi->>Q: write prompt+fields → READY

    Note over Pi,F: RENDER  (READY→SEEING)
    Pi->>Q: claim READY
    Pi->>F: render step → forge (armed LoRA tray, steps, dims)
    F-->>Pi: PNG + request.json
    Pi->>M: gather_provenance (own the receipt)
    Pi->>M: blink → stamp graph + set cid
    Pi->>Q: → SEEING

    Note over Pi,Pool: SEE + ARCHIVE
    Pi->>I: see(png) → fill what's actually there → re-blink (best-effort)
    Pi->>Pool: PNG at blob/image/<cid>
    Pi->>Q: row deletes (done)
```

### The CLEAVE — the one thing to remember
> Rendering and stamping are **Iris's** doing (she runs the forge surface, owns the blink
> call). The cid and the *fields being stamped* are the **Moment's** (its identity, its
> graph structure). The pipeline marries them and deletes the ticket only when the Moment
> is safely in the Pool.

And the property that makes it robust: **the render is safe before the see-pass runs** —
stamped, CID'd, in the Pool. Iris seeing the pixels is *enrichment, never a gate*, so a
vision hiccup can't strand a ticket.

---

## Where to go next in the guide
- **02 — The Queue & the two drainers** (turn-hook vs producer, the state machine, locks).
- **03 — The graph: Beings, Places, Outfits, depicts & the chevron grammar.**
- **04 — Render dispatch & the portable backend (forge profiles, the armed LoRA tray).**

*(Companion: `docs/2026_06_21_RENDER_LIFECYCLE_MAP.md` is the dated, more detailed
render-path snapshot this guide chapter distills.)*
