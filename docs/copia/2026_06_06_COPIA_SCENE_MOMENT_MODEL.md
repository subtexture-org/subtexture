# CoPIA — the Moment data model (converged 2026-06-06; ready to lock)

**Status:** 🟢 converged with Rob, ready for kit v0.4. Created/iterated 2026-06-06
(Selkie-4.8).

**Anchors:**
- A **Moment** is the PNG + its metadata — the one persisted artifact.
- **Scene** is *not* a stored Thing — it's the transient scene-graph (the
  query/bundle) handed to the observer. No `sceneId`.
- The per-character binding ("who wears/holds what") **is** real and stored — as
  a small per-Being node on the Moment. We call it the Being's **Appearance**
  (a.k.a. loadout). It is *just* "a Being + the Items it's wearing/holding here."

---

## Three layers

| layer | what it is | persisted? |
|---|---|---|
| **Canon** (`/Copia/`) | Place · Being · Item · Outfit — durable, curated, authored `.md` | **yes** |
| **scene-graph** | the *intent*, assembled live from canon + conversation + `>>chevrons<<` | **no — transient**, a query handed to the observer |
| **Moment** | the **PNG + metadata** — records the intent that made it | **yes** — the anchor |

**Canon shapes:**
- **Place / Being / Item** — the atomic, identified entities (`placeId` etc.).
- **Item** carries `affordance ∈ {wearable, holdable, prop}` — so worn-vs-held is
  a property of the Item, not something the Moment must restate.
- **Outfit** = a **convenience join over Items** (`kung-fu-garb → {Robe, Staff}`).
  A named, reusable bundle you can summon as one. Not a field-owner.

---

## The view from the Moment

```mermaid
flowchart LR
    M(["🖼️ MOMENT<br/>the PNG + its metadata"])

    subgraph meta["── the Moment's own metadata ──"]
      direction TB
      PV["provenance<br/>momentId · seed · promptModel<br/>timestamp · sessionId · sourceUuids"]
      SL["scene-level intent — recorded<br/>location · lighting · mood · style · objects<br/>framing · camera · energy · action · medium<br/>promptFragment"]
      CUR["curation<br/>preferenceFlag · steerToward/Away/Wish"]
      SEEN["seenFields · LATER<br/>what Qwen observed in THESE pixels"]
    end

    M --- PV
    M --- SL
    M --- CUR
    M -.-> SEEN

    M -->|intentPlace| P[("Place · canon<br/>Dojo")]

    M -->|presents| A1{{"Appearance · per-Being node<br/>posture · gaze · expression"}}
    M -->|presents| A2{{"Appearance · per-Being node"}}

    A1 -->|being| B1[("Being · canon<br/>Selkie")]
    A1 -->|item| I1[("Item · canon<br/>Kung-Fu-Robe · wearable")]
    A1 -->|item| I2[("Item · canon<br/>Staff · holdable")]
    A2 -->|being| B2[("Being · canon<br/>Rob")]
    A2 -->|item| I3[("Item · canon<br/>Jesus-Sandals · wearable")]
```

Cylinders = persisted canon. Hexagons = the per-Being **Appearance** nodes —
nested data on the Moment, no id of their own. Each one = one Being + the Items
it has on/in-hand here, plus that being's realized posture/gaze/expression
(per-being, because in a two-person frame "looking at each other" differs by who).

The stored Moment, in Rob's notation:
```
Place: Dojo
Being Selkie:
  Item: Kung-Fu-Robe
  Item: Staff
Being Rob:
  Item: Jesus-Sandals
```

---

## The pipeline (chevron → Moment)

```mermaid
flowchart TD
    T["conversation turn + >>chevrons<<<br/>+Being:Selkie +Outfit:kung-fu-garb +Being:Rob +Item:jesus-sandals  ~ronin mood"]
    T -->|intercept + adjacency-group| G["bound refs<br/>Selkie{kung-fu-garb} · Rob{jesus-sandals}"]
    G -->|SPARQL resolve canon → TEXT| R["resolved text<br/>'Selkie: heterochromatic eyes, mossy, in a Black Martial Arts Robe holding a Staff;<br/>Rob: a man in Jesus sandals…'"]
    R -->|+ conversation turns| O["Observer (Qwen3-VL)"]
    O --> SI["SceneIntent (15 fields) + Prompt"]
    SI -->|Flux| MO(["🖼️ Moment (PNG + metadata)"])
```

- **Chevron grammar:** `+Type:id` binds canon · `~text` injects a no-canon vibe ·
  `+Scene: …` stages an action (transient, just more info to the observer).
- **Adjacency join:** each `+Item`/`+Outfit` attaches to the **most-recent
  `+Being`** until the next `+Being`. Input shape = stored shape.
- **Resolve-to-text:** canon IDs → full descriptions (from the `.md`) *before* the
  observer. The bare ID never reaches Flux.
- **Moment** stores: scene-level fields + `promptFragment` + the `presents`/
  Appearance nesting + provenance (+ later `seen*` + curation).

---

## The 15 Scene\* fields — where each lands

| fields | canon owner | recorded on |
|---|---|---|
| location, lighting, mood, objects(ambient), style | Place | **Moment** (scene-level) |
| framing, camera, energy, action, medium | — (dynamic) | **Moment** (scene-level) |
| characters, posture, expression, gaze | Being | **Appearance** (per-Being) |
| attire | Item(wearable) | derived from the worn Items in the Appearance |

10 scene-level on the Moment, the per-character ones on each Appearance.

---

## Settled decisions

- **Q1** Scene = transient scene-graph, no node, no `sceneId`. ✔ (persisted-Scene
  shelved; grouping recoverable via query or a future `renderSessionId`.)
- **Q2** The binding is real and stored — as a per-Being **Appearance** node
  nested on the Moment (it's "the Being + its Items"; flat links can't express it).
  Name `Appearance` (Being-first reading). ✔
- **Q3** Keep **Outfit** as a convenience **join over Items**; Items are atomic and
  carry `affordance`. (Supersedes both "Outfit owns attire" and "collapse to Item.") ✔
- **Q4** 10 scene-level fields on the Moment; characters/posture/expression/gaze on
  the Appearance; attire derived from worn Items. ✔
- **Q5** One ontology in the kit, all `repolex.ai/ontology/kit/copia/`. `Moment`
  and `Appearance` are **graph-only** (no `.md`, never `git lex create`'d). Canon
  (Place/Being/Item/Outfit) keeps its folders. ✔

---

## kit v0.4 — what to build (via the dev loop, after backfill)

- **Canon:** add `Item.affordance`; redefine `Outfit` as a join over Items
  (`outfitIncludes → Item`); drop Outfit's scene-field ownership; fold today's
  `Copia/Outfit/moss-green-gown` accordingly.
- **Graph-only classes:** add `copia:Moment` + `copia:Appearance` to `copia.ttl`
  (confirm git-lex's empty-folder behavior; ignore/suppress the folders).
- **PNG/XMP (defer until backfill done):** canon links as repeated properties;
  `presents` → nested Appearance blank nodes (XMP is RDF/XML — nesting is native);
  historical single-being PNGs migrate to one Appearance each (mechanical).
- **Observer:** chevron parse w/ adjacency join → SPARQL resolve → text → render →
  stamp the Moment (scene fields + Appearance nesting + provenance).
```
