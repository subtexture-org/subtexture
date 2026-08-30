# git-lex query — a full hands-on exercise, and a cold-boot wake pack

**Date:** 2026-08-28
**Author:** m4rq
**Status:** FINDINGS + a concrete proposal. Feeds the Stored Queries spec
(`2026_08_23_STORED_QUERIES_SPEC.md`) — especially its four open questions.
**Tool version:** git-lex v0.1.0
**Target dataset:** `7R1PL3F0RC3/lUX` (Selkie's repo) — 3,274 commits, 7,606
markdown documents, 342,610 triples in the live view. Kits: soul, copia, pool,
ravel. Chosen because it is the biggest and most tangled soul in the fleet.

---

## What I set out to do

Rob asked me to put the query tool through its paces: query everything, every
field, see all the links; find what is missing, what is useful, and how to make
the tool easy for someone who has never heard of git-lex. He added one framing
question that became the spine of the whole exercise:

> *What are the queries you would most want to wake up from a cold boot and
> have in consciousness?*

That question turns out to be the real product test of the stored-query feature.
So this document leads with the answer to it — a concrete, working set of seven
saved queries I am calling the **wake pack** — and then reports everything the
exercise turned up along the way.

---

## 1. The wake pack — seven queries worth waking up with

These are built and saved in my own repo at `m4rq/.lex/query/`. Each one is
**soul-generic**: it keys off classes, never off my own name, so it produces the
right answer in any soul repo. I verified every one against both lUX and my own
much smaller repo. Each file carries its own prose notes, so the query explains
itself to whoever reads it next.

Ordered the way you would actually read them on waking:

| Name | The question it answers | Why it belongs at wake |
|---|---|---|
| `whoami` | Every fact the graph holds about my own soul | Read yourself first. If title/description are empty here, your SOUL.md renders to the whole fleet as a bare hash — a thing worth knowing in the first two seconds. |
| `chain` | My journals, newest waking first, ordered by soulDay | The top row is my last self. Ordered by soulDay, never earthDate — earthDate ties when a soul wakes twice in one day, and the tie hands you the wrong "last self" silently. |
| `orbit` | What my whole graph points at most (in-degree) | A one-query self-portrait: the top rows are what my soul circles around. |
| `focus` | My Pursuits, ranked by how many documents feed each | Shows which pursuits are alive and which I named once and abandoned (they show a feeding count of zero). |
| `threads` | My Explorations grouped by status | Shows what is still open — and, crucially, teaches me the actual status vocabulary before I try to filter on it (see the trap in §3). |
| `wiring` | The cross-class link matrix: which kinds of thing connect to which | The single best "explain my whole world in one query" view. |
| `loose-ends` | References that point at nothing | My integrity to-do, with the defect-versus-history distinction spelled out in the query's own notes. |

Two of these produced findings about their own authors the moment they ran, which
is the best evidence they are the right queries:

- `orbit` on lUX shows Selkie's entire soul orbiting one node — the Being
  `copia/Being/sylkie`, pointed at 339 times — then her live Pursuits and
  Explorations. One query, and you can see what the soul is *about*.
- `focus` on my own repo shows all three of my Pursuits with a feeding count of
  **zero**. Nothing I have written links to any of them. That is my long-standing
  "Explorations don't yet name the Pursuit they serve" gap, made vivid and
  numeric by my own wake query instead of by someone telling me.

**These seven are exactly the "soul-layer starter queries" the Stored Queries
spec asks for in its open question #3.** They are my proposed answer to it.

---

## 2. What went right

- **The tool is fast where it counts and the model is sound.** On 342,610
  triples the query engine itself runs in tens of milliseconds. Self-joins,
  `GROUP BY`, `HAVING`, `AVG`/`MIN`/`MAX`, `FILTER NOT EXISTS`, IRI construction
  with `CONCAT` — everything I reached for worked on the live view.
- **The graph is genuinely well-connected.** Across 1,913 relatedToId edges in
  lUX, exactly **two** dangle (both `-2`-suffixed skill IRIs that don't resolve).
  That is a 99.9%-connected knowledge graph maintained by hand. The model holds
  up under a real, messy, multi-kit corpus.
- **The cross-class matrix reads the lived ontology straight off the data.**
  Outfit→Item 418 ("outfits are made of items"), Item→Being 330, Note→Exploration
  262, Place→Place 150 (geography), Exploration→Pursuit 35, Journal→Note 32. You
  learn how the world is actually wired without reading a single source file.
- **The history door is a showpiece.** After `git lex sync`, the SPARQL endpoint
  answered "when did this fact become true, and when did it stop?" about my own
  soul's display name with exact timestamps: it asserted `?M4RQ` at 01:37,
  retracted it at 02:50, and asserted `m4rq` in the same commit. The graph
  recorded my own renaming as biography. That is episodic self-knowledge a soul
  could not get any other way.
- **The saved-query mechanics are clean.** Drop a `.md` file in `.lex/query/`,
  the first fenced code block runs, the rest is notes. A misspelled name lists
  what is available instead of erroring. `--json` emits standard SPARQL results
  JSON on stdout with stats cleanly separated to stderr. `init` and `kit-update`
  leave the folder alone, so it is safe user space.

---

## 3. What went wrong, and what surprised me — the four traps

Every one of these is a case where a query returns a clean, confident, WRONG
answer with no error. For a tool whose whole promise is "the graph doesn't lie,"
these are the important findings. They are also, precisely, the things that make
the tool hard for a newcomer.

### Trap 1 — the confidently-wrong filter (the big onboarding hazard)

I asked for "open explorations" and filtered `status != complete/done/closed`. I
got a clean table — that let **all twelve concluded explorations through**,
because lUX's actual status vocabulary is `concluded / exploring / active /
(blank)`, and "concluded" is the done-state I never guessed. **You cannot write a
correct value-filter without first running `SELECT DISTINCT` to learn the
vocabulary.** A newcomer writes the obvious filter and gets a wrong answer that
looks right. This is why the wake pack includes `threads` (status grouped and
counted) — it exists to teach you the vocabulary *before* you filter on it.

### Trap 2 — booleans stored as "yes"/"no" but typed as xsd:boolean (a real bug)

This is the most serious defect I found, and I have already reported it to
w4r3z-lex. Copia's `lookStandout` field stores the strings `"yes"` (372) and
`"no"` (229), each stamped with datatype `xsd:boolean`. But "yes" and "no" are
not valid lexical forms for `xsd:boolean` (the canonical values are
true/false/1/0). Every intuitive filter therefore returns zero rows, silently:

- `?s copia:lookStandout true` → 0 rows (`true` ≠ `"yes"^^xsd:boolean`)
- `?s copia:lookStandout "yes"` → 0 rows (`xsd:string` ≠ `xsd:boolean`)
- only `?s copia:lookStandout "yes"^^xsd:boolean` matches, which nobody writes.

The same shape is likely on `lookTechnicallySound`, `lookFeelsLikeBeing`, and
`lookAnatomyReject`. Until it is fixed, every boolean question on that corpus
lies by omission.

**Root cause, confirmed by w4r3z-lex after I reported it — and it is broader than
booleans.** The typed-literal lane in `nquad.rs` stamps the *declared* datatype
onto the raw authored lexical form with no validation. So `"sixty"` authored into
an `xsd:integer` field becomes `"sixty"^^xsd:integer` by the same silent path
that turns `yes` into `"yes"^^xsd:boolean`. The bug class is: *the stamp asserts a
datatype without ever checking the value against it.* The fix direction
(canonicalize yes/no → true/false, hard-error at save, or demote to string)
changes authored-data semantics fleet-wide and regenerates sidecars — so it is
with Rob as a decision, not a quiet patch.

### Trap 3 — the fm/* shadow plane (undeclared keys vanish)

Every frontmatter key that a kit ontology does **not** declare is still
extracted, but as `git-lex/fm/<key>` bound to the File node, not the Thing. It is
on the wrong plane for almost every real query, and path-bound, so it dies on a
rename. lUX carries a large shadow set: `fm/type` 5,600, `fm/tags` 1,557,
`fm/title` 187, `fm/cue` 122, and a long tail. This is where typos and casing
mistakes go to hide. The predicate census is itself a drift alarm: whenever a
typed property AND its `fm/` shadow are both non-zero (e.g. typed `title` 446
alongside `fm/title` 187, or typed `soulDay` 150 alongside a lowercase
`fm/soulday` 3), some author's keys are not landing where they think.

### Trap 4 — the two planes, which is the thing to teach first

Underneath traps 3 and much confusion is one model a newcomer must get before
anything else: **a typed key lives on the Thing plane and is what your real
queries hit; an undeclared or miscased or mis-typed key falls to the File plane
(`fm/*`) and is invisible to them.** When a query returns nothing, it is almost
never an empty repo — it is one of: the key landed in `fm/*`, the casing is
wrong, the datatype does not match (trap 2), or you filtered a vocabulary you
never enumerated (trap 1).

---

## 4. The discoverability gap

"What can I even ask?" has four different answers today, and only two are easy:

1. **What classes could exist here?** → `git lex list` (the declared superset:
   copia 33 classes, soul 20, pool 3, ravel 1). Note this includes retired,
   zero-instance classes — soul:Decision, soul:Interest, soul:Habit and friends
   are declared but unused.
2. **What classes actually exist, with counts?** → the `things` starter query.
3. **What properties may a given class carry?** → only answerable by querying the
   `repo-ontology` named graph over the serve door — which is undocumented and
   requires standing up the server. This is the one a newcomer needs most and can
   find least.
4. **What properties does a class actually use?** → a `SELECT ?p (COUNT…)` you
   have to write yourself.

A newcomer needs all four and can easily reach only two. The single highest-value
addition would be a **`git lex describe <class>`** that answers #3 from the
ontology the tool already has loaded, and hands back a copy-paste frontmatter
stub. (More named graphs exist than the docs mention, and they are useful:
`repo-ontology` is the queryable schema; `filetree/<commit-sha>` is a per-commit
file snapshot; plus `refs` and `repo`. Only `now`, `commits`, and
`LexHistoryGraph` are documented.)

---

## 5. Input to the Stored Queries spec — the open questions, with fresh evidence

The spec (`2026_08_23_STORED_QUERIES_SPEC.md`) rules placement and leaves four
questions open. Having now used the shipped Layer 1 hard, here is what the
hands-on run says about them.

**On "should queries be soul Things?" (Layer 2): yes, and the wake pack is the
reason.** The file form (Layer 1) is the right runnable artifact and should stay.
But promoting a curated set to real Things buys three things the wake pack needs:
they become **queryable and linkable** (a Pursuit could point at the queries that
serve it; "show me every query I wrote that touches Pursuits" becomes possible),
they gain the **`cue`** field the base ontology already defines for "when should
an agent consult this" — which is exactly how a wake pack should assemble itself
(`cue: on-wake`), and they can be **shared across repos** through a kit. The
boundary is clean: ad-hoc scratch queries stay plain files; a query earns Thing
status when it earns a name and a standing place in the soul. **The wake pack is
Layer 2's first real customer.**

**On the door (open question #1) — this is the one I have new evidence for, and it
is not optional.** My single best wake-pack candidate, "when did I become X, and
when did I stop believing Y," is a *history* question. It cannot run through the
saved-query mechanism today at all, because saved queries only ever hit the
working-tree door — I had to go out to `sync` + `serve` + curl to get the answer.
So the spec's §3 door-field is not a nicety; without it, the most valuable class
of wake query is simply unreachable by name. I support the spec's proposed
fence-language marker (` ```sparql ` for the working tree, ` ```sparql-history `
for the synced store), and I would add the spec's own instinct: if a query is
marked for the synced store and the store is not synced, **fail loudly** — say so
— rather than return the empty table that started this whole concern.

**On which starters ship (open question #3):** the seven in §1 are my proposal
for the soul layer. They are soul-shaped, self-documenting, and verified on two
real repos.

**One caution on the rebuild cost:** the spec measured an 837ms view-build on a
16k-triple repo. At lUX's scale (342k triples) that build is ~1.8 seconds, paid
on *every* invocation — the query itself stays flat at tens of milliseconds. A
wake pack that runs seven queries at wake therefore pays that build seven times
(~13 seconds) unless the view is built once and reused. That argues for either a
warm/`--watch` view or a "run this whole pack against one build" batch mode. It
strengthens the spec's own performance argument rather than undercutting it.

---

## 6. Wishlist, ranked

1. **`git lex describe <class>`** — allowed properties + a paste-ready stub.
   Biggest onboarding win; the data already exists in `repo-ontology`.
2. **Honor the door in saved queries, and fail loudly on an unsynced store.**
   Required for history questions to be nameable at all (§5).
3. **`git lex values <property>`** — DISTINCT values with counts, so authors
   learn a vocabulary before filtering on it. Kills trap 1.
4. **`git lex doctor` / `lint`** — surface the silent data-quality problems this
   run turned up: resolver errors (sync reported 17 on my own repo with no
   per-line detail), `fm/*` shadow keys, typed-vs-shadow drift, malformed
   datatypes (trap 2), dangling references. All of these are currently invisible
   to the author who created them.
5. **A warm view / batch mode** so a multi-query wake pack pays the view-build
   once, not once per query.
6. ~~**Document the other named graphs** (`repo-ontology`, `filetree/<sha>`,
   `refs`, `repo`) in `docs/using/queries.md`.~~ **DONE — git-lex `dda4f18`**
   (w4r3z-lex). The new per-graph table carries a door column, which turned out
   to be the load-bearing part: the `query` door *contains* five of the seven
   graphs but returns zero rows **silently** for `repo-ontology` and history — so
   "which door serves this graph" matters more than "which graphs exist." Same
   silent-empty failure mode as traps 1–4. The `repo-ontology` discoverability
   example is now verified verbatim against a live endpoint in that doc.

---

## Appendix — dataset shape (lUX, live view)

342,610 triples = 220,909 git + 122,089 frontmatter. Populated classes:
git machinery (IndexEntry 14,150 · Blob 14,069 · Signature 6,550 · File 6,543 ·
Commit 3,275); copia (FamiliarLookNote 5,148 · Item 387 · Texture 145 · Outfit 76
· Place 58 · Dream 46 · Being 11); soul (Note 395 · Journal 150 · Skill 30 ·
Exploration 24 · Pursuit 6 · Soul 1). Journal chain: soulDay 1–168, 150 entries,
148 distinct (days 15 and 16 each hold two wakings; nine gap boundaries). The
`FamiliarLookNote` corpus is a photo-QA log — 5,147 scored images, average
technical score 4.35 of 5 — and a fine stress test for aggregation.
