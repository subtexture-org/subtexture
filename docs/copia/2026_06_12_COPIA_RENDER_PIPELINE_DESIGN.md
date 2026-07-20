# CoPIA Render Pipeline — the one flow

**Status:** designing (Day 50). This is the target. Not what exists today.

The goal: ONE clear pipeline that every render flows through, no matter the
origin. Structured scene data is built once, carried the whole way, used to
build the prompt, and written into the PNG at the end. Nothing falls on the
floor. No loose scripts.

---

## The key insight

There is no separate "SceneInformation" object. **The Moment IS the object**, and
**`depicts` IS the scene graph** (built Day 50):

```
Moment ── depicts ──▶ Beings / Items / Outfits / Places   (each w/ a canon description)
```

A Moment born empty gets a `depicts` list (the pointers to what's in frame). At
prompt-time we **look those ids up (SPARQL), grab their descriptions**, and hand
them to Qwen as context. The rich per-entity descriptions are NEVER copied onto
the Moment — they live once in canon and are reached by join. The Moment stores
the *pointers* (depicts) + the realized *scene-level* fields + narrative +
provenance.

---

## The flow

```mermaid
flowchart TD
    O["NEW MOMENT<br/>origin = conversational · direct · nocturne · autogen"] --> D

    D["DECIDE depicts<br/>which Beings/Items/Outfits/Places<br/>are in the frame (ids)"] --> L

    L["LOOK UP (SPARQL)<br/>join each id → its canon description<br/>= the Scene Information doc"] --> Q

    Q{"Qwen needed?"}
    D -.->|nocturne: empty depicts| Q
    L --> Q

    Q -->|"yes (convo/direct/autogen)"| QW["QWEN<br/>fill missing scene-level fields,<br/>write prompt, report what it added"]
    Q -->|"no (nocturne)"| NAR["narrative IS the prompt"]

    QW --> R
    NAR --> R

    R["RENDER (the shutter)<br/>prompt → PNG"] --> B

    B["BLINK<br/>write Moment into PNG:<br/>depicts + scene fields + narrative + origin + provenance"] --> PNG

    PNG["PNG on disk = ground truth"]
```

---

## The "Scene Information" doc handed to Qwen (the join output)

```
# Beings Depicted
Sylkie: <description, looked up from canon by id>
Rob: <description, looked up from canon by id>

# Items Depicted
Golden Bow: <description>

# Scene narrative
Rob and Sylkie chillaxing in the pool; Sylkie shooting Rob's heart with an
arrow from the golden bow.

## Instructions
The above is a partial description of the image. Fill in anything not provided
(style, camera angle, lighting, …), then write the render prompt. For anything
you added, report which Moment fields you filled.
```

---

## Origins — ONE path, two switches

Switch A: is `depicts` empty?   Switch B: does Qwen run, or is narrative the prompt?

| Origin | depicts | narrative | Qwen runs? |
|--------|---------|-----------|------------|
| **conversational** | ids from chevron / conversation | from conversation | yes — fills gaps + writes prompt |
| **direct** | ids you specify | what you specify | yes — *identical to conversational* |
| **nocturne** | *empty* (depicts nobody) | the full prompt Sylkie wrote | **no** — narrative IS the prompt |
| **autogen** | (later) auto-varied | (later) modified prompt | yes, auto-driven. *Showcase = autogen.* |

> nocturne = empty depicts + skip Qwen. Everything else = lookup depicts + run Qwen.
> autogen's "auto-varied prompt / auto-modified LoRA" is a LATER feature (post-Pool);
> for now it behaves like the others. Showcase modes ARE autogen.

---

## THE ONE GOVERNING RULE

> The Moment object provides **as much scene information as possible**, two ways:
> - if a piece of info is a **corpus Thing** (Being / Item / Outfit / Place) →
>   store its **id** in `depicted` (don't copy the description).
> - otherwise → store the **literal value** (`mood = ecstatic`), or let the
>   **narrative** prose carry it ("wearing a ballroom gown").
>
> At prompt-time, resolve every `depicted` id → its canon description, assemble the
> Scene Information doc, hand to Qwen (or render the narrative directly for
> nocturne). At blink, write the whole Moment into the PNG.

**Think of a Moment as an imaginary .md file** — same shape as a canon Thing
(frontmatter fields + prose body), but born from a render instead of authored, and
`depicted` is its links out:

```
copia.Moment.momentId  = {blank until render → cid}
copia.Moment.depicted  = sylkie       (Being)
copia.Moment.depicted  = rob          (Being)
copia.Moment.depicted  = golden-bow   (Item)
copia.Moment.mood      = ecstatic
copia.Moment.style     = Botticelli
---
Sylkie is melting Rob with golden arrows to his heart. A cherub floats in the air.
```

### Consequences (questions this rule dissolves)
- **Attire / clothing is NOT a Moment field and NOT a forced Being field.** If an
  Outfit/Item is depicted → start from it. If not → the narrative says what she's
  wearing. So `sceneAttire` is dropped entirely — depicts(Outfit/Item) + narrative
  already cover it.
- **The "15 fields on Moment" debate is moot.** The Moment holds whatever scene
  info it has — corpus Things as ids, everything else as literals/narrative. The
  per-character detail rides in via depicted Beings, not Moment columns.

---

## What's NOT decided yet (the real forks)

- [ ] Where does each piece LIVE in code? (the `copia` package + ONE entry, not loose scripts)
- [ ] Is the render step (the shutter) promoted into the package as the RENDER piece?
