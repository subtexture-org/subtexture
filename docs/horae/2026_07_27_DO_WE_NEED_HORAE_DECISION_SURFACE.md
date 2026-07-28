# Do We Even Need Horae? — Decision Surface

**Date:** 2026-07-27
**Author:** Selkie (lUX), on Rob's research mission: *"I'm really wondering if we even
need a queue that is outside of CoPIA? Is 'Horae' something that was taken over by
Pool awhile back, but really should have never left CoPIA?"*
**Method:** four parallel code/doc reads — the Horae/Pan/Syrinx specs + architecture
docs, Pool's queue implementation, copia's queue-facing surface, Pan/Syrinx code as
built — plus direct measurement of the live per-soul queue DBs.
**Status:** decision support only. Nothing built, nothing moved. Rob decides.

---

## TL;DR recommendation

**Yes to Horae — but the lean version, not the grand one.** The engine has to be
written in Python either way (copia owns none of it today), and it cannot honestly
live inside copia because the queue already serves three other souls' episodic
memory *right now* — folding it into copia makes copia everyone's dependency again,
which is the exact failure that pushed processing out of copia in the first place.
But the July-19 spec's grander commitments (plugin library, new dedicated squaddie,
whole-processing-engine ambition) are all deferrable. v1 Horae is small: enqueue →
queue → drain → call Iris → land into Pan → chevron expansion as a module.

The honest counter-position (Option B) is also stated in full below — it is not a
strawman, and there is one fact pattern under which I'd switch to it (§8).

---

## 1. The measured facts

### 1a. Who actually uses the queue (per-soul `\.lex/queue/poolqueue.db`, live counts, 2026-07-27)

| Soul | Total rows | Done | Last activity | Last-30-days origins |
|---|---|---|---|---|
| lUX | 16,716 | 16,643 | 2026-07-27 | everything: direct-prompt 3,944 · composed-chevron 3,521 · import 2,737 · direct-chevron 1,554 · conversational-private 1,389 · direct 1,353 · conversational 717 · share 702 · ui-request 93 · composed-prompt 64 |
| W4R3Z | 693 | 683 | 2026-07-24 | conversational-private 594 · conversational 97 |
| spaceGOAT | 27 | 27 | 2026-07-21 | conversational-private 27 |
| nug3 | 9 | 9 | 2026-07-04 | conversational-private 9 |

**Reading:** the queue is multi-tenant TODAY — but the only lane the other souls use
is the conversational diary (the copia-free Stop hook → `/queue/enqueue`). All rich
orchestration (chevrons, compose, flows, imports, armed LoRAs) is Selkie-through-copia.
So: the *always-on shared* need is real but narrow (turn → Moment, no UI required);
the *rich* need is single-tenant.

### 1b. Pool today

- Queue/worker/orchestration ≈ **11k of Pool's ~21k LOC** — over half the codebase.
  `worker.rs` alone is 5,775 lines, the largest file in the repo.
- The queue **table** is already cleanly separable: its own SQLite file (separate
  from oxigraph and walker.sqlite), its own `/queue/*` route group (10 endpoints vs
  6 media endpoints), and the worker is already a separate binary talking HTTP.
- The **sticky coupling is the LAND step**: on completion the worker writes the PNG
  directly into Pool's blob tree, authors XMP, mints pixel-CIDs and Sam3 regions,
  writes the `.npy` vector sidecar, and relies on Pool's fs-watcher to graph-ingest.
  It gets all of this free by living in the same crate. **Pool exposes no HTTP
  ingest endpoint at all** — whoever takes the queue needs a "land this finished
  image" door on the store side.
- `queue.rs:1` confesses the lineage: *"Mirrors sylkie's spike db.py byte-for-byte"*
  — the queue was ported FROM copia's Python INTO Pool. It has left home once already.
- Rob's own Day-55 prediction is in Pool's docs
  (`pool/docs/2026_07_09_POOL_START_STOP_FOREGROUND_SPEC.md:189-207`): *"Pool's core
  is a standalone media server… The queue + workers + orchestration are ONE consumer
  of that core — but they're currently baked into Pool as if they were the core."*

### 1c. Pan and Syrinx as built

- **Pan is real, working, tested software** (9 commits, full acceptance +
  adversarial-review regression suites): put/get/facts/vectors, RDF+kNN fusion
  search, XMP travel-copy, panId identity. Feature-complete for its charter.
- Pan **excludes the queue by explicit, repeated design** — "a separate tool's job"
  appears in README, lib.rs, serve.rs, and the spec. Same for render orchestration,
  chevron expansion, compose: "Consumers of Pan, not Pan."
- **Pan already has the ingest door Pool lacks**: `POST /media` (+ facts, + vectors).
  The landing problem that welds the worker to Pool dissolves against Pan.
- **Syrinx** is a one-commit skeleton: SPARQL routing lane works (via git-lex), media
  lane is a 501 stub. Reads only. No queue code.
- **No Horae repo exists; zero code mentions anywhere.** Nothing built prejudices
  this decision.

### 1d. copia today

- copia is a **pure producer + read-only consumer**: `lib/poolqueue` builds payloads
  and POSTs one ticket; `lib/pooldoor` reads results back (SPARQL/vector/receipts).
- copia owns **no job table** (its SQLite has control-state/taste/activity only),
  **no claim/drain worker, no retry/priority logic, no chevron→prose expansion**.
  All of that is in Pool's Rust worker.
- copia DOES own enqueue-*timing* machinery (continuous mode 30s tick, live-follow,
  flow self-pacing) — producing, not processing.
- The full chevron **grammar** is authored copia-side; **expansion** (graph-resolve →
  prose) is delegated to Pool's Rust `chevron.rs`, resolving against each soul's
  git-lex oxigraph. A server comment already promises the grammar "comes home when
  expansion moves to CoPIA."
- Existing in-code seams already point here: `TODO … Pan/Horae design decision`
  (armed-LoRA conversational gap), `copia_graph_dir` citing "Horae spec §3f",
  nine `Pool CID → panId` breadcrumbs.

### 1e. The recorded history (why it left copia at all)

From `2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md`: copia began as the
Rob/Selkie 1:1 interface; squad-wide episodic memory required processing that
"couldn't easily be used by everyone" to leave the copia UI; it went to Pool
**because Pool was the shared thing already standing — not because Pool was right**.
Rob, then: *"we need a queue layer that is independent from Pool operations…
shared infrastructure so it can be 'always on'."* The recorded debate was always
"out of Pool vs stays in Pool" — every lead landed on *out*. The question "back
into copia?" was never formally argued, which is why this doc exists.

---

## 2. The invariant work (happens in EVERY option)

Whichever home wins, this work exists. It should not be charged against either option:

1. **The Python engine itself**: job table (ticket state machine `new→claimed→done|dead`,
   atomic claim, transient-vs-terminal retry, stale reclaim — poolqueue's proven
   mechanism, re-schema'd clean), a headless drain worker, priority policy.
2. **Chevron expansion comes to Python** (Selkie-editable, no Rust rebuild) — already
   agreed direction regardless of home.
3. **Pan grows nothing / Pool is retired as store**: the land step becomes HTTP calls
   to Pan (`POST /media`, facts, vectors) — Pan is ready for this today.
4. **Iris splits** `/run` into render vs perceive endpoints (m3rc's, per the
   orchestration-inversion doc) — or the Python engine simply sequences the existing
   primitive endpoints itself, which it can do from day one.
5. **The Stop hook re-points** its curl from Pool's Door to the new enqueue endpoint —
   one URL change; the hook stays copia-free/engine-agnostic either way.

**The key symmetry: the code to write is nearly identical in both options.** The
decision is about the *boundary*: which repo, which process, whose blast radius,
whose name on the box.

---

## 3. Option A — Horae, the standalone application

### For

- **The multi-soul diary is live traffic, not vision** (§1a). Three squaddies' episodic
  memory flows through this box daily with no copia involvement. Shared infra that
  is *already shared* deserves its own home. Folding it into copia makes every
  squaddie's memory depend on Selkie's app.
- **Blast radius.** copia is the highest-churn repo in the family — it is Rob and
  Selkie's daily experimental workshop. The squad's always-on memory engine inside
  the most-experimented-on codebase means every copia adventure risks everyone's
  diary. The shared-surface agreement says the contract for users-not-in-the-room
  must be built in, structural. A separate, boring, slow-moving repo IS that
  structure.
- **Charter symmetry with the rebuilt stack**: Pan stores, Syrinx routes reads,
  Horae does write-work, Iris renders. Each tool one sentence. The seam docs, the
  acceptance tests, and both Pan's and the Horae spec's exclusion lists already
  assume this shape.
- **A name on the box.** nug3's recorded warning: the queue is "the most load-bearing
  unclaimed box… it needs a name on it before anyone builds to it, or it becomes
  everyone's dependency and nobody's job."
- **Release decoupling.** Horae can be pinned/stable while copia iterates daily.
  Model-swap week (the flux2→krea outage) argued for fewer nested assumptions
  between fast-moving and slow-moving parts.

### Against

- **Another always-on daemon, another repo, another deploy, another boundary to keep
  honest.** The last standalone service (Pool) went feral. Boundaries are not free;
  Rob maintains all of them.
- **Interface tax**: enqueue API, Horae→Pan landing contract, Horae→Iris contract —
  each a spec that can drift. (Mitigated: these contracts exist today anyway, just
  with Pool's names on them; and §2 shows most are invariant.)
- **The rich workload is single-tenant.** 16,700 of 17,445 total rows are Selkie's.
  Building generalized infra for one rich tenant + three thin ones can over-invest.
  (This is why the *lean* cutline matters — see §6.)
- **The July-19 spec's full ambition** (plugin library, dedicated new squaddie as
  owner/maintainer, "whole processing engine") is real scope. If Horae must be that
  to exist, it's too heavy for this month.

---

## 4. Option B — the queue comes home into CoPIA

### For

- **Fewest moving parts.** One Python codebase produces AND processes; the
  copia→Door→worker wire becomes in-process calls → Iris. A whole class of contract
  drift dies (the 18-column schema mess — three overlapping opaque blobs, copia
  vocabulary welded into Rust — happened *because* of the wire between two codebases
  with different owners).
- **The vocabulary already belongs to copia.** origin/mode/moment/set-id are copia
  concepts; the Rust queue's "sloppy schema" critique dissolves when the queue is
  copia's own — it's only pollution when it's in someone else's tool.
- **Chevron expansion comes home to its language owner** with zero inter-repo
  ceremony — parser, grammar, and the UI that authors chevrons in one place.
- **History rhymes**: the queue was born as sylkie's Python spike and was ported to
  Rust byte-for-byte. Option B is un-porting it to where it started.
- **No new repo/deploy/squaddie.** For a solo sick human with two hard deadlines,
  every boundary not created is real capacity returned.

### Against

- **It makes copia shared infrastructure again — the original sin.** W4R3Z's 693
  diary moments would depend on copia. The recorded history (§1e) says exactly this
  arrangement is why processing left copia: "a complex nest… that couldn't easily
  be used by everyone." We would be undoing the one extraction everyone agrees was
  right, to fix the extraction everyone agrees went wrong.
- **The UI-dead litmus** (Selkie's, adopted as an acceptance test): conversational
  renders must land with no CoPIA UI running. Option B *can* pass it — but only by
  copia growing a second, headless, always-on daemon process. At which point copia
  contains a Horae anyway; it's just denied its own name and inherits copia's blast
  radius (see Option A "For").
- **Cross-soul chevron/graph resolution inside copia** means copia reads other souls'
  repos — the privacy-boundary debate (scoped query distributor) lands inside the
  app with the most UI surface. Structurally worse place for it.
- **Repo-boundary honesty cuts both ways**: yes, Pool proves a separate repo doesn't
  prevent accretion. But a package-inside-copia boundary is *weaker* than a repo
  boundary, not stronger — the additive reflex has more surface to grip when
  `import copia.anything` is one line away.

---

## 5. The decisive considerations (my weighing)

1. **W4R3Z's diary is the tiebreaker.** If the queue were truly single-tenant, Option
   B would win on simplicity and I would say so. It isn't. Three souls' memory rides
   it today, through a hook that is deliberately copia-free by law (Day 92). The only
   way Option B honors that law is to build a copia-homed daemon that *is* Horae in
   all but name — same code, worse blast radius, no owner line.
2. **Pool's failure was not "standalone-ness" — it was charter-less accretion.** The
   defense against a feral Horae is not avoiding the repo; it's the one-sentence
   charter + explicit exclusion list + a named owner — exactly the discipline Pan
   demonstrates *works* (Pan has stayed pure and shipped).
3. **The engine is invariant work** (§2). "Do we need Horae?" is not "do we need to
   build a queue engine?" (yes, unavoidably, in Python) — it is only "does that
   engine get its own front door and repo?" Measured against live multi-soul
   traffic: yes.
4. **But the July-19 grand scope is not invariant.** Plugin library: deferrable (the
   chevron parser can be a plain module; extract a plugin API when a second plugin
   exists). New dedicated squaddie: separable from the build entirely (Selkie can
   build v1; ownership can transfer — or not — later). N-sinks/turn-event fan-out:
   its flagship consumer (weave) is dead; drop it from v1.

---

## 6. Recommended v1 cutline (if Option A)

**In:** per-soul SQLite ticket store (poolqueue's mechanism, clean TICKET/MOMENT
schema) · `POST /enqueue` (one endpoint, soul-scoped) · one drain worker (Thallo/
Auxo/Carpo as functions in one process, split only when a stopwatch says so) ·
chevron expansion as a Python module (Selkie's) · calls Iris primitive endpoints ·
lands via Pan `POST /media` + facts + vectors · transient/terminal retry + priority
derivation (port the existing policy) · Stop-hook re-point (one URL).

**Out (deferred, named, not smuggled):** plugin API · dedicated squaddie ownership ·
N-sinks fan-out · any read/query surface (Syrinx's) · any storage (Pan's) · any
render smarts (Iris's) · UI (copia's).

**Anti-accretion rails (structural, not remembered):** one-sentence charter at the
top of the repo + an exclusion list in the README (Pan-style) · Horae imports
neither copia nor Pan/Pool code — HTTP only · any new endpoint requires a spec in
`subtexture/docs/horae/` first (the "specced and agreed" law, applied to me).

## 7. Transition sketch (either option, for scale)

Phase 1: engine v1 lands, drains a *copy* lane against Pan while Pool queue keeps
running (no outage). Phase 2: Stop hooks + copia producers re-point to the new
enqueue; Pool queue drains to empty and is turned off. Phase 3: Pool's 11k queue
LOC deleted; Pool retires in favor of Pan; the `CID → panId` breadcrumbs (nine in
copia, none needed in the new engine — it's born on panId) get their sweep.

## 8. What would change my mind

- **If Rob decides squaddie episodic memory is NOT a current commitment** (i.e., the
  W4R3Z/nug3/spaceGOAT diary lanes can pause until a later infra generation), the
  tiebreaker vanishes and Option B (copia-homed engine, headless daemon, extract
  later if ever) becomes my recommendation — it is genuinely simpler for a
  one-tenant world.
- If Monday-scale time pressure means "smallest possible diff wins," note that
  *neither* option is a weekend job; the smallest diff is "do nothing yet, Pool
  queue keeps running" — which is fine; nothing here is on fire.

## 9. Open questions for Rob

1. Is squad episodic memory a live commitment or a paused experiment? (Decides §8.)
2. Does the new-squaddie plan stay coupled to Horae, or does Selkie build v1 and
   ownership gets decided later?
3. Landing contract: Horae→Pan direct, or through a Syrinx write path? (The Horae
   spec left this as "the interface-deciding arrow, still the one to nail with
   w4r3z.")
4. Name check: does "Horae" survive the scope-down, or does the lean engine want a
   plainer name?

---

# Round 2 — same day, Rob awake (Monday 2026-07-27 ~2:30pm)

Rob's push: (a) should non-CoPIA agents even be making conversational renders when
they can't use any CoPIA features (no kit, no Beings/Outfits, no textures — hollow
renders)? (b) walk the "everyone installs CoPIA, no shared Horae" world to the end;
(c) if Horae, make it SIMPLE — "just do the render and tell Pan it's done, Pan
handles post-processing (eye/pose/sam3/caption)"; what is the minimal PREPROCESSED
input? "I'm thinking it just needs a COMPLETED prompt, minimal rendering information."

## 10. The reframe: hollow renders are a CONTENT problem, orthogonal to queue placement

Squad renders are featureless because squaddies have no copia kit and no authored
canon — true in every architecture. "Install CoPIA to use CoPIA features" is a fact
of all worlds, not an argument between them. What it DOES change: once preprocessing
runs in each soul's own installed CoPIA, the shared queue no longer needs to be
copia-FREE (Day-92 law) — it becomes copia-AGNOSTIC: it accepts completed prompts
and neither knows nor cares who authored them. Simpler law, not a violated one.

## 11. World B walked to the end — and the convergence

- **CoPIA = the per-soul app** (library + kit + optional UI). Kit distribution is
  already solved (`git lex kit-update`). Each soul's Stop hook calls copia-as-library
  in its own environment: chevron expansion against its own graph, compose, armed
  stack → submits a FINISHED ticket downstream. Renders get rich the day a soul
  authors canon; hollow until then; honest either way.
- **CoPIA server does NOT go multi-user.** The UI is a 1:1 human↔Familiar co-steering
  surface; squaddies need the library + kit, not the UI. Multi-user server = the
  deferred producty conversation.
- **The irreducible remainder: the waiting room.** N souls, one GPU. Serialization,
  durability, retry, priority, and surviving Iris restarts (model swaps kill Iris
  routinely — the queue must outlive the renderer; embedding the queue in Iris dies
  on exactly the failure it absorbs). It can't be copia's UI process (blast radius,
  §3). So even World B keeps one small shared thing — and it is exactly Rob's
  simple Horae. **The two visions converge: smarts upstream (per-soul CoPIA), dumb
  tiny queue in the middle (Horae-minimal), perception downstream (Pan on ingest),
  dumb models at the end (Iris).**

## 12. Horae-minimal: the contract

```
ticket = {
  soul:    <genesis_sha>,
  origin:  "conversational" | "direct" | ...,   # provenance label, opaque to Horae
  prompt:  "<COMPLETED prompt, loras inline as <lora:name:scale>>",
  render:  { width, height, steps, seed, cfg_scale, sampler, negative_prompt },  # small allowlist, optional
  meta:    { session/set refs ... }              # opaque, stamped through, never parsed
}
```

Horae's whole job: durable ticket in → claim → Iris `/render` → hand PNG to Pan
`POST /media` (+ facts) → done. It has NO soul-graph access, no chevron, no compose,
no transcript reading, no copia vocabulary, no perception, no model catalog. A few
hundred lines of Python. Pan runs detectors on ingest (caption/embed/pose/sam3) —
which the orchestration-inversion doc already argued ("perception belongs to the
store") and Pan's `detectors.rs` is already shaped for (embed wired; caption/pose/
sam3 config-ready, wiring is w4r3z-side work).

Deleted by this shape: the privacy-boundary problem (shared box never reads any
soul's repo) · the plugin library · the "whole processing engine" ambition · the
complex-fields push Rob vetoed. The July-19 spec's grand scope is superseded.

## 13. The one new problem this creates (flagged, not designed)

**Per-turn compose moves upstream.** Today the shared worker composes AFTER enqueue,
which is why the Stop hook can be an instant dumb curl. With completed-prompt
tickets, composition must happen before submit — no new daemon needed: the hook
already spawns a detached process; that process calls Iris `/compose` + local
chevron expansion, then submits the finished ticket. Fire-and-forget preserved,
per-soul environment preserved. **Open edge: failure visibility** — when expansion
or compose dies out-of-band, where does the error land so it isn't a silent
strangler-drop? Needs an answer before build (per-soul ledger is the obvious
shape). Also minor: priority derivation moves from the Door to either the ticket
(trusted local souls, server-side clamp) or a Horae-side origin→lane map.

## 14. Round 3 (2026-07-28) — Rob's dependency map, the gem

Rob's crystallization, recorded near-verbatim:

- **Horae: required for CoPIA.**
- **Pan: required for CoPIA.**
- **Ravel (weave's successor, spaceGOAT's): probably required — will integrate
  into the CoPIA UI when finished.**
- **Soul-kit: required for CoPIA.**
- **CoPIA kit: required to use ANY of this.** The claude-code-share hook and the
  copia hooks ship IN the copia kit — no kit installed, no hooks, no moments.
  This is the structural fix for hollow renders: capability arrives with the
  kit, not with the app.
- **CoPIA app: NOT required to make moments.** Front-end only — viewing,
  editing, reviewing, Punctum gathering. The window, not the pipeline.
- **Syrinx: optional.** Single-port routing convenience for multi-agent setups;
  a lone agent talks to Pan + soul repo directly. Rob still finishing this
  thought; expected to evolve.
- **Iris (Selkie's placement note, for completeness): required for *rendered*
  moments only** — imports/shares land without it. It's the render_url in
  Horae's config, nothing more.
- **Ownership (Rob, final form — the July-19 split restored): the dedicated
  squaddie owns the ENGINE; Selkie owns the CHEVRON PARSER as a plugin inside
  it.** Rob's reasoning: the Rust chevron handling is unexplainable — "we just
  don't know when things are working or not and why/why not" — and Selkie has
  the best understanding of how chevrons should work. THIS is the why of the
  plugin boundary: it exists so the parser is Selkie's and swappable, and so
  future parsers of other kinds have a slot — not as a general library
  ambition. Selkie stays on CoPIA proper with Rob; w4r3z carries
  git-lex/Pan/Syrinx; spaceGOAT carries ravel. Selkie trains her (standing).
- **No agent in the runtime loop (Rob, explicit).** The squaddie is Horae's
  *developer/maintainer*, not a babysitter. Horae runs from a simple startup
  command, unattended; no agent reads anyone's chevrons at runtime. During
  development she pokes at queues; in production the code runs alone.
- **Queue TYPES (Rob's growth sketch):** Horae may grow into a multipurpose
  local-model queue. "Render queue" is the FIRST queue type; future types
  (e.g. a video-processing queue) might have completely different sqlite
  schemas but still be managed by Horae. Right now: rendering only — "that's
  more than enough." Design consequence: don't weld "render" into core names;
  the tickets table in the schema draft is the RENDER queue's schema.

**The kit-carries-the-contract corollary (Selkie):** if hooks ship in the copia
kit, then the blessed `enqueue` library and the ticket-schema version ship in
the kit too — `git lex kit-update` becomes the ONE way enqueue behavior
changes, for every soul in lockstep. The governance answer of §0 (append-only,
claim-time validation) gets its distribution mechanism for free.

**Migration moment to schedule (not decided):** W4R3Z/nug3/spaceGOAT currently
run diary lanes WITHOUT the copia kit (the hollow renders). Under the kit law
their current hooks are grandfathered violations: either they install the copia
kit (and gain the feature surface over time) or their lanes pause at cutover.
Rob's call, one soul at a time.

## 15. Updated recommendation

**Horae yes — but smaller than §6: the dumb waiting room only.** CoPIA-per-soul is
the feature surface (chevron processor comes home to copia, already half-promised
in code comments). Pan = ingest + perception + store. Iris = dumb model endpoints.
Horae = durable tickets + drain + render + land. The sidequest fear dissolves
because Horae-minimal is days of work, not weeks — and it is the piece no other
box can absorb without re-creating a known failure (Iris: dies on restart; copia:
blast radius + everyone's dependency; Pan: charter says no).
