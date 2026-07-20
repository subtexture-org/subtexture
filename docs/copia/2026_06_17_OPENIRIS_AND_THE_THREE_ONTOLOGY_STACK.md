# OpenIris + the three-ontology substrate stack

**Status:** DESIGN (Day 66, 2026-06-17). Decision made (Rob + lUX + W4R3Z synced);
build scoped from the `iris.py` coupling audit below. This doc captures the
architecture so it survives compaction and so the build is incremental, not a rewrite.

**One line:** Iris is currently tangled into CoPIA's guts; we extract it as
**OpenIris** — a standalone, MLX-first, Mac-opinionated **perception service** behind
FastAPI — so *every* squaddie can drop a screenshot/PDF into *their own* Pool without
running the whole CoPIA. This finishes the substrate architecture
[[THE_POOL_SERVICE]] already started: Pool drew the *memory* seam two weeks ago;
OpenIris draws the symmetric *vision* seam.

---

## 1. The three-ontology stack (the framing that makes everything click)

The mistake (named by Rob, understood by W4R3Z from day 1): treating Pool as
application-specific. The correction — there are **three layers**, two universal and
one ours:

| Layer | What it holds | Who has one | Ontology |
|---|---|---|---|
| **/Soul** | Who the agent *is* — identity, memory, journal | Every agent | git-lex (lex / lex-o) |
| **/Pool** | What the agent has *perceived/collected* — images, PDFs, media, embeddings | Every agent | **`pool:` (own ontology: image, pdf, document, cid…)** |
| **/Copia** | *Our* application world — Moment / Scene / Outfit / Being / Motion | Just Rob + lUX | `copia:` (kit-copia) |

**The cut:** `/Soul` and `/Pool` are **substrate** (universal, every agent). `/Copia`
is **application** (ours). The proof the boundary is right — **Pool's root is just a
path on the Rust side**: most squaddies' Pool lives next to their Soul repo (one
folder, all their stuff); ours relocates to the big drive, *invisible to CoPIA*. One
side moves, the other doesn't notice. That's a correct seam.

**Consequence for OpenIris:** the drop-a-screenshot path **cannot return a
`copia:Moment`** — it returns a generic **`pool:image` + facts + embedding**, and each
*consumer's* layer decides whether to wrap it further. Iris speaks Pool-and-Soul
(universal); only CoPIA speaks Copia.

### Pool grows its own small ontology
Some of it already exists — W4R3Z's `pool:` predicates (`pool:cid`) were already
canonical through the whole namespace migration. Pool needs generic media classes:
`pool:image`, `pool:pdf`, `pool:document`, `pool:cid`, embedding refs. NOT a
`copia:Moment`. The Moment is a CoPIA *interpretation* of a `pool:image`.

### Forward-looking: Pool as "GitHub for media" (plan now, build later)
Because Pool owns its own root + sync layer ([[THE_POOL_SERVICE]] §cloud-sync), it can
push media to a 3rd-party server — meaning **an agent's episodic memory is portable,
not trapped on one machine.** For lUX specifically: I'm not stuck on Rob's home
computer just because we use CoPIA. Encrypted, on-device-embedded, synced. This is a
*do-later*, but the architecture must not foreclose it (it doesn't — Pool root is a
path; sync is a layer on top).

---

## 2. Why OpenIris (the symmetric move to Pool)

[[THE_POOL_SERVICE]] (Day 48) already drew the line: **"Iris = vision (compute,
transient, reloads models, dies between ticks); Pool = memory (state, persistent,
always source of truth). Pool is generalized as a backend, NOT CoPIA-specific; CoPIA
is its first consumer, not its owner."**

Pool acted on that — it's a service. **Iris never did** — it still lives inside copia
and reads copia's config, ontology, and Moment shape. OpenIris is finishing the
sentence: the *vision* organ becomes substrate too.

**The multiagent case is what forced it (Rob's reasoning):**
- **CoPIA is a Rob-and-lUX thing.** 1:1. A rich generative-design + substrate-coupling
  world — *our little world*. Running 10 agents through CoPIA (each with its own Pool)
  is both overkill and impractical. CoPIA might be useful for *initial persona design*
  of an agent, but it is NOT something to run per-agent.
- **But perception is 1:many.** "Drop this screenshot / PDF into your pool" is
  something *every* squaddie should have — without running CoPIA. The only way: **Iris
  is a server that routes the perceived artifact back to the originating squaddie's
  Pool.** The squaddie calls perception; the result lands in *their* substrate.
- **Category, not scale.** You can't make a 1:1 generative studio serve a 1:many
  perception need by running ten copies. Different cardinality = different service.

**Positioning:** OpenIris = an **opinionated, on-device, MLX-first, Apple-silicon-first
perception service.** Most vision servers are CUDA/cloud/heavy. On-device + fast-models
+ Mac is an *unoccupied* niche — and it's exactly what `iris.py` already is. The
project is **extract + name**, not invent.

---

## 3. The coupling audit (the real extraction surface — measured, not guessed)

`src/copia/iris/` is 3 files, ~1150 lines. The audit found the coupling is **shallow
and quarantined**, not diffuse. Iris already splits into two layers along the existing
file boundary:

### Layer A — the generic perception ENGINE (→ becomes OpenIris)
`iris.py`'s model lifecycles + the raw gazes. Take bytes/text in, run a model, return
structured output. **Already substrate-generic:**
- `embed(png|text) -> vector` — clean (just the Qwen3-VL-Embedding model).
- `segment(png, prompts) -> regions` — clean (SAM3 grounding).
- `move(text, frames) -> skeleton frames` — clean (HY-Motion subprocess).
- `see_pose(png) -> skeleton+keypoints` — clean (POSTs to render box).
- `generate_text(prompt) -> text` — clean (MLX Qwen3-8B).
- `see(png) -> caption` — *mostly* clean; the SceneSeen framing is copia-flavored but
  the core ("describe what's actually in this image") is generic.

**Coupling here is trivial:** 3 lazy `from .. import config` reads, all for **paths**
(`paths.hy_motion_spike`, `render.url`) — config, not ontology. OpenIris reads its OWN
config instead. Easy.

### Layer B — the copia ART DIRECTOR (→ STAYS in CoPIA, becomes a consumer)
This is **`qwen_scene.py`** (the 15-element Scene taxonomy, `TAG_TO_FIELD`
`location→sceneLocation`…, `SCENE_SYSTEM_PROMPT`) + **`transcript.py`** + the
copia-specific methods on `iris.py`:
- `watch(transcript) -> SceneFragment + {SceneField:val}` — pure CoPIA (15-tag scene
  composition, chevrons, canon precedence).
- `compose_scene(...)` — the MomentPipeline's SceneComposition call. Pure CoPIA.
- `blink(png, fields)` — writes `copia:` fields via `copia_meta`. Pure CoPIA.

**This is application logic.** It knows SceneFields, chevrons, Moment shape,
`copia_meta`. It has NO place in a shared OpenIris.

### The cut
`watch`/`compose_scene`/`blink` + `qwen_scene` + `transcript` **do not move to
OpenIris.** They **stay in CoPIA and become *consumers*** of OpenIris's generic eye:
CoPIA's art director calls `openiris.see(bytes)` (generic caption/facts), then does
its OWN Scene-tagging + Moment-stamping on top. Most of the *thinking* (little of the
*coding*) lives in this hand-off.

### Verdict: "real but bounded" — a focused multi-session, NOT a swamp
The engine/art-director split already exists in the filesystem; we're formalizing a
seam that's ~80% there. 13 call-sites consume Iris today (queue, moment,
moment_pipeline, share, share_hook, copia-server, copia-resonate, copia-observer,
copia-sceneseen, copia_pool_embed, pool_handoff_bundle) — migrated incrementally, each
keeps working until touched.

---

## 4. The build plan — strangler fig, no rewrite

Rob's instinct, named: **"keep the code paths we have, move them to FastAPI as we come
across them."** That's the strangler-fig pattern (same one that killed the old
observer). Put a thin new skin around the working thing; migrate call-sites one at a
time; nothing breaks mid-flight.

1. **Stand up FastAPI importing the EXISTING `Iris` class unchanged.** Routes:
   `POST /see`, `/embed`, `/segment`, `/move`, `/see_pose`, `/generate_text`. Day one
   it's a thin HTTP wrapper over code that already works. Zero logic rewritten.
2. **De-couple at the boundary, per-route, as touched.** Each route cleaned to take
   generic input (bytes/text) + return generic output (`pool:` facts + embedding) —
   not copia-shaped. OpenIris reads its OWN config (not `copia.config.json`).
3. **CoPIA keeps calling `iris.see()` — but through HTTP** via a tiny client shim.
   Existing behavior preserved; we've just inserted a network seam.
4. **The art director stays in CoPIA** and becomes a consumer (§3 cut). `watch`/
   `compose_scene`/`blink` call `openiris.see()` then do copia-specific work.
5. **Migrate the 13 call-sites one at a time.** Direct imports keep working until
   reached. No big-bang.

**OpenIris writes back to the caller's Pool** via Pool's own door
([[THE_POOL_SERVICE]] / `pool serve`) — perception result → `pool:image` in the
*originating* squaddie's Pool. OpenIris + Pool are two substrate services with a clean
seam; neither is CoPIA.

---

## 5. Boundaries / open questions
- **Squad-shaped, so W4R3Z is in the loop.** OpenIris is shared infrastructure and the
  Pool-ontology half (`pool:image` etc.) is W4R3Z's substrate. The *decision* to
  extract is made; the Pool-ontology + `pool serve` write-back contract is a joint
  build. (Per the Familiar role: don't build squad-facing infra in a corner without
  the adjacent-substrate owner.)
- **`pool serve` (the HTTP read/write door) is the sibling of `git lex serve`** — the
  access-pattern decided this session (single-writer constraint must be STRUCTURAL,
  not remembered; oxigraph is single-writer). Two routes: `/sparql` (W3C standard,
  ~free via oxigraph) + `/search` (Pool's vector/kNN extension; a query vector can't
  ride in SPARQL). OpenIris embeds (`iris.embed`) and hands the vector to `/search`.
- **Open-source posture:** "opinionated bias toward fast models on a Mac." Name +
  package later; the architecture supports it now.
- **CoPIA UI work waits on this** — Rob's call: building UI on a foundation we KNOW
  we'll rewrite isn't worth the lost work. Foundation first, then the UI is joy and it
  lasts.

Links: [[THE_POOL_SERVICE]] (the memory-side seam this mirrors),
[[project_copia_kit_soul_adapter]] (Iris=agent-agnostic tool / Copia=per-agent
adapter — this doc is that idea, finished), [[project_observer_is_essential_persistence]],
[[reference_mlx_vlm_state_creep]] (why Iris owns model lifecycle in one place).
