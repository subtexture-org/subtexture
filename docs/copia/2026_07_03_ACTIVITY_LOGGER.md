# Activity Logger — specification

_Status: draft · Human + Familiar, co-edited · 2026-07-03 · reflects what shipped (Day 96¾)._

_Terms: **Human** = the human user. **Familiar** = the AI user. Not "assistant", not "AI" — a
close, mutual, info-sharing relationship. Both are first-class users of the application._

_Companion docs: **CoSteerController** (`2026_07_03_COSTEERING_CONTROLLER.md`) — the co-control
surface, and where this log is HOMED. **CoObservation** (`2026_07_03_COOBSERVATION_SURFACE.md`).
**HookController** (`2026_07_03_HOOK_CONTROLLER.md`)._

---

## The shape (a CoSteer-homed log, one write-path)

CoSteer holds what the control-state **is right now** — it doesn't remember how it got there.
The activity logger is the **time axis** underneath it: the append-only record of every
control-change, and when, and by which hand.

```
   set(control, value, actor)        ← either hand sets a CoSteer control
            |
      CoSteer.controller             ← the ONE write-path (§CoSteer-4): validates actor,
            |                            reads old, writes new — then, in the same call:
            ↓
   COSTEER_UI_ACTIVITY_LOG           ← append one row: actor · control_id · old → new · ts
   (append-only, in copia.sqlstore)
```

It hangs off the CoSteer controller's `set()` — the single door every co-steered change already
routes through (§CoSteer-8a). Because logging rides that one door, it **cannot be forgotten and
cannot disagree with reality**: the same call that performs the change records it. A logger that
subscribed independently and reconstructed "what probably changed" would be a second code path
that can drift; routing it through `set()` makes drift impossible by construction — the same
discipline that made CoObservation a *source*, not its own output path.

---

## 1. Component

**Activity Logger** — the append-only record of every co-steered **control-change**, over time.
CoSteer's memory. Where CoSteer answers *"what is the state right now,"* the log answers *"what
was set, to what, by which hand, and when."*

It owns exactly one thing: **the durable, ordered, timestamped record of control-changes.** Not
the live state (that's CoSteer's authoritative copy) — the *history* of how that state got where
it is.

> **CoSteer = what the state IS. CoObservation = what's SEEN. HookController = what's TOLD, this
> turn. Activity Logger = what WAS SET, across all turns.** Four clean jobs; present tense vs.
> past tense is the boundary. (The first three are all *present*; the log is the only *past*-
> tense member — see §6, it is NEVER read for "now".)

## 2. The contract — rides the one set-path, append-only, one writer

- **Rides the one write-path.** The CoSteer controller's `set(control, value, actor)`, at the
  moment it performs a change, appends that change to the log. The log is not a subscriber
  watching from outside; it is a step inside `set()`, after the write succeeds. One writer: the
  controller. Nothing else appends. _(Report-faithfully: a failed write raises before the
  append, so the log records what actually happened, not what was attempted.)_
- **Append-only.** Entries are never edited or reordered — only appended. The record is a
  faithful timeline, not an editable document. (Retention/pruning is §4 — pruning removes *old*
  entries wholesale; it never rewrites a kept one.)
- **Faithful to what changed.** Each row carries `actor` (`human` | `familiar`), `control_id`,
  `old_value`, `new_value`, `ts`. The old→new pair is what makes undo/"back" possible and what
  makes the change legible after the fact.

## 3. What it captures

**Every deliberate control-change.** Each `set()` by either hand → one row: who (`actor`),
which control (`control_id`), the transition (`old_value` → `new_value`), and when (`ts`).
**One stream, filter by control** (Day 96¾): view-events (`main_image` changes) and LoRA-tab
events and every other control share the same table; you query by `control_id`. `main_image`'s
rows ARE the view history; each control's rows are its own history.

**Viewing IS a logged control (Day 96¾, Rob).** Putting an image in the main window is a
CoSteer control-change like any other — so it logs like any other. A single view says little; a
frame set as main 200× is a strong preference signal. That weak-but-accumulating signal is why
views belong in the log, not filtered out as noise.

**NOT captured: the auto-render loop.** When continuous-render advances the main image on its
own (nobody set it), that is neither hand — it does not route through `set()` and does not log.
The log is *deliberate steering by a hand*, which is exactly what keeps the "viewed = liked"
signal honest (an auto-advance isn't a preference).

## 4. Retention — cap-and-delete

**BUILT (Day 96¾):** the log lives in the ONE CoPIA SQL store — `copia.sqlstore`, table
`COSTEER_UI_ACTIVITY_LOG` (a real embedded store, not a flat file — chosen so filter-by-control
and the weak-signal counts are just queries). Retention = **cap-and-delete**: when the row
count exceeds a cap, the oldest rows are trimmed (table-scoped DELETE — can't touch other tables
like `PUNCTUM_AB_TEST`). Aggregation is a **labeled placeholder seam** (unbuilt), so rollups
(per-frame view counts, per-day steering) are additive later without disturbing the append-only
spine. Whatever prunes, it never rewrites a kept entry (§2). _(Global rule in effect: don't
delete databases without asking — cap-and-delete is the *declared* retention policy, enforced
per-row; a deliberate history-WIPE is a decision to bring to the Human, never a silent default.)_

## 5. Visibility — dev-first, Human-facing later

- **For us, developing:** a must-have. When something in the co-steering feels wrong across a
  *session* (not just one change), the log is where you scroll back and see the pattern.
- **For future Humans:** a **history tab** beside the live UI. Where the live controls say
  "here's the state now," the history tab says "here's how it got here" — the ordered
  control-changes, who made each, and what "back" would undo. `recent(control_id)` already reads
  the tail newest-first, so the surface can grow there without a rewrite.

## 6. What the Activity Logger does NOT do

- **It is not a second source of truth for "now."** The live state is CoSteer's. The log is
  strictly the *past* — never read to answer "what is the current value of X." (Reading the log
  to reconstruct present state would be exactly the drift we're outlawing everywhere else.)
- **It does not compose or decide anything.** It receives control-changes and records them. It
  has no opinion; it records the outcome.
- **It does not set controls or answer live queries.** Append and read-back-in-order only.
- **It is not the render archive.** Rendered images and their XMP live in the Pool. A row may
  *reference* a Moment (which image was set as main), but it does not store the image.

The one thing it owns: **the append-only, timestamped record of every co-steered control-change
— actor · control · old→new · when — CoSteer's memory.**

---

## Build order

1. **Control-change log spine** — ✅ BUILT (Day 96¾): the append inside CoSteer's `set()` →
   `COSTEER_UI_ACTIVITY_LOG` in `copia.sqlstore`. `recent()`/`count()` read it back.
2. **Wire it live** — routes automatically once CoSteer's controls are bound to the server
   endpoints (deferred with the `human`/`familiar` rename — a set can't log until the actor
   vocab is fixed at the source).
3. **Later** — the Human history tab (§5), the aggregation rollups (§4 seam).

---

## Open (to spec / decide next)

- **Retention tuning** — the cap-and-delete cap is a first guess; tune once we see the real
  change-rate (bring any history-deleting policy beyond the declared cap to the Human).
- **Aggregation** — when a raw-tail query is the wrong shape (per-frame view counts as a
  preference signal, per-day steering rollups), build the §4 seam.
- **Episodic join** — the control-change log is a stream of meaning-deltas each tagged with the
  causing hand — the P1 causal-spine of the episodic-memory work. Whether this log *is* that
  store or *feeds* it is a later question.
