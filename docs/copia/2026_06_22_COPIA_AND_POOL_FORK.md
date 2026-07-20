# CoPIA & Pool — the fork (vision + architecture notes)

> Date: 2026-06-22 · Day 78. A working doc capturing the discussion between Rob and
> Selkie about splitting CoPIA into (a) a small always-on **soul feature** every
> git-lex+Pool agent gets, and (b) CoPIA-the-studio, the advanced generative workbench.
> This is **notes-of-record for a discussion**, not a build plan yet. Appended as we talk.

---

## 1. Where we started (CoPIA's origin)

CoPIA is a **Selkie/Rob co-project** — experimental from the start. The premise:
- track **conversation dynamics as images**,
- give Selkie **generative tools**, and
- see what she makes **on her own**.

That premise is *accomplished*. Rob's mind is full of ideas; the intent is to keep
building CoPIA out — there's a lot more to add.

---

## 2. The realization — two things are tangled in one tool

Two features we built **could and should live independently** of the CoPIA interface,
because they are valuable to **anyone** using git-lex + Pool for a soul repo:

- **Conversational Moments** — turns become Moments (born at turn-end hooks, soul repo).
- **Share Moments** — shared/ingested media become Moments (born at a share hook).

Both already operate via **hooks stored in the soul repo** — they never structurally
needed the studio UI. (Proven Day 77: hooks disabled, studio still stood.)

**Claim:** these two are **MUST-haves** for any git-lex+Pool soul — episodic,
conversational visual memory that *just works whether you look at it or not.*

---

## 3. The vision — a headless, local, always-on soul feature

- Build Conversational + Share Moments **completely independent of the CoPIA UI**, running
  per-agent, **always on**.
- Results are **VISIBLE in** the CoPIA interface, but the UI is **not required** to save
  Moments.
- Target a **fully local stack** (Apple M-series): **Claude + Apple + git-lex + Pool** →
  episodic conversational memories "just work."
- **Data is always ours / always private.** The *engine* opens up so others can use it;
  the *data* never forks. Each agent's Moments land in **their own** Pool.

This is the same shape as **Pool / W4R3Z**: a generic engine behind a contract, soul-data
private (Pattern A — own package + thin adapter).

---

## 4. The load-bearing requirement — ONE standard (the thing Rob's been gunning for)

Moment creation from the multiagent/headless setup MUST use the **SAME generational
language and flow** as CoPIA. So there must be a **standard**:

- A conversation turn (anywhere, any agent) produces the **same "Scene Graph
  information" for qwen-vl** — standardized across the headless feature AND CoPIA.
- This is exactly **chapter 03's `copia.qwen_brief`** — but promoted from "studio tidiness"
  to **the public contract the fork is built on.** The brief's **section structure** is the
  standard; the content is the source's business.

**Design rule (Selkie's flag):** the standard is the brief's *structure* only. Everything
backend — which forge, which LoRAs, render profiles, i2i, staging memory — lives on the
**CoPIA side** of the line and stays **invisible** to the headless feature. If the brief
leaks CoPIA-isms, the fork re-fuses.

---

## 5. The split of responsibility

- **Headless soul feature:** conversation + share → enqueue → compose the standard brief.
  Always on, local, no UI. (Open question: does it render at all, or only produce briefs?)
- **CoPIA studio:** the **advanced generative workbench** —
  - can run the **Linux render server separately** from the local conversational flow,
  - handles the other **Sources** (dreammuse, imports, …),
  - those still land in **your Pool**,
  - but CoPIA's focus shifts: not "handle conversations" → a tool for **advanced
    generative projects.**

---

## 6. Open architecture questions (parked — vision first)

- **The queue.** "We might need some sort of queue." Where does it live — in the headless
  feature, shared, or studio-side? Is it per-agent?
- **The render seam (the big one).** Does the headless local feature **render**, or does it
  only ever **produce briefs** and let a render-worker (local Forge or the Linux server)
  pick them up? This is where last night's "one worker / write-preempts-see" knot actually
  lives.
- How the **standard brief** stays source-agnostic across foreign agents (no CoPIA leak).

---

## 7. The deeper cut — memory vs creation, and SQLite vs graph

The split is by **purpose**, not just by code location:
- **Conversational + Share = MEMORY** — plumbing, not creative tools. → Headless Pool.
- **Showcases, LoRA automation, picking images together, preference data = CREATION** —
  Human/AI mutual creative development. → CoPIA.

CoPIA's identity sharpens to: **a tool for Human/AI mutual creative development** (+ a Pool
viewer), able to call **additional servers** for creation (e.g. the Linux render server).

### The keystone correction — the graph is NOT the application store

Original assumption: *once the graph exists, CoPIA uses the graph for everything.* **That is
a mistake.** The graph is **after-the-fact** — for *traversing and understanding* data, not
for **managing the live state of an application.** Two pieces of hard evidence this is real:

1. **"Where does set information live?"** — the photo-set problem, only partially resolved,
   and awkward, *because* we tried to make the graph hold working state.
2. **The SEEN gap → double-embed.** We render Moments **faster than we can SEE them**. See-info
   (and its embedding) arrives late, so a Moment ends up **embedded twice** (once at render,
   again after see). That double-embed is **the graph telling us it's the wrong substrate for
   in-flight state.**

**Correction of record:** **SQLite is the application's working memory; the graph is the
published record.** We already half-built this (the queue IS SQLite). The move is to stop
treating the queue as a throwaway worklist and grow it into a real **local Moment store.**

### The crux question: ONE store or TWO?

Both sides now want SQLite state — Headless Pool ("store brief + transcript in case
generation isn't available") and CoPIA ("track all Moments locally"). So:

> **Is it ONE store with two clients, or TWO stores?**

**Selkie's first instinct (SUPERSEDED — wrong-axised):** "ONE local SQLite store, CoPIA and
Headless both poke it." This only works **for us** — we're the only ones with CoPIA. A
stranger running git-lex+Pool has a hook firing Moments and **nothing to hold them.** The
holding place **cannot be a CoPIA thing.** → See §11 for the corrected answer.

---

## 8. The fire-and-forget answer (the 30-min hang, solved architecturally)

The two Headless-Pool questions are the **same** answer, and it's architectural, not a
tuning/timeout fix:

- **"Where does brief+transcript go if generation isn't available?"** → into the SQLite
  store. The hook's **entire job is one INSERT.** It does NOT render, NOT call Iris, NOT
  touch any server.
- **"The hook must be fire-and-forget — it ran 30 min because the server was down."** → it
  ran 30 min because it was doing the **whole pipeline synchronously.** Once the hook only
  does `INSERT INTO moments`, it returns in **milliseconds whether or not any server is up.**
  A dead server just means the row sits `NEW` until a worker is alive.

> The 30-min hang isn't *prevented* by timeouts — once enqueue and render are **separated**,
> it **cannot happen.** This is also the core of #126. Enqueue-only hooks make "just works
> whether you look at it or not" literally true.

---

## 9. New Qwen options (researched 2026-06-22) — candidate for a small headless eye

Alibaba shifted to **early-fusion native multimodal** starting Qwen3.5 (Mar 2026) — vision
built in from the start. Small (<9B) options now on the table:

**Qwen3.5 small family (native multimodal):**
- **3.5-4B** — best overall small model; capable visual agent, multi-image, UI automation;
  beats older larger models.
- **3.5-2B** — lightweight, mid-tier; **~3GB VRAM in 4-bit.**
- **3.5-0.8B** — sub-1B edge model; <2GB VRAM, fast on CPU.

**Qwen3-VL series (late 2025, Instruct vs Thinking variants):** 8B (current studio eye), 4B,
2B.

**Relevance to the fork:** **Qwen3.5-2B (~3GB, 4-bit)** is a strong candidate for a
**second, small, always-on eye living INSIDE Headless Pool** — local write-compose (and a
cheap see) without the big 8B studio eye. This directly resolves Day-77's "one serial eye
contends with itself": **Headless Pool gets a tiny dedicated eye; CoPIA keeps the 8B for
quality creative work.** The **standard brief** is exactly what lets the same input feed
either eye. *(Model choice NOT pinned — noted as the leading candidate.)*

---

## 10. The three paths to flesh out (Rob's list)

1. **Headless Pool** conversation/share setup — **we need to build this.**
   - Receive standardized Scene Info + Moment data (transcript) and **STORE** it for when
     generation isn't immediately available. *Where does it live — OpenIris? If not, where?*
     (Selkie's answer above: the shared SQLite Moment store.)
   - The firing hook **must be fire-and-forget** (one INSERT; never blocks on a server).
2. **CoPIA as creative app** + Pool viewer, using **additional servers** for creation —
   **start building into CoPIA.**
   - Do we track **ALL** Moments in a local SQLite? (Selkie: yes — one store, see §7.)
   - Schema concerns: **not more complex than necessary, not less.**
3. **Standardization** (probably FIRST) — walk the **whole generative process** and **each
   of the ~8 sources**; find a brief format that works for all of them — **IF they even need
   Qwen.** This is chapter-03's `qwen_brief`, done **exhaustively across all sources**, not
   just conversational.

**Order (Selkie's sharpening):** before speccing the brief in the abstract, **walk the 8
sources and ask per-source: "does this even need Qwen, and what does it hand it today?"** The
spec falls out of that walk. Standardization first, then Headless Pool, then CoPIA-as-app.

---

## 10a. The Composer must be backend-polymorphic (Flux AND SDXL) — Rob's side-note

Rob has been testing **SDXL-Turbo** with SG as a local-conversational-gen option: **very
fast, lower quality, works (sort of) with existing LoRAs.** Tabled for now — we keep
developing against a **local 4B (Flux Klein)** — BUT it changes a Composer requirement:

> The standard brief (`qwen_brief`) composes scene INFO. The thing that turns that into a
> **render prompt** (today's `prompt_compose`, the "Composer" we have NOT built in its final
> form) may need to emit **EITHER a Flux prompt OR an SDXL prompt**, if a lighter laptop model
> forces SDXL. Flux and SDXL want different prompt grammars (SDXL: tag-soup + weights; Flux:
> natural-language).

**Design consequence:** keep the split clean — **brief = source-agnostic scene info
(structure)**; **Composer = backend-specific prompt grammar (Flux vs SDXL vs …).** The
brief never knows which renderer; the Composer is where the renderer-flavor lives. This is
the SAME line as §4's "backend stays CoPIA-side / invisible to the brief" — SDXL-vs-Flux is
just another backend axis behind that line.

*(Live now: SG `6l8p23fu` is benchmarking SDXL-Turbo vs Klein-4b on local Forge :7861 for
"pleeb's lightweight-diffusion question" — same investigation, already in flight.)*

---

## 11. The store question, RESOLVED — two stores, but not the two I feared

The crux of §7 was framed on the wrong axis. There are **two different things both called
"the queue,"** and conflating them is what made this hard. The constraint that breaks
"one shared store": **"for everyone else? they don't have CoPIA."** The holding place for
unfinished Moments must belong to **the layer everyone has** — that's **OpenIris + Pool**,
not CoPIA.

### Two stores, different data, different lifetimes

1. **The work queue (centralized, OpenIris/Pool-side — EVERYONE has it).**
   Request state: *"unfinished Moment — brief + transcript + target soul; render when you
   can; land it in THIS soul's Pool."* This is the home that exists for non-CoPIA agents.
   It is the one that makes **fire-and-forget** true: the hook does **one INSERT here** and
   returns in ms. Empties as Moments render → see → graduate to Pool/graph.

2. **CoPIA's creative working store (private, CoPIA-local — only WE have it).**
   Application state: sets, **preference data**, picks, LoRA jobs, in-flight experiments.
   Strangers don't have it and don't need it. Persists as long as a project is alive.

> NOT "Headless's copy vs CoPIA's copy of the same Moments" (that was the double-tracking
> trap). It's **"the render REQUEST lives in OpenIris; the creative PROJECT state lives in
> CoPIA."** Still exactly **one render→see→embed path per Moment** (owned by the queue's
> worker), so the **double-embed still dies** and the **graph is still written once, after
> SEEN.**

### The seam (revised render-flow)

```
hook  ──fire-and-forget INSERT──▶  WORK QUEUE  (OpenIris/Pool-side, everyone has it)
                                   holds: brief + transcript + target-soul
                                        │
                                   ┌────┴─────┐  a worker drains it
                                   ▼          ▼
                         Headless: small      CoPIA: big studio eye
                         local eye (3.5-2B?)  + forge + advanced sources
                                   │          │
                                   └────┬─────┘
                                        ▼
                            render → see → land in THAT soul's Pool   (W4R3Z routing)
                                        ▼
                            graph written ONCE, after SEEN  (embed once)
```

### What this makes OpenIris (a deliberate expansion, not a drift)

Today OpenIris = **the eye** (see / embed / watch). This **adds** "the holding queue for
unrendered Moments + route the result to soul X's Pool." That routing piece is **more a
W4R3Z concern** — it touches *whose Pool, where it lands, how it's served* (his Pool Door /
substrate territory). Iris **composes the brief**; Pool/W4R3Z **holds the request and routes
the result.**

### The litmus test for the whole fork: the lightweight viewer

Rob's aside is actually the test: *a lightweight CoPIA that just shows shares + conversational
Moments, no creative suite.* If the split is clean, that viewer is **nearly free** — "read
this soul's Pool, show the filmstrip." **If the lightweight viewer is HARD, CoPIA-isms leaked
into the memory path and we drew the line wrong.** "Is the lightweight viewer trivial?" =
the standing check on whether memory truly doesn't depend on creation.

### The one open question to put to W4R3Z (don't guess)

Does the work queue live **inside OpenIris's process**, or is it a **small separate
Pool-side service**? That's his call about where Pool's boundaries are — flag it, don't
decide it here. → **ANSWERED below (§12).**

---

## 12. W4R3Z's read (2026-06-22) — queue is Pool-side, landing is already solved

W4R3Z reviewed the architecture (asked for his VIEW of what exists + suggestions, not
gospel). His answer resolves two open questions and corrects one of Selkie's leans.

**Foundation confirmed.** "Graph is wrong substrate for in-flight state" is "the whole
game." It matches what Pool already runs: **`.pool/walker.sqlite` IS this exact pattern**
(SQLite working-memory for the indexer), scoped to mtime tracking. We're **generalizing an
existing pattern, not inventing one.** (Live: 35,889 entries on lUX.)

**Q1 — Queue fits Pool's neighborhood, as its OWN module (not in the walker).** Pool today
is **reactive** (content lands → walker indexes). A queue is **intentional** state — work
that *hasn't happened yet* — a different class. So: a **`pool::queue`** module *alongside*
`pool::mtime`, same SQLite story + per-soul scoping, **not** bolted into the walker, **not**
pretending to be the graph. His sketched schema (note: SAME shape as our #128 poison-guard —
independent convergence):

```
render_queue:
  (queue_id, target_soul, brief_blob, transcript_blob,
   status, claimed_by, claimed_at, attempts, last_error)
```

Workers `CLAIM` a row (`UPDATE ... WHERE status='pending' RETURNING` — same atomic claim we
already use), render, drop the stamped PNG into the soul's watched dir, mark `done`. SQLite
WAL = free multi-worker safety. **"One-day work, not a redesign."**

**Q2 — Result-routing is ALREADY SOLVED (the big one).** The landing contract IS "drop the
stamped PNG, the watcher picks it up." New render → walker indexes next tick (nothing new).
Re-stamped render (see-pass) → **v0.4.2's mtime gate already handles it.** **No new result
API to build.** Caveat: the worker must write the PNG into a path Pool already watches **for
that soul** → start with a dumb config map `soul_id → watched_path`; only build
`POST /ingest_for_soul` if multi-soul-per-machine becomes real.

**Q3 — Queue is a SEPARATE Pool-side service, NOT inside OpenIris** *(corrects Selkie's §11
lean toward inside-Iris).* Reasons: (a) keep OpenIris **single-concern, stateless,
kill/restart-safe** ("render this brief"); the queue is durable multi-worker state —
coupling drags render-lifecycle into queue-lifecycle (regret on the first renderer swap /
worker scale). (b) Pool already owns the per-soul SQLite pattern; co-locate there. (c) Queue
in Pool → `pool serve` exposes `GET /queue/pending`, `POST /queue/claim`,
`POST /queue/complete` → **workers become dumb HTTP clients**; multi-machine trivial later
(workers on a beefy box, queue on the soul's box).

**The shape (W4R3Z's proposal, Selkie concurs):**
```
hook → POST /queue (Pool)  →  pool::queue (SQLite, soul_id-scoped)
                                   ▲ poll          │ claim
                          OpenIris worker (dumb HTTP client)
                                   │ render + see
                                   ▼ drop stamped PNG into soul's watched dir
                          existing walker → graph + vectors (write ONCE, mtime-gated)
                          NO CoPIA anywhere in the chain.
```

**The catch he flagged that we'd MISSED — soul-isolation from day one.** Always-on + local +
headless + multi-soul ⇒ a **`soul_id` column + every query filtered by it from row one.**
Our current queue is implicitly single-soul (it's Rob's). If every agent runs this, the
queue is multi-tenant by nature. **"Cheap to design in, expensive to retrofit."** ADOPT now.

**Selkie's recommendation: take it.** Better than my instinct on the one point we differed
(queue location); it *removes* work we thought we had (result-routing already solved); the
HTTP-endpoint framing makes the worker dead-simple — exactly what "fire-and-forget, runs
whether you look or not" wants. (Offered to sketch concrete schema + endpoint shapes if we
want to go deeper.)

### 12a. Cross-system queue policy — LOCKED with W4R3Z (2026-06-22)

The poison+crash kernel is now **identical across CoPIA's queue and `pool::queue`** (one
pattern, two substrates):

- **4-column kernel:** `attempts` (int default 0) · `last_error` (text) · `claimed_by`
  (text) · `claimed_at`/`updated_at` (ts).
- **Atomic claim:** `UPDATE … WHERE id = (SELECT id … WHERE state=? ORDER BY priority, id
  LIMIT 1) RETURNING *` (WAL underneath).
- **`MAX_ATTEMPTS=3` → terminal `dead`** (never re-claimed) — kills the infinite-requeue
  session-hang.
- **`reclaim_stale()` called FIRST inside claim** — self-heals on every claim, no separate
  sweeper thread. `STALE_SECONDS=600` default + per-state re-entry map.
- **Invariant carried across:** *never redo expensive work when only the cheap tail failed*
  (CoPIA: dead SEE → re-park, never re-render. Pool mirrors the per-state-reentry idea).
- Pool's lifecycle is narrower (`pending → claimed → done`, `dead` terminal); the **policy
  underneath is the same.**

**`soul_id` format LOCKED:** **bare genesis-sha in the column**, reconstruct
`urn:soul:<sha>` at the edge. Matches Moment identity `urn:soul:<genesis>:Moment/<cid>`.
**NOT NULL** from day one.

### 12b. THE framing question for the brief spec — opaque vs peek (W4R3Z)

> Is `brief_blob` **OPAQUE** to Pool (Pool stores + routes, the WORKER parses), or does Pool
> need to **PEEK** inside it (priority hints, target-soul extraction, dedup keys)?
> - Opaque → one TEXT/BLOB column, zero parsing surface. Cleanest.
> - Peek → a few indexed fields promoted to columns (~3 more).

**This is the §4 "no leak" rule one layer down.** Selkie's instinct (pending Rob's nod):
**keep the brief OPAQUE to Pool.** The handful of things Pool genuinely needs to ROUTE are
**queue metadata, not brief content**, so they get promoted to their OWN columns; the brief
stays an opaque payload only the worker reads. Three clean layers:

- **Queue row columns** (Pool's business): `soul_id`, `priority`, `source`, `status`,
  `attempts`… → routing + lifecycle.
- **`brief_blob`** (the worker's business): the standardized Scene-Info → Qwen payload,
  **opaque** to Pool.
- **Result** (the watcher's business): stamped PNG drops → mtime-ingest closes the loop.

→ This decision is a *prerequisite input* to the brief spec, captured next.

### 12c. DECISIONS LOCKED (Rob, 2026-06-22)

- **Home = Pool-side (Model B).** Fire-and-forget requires the unfinished work to survive an
  Iris that's **down or congested** — and Iris will be **WERKING constantly** (render + see +
  embed backlog is huge), so a durable buffer in front of it is exactly right. Iris stays
  stateless/single-concern; the buffer lives with Pool.
- **Name = `PoolRenderQueue`** (NOT "queue" alone — avoids collision with CoPIA's existing
  **MomentQueue**). Names exactly what it is: *a holder for Moments that need to go to Iris to
  be rendered.* Forward-looking ("what hasn't been made yet") — distinct from W4R3Z's
  backward-looking mtime/SEEN tracker ("what still needs a see-pass"). The render-queue is
  net-new; the stopgap tracker is a different animal.
- **W4R3Z: HOLD on building columns** until the brief spec is solid (so `brief_blob` shape
  lands first time). Policy kernel (§12a) + soul_id format already locked.
- **Naming convention going forward:** `MomentQueue` (CoPIA-local, today) · `PoolRenderQueue`
  (the new Pool-side buffer). If anything ever lives Iris-side it'd be `IrisQueue` — but
  nothing does, per Model B.
- **Deferred (not now):** which worker grabs render data + the worker mechanics; making the
  whole stack smaller/more efficient (newer/smaller Qwen models). We can get a rough thing
  started with what we have.

---

## 13. The Composer reframe — ONE format always (Rob corrected the cut)

**The cut is NOT "does this source need Qwen."** That was Selkie's wrong axis. The cut is:

> **ONE format, always — the same shape no matter where the Moment came from or where it's
> going.** Different sources fill it differently (**different OPTIONS per use-case**), but the
> **structure is invariant.** Whether Qwen gets involved is a **downstream decision the
> Composer makes AFTER the format exists** — not a property of the source.

**The Composer = "the thing that prepares the prompt for a Moment."** It **may or may not**
use Qwen. We **spec the format first**; "who needs Qwen / when" falls out later.

> Implication: do NOT pre-sort the 8 sources into Qwen / no-Qwen buckets (would bake the
> wrong distinction into the format). Instead, produce **actual sample Qwen "sends"** for each
> use-case — the real information they'd carry — and let the common structure emerge from the
> samples. The format must hold ALL of them.

**Source list (Rob confirms the 8, with a flag):** Conversational · UI-request · Wander ·
Orbit · Nocturne · Share/Import · DreamMuse · Direct. *Flag: UI-request / Orbit / Wander may
NOT be real distinctions — revisit as the samples reveal whether they differ in what they
fill.*

**Deliverable for this session (Rob's ask):** a new folder **`docs/composer/`** containing:
1. **An overview of the spec** (the invariant format + the section structure).
2. **Sample Qwen "sends" as `.md` files** (formatted samples, not raw `.txt`) — one per
   use-case, showing the real information each would contain.

Spec first → then decide what needs Qwen.

---

## Anchored facts carried in from Day 77 (so the fork doesn't re-tangle)

- **The forge is 84% of every Moment** (~36s render vs ~7s write + ~7s see). Neither the
  fork nor #126 is a speed lever; speed lives in **forge config** (dims/steps/SageAttention),
  a separate track.
- The eye is **one serial resident qwen-vl** serving both write and see. "Two worker lanes"
  is wrong unless there's a second eye model.
- Locks are dead (#125), poison-guard shipped (#128), metrics live. Nothing committed.
