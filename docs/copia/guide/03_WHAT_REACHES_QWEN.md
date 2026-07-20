# What a Moment passes to Qwen — and the unified brief

> Part of the CoPIA **guide** (`docs/guide/`). Follows `02_SOURCES_AND_LIFECYCLE.md`.

Two questions this chapter answers: **what information actually reaches Qwen today** (and
through which channels), and the design for a **single, standardized "Moment → Qwen"
representation** so that no matter where a Moment originates, the information we hand the VL
has one describable shape.

The goal (Rob's framing): *not* heavy-handed about content — **describable structure.**
"Here is the STRUCTURE of the information we pass to Qwen, based on our various source
use-cases." Each source fills the structure as it sees fit; the structure itself is fixed.

---

## Part A — The three Qwen touch-points today

Qwen3-VL-8B is hit in three different places, and **each takes a different, ad-hoc input.**
That divergence is the thing the unified brief fixes.

| Touch-point | Iris method | What's passed to Qwen | Role |
|---|---|---|---|
| **COMPOSE** | `watch()` → `build_watch_prompt()` | `conversation_text` + `chevron_dossier` + `resonant_bundle` (text only; a dummy 1×1 image) | enrich stage — *fill the generative gap* |
| **SEE** | `see_resident()` | the rendered **PNG** + a fixed `_see_template` | after render — *honest mirror* |
| **LM** | `generate_text()` | a bare prompt string | misc text (e.g. dream stitch) |

```mermaid
flowchart TB
    M["Moment"] --> EN["enrich"]
    EN -->|conversation_text| BW["build_watch_prompt"]
    EN -->|chevron_dossier| BW
    EN -->|resonant_bundle| BW
    BW --> W["Iris.watch() → Qwen<br/>(COMPOSE the scene)"]
    R["rendered PNG"] --> SR["Iris.see_resident() → Qwen<br/>(SEE / mirror)"]
    TXT["bare prompt"] --> LM["Iris.generate_text() → Qwen<br/>(LM)"]
    classDef drift fill:#fff3cd,stroke:#d4a017;
    class BW drift;
```

### The drift (why this needs unifying)
`build_watch_prompt` takes **`conversation_text`** — raw transcript — **not a Moment.** The
Moment's resolved graph (its `depicts` cast descriptions, place body, camera/pose intent)
reaches Qwen only *indirectly and per-channel*: chevrons via `chevron_dossier`, history via
`resonant_bundle`, conversation via raw text. So:
- A **conversational** Moment passes the transcript.
- A **wander** Moment passes a seed.
- A **dream** Moment (future) would pass… undefined.

**There is no single canonical "here is this Moment, Qwen" door.** Same problem class as the
two drifted *forge*-prompt builders we unified in `prompt_compose` (Day 75) — but one layer
earlier: the *input to Qwen*, not the *output to forge*.

---

## Part B — The structure we already send (the 15 elements)

The COMPOSE prompt already has a describable spine: **a scene is FIFTEEN elements.** Qwen's
only job is to fill the ones the Moment left unspecified, keep the ones it specified, and
return `SCENE:` prose + `TAGS:` labeled values. This taxonomy IS the standard structure —
the unified brief formalizes *how each source populates it*, not the taxonomy itself.

| # | Element | # | Element | # | Element |
|---|---|---|---|---|---|
| 1 | framing/shot | 6 | action | 11 | location/setting |
| 2 | camera/composition | 7 | body posture | 12 | objects |
| 3 | lighting | 8 | facial expression | 13 | mood/emotion |
| 4 | energy/dynamism | 9 | gaze/eyeline | 14 | medium |
| 5 | characters | 10 | attire/adornment | 15 | style |

> Precedence baked into the instruction text: **chevron ▸ canon ▸ resonance ▸ invent.**
> Specified stays; unspecified gets filled. The subject's body/face is described by the
> *render* system separately — Qwen never re-describes what she looks like.

---

## Part C — The design: a `copia.qwen_brief` composer module

**Decision (Rob): a MODULE, not a `Moment` method** — because it'll grow backend tie-ins
and source-specific logic; keep it out of the data object. Parallel to `prompt_compose`.
**Its output is the entire script we hand Qwen** — standardized in *shape*, light on
*content*.

```mermaid
flowchart LR
    SRC["any source<br/>(conv / wander / dream / ui / share)"] --> QB["copia.qwen_brief.compose(moment, ctx)"]
    M["Moment<br/>(resolved scene_graph)"] --> QB
    CTX["context:<br/>conversation · resonance · ref_image · delta"] --> QB
    QB --> BRIEF["QwenBrief — the script"]
    BRIEF --> W["Iris.watch / see → Qwen"]
```

### The brief's structure (describable, not prescriptive)
The brief is a fixed set of **sections** (their presence + order is the standard); each
source fills them however fits. A section a source has nothing for is simply omitted — that
omission is one explicit decision, not N implicit ones.

```
QwenBrief
  · system        — the art-director role + the 15-element contract (fixed)
  · subject       — who this Moment is about (from depicts; never re-describes the body)
  · scene_known   — the elements ALREADY specified (chevron ▸ canon resolved from the graph)
  · context       — the source's narrative input:
                      conv  → recent turns
                      dream → the stitched narrative
                      wander→ the seed/theme
                      ui    → the explicit steer
  · resonance     — resonant prior elements to lean toward where silent (optional)
  · reference     — ref_image (last render) + delta ("what changed")   ← see Part D
  · instruction   — fill-the-unspecified + output format (SCENE:/TAGS:)
```

The key property: **every source maps onto the SAME sections.** A dream fills `context`
with narrative; a conversational turn fills it with transcript; a ui-request fills
`scene_known` heavily and `context` lightly. The *describable structure* is constant; the
*content* is the source's business. If a Moment shouldn't go to Qwen at all, `compose()`
returns `None` — one explicit gate.

### Why a module, not a method (Rob's reasoning)
Backend tie-ins. The brief may differ by render profile (a 9B vs 4B may want different
verbosity; a batch render may compose once for N tiles). That logic doesn't belong on the
data object — it belongs in a composer that knows the active profile, same way
`prompt_compose` + the render-profile resolver cooperate.

---

## Part D — Fold in: last-image + delta (VL-i2i)

**Rob's idea, folded into the brief as first-class `reference`:** instead of (or alongside)
forge-level i2i, pass Qwen **the last render + a description of what changed**, so it
composes the new scene *as a delta from what's actually there* rather than re-inventing.

- **Forge-i2i** (today, when enabled): previous render → forge as a pixel reference. Good
  for *pixel/texture* continuity; locks pose hard.
- **VL-i2i** (this idea): previous render → **Qwen** + "what changed" → Qwen writes "same
  scene, but now she's standing." Good for *semantic* continuity — pose/composition persist
  because the model literally sees the prior frame, and the change is described, not guessed.

This also **converges `watch` and `see_resident`**: `watch` is text-only today (a dummy 1×1
image); giving it the real last frame makes it a single VL call that *sees the prior frame
AND reads the conversation delta.* The brief carries it as:

```
reference:
  ref_image:  <path to last render / keeper anchor>     (optional)
  delta:      "what changed since that frame"           (optional)
```

When present, the COMPOSE call uses the real image instead of the dummy; when absent,
behavior is exactly today's. Backward-compatible, opt-in per Moment/profile.

---

## Summary
- **Today:** three Qwen touch-points, each with ad-hoc input; the Moment's graph reaches the
  VL only indirectly. No single "Moment → Qwen" door.
- **Design:** `copia.qwen_brief` module → a `QwenBrief` whose **section structure is fixed
  and describable**, populated per-source, light on content. The 15-element taxonomy is the
  spine. Returns `None` to mean "this Moment doesn't go to Qwen."
- **Folded in:** a `reference` section (last image + delta) for semantic VL-i2i, which also
  unifies the text-only `watch` with the image-taking `see`.

→ Tasks filed for the composer module + the VL-i2i reference. Not yet built; this chapter is
the design of record.
