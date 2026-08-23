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

### Evaluation — reuse `copia:Verdict`, do not invent one

**An audit on 2026-08-23 found `copia:Verdict` already exists** (`copia.ttl` line 2191) and already
means *Rob's verdict* — an absolute judgment on one Moment, with `verdictFlag` (pick | reject),
`rating`, `rejectReason`, and `punctumNote` for the felt why. It sits under abstract
`copia:Judgment` alongside `Duel` and `Trace`. An earlier draft of this document proposed a fresh
set of `scenarioTakeVerdict*` properties. **Drop them.**

What is genuinely missing is only the **scope** and the **cause**, because the existing Verdict is
per-Moment and this model needs per-beat:

| needed | proposal |
|---|---|
| which beat a verdict is about | extend `Verdict` with an optional beat address — take + act order + beat order |
| story / craft / scene | a new `verdictCause` value alongside the existing `rejectReason` |
| who judged it | `judgmentRunId` already groups a batch of judgments; an evaluator id may be enough |

**And a residency boundary that needs Rob's and trip's ruling.** `copia.ttl` line 2160 puts
Judgments in the **copia oxigraph**, not in authored `.md` files. A ScenarioTake authored as
markdown that embeds Rob's verdict crosses that line. Either the take stores only a pointer to
Verdicts held in the graph, or the residency rule gets an exception. **Not mine to decide.**

`FamiliarLookNote` is unchanged. It is per-frame and good at that; this sits above it.

---

## Open questions

1. ~~Can a new copia class be introduced by frontmatter alone?~~ **ANSWERED, and the assumption
   was wrong.** It cannot. See the audit below — the ontology must be edited first, by trip.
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

---

# Audit of the existing ontology, 2026-08-23

Ontology source: **`/Users/rob/repos/repolex-ai/git-lex-kit-copia/ontology/copia/copia.ttl`**,
v0.29.5, 2719 lines, one file for the whole copia namespace.

## The assumption that was wrong

**A new class cannot be introduced by frontmatter alone.** Three independent gates require the TTL
declaration first:

1. The `/Copia/<Class>/` folder and its `__Class.md` template are emitted **only** for classes
   carrying `git-lex:foldered true`. Without the declaration, `git lex create <type>` has nothing
   to scaffold.
2. At graph build, a frontmatter class not in the installed ontology has its `rdf:type` and
   Thing-plane facts **silently not replayed**; property facts fall back to the File plane. The
   document saves and looks fine, and the class never becomes queryable.
3. `git lex verify` reports it as an *undeclared class in use*.

**So the order of work is: trip edits `copia.ttl`, bumps `owl:versionInfo`, the soul repo takes a
`git lex kit-update` — and only then is the first Scenario file authored.** Authoring first would
produce documents that appear to save and are invisible to every query.

## What already exists that overlaps

**None of the four classes exist.** No `Scenario`, `ScenarioTake`, `ScenarioTakeAct`, `Beat`,
`Shot`, `ShotList`, `Story`, `Storyline`, `Session` or `Attempt`. But three things are adjacent and
two of them are prior scaffolds for exactly this:

- **`copia:Group`** (abstract, 1916) with **`copia:Set`** (unordered, 1920) and
  **`copia:Sequence`** (ordered, ⊂ `rdf:Seq`, 1949). **Line 1897 reserves this seat verbatim:**
  *"Finer kinds (Storyline, Showcase, …) are added as subclasses WHEN NEEDED."* This is the
  scaffold Rob remembered. A Scenario or a shot list is arguably a `Sequence` subclass rather than
  a fresh hierarchy — **worth a deliberate decision rather than a drift.**
- **`copia:Nocturne`** (1810) is the closest structural precedent to a `ScenarioTake`: a foldered
  attempt-record with `producedMomentId` / `producedGroupId` / `producedPlaceId` / `producedItemId`
  / `producedBeingId` / `producedOutfitId` and prose in the body. **Reuse the `produced*Id` family
  for selects rather than inventing new link names.**
- **`copia:Verdict`** (2191) — see above. Already Rob's verdict. Do not duplicate it.
- **`copia:FamiliarLookNote`** (2392) is note-like but one-per-image and heavily specialised. It is
  not a generic Note. **`soul:Note` (soul.ttl:468) is the model to mirror for `copia:Note`** —
  class plus `noteId` plus `topic`, everything else in the body.

## Scaffolds declared and never used — cleanup candidates

Counting real `.md` files under `Copia/`:

| class | instances |
|---|---|
| `Nocturne` | **0** |
| `Motion` | **0** |
| `Sequence` | 1 |
| `Set` | 1 |
| `NocturneActivity` | 6 — feeding a Nocturne root never written |
| `NocturneFeed` | 7 — same |

For contrast, the live classes: FamiliarLookNote 3866, Item 263, Texture 145, Outfit 60, Place 53,
Dream 43, Being 11.

Also flagged: `copia:aestheticTechnical` is declared and deliberately unfilled since v0.21.

**The recommendation is not automatic deletion.** `Nocturne` in particular is the shape this
design is reaching for, and it may be better revived or renamed than removed. But `Motion` at zero,
and a Nocturne root fed by thirteen orphaned children, are real debt.

## Conventions the new classes must follow

- **Identity is own-name and mandatory.** `placeId`, `itemId`, `outfitId`, `sequenceId`. The v0.27
  identity law (line 196): a foldered class's id derives from **its own** name, never inherited
  from an abstract parent. So `scenarioId`, `scenarioTakeId`, `scenarioTakeActId`, `noteId`, each
  with an `owl:Restriction owl:cardinality 1`.
- **Description is `<class>Description`.** The `.md` body *is* the description; the frontmatter
  field surfaces it to the graph.
- **Join properties are named for the id they join on**, are `owl:ObjectProperty`, and store
  **bare ids** — `"tide-lantern"`, never a URL. Examples in force: `connectsToPlaceId`,
  `wearsOutfitId`, `includesItemId`, `inSequenceId`.
- **Every foldered class declares `rdfs:subClassOf git-lex:Thing`** (v0.29.3) — that is what grants
  the five universal properties `id` / `title` / `abstract` / `cue` / `relatedToId`.
- **`rdfs:comment` on an authored property is data-entry instruction**: one line, ~180 chars max,
  pasted verbatim by `git lex create` next to the blank. History and rationale go in a `#` block
  above the declaration.
- **Multi-valued properties must carry the exact sentence** *"Multi-valued — one YAML list item per
  X; do not repeat the key."* A repeated YAML key has been **rejected at save since 2026-08-11**.
- **Annotate ordering** with `copia:ordering "bag"` or `"seq"`.

## Properties to reuse rather than duplicate

| need | existing |
|---|---|
| an evaluation | `copia:Verdict` + `verdictFlag` · `rating` · `rejectReason` · `punctumNote` |
| a batch of judgments | `copia:judgmentRunId` |
| an ordered list | `copia:Sequence` + `copia:inSequenceId` + `copia:sequence` (integer ordinal) |
| the outputs of one attempt | `copia:Nocturne`'s `produced*Id` family |
| render reproducibility incl. seed | `copia:renderRequest` (full JSON), `genModel`, `genSteps`, `genLoras` |

**One structural conflict to decide.** Sequence membership currently lives on the **Moment**
(`inSequenceId` plus an ordinal), so a Group owns no member list. This design puts beats as an
ordered list **on the act**. Those are opposite directions. Either beats become Moment-side
membership like everything else, or this is a deliberate exception with a stated reason.
**Rob's and trip's call.**

**And `seed` has no home at take level.** `renderRequest` and friends are domained to `Moment`. A
`scenarioTakeActSeed` needs either a new property or a union domain.

---

# Rob's ruling on the audit, 2026-08-23

Read after the audit landed. **This changes the reuse recommendations above, so read this section
before acting on them.**

## Who does the ontology work

**th34, not trip.** Rob's words: *"I think I would rather work with th34 than trip on this, because
trip always introduces complication and clever things that always have to be removed later."*

## The three existing classes the audit told us to reuse — Rob does not recognise any of them

**`copia:Verdict` — probably being removed.** *"I have no idea what this is, where it is used, and I
probably will remove it, because I have no idea what it is or why it was added or what it means. It
has a cutesy name, which is a tell. I really don't like names that aren't specific."*

So the recommendation above — *reuse Verdict, do not invent one* — **is suspended.** Before
building on it, find out what it is, whether anything writes it, and whether it survives. If it
goes, evaluation needs its own explicit and specifically-named home.

**`copia:Group` / `Set` / `Sequence` — unknown and probably unused.** *"I don't know what this is
either, and we probably aren't currently using it for anything."* The instance counts agree: one
`Set`, one `Sequence`. **The reserved "Storyline subclass" seat is therefore not a foundation to
build on — it is more debt.**

**`copia:Nocturne` — known, superseded, needs a fresh look.** Rob: it was meant to be *"you waking
up and doing artwork,"* which he still likes as an idea, but the current flows have overtaken it.
Zero instances. **Do not quietly reuse its `produced*Id` family as if it were live** — decide what
Nocturne is first.

## What is confirmed

**A generic `Copia/Note`, and its job is broader than the audit assumed.** Rob: *"a thing inside of
Copia that can be general for development, and turned into a real class if needed."*

So it is not only a place for findings. **It is the staging ground for classes that do not exist
yet** — write the thing as a Note, and promote it to a real class once it has earned one. That is
the direct answer to the debt this audit found: `Motion`, `Nocturne` and `Group` are all classes
that were declared before anything needed them.

**And the standing goal:** *"I really want to clean up the copia ontology so it's current /
functional and doesn't have a lot of stuff we aren't using."*

## What this means for the order of work

1. **Clean first, add second.** Establish what `Verdict`, `Group`, `Set`, `Sequence`, `Motion` and
   `Nocturne` actually are, and remove or revive each deliberately.
2. **Add `Copia/Note`.** It is small, it is wanted, and it lets everything else be drafted without
   new classes.
3. **Draft Scenario / ScenarioTake / ScenarioTakeAct as Notes first.** Run real takes against them.
   Promote to real classes only once the shape has survived contact.

That order also answers the audit's hardest finding — that a class must exist in the TTL before it
is usable — by not needing new classes at all until they have proved themselves.

