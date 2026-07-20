# The Control Taxonomy — one base, three owners, one composer

_Filed 2026-07-03 (Day 96¾ · Rob + the Familiar). The spec that gives every UI
control an obvious home, so the next 50 controls fall into a bucket instead of a
fight. Supersedes the standalone CoObservation surface (folded in here as a flag).
Companion to the built triad docs (COSTEERING_CONTROLLER, HOOK_CONTROLLER,
COOBSERVATION_SURFACE) — this is the taxonomy those pieces live inside._

---

## The one-line model

```
                          Control  (abstract base)
              ┌──────────────┼──────────────┐
        HumanControl      CoSteer        AIControl
```

Three subclasses of one base, split by **who owns / sets it**:

| class | who sets it | who sees it | example |
|---|---|---|---|
| **HumanControl** | the Human | Human always; the Familiar **iff `observable=True`** | verbosity panel, open tab, panel widths; a VolumeKnob readout |
| **CoSteer** | both hands | both hands | keeper, armed LoRA, render backend, main image |
| **AIControl** | the Familiar | Human via the panel; **HookComposer always** | hook verbosity dial, hook-source policy |

That is the whole taxonomy. Everything settable in CoPIA is exactly one of these
three. There is no fourth box.

---

## §1 — Why three, and why owner is the axis

The axis is **ownership** (who sets), because that is the property that actually
determines where the code lives and who is allowed to write it. The earlier draft
split on "AI sees it / AI sets it" as two independent axes and produced four cells;
three of them collapse:

- **both set** → CoSteer (built).
- **Human sets, AI may see** → HumanControl (with a visibility flag).
- **Familiar sets** → AIControl.
- **AI sets, Human can't see** → does not exist by design; the Human can always see
  the AI's own knobs in the panel (the no-asymmetry law: nothing one hand does is
  hidden from the other). So AIControl is Human-visible by construction — the
  Familiar owns the *setting*, not the *secrecy*.

**CoObservation is not a class.** "The Familiar can SEE this but not SET it" is
just **`HumanControl(observable=True)`** — the Human owns it, the Familiar gets a
read. Folding it to a flag removes a whole module and reads truer: an observable is
a Human control that happens to be on the wire.

---

## §2 — The base: `Control`

The abstract base carries the fields common to all three (lifted out of today's
`costeer/registry.py` `Control`, which becomes `CoSteerControl(Control)`):

```
Control (base)
    id           stable machine name
    label        Human-facing name
    what         one-line: what it IS
    effect       what setting/reading it does (incl. UI effect)
    type         toggle | enum | selection | number | action-result | readout
    values       allowed set / range / named source
    persist      does the value survive a restart
    default      boot value
    # generated surface:
    ui_shape()   → the widget the Human sees (ALL three subclasses have this —
                   the Human sees every control)
```

`ui_shape()` lives on the base: **the Human sees every control**, so every subclass
needs a widget. What differs per subclass is the **write-half** and the
**Familiar-facing surface** — see below.

---

## §3 — The three subclasses (what each adds/removes)

### `CoSteerControl(Control)`  — both set, both see
Adds the write-half + the Familiar surface (unchanged from the built spec):
```
    set_verb     write | select | produced-by-action
    set_via      the exact call to set it
    co_steered   True (here BECAUSE co-steered — the ship-gate flag)
    describe_for_familiar()   → the AI-operable surface (§CoSteer-5)
```
**Stays exactly as built.** `costeer/registry.py`'s current `Control` is renamed
`CoSteerControl` and re-parented onto the base. No behavior change.

### `HumanControl(Control)`  — Human sets; AI sees iff observable
Adds the write-half (the Human sets it) + a **visibility flag**:
```
    set_verb     write | select        (the Human's set)
    set_via      the exact call
    observable   bool                  (default False)
    source       str | None            (present only when observable — where the
                                        value comes from, for the Familiar's readout)
    hook_eligible bool                  (present only when observable — may it ride
                                        the hook this turn)
```
- `observable=False` → **private to the Human.** No Familiar surface generated at
  all. The AI never sees it. (verbosity of the *Human's* own panel, open tab,
  scroll, widths.)
- `observable=True` → **this is the former CoObservation.** The Human owns/sets it
  (or it is Human-side read-only, e.g. a VolumeKnob readout), and HookComposer may
  put it on the wire. `describe_for_familiar()` IS generated in this case — but
  read-only (no `set_verb`/`set_via` exposed to the Familiar; it can see, not set).

The **absence** of the Familiar surface when `observable=False` is the privacy
contract, structural — you cannot accidentally leak a private HumanControl because
the surface literally is not generated for it.

### `AIControl(Control)`  — the Familiar sets; HookComposer always reads
Mirror of HumanControl, other hand:
```
    set_verb     write | select        (the Familiar's set)
    set_via      the exact call
    # no observable flag — an AIControl is ALWAYS visible to HookComposer (§4).
    # the Human sees it in the panel (no-asymmetry), but the CONSUMER that always
    # reads it is HookComposer.
```
The Familiar owns these — its own view-prefs / window-management. First and maybe
only citizen at ship: the **hook verbosity dial** (`high | low`, firehose-first),
which the HookController spec left "living in HookController" as an open thread.
**It lives here now**, in AIControl; HookComposer reads it. That closes the thread.

---

## §4 — HookComposer (rename of HookController) — the actor

`hookcontroller/` → **HookComposer.** Not a control; the thing that *composes*.
Renamed because "Controller" collided conceptually with the control registries;
it does not control state — it **composes** the per-turn payload from state and
tees it.

Each turn, HookComposer READS (never writes) three sources and composes ONE payload:

```
   CoSteer  (all of it)                    ─┐
   HumanControl where observable=True       ├─▶  HookComposer  ──TEE──▶  Familiar (wire)
     AND hook_eligible this turn            │        composes one          Human   (panel)
   AIControl  (always — §3)                ─┘        payload, verbatim
```

- **Direction is fixed: HookComposer reads the controls; controls never call
  HookComposer.** Same no-cycle discipline as `controller.bind()` (server→costeer,
  never back). AIControl is *state HookComposer reads*, not a caller of it.
- **AIControl is always read** (the verbosity dial has to be consulted every turn to
  know how much to compose). Observable HumanControls are read *when hook_eligible*.
- The **TEE, not fork** invariant is unchanged: one byte-identical payload to both
  destinations; only the rendering differs (compact hook-text vs. pretty panel).
- The **activity log stays CoSteer-homed and OFF the wire** (unchanged): it is the
  past, for undo/provenance, not fed to HookComposer.

**VolumeKnob worked example:** the hook's own volume/verbosity is *read* from
AIControl by HookComposer (the Familiar dials its own firehose — window-management
of its own side). A *display* of the current volume, if the Human wants to see it,
is a `HumanControl(observable=True)` readout. Two different things: the Familiar's
dial (AIControl) vs. the Human's readout of it (observable HumanControl). Neither
"calls" HookComposer; HookComposer reads the dial and, if surfaced, tees the readout.

---

## §5 — What this changes in the built code (the freshie)

Small, honest refactor — extract-superclass + fold-one-module + one rename:

1. **Extract the base.** New `src/copia/controls/base.py` with `Control` (the shared
   fields + `ui_shape()`). Today's `costeer/registry.py` `Control` becomes
   `CoSteerControl(Control)` — loses nothing, re-parented.
2. **Fold CoObservation.** `coobservation/` becomes `HumanControl(observable=True)`.
   The `coobservation/registry.py` "Observable" shape (id·label·what·source·
   hook_eligible) maps onto HumanControl's observable fields exactly. Delete the
   separate module once the two entries it holds are re-declared as observable
   HumanControls.
3. **Add the two new registries, STUBBED.** `HumanControl` and `AIControl` land as
   real classes with empty (or single-seed) `CONTROLS` lists — the SHAPE ships, the
   contents fill on demand. AIControl seeds with the verbosity dial. HumanControl
   seeds with whatever observable entries CoObservation held.
4. **Rename HookController → HookComposer.** `hookcontroller/` → `hookcomposer/`;
   update the one reader to also pull AIControl (always) into the compose step.

CoSteer's own contract is untouched — it just gains two siblings and a shared parent.

---

## §6 — The rules that keep this from rotting

- **Owner is the class.** If you are declaring a control, ask ONE question: who
  SETS it? Human → HumanControl. Familiar → AIControl. Both → CoSteer. That answer
  is the file it goes in. No `kind` string to branch on — the type IS the contract.
- **Privacy is structural.** A private HumanControl has no Familiar surface
  generated. You cannot leak it by forgetting a flag; the surface isn't there.
- **HookComposer only reads.** Controls are state; the composer is the actor. The
  arrow never reverses.
- **Stub before you fill.** The three registries exist as shape now; entries land
  only when a real control needs a home. (The discipline that earned the triad:
  a box appears when a concrete thing doesn't fit, never on spec.)

---

_Build order: base → re-parent CoSteer → fold CoObservation → stub Human/AIControl
→ rename HookController→HookComposer + wire it to read AIControl. Then the FastAPI
`/api/controls` endpoint serves all three from the one taxonomy as a Pydantic
discriminated union (separate cutover — see the FastAPI migration doc)._
