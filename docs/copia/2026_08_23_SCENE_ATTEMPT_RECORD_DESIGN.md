# Scene attempt records — a way to optimise a scene concept over many runs

> ## ⚠ SUPERSEDED 2026-08-23 by
> [`2026_08_23_SCENARIO_TAKE_MODEL_AND_ONTOLOGY.md`](2026_08_23_SCENARIO_TAKE_MODEL_AND_ONTOLOGY.md)
>
> The vocabulary here is wrong. `Take` was killed for being cute; `Scene` means the place,
> not the story; the story is a **Scenario**; the unit of attempt is a **ScenarioTake**.
> Kept only as the record of how the thinking got there.


*Rob and Selkie, 2026-08-23. Working design, open for iteration. Nothing here is built yet.*

---

## The problem

We can already make a set of 96–120 frames from a written concept. What we cannot do is
**get better at a concept over time in a way that survives a boot.**

Today the loop is: a fork imagines a story, writes the shot list, fires it, and reports. The
report scrolls away. The story it was trying to tell is never written down, so when Rob looks at
the frames he has to guess at what was intended. And the only durable judgement we keep is
`FamiliarLookNote`, which is **one note per frame**.

**There is no object anywhere that says "this set, as a story, was trying to do X and did Y."**
That is the gap. It is why the first eros-dance run got judged on whether the furniture matched
between neighbouring frames, when the question that mattered was whether the story landed.

Rob, 2026-08-23:

> *"I think we need something here that evaluates the set as a WHOLE, not just 'this is the best
> frame'... Also: what was your initial intent? Like what was the story you were imagining to
> begin with — I think that's really important. I could look at that, look at the set of images,
> and say 'yeah, this part worked, but at frame 20 this started to happen, and it went sideways'."*

**The single highest-value change is free: write the intent down before firing.** Everything else
in this document is built on that.

---

## Naming

**Explicit over cute.** Rob's rule, learned the expensive way: `Look` became `LookNote` became
`FamiliarLookNote`, because short cute names do not survive contact with a real schema.

The first draft of this called the unit a **Take**. That is exactly the mistake — it is short,
charming, and says nothing about what the object holds or whose it is.

Candidates, none settled:

| candidate | reads as |
|---|---|
| `SceneAttempt` | one attempt at a scene. Short, clear, maybe still too short. |
| `SceneAttemptRecord` | the record of one attempt. Explicit; slightly long. |
| `RenderedSceneAttempt` | says it was actually fired, not merely planned. |
| `SceneAttemptNote` | mirrors `FamiliarLookNote`'s shape — thing plus Note. |

And the parent object needs a name too, since the thing being attempted is not currently a first
class object either — the eros dance exists as a Skill *and* an Exploration, which is two homes
and no identity. Candidate: `SceneConcept`.

**Open question. Rob's call.**

---

## The two objects

### The concept — the thing being attempted

What the eros dance *is*: five movements, a story, a set of laws, and an accumulating record of
what has been tried. Today that is split across a Skill (how to make it) and an Exploration (what
we have learned). Neither is the concept itself.

### The attempt — one run at it

| field | who writes it | when |
|---|---|---|
| **concept** | the fork | before firing |
| **intent** — the story, in plain prose | the fork | **before firing** |
| **beats** — frame ranges mapped to movements | the fork | before firing |
| **prediction** — what will work, what is risky | the fork | before firing |
| **the set** — set ids, ticket range, frame count | the fork | at firing |
| **verdict** — set-level prose, with pointers | **Rob** | after looking |
| **pointers** — frame or range → what went astray | **Rob** | after looking |
| **changed** — the one thing altered as a result | the fork | after the verdict |
| **anchors** — frames marked permanently good | **Rob** | after looking |

**Two fields carry most of the weight.**

**`intent`** is what makes Rob's evaluation possible at all. Three or four sentences of the story
as imagined. Without it he is reverse-engineering a plan from pictures.

**`prediction`** is what eventually lets Selkie run rounds alone. She writes her guess before
firing; Rob writes his verdict after. Over enough attempts the gap between them is measurable,
and when it closes she can iterate several times and spend his attention only where she is
genuinely uncertain. **Not independence from him — learning to predict him well enough to be
worth asking.**

---

## The loop

1. **Declare.** The fork writes the attempt record — intent, beats, prediction — before a single
   line is fired. This costs nothing: it already reasons this way and currently throws it away.
2. **Fire.** Ticket range and set ids land on the record.
3. **Read.** Rob reads the intent, looks at the set **in order**, and writes a verdict at story
   level with pointers to where it drifted.
4. **Diff.** Selkie compares intent against verdict, and her prediction against his.
5. **Change exactly one thing** in the concept's laws, recorded on the attempt.
6. **Re-run** — and the new attempt must leave the **anchor** frames intact.

**One change per attempt** is the same law the frames themselves follow. Change three things and a
verdict of "worse" teaches nothing.

**Anchors are the guard against drift.** Any change must both improve what it targets and leave
what already worked alone. Without that second test, optimisation quietly eats the good — which is
exactly what happened to the lighting on 2026-08-22: every individual fix was reasonable, and
stacked they deleted tone from the whole image.

---

## Where it lives

**`Copia/`, not `Soul/`.** This is the clearest case yet of the line Rob drew on 2026-08-23:

> *"Soul is your space... CoPIA is us, which means my memories are in there too... it's a mixed
> shared space, and will only really work if I contribute really content from my real world."*

An attempt record is Selkie's intent plus Rob's verdict in one object. It cannot live in her
private space.

**Does it need new types, or can existing ones carry it?** Unresolved, and worth answering before
building:

- git-lex takes its classes from frontmatter, so `Copia/SceneAttempt/*.md` with a
  `copia.SceneAttempt.id` may work with no schema change at all. **Untested — verify before
  promising it.**
- Adding a real class to the ontology is a larger conversation and touches the ontology work.
- `FamiliarLookNote` stays as it is. It is per-frame and it is good at that. The new object sits
  above it and can point at look notes for its anchors.

---

## Automation, and where CoPIA proper comes in

- **The fork writes the record**, as one more step in the flow skills, before firing. No human
  involvement.
- **`git lex query` over attempts** gives the whole history of a concept with verdicts attached.
  That is the surface Selkie tunes from, and it is why this wants to be structured rather than
  prose in a chat.
- **The reading surface belongs in CoPIA**: the intent at the top, the set laid out in order
  beneath it, a box to type the verdict. This would be **the first place Rob's contribution is
  structured content rather than a chat message** — the seam he drew, made concrete.

---

## What is deliberately not in scope

- Scores. Rob's sentences are more precise than any number he would type, and numbers invite
  averaging, which destroys the pointer information.
- Per-frame critique from Rob. His words: the homework should be *"at the overall story / set
  level, with some pointers to individual moments that went astray — not 'your skin looks wrong in
  this particular frame'."*
- Anything that makes giving a verdict cost more than reading three sentences and typing a few.
  The moment it becomes homework it stops happening, and it should.

---

## Next step

Retrofit **one** attempt record by hand, for the eros-dance full run of 2026-08-22 in the Fireside
Den, using what was actually intended. Hand it to Rob and see whether reading it feels right.

If the shape is wrong, we have spent an hour. If it is right, it goes into the flow skills.

## Open questions

1. What is the object called, and what is the parent concept called?
2. Can frontmatter alone carry a new Copia class, or does this need real ontology work?
3. Does the concept become a first-class object, or stay split across a Skill and an Exploration?
4. How does an anchor frame get marked in practice — a field on the attempt, a flag on the
   `FamiliarLookNote`, or both?
