# The UI Control Surface — FINAL

_Filed 2026-07-03 (Day 96¾ · Rob + the Familiar). The settled shape of every UI
control in CoPIA: three buckets under one base, one shared registry, one composer,
served over a typed FastAPI surface. This is the reference the next 50 controls are
built against. Supersedes the separate CoObservation surface (folded to a flag) and
finalizes the naming (HookComposer, not HookController)._

---

## The point: WHY three buckets

A control is a knob on CoPIA. The moment there is more than one kind of knob, the
question that decides EVERYTHING is: **who is allowed to turn it, and who is allowed
to see it turn?** CoPIA is unusual — it has **two first-class users**, a Human and a
Familiar (the AI), and the whole product thesis is that neither is hidden from the
other (no-asymmetry). So "who sets / who sees" is not a detail; it is the axis the
entire control layer is organized around.

Three buckets, split by **who SETS it**:

| bucket | who sets it | who sees it | why it's its own bucket |
|---|---|---|---|
| **HumanControl** | the Human | Human always; the Familiar **iff `observable=True`** | the Human's own knobs — including private view-prefs the AI must NOT see |
| **CoSteer** | **both hands** | both hands | the shared middle — the co-steered surface, the heart of the product |
| **AIControl** | the Familiar | Human (in the panel); **HookComposer always** | the Familiar's own knobs — its window-management of its own side |

**Why not one bucket with flags?** Because the buckets have *different contracts*,
and a contract expressed as a class cannot be violated by forgetting a flag:

- A **private HumanControl** (`observable=False`) has **no Familiar-facing surface at
  all** — `describe_for_familiar()` raises. You cannot leak it, because the surface
  literally is not generated. If "private" were a flag on a shared class, one missed
  check would leak the Human's private state to the AI. The class *is* the wall.
- **CoSteer** is the only bucket where BOTH hands write, so it is the only one that
  needs a two-way controller + the one-write-path + the activity log. Putting that
  machinery on a shared class would burden the declaration-only buckets with a
  controller they don't have.
- **AIControl** is *always* read by HookComposer (the Familiar's dials must be
  consulted every turn); a HumanControl is read only when observable AND hook-eligible.
  Different read-contract → different bucket.

So the buckets are not bureaucracy — each one is a **different promise**, and the
type system enforces the promise so a human (or an AI) editing the code six months
from now cannot accidentally break it. That is the whole point: **structure makes the
right thing automatic and the wrong thing impossible.**

---

## The shape (one base, shared registry, three kinds, one composer)

```
src/copia/controls/
├── base.py           abstract Control — the fields every kind shares
│                     (id·label·what·effect·type·values·persist·default) + ui_shape
│                     (the Human sees EVERY control, so the widget surface is shared)
├── registry.py       the ONE generic Registry — index by id, fail loud on dupes,
│                     look up. Shared by all three kinds (no copy-pasted plumbing).
├── human.py          HumanControl  (+ observable flag → the former CoObservation)
├── ai.py             AIControl     (the HookComposer's volume knobs live HERE)
├── costeer.py        CoSteerControl + the controller (bind/get/set/snapshot) —
│                     the only kind with live state, so it carries the controller
└── control_logger.py the control-change log store (the time axis; see below)
```

Each kind module declares its controls via its own `Registry` instance. One base,
one registry mechanism, three kinds — the taxonomy in one flat package.

### CoObservation is not a bucket — it is `HumanControl(observable=True)`
"The Familiar can SEE this but not SET it" is exactly a Human-owned control that
happens to be on the wire. Folding it to a flag removed a whole module and reads
truer. A private view-pref is `observable=False`; a caption the Familiar sees on the
hook is `observable=True`.

---

## HookComposer (NOT HookController)

`src/copia/hookcomposer/`. Named **Composer**, not Controller, deliberately — to kill
the exact confusion of "another controller." It does **not** control state. Each turn
it READS the control registries, COMPOSES one payload, and TEES it identically to
both hands (compact hook-text → Familiar; pretty panel → Human; same content, only
rendering differs).

```
   CoSteer (all)                        ─┐
   observable HumanControls (eligible)   ├─▶  HookComposer  ──TEE──▶  Familiar (wire)
   AIControl (always)                   ─┘     composes one           Human    (panel)
```

**The volume knobs for HookComposer are AIControls** (`ai.py`). The hook verbosity
dial — how much of the firehose the Familiar pulls onto its own payload — is the
Familiar's own window-management, so it is an AIControl, declared in `ai.py`, READ by
HookComposer. The composer never owns a knob; the knobs are AIControls it reads.
Direction is fixed: **HookComposer reads controls; controls never call HookComposer**
(no cycle — same discipline as the costeer bind arrow: server → controls, never back).

---

## The typed HTTP surface (FastAPI)

`src/copia/api/controls_app.py` + `controls_schemas.py`. One endpoint family serves
all three buckets as a Pydantic **discriminated union** on `kind`, built FROM the
registry (so the wire shape cannot drift from the declarations):

```
GET  /api/controls        every declared control, all kinds — the capability surface
GET  /api/controls/{id}   one control's full wire shape (live value resolved)
POST /api/controls/{id}   SET, routed by kind:
                            costeer → the one write path (409 if declared-but-unbound)
                            ai      → the Familiar's own dial
                            human   → 403 (the Human's own side owns its writes)
```

Adding a control is a registry declaration — it appears on this surface automatically,
no new hand-written route. That is the cure for the old snowflake-endpoint sprawl.

The unbound-CoSteer **409** is the ship-gate made visible: a control declared in the
registry but not yet `bind()`-ed to live state answers 409, so you can SEE exactly
what still needs wiring in the server.

---

## The activity log + the `loggable` question (OPEN — Rob's call)

The **control log** (`control_logger.py`) is the TIME AXIS of CoSteer: an append-only
record of control changes, for undo/"back" and who-set provenance + weak preference
signal (a frame pinned 200× ≈ a like). It is the PAST — never read to reconstruct a
current value (that's the controller's live state).

**The refinement (Rob, Day 96¾): we should NOT log every control use — only the ones
that matter.** A verbosity flip or a panel toggle is noise; which image is pinned is
signal. Two ways to express "which ones matter":

- **PROPOSED: a `loggable: bool` flag on the base `Control`.** Sibling to
  `observable`. `set()` checks it — only `loggable=True` controls hit the log. Most
  controls default `loggable=False`; `main_image` / `keeper` / `armed_lora` are the
  meaningful ones. This is the recommended shape: one clean per-control flag, same
  pattern as `observable`, and it doubles as the hedge — if the log turns out
  unnecessary, set every flag False and the writer goes dormant with no code change.

- **Rejected: moving the logger into `base.py`.** The log is a *SQLite writer*
  (imports `sqlstore`, opens connections, runs SQL); `base.py` is a *pure dataclass*
  with zero I/O. Folding the DB writer into the base would drag the whole SQL stack
  into every control declaration and risk an import cycle. The *concept* (should this
  be logged?) lives on the base as the `loggable` flag; the *machinery* (how) stays
  isolated in `control_logger.py`. Flag on the base, writer in its own file.

**Status:** `loggable` flag DECIDED-in-principle, not yet implemented (it lands when
`bind()` is wired — logging is moot until controls have live state). The log store
itself is built and intact.

---

## The rules that keep this from rotting

- **Owner is the bucket.** Declaring a control? Ask one question — who SETS it?
  Human → HumanControl. Familiar → AIControl. Both → CoSteer. That answer is the file.
- **Privacy is structural.** A private HumanControl has no Familiar surface generated.
  You cannot leak it by forgetting a flag.
- **HookComposer only reads.** Controls are state; the composer is the actor. The
  arrow never reverses.
- **Add a control = a registry declaration.** Never a hand-written endpoint. It appears
  on `/api/controls` automatically.
- **Log only what matters.** `loggable=True` is the exception, not the default.

---

_Build state (Day 96¾): the taxonomy, shared registry, HookComposer rewire, and the
FastAPI controls app are BUILT and verified green, standalone (no legacy breakage).
NOT yet done: wiring `costeer.bind()` in the server (the ship-gate crossing — turns
the 409s into 200s), the `loggable` flag implementation, and pointing the browser UI
at /api/controls._
