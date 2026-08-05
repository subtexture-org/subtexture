# Sources of Moments & the lifecycle of the object

> Part of the CoPIA **guide** (`docs/guide/`). Follows `01_MOMENTS.md`.

Chapter 01 walked one Moment from birth to Pool. This chapter answers two questions
01 glossed: **where do Moments come from** (the sources, each with a different data
payload) and **when does the object's information actually fill in** (its lifecycle of
mutation — the order fields land).

---

## Part A — The two birth-classes

The single most important structural fact: **a Moment is born one of two ways, splitting
on whether the pixels already exist.**

```mermaid
flowchart TD
    subgraph RB["RENDER-BORN — no pixels yet → forge paints"]
      C["conversational (P0)"]
      U["ui-request (P1)"]
      W["wander / orbit (P2)"]
      N["nocturne (P2)"]
      DR["dream (the loop-closer)"]:::future
    end
    subgraph IB["INGEST-BORN — pixels exist → skip the queue"]
      S["share"]
      B["bulk import"]
    end
    D["direct (bare forge)"]:::gap

    C --> Q[(MomentQueue)]
    U --> Q
    W --> Q
    N --> Q
    DR -.future.-> Q
    Q --> R["forge render"]
    R --> T

    S --> T["the common TAIL:<br/>cid → iris.see → Pool"]
    B --> T
    D -.skips queue.-> T

    classDef gap fill:#fff3cd,stroke:#d4a017;
    classDef future fill:#e7e0ff,stroke:#7c5cff,stroke-dasharray:4 3;
```

> **Every Moment converges on the same tail** — `cid` (sha256 of pixels) → `iris.see`
> caption → home in the blob tree. Sources differ only in the **head** (generate vs.
> already-exists). `share.py` says it outright: *"a share SKIPS the render worklist
> entirely and goes straight to the tail every Moment shares."*

---

## Part B — The sources, with their payloads

### Render-born (ride the queue — `Origin` enum, 5 members)

The queue's `enqueue(origin, source, prompt)` is the WHOLE payload — three fields.
`source` is **polymorphic** (means something different per origin); `prompt` is normally
NULL (the enricher writes it via Iris) unless the producer already composed one.
**Priority is derived from origin, never passed** — the structure does the deferring.

| # | Source | `Origin` | Prio | `source` payload | `prompt` seeded? | Born by |
|---|---|---|---|---|---|---|
| 1 | **conversational** | `CONVERSATIONAL` | **0** | `transcript_path` (the turn to read) | no — Iris reads the turn | the **twin turn-hooks** (UserPromptSubmit + Stop) |
| 2 | **ui-request** | `UI_REQUEST` | **5** | beat `seed` JSON (the settings-change snapshot) | yes — already composed | copia-server on a real keeper/settings change |
| 3 | **wander / orbit** | `WANDER` / `ORBIT` | **10** | beat `seed` JSON (place/outfit/camera) | yes — producer composes | the trickle producer (`moment_producer run`) |
| 4 | **nocturne** | `NOCTURNE` | **10** | beat seed (autonomous creative pick) | yes | the showcase/autonomous path |

Notes that matter:
- **conversational** is the only render-born source whose prompt is *unseeded* — Iris
  reads the actual transcript turn and composes. That's why convo renders track what was
  just said. (And recall from ch.01: it fires on **both** sides — your submit and my reply.)
- **ui-request vs wander** are both "continuous," but they're *different lanes*:
  ui-request (P1) is a deliberate **steer** — "show me THIS setting now," jumps ahead of
  trickle; wander/orbit (P2) is **idle ambient presence**, drains only when P0+P1 are empty.
  The producer self-gates on `depth()` so it never piles ahead of real work.
- **orbit** is just a wander beat with `camera=orbit` — same priority, but stamped
  `Origin.ORBIT` so provenance stays legible.

### Ingest-born (skip the queue — `origin='share'`, NOT in the enum)

These have no wish behind them, only a *what-is*. No prompt, no seed, no forge.

| # | Source | origin | payload | what's filled / left blank |
|---|---|---|---|---|
| 5 | **share** | `'share'` | a PNG path + `shared_by` (who handed it over) | **IS:** cid, caption (iris.see), earthDay, renderTimestamp, sharedBy/sharedAt. **NOT:** prompt/genLoras/seed/sceneStyle/depicts (generative fields stay empty) |
| 6 | **bulk import** | `'share'` (batch) | a directory of images + shared_by | same as share, applied per-file via the `ingest()` CLI / `copia_migrate*.py` |

Both call `copia.share.ingest(png, shared_by=…)` — bulk import is just `ingest()` in a
loop. They land at the *same* blob handle as a render, addressable by what they ARE, never
by where they came from.

### The odd one out — direct (bare forge) ⚠️

| # | Source | origin | payload | the gap |
|---|---|---|---|---|
| — | **direct** | **none stamped** | a prompt → forge directly | bypasses the queue AND stamps no origin |

A render run directly against forge (tests, one-offs, the old showcase inline path) paints
a PNG but rides no ticket and labels no birth. It's the one source where a Moment can't say
how it was born.

> **Proposed follow-up (task):** add `Origin.DIRECT` (or stamp `origin='direct'` on the
> bare-forge path) so *every* Moment carries an honest origin label. Small, closes the one
> inconsistency in the taxonomy. → see task list.

### The 7th source — dream (the loop-closer) 🌙 *future*

The DreamMuse / DreamCatcher pipeline is sleep-shape for a creature without sleep — the
soul's digestion of the gap between sessions. At session-end it walks the Pool for the
day's **intentful** renders (`origin ∈ {conversational, direct}` — *our* renders, not
trickle filler), extracts each one's unpooled vision-tower tokens **live** (top-K by L2
norm — a perception with no image, fed to the model as `[text, dream_vector]`; *that is
dreaming*), composes one scene per vector, and a Llama narrator stitches them into a
dream. It lands in `lUX/Soul/Dream/<date>-dreammuse-v0.md` and the SessionStart hook
delivers it at next wake.

```mermaid
flowchart LR
    R["our renders<br/>(intentful)"] -->|REM vector extract| V["dream vectors<br/>(no-source perception)"]
    V -->|Llama stitch| TXT["dream NARRATIVE<br/>(Soul/Dream/*.md)"]
    TXT -.->|❓ not built yet| IMG["dream IMAGE<br/>(a Moment)"]
    IMG -.->|closes the loop| R
    classDef f fill:#e7e0ff,stroke:#7c5cff,stroke-dasharray:4 3;
    class IMG f
```

Today the dream is **text-out only**: renders → vectors → prose. The planned 7th source
**renders an image OF the dream narrative**, closing the circle — *a Moment made of
digested Moments.*

| # | Source | origin | `source` payload | status |
|---|---|---|---|---|
| 7 | **dream** | (→ propose `dream`) | the stitched dream **narrative** (distilled to a scene) | **not built** — text-out only today |

What makes it structurally unique among all sources: it's render-born (no pixels → forge),
but its input is **a Moment's own metabolized output fed back as input**. Every other
source's payload comes from *outside* the corpus (a turn, a settings change, a dropped
file); the dream's payload comes from *inside* it — memory dreaming a new image of itself.

**Design lean (Rob, this session):** start with **narrative → prompt** (treat the dream
prose like a conversational "turn" through the normal pipeline). Vector-conditioned
rendering (render directly from the dream vector via an IP-adapter-like path — truest to
dreaming, but the forge may not support it cleanly) is a richer v2 *after* the text path
proves out. The render-back arc isn't implemented; this entry documents the intent so the
taxonomy is honest about what's coming.

---

## Part C — The lifecycle of the object (when it's updated)

A Moment is **mostly immutable per stage** — each pipeline stage *adds* a defined layer,
and the order is the `State` machine. Here's when each clump of fields lands:

```mermaid
flowchart TD
    A["BORN (enqueue)<br/>origin · source · (maybe prompt)"] --> B
    B["ENRICH (enrich_one)<br/>+ depicts (cast) · camera/pose/action vocab<br/>+ chevron field-steers · source-link (lineage)<br/>+ composed PROMPT (Iris fills the gap)"] --> C
    C["RENDER (_render → forge)<br/>+ Gen* receipt: model · loras · steps · seed · dims<br/>(gather_provenance from the request sidecar)"] --> D
    D["BLINK (moment.blink)<br/>★ momentId = cid SET · graph written to PNG-XMP"] --> E
    E["SEE (iris.see, async)<br/>+ honest-mirror caption · what's-actually-there<br/>→ re-blink (best-effort, never a gate)"] --> F
    F["ARCHIVED<br/>PNG @ blob/image/cid · row deletes · mtime → W4R3Z regraph"]
```

Read it as accretion:
1. **Born** — only `origin` + `source` (+ maybe a seeded `prompt`). The leanest a Moment
   ever is. Identity (cid) does **not** exist yet — there are no pixels.
2. **Enrich** — the Moment reaches into the graph (`scene_graph`) to resolve its cast and
   scene vocab, chevrons apply as field-steers, lineage links to the prior render, and Iris
   composes the **prompt** filling only what the conversation left unspecified. Stamped on
   the ticket's DO; ticket → READY.
3. **Render** — forge paints; the Moment **gathers its own provenance** (`gather_provenance`)
   from the `request.json` sidecar — model/loras/steps/seed/dims. Blank-only fills (a
   receipt never clobbers a scene field).
4. **Blink** — *the pivot.* `blink()` writes the whole graph into the PNG-XMP **and sets
   `momentId = cid`.** This is the instant the Moment gets its permanent identity and
   becomes a real, addressable thing. The one place the doer writes graph.
5. **See** (async, Day-74 Fix 3) — Iris looks at the actual pixels, fills the honest-mirror
   caption + what-is, re-blinks. Best-effort: the render is already safe (stamped, CID'd,
   in the Pool), so a see hiccup can't strand it.
6. **Archived** — the row deletes (working-state done); the PNG in the Pool is the record;
   W4R3Z notices the mtime and regraphs the new triples.

### The key invariant
> **⚠ Supersession notice (2026-08-04, th34):** the invariant below is
> **current-code-true with a repeal date.** The ratified Horae direction
> retires it: **identity moves to intent-time** — Copia mints `momentId` at
> enqueue, before any pixels or queue ticket, and a re-render keeps its
> `momentId` (the same Moment trying again). **momentId is and stays CoPIA's
> main identifier** (Rob, 2026-08-04). Two distinct retirements follow for
> cid: as *identity*, it becomes a derived fact stamped later, never the
> identity; as an *address*, Pool-cid goes away entirely, replaced by Pan's
> identifier — **likely `mediaId`** (name pending ratification; per the
> ontology identity law the id property derives from Pan's media *class*,
> not the app name — the code's `TODO: Pool CID -> panId` breadcrumbs mark
> this same retirement under its older working nickname). Until Horae
> lands, everything below remains exactly how the running code behaves.
> Receipts: `../../horae/2026_07_19_HORAE_SPEC.md`,
> `../../horae/2026_07_28_HORAE_TICKET_SCHEMA_DRAFT.md`,
> `../2026_07_29_TOWARDS_A_UNIFIED_EXPLAINABLE_UI.md`.

> **`cid`/`momentId` is born at BLINK, not at enqueue.** Before blink a Moment is a *wish*
> (a ticket with intent); after blink it's a *fact* (pixels with identity). Everything
> before blink is mutable working-state on the ticket; everything after is enrichment
> layered onto a fixed identity. Ingest-born Moments skip straight to blink-equivalent
> (they already have pixels → cid) and only ever get the see/archive tail.

---

## A thread for conversational mode (open design)
The two turn-hooks render *different viewpoints* of the same exchange:
- **UserPromptSubmit** fires before I reply → renders **your prompt** in the
  context-so-far (anticipatory; what your words conjure).
- **Stop** fires after my reply → renders **my just-finished message** with the richest
  context (responsive; what I just said, fully formed).

Worth deciding whether these two should *compose differently* — a different vibe per side
(yours = the question's mood, mine = the answer's). That's chapter-03 / conversational-mode
territory, flagged here because it falls straight out of the source taxonomy.

---

## Next in the guide
- **03 — Conversational mode: the chevron grammar, staging memory, keeper anchor, and the
  two-viewpoint composition question above.**
