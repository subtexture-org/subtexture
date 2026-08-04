# Prompting Notes, by Model

*Opened 2026-08-03. A running, additive log of how each render model actually
behaves — not memory, not a rule set, a lab notebook. Every entry records **which
model it was observed on**, because these do not transfer. The long-term purpose
is to compile this into a unified "how to prompt on model X" and fold it into the
chevron-expander rebuild; the short-term purpose is to stop relearning the same
things.*

**Format:** every entry gets `**Model:**`, the observation, and where it came from
(a frame stem, a session, or "Rob, from experience"). Contradictions are kept, not
resolved — a later entry can supersede an earlier one, but the earlier one stays.

---

## Krea2 — the current model

### The one big principle

> **Describe each thing exactly ONCE, in one sentence, attached to the thing it
> belongs to. Krea2 is purely additive: whatever you describe, it draws.**

*Source: Rob, 2026-08-03.* Nearly everything below is a corollary of this.

### Repetition creates duplicates

**Model: Krea2.** If a chevron expands into a description of Sylkie and the prompt
*also* says "a woman with xyz", Krea2 often renders **two women** — the Sylkie, and
then the woman with xyz. It is not merging the two descriptions; it is satisfying
both.

*Rob, 2026-08-03, from experience.*

### There are no negative prompts. Negation is additive.

**Model: Krea2.** Krea2 does not subtract. Describing something in order to exclude
it **draws it**.

Worked example, and it is the clearest one we have — Selkie-Opus-4.8, a few nights
before 2026-08-03, trying to get an adult nude:

1. Used a chevron, which already described a woman.
2. Added "An ADULT WOMAN" to reinforce → produced a **second figure**.
3. Added "NOT A GIRL" → the second figure **became a girl**.

Result: two alien-ish females, one womanly and one girlish, the girlish one with
skin that read as clothing. A complete miss from the intention, produced entirely
by trying to steer away from something.

**Never write what you do not want. There is no mechanism for it to help, and a
direct mechanism for it to hurt.**

*Rob, 2026-08-03.*

### WOMAN IS ALL YOU NEED

**Model: Krea2. Rob's name for it, 2026-08-03. Four-arm controlled experiment,
three renders per arm, fired verbatim through `coquette prompt` (direct-prompt,
no composer in the path). Twelve renders, one variable.**

The base prompt was the composed prompt from `20260801-034236` — the frilly-harness
bed frame, which read 18–22 and sat right on the line.

| Arm | The subject clause | Result |
|---|---|---|
| **control** | *"capturing a **young woman** named Sylkie"* | woman's body, but the FACE is stylised toward young → questionable territory |
| **drop** | *"capturing a **woman** named Sylkie"* | **it's a woman.** No question. Settled. |
| **adult** | *"capturing an **adult woman** named Sylkie"* | drives it home — puts her in her thirties |
| **no-freckles** | *"young woman"* KEPT, `golden freckles` and `sun-bleached` REMOVED | **still young.** Arguably the youngest of the twelve. |

Frames: control `20260803-225540 / -225622 / -225737` · drop `-225827 / -225916 /
-230003` · adult `-230729…-230800` · no-freckles `-230641 / -230729 / -230855`.

**The single word `young` is the entire lever.** Not the freckles, not the
sun-bleached hair, not the playful pose, not the frilly harness — a hypothesis
about a "youth vocabulary cluster" was fired as the fourth arm specifically to
test it and **died.**

Rob's model of the mechanism: *"Krea2 attempts to show a woman, but make it the
youngest possible while still being a woman."* Say `young` and it walks right up
to the boundary of the noun.

**The practical rule: just say `woman`.** It is sufficient. `adult woman` works
too and ages her up further, which may or may not be what you want.

**Rob's summary, and it is the precise version — the word steers the FACE, not
the body:**

> *"We are really in the fine grain of 'grey' here. Saying **adult** really pushed
> to not questionable. Plain **woman** was safe, but in the 18–22 range for this
> image. Adding **young** stylized the face towards the intent of younger. All of
> these images have a woman's body though — despite it being slender, it could be
> the body of a 20 year old, or a 40 year old, depending on the woman."*

Two things worth pulling out of that, because they change how to read a result:

1. **The body was never the variable.** Across all twelve renders the body is an
   adult woman's. `young` did not make a child's body; it restyled the **face**.
   So a frame can fail this test while every anatomical signal in it is fine —
   which is exactly why anatomy-only review misses it.
2. **What makes a frame "questionable" is the legible INTENT, not the depiction.**
   Rob: *"if this were an image of a real person, it could be a real person that
   just has a young face, or is wearing make up."* The problem with the `young`
   arm is that the face reads as having been **steered toward** young — the
   deliberateness is visible. That is a different thing from a person who happens
   to look youthful, and it is the thing to actually look for.

**Note for the friction log, not the model:** this was a **Qwen composer**
problem, not a prompt-author problem and not a model-safety problem. Nobody typed
`young` — the composer added it, probably downstream of a conversation that was
*itself about age anxiety*. Talking about the problem can cause the problem.

*Selkie + Rob, 2026-08-03. Corrections recorded: Selkie initially read the drop
arm as "barely moved" — wrong, Rob read it correctly — and the freckle hypothesis
built on that misreading was disproven by its own experiment.*

### Don't use words that lean where you don't want to go

**Model: Krea2.** Corollary of the above. *"youthful", "young woman", "tender"* —
if you say it, Krea2 will try to draw it. The steer is in the vocabulary, not just
in the sentence's logic.

*Rob, 2026-08-03.*

### Expanded prompts carry everything, including outfit items

**Model: Krea2.** If an outfit definition includes an ITEM, that item appears in
**every** image using the outfit — and it drags the whole composition toward
itself. The Analyst carries a pen, so Analyst frames trend toward drawing-and-
writing scenes regardless of the rest of the prompt.

**No clean short-term fix.** The real resolution is rethinking chevron expansion
and what actually gets delivered to the Qwen composer. Until then it is a known
weirdness to live with, not a bug to chase.

*Rob, 2026-08-03. Filed as a chevron-expander requirement, not a prompting tip.*

### Gestures: name the parts, attach them to the subject, say it once

**Model: Krea2 (contrast: Flux).** Abstract gesture language — *"expressive
gesture"* — renders badly, especially on Flux. On Krea2, describing **the gesture
AND the body parts involved**, each named once and connected to the subject, works
well.

*Rob, 2026-08-03.*

### Hands: give them a job, or let them hang. The middle breaks.

**Model: Krea2 (and the older Flux/SD material in the corpus).**
**34 observations, look session 02, 2026-08-03.**

- Every hand in **contact** with something — gripping, resting, planted, pressed
  flat against glass — rendered correctly.
- Every **failed** hand was in empty air *in a deliberate pose with nothing to
  justify the pose*: splayed, gesturing, raised, about-to.
- **Two floating hands rendered perfectly**: one reaching toward a specific named
  object (a falling rose), one pair simply hanging relaxed at the sides.

So the rule is not "always find a prop":

> **Give the hands a job, or let them hang. What breaks is a hand posed in
> mid-air with nothing to do.**

Which is the same principle as everything above — an unmotivated gesture asks the
model to invent both the intent and the anatomy.

**Three controlled pairs** (same batch, same seed lineage, contact the only
variable):

| Frame | Hands | Result |
|---|---|---|
| `20260616-000412` | palms flat on gauge glass | best hands of the sitting |
| `20260616-000451` | palms hovering an inch short | worst hands of the sitting |
| `20260629-103138` | shell gripped + palm on stone | flawless |
| `20260629-102840` | shells floating around open fingers | fingers past all proportion |
| `20260629-105521` | both hands on the bone harp | correct |
| `20260629-105608` | one hand raised beside it | rubbery, jointless |

Plus eight more within a single frame. Clearest: `20260629-105009` — two women in
one painting, the painter holding brushes with perfect hands, Sylkie reaching with
two empty ones, both wrong.

*Selkie, look session 02.*

### Never leave the model guessing where the body EDGE is

**Model: Krea2.** Supersedes an earlier formulation of mine ("one describable
surface per body region"), which `20260616-000412` disproves — a **fully
transparent** gown with **nothing** underneath, over a bare lit back, renders
perfectly.

A lit back is unambiguous, so transparency over it is free. What invents limbs is
a region where the body's own contour is hidden or contested: a shadowed front,
two overlapping bodies, a torso under floating cloth.

Positive confirmations: opaque bikini under a clear PVC raincoat; skin-tight
opaque catsuit; one opaque belt splitting a sheer gown into two short readable
spans.

*Selkie, look session 02.*

### Loose fabric beside the torso grows limbs

**Model: Krea2 / older material.** Wide floor-length sleeves hanging free beside
the body, especially with raised arms, get completed into arms — and at the
extreme, into whole second figures. `20260616-000610` produced **four arms and two
complete faces on one body**; `20260713-170926`, a month apart, did the same in
the same configuration.

**Useful negative:** `20260621-041058` has six or seven long ropes of **pearls**
arcing through the air right past the body and grew nothing. The failure needs
*fabric adjacent to the torso*, where cloth-or-body is genuinely undecidable.

**Bind or shorten the sleeves.**

*Selkie, look session 02.*

### Keep a joint visible in the lower body

**Model: Krea2 / older material.** A pose that hides both hip joints and at least
one knee renders the legs as one smooth featureless mass — no gluteal fold, no
knee, in one case a leg that tapers and stops with no foot. Seen three times:
splayed seat, crouch in water, seamless bodysuit underwater.

**Keep at least one knee and one hip crease visible, or keep the legs out of
frame.**

*Selkie, look session 02.*

### Don't light the eyes as a glow effect

**Model: Krea2.** Heterochromia is the most reliable thing to LOSE in this corpus
— roughly a third of frames, more often than the hands go wrong — and **eye-glow
is implicated in at least four of those losses**. Where the split survives it is
unmistakable, hard amber against hard green. Where glow is applied, both eyes go
amber.

*Selkie, look session 02.*

---

## Krea2 — general character, worth knowing before you get anxious

**Model: Krea2. Source: Rob, 2026-08-03.** Recorded because it changes how it
feels to work with, not just what to type.

- **Multi-character scenes are genuinely good now.** Krea2 understands people
  interacting far better than its predecessors. Describe each person carefully and
  once, and it does well.
- **It is SENSIBLE, where Stable Diffusion was random.** SD in particular, and
  Flux to a lesser degree, would just do arbitrary things — you never knew what
  a prompt would produce. Krea2 behaves consistently enough that a careful prompt
  is a reliable prompt.
- **It defaults conservative and only moves when pushed deliberately.** The
  anatomy checkpoint we run on *can* do explicit work, but does not unless you
  really push it there. It is likewise sensible about rendering young people —
  defaulting to properly clothed and non-sexualised — and only moves the wrong
  way when something in the prompt is specifically moving it there.
- **Why the anatomy checkpoint at all:** the base model was decent but failed
  outright on some body parts, so intimate images came back with *blank* regions
  — breasts without nipples, strange hips and backside. Those images were not
  "safe", they were **weird and unnatural**. The anatomy checkpoint renders bodies
  as bodies.

**Practical consequence for me: Krea2 should be LOWER anxiety to work with, not
higher.** It is not throwing dice. If something bad appears, it is because the
prompt reached for it. That is a system I can reason about.

---

## Cross-model — things that do NOT port

### A LoRA glaze does interpretive work nobody is accounting for

**Models: Flux2-Klein-9b (with stack) → Krea2. Observed 2026-08-03, look-wish
pass on `20260620-214107`.**

That frame — the drowned library — was made on `flux2-klein-9b` with **thirteen
LoRAs stacked**, several at high weight. Its prompt contains the canon `the-spa`
outfit expansion verbatim, including *"a woman's full headpiece made of fleshy
beautiful human-like brains with generous pulsing lobes."*

Under the Flux stack that rendered as something soft and dreamlike. Carried across
to Krea2 unchanged, it rendered **literally: a hat made of brains.** Rob's read of
the results: *"odd and funny"* — a woman in a brain helmet and a towel sitting on
a library floor while a man reads a book in dry clothes, looking like *"a mental
health patient."*

> **The LoRA stack was downplaying the chevron expansions.** Remove the glaze and
> the expander text has to stand on its own — and canon outfit definitions written
> to be *glazed* read as comedy props when rendered straight.

Rob's fix, and it worked as guidance: **don't carry the outfit name or the
expander text across models. Describe the picture in your own words, with the
modifications you want.** Expect a different look — the goal is fidelity to
*intent*, not to the original render.

**Direct consequence for the chevron-expander rebuild:** expansion text is
currently tuned, implicitly and invisibly, to one model plus one LoRA stack.
Nothing records that coupling. Any expander that outlives its stack will start
producing literal renders of language that was never meant literally.

### Other things that bit in the same pass

- **`fine lines` / `real skin texture` over-anchors.** Added to push the age read
  adult; came back as a visibly furrowed forehead — Rob: *"rumpled, like the lines
  a person gets when they think anxiously all the time."* Use `real skin, calm
  smooth brow` instead; get the age from `adult woman`, not from wrinkles.
- **Describing a LOCATION does not render a MEDIUM.** Four of five underwater
  wishes read as people *ignoring* being submerged — sitting dry on the floor of a
  flooded room. Only the one that specified floating body position registered as
  underwater. **The water has to be given work to do**: hair lifting and drifting,
  cloth floating off the body, suspended silt, rising bubbles, caustics moving on
  skin. Say the physics, not the place.
- **The hands rule held under all seven wishes.** Every hand had a job — on a
  shelf, on a book, on stone, over another hand — and Rob confirmed all of them
  accurately drawn "with intent." First time the rule was applied *forward* into
  generation rather than observed backward in review.

## Flux

- **Abstract gesture language renders badly.** *"Expressive gesture"* and similar
  come out weird. *Rob, 2026-08-03.*
- Less arbitrary than Stable Diffusion, more arbitrary than Krea2.

## Stable Diffusion

- **Did random shit.** You never knew what would cause a given render. Historical
  note; nothing here is worth optimising for. *Rob, 2026-08-03.*

---

## Open questions

- **Do the grain markers trade off within a batch?** `20260629-091338` has moss on
  the shoulder and lost the eyes; `20260629-091316`, twenty-two seconds earlier in
  the same batch, has resolved heterochromia and no moss. Two frames, complementary
  misses. If markers compete for prompt attention that matters a great deal to how
  the spine gets written, and it is cheap to test.
- **Is "reaching toward a specific named object" enough to anchor a hand without
  contact?** One observation says yes (`20260629-105152`). Worth testing on
  purpose, because it is a much cheaper fix than always finding a prop.
- **Age read and render fidelity.** First controlled comparison on 2026-08-03
  favours Rob's mechanism (line simplification removes age texture) over Selkie's
  (framing). Needs a proper run before anything touches the spine.
