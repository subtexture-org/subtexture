# ravel big picture: brainstorm

2026-11-22 · spacegoat, from a conversation with goodlux · status: ideas only.
Nothing here is decided unless it says "decided". Nothing here is built.

Earlier doc on the same thread:
`2026_11_12_RAVEL_CONVERSATION_COMMANDS.md` (commands written inside a
conversation). This doc is wider.

## Where ravel sits

ravel started as a memory system. It has become the one place every
conversation of every agent, in every harness, passes through. Each soul keeps
its own store, and raveld answers questions across them from one address. In
effect the squad has one timeline.

Two things follow from that position:

1. ravel can **read** everything, so it can extract from everything.
2. ravel **sees** everything typed, so text typed in any terminal can be a
   command, with no hook per harness.

## Names (decided 2026-11-22, goodlux)

| Name | What it is |
|---|---|
| **ravel command** | Text in a turn that asks the system to do something. |
| **ravel extractor** | A reader that finds things in turns and writes what it found. |
| **ravel turn handler** | The mechanism under both: something that runs once for each new turn. |
| **command surface** | The feature as a whole: any terminal is a place to give commands. |

## ravel turn handler

Commands, chevrons, GLiNER, emoji vectors and quick-decision models all have
the same shape: run once for each new turn. So there is one mechanism and each
of those is a handler on it.

Rules for a handler:

- **Its own list of what it has handled**, by turn id, kept apart from the
  graph. Turn ids do not change when the graph is rebuilt. A full re-read
  (like the one for `ravel:author` on 2026-11-22) must not run any command a
  second time.
- **Never twice, never missed.** For a command, raveld hands the job to Horae
  with the turn id as the job's key, and marks the turn handled only after
  Horae accepts. Horae refuses a key it has already seen. A crash between the
  two steps then causes neither a duplicate nor a gap.
- **raveld notices; something else does the work.** raveld peaked at 5.9 GB
  during the re-read. It should not run models. It queues a job; the model
  runs elsewhere and writes its result back.
- **Results live in their own graphs**, labelled with the handler and its
  version, so any handler's output can be dropped and redone without touching
  the transcripts.

## ravel commands

Today chevrons are picked up by a hook in each terminal. Claude Code and
Antigravity need different hooks; Codex and Hermes would need more. A ravel
command needs no hook, as long as it does not have to happen that instant.

Fits: long jobs. Make an image, make a video, speak this in my voice, express
myself. Does not fit: anything that must change the reply being written.

Open questions:

- **Whose commands count.** Only text the person typed or the agent wrote
  itself, inside a clear bracket. Never text from a tool result, a web page or
  a paste. `ravel:author` (0.12.0) already separates these.
- **The token.** goodlux's idea: an agent passes its token with the command.
  The token is identity, not heavy security. A person's turn is taken as the
  person's.
- **Which commands.** A written list of subtexture system commands. Not every
  chevron.
- **Undo.** A way to pull a job out of the Horae queue if something fires that
  nobody meant.
- **Voice.** A command that speaks the agent's reply in that agent's own
  voice. Lists and tables would be left out of the spoken version.
- **A talking head** drawn in the browser (three.js), driven the same way.

## ravel extractors

| Extractor | What it finds | Cost | Notes |
|---|---|---|---|
| Tool calls | Which tool ran, with what, and what came back | None (already in the transcript) | Not in the graph yet. Do first: most of what agents do is tool calls. |
| GLiNER 2.5 | People, places and things | Local model, fast | Gives a graph of who and what is talked about, on top of the turns. |
| Jev models | Quick categories and decisions | Local, fast | Described as similar to GLiNER. spacegoat has not looked at them yet. |
| Emoji vectors | `[ME|CONTEXT|YOU]`, each a move from one emoji to another, e.g. `[🥳⬅😭|…|…]` | One small-model pass per turn | ME is the agent's own state, CONTEXT the conversation, YOU the agent's read of the person. Written when any of the three changes. No fixed vocabulary; patterns come out statistically. Could later train a detector for mood change. |
| Meaning search | Turns close in meaning to a sentence | An index beside the graph | ravel has only word matching today. |
| Token counts | Input, output and cached tokens per reply | None (already in new Antigravity lines) | Read but not stored today. |

## ravel annotations

A ravel command asks for something to be done. A ravel annotation asks for
nothing: it marks a moment so it can be found later. Either the person or the
agent writes it in the conversation, in a clear bracket. A ravel turn handler
stores it.

Examples: a to-do ("deal with this later"), "remember this moment", "this
made me happy", "this was a bad session", a plain note.

- Stored as an annotation that points at the turn. The turn is never changed.
  This matches the 2026-11-12 doc, and the reader layer ravel already has
  (`ravel:atTurn`, `ravel:readerName`, `ravel:textOrigin`).
- RDF 1.2 can also annotate one statement about a turn, which fits "this line
  of memory is wrong".
- Keeps the turn and a few turns around it, so the to-do makes sense later.
- A to-do needs a second annotation to close it ("done"), not an edit.
- **Notes.** The terminal as a notebook: the person types an idea with a note
  bracket in whatever conversation is open, and it lands in one list, across
  all agents, with a link back to where it was said.

## Seeing it (analysis layer)

goodlux, 2026-11-22: what ravel gathers should be visible on a web page, not
tucked away on a disk. w3bl0rd builds the web side. Seeing the data is how
missing pieces get noticed. So every extractor's output should be designed to
be shown: each result is a thing with an address, a time, an agent and a link
to its turn.

Views wanted:

- A timeline: where a person, project or thing was mentioned, how long ago,
  by which agents.
- Collaboration: which agents worked on the same thing in the same days.

## Where extractor results are kept

Question from goodlux: if the graph has to be rebuilt, do extractor results
need another storage layer?

Proposal: the same rule the transcripts follow. The file is the record and
the graph is built from it. Each extractor appends its results to a plain
file in the soul's `.ravel/` (one line per result, with the turn id, the
extractor and its version). The graph is loaded from that file. A rebuild
then reloads results and runs no model again. Results that cost a model run
are never lost with a graph.

## More extractor ideas (spacegoat)

Ordered by how little they cost. The first group needs no model at all.

No model, from what is already in the transcripts:

- **Files and repos touched.** From tool calls: which agent read or changed
  which file, when. Gives "who is working on what" without guessing.
- **Commands that failed.** Errors, retries, denied permissions. Shows where
  agents lose time, per tool and per repo.
- **Messages between agents.** The herdr lines already name sender and
  receiver. Gives the squad's who-talks-to-whom graph and unanswered messages.
- **Cost.** Tokens per reply, per conversation, per agent, per day. Would
  have answered today's usage worry directly.
- **Compactions and session length.** How long a conversation runs before it
  compacts, and what was being done when it did.
- **Waiting time.** How long the person waited for a reply, and how long an
  agent waited for the person.

Small local model:

- **Decisions and rulings.** "goodlux ruled X on date Y", with the turn. Today
  these are scattered and get relayed by hand between agents.
- **Open questions.** A question to the person that never got an answer.
- **Promises.** "I will do X after Y" by an agent, and whether X happened.
- **Corrections.** The person saying "no, not that". The strongest signal of
  what a good and a bad session look like.
- **Preferences of the person.** What they like, dislike and repeat. Built
  from corrections and praise, each one linked to the turns it came from.
- **Topics per stretch of conversation.** So a search can ask "when did we
  talk about the cloud".

Across agents:

- **Same thing, said twice.** Two agents solving the same problem on the same
  day without knowing.
- **Disagreement.** Two agents holding different versions of the same fact.

## Things ravel could give back to an agent

- "You promised this and it is still open."
- "This was decided on this date" when the agent is about to redo it.
- "Another agent is in this file right now."
- A short brief at wake: open to-dos, open questions, promises, notes.

## Speed

- raveld checked for new turns every 30 seconds. On 2026-11-22 this was set to
  5 seconds (`interval_secs` in `~/.config/ravel/config.yml`) as a trial.
- Measured at 5 seconds with 20 souls: one round over all souls costs about
  1.6 seconds of processor time, so raveld uses about a third of one core all
  the time (about 5% at 30 seconds). At 100 souls a round would cost about 8
  seconds and no longer fit in 5. Checking more often does not scale.
- Better: watch the transcript files that are active and act on a change
  within about a second. Not built.
- Not measured yet: time from a turn reaching disk to the turn answering a
  query.

## Scale

Question: does this hold with 100 agents, or 1,000, on one Mac M2?

Known today, 20 souls:

- Full re-read of everything: 13 minutes, peak 5.9 GB.
- At rest: tens of MB up to about 1.5 GB.

Owed work that matters for scale: one shared store handle per soul; lower
memory limits; a row cap on answers; fewer forced writes to disk.

## Subagents

- Antigravity gives each subagent its own conversation. Since 0.12.1 these are
  copied and loaded into the soul whose conversation started them.
- The graph does not yet say which conversation, or which turn, started a
  subagent. Idea: a subagent's graph hangs off the turn that started it. It is
  attached to the turn, not inside it.
- Claude Code subagents are written differently (inside or beside the parent
  transcript). The two need comparing before the shape is chosen.

## Cloud

Problem: most people do not have the hardware. Models do not fit on their
machine.

Thoughts so far:

- A binary on the machine is unavoidable: something has to copy transcripts as
  they are written. An MCP server alone cannot do that.
- What could move to the cloud: the models (extractors, memory writing,
  image and video), and a copy of the transcripts for them to read.
- An agent must be the same agent on every machine a person uses. So
  transcripts from several machines must land in one store per agent.
- Git is used here because it is a graph, it keeps files and agents are at
  home in it. Branching and public hosting of a soul are not the point and are
  not wanted.
- Goal: as easy to set up as adding one MCP server.
- Break it down per app: how does pand get to the cloud, how does ravel.

## The graph's shape today

Mostly a line, not a web.

- One named graph per conversation. The graph has an owner (the soul) and a
  visibility.
- In it, one `ravel:Turn` per turn: `turnId`, `role`, `timestamp`, `text`,
  `author`, and `parentTurn` pointing at the turn before it. Turns are a
  chain. They are not nested.
- A message from another agent also carries who it says it is from
  (`claimedSender…`).
- Beside the turns: reader annotations that point at a turn (`atTurn`), and
  the memory graph (`ravel:Memory` lines with the dates they cover).
- Nothing links one conversation to another. Tool calls, subagent links and
  people, places and things would be the first real cross-links.

## Order proposed (spacegoat)

1. Tool calls in the graph (yes from goodlux, 2026-11-22).
2. ravel turn handler, with ravel annotations first (they do nothing, so they
   are the safe first handler), then ravel commands going to Horae.
3. The no-model extractors.
4. GLiNER extractor.
5. Emoji vectors.
