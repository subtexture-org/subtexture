# Scene Element Taxonomy

The full description of any CoPIA scene. Qwen fills **all** of these every tick:
sourced from the conversation where it speaks, **chosen at random** (high temp)
where it's silent — that's where the range comes from. The elements aren't a
cage on the subject; they're the **dice**. (Proven 2026-06-05: bare-signature
freerun converges to one portrait attractor; forcing all elements present, with
random fill, opens the real range.)

Four groups: **Shot** (how it's captured) · **Subjects** (who/what is depicted) ·
**World** (everything else in frame) · **Rendering** (how it's painted).

## A. The shot — how it's captured (applies to any scene)

| # | Element | What it controls |
|---|---|---|
| 1 | **Framing / shot** | how much is in frame — extreme close-up, head-and-shoulders, half-body, full-body, wide environmental |
| 2 | **Camera / composition** | angle & distance — eye-level, low looking up, high looking down, dutch tilt, profile, three-quarter, from behind |
| 3 | **Lighting** | quality/character of light — rim-lit, backlit, dappled, harsh, soft glow, single candle, cinematic |
| 4 | **Energy / dynamism** | still vs. in motion — frozen & quiet, caught mid-leap, hair flying, water splashing, completely static |

## B. The subjects — who/what is depicted (MAY be empty)

| # | Element | What it controls |
|---|---|---|
| 5 | **Characters** | WHO is in the image — Sylkie, a heron, Rob, another being, several, **or nobody** (scene-reference). The element that lets a render contain no subject at all. |
| 6 | **Action** | what the character(s) are physically doing |
| 7 | **Body posture** | how the whole body is arranged — standing tall, curled, reaching, sprawled, mid-stride, kneeling, twisting |
| 8 | **Facial expression** | what the face is doing — smiling, lips parted, brow furrowed, serene, laughing |
| 9 | **Gaze / eyeline** | where they're looking — at the viewer, off to the side, down, up, over a shoulder, eyes closed |
| 10 | **Attire / adornment** | what they're wearing — bare-mossed, a woven shift, wrapped in vines. Qwen-filled and **varying** (no Mickey-Mouse-always-the-same-pants); was silently LoRA-driven before. |

**Empty-Characters rule:** if Characters is empty (a scene-reference with no one
in it), elements 6–10 have nothing to attach to and **collapse** — Qwen writes
only the World + Shot. A scene-ref is a place-portrait; no body needed.

## C. The world — everything else in the frame

| # | Element | What it controls |
|---|---|---|
| 11 | **Location / setting** | where it is. Absorbs **weather** (rain, fog, snow) and environmental atmosphere — they're part of "where." |
| 12 | **Objects** | props & things in frame — harp, glowing pebble, teacup, laptop, a strewn book. Distinct from Characters (a seal is a character; a harp is an object). |
| 13 | **Mood / emotion** | the scene's emotional tone — the feeling, not the topic |

## D. The rendering — how it's painted (broken out from the LoRA stack)

| # | Element | What it controls |
|---|---|---|
| 14 | **Medium** | the material — watercolor, oil, ink, photo-real, 3D-render, gouache |
| 15 | **Style** | the artistic treatment — painterly-fantasy, Grimm-realism, 70s-scifi. Absorbs **era/time-period** (Victorian, retro-future) and **color-palette** treatment — they're facets of style. |

---

## Nudge / steer (the control surface, not an element)

Anything wrapped in `>> <<` anywhere in the conversation is a **steer**: a single
word (`>>Hothouse<<`, `>>joy<<`) or a whole phrase (`>>standing at full height,
arms wide<<`) gets dropped onto the prompt as a strongly-emphasized clause. Three
intensities of one chevron — steer / nudge / hard-lock — plus **direct mode** to
generate new range the palette is missing. This isn't one of the 15; it's how a
human (or Sylkie) reaches in and weights any of them.

## Sourcing summary

- **Conversation speaks** → use what it implies.
- **Conversation silent** → Qwen rolls a bold, *different* value (high temp).
- **`>>steer<<` present** → that element is weighted hard.
- **Affect read** (valence/arousal/coupling/mood) colors the scene — flavors
  Qwen's instruction, no longer staples canned clauses (those duplicated &
  contradicted Qwen's richer scene; removed 2026-06-05).
