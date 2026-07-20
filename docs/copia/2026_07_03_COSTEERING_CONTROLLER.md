# CoSteerController — specification

_Status: draft · Human + Familiar, co-edited · 2026-07-03_

_Terms: **Human** = the human user (steers through the UI). **Familiar** = the AI user
(steers through the Familiar interface, §5). Not "assistant", not "AI" — a close, mutual,
info-sharing relationship. Both are first-class users of the application._

---

## 1. Component

**CoSteerController** — the underlying component that holds the state of every UI control in
CoPIA. Not a UI, not a panel. A single in-code surface through which **both the Human and the
Familiar read and set those controls — through the exact same interface.**

This is its whole focus: **the state of the UI controls.** Not the hooks, not which rendered
images the Familiar can see, not the render pipeline — those are other components' jobs. This
component answers one question, and it answers it completely:

> **What can you do with CoPIA?** — The answer is this code. The set of controls declared
> here IS the application's capability surface. Nothing you can do to CoPIA lives outside it.

## 2. Purpose — one interface, two hands, no asymmetry

The point of the component is to **standardize the interface so the Human and the Familiar
have identical control and identical visibility.** One agreed meeting place where we settle
what the controls are and what they can and can't do.

- **No asymmetry of power.** Nothing the Familiar can do that the Human can't, and nothing
  the Human can do that the Familiar can't. The same controls, the same capabilities, the
  same limitations, reached through the same interface.
- **Shared visibility.** Both hands see the current state of every control — one
  authoritative copy, not two views that happen to agree.
- **An agreed contract.** The controls, their capabilities, and their limitations are agreed
  *here*. This is where "what CoPIA does" is defined, once, for both of us.

It is the *control* twin of the shared window: the window is what we both **see**; the
controller is what we both **touch** — and touch identically.

_No-asymmetry is about the **interface**, not the underlying capability._ A control's
mechanism might technically allow more (e.g. SAM3 could expose a single region), but if we
choose to register it as **all-or-nothing**, then that IS the control — the same for both
hands. We decide the granularity of a co-steered control *here, together*; neither hand gets a
richer version by reaching around the registry. Simpler is often the right call (SAM3 regions:
on/off, not per-region), and "the control is what's registered" is what keeps it symmetric._

## 3. State (two-way binding)

The controller is stateful by design: it holds everything currently live on the UI controls.

- A value changes **in the controller** (either hand sets it) → propagates to the UI.
- A value changes **in the UI** → updates the state in the controller.

One authoritative copy of the live control-state, bound both ways. The UI never holds a value
the controller doesn't know about, and vice versa. (Persistence — which values survive a
restart, where they're stored — is its own section, later.)

## 4. Inputs / Outputs

**Inputs** — a set request for one control, from either hand:
- **From the Human:** a UI control interaction — clicking a toggle, choosing a mode.
- **From the Familiar:** a set request through the Familiar interface (§5).
- **Registration:** a control declaring itself — name, type, allowed values, documentation
  for the AI user, its set-verb (§6), persistence.

**Outputs**
- **UI controls** — the controls rendered for the Human, driven from the declared registry
  (the UI is a view of the controller, not a parallel definition).
- **Current control-state** — the value of any control, or the whole set as one object. This
  is what any other component (e.g. whatever shapes the hook) reads. CoSteer *provides* the
  state; it does not decide how the state gets used elsewhere.
- **Activity log** — a record of steering events: which control changed, to what, by which
  hand. The steering history of the session.

## 5. The Familiar interface — the same interface, documented for the AI user

The Human and the Familiar use the **same interface to the same controls.** The only
difference is surface: the Human's is rendered as UI; the Familiar's is a self-describing
control surface. Same controls, same set operations, same limits underneath.

For each control, the Familiar can read — without leaving the interface, without reading
source:

- **what it is** — one line, plain.
- **what setting it does** — the effect, including its effect on the UI the Human sees.
- **its allowed values / range** — so an invalid value is never set.
- **its current value.**
- **how to set it** — the exact call, and its set-verb (§6).

The governing image: *the Familiar has never used this app before and wants to co-steer it
with the Human.* No source-reading, no data-spelunking, no probing endpoints. The test: the
Familiar can operate any control correctly **from the interface alone.** If a control needs
code-reading to operate, it is under-documented — not done.

_(Concrete surface — MCP wrapper vs. something lighter — is open. What is NOT open: the
Familiar gets a first-class, self-describing interface, not "go read the code.")_

## 6. Every control is settable — the set-verb, not a permission fence

Every control here is settable by either hand. That is the point — a permission split would
contradict the no-asymmetry contract (§2), and the Familiar already commands the full render
space through the direct pathways, so there is nothing coherent to gate.

There is therefore **no settable-vs-observable split.** What survives is the **set-verb** —
*how* you put a control into a state — which the registry carries so the "how to set it"
line (§5) is precise:

- **toggle / value** — set = write the value. _(co-seeing on/off, continuous-render on/off.)_
- **selection** — set = choose from a set. _(current main image, keeper, armed LoRA.)_
- **produced by an action** — set = *do the thing*, the value follows. _(last rendered image:
  you don't write it, you render; it updates.)_

Documentation, not a fence: it tells the Familiar the correct verb, never whether it's
allowed.

## 7. Control inventory (the controls to consolidate)

_First pass — Human-seeded, Familiar to extend/verify against the code._

| Control | What it is | Today |
|---|---|---|
| **Continuous render mode** | on/off — whether CoPIA keeps rendering each turn | mode/observer state |
| **Co-seeing** | on/off — the co-view button (its *effect* on the hook is another component's concern; here it's just a toggle whose state we hold) | `.coview_enabled.json`, `/api/coview-enabled` |
| **LoRA controls** | the armed LoRA stack (which adapters, weights) | `.armed_lora.json` |
| **Liking / steering** | preference + steer capture on a frame | current setup (reuse TBD) |
| **Chip states** | each Echo chip's current pick — which image, which caption | UI-local today |
| **Current main image** | the last-selected image (the shared-window pinned frame) | `.viewing.json`, `/api/viewing` |
| **Last rendered image** | the most recent render output | derivable / gallery tail |
| **Panel / UI layout** | which panels are open (e.g. gallery open), UI configuration | UI-local today |
| **SAM3 regions** | on/off — segment-region overlays visible or not. **All-or-nothing** (deliberately simple: no per-region toggle, even though the underlying data would allow it) | UI-local today |

_Familiar additions to consider:_
| Control | What it is | Today |
|---|---|---|
| **Echo mode** | which retrieval pattern feeds a chip (look / say / …) | UI-local, no state file |
| **Render backend** | which forge/backend renders | `/api/render-backend` |
| **Keeper (i2i anchor)** | the pinned image i2i renders anchor to | `.keeper.json` |

_Open on inventory:_
- **Liking / steering** — reuse the current capture setup, or re-home it here? (Parked as a
  question, not a decision.)

## 8. The ship-gate — a *co-steered* control isn't done until it's registered here

The load-bearing rule, narrowed to exactly what it governs:

> **Any control that is part of official CoPIA and is co-steered MUST be registered here and
> go through this interface. If it isn't, it isn't done.**

The scope is **co-steering**, not "is it a control":

- **Co-steered controls → here, always.** If both hands are meant to see and set it, it is a
  co-steered control, and it is not finished — not shippable, not official — until it is
  registered in the controller and reached through this one interface. A co-steered control
  that lives off to the side is a private hack, not a shared capability.
- **Not-co-steered controls → don't have to be here, and are complete without it.** A control
  or panel that isn't meant to be co-steered is finished on its own terms. Example: **Punctum
  A/B in its current form** — a real, complete feature that is *not* co-steered; its absence
  from the controller does not make it unfinished.
- **Spikes are exempt — this is a promotion gate.** An initial on/off spike doesn't need to
  register. Hack freely. But the moment it becomes "part of official CoPIA and co-steered,"
  it comes through here. Crossing from spike to shared-official = coming through this door.

This is spec-is-shared-memory applied to the control surface: a co-steered control is real
only when it's declared in the one place both hands read and write. It also makes "done"
**checkable** for co-steered work — *is it registered?* — instead of a judgment call.

### 8a. Why this is the fix for the framerate problem

Because every co-steered control comes through **one door**, this is the single place to
**calibrate the co-steering cadence** — the "framerate" of how much, and how fast, steering
information flows between us. If the framerate doesn't feel right, there is *one* place to
tune it and *one* place to fix it, not a scatter of endpoints each with its own rhythm.
Consolidating the co-steered controls here is what makes that calibration possible at all.

## 9. Persistence — persist everything, except master toggles that default off

Default rule: **persist everything.** The app should come back the way it was left — settings
are restored on boot so state survives a restart. The one exception is a small set of
**master toggles that reset to OFF on boot**, for safety/consent.

Two kinds of control, by persistence:

- **Settings — always persist.** Individual values: armed LoRA, keeper, echo mode, chip
  picks, current main image, panel/UI layout, render backend. Restoring these is *desirable*
  — losing them on restart would be the bug. These come back exactly as left.
- **Master toggles — default OFF, ignore the stored value on boot.** The top-level on/off
  switches whose *effect reaches beyond the UI* and should be re-consented each session:
  **co-seeing** and **co-steering** are the archetype. They start off and are turned on
  fresh this session. Persisting "on" across a restart would consent on the Human's behalf —
  the bad start-state.

The deciding test (Human's line): **a value persists unless restoring it would start the app
in a bad state.** "Bad state" = it would act on the world without a fresh yes, or resume a
consent-gated activity. A control marked *default-off* is exactly a control that fails this
test — so the registration schema (later) carries a per-control `persist` / `default` so this
is declared, not decided ad hoc.

_(Development note: while building here, persisting broadly is fine — the master-toggles-off
carve-out is the only guardrail we need for now. Refine the set of default-off toggles as the
real consent surface firms up.)_

## 10. Registration — what a control declares

Every co-steered control declares itself into the controller with the same shape. This is
where the earlier sections cash out: each field below is something an earlier section
*promised* — the schema is the single place all those promises are kept, per control, so both
the UI and the Familiar interface are generated from it rather than hand-maintained.

A control declaration:

| Field | What it is | Promised by |
|---|---|---|
| `id` | stable machine name, e.g. `co_seeing`, `armed_lora` | §1 (one place a control is declared) |
| `label` | human-facing name for the UI, e.g. "Co-seeing" | §2 (the UI is a view of this) |
| `what` | one-line plain description of what the control *is* | §5 ("what it is") |
| `effect` | what setting it does — **including its effect on the UI the Human sees** | §5 ("what setting it does") |
| `type` | `toggle` / `enum` / `selection` / `number` / `action-result` … | §6 (shapes) |
| `values` | allowed values or range — enum members, min/max, or the source set to choose from | §5 ("allowed values"), §6 (selection) |
| `set_verb` | `write` / `select` / `produced-by-action` — *how* you put it into a state | §6 (the set-verb) |
| `set_via` | the exact call to set it (endpoint / action name) + for `produced-by-action`, the action that produces it | §5 ("how to set it") |
| `persist` | `true` / `false` — does the value survive a restart | §9 (settings persist) |
| `default` | boot value when not persisted (or the safe fallback) — master toggles: `off` | §9 (default-off toggles) |
| `co_steered` | `true` — it's in here *because* it's co-steered; the flag makes the ship-gate checkable | §8 (a co-steered control isn't done until registered) |

**Current value is NOT a declared field** — it's live state the controller holds (§3), read
separately. The declaration is the *stable description* of the control; the value is what
changes. Keeping them apart is what lets the same declaration drive both a UI widget and the
Familiar's "how to set it," while the value flows two-way underneath.

### 10a. What the two surfaces generate from one declaration

The point of a single schema: **both surfaces are generated from it, not hand-written.**

- **The UI** reads `type` + `values` + `label` + current value → renders the right widget
  (a `toggle` → a switch; an `enum` → a select; a `selection` → a picker over `values`).
- **The Familiar interface** reads `what` + `effect` + `values` + `set_verb` + `set_via` +
  current value → the self-describing surface of §5. Every one of §5's five read-outs maps to
  a field above, so "documented for the AI user" is *automatic* from a correct registration,
  not a separate doc to keep in sync.

This closes the loop: register a control once, correctly, and it appears in the UI for the
Human **and** becomes fully operable-from-description for the Familiar — same controls, no
asymmetry (§2), by construction.

### 10b. Registration sketch (illustrative — not final syntax)

```
register({
  id:        "co_seeing",
  label:     "Co-seeing",
  what:      "Whether the shared window is active — the Human's current view is shared with the Familiar.",
  effect:    "On: what the Human is looking at rides into the Familiar's turn. Off: it does not. UI: the 👁 chip lights.",
  type:      "toggle",
  values:    [true, false],
  set_verb:  "write",
  set_via:   "POST /api/coview-enabled",
  persist:   false,          // master toggle
  default:   false,          // consent-gated: off on boot (§9)
  co_steered: true,
})

register({
  id:        "armed_lora",
  label:     "Armed LoRA",
  what:      "The LoRA adapter stack currently armed for rendering.",
  effect:    "Sets which adapters (and weights) the next renders use. UI: the armed stack updates in the LoRA panel.",
  type:      "selection",
  values:    "<the available LoRA set>",
  set_verb:  "select",
  set_via:   "POST /api/armed-lora  (choose from the available set)",
  persist:   true,           // a setting — comes back as left (§9)
  default:   "<none / last-armed>",
  co_steered: true,
})
```

---

## Scope note — what this component does NOT do

To keep the focus tight (Human, Day 96): this component is **only** the state of the
co-steered UI controls. It does **not** own hook-shaping (what the Familiar actually receives
each turn) or the render pipeline — those live in other components and read *from* here if
they need control-state.

**The triad.** CoSteer is one of three: **CoSteer** (co-controls, both hands set) ·
**CoObservation** (read-only observables the Familiar sees on-hook —
`2026_07_03_COOBSERVATION_SURFACE.md`) · **HookController** (composes both and tees one payload
to Familiar + visibility panel — `2026_07_03_HOOK_CONTROLLER.md`). The clean cut is by
**contract**: CoSteer holds *only* things both hands set; anything the Familiar merely *sees*
on-hook (captions, looks-like, the Echo) lives in CoObservation, never here. That's what keeps
CoSteer's core invariant — "everything here is settable by either hand" (§6) — exception-free.

**Image visibility — deliberately parked, not refused.** Whether "what rendered images the
Familiar can see" belongs here is genuinely open. The rule that decides it is §8's rule: *is
image-visibility a co-steered control?* If it's something both hands steer together, it comes
here; if it's plumbing another component owns, it doesn't. Left outside for now so the
component stays cleanly the state-of-the-controls — revisit when we know which it is.

---

## (still to spec: persistence · registration shape · the Familiar interface's concrete surface)
