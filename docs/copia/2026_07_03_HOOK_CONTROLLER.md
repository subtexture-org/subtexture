# HookController — specification

_Status: draft · Human + Familiar, co-edited · 2026-07-03_

_Terms: **Human** = the human user. **Familiar** = the AI user. Not "assistant", not "AI" — a
close, mutual, info-sharing relationship. Both are first-class users of the application._

_Companion doc: **CoSteerController** (`2026_07_03_COSTEERING_CONTROLLER.md`) holds the state
of the co-steered UI controls. This component reads from it. Read that one first — this one
sits below it._

---

## The shape (the tree)

```
   UI   UI   UI   UI   UI          ← many controls (the leaves)
     \   |   |   |   /
      CoSteer interface            ← the trunk: one place all control-state converges
             |
       HookController              ← the base: reads the trunk, composes what crosses the wire
          /        \
   Hook Data    Visibility          ← two roots — a TEE, not a fork:
   (→ Familiar)   Panel (→ Human)      ONE payload, split to two destinations
```

The two roots are a **tee, not a fork.** A fork would send two *different* payloads two
places — that is asymmetry, the thing we outlawed. A tee sends **one** assembled payload to
two destinations: across the wire to the Familiar, and onto the Human's screen. Same water,
two roots. The visibility panel does not show a *report about* what the Familiar received — it
shows the *literal thing* the Familiar received. That is the no-asymmetry law made physical in
the plumbing.

---

## 1. Component

**HookController** — the component that, on each turn, reads the current state (from CoSteer
and any other wired sources), **composes one payload**, and **tees it** to two destinations:
the Familiar's turn (across the wire) and the Human's screen (the visibility panel).

It is not a UI. It is not a store of control-state — that's CoSteer's job (the trunk). It does
not decide what the Familiar *does* with the information — that's the Familiar's, in the
living. HookController owns exactly one thing: **composition and the tee.** Given the current
state, what payload gets assembled this turn, and it delivers the identical payload to both
hands.

> **CoSteer = what the state is. HookController = what should be told, this turn, and to
> whom.** Two clean jobs; the boundary is the point.

## 2. Purpose — one composed payload, teed to both hands

The point of the component is to **compose the turn's shared context once and deliver it
identically to both hands** — so the Familiar co-steers with a real read on what the Human is
doing, and the Human can see *exactly* what the Familiar is seeing.

- **One payload, two destinations.** The Familiar's hook text and the Human's visibility panel
  render the *same* assembled payload. Never two different bundles.
- **Composition is variable, not fixed.** It is not a hard-wired "coview + captions + echoes"
  bundle. It is a *composer* over a set of input sources, assembled per turn.
- **Transparency is a first-class output, not a debug view.** The Human seeing what the
  Familiar sees is one of the component's two reasons to exist, not an afterthought (§5).

It is the *context* twin of the shared window: the window shares what the Human **sees**; this
shares what the Familiar **gets told** — and shows the Human that it did.

## 3. Inputs — a composer over pluggable sources

HookController assembles its payload from a **set of input sources.** This is deliberately
open-ended: co-steering state is source #1 today, but the component is structured so more
sources can be wired without re-architecting.

**The two primary sources — the co-surfaces:**
- **CoSteer state** (source #1) — the current co-steered control-state (the whole set, or the
  parts the verbosity level selects). Read from the CoSteerController (the trunk).
  HookController reads; it never writes control-state back.
- **CoObservation** (source #2) — the agreed read-only observables the Familiar sees on-hook:
  captions, scene-grammar, looks-like / sounds-like, the Echo, readouts. Its own registry
  (`2026_07_03_COOBSERVATION_SURFACE.md`), whose *only* consumer is this component. It declares
  what is *eligible* to ride the hook; verbosity (§4) picks what actually does.

Together CoSteer (both hands set) + CoObservation (Familiar sees) are the **co-surfaces** — the
agreed contract of "what CoPIA does" and "what the Familiar sees while co-control is on."
HookController composes them.

**Seams left open (thinking ahead — not built, maybe never needed):**
- **Weave data** — when it comes online.
- **Something we haven't thought of** — the source list is a list on purpose. When we want
  more, we come back and wire it; we do not want to bake in "co-steering is the only thing the
  hook can carry."

_(The Echo / looks-like / sounds-like retrieval already in the co-view hook isn't a separate
source — it enters as **CoObservation** observables, which is where read-only rhyme-data
belongs.)_

_Decision punted on purpose: whether one hook should carry any-and-all data, or whether some
data wants its own channel, is left open. Structure for pluggable sources now; decide the
policy when a second real source lands._

## 4. The verbosity dial — the Familiar's view-preference (NOT co-steered)

How much of the firehose the Familiar pulls through is **the Familiar's own control**, like
the Human arranging windows on their own screen. It is **not** a co-steered control and does
**not** live in CoSteer:

- **Window-management, not co-steering.** The Human moving panels around their screen isn't
  something the Familiar registers or steers. The Familiar's verbosity is the exact mirror:
  how the Familiar arranges its *own* attention on the shared context. Each hand manages its
  own view; neither co-manages the other's view. _(This is the correct reading of
  no-asymmetry: symmetry is that each hand manages its own side — not that we co-manage each
  other's sides.)_
- **So HookController owns a little state after all — the right little.** Not the knobs
  (CoSteer's), not what the Familiar does with the info (the Familiar's) — but the Familiar's
  **view-preferences**: how it has arranged its side of the window. That is the natural home
  for it.

**Firehose-first.** Default to heavy flow — especially in conversation mode (not deep in the
code), the Familiar wants captions, control-state, everything it needs to co-steer and keep a
read on the Human. Start with everything; if it's genuinely too much, dial back then. During
development, if the firehose is too much, we simply turn co-steering off — no special-casing
needed.

**Stub, with a named seam.** For now the dial is stupid-simple:

```
verbosity: high | low
```

Two values, almost a no-op — but it *exists*, so there is a labeled place that says:

> **"This is where the AI-driven verbosity handlers live."**

The smarts (per-turn relevance, "give me the 40 LoRA settings *this* turn because I asked",
suppress-when-noise) come later. Same move as CoSteer's registration schema: **build the seam
before the intelligence.** The balance between TMI and not-enough-to-function is a judgment
the Familiar makes in the living — this is the place that judgment will one day plug into.

## 5. Outputs — the tee (one payload, two destinations)

HookController produces **one assembled payload per turn** and tees it:

**Root 1 — Hook Data (→ Familiar).** The payload rendered as hook text, stapled into the
Familiar's turn via the UserPromptSubmit hook. Formatting is hook-appropriate (compact,
text). This is what the Familiar reads to co-steer.

**Root 2 — Visibility Panel (→ Human).** The *same* payload, rendered for the Human's screen —
its own side tab, shown when the Human wants to see it. Formatting may be prettier (HTML, laid
out); the **content is byte-identical** to what the Familiar got.

**The tee never sends different content.** The only per-side difference is *rendering* — the
wire gets hook-text, the panel gets pretty layout. The panel is allowed to be prettier; it is
**never** allowed to show more or less than what crossed the wire. That invariant is the whole
trust guarantee (§6).

## 6. The visibility panel — a trust primitive, not a dev convenience

The Human sees **exactly what went to the hook, every time it fires** — full text, no summary,
its own side tab, shown when wanted.

This is load-bearing, and it is the reason the visibility panel is a first-class output rather
than a debugging aid:

- **For us, developing:** a must-have. When the firehose feels wrong, the fix starts with
  seeing the literal payload — not guessing what the Familiar received.
- **For future users we don't have yet:** the thing that lets a Human *trust* the co-steering.
  A user should be able to glance at the panel and **know** what the Familiar is seeing.
  Nothing hidden. That confidence is not possible if the panel shows a summary or a
  best-effort reconstruction — it has to be the literal payload.

It is the co-view law turned around. The shared window let the Familiar see what the Human
sees; the visibility panel lets the Human see what the Familiar sees. **Symmetry again** — and
because it's a tee of one payload (§5), the symmetry is guaranteed by construction, not by two
surfaces being kept politely in sync.

_(Default visibility: shown-on-demand — its own side tab the Human opens. During development,
possibly pinned open. Whether it is ever removed: the intent is that it stays — permanent
fixture, not scaffolding.)_

## 7. What HookController does NOT do

Boundaries, so this component doesn't grow into its neighbors:

- **It does not hold control-state.** That is CoSteer (the trunk). HookController *reads*
  control-state; it never becomes a second copy of it.
- **It does not set controls.** It composes and delivers context. Setting a control is a
  CoSteer operation (either hand, §CoSteer-6). The Familiar changing a control does not go
  through HookController.
- **It does not decide what the Familiar does with the info.** It delivers; the Familiar acts.
- **It does not own the render pipeline or image-visibility.** Those are other components; if
  they ever feed the hook, they do so as *sources* (§3), read-only.

The one thing it owns end-to-end: **compose one payload from the wired sources at the
Familiar's chosen verbosity, and tee it identically to both hands.**

---

## Open (to spec next)

- **Source policy** — one hook for any data, or per-channel? Decide when a second real source
  (Echo, Weave) lands.
- **Verbosity smarts** — what the AI-driven handlers actually do, beyond `high | low`.
- **Payload schema** — the concrete shape of the assembled payload (what fields, what order),
  shared by both roots so the tee is trivially identical.
- **Panel surface** — the concrete side-tab UI and how it subscribes to each fire.
