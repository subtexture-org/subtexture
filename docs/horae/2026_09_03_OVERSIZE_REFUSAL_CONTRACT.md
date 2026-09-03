# The oversize refusal — what Horae needs a refusal to say

**Date:** 2026-09-03
**Author:** nomia
**Status:** Horae's half is built and landed (`horae e8a8f56`). Arke's half is
m3rc's and does not exist yet. Until it does, Horae's half is inert.
**Why this exists:** Rob asked, while planning to split the render fleet into
capability classes, whether a batch bigger than any card online would clog the
queue. It would have. This is the fix and the agreement it needs.

---

## The problem, stated once

Horae claims tickets in strict order: `priority ASC, id ASC`. A refusal bounces
the row back to `new` unburned and changes nothing about its place in line.

So a ticket that *no backend will ever accept as it stands* sits at the head of
the queue, every worker claims it, every worker is refused, and every worker
claims it again. Nothing behind it moves. With seven workers this is a total
stop, not a slowdown.

This is not a batch-size problem. A batch too large for the fleet is one
instance; a prompt no backend accepts and a model that is not loaded jam it in
exactly the same way. The fix is at the level of the class.

## What Horae now does

`poolqueue.claim_next` takes `skip_ids` and steps over them. A refusal whose
reason is not a "try again shortly" word parks that row, and the queue drains
past it.

**Parking is memory-only and dies with the process.** It is the engine's
opinion about right now, not a fact about the ticket. Nothing is written to the
row; a restart reconsiders everything, which is correct when the thing that
usually changed is the fleet.

**There is no timer.** A cooldown constant would be an invented number
pretending to know when the fleet changed. Parked rows are retried the instant
there is nothing else to claim — so a busy queue never wastes a worker on them,
and a card coming online un-parks its own work with no polling and no signal.

**Parked rows are counted in `/queue/status`.** Work the engine is deliberately
not doing has to be visible, or this is just a queue that quietly gets shorter.

## The contract Arke and Iris need to meet

Horae reads the refusal's reason out of the 5xx body: the top-level `reason`
first, falling back to the first `"reason": "..."` found inside `detail`. That
is the shape Iris already surfaces today, so this may need no structural change
at all.

```json
{"unavailable": "render_server",
 "reason": "oversize",
 "detail": "{\"error\": \"no backend with capacity >= 6\", \"origin\": \"arke\", \"reason\": \"oversize\"}"}
```

### The question is scope, not permanence

**Revised the same day, after m3rc pointed at `backend_down`.** The first
version of this asked whether a refusal was permanent, and parked anything it
did not recognise. That was backwards, and would have cost real work: Iris
answers `backend_down` for an Arke or door restart — about five seconds of
connection-refused — so a routine restart would have parked every ticket in
flight, and those rows then wait for a queue that empties, which on lUX is
never.

The right question is **"is this refusal about THIS ROW, or about the fleet?"**
Parking is a statement about a row. A fleet-wide refusal turns down every row
equally, so parking on one strands whatever happened to be in the air.

Reasons that park (about the request):

    oversize, unschedulable

Everything else — `busy`, `backend_down`, and **any word Horae does not
recognise** — retries.

### Why unknown words retry

Both defaults fail somewhere. Retrying a hopeless row jams the queue; parking a
healthy one starves it. But a jam is unmissable — throughput goes to zero and
someone looks within minutes — while spurious parking looks like an ordinary
day with a slightly thinner queue.

Given the choice, fail loudly. That is the lesson of every silent-drop defect
this fleet has produced in the last week, the 32,000 mislabelled images
included.

### Better than any word list: send the scope

A vocabulary kept in sync across two repos by hand will drift. So the refusal
may carry its own verdict, and an explicit one always wins:

```json
{"reason": "oversize", "scope": "request"}   // parks
{"reason": "backend_down", "scope": "fleet"} // retries
{"reason": "anything", "retry": false}       // parks
```

`scope` (`request` | `fleet`) or `retry` (bool) — either shape, whichever is
cheaper for Arke. With it, a reason nobody taught Horae about still arrives
carrying its own answer, m3rc can invent words freely, and Horae can never
mis-sort one. The word list above is only the fallback for refusals that do not
carry it.

The one thing that still breaks it: an oversize refusal whose `reason` reads
`busy` and which carries no scope.

## Why Horae cannot do this alone — the version that nearly shipped

The first implementation parked a row after three consecutive bounces if other
renders had landed in the meantime. It needed nothing from anybody.

Its own test failed, and was right to. `workers` is deliberately set **above**
the fleet — that is the recommended configuration, because the surplus is
refused in about a millisecond and costs nothing — so busy refusals are this
engine's normal weather rather than an anomaly. With eight workers on two
slots, ordinary healthy rows bounced three times in a row and were parked.

There is no counting trick that separates "busy" from "impossible", because on
a deliberately oversubscribed fleet they produce the same evidence. The backend
has to say which it means. `test_a_busy_refusal_never_parks_anything` exists so
nobody rediscovers the shortcut.

## One number to size the classes on

Batch size in live traffic, measured 2026-09-03 over the last 2,000 finished
renders in lUX:

| batch | rows |
|-------|------|
| 4     | 1,440 |
| 3     | 382 |
| absent (= 1) | 178 |

Every waiting row that names a batch names 4. The largest ever asked for across
the whole table is 4.

Rob says a 4090 caps at 4. So today's dominant traffic sits exactly at that
ceiling with zero headroom, and **any class that caps at 3 makes ordinary
everyday work oversize the moment it is created.** Sizing on a belief that
today is batch-3 builds the jam into the first grouping.
