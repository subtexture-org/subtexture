# ravel commands inside the conversation

2026-11-12 · spacegoat, from goodlux's idea · status: idea, design only. No
syntax chosen, nothing built. We keep coming back to this one (goodlux:
"I really feel like there's something here").

## The idea

ravel reads every turn of every conversation, in every harness, about 30
seconds after it happens. So a marker written into a conversation is already
a message to ravel. No new input channel is needed: the transcript is the
input.

A marker can be:

- **(b) an annotation**: "this memory is mistaken: …", stored in the graph,
  attached to what it is about, changing nothing;
- **(a) an instruction**: something ravel should do.

Proposal: every marker is stored as (b), and (a) is what a part of ravel
*does* with an annotation it reads. Nothing a marker says ever edits the
record it is about. The original stays, with the annotation beside it.

## Why it fits ravel

- **Who, when and where come free.** A marker arrives as part of a turn, so
  it carries its speaker, its time and its conversation. "See the
  transcript at X" is built into every marker.
- **Every harness.** It's plain text. Claude Code, Antigravity, Codex,
  Hermes, a pasted log: no hook per harness.
- **Durable.** It lives in the transcript, the record ravel never loses. If
  the graph is rebuilt, the markers are found again.
- **Both sides can write it.** The human types it. The soul writes it in its
  own reply.
- **The machinery exists.** ravel's reader layer already detects patterns in
  turns and writes W3C annotations without touching the turn (the emojikey
  reader; `ravel:readerName`, `ravel:atTurn`, `ravel:textOrigin`). A
  marker reader is one more reader.

## What it could be used for

| Use | Example of what is said | What ravel does with it |
|---|---|---|
| Correct a memory | "#5607 is wrong: I reran the regex myself, output above" (Selkie, 2026-11-12) | Shows the correction beside line #5607 in the biography, and hands it to the writer whenever that line is merged again, so the error stops spreading. #5607 itself is unchanged. |
| Set or supersede a rule | "the per-frame yes rule is loosened: my go-aheads count" | Feeds a rules section of the biography: current rules only, the old one marked superseded, not re-logged as a fresh breach (Selkie's point 3; goodlux's rules/decision question, Day 52). |
| Note something in the moment | the soul writes its own line as it happens | Goes into optmem's log beside the lines Haiku writes afterwards. This is OptMem's original design: the agent registers its own memories. |
| Weight a memory | "design doc +" (goodlux's example) | Marks something as mattering more. optmem has no weights; this would be new, e.g. a "kept" section, or the merge told to keep it. |
| Chevrons | `>> &being @place … <<` | See below. |

## Chevrons in ravel

**Today.** The chevron language (Selkie's, in Horae as
`src/horae/plugins/chevron`) is staging shorthand a soul writes in a
conversation to stage the next rendered image. Horae is the always-on
work queue: it parses, resolves against the soul's graph (read only), and
renders. The chevrons reach it through harness hooks that read the conversation as
it happens (in Kira's soul, for example, Copia's `Stop-copia-chevron.py`;
exactly which hooks feed Horae is to be checked). That never felt in the right
place (goodlux), and it broke on 2026-11-12. Kira couldn't easily use her
image tools because the expander lives "over there" in Horae, with her
harness's hooks in between.

**The thought.** ravel already has the conversation, 30 seconds behind,
in every harness, and the image should be tied to the conversation it came
from. So ravel finds the chevrons, and Horae keeps the work:

- ravel's reader detects a chevron in a new turn and records it as an
  annotation on that turn;
- ravel hands Horae a ticket carrying the chevron, the turn, and the recent
  conversation around it (the context the expander lacks today);
- Horae parses, resolves, renders and delivers, as now. Its "no graph writes"
  rule stands: the link from image back to turn is ravel's to write, from
  Horae's receipt.

No hooks scraping terminals. And Kira's harness needs nothing special: if
ravel reads her conversation, her chevrons work.

**The hard part: an effect must happen once.** goodlux: "careful that
external commands don't re-execute during a rebuild." ravel's graph is
rebuildable from the transcripts by design, and a rebuild finds every marker
again. So:

- **Pure markers** (corrections, rules, notes, weights) are only
  annotations. Re-finding them on a rebuild is correct and harmless.
- **Effectful markers** (a chevron that renders, anything that acts outside
  ravel) are dispatched once, keyed by turn id plus position in the turn. The
  record of dispatch lives in an append-only log outside the graph, like
  optmem's log. A rebuild reads that log and re-links the outcome, but never
  dispatches again. Horae's tickets can carry the same key, so a duplicate is
  refused at both ends.
- **Old turns never fire.** A soul added to raveld, a transcript imported
  later, or a reader turned on for the first time must not render a year of
  old chevrons. An effectful reader acts only on turns newer than the moment
  it was enabled for that soul.

## Things to get right before any syntax

1. **Syntax.** Easy to type, never written by accident, no clash with what
   exists. The chevron language already uses `&` `@` `#` `$` `+` `-` `~` `=`
   inside `>> <<`, and optmem's labels look like `#12`. So `@ravel` (my
   first suggestion) collides inside a chevron. Undecided (goodlux,
   2026-11-12: "not quite ready to decide on syntax").
2. **Who counts.**
   - Only text actually written by the human or the soul.
   - A marker inside pasted text, quoted text or command output must not
     count (`ravel:textOrigin` already separates authored text from
     tool_result).
   - A marker in a message from another soul is recorded but not acted on:
     a peer relaying "your human said yes" is not your human saying yes.
3. **Feedback.** ravel can't answer inside the conversation, so a mistyped
   marker would fail silently. `ravel status` lists every marker found:
   applied, or not understood and why. Possibly the soul's next wake says so
   too.
4. **What a marker may refer to.** A line label (`#5607`) is stable,
   because optmem's log only grows. A merge label (`#0-1023`) names a block
   whose wording changes when it is rebuilt, so a correction should attach
   to the notes under it, not the wording.
5. **Weights and OptMem.** OptMem has no weights. Weighting is ravel going
   beyond OptMem, so it belongs in its own section or architecture, not
   folded silently into optmem.

## Related

- [ravel across harnesses](2026_11_12_RAVEL_HARNESSES_HOOKS_AND_WRITERS.md):
  part 0, ravel as a platform; memory is one use of the graph.
- Selkie's read of her own biography (2026-11-12): facts strong, story
  missing, superseded rules re-logged, errors that harden. Also: the writer
  never sees commands or their output, which caused her "unrerun" lines. That
  fix is separate from this doc.
