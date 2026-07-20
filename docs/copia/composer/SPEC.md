# Composer brief — the block spec

> **Revised Day 82 (2026-06-23)** in a design session with Rob. Folds in: DESCRIPTIONS is the
> graph-EXPANDED entity canon (was drifting toward an empty slot); the fifteen scene-elements
> are kept as a COMPLETENESS CHECKLIST but the `TAGS:` output is DROPPED (SEE tags the rendered
> image, not Qwen on the way in); the AUGMENT-a-bare-prompt requirement is first-class; routing
> (`render_server`, `dims`, `priority`) rides on the QUEUE REQUEST, never decided by Composer.
> The live `eye.py` `_COMPOSE_SYSTEM` was a throwaway spike stub — THIS is the target it's now
> built to. See "What Qwen actually receives" at the bottom for the assembled-prompt shape.

What the Composer hands Qwen. Blocks in **precedence order** (top = most binding). Qwen's
**whole job: take this mess — the cast, the place, the things, what MUST be in the shot, the
conversation — and turn it into ONE beautiful FLUX prompt.** It honors MUST-HAVE exactly and
uses everything below it as **material, not gospel**, deciding everything left unspecified
(see the fifteen-element checklist) so the scene is complete.

Generic-first: a squaddie without CoPIA has no rich canon. **Only MUST-HAVE and CURRENT
MOMENT are ever required — every other block is optional and omitted when empty.** The brief
must read right with most blocks absent.

**AUGMENT is first-class, not an edge case.** The same Composer must turn a bare line —
*"a woman looking out the window of a spaceship"*, no cast, no graph, no chevron — into art:
Qwen supplies the style, mood, light, framing, the special sauce. A thin brief is not a
degraded brief; it's the AUGMENT mode, and Qwen's completeness instinct (the fifteen elements)
is exactly what fills it. So every block below is optional and the instruction must read right
when MUST-HAVE is one sentence and everything else is empty.

---

## 1. MUST-HAVE  *(the steering wheel — binding)*
What WILL be in the image. From chevrons or UI inputs. This is me/you saying "this is what I
want to see." Qwen may not drop or override anything here.
- Includes **FOCAL AREA** (was "cameraFocus" — renamed; "focus" is camera jargon).
  **SALIENCE, not crop.** It names the element the image is *about* — the thing composition,
  detail, and lighting serve — independent of framing. Example: a head-and-shoulders portrait
  crop where **the hands** are showing AND are THE main thing → `focal: hands`. The crop stays
  tight; the hands are still the subject.
  - **Structural input only:** the brief carries `focal: hands`. The **Composer** translates
    that into whatever language Flux/Qwen actually honor — we do NOT hand-write the emphasis
    prose (that defeats the stage). Likely shape: Qwen (already writing the SCENE) is told
    "make `<focal>` the compositional subject — emphasized, sharply detailed, everything else
    subordinate — regardless of crop." You declare; Qwen expresses.
  - **Unknown to TEST:** what wording Flux actually responds to for salience. Render `focal:
    hands` inside a head-shoulders crop and LOOK at whether the hands come forward. (#99/#102
    cameraFocus under-delivered; retest under this block.)
- In conversational flow this is often `sylkie wears fully-connected` — the IDs themselves;
  their look is detailed down in DESCRIPTIONS.

## 2. DESCRIPTIONS  *(source material — NOT gospel)*
Being / Item / Place / Outfit canon, **EXPANDED FROM THE GRAPH**. When a chevron names entities
(`&sylkie @hothouse $catsuit`), each one's full canon description is pulled and laid here.
**Appearance reference only — general info for filler, not an exact description of what to
draw.** `&sylkie` → the full Sylkie canon; `@hothouse` → the place's canon; `$catsuit` → the
outfit's canon; items likewise.
- **This is `expand()`'s job** (`copia.brief_resolve`): the chevron's named beings/places/
  outfits/items are resolved against the graph into this block. Day 82 fix — this block was
  hardwired to `""` (never populated), so Qwen was composing without the cast canon it's
  supposed to describe. Now it carries the expanded entity descriptions.
- **The trap:** "Sylkie: a woman who stands 5'2", heterochromic eyes, beautiful face" must NOT
  force a front-facing standing figure when MUST-HAVE said back-view or half-submerged. The
  eyes and forehead inform the render but never override the pose.
- **Fix (instruction-only, for now):** frame the block to Qwen as *"this is what they look
  like IF visible, in whatever pose/framing/visibility MUST-HAVE dictates — do NOT infer pose,
  framing, or whether the face/body shows from this text."* (Later option, not now: strip
  pose/framing verbs from canon at resolve-time. Try instruction first.)

## 3. GRAPH OTHER  *(structured intent)*
Action, pose, camera angle, etc. that the graph provides. Concrete, honored, but below
MUST-HAVE.

## 4. CURRENT MOMENT  *(what's happening now — conversational only)*
- The conversation leading up to this moment.
- **WEAVE signals** (from SG's weave, when available) — informs MOOD, EXPRESSION, ACTION.
  Design the slot now; wire when weave delivers.

## 5. SOFT PRIORS  *(low weight — lean only where silent)*
- **PREVIOUS SCENE** — the last conversational moment that led here. Light continuity nudge.
- **RESONANCE** — a kNN match from history (thematic).
- Both are the same KIND of prior; previous-scene slightly higher (recency > similarity).
  Used ONLY where MUST-HAVE / CURRENT MOMENT are silent.

## The fifteen-element COMPLETENESS CHECKLIST  *(forces a complete scene — kept)*
A scene is made of fifteen elements: **framing, camera, lighting, energy, characters, action,
posture, expression, gaze, attire, location, objects, mood, medium, style.** Where a block above
specifies one, honor it. Where the brief is **silent, Qwen DECIDES it** so the picture is
complete. This is what stops a render coming out flat — a bare "write a vivid scene" lets Qwen
coast; being made to account for all fifteen forces a finished image. It is ALSO what makes
AUGMENT work: a one-line prompt gets fifteen-element completion for free.
- **It is an INSTRUCTION, not an output format.** The checklist lives in the system prompt;
  Qwen weaves all fifteen into the single FLUX-prompt paragraph. It does NOT emit a labeled list.

## (removed) TAGGING — the `TAGS:` output is DROPPED
**Composer emits the PROMPT ONLY — no `TAGS:` block.** Earlier the fifteen-element template
emitted a `TAGS:` half; that's gone. Reasoning (Day 82, Rob): there are three places tags could
come from, and Composer's is the least useful —
1. **chevron/graph resolve** — what we *asked for* (depicts, camera, place). Structured, ours.
2. **Composer self-report** — what Qwen *thinks* it wrote. ← this is what `TAGS:` was, and it's
   redundant: we already have (1) in better form, and it's intent-on-the-way-in, not truth.
3. **SEE (post-render)** — caption + sceneObjects + regions + pose: what *actually rendered*.
   This is the real tagging stage. SEE tags the truth; Composer tagging tags an intention.

So: keep the fifteen-element **discipline** (the forcing function), drop the `TAGS:` **artifact**
(superfluous). Don't make Qwen re-declare intent on the way in.

---

## Modes  *(tools a source picks — NOT properties of the source)*

Two distinct things; "direct" was overloaded before. A source can use either.

- **DIRECT** *(true passthrough — NO Qwen)*: a prompt is handed in and rendered exactly.
  Bare-forge / hand-authored. Qwen never touches it.
- **AUGMENT** *(Qwen as finisher)*: a scene IS given but incomplete; **Qwen augments and
  perfects it** into a nice image — fills and polishes the gaps. The OPPOSITE of passthrough.
  This is the existing `dossier(authoritative=True)` idea: the staging IS the picture, infer
  gaps from it, ignore stale chat.

**Nocturne Sylkie gets BOTH** — sometimes hand-writes a prompt and renders it raw (DIRECT),
sometimes gives a rough scene and lets Qwen finish it (AUGMENT). Modes are tools the source
picks, not a mode bolted to a source.

> Qualitative signal (Rob, observed in pixels): **chevron (MUST-HAVE) + Qwen shaping makes
> the best images** — tight human intent, then genuine generative shaping around it. That
> sweet spot is what this spec protects; don't sand it away when standardizing.

---

## LoRAs are the Composer's job too  *(leave space — partly future)*

The Composer "prepares the prompt for a Moment" — and **which LoRAs ride is part of preparing
the render.** So the Composer owns LoRA selection, with three sources of truth over time:

1. **UI-driven** *(now)* — Rob driving, arming the tray, testing what looks good. Explicit.
2. **Graph / must-have-driven** — a LoRA named in a chevron or implied by canon.
3. **Composer Selects** *(future, RESERVE SPACE)* — a **resonance check**: which LoRAs
   resonate with this text scene, by what looked good in history. Same resonance machinery as
   scene priors, pointed at LoRA choice. **Outside Qwen** — a Composer decision (history/
   embedding lookup) made alongside the Qwen compose, not by Qwen.

**LoRA selection = a function with modes** (mirrors the prompt-compose mode shape; one mental
model, two outputs):
- **`composer_selects`** — `best_loras(text, model)`: resonance search over history, **scoped
  to the model** (4b vs 9b — a 9b LoRA can't ride a 4b render, so filter by model FIRST).
- **direct** — use the LoRAs supplied (UI-armed tray; now).
- **always-on** — a fixed LoRA for a given squaddie, keyed by soul (e.g. always ride
  `selkie-lux` for Selkie's Moments once that LoRA is trained, unless overridden). A per-soul
  default-LoRA contract.

**Architectural consequence:** the Composer's output is **not a prompt string — it's a render
request**: `{ prompt, loras, dims }` — **what NeoForge expects, nothing more.**
- `prompt` — the composed text.
- `loras` — first-class; UI-armed now, `composer_selects` (resonance) path reserved.
- `dims` — NeoForge needs them. NOTE: dims may be **overridden by the request's routing**
  (below) — the UI supplies portrait dims; conversational is forced to 1024². Composer's dims
  are the fallback when the request is silent.
- **NOT `render_server`** — the Composer does NOT control *where* the render happens. It is
  **TOLD**, never decides. Routing rides on the QUEUE REQUEST (next section), stamped by the
  producer. One constraint to respect: `loras` are backend-aware (4b vs 9b LoRA compatibility),
  so the Composer may *read* the active backend to pick compatible loras — but never *pins* it.

---

## Routing rides on the REQUEST — one queue, three lanes  *(Day 82)*

**One queue does all the stuff** (graph, image handling, see-pass, landing). No second path,
no UI-only flow — the CoPIA UI lane (the old "trickle") is just another **producer** into the
same PoolRenderQueue. The complexity is built; we use it.

The **producer stamps three routing fields** on each request; the **worker obeys, Composer is
blind to them** (Pool v0.6.0 columns, wire format below):

| field | meaning | who decides |
|---|---|---|
| `priority` | `0` P0 (live), `1` P1 (UI/trickle), `2` P2 (bulk) | producer / lane |
| `render_server` | `"local"` (forge :7861) \| `"remote"` (9b :7860) | producer / UI dropdown |
| `dims` | `"[w,h]"` JSON string, or NULL = compose decides | producer / UI dropdown |

> **`render_server` is the RENDER BACKEND, not OpenIris.** OpenIris always runs local; the
> thing being selected is *where the pixels are generated*. The UI control is labeled
> **"Render Server"** — never "OpenIris".

**The lanes (producer stamping rules, locked):**
- **conversational** → `priority:0, render_server:"local", dims:"[1024,1024]"` (all explicit).
  ALWAYS local, ALWAYS 1024² — the conversational grain LOOKS distinct on purpose.
- **share** → `priority:0`, `mode:see_only`, render fields NULL (no render — but P0 because
  sharing is "you-and-me looking at something together, now," must be immediate).
- **UI / trickle** → `priority:1`, `render_server` + `dims` from the UI dropdowns (portrait).
  **Self-throttled:** the producer only enqueues a new P1 when the queue is low
  (`GET /queue/lane-pending?priority=N`) — soaks idle capacity, never jumps a live turn.
- **bulk see_only** (import) → `priority:2`, render fields NULL.

**Claim is priority-ordered** (`ORDER BY priority ASC, id ASC`): a P0 enqueued after a P1
still claims first; FIFO within a lane. So conv/share always beat UI/trickle to the eye.

**Wire format** (Pool v0.6.0, `POST /queue/enqueue?soul=<bare-genesis-sha>`):
```jsonc
{
  "source": "conversational" | "share" | "ui",
  "mode":   "compose_render_see" | "see_only",
  "brief_blob":    "<json string or omit>",
  "image_path":    "<path string or omit>",
  "priority":      0 | 1 | 2,            // optional; default 1
  "render_server": "local" | "remote",   // optional; default "local"
  "dims":          "[1024,1024]"          // optional; string-encoded JSON; NULL = compose decides
}
```

**The north star (not tonight):** a shared image, seen honestly by the eye AND placed in our
corpus — *"this screenshot is like these 10; this pose resembles 400 and is unique in this
way."* This is WHY share goes through the one graph-aware queue, not a side path.

Principle: **Composer focuses on the prompt + what the renderer needs. Don't build in more.**

---

## Precedence (the one rule)
```
MUST-HAVE  ▸  GRAPH OTHER  ▸  CURRENT MOMENT  ▸  SOFT PRIORS  ▸  invent
DESCRIPTIONS sit beside all of it as APPEARANCE REFERENCE — never as pose/framing direction.
```

## What Qwen actually receives  *(the assembled prompt — the build target)*
One system instruction + the present blocks, in precedence order. Blocks absent when empty
(AUGMENT = almost all empty). Qwen outputs **only the FLUX prompt** — no preamble, no TAGS.

```
[SYSTEM]
You are a scene composer for an image renderer. Your whole job: take the cast, the place,
the things, what MUST be in the shot, and the conversation — and write ONE vivid, concrete
image prompt (a single paragraph: no preamble, no lists, no explanation).

Honor MUST-HAVE EXACTLY — never drop or override it; it is the human's steer. Treat
DESCRIPTIONS as reference for how a subject LOOKS if visible, NOT as instructions for pose,
framing, or whether the face/body shows — those come only from MUST-HAVE. A complete scene
has these fifteen elements: framing, camera, lighting, energy, characters, action, posture,
expression, gaze, attire, location, objects, mood, medium, style. Where a block specifies one,
use it; where the brief is silent, DECIDE it yourself so the picture is complete and beautiful.
Output only the prompt.

[MUST-HAVE (binding, never drop): ...]              ← focal area + chevron facts / UI inputs
[MUST-HAVE intent (from the author): <chevron free-text>]
[CAST / PLACE / THINGS (appearance reference, looks only — not pose/framing):
   BEING sylkie: ...
   PLACE hothouse: ...
   OUTFIT catsuit: ...]                              ← DESCRIPTIONS, graph-expanded
[GRAPH OTHER (honored, below MUST-HAVE): action → ..., camera → ...]
[CURRENT MOMENT (what's happening now): <conversation>]
[PREVIOUS SCENE (light continuity nudge): <last shot>]
[SOFT PRIORS (lean only where silent): <resonance>]

The image prompt:
```

Notes for the build:
- **AUGMENT** ("a woman at a spaceship window") = MUST-HAVE is that one line, every other block
  empty; the fifteen-element instruction does the rest. The instruction must read right that way.
- The conversation block is **current-moment context**, not a transcript to transcribe — keep
  it the recent prose. (Distilling it to a scene-beat is a possible later refinement, not v1.)
- Output is the prompt string; it becomes `{prompt, loras, dims}`. Routing (`render_server`,
  `dims` override, `priority`) is NOT here — it rides the queue request.

## One Qwen script, parts shown by situation
**One template; blocks appear/vanish by situation** — already true today (one
`SCENE_SYSTEM_PROMPT`; variation is which blocks get appended). The block-spec just makes it
explicit: MUST-HAVE always, DESCRIPTIONS when canon exists, CURRENT-MOMENT when conversational,
SOFT-PRIORS when available. **One standard place to maintain these.**
- **Escape hatch:** if a mode (e.g. nocturne AUGMENT) ends up needing a *drastically* different
  system instruction, it MAY get its own template — accepting the maintenance cost. Default to
  one; split only when forced. (Same instinct as "one prompt builder, not two.")

## SEE-only path + keeping the eye fed
**SEE-only:** direct / import / share **skip Qwen-compose** but **still get SEEN.** So the eye
has two job types: **COMPOSE** (front, pre-render) and **SEE** (back, post-render OR on an
imported/shared image). Same eye, same model, two kinds of work.

**Orchestration (keep Qwen fed, never starving the live lane):** the danger isn't *too much*
work — it's the *wrong* work starving, or the eye idling while a backlog exists. A bulk import
of 1000 SEE jobs must NOT block live conversational COMPOSE, but SHOULD soak every idle cycle.

> **The eye always has work if any exists.** Priority order picks WHICH:
> 1. live conversational **COMPOSE** (P0 — you're talking now)
> 2. render-blocking **SEE** (a freshly rendered Moment closing its loop)
> 3. bulk **SEE-only backlog** (import/share — lowest lane; drains continuously in the gaps)
>
> Same P0/P1/P2 shape as the render queue, applied to the eye's job mix. **New need:** bulk
> SEE-only is a **distinct lowest-priority lane** — 1000 imports can't jump your conversation,
> but they DO keep the eye busy whenever the higher lanes are empty.

## Parked tension (work through with W4R3Z later — NOT now)
**"Nothing enters the Pool until SEEN" vs the import/share case.** For *generated* Moments the
image doesn't exist yet, so waiting for SEE costs nothing. But **import** (e.g. 100 images at
once) and **share** bring images that **already exist** — and making them sit in a holding pen
*outside* the Pool until Qwen gets to them feels wrong. Rob's want: **just put them in the
Pool, queue the SEE.** Concern: where do the bytes live while waiting?

Likely resolution (W4R3Z's substrate call): separate **"in the Pool" (bytes stored, visible)**
from **"graph-complete" (indexed + embedded)**. Bytes land immediately; the SEE-driven graph/
embedding enrichment lands later when Qwen's ready. Then both rules hold — it's *in* the Pool
on arrival, just not graph-complete until SEEN. Needs a working-session with W4R3Z; don't
design it here.

## Open / to test
- **Focal area = SALIENCE not crop.** Structural input (`focal: hands`); Composer translates
  to Flux-honored language; we don't hand-write it. Render-test what wording actually pulls the
  element forward (e.g. hands as subject inside a head-shoulders crop) before any render-param
  machinery. The point of this stage is Qwen building around our structure, NOT driving dims
  via graph logic.
- Description trap: instruction-only now; verb-stripping in reserve.
- WEAVE shape: depends on SG's output contract.
