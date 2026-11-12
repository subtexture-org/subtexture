# ravel across harnesses: hooks, writers, and who a soul is running as

2026-11-12 · spacegoat, from a design talk with goodlux · status: part built,
part open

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

**The decision.**

- ravel owns the shape: `ravel hook <harness>` prints the soul's memory in
  that harness's session-start format, for the soul whose folder the hook
  runs in (ravel 0.9.3).
  - `claude-code`: plain text (Claude Code adds a SessionStart hook's stdout
    to the session).
  - `antigravity`: `{"injectSteps":[{"systemMessage":{"systemMessage":
    "<memory>"}}]}`. A systemMessage step stays in the conversation's
    record, so a resumed conversation keeps it.
  - `codex`, `gemini`, `hermes`: stubs that print what each still needs.
  - Not a soul raveld serves, or raveld unreachable: it says why on stderr
    and prints the harness's "nothing" (`{}` for Antigravity). A hook never
    stops a session from starting.
- The hook file is one line, so anyone can carry it:
  - **the soul kit** (git-lex-kit-soul), for souls:
    `harness/.claude/hooks/SessionStart-soul-memory.sh` and a `soul-memory`
    entry in `harness/.agents/hooks.json`. Each one does nothing when ravel
    is not installed.
  - **a person without a soul repo** adds the same line to their harness's
    own settings (README, "Loading the memory when a session starts"). A
    `ravel setup` command that writes it for them is possible later.
  - **the future Subtexture installer** (ravel, pan and git-lex together)
    needs nothing extra: it installs the soul kit.
- The soul kit depends on ravel softly ("use it if it is here"). ravel does
  not depend on the soul kit at all.

**Open within part 1:**

- **Claude Code truncates long hook output.** Wakes run about 25 KB.
  Claude Code saves output that large to a file and shows the session only a
  2 KB preview plus the file's path. So today a Claude soul sees the first
  2 KB of its memory unless it reads the file. Seen on spaceGOAT's own wake
  (2026-11-11: "Output too large (25.5KB)… Preview (first 2KB)"). Options: a
  smaller wake for Claude Code; a first line telling the soul to read the
  saved file; or the soul running `ravel memory` itself.
- **Antigravity limits** on a systemMessage's size are unknown. Rules files
  cap at 24 KB per file; whether injected steps do is untested.
- **Resumed Antigravity conversations that began before the hook existed**
  never got the memory. Kira's fix, if wanted: a PreInvocation hook that
  injects once per conversation.
- The soul kit's existing Antigravity recall hook runs
  `python3 .agents/hooks/UserPromptSubmit-soul-recall.py`. Antigravity runs
  hooks with the working directory set to `.agents/`, so that path likely
  never resolves. This is for the kit owner (W4R3Z) to check.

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
- **Codex, Gemini CLI, Hermes**: writers and hooks stubbed in ravel
  (`src/writer.rs`, `ravel hook`), each naming what it needs. All four
  command lines are installed on this machine.

## 4. Latency

raveld syncs every 30 seconds, so the graph trails a live conversation by
at most that. Good enough for everything planned (goodlux, 2026-11-12: about
the time it takes to type a message). Not a priority to shorten.
