# 2026-06-21 — A Render's Lifecycle (the spine of CoPIA)

> **Historical note.** When this map was drawn, the render step was a standalone
> shell subprocess. That path has since been retired — renders now go through
> `poolqueue` → the Rust pool worker. Where this doc says "the render step,"
> read it as that worker; the two-stage queue/enrich/see spine below is unchanged.

The data-flow view: follow ONE moment from a turn-end event to a stamped render
in the Pool. This is the diagram that explains *behavior* — every other map
(topology, ontology, conversational loop) hangs off this spine.

Grounded in the live code (`moment_pipeline.py`, `moment_producer.py`), not memory.

---

## The two-stage pipeline (the big idea)

A Moment is NOT rendered in one shot. It walks a **self-cleaning SQLite worklist**
(`Pool/queue/moments.db`) through states, one stage per claim. Two drainers pull
from it:

- **the turn-hook** (`moment_pipeline turn`, fires per `UserPromptSubmit`) — INSERTs a
  conversational ticket the instant you speak.
- **the producer** (`moment_producer run`, the trickle daemon) — keeps the queue from
  going empty with wander/continuous beats, then drains everything to pixels.

The ticket's life: `NEW → ENRICHING → READY → RENDERING → SEEING → done (row deletes)`.
The Pool under each `cid` is the archive of record — the queue row is pure working-state.

```mermaid
stateDiagram-v2
    [*] --> NEW: turn-hook / producer INSERT
    NEW --> ENRICHING: enrich_one() claims
    ENRICHING --> READY: prompt + scene fields written back
    READY --> RENDERING: render_one() claims
    RENDERING --> SEEING: forge PNG + blink (CID set)
    RENDERING --> READY: forge blip → requeue (no orphan)
    SEEING --> [*]: iris.see backfill → row deletes
    note right of SEEING
        see-pass is BEST-EFFORT —
        render is already stamped+CID'd,
        a see hiccup never strands the ticket
    end note
```

---

## The full lifecycle (sequence)

```mermaid
sequenceDiagram
    autonumber
    participant U as You (turn)
    participant H as turn-hook
    participant Q as queue.db (SQLite)
    participant P as MomentPipeline
    participant M as Moment (graph citizen)
    participant I as Iris (:7799, the eye)
    participant F as forge (:7860 9b / :7861 4b)
    participant Pool as Pool (cid + .npy)
    participant W as W4R3Z

    U->>H: UserPromptSubmit
    H->>Q: INSERT ticket (NEW, transcript ref)

    rect rgb(238,244,255)
    note over P,I: STAGE 1 — enrich_one()  NEW→READY
    P->>Q: claim NEW → ENRICHING
    P->>M: _build_moment + resolve scene from graph
    Note over M: depicts (cast) · camera/pose/action vocab<br/>chevrons >>..<< → field-steers (sticky last-wins)<br/>source → prior Moment (lineage)
    P->>I: compose the generative gap (VL fills UNSPECIFIED)
    P->>M: _project_prompt (prompt_compose: beings + INTENT▸IDENTITY▸DESC)
    P->>Q: write prompt + scene fields → READY
    end

    rect rgb(238,255,244)
    note over P,F: STAGE 2 — render_one()  READY→done
    P->>Q: claim READY → RENDERING
    P->>F: render step → sdapi (armed LoRA tray, steps, dims)
    F-->>P: PNG + request.json sidecar
    P->>M: gather_provenance(sidecar) → fill Gen* fields (blank-only)
    P->>M: blink(png) — STAMP graph into PNG-XMP, set momentId = cid
    Note over M: the CLEAVE: Iris DOES (forge+blink),<br/>the Moment IS (identity + graph structure)
    P->>Q: → SEEING (moment_id, png_path)
    P->>I: see(png) — honest mirror, fill Moment, re-blink (best-effort)
    P->>Pool: PNG lands at blob/image/<cid>  (+ .npy if embed)
    P->>Q: row deletes (ticket done)
    end

    Pool-->>W: mtime bump → W4R3Z regraphs the new triples
```

---

## What each stage actually does (the code)

| Stage | Method | What it owns |
|---|---|---|
| **born** | turn-hook `enqueue_conversational` / producer `trickle_once` | INSERT a `NEW` row. Conversational = priority 0. |
| **enrich** | `enrich_one()` | Build Moment → resolve scene from the GRAPH → Iris composes the generative gap → write prompt+fields back → `READY`. Honors a pre-seeded prompt (producer-owns-prompt contract) without re-composing. |
| **render** | `render_one()` → `_render()` | Claim `READY` → run the render step to forge → `(png, provenance)` → `blink` stamps graph + sets `cid` → `SEEING`. Forge blip → requeue READY (no orphan, Day 74). |
| **see** | `_see_and_restamp()` | Iris looks at the actual pixels, fills what she sees, re-blinks. BEST-EFFORT — never gates completion. |
| **archive** | (implicit) | PNG at `blob/image/<cid>`; row deletes; mtime → W4R3Z regraph. |

### The CLEAVE (the conceptual heart)
> Rendering and stamping are **Iris's** doing (she runs the forge surface, owns `blink`);
> the CID and the *fields being stamped* are the **Moment's** (its identity, its graph
> structure). The pipeline driver only marries them and deletes the ticket when the
> Moment is safely in the Pool.

---

## Render dispatch (where the pixels come from)

At the time of this map, all renders funneled through one render step — a **fresh
subprocess every render**. That's why the studio UI can flip backends LIVE: the render step
reads `render-backend.json` (the runtime override) first, so the next tile uses the new
target with no daemon restart.

```mermaid
flowchart LR
    R[_render] -->|run| G[render step<br/>fresh subprocess]
    G -->|reads| O[render-backend.json<br/>runtime override]
    G -->|reads| C[copia.config.json<br/>render.profiles]
    G -->|armed tray| A[.armed_lora.json<br/>SOLE LoRA source]
    O --> RES{active profile}
    C --> RES
    RES -->|remote| F9[forge :7860<br/>Klein-9b · 9b LoRAs]
    RES -->|local| F4[forge :7861<br/>Klein-4b · 4b LoRAs]
    F9 --> PNG[PNG + request.json]
    F4 --> PNG
```

- **One resolver, three readers:** `_copia_config.sh` (bash), `copia.config.render_active()`
  (package), `_copia_config.py render_active()` (server) — all resolve
  *override-file ▸ render.active ▸ flat render.\**, none cached (override changes at runtime).
- **LoRA: the armed tray is the SOLE source.** Tray armed → those render; empty → base.
  No seed list, no profile policy. Arch safety is STRUCTURAL (a 4b forge only serves its
  own folder's 4b LoRAs).
- **Provenance:** `Moment.gather_provenance(png)` reads the per-render `request.json`
  sidecar — the ONE authoritative source (same idiom as `scene_graph()`). The Moment owns
  the reach; it does NOT read the live armed tray (that was the 9b-on-4b stamp bug).

---

## Settings as of Day 76
- **active:** `local` (4b, :7861) via the runtime override.
- **dims:** 1024×1024 square (both profiles + flat fallback). *Config is `@lru_cache`'d per
  process → a dims change REQUIRES a producer restart.*
- **steps:** 8.
- **i2i:** conversational mode is pure T2I (reference_strength DISABLED Day 59½);
  `reference_every_n=3`, `reference_anchor=keeper` retained for when i2i re-enables.

## The lighter-machine note (why this map matters)
The full local stack is: copia-server :8788 · producer · openiris :7799 · forge :7861 ·
Pool Door :8424 · the SQLite queue. The render path is `_render → render step → forge` —
everything else (enrich, see, embed, regraph) is enrichment around it. To run lean: the
forge is the heavy tenant; openiris + Pool Door can degrade gracefully (Iris falls back
in-process if :7799 is down; see-pass is best-effort). The queue + the render step + one forge
is the irreducible core.
