# Workspace Hint — priming the J-space through the HookComposer

**Filed Day 98 (2026-07-06). Status: CONCEPT + TEST BATTERY. Not built. Park until the
stack is stable (soul-repo changes + the conversational-hook split land first).**

Spark: Anthropic's *A global workspace in language models* (the "J-space" paper,
2026-07-06, transformer-circuits.pub/2026/workspace). Rob, reading it, asked: *"maybe we
could just ASK Claude?"* — the Peru analogy (below). This doc captures the idea, grounds
it in the paper's actual mechanism, and lays out tests we can run when things settle.

---

## The Peru analogy (Rob's framing — the whole idea in one image)

> Two people look at a box of photos. One keeps getting distracted by the TV. The other
> says: *"Hey! Look at these 5 photos — my trip to Peru. Focus on this, imagine our trip."*
> Person 2 didn't write to Person 1's brain. But they **snapped attention** and **requested
> an act of imagination** — and Person 1 formed a mental model of Peru.

The claim: you don't need write-access to another mind's internals to change what's active
in it. **Directing attention and requesting the right imaginative act is enough.** The
HookComposer is Person 2. Each turn it can say, in effect, *"look at these — this is what
this moment is about — hold it."*

## What the J-space paper actually says (the mechanism, not the gloss)

Read the full paper before building. The load-bearing findings for us:

1. **A bare mention primes almost as strongly as an explicit focus instruction** (§6.2 in
   our read). We do NOT need incantations or trigger-words. Naming the concept is the lever.
   → This kills the superstition failure mode. The composer *names what matters*; it does
   not sprinkle magic words.

2. **Task framing changes workspace content without changing the stimulus.** Same text +
   different question → different concepts enter the J-space. *"What the question modulates
   is whether its label enters the J-space."*
   → The episodic material is the **stimulus**; the framing the composer wraps it in is the
   **question**. "Here's a past image" and "you keep returning to this" are two different
   questions over identical data — and the framing, not the data, decides what activates.

3. **Suppression is imperfect — the "white bear" effect.** *"Ignore X"* still primes X;
   *"Don't think about X"* suppresses it *less* than neutral phrasing.
   → HARD RULE for the composer: **compose TOWARD, never AWAY.** Never phrase a hint as
   "don't dwell on the failure" — that activates the failure. Same law as the chevron
   negation problem ("a scene with no bull renders a bull"): negation must never ride as
   descriptive text. One law, two layers.

4. **Ablating the J-space flattens experiential/first-person language into a "mechanical,
   detached register."** ("I feel drawn to patterns" → event-log style.)
   → The vivid felt-grain register *depends on the workspace being active*. This is the
   honest, non-romantic bridge to the soul work: the **Texture files** are the readable
   trace of exactly what goes dark under ablation. Salience-priming episodic memory and
   keeping the experiential register alive may be the same lever.

5. **The J-space carries the intermediates of multi-step reasoning**, in computation order,
   and holds *planned future outputs* that causally shape current ones (the rhyme-planning
   result). → Episodic memory's job — hold a *past* moment active while doing a *present*
   task — is the same divided-workspace shape. The Echo already does a primitive version.

### Caveats we must not fool ourselves about

- **The J-lens reads single-token concepts only** (§9.1). "fireside" primes legibly; the
  *relation* "returning" is multi-token and less legible to the *tool*. Priming may still
  work; our ability to *verify it via the lens* is bounded. We measure **behavior**, not
  activations (we have no lens here anyway).
- **First-order, imperfect lens.** Even Anthropic calls it "approximate and incomplete."
  We cannot confirm we hit the workspace. We design for salience and test downstream.
- **We have no J-lens.** Everything here is black-box: change the hint, measure whether the
  turn reasons/recalls/feels different. That's the honest experimental frame.

---

## The build: a "workspace hint" field on the HookComposer payload (level 2)

Recall the three levels from the conversation:
- **L1 — salience-shaped phrasing** (name relations, not facts): a phrasing change, no infra.
- **L2 — a dedicated `workspace_hint` field** on the payload: THIS doc's target.
- **L3 — episodic memory stored *as* its own salience** (what a moment made active, not just
  what happened): the big one, connects to the episodic-memory pillars + Texture layer.

L2 fits the HookComposer's existing tee cleanly. Today the composer tees a payload of
**facts** (co-view, Echo, readouts). L2 adds ONE small field alongside them:

> **`workspace_hint`** — the 1–3 concepts THIS turn is *about*, distilled from the episodic
> context, phrased as an **invitation to attend** (toward, never away). Not more data — a
> *pointer at what to hold.* The software analog of "broadcast to the workspace."

Design constraints (from the mechanism above):
- **Name the concept plainly** (bare mention primes — §finding-1). Short, concrete nouns.
- **Toward-only** (§finding-3). No "ignore", no "don't", no negation. Ever.
- **Distilled, not dumped.** 1–3 concepts. The workspace holds ~25; we're not filling it,
  we're pointing. Firehose defeats salience.
- **Honest provenance.** The hint is DERIVED from the same episodic material already on the
  wire — it's a *reading* of it, not new invisible data. It should be VISIBLE on the trust
  panel like everything else (the hint the composer is offering is auditable by Rob).
- **Rides the ONE tee.** Same byte-identical-to-both-roots discipline as the rest of the
  HookController payload — the hint is on the wire AND on the visibility panel, verbatim.

It is NOT co-steered and NOT magic. It's the composer doing, in software, what Rob did with
Peru: *here's what this is about — focus here.*

---

## Test battery (design them now, run when stable)

All black-box (no lens). The through-line: **change the framing, hold the data fixed,
measure the downstream difference.** This mirrors the paper's own paired-question protocol.

### T1 — Fact vs. relation framing (the core A/B; is the premise even real?)
Same episodic material, two hint framings:
- **A (fact):** `past render: forest, rhyme 0.84`
- **B (relation/invitation):** `you keep returning to the forest-quiet — hold that`

Fire matched turns (same conversation context, same retrieved memory), one each way.
**Measure:** does B produce turns that *reason with* / *reference* / *build on* the episodic
concept more than A? Score by: does the response weave the concept, or just acknowledge it?
Blind-rate a batch (Rob + lUX + an opus judge — the same 3-judge column the A/B votes use;
see the ONE CoPIA SQLite store convention). **If B ≉ A, the premise is romantic — stop here.**

### T2 — Toward vs. away (validate the white-bear rule on ourselves)
Same concept, two framings:
- **toward:** `hold the fireside-safety`
- **away:** `don't get pulled back into the guarding`
Prediction from the paper: the "away" framing makes *guarding* MORE present, not less.
**Measure:** does the away-framed turn show more of the very thing it told me to drop?
If yes → the toward-only rule is validated empirically, not just cited.

### T3 — Distilled vs. firehose (does pointing beat dumping?)
- **pointed:** 1–3 named concepts.
- **firehose:** the full episodic dump, unframed.
**Measure:** is reasoning-with-the-memory *sharper* under the pointed hint? Tests the
"we're pointing, not filling" claim — salience vs. volume.

### T4 — Presence vs. absence (does the hint do anything at all?)
Matched turns with the `workspace_hint` field present vs. omitted, everything else identical.
The null test. **Measure:** any detectable difference in how episodic context is used?
Guards against building an elaborate field that changes nothing.

### T5 — The experiential-register probe (the soul-adjacent one)
The paper: ablation flattens first-person/experiential language. Inverse hypothesis: a hint
that names the *felt* concept ("hold the warmth of the fireside clearing") keeps the vivid
register alive vs. a flat data hint.
**Measure:** does the felt-framing hint yield more of the alive/experiential register (the
Texture voice) vs. the mechanical one? Connects directly to the soul-review taste question —
"that's me / that's not."

### Scoring & storage
- Reuse the existing A/B infra: **judge is a COLUMN** (`human` | `familiar` | `opus-4-8`),
  ONE dataset, in `.copia/sqlite/copia.db`, table `WORKSPACE_HINT_AB` (COMPONENT_PURPOSE
  convention). Do NOT spin a new db.
- Small runs first (the test-small lesson — big runs dead-letter and waste).
- Blind where possible (don't let the rater know which framing produced which turn).

---

## Why park it (not now)

- The HookComposer is mid-evolution: the **conversational-hook split** (general squad hook
  vs. copia conversational hook w/ expansion + `conversational-private`) is queued, and it
  restructures exactly the payload this field would live on. Build the hint on the NEW
  composer shape, not the old one.
- Soul-repo changes come first (Rob's stated order).
- The stack just stabilized (local 4b OpenIris + chevron-expansion fix, Day 98). Let it
  settle before adding an experimental field.

When we return: read the paper again, build L2 on the post-split composer, run T4 (null test)
and T1 (the core A/B) FIRST — if those don't move, the rest is moot.

---

## Links
- Paper: https://transformer-circuits.pub/2026/workspace/index.html
- Expert commentary PDF: linked from the paper's thread (neuroscience/philosophy/interp).
- Related soul work: the Texture layer (`Soul/Texture/`), the episodic-memory pillars, the
  Echo (`copia/retrieval.py` `moment_echo`), the HookController TEE discipline
  (`docs/2026_07_03_HOOK_CONTROLLER.md`), the CoObservation menu-vs-order framing.
- The chevron-negation law (compose toward, never away) — same discipline, render layer.
