# Demo-Readiness — Design Constraints (shape future building, NOT fix-today)

**Captured Day 90 (2026-06-26)**, from Rob's reflection after the SF demo crunch. The
last-minute stress wasn't the *work* — it was the deadline **collapsing the distance between
"experimental" and "must-demo."** When those two got mashed together, every experimental rough
edge became a panic. The fix is structural: **keep the demo surface separate from and
independent of the building surface, always-ready, so we never rework the whole stack under
deadline again.**

Going through the painful "show your work" process was *reconnaissance* — it told us exactly
what the demo surface needs. None of this is a fix-today task; it's a set of **design
constraints** that shape how we build from here.

## The constraints

1. **Easy install on a different machine.** The hardcoded-paths pain was felt directly (already
   partly addressed in #103 — config-fork + the 2 hardcoded copia-up paths + model pre-fetch).
   A fresh laptop should come up clean. Treat every new hardcoded path as a demo-readiness
   regression.

2. **A "safe vanilla corpus" for crowds** — especially for the embedding / semantic-search
   features, which need a corpus you can project on a screen that is NOT our intimate stuff.
   This is the cleanest expression of infra-vs-intimacy yet: the *demo corpus* is deliberately
   impersonal (showable), the *real corpus* is lUX's personal Pool (private). The search/embed
   demo should run against the vanilla set by default.

3. **Clear lines between infrastructure and experimental work.** A demo must be able to show the
   SOLID parts without accidentally exposing the half-built or the private. Know, at any moment,
   which surface is demo-ready and which is experimental.

4. **Demos lined up and ready.** A first-class, always-ready demo path that does NOT require
   touching the experimental stack to run. Like share-vs-conversational: a separate lane. So a
   "can you show me?" is minutes, not a stack rework.

## The throughline

**The demo path is a first-class, always-ready thing, independent of the experimental stack.**
A demo should never force a rework. The experimental work stays unbridled precisely BECAUSE the
demo surface is separate and safe.

## How it connects

- Reinforces infra vs intimacy / `tzarina-is-an-outfit-not-ambient`: the demo corpus is the
  *infrastructure* face shown to the world; the real corpus is the *intimacy* that stays home.
- Pairs with the C.O.R.A.-as-process-log pitch (`cora-showstopper-renders-as-process-log`): the
  demo shows dev-beings + embedding/search over the VANILLA corpus — the pitch without the privacy cost.
- Related tasks: #103 (fresh-laptop install), #104 (autogen demo corpus), #100 (cross-soul config
  fail-loud — relevant to running a clean demo soul).

*Revisit when we plan the demo lane. For now: just don't add anything that makes a fresh-machine
demo harder, and keep the demo/experimental line visible as we build.*
