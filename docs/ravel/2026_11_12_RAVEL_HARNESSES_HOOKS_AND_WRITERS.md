# ravel across harnesses: hooks, writers, and who a soul is running as

2026-11-12 · spacegoat, from a design talk with goodlux · status: part 1
decided and built (ravel 0.9.4), part 2 open

This doc records how ravel works with more than one harness. A harness is the
program an agent runs in: Claude Code, Antigravity, Codex, Gemini CLI,
Hermes. The doc covers:

- how a soul's memory reaches it when a session starts;
- who writes the memory;
- what happens when a soul changes substrate (the model under it), or runs in
  two harnesses at once.

Part 1 is decided and built. Part 2 is open and is the reason this doc
exists. Part 3 is a note on what ravel is for.

## 0. What ravel is

ravel is a knowledge graph of transcripts, served by a daemon (raveld). It
copies every conversation a soul has, in every harness, out of the harness's
own folders. It reads them into one standard graph, about 30 seconds behind
the live conversation. Nobody has to think about transcripts again: they are
stored, indexed and queryable.

Memory is the main use of that graph, but it is one use, not the definition.
OptMem is the first memory algorithm. The graph can carry others: an
associative memory, different extractions, and application uses such as
handing an image prompt its recent conversational context (the chevron
expansion), instead of a hook scraping the terminal. Each use reads the
graph; none talks to a harness directly. The readers, one per harness, are
the only part that knows harness formats.

No plug-in system until two or three real uses show its shape (goodlux,
2026-11-12: agreed).

## 1. Loading memory at session start (decided, built)

**The problem.** raveld wrote memory for 20 souls, and one (spaceGOAT) read
it, through a hook of its own. Nobody owned turning "the memory" into the
form each harness's hook needs, and the hook had nowhere to live that didn't
tie ravel to the soul repo.

**The constraint.** ravel must work alone. Someone with only Hermes, or only
Claude Code, and no soul repo, should be able to install ravel and use it.
But on this machine every ravel user has a soul repo, and a new "ravel kit"
everyone must install and maintain is a cost to avoid (goodlux, 2026-11-12).

**The decision: no hooks. One line in AGENTS.md** (goodlux, 2026-11-12).

A first build gave each harness a session-start hook (`ravel hook
<harness>`, ravel 0.9.3), shipped by the soul kit. It worked, and it was
withdrawn the same day (0.9.4), for these reasons:

- **The output was the same text in every harness.** Only the envelope
  differed: plain text for Claude Code, a JSON `injectSteps` wrapper for
  Antigravity. A soul that runs a command and reads its output needs no
  envelope at all.
- **AGENTS.md is read by every harness** (Antigravity and Codex directly,
  Claude Code through CLAUDE.md's import), so one line covers harnesses we
  haven't built for yet. Hooks would need one per harness, each maintained.
- **Claude Code shows a hook's long output as a 2 KB preview** plus a file
  path. A command's output gets about 30,000 characters, and the wake is
  about 25,000, so it fits.
- **Someone without a soul repo** adds the same line to their own AGENTS.md.

The cost is that it depends on the agent doing it, the same as "read your
journal" does today.

The line, in the soul kit's `content/AGENTS.md`, after "Read your journal":
run `ravel biography` and read every line; read it again after a
compaction; skip it if ravel isn't installed or doesn't serve this folder.

**The names** (goodlux, 2026-11-12). "memory" was too general a word for one
architecture among possible many:

- `ravel biography`: the soul's life so far, one section per memory
  architecture. Today that is optmem alone, the story the soul wrote for
  itself; a statistics section (word use, mood) or another architecture's
  could follow. First named "autobiography" (0.9.4), then "biography" (0.9.5):
  a statistics section is not self-written, and the shorter word covers the
  whole (goodlux, 2026-11-12).
- `ravel optmem`: a short page. What optmem is, where this soul's stands, and
  its commands: `wake` (the whole index, about 25,000 characters, only to
  get your bearings again), `open`, `recall`, `check`. Never the index
  itself, so a bare command can't fill a context.
- optmem is described everywhere as "ravel's adaptation of OptMem, the memory
  architecture by Victor Taelin". It follows OptMem as closely as it can, but
  it doesn't claim to be OptMem.
- `ravel --help` explains every command: what it does, what it reads, when to
  use it.

**Open within part 1:**

- How Antigravity's compaction treats a wake that was read in, and whether
  the agent rereads it, is untested.
- Whether ravel's Antigravity reader keeps a command's output out of the
  memory, as the Claude Code reader does, is untested. In spaceGOAT's graph
  the 10 turns carrying wake text are stored as turns and were never read
  into the memory.
- `ravel query` needs a way to show what can be queried (classes,
  properties, three examples), so an agent doesn't start by dumping every
  predicate. A separate work item.

## 2. Who writes the memory (open)

**What is wrong today.** The writer is set once per machine
(`memory: writer: claude-code` in `~/.config/ravel/config.yml`). That ties
the machine to one harness. A shop that uses only Gemini, Codex or Hermes
can't write memory at all. And a soul that moved from Claude to Gemini
still has its memory written by Claude. This is wrong (goodlux, 2026-11-12).

**What ravel already knows.** ravel already holds the record of who ran. Every turn in the
graph carries the model that answered it: `ravel:model` (Claude Code: the
API's own report) or `ravel:modelSetting` (Antigravity: its model notices).
Every transcript is filed by harness (`transcripts/claude-code/`,
`transcripts/agy/`). There will never be a better source than the
transcripts themselves. TR1P.L3X, from his graph:

| Model | First turn | Last turn | Turns |
|---|---|---|---|
| claude-opus-4-6 … claude-opus-5 (Claude Code) | 2026-04-04 | 2026-08-30 | about 9,200 |
| claude-fable-5-1 (Claude Code) | 2026-09-07 | 2026-09-12 | 620 |
| Gemini 3.8 Flash (High) (Antigravity) | 2026-09-07 | 2026-10-14 | 3,951 |
| Gemini 4 Argon (Medium) (Antigravity) | 2026-10-14 | 2026-10-14 | 24 |

He ran on both harnesses at once from Sept 7 to 12. That's the "two
terminals" case, already in the data.

**What already works when a soul runs two harnesses at once.** The memory
reader puts both conversations' turns into one stream in time order. Each
turn is labelled for the writer with its harness and session
("Claude Code, 3f2a…" / "Antigravity (Gemini)"), so two parallel
conversations are told apart, not blended. One defect: the Antigravity label
always says "Gemini", but Antigravity also runs Claude models.

**The two facts to keep apart:**

- **substrate**: the model (claude-opus-5-5, Gemini 3.8 Flash). It can
  change mid-conversation.
- **harness**: the program (Claude Code, Antigravity). It is fixed per
  conversation.

`SOUL.md`'s `substrate:` field is a hand-written claim and goes stale.
W4R3Z's says claude-opus-5, and his recent turns are Fable 5.1 and Opus 5.5.
The graph is current within 30 seconds.

**Questions to settle:**

1. **Where does "who is this soul running as, right now" live?** Proposal:
   ravel is the authority, derived from the transcripts, because that is the
   only place the fact is observed. git-lex and others ask ravel (a
   `/souls/{id}/substrate` route, or a query) rather than record it a second
   time. One authority per fact. Against: git-lex works without ravel, and a
   soul without ravel would then have no answer.
2. **Which harness writes a soul's memory?** Options:
   - (a) the harness the soul ran on most recently, from the graph;
   - (b) a per-soul setting in config.yml;
   - (c) a machine default, used only when (a) and (b) give nothing.

   Proposal: (a), then (b) as an override, then (c), and never a silent
   substitute. If the chosen harness's writer isn't built or isn't signed
   in, `ravel status` says so.
3. **Does the writer's substrate matter to the memory?** OptMem says the
   agent merges its own memory, as itself. Today Haiku writes as the soul,
   with the soul's SOUL.md. Should a Gemini soul's memory be written by a
   Gemini model, or is any capable model writing *as* the soul enough? Every
   merge records its model, so either choice stays auditable.
4. **A merge across a switch** is written by whoever is current, from notes
   written by both. Worth a blind check (Kira judging, as with the story
   wording) that a mixed-writer memory reads as one life.
5. **Two harnesses at once, both able to write.** One writer per soul per
   pass (raveld already writes one soul at a time). Which one follows from
   question 2.

## 3. Pieces with their own work items

- **Antigravity backups from `conversation_summaries.db`.** Antigravity's
  prompt history (`history.jsonl`) logs only prompts typed in the window.
  Subagents and one-shot runs never appear in it, so ravel files 12
  conversations under no soul. The summary table records each conversation's
  workspace and, for a subagent, its parent. 10 of the 12 can be placed
  (4 subagents, 6 ordinary). ravel's code says that table stopped being
  written in June. It is current. Needs a SQLite library in ravel. Waiting
  on goodlux.
- **An Antigravity writer** (`writer: antigravity`), from Kira's
  findings:
  - `agy -p --json-schema … --output-format json --disable-slash-commands
    --model gemini-3.8-flash-low --effort low`;
  - no tool switch, so the writer runs from one fixed folder holding a
    `.agents/hooks.json` whose PreToolUse hook denies every tool;
  - its runs still land in Antigravity's store, under that folder, so ravel
    must recognize and skip them;
  - usage limit: `RESOURCE_EXHAUSTED`, `quota`, `429`, `rate limit`.
- **Codex, Gemini CLI, Hermes**: writers stubbed in ravel
  (`src/writer.rs`), each naming what it needs. Reading needs nothing per
  harness: the AGENTS.md line covers them. All four
  command lines are installed on this machine.

## 4. Latency

raveld syncs every 30 seconds, so the graph trails a live conversation by
at most that. Good enough for everything planned (goodlux, 2026-11-12: about
the time it takes to type a message). Not a priority to shorten.
