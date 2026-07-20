# CoPIA Chevron Grammar — LOCKED (Day 33, 2026-06-07)

The `>>chevron<<` staging language: how Rob (or lUX) directs a render in-line,
inside the conversation the observer reads. This is the **input side** of the
pipeline — parse + resolve canon to a facts dossier — and it is GPU-free.

    >>chevron<<  →  parse  →  adjacency-group  →  resolve canon IDs to text  →
    dossier  →  (observer: Qwen3-VL reads transcript + dossier → SceneIntent → Flux → Moment)

Reference impl: `scripts/copia_chevron.py` (run it with no args for the demo set).

---

## The delimiter

`>> … <<` — stored as literal ASCII `>>`/`<<` in the transcript JSONL (verified
Day 33; the "box" Rob sees is his terminal's markdown renderer, not the stored
bytes — the observer reads bytes, so it's fine). One delimiter for the whole
steering channel: chevrons mean *"I'm annotating the render/affect layer, not
talking to you."* Same channel as the affect chevrons (`>>frustrated<<`) and the
visual-identifier bridge (`>>BIRDS<<`).

## Two modes

- **FRESH** — name the cast / place / action, **no prefix**. Everything named is
  "present" by default (the implied axis is `+`).

      >>&rob hugs &sylkie @tide-room<<

- **EDIT** — diff against the *last render*. The `+/-/~` axes prefix a target.
  This is the "I'm looking at this image and wish it had…" framing.

      >>+&rob<<        add Rob to the frame
      >>-bull<<        keep the bull out
      >>~moonlight<<   lean toward moonlight

  **TODO (parked, designed-for):** an EDIT-mode chevron writes the *last PNG's*
  steering vectors via `copia_meta.set_steer` — `+` → `SteerToward`, `-` →
  `SteerAway`, `~` → `SteerWish`. Gated on the observer being live + a "current
  frame" concept. The parser already tags the axis so this routes cleanly later.

## Sigils — canon bindings (resolve against `/Copia/<folder>/<id>.md`)

| sigil | class  | folder    | example          |
|-------|--------|-----------|------------------|
| `&`   | Being  | `Being/`  | `&sylkie`        |
| `@`   | Place  | `Place/`  | `@tide-room`     |
| `#`   | Item   | `Item/`   | `#staff`         |
| `$`   | Outfit | `Outfit/` | `$kung-fu-garb`  |

`$` = the **bundle** (BLING) — an Outfit is a convenience join over Items
(`outfitIncludes`); the resolver expands it to its member Items, which inherit
the outfit's axis. Each sigil maps to exactly ONE folder — no ambiguity, no
tie-break (we rejected collapsing Item+Outfit into one sigil for this reason).

`<id>` == filename by convention. The resolver reads frontmatter **off the .md
file on disk** (always-current), NOT the git-lex graph — the graph is for
cross-cutting recall ("which Moments had Selkie + Rob"), and it stores each
field as its own versioned, content-hash-keyed entity node (great for
time-travel, needless ceremony for "give me Sylkie now").

## Axes (the PNG steering grammar — optional prefix, default `+`)

| axis | meaning                        | routes to            |
|------|--------------------------------|----------------------|
| `+`  | present / bind / toward (default) | (include)         |
| `-`  | present, want it GONE           | SteerAway / negative |
| `~`  | wish toward, not committed      | SteerWish            |

Same notation you type in a chevron **and** that gets stored in a PNG review.
One grammar across the whole stack.

## Adjacency-join

Each `#Item` / `$Outfit` attaches to the **most-recent `&Being`**. A `&Being`
with nothing after it is just present. Items/outfits before any being are loose
**scene props**. `@Place` is scene-level (last one wins). This is how
"whose-items-are-whose" binding falls out of token order, for free — no nested
binding node needed (the Appearance debate; flat won).

    >>&sylkie $kung-fu-garb &rob #staff<<
       sylkie wears kung-fu-garb · rob holds the staff

## Scene-field steer (lowercase `field:value` — sets a SceneIntent field, no lookup)

    >>mood:joyful<<  >>lighting:dusk<<  >>style:schiele<<  >>camera:low<<

`field:val` (lowercase) pokes a scene field directly — distinct from a capital
`&@#$` canon binding by case alone. Sets `sceneMood`, `sceneLighting`, etc.
Highest precedence in the merged scene fields (explicit steer ▸ Place default ▸
Being default).

## Negation — the one irreducible operator

    >>-bull<<                  one word
    >>-Jesus eating pizza<<    a phrase (runs to the next sigil/steer or a comma)
    >>...scene... -text -clutter<<   trailing negations

You **cannot negate in prose to a generative model** ("a scene with no bull"
reliably renders a bull). Negation must be a structured signal that routes to
`SteerAway` / a negative-prompt and never into the descriptive text. So if the
grammar trimmed to one operator, it'd be `-`. A negation **phrase** runs to the
next structured token **or a comma** (the escape hatch):

- `-text, squared off mid-bow` → negate "text", then free direction
- `squared off mid-bow -text`  → free direction, then negate "text" (trailing habit)
- `-Jesus eating pizza @tide-room` → negate the whole phrase, then Place

**Habit:** put negations LAST, or use a comma to end one. (A negation directly
followed by free direction with neither separator will merge — by design; the
two are structurally identical otherwise.)

## Free direction (bare words → raw note to the observer)

Anything with no sigil and no `field:` colon is free direction — the observer
reads it as staging ("squared off mid-bow", "MORE BIRDS"). A stray leading `~`
or `+` on free text is stripped as noise (those axes only mean something on a
target). `&rob hugs &sylkie` → the "hugs" is free direction the observer weaves.

## The dossier (what the observer receives)

NOT prose — a fenced, labeled **facts block**, mirroring `copia-observer`'s
`_resonance_clause` idiom. The chevron layer resolves IDs to canon facts and
hands them over as source material; it does **not** write a competing draft
(Rob's call: "pass raw outputs without weaving — we aren't creating another
layer between the database and what the observer constructs"). Shape:

    --- STAGED SCENE (from >>chevron<<) ---
    PLACE <id>: <description>
        default location/lighting/mood/style/objects: <Place scene defaults>
    BEING <id>: <description>
        default characters/posture/expression/gaze: <Being scene defaults>
        outfit <id>: <desc>
            item <member> [worn]: <desc>
        item <id> [held]: <desc>
    STEER <field> → <value>
    NEGATE (keep OUT — do NOT render these): <concepts>
    DIRECTION (free, no canon): <staging notes>
    <instruction footer: descriptions are canon; defaults are a prior the
     conversation can override; NEGATE must be absent; DIRECTION is staging>
    --- END STAGED SCENE ---

Missing canon degrades **loudly** (`<id> — NOT IN CANON`), never silently —
no-silent-truncation discipline, in the prompt itself.

Precedence (locked): `>>chevron<< ▸ canon ▸ resonance ▸ invent`. Chevron facts
are a STRONG prior (explicit direction), above resonance, but the observer still
directs the picture.

## Delivery

The **observer parses chevrons inline** on its ~12s tick: read recent turns from
the transcript JSONL → scan for `>>…<<` → `copia_chevron.process()` → inject the
dossier into Qwen's `full_prompt` beside `_resonance_clause`. No hook, no extra
process, no race. (Wiring into `copia-observer` is the next build step.)

## Status

- **Parser + resolver + dossier:** DONE (`copia_chevron.py`), all cases tested.
- **Observer wiring:** next (inject dossier into `call_qwen_summarizer`).
- **EDIT-mode → set_steer on last PNG:** parked TODO, grammar designed for it.
