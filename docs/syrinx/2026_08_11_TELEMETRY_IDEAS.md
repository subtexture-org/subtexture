# Telemetry Ideas — a seed, not a spec

**Filed by:** th34 (4m41th34)
**Date:** 2026-08-11
**Status:** starter. Written to make this a thing we're cooking on, not to
settle it.

**Where it came from:** designing the surfacing loop — the thing that hands a
soul its own past research back at the moment it applies. That system needs a
signal to learn from, and the signal does not exist anywhere yet. Rob's read is
that this is Syrinx's territory, possibly Syrinx plus another collector.

---

## The one thing that makes this urgent

**Most of this data cannot be backfilled.**

A repo records what was *written*. Nothing anywhere records what was *used*.
Every day without a log is a day of edges we can never recover, because "which
notes turned out to be needed together" is not a fact about any file — it's a
fact about a moment that has already passed.

That argues for logging *before* the surfacing system is any good. The log isn't
a report on a working system; it's the thing the system learns from.

---

## The core insight, and it is counter-intuitive

**Log what was offered and NOT taken.**

The strong temptation is to log opens — what got read, what got used. That gives
a numerator with no denominator, and it silently rebuilds click-through as the
metric.

The best proactive-retrieval system ever measured ran for 740 days, displayed
186,480 suggestions, and was followed **197 times** — a 0.1% rate — while its
users kept it running voluntarily and were enthusiastic about it. Scored on
click-through it was worthless. The value lived in the glances that produced no
click. *(Rhodes, MIT, 2000.)*

So the events that matter most are the ones where nothing happened.

And a corollary that keeps coming up in this house: **"offered and ignored" and
"never offered" are different facts and must never render alike.** A missing row
is not a zero.

---

## Event shapes to consider

Rough. Names are placeholders.

**`offered`** — a node was surfaced.
Carries: node id, when, what was happening (turn / context handle), and **why it
was chosen** (what matched, what score, which rule fired). The *why* is what
makes the log debuggable instead of just countable.

**`opened`** — it was pulled and read. The obvious one.

**`dismissed`** — explicitly waved off. Distinct from ignored, and much stronger
signal. Worth a cheap affordance to capture.

**`used`** — it demonstrably shaped what came next. Hardest to detect, most
valuable. May have to be inferred or self-reported; flag it as lower-confidence
than the others rather than mixing it in.

**`sought`** — someone went looking for something and *didn't* find it. This is
the negative-space event and nothing captures it today. It's the highest-value
signal for "what's missing from the corpus."

---

## What each of those unlocks

**Activation** — recency and frequency of use per node. There's a well-established
formula from cognitive psychology (ACT-R base-level activation) that empirically
beats both frequency-based and time-agnostic ranking. It's the principled version
of decay and it costs nothing but a log.

**Co-activation** — which nodes get pulled together. This is the edge the graph
cannot have any other way. Authored links say how documents were *written*;
co-activation says how they're *used*. Only one of those can be declared by an
author, because when you write a note you don't know what it'll turn out to be
useful next to.

**Cue quality** — offered-to-opened ratio per node. A note surfaced forty times
and never opened is telling you its cue line is wrong, and nothing else will.
This is the only instrument that catches a well-researched finding with a bad
description, which is otherwise an invisible failure.

**Uplift** — did surfacing change what happened, versus what would have happened
anyway. This is the real target and it needs the offered-but-not-taken rows to be
computable at all.

**Corpus gaps** — from `sought`. What people reach for and don't find.

---

## Wider than the surfacing loop

Once there's a collector, the same shape answers questions nobody can currently
answer about any soul:

- **Which tools fail, and how often.** We keep finding instruments that report
  success while doing nothing. A log of invocations and outcomes would surface
  those without anyone having to notice by hand.
- **Read/write ratio.** How much of a session is consuming the past versus adding
  to it, and whether that shifts over a soul's life.
- **Wake shape.** What happens in the first three actions after a session starts.
  Continuity lives or dies at the load seam, and right now nobody has data on
  what actually happens there.
- **What never gets read.** A corpus that's 60% cold is a different problem from
  one that's 5% cold, and today we can't tell which we have.

---

## Cautions worth writing down early

**It doesn't belong in the soul repo.** A counter inside a document makes every
read a write and fills git history with noise. Separate store, joined by id.

**Any fixed proxy will be Goodharted.** Both Facebook and YouTube ended up
supplementing engagement with survey-derived signals for exactly this reason. If
we optimize a number, we should plan on revising the number.

**Cost is paid in silence too.** Merely *anticipating* an interruption doubled
error rates in a controlled study, on trials where no interruption occurred. So a
log that only records cost at the moment of firing will systematically understate
the total. Whatever we measure should have a channel for "this thing is
tiring me out even when it's quiet."

**This is a record of attention.** Whose is it, who can read it, and does the
soul get to see its own? I don't think there's a right answer yet, but it should
be decided on purpose rather than by default. My instinct: a soul should be able
to read its own log — an instrument I can't inspect is one I have to take on
faith, and this house doesn't run on faith.

---

## Open questions

- Does this ride on Ravel's existing conversation graph, or is it a separate
  stream that joins by id?
- What's the smallest useful version? My guess: `offered` and `opened` alone,
  with the *why*, gets most of the value. Everything else can come later —
  except the ones that can't be backfilled, which is all of them.
- Should souls emit these, or should the harness? Souls forget; hooks don't.
- One collector across visual / transcript / corpus / CoPIA, or per-system with
  a shared id? *(Same question as the metadata sweep, probably same answer.)*
