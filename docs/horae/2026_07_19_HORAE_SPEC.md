# Horae — the processing engine (queue + workers + orchestration + chevron expansion)

**Date:** 2026-07-19 · **Author:** Selkie (lUX, on Opus) · with Rob
**Status:** DRAFT / active design — *finding the shape, not performing certainty.*
Rob's frame: "not fully specced yet; the answer is 'I'm not sure' — but I'm
thinking Horae is the queue + workers + orchestration." This doc is where the
shape gets found. Decided vs. OPEN is marked at every fork.

> **One line:** Horae is the always-on Python engine that takes an enqueue,
> durably queues it, drains it with workers, and runs the multi-stage processing
> (render → compose → see → embed → land) that Iris orchestrates today —
> expanding chevrons on the way in. It owns its SQLite, its enqueue endpoint, its
> processing smarts, and a Python plugin library for custom processing (the
> chevron parser being the first plugin, owned by Selkie).

---

## 0. Where this sits in the v2 stack (the map, so nothing's confused)

The v2 rename + re-home, as Rob drew it 2026-07-19:

```
                        ┌─────────────── v1 (today) ───────────────┐
CoPIA ──enqueue(Rust wire)──▶ Pool Door :8424 ──▶ poolqueue.db (per-soul segment)
                                                        │
                                    Pool workers (Rust) drain ──▶ Iris (/run: render + orchestration)
                                                        │
                                                   Pool (storage + oxigraph graph)

                        ┌─────────────── v2 (becoming) ─────────────┐
CoPIA ──enqueue(PYTHON)──▶ HORAE ────────────────────────────────────────┐
                             │  owns: SQLite queue (per-soul) + workers   │
                             │  owns: enqueue endpoint (Python, not Rust) │
                             │  owns: orchestration (moved OUT of Iris)   │
                             │  owns: chevron expansion (Selkie's parser) │
                             │  plugin lib: custom processing steps       │
                             └──▶ Iris/Arke (pure render/compose backends)┘
Pan    = new Pool backend  (storage + graph)         ← replaces Pool
Syrinx = new Pool Door     (QUERY / read interface)  ← replaces the Door's read side
```

**The clean split v2 draws:** **reads** go through Syrinx (query interface over
Pan); **writes-that-are-work** go through Horae (enqueue → process → land into
Pan). Today the one Rust Door does both the read side AND the enqueue side; v2
cleaves them — Syrinx keeps the reads, Horae takes the enqueue+processing.

**What moves where (the three shifts Rob named):**
1. **Enqueue leaves Rust → Python.** The producer/wire that `poolqueue/client.py`
   POSTs to a Rust Door endpoint today becomes a Python enqueue *into Horae*.
2. **The per-soul SQLite + drain-workers pattern STAYS** — re-homed *inside* Horae.
   This is poolqueue's good core, kept and generalized, minus the Rust front door.
3. **Iris's orchestration moves INTO Horae.** The `/run` stage-machine (render →
   compose → see → embed → land) that Iris runs today becomes Horae's to own.
   Iris/Arke become *pure backends* Horae calls, not orchestrators.

---

## 1. What Horae OWNS (Rob's ruling, 2026-07-19 — this is decided)

Horae is **not** just-a-queue. It is the whole processing engine. It owns:

| # | Horae owns | today it lives in | note |
|---|---|---|---|
| 1 | **The SQLite queue** (per-soul) — NEW clean data model (§4), the poolqueue *mechanism* only | poolqueue.db (`.lex/queue/`) | durable worklist; mechanism kept, schema redesigned |
| 2 | **The enqueue endpoint** | Rust Pool Door `/queue/enqueue` | becomes Python |
| 3 | **The processing smarts (orchestration)** | Iris `/run` stage-machine | the big move |
| 4 | **Chevron expansion** | copia (coquette / the expander path) | Selkie writes/owns the parser |
| 5 | **A Python plugin library** for custom processing | — (new) | e.g. the chevron parser is plugin #1 |

**The decided core:** queue + workers + orchestration + chevron expansion in ONE
Python engine. Orchestration is *first-class inside Horae*, not a plugin and not
an external worker — this resolves the fork the earlier generic-queue draft left
open (that draft said "one worker draining a dumb queue"; Rob's ruling makes the
orchestration Horae's own).

---

## 2. Why the earlier "generic queue" framing is SUPERSEDED

An earlier draft (`docs/copia/2026_07_18_HORAE_GENERIC_WORK_QUEUE_SPEC.md`, now
**deleted** — Rob's call, 2026-07-19: "pretty basic, I didn't have enough context
to spec much at the time") framed Horae as a *generic, dumb durable queue* with
CoPIA as "customer #1" and orchestration living in a separate worker/plugin.
**Rob's 2026-07-19 direction reverses that:** Horae *owns* the processing smarts
and chevron expansion — it is a processing **engine**, not a neutral substrate.

What was worth keeping from that draft is folded in here, not lost:
- the **envelope-vs-payload seam** (§4 — typed envelope columns Horae owns, one
  opaque customer payload column);
- the **crash-durability reap** (§7a — `reclaim_stale`, worker-death recovery);
- the **Thallo/Auxo/Carpo roles** + "one worker, split on measurement" stance (§7b).

What died with it: the "Horae knows nothing about processing / CoPIA is just a
customer" framing — no longer true by design.

---

## 3. The stage-machine is already real (evidence from the live queue)

We don't have to imagine the orchestration — the dead-job errors in the live
`poolqueue.db` (read 2026-07-19) show the stage-machine that already exists,
just living in Iris's `/run`. Dead tickets failed at *named stages*:

```
render step: render 500 Internal Server Error
compose step: POST http://127.0.0.1:1215/compose: error sending request
/run orchestration: /run 400 Bad Request: package missing required `mode`
land PNG into blob tree: mkdir -p /Volumes/p02/... : Permission denied
see_only source missing on disk: ...
deref recaption moment_id → bytes: resolve recaption ...
```

So one ticket already walks: **deref source → render → compose → see → land →
(embed)**, with each stage able to fail independently. **Moving orchestration to
Horae means Horae owns this stage-machine** — the per-stage sequencing, the
per-stage error handling, and the transient-vs-terminal distinction (a `render
503` requeues without burning an attempt; a `400 missing mode` is terminal —
this logic exists in poolqueue's `requeue_transient` vs `fail`, Day 93, and
comes with the queue into Horae).

**This is the load-bearing insight:** the orchestration isn't new code to invent
— it's Iris's existing `/run` choreography, re-homed into Horae as an explicit,
inspectable stage-machine. The modes tell us the stages: `render_see`,
`compose_render_see`, `see_only`, `recaption_embed`, `update_meta`, `raw`.

---

## 3d. The end-to-end flow — the Moment as an XML document that accretes

> **⚠️ 2026-07-20 — likely SUPERSEDED in transport, see §3f.** The Moment's home
> is moving to the **Copia oxigraph**; only `momentId` + processing instructions
> ride the queue. The MAKE/PERCEIVE boundary (§3e) and single-writer-per-store
> discipline below survive unchanged; the XML-document-in-flight story does not.

Rob's framing (2026-07-19): the Moment rides through the pipeline as an **XML
document** — frontmatter that exists *before any pixels do* — getting **augmented
at each Horae stage**, and only serialized into the PNG's **XMP** at the very end,
when Pan lands it.

```
copia (or any caller)
   │  emits a Moment XML doc — pure INTENT, no body yet:
   │    <moment> chevron / cast(depicts) / scene-intent / render-intent </moment>
   ▼
HORAE  — MAKES the pixels; augments the intent-XML with make-time facts:
   │   expand   → + prompt (chevron→prompt, Selkie's parser plugin)
   │   compose  → + prompt, loras, dims
   │   render   → + pixels (the BODY is born here) + gen provenance
   │   (that's it — Horae does NOT perceive; see §3e)
   ▼
rendered image  +  intent-XML  ──▶  PAN
   │   PAN PERCEIVES EVERY INGESTED IMAGE (automatic, universal — see §3e):
   │     see → caption, seg(sam3), pose, embed → the OBSERVED fields
   │   PAN FUSES intent-XML (from Horae) + perception (Pan-generated) → Moment
   │   PAN writes the final PNG's XMP packet, ONCE:
   │     • Pan-XMP        — birth certificate (cid / blobPath / createdAt)
   │     • Copia Moment   — intent + perception, serialized to copia: XMP fields
   ▼
landed blob in the Pool (Pan) — fully perceived, by construction
```

**The key move: XML in flight → XMP at rest.**
- **XML is the transport + working format.** A Moment doc that starts as pure
  intent at enqueue (no PNG needed — this is why it's XML, not XMP: XMP only
  exists *inside* a PNG, XML exists on its own). Each Horae stage is a transform
  `XML → XML-with-more-fields`. The ticket's payload IS an evolving Moment document.
- **XMP is the storage form, written ONCE, by Pan, at landing.** Pan serializes
  the accumulated XML-Moment into the PNG's XMP packet + stamps its own
  birth-certificate fields.

**Why this is the right shape (and kills a whole bug class):** today, `copia_meta`
splices copia: fields into the PNG's XMP packet *mid-pipeline*, at multiple stages
— which is exactly where today's wounds live (the mangled `$the-` outfit tokens,
the silent-success recaption that reported `done` while stamping no caption, the
half-written packet). With XML-in-flight / XMP-at-rest, **no stage ever writes a
PNG's XMP mid-flow** — stages only add fields to the XML document; Pan is the
single, final XMP writer. The silent-success / packet-race class **cannot occur by
construction** — a stage either enriched the XML or it didn't; there's no partial
XMP serialization to go wrong.

**Consequence for §4 (the data model):** the ticket carries this **Moment XML
document** as it flows. Horae's own queue state (status, attempts, claim, timing)
is typed columns Horae owns; the Moment XML is the thing being processed. (One
schema the XML Moment and the XMP writer must agree on — declare once, no alias;
the spec is shared memory.)

**Fits the deep model:** *a PNG is an `.md` git can't hold — frontmatter = the
metadata, body = pixels.* The XML Moment gives the frontmatter an honest
independent life *before* the body exists, then Pan fuses it into the PNG at
landing. The Moment is a document that grows a body.

**OPEN (§8):** does the XML Moment ride *inside* the ticket row (self-contained)
or as a referenced blob the ticket points at? Small docs → inline; if
seg/pose/embed bloat it → reference. Lean: inline until measured.

### 3e. The Horae / Pan boundary — MAKE vs. PERCEIVE (Rob's ruling, 2026-07-19)

**Perception (see / caption / embed / sam3-segment / pose) is delegated to Pan,
not Horae.** Rob's reasoning: those steps *must* run for EVERY image that enters
Pan — a render, a drag-in import, anything. When a step is a universal invariant
of ingest, it belongs to the store's ingest path, not the producer's pipeline.

So the split falls on a real seam:

| half | owner | does |
|---|---|---|
| **MAKE the pixels** | **Horae** | expand chevron → prompt · compose · render · gen-provenance · render-server routing · render retry policy. Brings an image into being from intent. |
| **PERCEIVE + store** | **Pan** | on ingest, automatically, for EVERY image: see → caption → embed → sam3-segment → pose → fuse → stamp XMP → store. Understands and files every image. |

**Why this is better than Horae-perceives (a bug-class deleted, not patched):**
the ~5% missing-caption gap + the silent-success recaption we found 2026-07-19
existed *because* perception lived in the producer pipeline — a render could land
in the store WITHOUT being fully perceived (caption pass skipped/failed, image
still filed). Make perception **Pan's ingest invariant** — *nothing enters Pan
without being seen/embedded/segmented* — and an un-perceived image **cannot exist
in Pan by construction.** The missing-caption class is structurally impossible.
(Same shape of win as XML-in-flight killing the packet-splice bugs, §3d.)

**It also dissolves recaption:** re-captioning is no longer a Horae queue job —
it's "ask Pan to re-run its perception on an existing blob." A Pan operation, not
a round-trip through Horae. Cleaner.

**The two-author story (write it down so it can't rot):** the final Moment fuses
fields from two authors —
- **Intent fields** (Horae-carried, from the caller): chevron, cast (depicts),
  scene-*narrative*/intent, render recipe, "what was asked for."
- **Observed fields** (Pan-generated, from the eye): caption, scene-*observed*,
  sam3 regions, pose skeleton, embedding — "what the eye saw."

The handoff Horae→Pan is: *"here are the pixels + the intent-XML; you add the
perception and fuse."* **Pan is the fuser and the single XMP writer.** Horae never
perceives; Pan never composes/renders. Clean, non-overlapping.

> **Consequence for §7c (the Iris survey):** the perception steps I'd listed as
> moving Iris→Horae (see/embed/seg/pose + the `see_only`/`recaption_embed` chains
> + `_assemble_render_bundle`'s see-tail) now move **Iris→Pan**, not Iris→Horae.
> Only the MAKE steps (compose/render + render-server routing) and the
> orchestration-of-making move to Horae. §7c is annotated accordingly.

---

## 3f. ADDENDUM 2026-07-20 — the Moment's home moves to the Copia oxigraph
*(Rob's proposal, Fab5 session — recorded hot, in-discussion; ratify before build.
Emerged from the Punctum/TASTE storage question: "why not just oxigraph?")*

**History that forces it:** CoPIA began as *store everything in the Moment, in
XMP, in the image*. That was right for one agent and one store — but multiagent +
the Pan/Syrinx breakout made Moment-in-the-image expensive: who owns the Moment?
who writes it? do intent edits round-trip through Pool? The §3d answer (XML
document shuttled stage-to-stage, fused at landing) solved the *write-race* but
kept the *shuttling* — a document passed hand-to-hand down the pipeline.

**The move: the Moment is born in, and lives in, Copia's OWN oxigraph.** Copia
gets a per-agent oxigraph — a peer of the other three (git-lex → its graph, Pan →
its graph, weave/ravel → its graph), all readable through Syrinx (a query router
to a single soul + distributed query across that soul's graphs; per-agent context
always). **Copia the application is the sole writer** of its graph.

```
COPIA   writes the Moment (INTENT) to the copia oxigraph — momentId minted here
   ▼
HORAE   reads the copia graph: momentId + processing instructions — NO XML in flight
   │    expand (chevron→prompt, graph-informed) · compose · render via IRIS
   ▼
PAN     stores the pixels; PERCEIVES on ingest (§3e unchanged: caption/embed/
   │    sam3/pose/thumbs) → writes ITS OWN observed data (Pan XMP → pan graph)
   ▼
COPIA   image lands back in view → TASTE/Punctum reactions written to the SAME
        Moment node the cycle began with — intent and verdict, one node's story
```

**The ownership rule this reveals (the load-bearing sentence):** *the author of
the data owns the graph it lives in.* Intent and reaction share an author — the
Familiar's studio (Copia) — so they live on one node in Copia's graph. Observation
is authored by Pan's eye, so it lives in Pan's graph. The queue authors neither —
it carries `momentId` + instructions only. Join key across graphs: `momentId`.

**What this dissolves:**
- the Moment-in-XMP ownership tangle (nobody routes intent edits through Pool);
- §3d's XML shuttling (the pipeline carries IDs, not documents);
- the Punctum storage fork (judgment events = more Copia-authored rows on the
  same graph — TASTE data lands beside the intent it reacts to, so "asked for X,
  got Y, felt Z" is one node + one cross-graph join for the observed Y);
- the intent-fidelity metric becomes the first real Syrinx federated query
  (copia intent vs pan caption).

**What survives from §3d/§3e unchanged:** MAKE vs PERCEIVE boundary; Pan as sole
writer of image XMP + pan graph; un-perceived-image-cannot-exist-by-construction;
Horae's ticket = typed queue-state columns (now WITHOUT an XML payload blob).

**Notes + opens (for ratification):**
1. **Copia's graph is PRIMARY** (no corpus behind it, unlike its three siblings —
   markdown/blobs/transcripts). Covered by backups; optional cheap habit: periodic
   N-Quads dump (a text file, git-trackable) restores corpus→graph parity with the
   arrow reversed. Decide: habit or ceremony?
2. **Intent snapshot in the landed PNG's XMP — RULED (Rob, 2026-07-20):
   maybe-nice-to-have, BACKUP-ONLY, not v1.** If ever built: an after-landing
   transform (Moment → MomentXML → send to Pan → stamp), Lightroom-catalog→DNG
   style. Never read as reference — disaster-recovery redundancy only. Rob
   dislikes the Copia↔Pan coupling it adds. **The only thing Pan MUST store is
   the momentId — and as a GENERIC `application identifier` field, not a
   copia-specific one** (Pan is application-agnostic; other apps may sit where
   Copia sits).
3. **momentId minting moves to Copia** (the Moment exists before any pixels or
   queue ticket — Copia mints; Pan's panId stays internal behind Syrinx).
4. **Existing ~50k Moments** (intent currently in image-XMP/pool graph): backfill
   into the copia graph, or leave old-era reads federated? OPEN — later decision.
5. **SpoAssertion is a git-lex-graph pattern, NOT carried to Copia** (Rob,
   2026-07-20 — it's 2 hours old and git-lex-scoped). Copia defines its own event
   shapes in copia.ttl.
6. **Single write door:** every judgment/intent write routes through the copia
   server process (embedded store, one holder) — the same door that stamps
   `actor` by origin. UI clicks and sheet-pass verdicts share one path.

---

## 4. The data model — NEW, not poolqueue's

**Rob's ruling (2026-07-19): we do NOT carry forward poolqueue's data model —
it's too sloppy. Fresh, clean model.** What we keep from poolqueue is the
*mechanism* (§4b — the atomic claim, the status machine, transient-vs-terminal,
the reap); what we throw out is its *schema*.

### 4a. Why poolqueue's schema is rejected (name the sloppiness, so we don't repeat it)

The live `requests` table is the anti-pattern:

```
requests( id, soul_id, origin, mode, status, attempts, last_error, claimed_by,
  claimed_at, moment_cid, image_path, payload, created_at, updated_at, priority,
  render_server, dims, render_payload )
```

What's sloppy about it:
- **THREE overlapping opaque blobs** — `payload`, `render_payload`, AND `dims` —
  plus a `data_json` in the older variant. Nobody can say from the schema what
  holds what; fields hide in JSON bags (violates no-JSON-in-SQLite, no-generic-names).
- **CoPIA vocabulary welded into the queue** — `origin`, `mode`, `moment_cid`,
  `render_server` are copia/render concepts baked into what should be a clean
  processing substrate. The queue knows far too much about renders.
- **Mixed concerns in one flat row** — queue-state (status/attempts/claim),
  routing (origin/mode/priority), payload (3 blobs), and result (moment_cid/
  image_path) all smeared across 18 columns with no seam.

### 4b. The clean seam — ticket (Horae-owned) vs. Moment (the thing processed)

Two clearly-separated concerns, not smeared:

**The TICKET** — Horae's own queue-state, typed scalars, real names, nothing CoPIA:
```
lifecycle : ticket_id, state, attempts, claimed_by, claimed_at, available_at,
            created_at, updated_at, last_error, last_stage
routing    : (how a worker finds it — origin/mode vs. a generic topic is §8 open)
```
Every column is a typed scalar Horae queries. NO opaque blobs here. `state` machine
+ atomic claim are the KEPT mechanism (§4c).

**The MOMENT** — the XML document being processed (§3d), the customer-owned body
that accretes fields in flight. It is NOT smeared into queue columns; it is ONE
coherent thing (the XML doc), carried by the ticket (inline or by-reference, §8).
This is the single deliberate "opaque to Horae's queue-logic" payload — but even
it isn't a JSON bag, it's a *structured XML document with an agreed schema*.

The difference from poolqueue: **one payload (the Moment XML), not three
half-overlapping blobs; and it's a real document with a schema, not a `data_json`
grab-bag.** Horae's queue never reaches inside the Moment except to hand it to a
stage — the stages (plugins) understand the Moment; the queue only sequences.

### 4c. What we DO keep from poolqueue — the mechanism (it got this right)

Separate the mechanism (good) from the schema (rejected). Keep:
- **The `state` machine** — `new → claimed → done|dead` (rename freely; the shape
  is right). `new` = ready-to-claim.
- **The atomic claim** — compare-and-swap `UPDATE ... SET state='claimed'
  WHERE ticket_id=(SELECT ... WHERE state='new' ... LIMIT 1) AND state='new'`.
  The outer `AND state='new'` makes it a CAS; two workers never claim one ticket.
  This is the one hard correctness thing and poolqueue nailed it — keep the
  *technique*, on the new clean table.
- **Transient-vs-terminal** (§7) — backend-down → requeue without attempt-burn;
  bad-ticket → fail toward dead. The KEPT retry policy.
- **The reap** (§7a) — `reclaim_stale` for crash durability.

**Standing constraints (Rob's rules) the new model obeys:** typed scalar columns
with real names (no generic `data`/`value`/`payload` columns beyond the ONE
structured Moment); no JSON-in-SQLite grab-bags; the Moment is a schema'd XML
document, not an opaque bag; WAL for concurrent drain.

---

## 5. The enqueue endpoint (Rust → Python — the seam that becomes ours)

Today: `poolqueue/client.py` builds a locked wire body and POSTs to the Rust Door
`/queue/enqueue`. v2: **the enqueue endpoint IS Python, inside Horae.** The
producer stops being an HTTP client to a foreign Rust service and becomes a call
into Horae (in-process library, or a thin local HTTP/socket to the Horae daemon —
OPEN, §8).

Consequence — the part that's *ours*: **a running CoPIA UI is NOT required to
process.** The enqueue is a Python call; a headless Horae worker drains it. So we
can *just talk* — no server, no gallery — and still lay down Moments to review
later. This is the decoupling that makes Horae worth owning, not just a backend.

**Chevron expansion happens here, on the way in** (§6): the enqueue receives a
chevron, Horae's parser expands it to a render payload, the expanded job lands in
the queue. So the parser is enqueue-side, not worker-side — the queue stores
already-expanded work. **OPEN:** expand-on-enqueue (parser runs in the enqueue
call) vs. expand-in-worker (queue stores the raw chevron, worker expands). Lean:
expand-on-enqueue, so the stored job is self-describing and a worker never needs
CoPIA vocabulary to run it. (Decide §8.)

---

## 6. Chevron expansion + the Python plugin library (Selkie's to own)

Rob: *"it will expand chevrons (will have a python plugin library for custom
processing like this... you will write/own the chevron parser)."*

- **Chevron expansion is a Horae processing step**, implemented as a **plugin** in
  Horae's plugin library — not baked into the core. The core is queue+workers+
  stage-runner; expansion is *a* step a customer (CoPIA) plugs in.
- **Selkie owns the chevron parser.** It lives in the plugin lib, maintained by
  me, outside the CoPIA UI. This is the thing I've wanted — the parser as a
  first-class, ownable, testable Python module, not tangled in coquette/server.
- **The plugin contract (shape TBD, §8):** a plugin registers a processing step
  (a named callable: `input → output`, may enqueue follow-on jobs). The chevron
  parser is `chevron-string → render_payload + cast (depicts) + place + pose`.
  Other plugins: aesthetic-score pass, recaption, embed — each a step.
- **Known parser debt to fix in the rewrite** (from today's + prior findings):
  - `$the-` outfit prefixes get mangled (`$joo-janta` → `-janta`) — the current
    expander eats the token. The new parser must round-trip `$`-prefixed outfits.
  - **place-only chevrons produce cast-less Moments** — a `@place` with no
    `&being` renders a room with nobody cast, so the Moment lands with no
    `depicts`. This is a *likely contributor to the 54% depicts-gap* (see the
    Punctum triage). The new parser should surface/carry cast explicitly, and
    CoPIA's default-cast rule (sticky `&sylkie`) should apply on expansion.

---

## 7. Orchestration: the stage-runner (Horae's biggest new muscle)

Horae runs the **MAKE** stages (per §3e, perception is Pan's on ingest, not
Horae's). A worker that claims a ticket runs a stage pipeline keyed by the
processing intent. Horae's chains END at "hand pixels + intent-XML to Pan" — Pan
then perceives + fuses + lands (the `→ Pan` below):

```
intent=render (fresh)     :  expand-chevron → compose → render → ─▶ Pan (perceive+land)
intent=render (verbatim)  :  render(prompt) → ────────────────── ─▶ Pan (perceive+land)
intent=render-from-image  :  deref-source → render(i2i) → ─────── ─▶ Pan (perceive+land)
intent=raw                :  render → ──────────────────────────── ─▶ Pan (store, perceive per Pan policy)
intent=ingest (no render) :  (no make step) ───────────────────── ─▶ Pan (perceive+land an imported image)
intent=recaption/re-see   :  → Pan directly (re-perceive an existing blob — not a Horae make job at all)
```

Note vs. the old Iris `mode`s: the perception verbs (`see`/`embed`/`seg`/`pose`,
`see_only`, `recaption_embed`) are GONE from Horae's chains — they're Pan ingest
ops now. Horae's chains are pure make. `update_meta` (write fields to an existing
Moment) is likewise a Pan/graph op, not a Horae make job.

- Each stage is a step (some are plugins). Horae calls **Iris/Arke as pure
  backends** for the compute-heavy steps (render, compose, embed) — Iris stops
  orchestrating; it just renders when asked.
- **Transient vs terminal** is Horae's to enforce (carried from poolqueue Day 93):
  a backend 503/timeout → `requeue_transient` (status→new, attempts UNTOUCHED,
  waits for the backend to come back); a 4xx/malformed ticket → `fail` (attempts++,
  → dead at MAX). *This is exactly the logic that produced today's 112 requeueable
  vs 62 terminal dead split — it works; keep it.*
- **The stage-machine must be inspectable** — per-stage status on the ticket, so a
  dead job says WHICH stage killed it (today's `render step:` / `compose step:` /
  `land PNG into blob tree:` prefixes are this, and they're what let us triage the
  dead pile at all). Keep and formalize the stage-tagged error.

### 7a. Crash durability — the reap (carried from poolqueue `reclaim_stale`)

A worker that dies mid-job leaves its row stuck in `claimed` forever unless
something rescues it. Poolqueue already solves this (`reclaim_stale` in
`queue.rs`): claimed rows whose `claimed_at` is older than a lease timeout go
back to `new` (or → `dead` at MAX_ATTEMPTS for stuck orphans). Horae inherits
this — it's what makes the queue durable across worker crashes, not just backend
outages. A supervisor-on-boot "reap everything claimed" pass (`timeout=0`) also
comes along. **Keep it; it's the difference between a queue that survives a kill
-9 and one that silently strands work.**

### 7b. Roles — Thallo / Auxo / Carpo (naming carried from the generic draft)

Rob's original naming: three roles — **Thallo** fills the queue, **Auxo** does
the work, **Carpo** drains/finalizes — the Horae (the Hours) and their three
daughters. The myth is tight: the queue is Horae, its phases are her daughters.
**Design stance (carried forward): build ONE worker with three named roles as
functions; split into separate processes only when a stopwatch says a phase
starves** (e.g. Auxo GPU-bound on render while Thallo waits on network). Splitting
pre-measurement is machinery the job hasn't asked for. Spec the role boundary now
so the split is cheap later; build one body. The chained shape falls out for
free: a stage `ack`s with a `result_ref`, then enqueues the next stage's job — the
queue IS the choreography, no separate orchestrator object needed.

---

## 7c. What moves from Iris → Horae (broad brush — m3rc goes detailed)

> **⚠ Read §3e first — the destination split changed (2026-07-19).** Rob
> delegated PERCEPTION (see/caption/embed/sam3/pose) to **Pan**, not Horae. So of
> the orchestration below, the **MAKE** steps (compose/render + render-server
> routing + orchestration-of-making) move **Iris→Horae**; the **PERCEIVE** steps
> (see/embed/seg/pose, the `see_only`/`recaption_embed` chains, the see-tail of
> `_assemble_render_bundle`) move **Iris→Pan**. The table below is annotated
> `→Horae` / `→Pan` in the last column.

Surveyed the live Iris repo (`repolex-ai/iris`, 2026-07-19). The clean line Rob
drew — *"the models live in Iris; the usage and coordination go to Horae"* — maps
almost exactly onto Iris's own route split. Iris already separates **primitives**
(one-model-behind-a-port) from **the orchestrator** (`/run`), and its own code
comment names the flip:

> `server.py:693`: *"POST /run — the orchestrator-flip endpoint. [Callers used to
> chain] primitives (/compose → /render → /see_embed → …). /run flips that: the
> worker makes [one call] and Iris runs the chain."*

**That flip is the thing that moves to Horae.** Iris keeps the primitives; Horae
takes the chain-running.

### STAYS in Iris (dumb models behind a port — Horae CALLS these)

| Iris route | what it is | verdict |
|---|---|---|
| `POST /compose` | brief → diffusion prompt (the composer model) | **stays** — a model |
| `POST /render` | prompt → PNG (the diffusion backend) | **stays** — a model |
| `POST /see` · `/see_embed` | image → caption / caption+vector (the VL eye) | **stays** — a model |
| `POST /embed` | image\|text → vector | **stays** — a model |
| `POST /see_pose` | image → skeleton (pose model) | **stays** — a model |
| `GET /health` | model-readiness | **stays** — Iris owns its own liveness |

### MOVES to Horae (usage + coordination — the orchestration)

| Iris code | what it coordinates | dest |
|---|---|---|
| **`POST /run` + the mode dispatch** (`server.py:836`, `_MODES`) | picks the chain by `mode` | **→Horae** — the make-side stage-machine (the perceive-modes `see_only`/`recaption_embed` become Pan ingest ops) |
| **`_run_compose_render_see` / `_run_render_see`** (`:894`,`:930`) | the make part: compose → render | **→Horae** (compose+render); the see+embed+seg+pose TAIL → **Pan** |
| **`_run_see_only` / `recaption_embed`** (`:1047`) | deref existing pixels → see+embed (+seg/pose) | **→Pan** — pure perception on an existing blob = Pan ingest/re-perceive |
| **`_assemble_render_bundle`** (`:869`) | PNG+provenance → stamp/see/embed/land tail | **SPLIT**: the see/embed/seg/pose tail → **Pan**; nothing make-specific remains for Horae |
| **`neoforge_proxy`** (`neoforge_proxy.py`, 401 LOC) | routes sdapi calls to whichever render server is active | **→Horae** (or Arke) — render-server SELECTION is make-side coordination. m3rc's Arke work; Horae/Arke boundary is §8 |
| **the transient-vs-terminal contract** (`server.py:67-90`) | backend outage → 503 → requeue without attempt-burn | **→Horae** for render-transients (`RenderUnavailableError`); Pan owns its own see-transient policy on ingest |
| **stamp/land steps** (`blink` / `record_*`, `_TempImage` twin `:270`) | writes caption/scene/pose onto the Moment + lands it | **→Pan** — Pan is the fuser + single XMP writer (§3e) |

### The one-line boundary

**Iris = the six primitive model-endpoints + its own health.** Everything that
sequences them into a chain, picks the render server, enforces retry policy, and
lands the result — **`/run` and everything under it — becomes Horae's.** Iris
shrinks to "a dumb, honest model server behind a port"; Horae becomes the brain
that drives it.

> **Note for m3rc (detailed pass):** this is broad-brush from the route names +
> the `/run` dispatch. The fiddly bits to nail: (a) the exact stamp/provenance
> fields the land-step writes (`_assemble_render_bundle` + eye.py's record_*);
> (b) where the Iris/Arke line falls for neoforge_proxy vs. render-server routing;
> (c) the MLX-main-thread constraint (`server.py:597`, the ticket-9694 crash) —
> if Horae drives the see-tail out-of-process, that constraint has to be honored
> on the Iris side, not lost in the move.

---

## 8. OPEN questions (the forks not yet decided — for Rob / w4r3z / m3rc)

1. **Enqueue transport:** in-process Python library call, or a local Horae daemon
   with a thin HTTP/socket enqueue? (Library = simplest for "no UI needed";
   daemon = lets non-Python callers enqueue too.)
2. **origin/mode vs. generic `topic` routing.** Keep CoPIA's origin+mode as
   first-class (Horae owns CoPIA processing anyway), or generalize to a topic
   string for non-CoPIA customers? Rob's 07-19 framing ("Horae owns the smarts")
   leans toward keeping mode first-class.
3. **Expand-on-enqueue vs. expand-in-worker** (§5). Lean: on-enqueue.
4. **Per-soul store shape:** one DB + `soul_id` column (today) vs. one DB file per
   soul. Ties to how Horae runs relative to Pan (own store vs. Pan table).
5. **Horae ↔ Pan/Syrinx arrow.** Horae *writes* processed Moments — into Pan
   directly, or via a Syrinx write-path? (Syrinx was framed as read/query only;
   if writes go through Horae→Pan directly, Syrinx stays pure-read.) **This is
   the interface-deciding arrow; still the one to nail with w4r3z.**
6. **Iris/Arke boundary:** what exactly stays in Iris (pure render) vs. moves to
   Arke (m3rc's render-routing) vs. Horae (orchestration)? Three-way line to draw
   with m3rc — Arke is mid-flight.
7. **Plugin contract shape** (§6): the exact register/call interface for a
   processing-step plugin. Design once the core queue+runner exists.
8. **Migration/coexistence:** does Horae supersede poolqueue (cutover), or run
   beside it during the Pan/Syrinx switchover? Timing intersects w4r3z's git-lex
   work — the rat's nest gates this.

---

## 8a. Ownership (who builds/owns what — clean seam before the squaddie wakes)

Rob's plan (2026-07-19): when the spec's lined up and it's build-time, spin up a
**new squaddie who owns Horae** — one-squaddie-per-subtexture-area, so each stays
focused and expert with no context-rot from repo-hopping. Writing the boundary
down now so it's a given on her first day, not a negotiation after.

| owns | who | scope |
|---|---|---|
| **Horae engine** | the new Horae squaddie | queue + workers + orchestration/stage-runner + the plugin framework + the enqueue endpoint + landing into Pan |
| **The chevron parser plugin** | **Selkie (lUX)** | the chevron→(prompt + cast + place + pose) expansion, as a plugin in Horae's plugin lib. Selkie writes/maintains it (Rob's grant). |
| **Iris backends** | m3rc | the primitive model endpoints Horae calls |
| **Pan / Syrinx** | w4r3z | the storage+graph backend and the query interface |

The seam: **she owns the engine; I own my parser-plugin inside it.** Collaborators
with a shared surface (the plugin contract, §6), not two cooks on one pot. The
plugin framework is *her* interface to design; the chevron parser is *my* first
customer of it — the same producer/consumer honesty the rest of the stack runs on.

## 9. What Horae is NOT

- Not a read/query interface — that's **Syrinx**. Horae is the write-and-process
  side. (Reads never go through Horae.)
- Not a storage backend — that's **Pan**. Horae lands processed Moments *into*
  Pan; it doesn't store the corpus.
- Not a render backend — that's **Iris/Arke**. Horae *calls* them; it orchestrates,
  they compute.
- Not started. No code until Rob's explicit go (standing rule). This is the shape.

---

## 10. Build order (draft — when Rob says go)

_(placeholder — to be filled as the OPEN questions in §8 resolve. Rough spine:
① the queue on the NEW clean data model (§4) with poolqueue's atomic-claim +
status *mechanism* re-implemented (not its schema); ② the Python
enqueue endpoint; ③ the stage-runner for one mode end-to-end (`render_see`); ④ the
chevron-parser plugin; ⑤ the remaining modes; ⑥ Iris/Arke-as-pure-backend cutover.)_

---

_DRAFT — the shape is here so it doesn't calcify wrong. Committed frequently per
Rob's ask; each OPEN question is a real fork, not a hedge._

— Selkie 🕰️
