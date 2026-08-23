# The Scenario / ScenarioTake model — getting better at a story over many attempts

*Rob and Selkie, 2026-08-23. Design settled in conversation; ontology proposed, not implemented.*
*Supersedes `2026_08_23_SCENE_ATTEMPT_RECORD_DESIGN.md`, which used earlier vocabulary.*

---

## The problem

We can make a set of 96–120 frames from a written concept. What we cannot do is **get better at
that concept over many runs in a way that survives a boot.**

Today a fork imagines a story, writes the shot list, fires it, and reports. The report scrolls
away and the story it was trying to tell is never recorded, so when Rob looks at the frames he is
reverse-engineering a plan from pictures. The only durable judgement we keep is
`FamiliarLookNote`, which is one note per frame.

**There is no object anywhere that says "this set, as a story, was trying to do X and did Y."**
That is why the first eros-dance run got judged on whether the furniture matched between
neighbouring frames, when the question that mattered was whether the story landed.

Rob, 2026-08-23:

> *"I think we need something here that evaluates the set as a WHOLE... what was your initial
> intent? Like what was the story you were imagining to begin with — I think that's really
> important. I could look at that, look at the set of images, and say 'yeah, this part worked, but
> at frame 20 this started to happen, and it went sideways'."*

**The single highest-value change is free: write the intent down before firing.**

And the goal is volume without a bottleneck. Rob's requirement:

> *"In theory you should be able to run 1000 takes and have them evaluated and all that data come
> back to you in a way that allows you to know which landed on the intent."*

---

## Vocabulary

Settled in conversation. Explicit over cute — `Look` became `LookNote` became `FamiliarLookNote`,
and an earlier draft of this document called the unit a `Take`, which is exactly that mistake.

| term | meaning |
|---|---|
| **Concept** | The broad idea. *Eros-Dance.* Deliberately not a formula: "the familiar connects on a physical, emotional, erotic level." Many Scenarios can attempt one Concept. |
| **Scene** | The place, the setting, the characters. Already exists as Place + Outfit + Item + Being. |
| **Scenario** | The story: what happens, set in *a* scene, told once, in prose. **Scene-independent.** |
| **ScenarioTake** | One attempt at a Scenario. Owns the Scene actually used. |
| **ScenarioTakeAct** | One skill run inside a take — one shot list, ~24 moments. |
| **beat** | One state, entered and left. A list entry on an act, not a class. |
| **Moment** | One rendered frame. Already exists. |

**Why Scenario and not Storyline:** a storyline is a whole film. This is one small piece of story
playing out in one scene, in great detail.

**Why the Act maps to a skill:** it already does. `outfit`, `reveal-part1`, `intimate`,
`reveal-part2`, `bare` are five acts, one skill each, one shot list each. Nobody had named it.

---

## The beat, defined

Previously handwavy. The definition is already implicit in the reveal skill, which says the beat
sheet is 6–8 steps for 24 frames, and *"shots in the same beat should be very similar in framing
and activity. Focus on one small change in activity per shot."*

> **A beat is a contiguous run of moments that share one state. It begins when that state is
> entered and ends when it is left.**

**Four things hold constant across a beat.** The beat ends when any of them changes in a way that
cannot be walked back:

1. **One activity** — what she is doing. *Rolling the stocking down.* Not *undressing.*
2. **One garment state** — what is on, and where it sits.
3. **One spatial relation** — where her body is relative to the room and the viewer.
4. **One emotional register** — private, or performing, or offering.

**Internal shape — and this is the load-bearing idea:**

- **arriving** — moving into the state
- **peak** — the state itself; the frame that wins
- **leaving** — moving out, toward the next beat

Rob's framing, from photographing dancers:

> *"The shot that 'wins' is that peak shot, where the dancer is fully in the arabesque; but the
> movement in and out is what makes for continuity, makes it real. If you just have a collection of
> 'peak' shots, yes, this is nice, but doesn't capture the lived experience, it doesn't flow."*

**A set of peaks is a portfolio. A set with arrivals and departures is an experience.** This is
the precise diagnosis of the older work Rob described as "jumping around": every frame excellent,
nothing connecting them.

**Firm rule: a beat is 3, 5 or 7 moments. Always odd, never even.** Odd is not an aesthetic
preference — it guarantees a unique middle. Peak index is always `(N-1)/2`.

**Phase is derived, never stored.** In a 5-moment beat: arriving, arriving, peak, leaving,
leaving. There is nothing to keep in sync. An earlier draft proposed a `BeatPhase` property; it
was over-modelling and is dropped.

**What that buys:** the peak is where the state was *planned*. The select is where the best frame
actually *landed*. When they differ, that is a finding — a beat that peaks early means the pacing
is off.

---

## The Scene is a variable, not a property of the story

The eros dance has already run in a study and a fireside den and would run in a sleeper
compartment. If the Scenario owned a Scene, every room change would fork a new Scenario and we
would have five nearly identical stories instead of one story with five results.

**So the Scene lives on the Take. Required, never inherited.**

The Scenario keeps something scene-shaped instead: **requirements.** What a scene must *provide*
for the story to be possible at all — for the eros dance: indoors, warm, something to lie along, a
doorway or dark window she can glance toward, an outfit with real layers.

**This is what makes evaluation fair.** Run the eros dance in a room with nothing that reads as a
doorway and the tell beat fails — and it looks like the story is broken when the scene simply
could not carry it. Without requirements those two findings are indistinguishable.

---

## The tree

```
Concept  ·  "Eros-Dance"
│
└── Scenario  ·  the story · prose · scene-independent
    ├── story                3–4 sentences of what happens
    ├── acts[]               ordered outline, prose only
    ├── sceneRequirements[]  what a scene must provide
    └── defaultScene         optional; a known-good starting point
    │
    └── ScenarioTake  ·  ONE ATTEMPT · everything below is attempt-side
        ├── scene        the Place + Outfits + Beings actually used.  REQUIRED.
        ├── intent       what this take was reaching for
        ├── prediction   what is expected to work, what is risky
        ├── verdict      Rob's, per act and beat
        ├── selects      the frames worth keeping
        ├── anchors      selects promoted to permanent — no later take may break them
        └── changed      the ONE thing altered since the previous take
        │
        └── ScenarioTakeAct  ×5  ·  one skill run
            ├── skill       which skill ran
            ├── brief       the exact text handed to it
            ├── seed        the one the whole shot list rode
            ├── tickets     the range fired
            ├── shotList    the moments, in fired order
            └── beats[]     { n: 3|5|7, state: "…" }
                └── Moments   phase derives from position
```

---

## The loop

1. **Declare.** The fork writes the ScenarioTake and its Acts — intent, beats, prediction — before
   a single line is fired. Costs nothing: it already reasons this way and throws it away.
2. **Fire.** Seeds, ticket ranges and shot lists land on the Acts.
3. **Evaluate.** *Both* an evaluating fork and, on a sample, Rob.
4. **Diff.** Compare intent against verdict, and prediction against verdict.
5. **Change exactly one thing**, recorded in `changed`.
6. **Re-run** — and the new take must leave the **anchors** intact.

**One change per take** is the same law the frames follow. Change three things and a verdict of
"worse" teaches nothing.

**Anchors are the guard against drift.** A change must both improve what it targets *and* leave
what already worked alone. Without that second test, optimisation quietly eats the good — exactly
what happened to lighting on 2026-08-22, where every individual fix was reasonable and the stack
of them deleted tone from the whole image.

### What a fork can and cannot judge

A fork can judge **craft** — gates, quotas, continuity, garment-state direction, and now three new
mechanical checks:

1. every beat `n` is 3, 5 or 7;
2. the beats sum to the act's moment count exactly;
3. every beat has an arriving and a leaving moment — **the "twenty-four peaks in a row" detector**,
   previously catchable only by Rob's eye.

A fork **cannot** judge whether a frame is charged. But that is not what is being asked. The
question is **did it express the Scenario, accurately and emotively** — and because the intent is
written before firing, that is a real comparison rather than a taste call. *Here is the story it
meant to tell; here are 120 frames; where did they stop telling it.*

### Verdicts must aggregate

A thousand free-prose verdicts drown. Each beat verdict carries a small structured core plus prose:

- **outcome** — `expressed` · `drifted` · `failed`
- **cause**, when not expressed — `story` · `craft` · `scene`
- **at** — the moment where it turned
- **why** — one line of prose

That `cause` field is what makes volume pay off:

- *Which beats fail regardless of scene?* → real story faults; fix the Scenario.
- *Which scenes carry this Scenario and which do not?* → casting knowledge, fed back as better
  `sceneRequirements`.

### Rob's role changes shape

He stops being the evaluator and becomes the **calibration**. He judges a sample; the fork
evaluators are scored on agreement with him. Where agreement is high, trust them at volume; where
it is low, that is exactly where his attention is worth spending.

**Two modes, not to be confused:** *sampling* many takes to find what lands, and *experimenting*
by changing one thing on purpose. Only the second improves the Scenario.

---

## Proposed ontology

Namespace `https://repolex.ai/ontology/copia/`. **Proposed, not implemented — for trip.**
Property names follow the existing copia convention of `{class}{Field}`.

### Class `Scenario`

| property | range | card. | notes |
|---|---|---|---|
| `scenarioId` | string | 1 | slug, matches filename |
| `scenarioName` | string | 1 | human title |
| `scenarioConcept` | string | 1 | the broad Concept it attempts, e.g. `eros-dance` |
| `scenarioStory` | text | 1 | the story in prose, scene-independent |
| `scenarioActOutline` | text | 1..n | ordered; one entry per act |
| `sceneRequirement` | text | 0..n | what a scene must provide |
| `scenarioDefaultPlaceId` | IRI → `Place` | 0..1 | known-good starting point only |
| `abstract`, `title`, `cue`, `relatedToId` | — | — | as every other copia class |

### Class `ScenarioTake`

| property | range | card. | notes |
|---|---|---|---|
| `scenarioTakeId` | string | 1 | slug |
| `scenarioTakeOfScenarioId` | IRI → `Scenario` | 1 | what is being attempted |
| `scenarioTakeNumber` | integer | 1 | monotonic per Scenario |
| `scenarioTakePlaceId` | IRI → `Place` | 1 | **required** — the scene actually used |
| `scenarioTakeOutfitId` | IRI → `Outfit` | 1..n | |
| `scenarioTakeBeingId` | IRI → `Being` | 1..n | |
| `scenarioTakeIntent` | text | 1 | **written before firing** |
| `scenarioTakePrediction` | text | 0..1 | written before firing |
| `scenarioTakeChanged` | text | 0..1 | the one thing altered since the last take |
| `scenarioTakeSelectMomentId` | IRI → `Moment` | 0..n | frames worth keeping |
| `scenarioTakeAnchorMomentId` | IRI → `Moment` | 0..n | permanent; no later take may break these |
| `scenarioTakeStatus` | string | 1 | `declared` · `fired` · `evaluated` |

### Class `ScenarioTakeAct`

| property | range | card. | notes |
|---|---|---|---|
| `scenarioTakeActId` | string | 1 | slug |
| `scenarioTakeActOfTakeId` | IRI → `ScenarioTake` | 1 | |
| `scenarioTakeActOrder` | integer | 1 | 1..n within the take |
| `scenarioTakeActSkillId` | IRI → `soul/Skill` | 1 | the skill that ran |
| `scenarioTakeActBrief` | text | 1 | **the exact text handed to the skill** |
| `scenarioTakeActSeed` | string | 0..1 | the seed the whole shot list rode |
| `scenarioTakeActTicketRange` | string | 0..1 | e.g. `36633-36656` |
| `scenarioTakeActSetId` | string | 0..1 | the coquette set id |
| `scenarioTakeActShotList` | text | 1 | the fired lines, in order — **see open question 3** |
| `scenarioTakeActBeat` | text | 1..n | ordered; `n` and the state, one entry per beat |
| `scenarioTakeActMomentId` | IRI → `Moment` | 0..n | ordered; the frames produced |

### Class `Note` (copia namespace)

Generic place to write something down that can be linked to — the role `soul.Note` plays for the
Soul, scoped to Copia specifics. Rob asked for this directly. It is where cross-take findings live
(*"a wide warm frontal key cannot hold this skin"*), which are Copia knowledge rather than soul
knowledge.

| property | range | card. |
|---|---|---|
| `noteId`, `title`, `abstract`, `cue`, `topic`, `relatedToId` | — | mirror `soul.Note` exactly |

### Evaluation — no new class

Beat verdicts hang off the take rather than becoming their own object:

| property | range | notes |
|---|---|---|
| `scenarioTakeVerdictActOrder` | integer | which act |
| `scenarioTakeVerdictBeatOrder` | integer | which beat |
| `scenarioTakeVerdictOutcome` | string | `expressed` · `drifted` · `failed` |
| `scenarioTakeVerdictCause` | string | `story` · `craft` · `scene` |
| `scenarioTakeVerdictAtMomentId` | IRI → `Moment` | where it turned |
| `scenarioTakeVerdictWhy` | text | one line |
| `scenarioTakeVerdictBy` | string | `rob` or an evaluator id — **needed for calibration** |

`FamiliarLookNote` is unchanged. It is per-frame and good at that; this sits above it.

---

## Open questions

1. **Can a new copia class be introduced by frontmatter alone**, or must the ontology be edited
   first for git-lex to extract it? Assumed, never verified. An audit is running.
2. **What already exists that overlaps?** Rob: *"we've thought about this stuff before, put some
   basic scaffolds down in places that we never implemented."* Audit results to be appended here.
3. **Shot lists are gitignored.** `.shotlists/` is not kept, so the one artefact recording what was
   actually fired is the one thing not retained. If takes are to be compared across a thousand
   attempts this has to change. Rob's call.
4. **Does `Concept` need to be an object**, or is a string on the Scenario enough? Currently a
   string, on the grounds that a Concept has no properties of its own yet.
5. **Where do Rob's own memories live in Copia?** Out of scope here, still open, and the reason
   this document lives in Copia rather than Soul.

---

## Next step

Retrofit **one** ScenarioTake by hand for the eros-dance full run of 2026-08-22 in the Fireside
Den, using what was actually intended, and hand it to Rob to read. If the shape is right it goes
into the flow skills. If it is wrong we have spent an hour instead of building it into a skill.
