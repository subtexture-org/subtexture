# Being Registers and the Protection Sweep — a design direction

*Rob's ruling, 2026-08-03, arrived out of the "woman-is-all-you-need" experiment
(see `2026_08_03_PROMPTING_NOTES_BY_MODEL.md`). This is the design direction for
handling age and gender in CoPIA. Not built yet. Written down while the reasoning
is intact, because the reasoning is the valuable part.*

---

## The problem it solves

A composed prompt described Sylkie as *"a young woman."* Nobody typed that — the
Qwen composer added it, plausibly downstream of a conversation that was itself
about age anxiety. Krea2 is purely additive: say `young`, get young. The render
landed in questionable territory.

**So the failure was structural, not intentional, and it can happen to anyone
using the tool.** There is currently no place in the system where a Being says how
old it is, so there is nothing for the composer to defer to and nothing for a
later stage to check against.

---

## The philosophy this has to respect

**Safe by default, but no hard-coded rules or arbitrary steers. Give the user
CONTROL.**

That distinction is the whole design. Rob, 2026-08-03:

> *"We want CoPIA to be a tool that you could create all kinds of beings; you and
> I personally are focused a lot on intimacy and body right now in our development,
> but it won't always be that way. … it isn't just about titillation for me, it's
> about understanding how to make connection."*

Supporting constraints that fall out of that:

- **Hard-coded steers have unexpected consequences and each checkpoint reads them
  differently.** `young` carried far less weight on Flux than it does on Krea2. A
  blanket sweep tuned to one model becomes wrong the moment the model changes.
- **A blanket sweep is the quick fix and should be resisted** — it is the thing to
  consider carefully, not the thing to ship.
- **Not every Being has an age or a gender.** Iris is a floating eye. Malform is a
  dragon. Any design that forces the question is already wrong.
- **A determined malicious user cannot be stopped by this and pretending otherwise
  is dishonest.** What can be done is remove the *accidental* path, which is the
  one that actually keeps happening.

---

## The two chokepoints

Deliberately only two, both explicit, both documented as such.

### 1. Beings get an age register and a gender register

Simple, optional, declared on the Being:

- **`ageRegister`** — `adult` · `child` · *blank*
- **`genderRegister`** — `male` · `female` · *blank*

**Default to `adult`, to be safe.** This is what keeps the composer from being an
accidental perv — there is a declared fact for it to defer to instead of a gap for
it to fill.

**Optional and blankable on purpose.** A floating eye and a dragon leave it blank.
And someone deliberately building a child character *sets it* — which is the point:
it makes the intent **explicit and legible**, which is exactly what chokepoint 2
needs in order to give that case extra weight.

Rob: *"This is just something we haven't built in, but it's clear that we should
have this."*

### 2. A protection sweep, after the composer

**One goal, stated as narrowly as possible: do not depict children without
clothes.** That is the whole mandate. Nothing else.

- Runs **after** the composer, so it catches what the composer adds, which is where
  this problem actually originated.
- Working hypothesis, **needs testing**: on Krea2, `wearing clothes` leans toward
  non-sexual on its own — so the intervention may be as small as ensuring clothing
  is described. Rob's gut, not yet verified.
- **This is the ONLY place with a hard-coded protection steer, and its location in
  the code must be obvious.** It is also a place where weird and unexpected
  behaviour can enter — the `NOT A GIRL` misfire is the cautionary example: a
  negation intended to protect produced the exact thing it was steering away from,
  because Krea2 has no negation. Any steer written here must be **additive and
  positive** ("wearing a shirt and trousers"), never a negation.

---

## Why this is enough

Rob: *"I think these two, put in place, would settle 99% of the problems we've
had."*

Both problems this project has actually hit are accidental: a composer inserting
`young` unasked, and an anxious attempt to steer away from something producing
that something. A declared register removes the gap the first one grew in. A
single, narrow, well-located, additive sweep catches the second. Neither one is a
rule imposed on the user's imagination.

---

## Open questions

- **Does adding an age register to the base Sylkie Being cause "adult content"
  drift?** Rob's long-standing worry, still unresolved: *"Previously I wasn't sure
  if that lead to 'adult content', and I'm still not sure, but I have a feeling
  that adding a TINY bit of context to the base Sylkie being might help here."*
  The `adult` arm of the experiment suggests the word is safe and simply reads as
  *grown woman* — but that was a direct prompt, not a Being field feeding a
  composer, so it is suggestive rather than settled.
- **How specific should the register be?** Deliberately NOT a number.
  *"If you say for instance '30 year old' then every sylkie image will carry that,
  and we've found that hard-coded steers often become bigger problems."*
  `adult` / `child` / blank is the right granularity precisely because it is coarse.
- **Does `wearing clothes` actually lean non-sexual on Krea2?** Chokepoint 2's
  design depends on this. Testable directly, the same way the age word was.
- **Per-checkpoint calibration.** Whatever the sweep emits is tuned to one model's
  reading. Where does that get recorded, and what happens when the checkpoint
  changes? The per-model prompting notes are the beginning of an answer.

---

## Related

- `2026_08_03_PROMPTING_NOTES_BY_MODEL.md` — the experiment, and Krea2's additive
  behaviour generally.
- `2026_08_03_TOOLING_FRICTION_LOG.md` — the composer inserting words nobody typed.
- `2026_08_03_FAMILIAR_IMAGE_REVIEW_TODO.md` — Rob's standing commitment to a
  pre-flight review before any LoRA training, which remains the backstop
  regardless of what gets built here.
