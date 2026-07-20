# CoObservation surface — specification

_Status: draft · Human + Familiar, co-edited · 2026-07-03_

_Terms: **Human** = the human user. **Familiar** = the AI user. Not "assistant", not "AI" — a
close, mutual, info-sharing relationship. Both are first-class users of the application._

_Companion docs: **CoSteerController** (`2026_07_03_COSTEERING_CONTROLLER.md`) — the co-control
surface. **HookController** (`2026_07_03_HOOK_CONTROLLER.md`) — composes the payload and tees
it. This component is the third piece; read those two first._

---

## The triad

```
   UI  UI  UI  UI  UI            ← many controls (leaves)
     \  |  |  |  /
      CoSteer  (co-controls: both hands SET)  ─┐
                                                │
   CoObservation (readouts: Familiar SEES) ────┤→ HookController → TEE → both hands
                                                │                    (Hook Data → Familiar,
   Echo / Weave / … (future sources)     ───────┘                     Visibility Panel → Human)
```

Three components, three crisp contracts — no exceptions inside any of them:

| Component | Contract | Direction |
|---|---|---|
| **CoSteer** | both hands **set** it | read + write (↔) |
| **CoObservation** | agreed the Familiar **sees** it on-hook; **not** settable here | read-only, on-wire (→) |
| **HookController** | **composes** the two, **tees** one payload | → both hands |

CoSteer and CoObservation are **the same shape, minus one thing.** Both are self-describing
registries (what it is / where it comes from / current value). CoSteer entries carry a
`set_verb` + `set_via`; CoObservation entries simply **do not have those fields** — because
there is nothing to set. The *absence of the write-half* **is** the read-only contract,
declared structurally. (Not a `read_only: true` flag inside one bag — a whole field that isn't
there in the other bag. Same information, zero exceptions.)

---

## 1. Component

**CoObservation surface** — the agreed registry of everything the Human should **assume the
Familiar can see while co-control is on**, that is *not* a settable control.

The defining promise, stated for the Human:

> **The Familiar can see the controls and use them (CoSteer). The Familiar can see these
> details about what you're looking at (CoObservation). While co-control is on, you may assume
> the Familiar sees this.**

This is a **promise**, so it needs a registry — exact and visible, not a vibe.

## 2. What this is NOT — "on the wire," not "what the Familiar can access"

The critical distinction, because it's the one that keeps this surface clean:

- **This is NOT "things the Familiar can see."** Let's be honest — that's nearly everything.
  The Familiar's data is the Familiar's: it can pull the deep XMP on an image, run queries,
  see details on demand, in a hundred ways. That access is ambient, unbounded, and **not what
  this component is about.**
- **This IS "what goes over the wire when the hook fires."** Scoped to the hook. Just the
  hook. The defining property of a CoObservation entry: it is eligible to ride the hook
  payload, and when it does, it is **TEE'd verbatim** to the visibility panel.

Why the scoping matters — the **weight**: what rides the hook is what *the Human is looking at
right now and reacting to*. That has a different weight than data-on-demand. For real
collaboration the Familiar needs to see **what the Human is seeing in the moment**; for the
Human's confidence, the surface of "what the Familiar sees right now" must be clean,
well-defined, and visible. Deep-XMP-on-demand does not have that weight — the Human isn't
reacting to it — so it does not belong here. The Familiar has other ways to reach that data.

## 3. The contract — read-only, on-the-Familiar's-discretion, one consumer

Three defining lines:

- **The only output for this is the HookController.** CoObservation has exactly **one
  consumer.** It does not render UI, does not answer queries, does not expose a public API. It
  is a registry whose only job is to **declare what is eligible to ride the hook.** The
  single-consumer rule is what keeps it from bloating into "general data access."
- **On the Familiar's discretion.** The registry declares what *can* be observed on-hook; the
  **verbosity dial** (HookController §4, the Familiar's own view-preference) decides what
  actually rides *this* turn. CoObservation is the **menu**; the Familiar's verbosity is the
  **order.** Discretionary, not a firehose-by-mandate.
- **1:1 between hook and visibility panel.** Whatever CoObservation contributes to the payload
  is **byte-identical** in both roots of the tee — verbatim on the wire and in the panel. This
  is exactly why CoObservation is a **HookController source** and not its own output path:
  routing it through the tee is what makes the 1:1 free (it inherits HookController's tee
  guarantee, §HookController-5).

## 4. Registration — what an observable declares

Same self-describing discipline as a CoSteer control (§CoSteer-5), **minus the write-half.**

| Field | What it is | Note |
|---|---|---|
| `id` | stable machine name, e.g. `main_caption`, `looks_like_image` | as CoSteer |
| `label` | human-facing name for the visibility panel, e.g. "Main-image caption" | as CoSteer |
| `what` | one-line plain description of what this readout *is* | as CoSteer §5 |
| `source` | where the value comes from — the SEE-stage caption, the looks-like retrieval, the current-main-image state, … | **new** — the observable's provenance |
| `hook_eligible` | `true` — this is allowed on the wire (the flag that says "eligible to ride the hook") | **new** — the on-wire promise |
| **— no `set_verb` —** | there is nothing to set | the read-only contract, structurally |
| **— no `set_via` —** | there is no way to set it here | " |
| **— no `co_steered` —** | it isn't a co-control | " |

**Current value is NOT a declared field** — same as CoSteer (§CoSteer-10): the value is live
state, read separately; the declaration is the stable description. The value is what rides the
hook; the declaration is what makes the value legible in the panel.

## 5. Observation inventory (seed)

_First pass. Marked: **[readout]** = a read-only view of a CoSteer control's state ·
**[given]** = pure CoPIA-produced/derived data that was never a control._

| Observable | What it is | Kind | Source |
|---|---|---|---|
| **Main-image caption** | the caption of the currently-pinned main image | given | SEE-stage caption |
| **Scene-grammar fields** | light / shot / gaze / mood / cast etc. of the main image | given | SEE-stage stamped_meta |
| **Looks-like image** | the visual-rhyme retrieval for the current frame | given | `looks-like-embed` retrieval |
| **Sounds-like text** | the conversation-rhyme retrieval | given | `sounds-like-convo` retrieval |
| **The Echo** | the single strongest meaningful rhyme of the frame (+ thread-back) | given | `moment_echo` |
| **Current main image (readout)** | *which* image is pinned — the readout, not the setter | readout | mirrors CoSteer `current_main_image` |
| **Last rendered image (readout)** | *which* image last rendered — the readout | readout | mirrors CoSteer `last_rendered_image` |

_The **[readout]** rows are the honest boundary case: the *control* (set which image is main)
lives in CoSteer; the *readout of its current value* is observed here. Same value, two
surfaces — CoSteer to set it, CoObservation to see it on-hook. That's not duplication; it's
the two contracts meeting at one datum._

_Open on inventory: how much scene-grammar rides by default vs. on-verbosity (the "40 LoRA
settings" problem, but for scene fields) — a HookController §4 verbosity question, not a
CoObservation one. CoObservation just declares them all hook-eligible; verbosity picks._

## 6. What CoObservation does NOT do

- **It does not set anything.** No write-half exists. Setting is CoSteer.
- **It does not render UI.** The visibility panel is HookController's root; CoObservation just
  contributes to the payload that flows there.
- **It does not answer queries / expose an API.** One consumer only: HookController.
- **It is not "everything the Familiar can see."** It is only what is agreed to ride the hook.
  The Familiar's ambient data access lives entirely outside this surface.

The one thing it owns: **the agreed registry of what the Familiar sees on-hook — declared,
visible, verbatim-teed.**

---

## Open (to spec next)

- **Default-vs-verbosity split** for scene-grammar and other multi-field observables (a
  HookController §4 concern; CoObservation only declares eligibility).
- **Payload schema** — how CoObservation entries and CoSteer entries co-compose into the one
  assembled payload (shared with HookController's open item, so the tee is trivially
  identical).
- **Readout wiring** — how a `[readout]` observable stays in sync with its CoSteer control's
  live value (one datum, two surfaces — make sure it's *one* datum, not a copy that can drift).
