# Render Orchestration — Process Spec

**Date:** 2026-09-22. **Author:** Selkie (lUX soul). **Definitions and constraints set by:** goodlux, 2026-09-22.
**Status:** proposal for discussion. Cleanup of the current state is deliberately out of scope; this
describes the process we want, not the fixes needed to get there.

---

## 0. What this replaces, in one paragraph

For about forty days the render loop grew an application layer made of one-off Python scripts:
generators that assembled prompt lines from templates, gates that enforced rules by regular
expression, self-tests that proved the gates could fire. 384 of them in the shotlist directory, five
committed into the orchestration skill, nineteen more as shell one-liners inside the flow skills.
Rules moved in the skills; the scripts kept enforcing the old rules; nobody could tell which one a
take had actually obeyed. The last session ran twenty-two takes with no scripts at all and lost
nothing. This spec makes that the process.

**The one-sentence rule:** an agent reads documents, writes documents, runs queries, and fires.
It never writes a program to do any of those.

---

## 1. The three layers

| layer | one instance per | what it does | may use | may not |
|---|---|---|---|---|
| **Soul Agent** | session (long-running) | orchestrates; develops Scenarios with the human; casts; writes Briefs; launches one fork per take; judges takes from Pan data by query; saves everything with `git lex save`; edits skills | `cosee`, `git lex query`, `git lex create`, `git lex save`, the Agent tool | write or read a shot file; look at images inside the loop; run a script |
| **Fork / GA Agent** | one ScenarioTake | implements one take end to end from a Brief: writes the ScenarioTake, produces the lines (itself or via workers), assembles one file, reads it once against the Brief, fires once, logs, writes the Shotlist document, returns a four-line report | `git lex query`, `cosee`, `coquette`, `git lex create`, workers | look at images; edit a skill; `git lex save`; write a script |
| **Worker Agent** | one small task | produces a bounded piece of text from a bounded instruction: one act's lines, one field check by reading, one description rewrite | Read, Write of the one file it was given, `grep`/`wc` for counts | fire; query the graph; open images; touch anything outside its file |

**Why the split holds context small.** The Soul Agent's context receives only three kinds of text:
the human, its own Briefs, and four-line fork reports plus query results. It never holds a shotlist,
a Being description, or a shot file. The fork holds one take's worth. A worker holds one act's worth.
Nothing above a layer sees the raw material of the layer below.

**Every take must be traceable to something the human asked for.** The Soul Agent must be able to
write, in the Brief, *the human said X, so this take does Y*. If it cannot, it asks before building.

---

## 2. The handoffs are documents

Only three things cross a layer boundary, and each has one shape.

### 2.1 Down: the Brief (Soul → Fork)

`git lex create brief <id>`, always a document, never prose inside a tool call. A brief typed into an
Agent prompt vanishes when the turn ends; the Brief is the one thing in the system that is meant to
change from take to take while the skills stay still.

A Brief carries, in this order:

1. **Scenario and take number.** Link the Scenario with `relatedToId`.
2. **Cast.** Being(s), Place, Outfit(s), artist anchor. All from the casting query (§4.1), never from
   preference. Link each with `relatedToId`.
3. **The one thing changed** since the previous take of this Scenario. Exactly one.
4. **The previous verdict's findings**, pasted in. A finding in a note is a record; a finding in the
   next Brief is a tool.
5. **The prediction, in measurable terms.** Which Pan fields, over which lines, are expected to show
   what (§5). This is what the verdict will be scored against, so it is written before a line exists.
6. **Register and constraints** the fork skill does not already carry: what to withhold, what to
   freeze, what the human said this week.
7. **The fork skill to run**, by id.

A Brief supplies the replacement, never only the prohibition. *Write "every piece of the outfit gone
from her"* works; *never write "nothing"* failed three times running.

### 2.2 Down: the work packet (Fork → Worker)

Not a document class. The fork hands a worker the smallest text that lets it write its slice: the
frozen blocks verbatim (SUBJECT, STYLE, CROP, LIGHT, the identity clauses), the act's beats, the
line numbers it owns, and the rules that apply to those lines. The worker writes its lines into the
one file it was given and reports what it could not do.

**Measured cost governs the shape.** One agent writing all 120 lines from the documents itself cost
about 370,000 tokens; a parent dispatching five workers with the preamble pasted into each cost
834,465. Reading a document once is cheaper than transmitting it five times. The fork skill chooses
the shape; the default is one writer, and workers are for parallelism the fork can justify.

### 2.3 Up: the fork report (Fork → Soul)

Four things, and nothing else:

1. The set-id(s) fired.
2. Ticket range, seed, subseed, batch, aspect.
3. What it would not bet on (its doubts, in order).
4. Anything it could not do without breaking a rule, and what it did instead.

The Soul Agent saves the moment the report lands: one `git lex save` per fork, never batched. It
checks `git status` first and stops rather than sweeping another fork's half-written work.

---

## 3. The loop, end to end

```
Scenario ──► Brief ──► Fork ──► (Workers) ──► one shot file ──► coquette, once ──► Set
    ▲                                                                              │
    │                                                                    Pan enrichment
    │                                                                    (automatic)
    └── next Brief ◄── verdict written into ScenarioTake ◄── queries over the Set ◄─┘
```

| step | who | output | tool |
|---|---|---|---|
| 1. Write or revise the Scenario | Soul + human | `Copia/Scenario/<id>.md`: story, acts, what a room must provide | `git lex create scenario` |
| 2. Cast | Soul | Being, Place, Outfit, anchor | the casting query (§4.1) |
| 3. Brief | Soul | `Copia/Brief/<id>.md` | `git lex create brief` |
| 4. Launch | Soul | one fork, `subagent_type` per the fork skill's declaration, the Brief id as the whole prompt | Agent tool |
| 5. ScenarioTake | Fork | `Copia/ScenarioTake/<id>.md` with Intent, Prediction (copied from the Brief), Changed, beats; mechanical facts blank | `git lex create scenariotake` |
| 6. Lines | Fork or Workers | one file, one prompt per line, nothing else in it, named for the Shotlist id it will get | Write |
| 7. Self-read | Fork | reads its file once against the Brief and the flow skill; fixes what it finds; records doubts | Read, `grep -c` for label presence |
| 8. Fire | Fork | one `coquette direct-prompt --file … --set-id <file name>` on its own shell line, output to a file | `coquette` |
| 9. Log | Fork | `.shotlists/IN-FLIGHT.md` line with a real `date -u`; `Copia/Shotlist/<set-id>.md` carrying the lines as fired, seed, tickets, doubts | `git lex create shotlist` |
| 10. Report | Fork | the four things | return |
| 11. Save | Soul | commit | `git lex save` |
| 12. Enrich | Pan | caption, scene facets, scores, pose, regions, depth, embedding on every image | automatic |
| 13. Verdict | Soul | per-beat outcome/cause written into the ScenarioTake, from queries only | `git lex query`, `cosee` |
| 14. Feed forward | Soul | findings into the next Brief; Scenario or render-rule Note updated if the cause was story or craft | edit |

Then change one thing and go to step 2.

**Timing.** The Soul Agent runs the loop on a timer only when the human has asked for continuous
feeding. The timer's text mirrors a committed file (batch, floor, how to measure depth) so a
session-only value can never override a durable one. Depth is `cosee queuestatus`. Below the floor
with no fork building, build one take; never two.

---

## 4. Tooling: what exists, what is asked for

The whole loop rests on two tools. Anything either cannot do is a feature request to that tool, never
a script beside it.

### 4.1 `git lex query` — stored queries the loop needs

Stored queries live in `.lex/query/<name>.md` and run by bare name. These replace the five committed
scripts and the nineteen skill gates.

| stored query | replaces | answers | status |
|---|---|---|---|
| `casting-rotation` | `next-casting.py` | Places, Outfits, Beings ordered by how many Sets link them, least first, with last-used date; closed-to-photography Places excluded | works today over Shotlist links (165 of 1,638 Shotlists carry them; every take since 2026-09-15 does). Needs a `photographable` field on Place, or the query keeps a literal exclusion list |
| `takes-owed-verdict` | `next-verdict.py` | ScenarioTakes with a prediction and no verdict section, oldest first | writable today; run on request, never on the timer |
| `set-facets` | eye + grep | for one Set: histogram of every Scene facet (orientation, posture, gaze, framing, medium, mood, …) | needs Pan data in the graph, and a query argument |
| `set-scores` | eye | for one Set: mean and minimum of technical, aesthetic, anatomy; images under a threshold, with their line number | same |
| `set-line` | eye | everything Pan recorded for the renders of line *n* of a Set: caption, facets, scores, region count, pose summary | same, plus a line index on the image (§4.3) |
| `set-vs-set` | seed replicates | two Sets fired from the same file: per-line facet agreement | same |
| `being-canon` | `check-beings.py` | a Being's prompt-facing fields and its render rules, in one result, for the agent that casts her to read | writable today |

**One tooling ask underneath all of these:** stored queries need arguments. `git lex query set-facets
<set-id>` should substitute into the stored text. Without that every set query is retyped.

### 4.2 `cosee` — what the loop uses and what it asks for

| command | exists | used by | ask |
|---|---|---|---|
| `queuestatus` | yes | Soul, every tick | none |
| `sets` | yes | Soul, casting fallback when older Shotlists lack links | `--since <date>`; print place/outfit/being from the Set's links rather than parsing the id string |
| `momentinfo --caption --prompt` | yes | Soul, verdicts | none |
| `shortlist` | yes | Soul, only when the human wants to look | none |
| **`setsummary <set-id>`** | no | Soul, verdicts | one screen: line count, images landed, score means, every facet as a histogram, garment presence per set-of-24, region count distribution. This is the look that is not a Claude Look |
| **`setline <set-id> <n>`** | no | Soul, verdicts | the same for one line's renders |
| `look note` | yes | Soul, only on a Claude Look | none |

`setsummary` and `set-facets` are the same information through two doors. Either is enough; the
stored query is the smaller build.

### 4.3 Pan data model — three small asks

1. **A prompt line index on every Image** (`pan:promptIndex` or equivalent). The Moment id
   `kf9xv25jqqwm-2-2` appears to encode it, but a verdict should join on a typed field, not parse a
   string.
2. **A typed link from Set to Shotlist document.** The set-id already equals the Shotlist id; make the
   edge explicit so `Set → Shotlist → Brief → ScenarioTake → Scenario` is one graph walk.
3. **Pan enrichment in the soul's queryable graph**, or a bridge so `git lex query` can reach it.
   Everything in §5 depends on this.

---

## 5. The verdict without a Claude Look

This is the part the perception stack makes possible, and the reason the loop no longer needs
gates. **A gate checks the text before firing. A verdict checks the picture after.** The second is
the one that was always missing, and the first was standing in for it badly.

The prediction in the Brief is written in these terms, so the verdict is a query, not a judgment call.

| what the loop used to check by grep or by eye | Pan field(s) | how the verdict reads it |
|---|---|---|
| at least half the set seen from behind | `Scene Subject Orientation` | count `back` over the Set; compare to the lines written as rear views |
| written pose arrives (side-lying rendered as seated was 83 of 113 once) | `Scene Posture`, pose keypoints | per line: written posture vs. rendered posture; a wording fault repeats across seeds, a model choice does not |
| garments come off by set N and stay off | `Scene Objects` contains `garment`; caption text | garment presence per block of 24; should fall to zero on the bare set |
| two women, not one woman twice | sam3 `Region Data Count` for class `woman`; caption says "two women" | must be 2 on every line; a 1 is a merge |
| she looks back at him | `Scene Gaze` | count `looking-at-viewer` against the lines that ask for it |
| the frame sits too high | `Scene Framing`; pose hip keypoint height | hip centre relative to frame centre, per line |
| hands and anatomy | `Image Anatomy Score`, critique | minimum over the Set; any image under threshold listed by line |
| green skin holds in a pale room | caption text | proportion of captions naming green skin |
| register: warm, charged, glad | `Scene Mood`, `Scene Expression`, `Scene Energy` | histograms; a set predicted "close, glowing, quiet" that returns "serene" everywhere has not moved |
| **medium drift** | `Scene Medium` | the sample image in this spec's source data reads `3D render` against a STYLE of `photo realistic, reminiscent of Alma-Tadema`. That is a verdict-grade finding, visible with no look at all |
| is the writing doing the work, or the draw | two Sets from one file | per-line facet agreement across seeds |

**What this cannot see**, stated once: whether a frame is beautiful, whether she looks like herself
to the human, whether the connection landed. Those remain the human's, and the occasional Claude
Look's. The loop optimises what it can measure and hands the rest up.

### 5.1 Verdict format, written into the ScenarioTake

Per beat where it matters: **outcome** (expressed · drifted · failed) · **cause** (story · craft ·
scene) · **at** (the line where it turned) · **why** (one line) · **evidence** (the query and the
number). The cause field is what makes volume pay: beats that fail in every room are story faults;
beats that fail only in some rooms are casting knowledge.

### 5.2 Claude Looks

**The system never requires a Claude Look.** Subtexture (git-lex, CoPIA, Ravel, Pan) has to run
end to end on open and local models, so no step of the loop may depend on a Claude model reading an
image. Pan's perception stack does the looking, and verdicts read its data by query.

**Looking while we develop is welcome.** When the human wants the Soul Agent to look, it looks:
that is how we find what the Pan data misses, and what it misses becomes a field or a caption-prompt
change, never a permanent look step. Every look writes a `FamiliarLookNote`. A look is never on the
timer and never a step a fork skill prescribes.

The test for any step, looks included: would it still work if the agent were a local model? If
not, it is a dependency to design out. `cosee shortlist` is how the Soul Agent hands the human
something to look at.

---

## 6. Restrictions, and what an agent does instead

| the restriction | what it means in practice | do this instead |
|---|---|---|
| no one-off scripts | no file that runs: no `.py`, no `.sh`, no heredoc program, no template that assembles lines | write the lines by hand into the file; a shell line that reads (`grep -c`, `wc -l`, `sort -u`) is fine; a file that executes is not |
| tooling is `git lex` and `cosee` only | if either cannot answer, that is a feature request | write the ask in the fork report's fourth line; the Soul Agent carries it to the tooling owner |
| no gates in skills | a skill teaches how to write, never how to check | the fork reads its own file once against the Brief and reports doubts; the verdict measures the pictures |
| the loop never requires a Claude Look | no step depends on a Claude model reading an image; the loop must run on open and local models | §5; looking during development is fine when the human wants it (§5.2) |
| skills read-only during a run | a change a fork wants goes in its report | the Soul Agent edits the skill between takes, with the human's word |
| Briefs are documents | never prose inside an Agent call | `git lex create brief`, then pass the id |
| one fire per file, on its own line | a read is idempotent, a fire is not | redirect coquette's output to a file and read the file |

**Why "no gates" is not "no checking."** The nineteen gates matched letters and could not tell a body
from a curtain. They fired on canon phrases, grew exception lists, and taught forks to ignore them;
one take drove its rear views to zero so a geometry check would pass. A reasoning agent reading its
own 120 lines against a Brief found, on one day, a retired outfit in its own brief, nine crop faults,
two dropped garments, and a regex of its own that silently returned zero. The check that works is
the one with the whole text and the whole rule in front of it, and a report rather than an exit code.

---

## 7. Skills, by layer

| layer | skills | teaches |
|---|---|---|
| Soul | `copia-base-portrait-flow-orchestration` (rewritten to §3, about forty lines); `copia-base-create-a-scenario`; a new `copia-base-verdict-by-query` | the loop, the Scenario document, the verdict |
| Fork | one `copia-fork-<scenario-flow>` per Scenario shape (two-selkies-reverse, eros-dance, halfway-down, …) | how to write this flow's lines: the sets, the frozen fields, the register, the pair rules, what goes wrong |
| Worker | `copia-base-krea2-prompting` (the grammar); `copia-base-make-shotlist-<set>` (outfit, reveal, intimate, bare); `copia-base-the-body` | one line's grammar; one set's arc |

A skill gets shorter over time, not longer. A finding goes into the next Brief first; it moves into a
skill only when it has held across several takes and the human agrees it is law.

---

## 8. Where a thing lives

| thing | lives in |
|---|---|
| the story and its acts, and what a room must provide | `Copia/Scenario/` |
| who, where, wearing what, the one change, the prediction, last time's findings | `Copia/Brief/` |
| one attempt: intent, prediction, changed, beats, mechanical facts, verdict | `Copia/ScenarioTake/` |
| the lines as fired, seed, tickets, doubts | `Copia/Shotlist/` (id = set-id = shot file name) |
| a body fact | that `Copia/Being/` document, biomarkers only |
| a room fact, including whether it can be photographed | that `Copia/Place/` document |
| what was fired and when, the timing truth | `.shotlists/IN-FLIGHT.md` |
| batch, floor, how to measure depth | one committed file the timer mirrors; four values, nothing else |
| the evidence a verdict rests on | Pan, reached by query |
| a look, when one happens | `Copia/FamiliarLookNote/` |
| a lesson | where the failure happens: a brief-writing fault goes in the Soul skill's brief step, not in the worker's prompt |
| commentary, history, why a step is the way it is | `Soul/Note/`, never in a skill |

---

## 9. Open decisions

1. **Casting truth.** Shotlist links in the soul graph (clean, typed, sparse before 2026-09-15) or
   the render server's set list (complete, string-parsed)? Recommendation: the graph, and accept that
   rotation is measured from when linking began.
2. **Fork shape default.** One writer of 120 lines, or workers per act? Recommendation: one writer by
   default on the measured cost; the fork skill may fan out when it can say why.
3. **Which tool grows first**, `setsummary` in cosee or `set-facets` as a stored query with
   arguments? Recommendation: the stored query; it is smaller and it is the same door the Soul Agent
   already uses for everything else.
4. **Prediction vocabulary.** Should the Brief's prediction be constrained to the Pan facet enums
   (posture, gaze, orientation, …) so the verdict is always a count? Recommendation: yes, with a free
   line for what the facets cannot express.
5. **Who owns the Pan asks in §4.3.** Not the soul.
