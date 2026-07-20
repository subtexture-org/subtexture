# CoPIA Data Model — Spec 🔒 LOCKED

**Status:** 🔒 locked 2026-06-06 (Rob signed off). Build target: kit **v0.4**.
Iteration history: `2026_06_06_COPIA_SCENE_MOMENT_MODEL.md`; system context:
`2026_06_06_COPIA_ARCHITECTURE_MAP.md`.

---

## TL;DR

Canon entities (referenced in conversation via typed `>>chevrons<<`) are
resolved into descriptive text, handed to the observer with the conversation,
and rendered. The **PNG + its metadata is the Moment** — the only persisted
render artifact. The Moment stores the observer's **SceneIntent** (which holds
the who-wears-what binding *as text*) plus **flat presence-links** to the canon
it drew on. No nested binding structure — recall queries *presence*, and the
binding is preserved in the SceneIntent. **Scene** is not stored (transient query).

---

## Glossary

| term | meaning | persisted? |
|---|---|---|
| **Canon** | curated durable entities in `/Copia/`: Place, Being, Item, Outfit | **yes** (authored `.md` → graph) |
| **scene-graph** | the *intent* for one render, assembled live | **no** — transient query to the observer |
| **Moment** | the **PNG + its metadata** — the rendered artifact | **yes** — the anchor |
| **scene-state** | the live, mutable staging that persists across turns (who's present, wearing what, where) | **v2 — deferred** (see end) |

> *Retired during design:* a nested per-Being **Appearance** node. Dropped — flat
> presence-links + the saved SceneIntent cover every query we'll actually run.

---

## Canon (`/Copia/`, authored, persisted)

| class | key fields |
|---|---|
| **Place** | `placeId` + scene defaults: `sceneLocation`, `sceneLighting`, `sceneMood`, `sceneStyle`, `sceneObjects` |
| **Being** | `beingId` + scene defaults: `sceneCharacters`, `scenePosture`, `sceneExpression`, `sceneGaze`; `wears → Outfit` (default look) |
| **Item** | `itemId`, `itemName`, `itemDescription`, **`affordance ∈ {wearable, holdable, prop}`** |
| **Outfit** | `outfitId`, `outfitName`, `outfitDescription`, **`outfitIncludes → Item[]`** — a convenience join (named, reusable bundle) |

- **Item** is the atomic thing; `affordance` says worn / held / ambient.
- **Outfit** just *groups* Items (`kung-fu-garb → {Robe, Staff}`); it owns no scene
  fields. A single garment is simply an `Item(wearable)` — no Outfit needed.
- Canon scene fields are **defaults** the resolver expands into prompt text.

---

## The Moment (anchor) — flat

```mermaid
flowchart LR
    M(["🖼️ MOMENT<br/>the PNG + its metadata"])

    subgraph meta["── the Moment's own metadata ──"]
      direction TB
      PV["provenance<br/>momentId · seed · promptModel<br/>timestamp · sessionId · sourceUuids"]
      SI["SceneIntent (recorded)<br/>location · lighting · mood · style · objects<br/>framing · camera · energy · action · medium<br/>promptFragment ← holds who-wears-what as TEXT"]
      CUR["curation<br/>preferenceFlag · steerToward/Away/Wish"]
      SEEN["seenFields · LATER<br/>what Qwen observed in THESE pixels"]
    end
    M --- PV
    M --- SI
    M --- CUR
    M -.-> SEEN

    M -->|intentPlace| P[("Place")]
    M -->|intentBeing| B1[("Being: Selkie")]
    M -->|intentBeing| B2[("Being: Rob")]
    M -->|intentItem| I1[("Item: Kung-Fu-Robe")]
    M -->|intentItem| I2[("Item: Staff")]
    M -->|intentItem| I3[("Item: Jesus-Sandals")]
    M -->|intentOutfit| O1[("Outfit: kung-fu-garb")]
```

- **Flat presence-links** (`intentPlace` / `intentBeing` / `intentItem` /
  `intentOutfit`) — repeated RDF properties (not comma-joined, not `rdf:Bag`), so
  every one is graph-traversable. They answer presence queries.
- The **binding** (whose robe, whose sandals) lives in `promptFragment` /
  SceneIntent — preserved as text, re-parseable, just not as queryable triples.
- Two Moment jobs: **be findable** (flat links) + **preserve what rendered**
  (SceneIntent). Neither needs nesting.

---

## Worked example

```
>> +Being:Selkie +Outfit:kung-fu-garb  +Being:Rob +Item:jesus-sandals  ~ronin dusk <<
```
Stored on the Moment:
```
intentPlace : Dojo
intentBeing : Selkie, Rob                  (repeated properties)
intentItem  : Kung-Fu-Robe, Staff, Jesus-Sandals
intentOutfit: kung-fu-garb
promptFragment: "…Selkie in a Black Martial Arts Robe holding a Staff; Rob in Jesus sandals…"
+ scene-level fields + provenance
```
Find it again: *Moments with `intentBeing` Selkie AND Rob AND `intentItem`
Staff, last week.* The "whose robe" detail is in `promptFragment`.

---

## The pipeline: chevron → Moment

```mermaid
flowchart TD
    T["conversation turn + >>chevrons<<"]
    T -->|intercept · adjacency-group| G["bound refs<br/>Selkie{kung-fu-garb} · Rob{jesus-sandals}"]
    G -->|SPARQL resolve canon → TEXT| R["resolved descriptions (from each .md)"]
    R -->|+ conversation turns| O["Observer (Qwen3-VL)"]
    O --> SI["SceneIntent (15 fields) + Prompt"]
    SI -->|Flux| MO(["🖼️ Moment (PNG + metadata)"])
```

**Chevron grammar:** `+Type:id` binds canon · `~text` injects a no-canon vibe ·
`+Scene: …` stages an action (transient). **Adjacency join:** each `+Item`/
`+Outfit` attaches to the most-recent `+Being`. **Resolve-to-text:** ids expand to
full descriptions *before* the observer — the bare id never reaches Flux.
Precedence: `>>chevrons<< ▸ canon ▸ resonance ▸ invent`.

---

## The 15 Scene\* fields — placement

| fields | canon default owner | recorded on Moment as |
|---|---|---|
| location, lighting, mood, objects, style | Place | scene-level SceneIntent |
| framing, camera, energy, action, medium | — (dynamic) | scene-level SceneIntent |
| characters, posture, expression, gaze | Being | folded into promptFragment / SceneIntent |
| attire | (worn Items' descriptions) | folded into promptFragment / SceneIntent |

---

## Decisions (🔒 locked)

1. **Moment = PNG + metadata.** The persisted unit.
2. **Scene = transient** scene-graph; no node, no `sceneId`.
3. **Flat storage.** Flat presence-links (`intentPlace/Being/Item/Outfit`, repeated
   properties) + the saved **SceneIntent** (binding-as-text). **No Appearance /
   nesting** — *criterion: recall queries presence, and the binding survives in
   SceneIntent.*
4. **Outfit = join over Items** (`outfitIncludes`); **Item carries `affordance`**;
   single garments are just `Item(wearable)`.
5. **Canon owns scene-field defaults** (Place 5, Being 4); the Moment records the
   realized SceneIntent.
6. **One ontology, one namespace** `repolex.ai/ontology/kit/copia/` (vestigial
   `art.ifi.sh` retired 2026-06-17). `Moment` is a **graph-only** class (no folder,
   never `git lex create`'d); canon keeps folders.
7. **Links = repeated RDF properties** (traversable).

---

## v2 — deferred (named so v1 won't box it out)

**Scene-state continuity.** Across turns, presence/outfit/place **decay** when a
chevron scrolls out of the observer's window (Rob pops out; Selkie loses the
motorcycle outfit; even default-you needs re-asserting). The fix is a small
mutable **scene-state** buffer — who's here now, wearing what, where — updated by
chevrons-as-events (`enter`/`exit`/`wears`/`move`) and carried forward; each render
reads `scene-state + recent turns`. Not a hard problem ("a programming thing");
surfaces around control-nets. **Deferred to v2.** Orthogonal to storage above.

---

## Build plan

**Now — kit v0.4 (GPU-free, dev loop: edit kit source → push → `kit-update` → `sync`):**
- **Item:** add `affordance`; drop `sceneObjects` (an item's look = its description).
- **Outfit:** drop `sceneAttire`/`sceneStyle`; add `outfitIncludes → Item`.
- **Scene fields:** `sceneStyle`/`sceneObjects` → Place-only (retire the double-domain);
  Place keeps 5, Being keeps 4.
- **Add graph-only `copia:Moment`** with `intentPlace/Being/Item/Outfit` (links),
  scene-level fields (incl. 5 dynamic), `promptFragment`, provenance. Test git-lex's
  empty-folder behavior for the graph-only class; ignore/suppress.
- **Re-fold** `Copia/Outfit/moss-green-gown` → `Item(wearable)` (single garment).

**After backfill (GPU contention; also unblocks observer relaunch):**
PNG writer (repeated-prop links), historical migration, namespace+casing migration
(`copia_migrate.py`), observer chevron-parse/resolve. `seen*` + curation formalized
when built.
```
