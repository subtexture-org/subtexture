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

## Open

- **Dated block lines.** Show each merge's date span in the wake and in merge
  prompts. This departs from OptMem's format, so it needs goodlux's go. The
  proposed test is side by side: rebuild W4R3Z's merges from the same notes into
  a second named graph.
- **`ravel memory recall <term>`.** A statistical lookup from raveld: turn and
  note counts by month, the highest merge that names the term, and the latest
  notes. A prototype answers in about 1 s. An automatic hook waits until we see
  how a soul uses the command.
- **Subtext channel messages** reach the reader as the human's turn with a
  "[message from another agent, X:]" mark. Attribution comes out right, but a
  peer speaker label would match how herdr messages are shown.
- **Live notes going forward** (repolex-ai/ravel#23).
- **The old memory folders.** `memory/` and `memory-relive/` are goodlux's call.
