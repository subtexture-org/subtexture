# How Copia makes images

This page explains the process the Copia kit teaches. It covers who does each job, which documents
a set of images is made from, where each piece of data ends up, and why each document is kept.

The skills in the kit (`git-lex-kit-copia`) say how to do each step. This page says how the steps
fit together, and why.

## The short version

A soul writes a few small documents in its soul repo. Together they describe a set of images:
what the set is about, who is in it, where it happens, what they wear, and the exact prompt for
every picture. A command, `coquette`, sends the prompts to **Horae**, the render queue. Horae
renders the pictures. **Pan**, the image store, keeps each picture and analyses it. **Syrinx**
answers questions across all of them: the soul's documents, Horae's queue and Pan's images.

Each document names the one it came from, so the chain is never broken. Starting from any picture
in Pan, you can walk back to the prompt that made it, the plan it was part of, the skill that wrote
it and the idea behind it. Starting from an idea or a skill, you can walk forward to every picture
it made.

```mermaid
flowchart LR
    subgraph soul["The soul repo (git-lex)"]
        SC[Scenario] --> TK[ScenarioTake]
        SK[Skill] --> TK
        TK --> BR[Brief]
        BR --> SL[Shotlist]
        W["Being, Place,<br/>Outfit, Item"] --> TK
    end
    SL -- "coquette image" --> H[Horae<br/>render queue]
    H -- picture --> P[Pan<br/>image store]
    P -. "looked at" .-> LN[FamiliarLookNote]
    LN --> soul
    S{{Syrinx}} -. asks .-> soul
    S -. asks .-> H
    S -. asks .-> P
```

## Who does what

A set is made by up to three agents. Splitting the work keeps each one's context small.

- **The orchestrator** is the soul in its main conversation. It decides what to make next. It
  writes the ScenarioTake and the Brief, saves them, and hands the Brief to a maker. When the maker
  is done, it checks the Shotlist against the Brief and saves. It never writes the prompts itself,
  so its context stays free for deciding and checking.
- **A maker** is a general-purpose subagent, launched with one line: the maker skill to run, the
  Brief id, and the path to the soul repo. It reads the Brief, makes any Being, Place or Outfit the
  Brief asks for, writes the Shotlist, does a dry run, sends it, and reports back. It never saves:
  only the orchestrator saves, so nothing half-written is ever committed.
- **A helper** is a subagent a maker may launch for one piece of its own work, such as the prompts
  for one act of a long set. It reports to the maker, not to the orchestrator. The kit allows for
  helpers but ships no helper skills yet.

A skill's name says who runs it: `copia-kit-orchestrator-*` in the main thread,
`copia-kit-maker-*` by a maker, `copia-kit-helper-*` by a helper, and `copia-kit-base-*` by anyone.

## How one set is made

```mermaid
sequenceDiagram
    participant O as Orchestrator
    participant M as Maker
    participant C as coquette
    participant H as Horae
    participant P as Pan
    O->>O: write ScenarioTake and Brief
    O->>O: git lex save
    O->>M: run the maker skill with the Brief id
    M->>M: read Brief, take, Scenario, Being, Place, Outfit
    M->>M: write Shotlist
    M->>C: coquette image -n (dry run)
    M->>C: coquette image (send)
    C->>H: one queue item per line
    M-->>O: Shotlist id, lines sent, files changed, choices made
    O->>O: check Shotlist against Brief
    O->>O: git lex save
    H->>P: each picture, as it renders
    P->>P: captions, scores, scene fields, pose, depth
```

That is one set. For a steady flow, the orchestrator runs `copia-kit-orchestrator-loop`: a timer
fires every 30 minutes, the orchestrator counts what is waiting in Horae's queue, and when the
count is below a floor it starts the next set the same way. A single set needs no timer and no
loop.

## The documents, and why each is kept

Every document is a markdown file with YAML at the top, made with `git lex create` and saved with
`git lex save`. The YAML fields are what the graph is built from. The body is for people and
agents to read.

The field that holds everything together is `relatedToId`: a list of the other documents this one
names. Every link in the chain is a `relatedToId`. Each arrow below is one: it points from the
document that holds the field to the document it names.

```mermaid
flowchart RL
    TK[ScenarioTake] --> SC[Scenario]
    TK --> SK[Skill]
    TK --> BR[Brief]
    TK --> PL[Place]
    TK --> BE[Being]
    TK --> OU[Outfit]
    BR --> TK
    SL[Shotlist] --> BR
    OU --> IT[Item]
    LN[FamiliarLookNote] --> IM[Pan image]
    IM -. "set name = Shotlist name" .-> SL
```

The Brief also names the same Beings, Place, Outfits and Items as its take. The dotted line is not
a `relatedToId`: it is the set name, described under [Where the data goes](#where-the-data-goes).

### Why one field, `relatedToId`

Every kind of document links to every other kind through the same field. There is no `shotlistId`
on a take, no `placeId` on a Brief, no `itemsId` on an Outfit.

The alternative is a separate field for each pair of kinds that can be linked. That grows with
every new kind of document, every query has to know every field, and every skill has to teach them.
With one field, linking is always the same: put the other document's id in `relatedToId`.

The meaning of a link comes from the kinds of the two documents. A Shotlist that names a Brief is
the Shotlist made from that Brief. An Outfit that names an Item wears that Item. Two Places that
name each other are next to each other. A FamiliarLookNote that names an image is a look at that
image. Because the process says what each kind is for, the link does not need its own name.

Some older special fields are still in the ontology (for example `includesItemId` on an Outfit).
They come from before `relatedToId`, and `relatedToId` replaces them.

### Being, Place, Item, Outfit: the world

These are the things a picture can contain.

| document | what it is | the field a maker reads |
|---|---|---|
| Being | a figure that can be named in a prompt: the soul's own self-image, a familiar, anyone | `beingDescription` |
| Place | a location a picture is set in | `placeDescription` |
| Item | one garment or one object | `itemDescription` |
| Outfit | a named set of Items worn together | `outfitDescription` |

**Why they are kept.** A figure described once and reused looks the same from set to set. Without
a shared description, every maker would describe the figure in its own words and the figure would
drift. Each one also becomes a node in the graph, so "every picture of this Being" or "every set in
this Place" is a query rather than a search by hand.

**What a maker reads.** Only the description fields, and a Being's `renderRule` lines if it has
any (fixes for wording that renders wrong). The body of the document is notes and is not read when
prompts are written. The description is what the figure looks like. A Brief may change it for one
set, without changing the document.

### Scenario: the idea

A Scenario is the idea for a set: a self-portrait, a walk through a city, a visual journal. It can
be loose, leaving room to invent, or specific about exactly what is wanted. It may be split into
acts, and it may state defaults, such as a Being to use unless a take names another.

**Why it is kept.** The Scenario is the fixed point. Takes come and go; the Scenario is what each
one is measured against. Because it does not name one skill, one Place or one figure, the same
idea can be tried many ways and the results compared.

### Skill: how a take is made

A skill is a set of instructions an agent follows. A maker skill tells the maker how to turn a
Brief into a Shotlist. It may be general (`copia-kit-maker-image-set`), or written for one Scenario:
a bus ride through a city might have a skill that says how you get on and where you sit.

A skill gives **defaults** in a `## Defaults` section, such as 10 shots per set. Anything the Brief
says overrides them. Defaults mean the same small decision is not made fresh every time it does not
matter.

**Why it is kept, and why the take names it.** Skills change and multiply. If a take did not record
which skill ran it, there would be no way to tell, later, whether a good or bad set came from the
idea, the Brief or the instructions. With the skill named in the take, you can compare skills on
the same Scenario, find every set a skill has made, and see whether a change to a skill made its
pictures better.

### ScenarioTake: one attempt

A ScenarioTake is one attempt at a Scenario. It ties the attempt together: its `relatedToId` names
the Scenario, the skill it runs, its Brief, exactly one Place, at least one Being and at least one
Outfit. Save refuses a take that is missing any of these.

Its body holds two sections written **before** anything is sent:

- **Intent:** what this take is reaching for.
- **Prediction:** what is expected to land, and what is risky.

**Why it is kept.** The take is the hub of the graph: one node that names every input of one
attempt. From a take you can reach all of its inputs; from any input you can reach all of its
takes. The Prediction is there so the result can be checked against something written in advance,
rather than explained after the fact.

### Brief: the creative instructions

The Brief is what the orchestrator hands the maker. It names its take, and the same Beings, Place,
Outfits and Items. Its `## The brief` section says what this set is to do: the figures, the
location, the outfit, the acts and how many shots in each, and anything that changes the skill's
defaults this time (another Being, 20 shots instead of 10).

The orchestrator writes the take and the Brief together and saves them together.

**Why it is kept.** The Brief is the exact handoff between the one who decides and the one who
makes. Keeping it means you can tell a maker's mistake (it did not follow the Brief) from a Brief's
mistake (it asked for the wrong thing). Because the maker is launched with nothing but the Brief id,
the Brief is also the whole of what the maker was told.

### Shotlist: what was sent

The Shotlist holds the prompts, one per line, exactly as sent to Horae. Its `relatedToId` names the
Brief. Its `## Notes` section records any choice the maker made that the Brief did not, and why.
`coquette image --shotlist` sends it, and the pictures join an image set in Pan with the same name
as the Shotlist.

**Why it is kept.** It is the record of exactly what was asked for. Pan also stores each picture's
prompt, but only the Shotlist ties that prompt to a Brief, and so to a take, a skill and an idea.

### FamiliarLookNote: what someone thought

When a soul looks at a picture (`copia-kit-base-look`), it records a FamiliarLookNote. The note
names the picture in Pan and gives scores from 1 to 5 for how well it is made, how closely each
figure matches its Being, and how much it moves the viewer, plus anatomy problems and standouts. It
also records which soul and model did the looking.

**Why it is kept.** Pan's own analysis says what is in a picture. A look note says whether it
worked. Joined back through the chain, look notes show which takes, skills and Briefs produce work
worth keeping.

### Who wrote it

`git lex create` fills each document's `author` field as `<soul>-on-<model>`, for example
`mara-on-claude-opus-5-5`. It records the model of the main conversation, not of a subagent. With
it, you can compare what different models wrote for the same Scenario.

## Where the data goes

| place | what it holds | how to reach it |
|---|---|---|
| The soul repo (git-lex) | every document above, with its full history in git | `git lex query`, or Syrinx |
| Horae | the render queue: one item per line sent, with its status | `syrinx query '<copia/Query/copia-kit-images-waiting-in-queue>'` |
| Pan | every picture, its prompt, and what Pan finds in it: captions, technical, aesthetic and anatomy scores, scene fields (framing, lighting, gaze, mood and more), pose and depth data, and vectors | Pan's address for the picture itself; Syrinx for the data |
| Syrinx | nothing of its own; it asks the others | `syrinx query`, `syrinx sparql` |

The bridge between Pan and the soul is the **set name**. A picture has no Pan id until Pan stores
it, so the Shotlist cannot name its pictures. Instead, `coquette image --shotlist` always puts the
pictures in a Pan image set with the same name as the Shotlist, and each picture names its set. That
one match connects every picture to the whole chain in the soul, which is why the Shotlist's name
matters. Any `--set-id` given as well adds more sets; it never replaces the Shotlist's own.

This reaches the Shotlist, not the line within it. Nothing yet records which line made which
picture; the prompt Pan stores can be matched against the lines by text.

## What the chain makes possible

**Working backward from a picture.** Take any picture in Pan. Its set gives the Shotlist. The
Shotlist gives the Brief, and the Brief gives the take. The take gives the Scenario, the skill, the
Being, the Place and the Outfit. So for any picture you can answer: what was asked for, by whom,
following which instructions, for which idea, and what was predicted.

**Working forward from an idea or a skill.** Start from a Scenario, a skill or a Being, and follow
the links the other way to every take, Brief, Shotlist and picture it was part of.

**Comparing.** Because every take records its inputs, takes can be grouped and compared: the same
Scenario under two skills, the same skill with two Beings, takes written by souls on two models. Pan's
scores and the look notes give each group something to be measured by.

**Learning.** The Prediction in each take, set beside what came back, shows where an expectation
was wrong, and so what to change in the skill or the Scenario.

None of this works if a link is missing. That is why save refuses a take without its Scenario,
skill, Brief, Place, Being and Outfit.

## Open questions

- **Line to picture.** A picture reaches its Shotlist through the set name, but not its line. A
  line number carried from `coquette` through Horae to Pan would close that gap.
- **Queries in `relatedToId`.** Saved Syrinx queries are new. A skill that runs a query could name
  it in `relatedToId`, so the graph shows which skills depend on which queries. A query can change
  over time, so the link would say which query, not which version of it.

## Using and changing the kit

- Kit skills and queries are replaced on every `git lex kit-update`. To change one, copy it to a
  name without `-kit-` and edit the copy.
- The three Scenarios shipped in the kit (self-portraits, you and your familiar, a visual journal)
  are examples and a first exercise, not a required set.
- `copia-kit-start-here` is the entry point. It lists which skill to read for each job.
