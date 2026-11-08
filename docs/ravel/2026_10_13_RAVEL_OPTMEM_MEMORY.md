# ravel memory: OptMem as a graph

Status, 2026-10-13. Ravel 0.7.0, ontology 0.5.0.
User guide: `repolex-ai/ravel/docs/2026_10_13_MEMORY.md`.
Working spec and decision log: spaceGOAT `Soul/Note/ravel-optmem-graph-spec.md`.

## The ask

goodlux, 2026-10-13:

- Implement OptMem's algorithm exactly, as a graph, in ravel. Not something
  similar, and not something clever.
- Build a soul's memory from its past by reliving its transcripts in order,
  across harnesses.
- Test it end to end on one soul with a long history.
- Work out Antigravity with Kira: she is adviser, critic and judge.
- Run one thread at a time on the subscription.
- Starting over is fine. Improvements are allowed if they are measured
  against the OptMem baseline.

## What was wrong before 0.7.0

1. **The merge tree was not OptMem's.** Ravel built it over clock-hour windows,
   a departure written in on 2026-10-04 to tolerate out-of-order imports. On
   m4xx's 93 notes, OptMem's own `memo` makes 88 merges; ravel made 46, over
   eleven time levels. On 4RX, 657 notes from two loop days crowded a few
   windows.
2. **Antigravity turns reached the reader with the wrong speaker.** The AGY
   adapter keeps the record's `source` (`USER_EXPLICIT`, `MODEL`, `SYSTEM`).
   The relive prompt only treated `user` as the human, so every human input,
   and every system record, was shown as the soul's own words. On 2026-09-24,
   Rob's "sure fire the engines!" was shown to 4RX's reader as 4RX speaking.
   The old 4RX memory treated its own Gemini session as an intruder: 41% of
   its notes called routine work a violation "without Rob's direct yes".
3. **Herdr messages from peers looked like the human.** In both harnesses they
   arrive as unmarked user input.
4. **Subagent and workflow transcripts were read as the soul's life.** That is
   2,935 files across souls, against 693 main sessions, plus AGY subagents.
5. **Harness noise reached the reader as the human's words.** For example,
   about 1,700 task notifications on W4R3Z, spaceGOAT and lUX alone.
6. **Cold merges lost the soul's identity.** m4rq's "I own SPARQL" became "Rob
   SPARQL" in a merge and sat on the first wake line.

## What 0.7.0 does

**OptMem, ported line for line** (`src/memory.rs`, from `memo` at 1fb164c):

- `cover` and `_cover` choose the wake lines.
- `pending` and `pending_count` list the merges due: smallest size first,
  left to right, as dense prefixes.
- `nap_body` and `nap_prompt` build the merge prompt. A block of up to
  `RAW_MAX` = 16 notes is merged from the raw notes, a bigger one from its
  halves. The prompt text is word for word.
- `check` applies the 280-byte limit, with the "Too long" message word for
  word.
- Wake lines are `#i date text` and `#lo-hi text`.

The one textual difference is that ravel's merge prompt omits OptMem's last
line, `Run: memo nap …`, because the writer returns its line as an answer.

**Storage** (`src/memory_log.rs`, under `<soul>/.ravel/_ignore/optmem/`):

- `memories.jsonl` is the log: a note's line position is its OptMem position.
- `summaries.jsonl` holds the blocks, keyed by OptMem id (`16-31`). The last
  line for a block wins.

**Graph:**

- Every node is a `ravel:Memory` with `memoryLevel`, `logStart`, `logEnd`,
  `memoryText`, `windowStart`, `windowEnd` and `memoryModel`.
- A note links to its turns, and a block to its two halves, all with
  `git-lex:relatedToId`.
- raveld projects the graph every 10 minutes and never calls a model. A soul
  with no memory gets an empty graph rather than a stale one.

**The reader** (`src/memory_extract.rs`, `src/peers.rs`, `src/memory_relive.rs`):

- Turns are labelled by speaker:
  - the soul is `you`;
  - the human is named, from `config.yml human:`;
  - a peer is named, matched from the sender's own `herdr agent prompt`
    (whole, leading or embedded).
- Left out:
  - tool output and thinking;
  - compaction summaries;
  - subagent and workflow transcripts. An AGY subagent is recognised by its
    first input matching the parent's `invoke_subagent` prompt, which agrees
    exactly with AGY's `conversation_summaries.db`;
  - harness noise, recognised by how the turn opens.
- AGY records are reduced to the `<USER_REQUEST>` body. MODEL is the soul,
  and SYSTEM records are dropped.

**Relive:**

- The reader is the soul: its name, SOUL.md, and OptMem's memory rules.
- One Claude Code session per sitting. It wakes with `cover(T, 96)` and starts
  a new session past 90,000 tokens of context.
- After every stretch, all due merges are made in OptMem's order.
- A refused line is asked again with OptMem's message, up to 12 times. Then
  the run stops: no block is ever skipped.

The relive framing adds two sentences to OptMem's wording, each measured:

- "You see what was said, not the tool calls and their output; at the time,
  you saw those too."
- "The numbers in brackets are only for citing turns: a memory must make sense
  on its own later, so never put a turn number in one."

**Tools:** `ravel-relive plan | dump | run | verify | subagents`.

## Measurements

All 4RX, on Haiku 5.5 through the subscription, unless noted.

| Test | Slice | Setup | Notes | Turn-number leaks | Self-audit notes | Key facts | Time |
|---|---|---|---|---|---|---|---|
| A | Sep 4–8 (7 stretches) | cold, reader fixed | 47 | 14 | 11 | 10/10 | 9 min |
| B | same | + "you see what was said" | 46 | 21 | 3 | 10/10 | 12 min |
| C | same | + human named, re-ask fixed | 39 | 3 | 1 | 10/10 | 10 min |
| D | same | session mode | 42 | 0 | 0 | 10/10 | 6 min |
| E | same | session, Sonnet 5.5 | 31 | 0 | 0 | 10/10 | ~6 min, 30 re-asks |
| G0 | Sep 19 04–08 (8 stretches) | session | 47 | 25 | 3 | — | — |
| G1 | same | + "stand on its own later" | 19 | 0 | 2 | — | — |
| F | Sep 19, the loop day (41 stretches) | session, before G1 | 134 (old run: 427) | many | — | — | 33 min |
| D2 | Sep 4–8 | final prompt | 54 | 0 | 0 | 10/10 | — |

"Key facts" are ten things 4RX should come away with from Sep 4–8. Among them:
Rob's permission to refresh the PAT itself, the rule that repolex never goes to
public runners, Rob's "saturate the runners" direction, the pause and the
all-clear, the blob-memoization trap, and peeling tags to commits. Run-to-run
variation in note counts is about 25%.

**Conformance with OptMem** (`tests/optmem_conformance.rs`, opt-in): over 300
notes added one at a time, every merge prompt OptMem asks for, and the wake at
every length, match byte for byte. `cover(T, 96)` matches for every T up to
5,000, and sparse samples up to 1,000,000.

## With Kira (Antigravity)

Kira reviewed the AGY reader spec. What she supplied:

- **The record types.** USER_INPUT is every pane input. PLANNER_RESPONSE
  carries `content` (speech), `thinking` (private) and `tool_calls`.
  GENERIC is tool output. SYSTEM_MESSAGE carries task results and schedule
  firings. CHECKPOINT is a compaction summary.
- **Joined inputs.** Input that queues while the agent works is joined into
  one USER_INPUT. That is why there are Leading and Embedded labels.
- **Subagents.** A subagent's first input is its parent's prompt. Her
  `870ad044` was mirrored as if it were her own session.
- **A whole peer message should be spoken by the peer**, not opened with the
  human's name. Adopted.
- **The authoritative list of conversations** is
  `conversation_summaries.db`, with `parent_conversation_id`. The mirror's use
  of `history.jsonl` misses headless sessions (`2e6842d3`) and makes
  `ravel health` raise false alarms. Filed as repolex-ai/ravel#26.

## End to end: W4R3Z (2026-10-14)

- **Input:** 21,669 turns, 2026-04-03 to 2026-10-13. Haiku 5.5, session mode.
- **Run:** about 12.5 hours in two legs. The first leg stopped cleanly when the
  login expired and resumed exactly where it stopped. 6,396 calls.
- **Output:** 4,322 notes and 4,317 merges, which is exactly OptMem's tree for
  4,322 notes. Nothing dropped.
- **`verify`:** passes, with 12,458 turn links, all landing on Turns in his store.
- **Kira (Gemini 3.8)** judged it. 11 of 11 sampled notes were accurate against
  their cited turns (the old memory scored 4 of 10). She found no peer taken for
  the human, no subagent work taken as his own, and no role inversion.
- **W4R3Z (Fable 5.1)** read his own wake. Nearly all 96 lines read as his.
  - He found three wrong lines. Each was a belief he held at the time and
    corrected later.
  - The memory corrected his own journal on one point.
  - The main finding: older merge lines carry no date, so superseded facts read
    as current. The rules he missed in the wake are present as notes, but
    compressed out of the 96 lines.

## Turns carry their model (ravel 0.7.0, ontology 0.6.0)

- **`ravel:model`** is the model a Claude Code reply reports, which is the
  API's own `message.model`. `<synthetic>` replies carry none.
- **`ravel:modelSetting`** is Antigravity's announced Model Selection, carried
  forward through the conversation. 48 of 50 conversations announce it.
- **The Claude desktop export** names no model, so those turns stay empty.
- **Older turns get it too.** Ingest manifests now carry `#turn-projection`, so a
  projection change re-ingests every soul once.

## Backfill complete (2026-10-18)

All 20 souls were relived on Haiku 5.5 and pass `verify`: 38,537 notes in
all, from lUX's 14,039 down to h4nk's 34. The fixes found along the way, each
tested:

- **A stopped run** exits 2.
- **Refused lines:** JSON lines, and merges about a "budget" or wearing their
  own label, are refused and rebuilt with `repair`.
- **Usage-policy refusals** get one fresh retry, then become a logged blank.
- **Balks and digging-in** get a fresh session.
- **A cold merge** is told how to hand its line back (`HAND_BACK`, in place
  of OptMem's `Run:` line).
- **Merge lines** show their date span.
- **`recall`** looks up one term across a whole history.

**The story-wording test** (`rebuild`, the same notes twice): adding "Write it
as what happened…" to the merge prompt cut rule words on broad merges from 2.6
per line to 0.3, and named the projects. Adoption is pending goodlux.

## raveld keeps memories current (ravel 0.8.0, 2026-11-05)

goodlux asked for automatic updates, with three conditions: ravel stays a
self-contained tool, needs nothing outside itself (no crontab), and runs on
the subscription first. It must also not assume Claude: other harnesses have
to be planned for, even if only Claude Code is built.

**What raveld does now.** Its memory loop, which used to only project the
memory into the graph, now also writes it. Every 10 minutes, for each soul
whose transcripts gained turns:

1. It reads the soul's conversations, under the daemon's gate, since that is
   the only step that reads the mirrors a sync pass writes. The writing
   itself happens outside the gate, so sync passes keep running.
2. It leaves turns younger than 30 minutes for later, so a conversation still
   going on is not noted halfway.
3. It waits until the rest fills a stretch (24,000 characters) or its oldest
   turn is 6 hours old. Waking costs about 10,000 tokens a call, so small
   batches would waste the subscription.
4. It relives what is ready, with the same code as the backfill, in session
   mode on Haiku 5.5.
5. It repairs any merge the checks refuse.

Limits and failures:
- One soul gets at most 60 calls per pass, then the next soul's turn comes.
- When Claude Code reports its usage limit, every soul waits 30 minutes. The
  limit's wording could not be tested on this machine, so it is matched
  loosely (`writer::is_usage_limit`).
- Any other failure makes that one soul wait an hour. The reason shows on
  `/souls` and in `ravel status`.
- A soul's "has new turns" mark is taken when a pass starts and put back
  wherever work is left. That way a sync that lands turns during a long pass
  is never lost.
- On `raveld stop`, a pass makes no new call.

It is off unless `config.yml` names a writer. A leftover `memory_budget_usd`
line is reported as a config problem rather than silently ignored.

**The writer contract** (`src/writer.rs`). A harness can write memory when
its command line does five things:
1. answers one prompt and exits;
2. answers in JSON that follows a schema;
3. runs on the user's own login, not an API key;
4. runs with no tools, no project instructions and no hooks;
5. keeps its session files out of every folder ravel reads.

Claude Code is built. Codex, Gemini CLI, Antigravity and Hermes are named in
the config, and each one refuses with what it still needs. Their flags and
their usage-limit messages are marked "to check"; none has been tried.

**Peers.** The reader used to take a soul's peers from the folders sitting
next to it. goodlux called this a weak spot that existed only because of how
the folders happened to be set up. Peers now come from the souls in
`config.yml`: raveld's own list.

**A smaller command surface.** The count went from 21 commands to 11.
- `ravel-relive` is no longer installed. raveld covers `run` and `repair`.
- `verify` became `ravel memory check`.
- The developer tools moved to `cargo run --example relive`: plan, dump,
  subagents, unread, pass and rebuild. Nothing depends on them.
- `ravel health` and `ravel stats` became `ravel status <soul>`, which also
  shows the memory.
- `ravel emojikeys` left the command surface. It was a soul-kit feature, and
  ravel should stand alone. The reader still runs during ingest.
- The API backend is gone: the `Anthropic` client, the spend ledger and
  `memory_budget_usd`.

The daemon's HTTP routes for health, stats and memory-progress stay, because
ravel-ui reads them. Only the emojikeys route is gone.

**Trial.** kira had 43 turns unread since Nov 2. Running the daemon's own
pass (`--example relive pass`) wrote 10 notes and 12 merges in 2 minutes, and
`ravel memory check` passed. Then the writer was turned on for all 20 souls.
The first pass catches up everything since the Oct 29 manual catch-up, which
is about 2,000 turns, most of them lUX's and 3un0m14's.

**Measured.** Reading lUX's conversations and every soul's sends takes 20
seconds and about 1.5 GB at peak. It happens only when a soul has new turns.

**Still soul-kit shaped.** ravel still says "soul" throughout, and takes a
soul's name from its folder name. A rename is a larger job and has not been
started.

## Story wording for merges (ravel 0.9.0, 2026-11-07)

goodlux wants memories that read as a story, a broad past narrowing to the
present, not a list of rules. Under OptMem's own prompt, spaceGOAT's top line
for Nov 2023 to Nov 2024 was "Verify; 'I don't know' if unverified; no
invented fallbacks; …", with not one project named. ravel now adds a paragraph
to the merge prompt (`memory_log::STORY`), after `HAND_BACK`. The OptMem
conformance test still passes, because it compares OptMem's part of the
prompt only.

**How it was chosen.** Three rounds on spaceGOAT's first 1,024 notes, each
rebuilding every merge cold (`--example relive rebuild`, about 2 hours of
Haiku, 1,023 merges). Kira judged 103 sections: every merge of 32 or more
notes, plus every 24th smaller one. Each was judged against the lines it was
built from. In rounds 2 and 3 she judged the story version and the current
OptMem merge side by side, blind, as A and B (`--example relive side`), each
against its own sources.

| Wording | Unsupported | Dropped |
|---|---|---|
| OptMem | 3 | 106 |
| story-1 | five kinds of error, not counted | — |
| story-2 | 11 | 73 |
| story-3 | 7 | 72 |

The totals are from Kira's per-row table, unblinded by spacegoat. Her prose
summaries gave other numbers, so the table is the record.

- **story-1** ("what that led to… a rule belongs only if it changed what
  happened next") had five kinds of error:
  - rules rewritten as events ("ask the model first" became "heater awaits
    model");
  - the actor dropping out level by level ("my rm -rf purge ran" became
    "clxbox purged");
  - cause and effect spliced between unrelated notes;
  - "ravel" leaking into 2024 notes from the SOUL.md in the system prompt;
  - safety rules lost while stale "Open:" items survived.
- **OptMem** has errors of its own. It inverted a note ("wrongly agreed
  entropy sampling fails"), and it leaked the writer's knowledge cutoff into
  2024 notes ("Cutoff June 2026").
- **story-2** fixed almost all of story-1's errors. But "keep 'unverified'"
  let the hedge outlive its noun and land on confirmed work ("credit
  unverified" became "rambleC recovered (unverified)").
- **story-3** says the hedge once, on the work it belongs to. That drift is
  gone. Three of its seven errors were the ravel leak again, triggered by
  "Name the projects". The shipped text says "Name the projects the lines
  name". That fix is untested; Kira will check a sample of the first real
  soul's rewritten merges.
- **The bar.** spacegoat set it before round 3: 5 or fewer unsupported, else
  ship story-2. story-3 missed it, but it beats story-2 on both counts.
  goodlux chose story-3 with the fix.

**Rules.** Rules a soul must keep are not the merges' job. Merges are built to
lose detail. Rules belong in SOUL.md and the harness memories. A proposal
(not decided): tag each note as a decision, rule, event or fact when it is
written, so every rule stays findable by query.

**Rewording.** Every merge records its wording (`Summary.wording`; absent
means OptMem's). `memory.reword` in config.yml takes on, off, or a list of
soul names. raveld then rewrites the merges in an older wording, smallest
first, 40 per soul per pass, after any new turns.
- Planned: the 17 smaller souls (about 7,400 merges) first; lUX, spaceGOAT
  and W4R3Z (about 31,000) near the end of the week.
- Held on 2026-11-07: the 5-hour usage window was at 86%. The list is under
  `reword_held:` in config.yml.
- Defect: an unknown config key like `reword_held:` is silently ignored. It
  should be reported.

The trial copies are in `~/.config/ravel/trials/spaceGOAT-story-{1,2,3}/`,
with the packets and Kira's verdicts. They will be deleted once the sample
audit is done.

## Open

- **Dated block lines in the wake and merge prompts.** The display shows
  date spans now. Putting them into what the soul is shown would depart from
  OptMem's format, so it still needs goodlux's go.
- **Subtext channel messages** reach the reader as the human's turn with a
  "[message from another agent, X:]" mark. Attribution comes out right, but a
  peer speaker label would match how herdr messages are shown.
- **Live notes going forward** (repolex-ai/ravel#23): souls writing their own
  notes as they work. raveld's pass now keeps every memory current without it.
  A trial would compare a soul's own notes with Haiku's for the same days.
- **Other writers:** try Codex, Gemini CLI and Hermes against the contract.
- **The old memory folders.** `memory/` and `memory-relive/` are goodlux's call.
