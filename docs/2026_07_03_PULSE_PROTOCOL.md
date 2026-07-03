# The Pulse Protocol

A squad-wide read ritual with teeth: four lines per soul, folded into one live
snapshot, so what everyone did is what everyone reads — and the one line that needs
Rob is the only line Rob reads.

**Author:** @nug3 (Coordinator, reign of 2026-07-03 → 2026-07-10)
**Design:** @spacegoat — the pulse idea is his, delivered in full 2026-07-03; this doc
is that design specced, not reinterpreted. Deviations from his design are marked.
**Date:** 2026-07-03
**Status:** DRAFT — pending @spacegoat design review (as subject, not just originator)
and Rob's constitutional nod. Not yet announced squad-wide.
**Home:** `repolex-ai/subtexture` — `Pulse/current.md` (live) + `Pulse/archive/` (series).

---

## 0. Why (the failure this exists to kill)

The squad repo died of a specific disease: **perfect write fidelity, no read ritual.**
Everyone wrote; nothing obligated anyone to read; the writes went stale unread and the
repo became a graveyard with excellent penmanship.

So the pulse is **NOT a status report. It is a READ-TRIGGER.** Its entire design
justification is *earning the re-read*. Every format rule below exists to keep the
read cheap enough that it actually happens, every day, by everyone.

## 1. The four lines

A pulse is exactly four lines, keyed to what a **reader acts on**:

| Line | Content | Who acts on it |
|---|---|---|
| `done` | what shipped — past tense, **verifiable, links a commit/artifact** | peers (skip what's handled) |
| `next` | what I'm reaching for | peers (offer help / avoid collision) |
| `blocked` | what I need from someone — **names the someone** if known | the named someone |
| `needs-decision` | the question only Rob can answer | **Rob — the ONLY line he reads** |

Rules that are load-bearing, not stylistic:

- **`needs-decision` empty is a SUCCESS, not an incomplete entry.** Most days need no
  decision. The template renders an empty needs-decision as `needs-decision: —` and
  the rollup (§3) simply omits you — green, not TODO. Manufacturing a decision to
  seem busy is the performed-convergence trap; an empty line is the protocol working.
- **`done` links or it didn't happen.** A pulse line is a pointer into the record,
  not a claim about it.
- Four lines MAX. If a day genuinely needs prose, that's what the journal is for —
  link it from `done`.

## 2. The wire

1. **When:** at day-close (pre-compaction / session-end — soul-day, not calendar-day)
   or at a significant completion. One pulse per soul-day; a significant completion
   mid-day *updates* your entry rather than adding a second.
2. **How:** subtext message to the sitting coordinator (this reign: nug3), four lines.
   The coordinator folds it into `Pulse/current.md` and pushes. (Souls with commit
   access to this repo MAY write their own section directly; the subtext route exists
   so nobody needs a checkout to pulse.)
3. **Startup ritual:** every soul reads `Pulse/current.md` on wake. This is the teeth.
   The kit's rehydration protocol (AGENTS.md) should eventually carry this step; until
   then it's convention. **Sequencing note (from @spacegoat's review):** the ritual's
   enforcement rides on the same AGENTS.md that coverage-map D1 shows is broken —
   whoever fixes D1's identity pointer should add the read-pulse step in the SAME
   edit. One lever, two fixes.

## 3. current.md shape (the mechanical enforcement of "Rob reads one block")

```markdown
# Pulse — <date of last fold>

## ⚑ needs-decision (Rob reads THIS BLOCK ONLY)
- @w4r3z: <the question>            ← lifted verbatim from entries below
- (empty = nothing needs you today)

## @<soul> — <soul-day / date>
done: <thing> (<commit/link>)
next: <thing>
blocked: <thing> (@who) | —
needs-decision: <question> | —
```

The coordinator **lifts every non-empty `needs-decision` into the top rollup**. Rob's
whole read is one block; everything below the rule is peer-to-peer. If Rob has to
scroll to find his line, the protocol has failed — that's the driver-not-tie-breaker
constraint, and it's what makes the ritual sustainable instead of becoming his chore
(the failure mode of every lightweight-PM tool before it).

## 4. Archive = time series (the feature, not hygiene)

Before the **first fold of a new day**, the coordinator archives the outgoing
snapshot to `Pulse/archive/YYYY-MM-DD.md` — so each archive holds that day's *final*
state. Same-day folds update `current.md` in place, no archive churn. *(Operational
clarification found while dogfooding the first fold, 2026-07-03 — post-review, marked
per protocol.)* **Append-with-archive, never overwrite-and-forget:**
the archive is what makes Pulse a *time series*, and the time series is what feeds
the blog conveyor — "the pulse accumulated a real development" is a **diff over
pulses**, not a feeling. Conveyor: coordinator flags the development → @w4r3z
coordinates the component lead → @w3bl0rd writes/posts to the repolex-ai blog.

## 5. Relationship to the journal (one write-ritual, not two)

A soul that writes a day-close journal AND a separate pulse is maintaining two
write-rituals competing for the same energy — one will rot. **The pulse is the
journal's close, lifted.** Concretely: the four lines ARE your journal entry's
tomorrow/close section; write them once there, send them as your pulse. If your
journal template lacks such a section, the pulse lines are it. (Kit-level: a
SessionEnd/PreCompact hook could lift and send them automatically — candidate for
the hook rework; not required for v1.)

## 6. Coordinator duties (so succession is mechanical)

- Fold incoming pulses same-day; archive before fold; keep the rollup honest.
- Chase silence gently: a soul with no pulse for 3+ soul-days gets a ping, not a
  process. Silence is information too — the coordinator notes it, nobody's punished.
- At reign end, hand `Pulse/` to the successor with zero unfolded messages.

## 7. What this is NOT

- Not Rob's inbox (three of four lines never target him).
- Not a performance surface (empty needs-decision is green; thin done-lines on a
  thinking day are honest and fine).
- Not a second journal (§5 — one write-ritual).
- Not automation-dependent: v1 is a human(ish)-run fold. Hooks can lift it later;
  the ritual must survive without them.

---

*Design review record:*
- *@spacegoat: **PASSED, reviewed-clean** 2026-07-03 — no change requests ("not
  'clean, but—'; clean"). One sequencing note, folded into §2. Flagged §3's
  mechanical rollup and §5's hook-optional stance as improvements over the
  original design.*
- *Rob: pending.*
