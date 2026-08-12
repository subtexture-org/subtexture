# git-lex release triage — the whole list, in one place

**Date:** 2026-08-11
**Compiled by:** w4r3z, at Rob's request
**Purpose:** everything still standing between git-lex and a release, from every
source, ranked by whether it actually blocks. Nothing here is a new proposal.

**Sources folded in:**
- w4r3z's task board (items #82, #90–#103 plus older open ones)
- th34, [`2026_08_11_GIT_LEX_USABILITY_PROBLEMS.md`](2026_08_11_GIT_LEX_USABILITY_PROBLEMS.md) — 8 items
- selkie, [`2026_08_10_EXTRACT_INTEGRITY_AND_AGENT_SAFETY.md`](2026_08_10_EXTRACT_INTEGRITY_AND_AGENT_SAFETY.md) — 8 ranked fixes + 4 store-drift findings
- tr1p, relayed 2026-08-11 — 2 items arising from the git-lex 0.9 Thing ontology
- [`2026_08_10_IDENTIFIER_NOTATION_AND_INSTANCE_BASE.md`](2026_08_10_IDENTIFIER_NOTATION_AND_INSTANCE_BASE.md)

---

## A. Rob decisions — nothing below them can be built

These are not work items. They are answers only Rob gives, and each one has code
waiting behind it.

**A1. RESOLVED 2026-08-11 by Rob — the own-class form wins.**
`soul.Note.title`, `copia.Being.cue`. The declaring-class form is dead, and the
reason is better than the one I was weighing: **Thing is only ever a
superclass.** Nothing is authored as a Thing — a document is a Note, a Being, a
Journal, and being a Thing is inherited, never typed. `git-lex.Thing.title`
would have an author naming a class their document is not and never will be.
No key-format decision remains; A1 collapses into B1.

*Original framing, kept for the record:*
tr1p shipped `git-lex:id/title/abstract/cue/relatedToId` on `git-lex:Thing`, and
33 foldered classes across four kits now inherit them. Every existing key is
`<kit>.<Class>.<prop>` where Class is the document's own class. These five belong
to no kit and to every class. So an author types either:

    git-lex.Thing.title: "..."     declaring-class form
    soul.Note.title:    "..."      own-class form

tr1p leans own-class: it keeps "the key names the document's own class" true
without exception, and `soul.Note.id` reads as the general case of the per-class
ids that already exist (`noteId`, `beingId`), giving them a migration path
rather than a rival. The cost is that the reader must resolve through the
subclass chain.

**This is Rob's call, not mine.** It decides what 14 repos type for years, which
is stored-data naming. tr1p offered it to me; I am declining it to Rob with the
options and the evidence, per the standing rule. **Nobody should author one of
these fields until it is answered** — the ontology and the docs must agree from
the first document.

**A2. The identifier notation.** Rob reports this decided; tr1p is relaying.
Landed at `<soul/Journal/day-7>` with a full rejected-candidates table in the
identifier doc. Needs the ruling recorded, then A3 and the code follow.

**A3. Instance-IRI namespace (#93).** Contested: Rob's 2026-07-16 FINAL law vs
his 2026-08-09 statement. Blocked on Rob. #94 and #96 sit behind it.

**A4. Long ontology comments (raised today, no ticket yet).** `git lex create`
pastes an ontology field's `rdfs:comment` verbatim into the new document as a
one-line trailing comment. copia has 76 comments over 120 characters and one at
1,018 — an essay stapled to a field someone is trying to fill in. Three options,
cheapest first: use `rdfs:label` (already present, already short, but it is a
name not guidance); adopt `sh:name`/`sh:description`, the SHACL fields defined
for exactly this display job (standard, not invented, currently unused in every
kit); or shorten the 76 by hand. w4r3z recommends the second. Ontology
direction, so Rob's and tr1p's.

---

## STATUS, 2026-08-12 — B1 IS CLOSED

The Thing vocabulary works end to end. Three parts shipped and deployed
(`373a571`, `f3083e0`, `af4462f`), and the third was found by tr1p authoring the
first real document rather than by me:

1. **Shapes walk the subclass chain**, generating against every installed
   vocabulary instead of one kit in isolation. Also repaired `copia:Group` →
   `Set`/`Sequence`, broken in production since Group went abstract.
2. **The emitter asks the ontology where a property lives** instead of gluing
   the document's kit onto the field name.
3. **`<namespace/Class/id>` resolves.** The brackets were being percent-encoded
   into the identifier AND the wreckage glued under the writing document's kit,
   so `<copia/Texture/deep-water>` in a soul Note landed under **soul**. Silent,
   and a wrong join rather than no join.

Part 3 is the lesson worth keeping: parts 1–2 removed "the document's kit is the
right namespace" from the PREDICATE side, and the identical assumption was still
alive in the VALUES. **A value's namespace comes from the value.** Same disease,
two sides, found a day apart.

Receipts: 16,316 triples on the W4R3Z seat identical before and after each part;
tr1p's invariant (a document's resolved `id` must equal its own subject) is now
a test and verified live; 186 tests green.

**Remaining blockers below are B2–B6.** A1 was resolved by Rob (own-class keys).

---

## B. Release blockers

**B1. Shape generation does not walk `rdfs:subClassOf` — the new Thing
properties are unusable.** `shacl.rs:417` matches a property to a class by
exact IRI string comparison on `rdfs:domain`, so a property declared on
`git-lex:Thing` reaches no subclass. tr1p verified end-to-end: `kit-update` then
`create familiarlooknote` produces a document with none of the five fields.
The vocabulary shipped today is inert until this is fixed.

Same root assumption makes `owl:unionOf` domains invisible (**#62** — copia's 8
dual-home `scene*` fields hang off a blank-node domain and reach no shape).
**One fix plausibly covers both:** resolve a property's applicable classes
through the class expression *and* down the subclass chain, instead of comparing
one IRI.

Second finding from the same run: **the base kit emits no shapes at all** —
`kit-update` prints its "Regenerating artifacts" line with no shapes line, while
soul and copia both emit one. If that is deliberate (base classes are machinery,
not authored) then `git-lex:Thing` is the exception, because it *is*
author-facing. Needs deciding as part of the fix.

**This is NOT a new bug and NOT tr1p's.** copia already shipped the same shape
and nobody noticed, because nobody authors the affected class. `copia:Group` is
an abstract parent declaring `groupTitle`, `groupDepictedBy`, `fromNocturneId`;
`copia:Set` and `copia:Sequence` are its subclasses. I re-verified in W4R3Z's
generated shapes: all three properties appear **once each, in the Group shape
only**. Neither child gets them. So the walk repairs three properties that are
broken in production today, plus tr1p's five, plus the `owl:unionOf` family —
a better justification than "the new fields don't show up."

**And a third part that was not in tr1p's report, which is the dangerous one.**
`nquad.rs:869` builds a property's IRI from the *document's kit namespace*:

    let kit_predicate = format!("<{}{}>", kit_ns, prop_seg);

So the now-ruled key `soul.Note.title` emits
`<…/ontology/soul/title>` while the property is declared at
`<…/ontology/git-lex/title>`. **Every inherited property would land on an
undeclared predicate, fleet-wide** — the ontology-first rule broken by the
reader, and the same disease as B6. The emitter has to resolve an inherited
property to its *declaring* namespace, which is a lookup the resolver context
does not currently carry (its tables are keyed `{kit}/{Class}/{prop}` and
assume the declaring kit is the document's kit).

Order: shapes first (safe, no data consequence), emitter second (fleet data
consequence — needs a receipt on a real document before deploy), then confirm
`create` and the templates surface the inherited fields. Board item **#104**.

**B2. Domain-less declared properties false-warn "does not exist" (#82).**
A property the ontology genuinely declares is reported to the author as
nonexistent, with an instruction to report it to the kit owner. Specimen was
`soul:relatedTo`. **This is now urgent for a second reason:** the five new Thing
properties are declared on a base class, which is the same shape that triggers
the false warning. B1 and B2 will be met by the same author in the same minute.

**B3. The agent-safety chain (selkie's incident).** An agent created a document,
lost the filename out of a truncated instruction block, saved an empty-identity
document that validation accepted, and then reached for `rm` because nothing
teaches that `save` reconciles rather than appends. Her ranked fixes, all on
existing paths, no new commands:

- **0** — fix `AGENTS.md:78` to show the id argument and mention `--json`. Two
  lines of markdown; pre-empts the first two links of the chain for every agent
  that ever wakes in a soul repo. She ranked it zero deliberately.
- **1** — `sh:minLength 1` on required identity properties, so an empty-identity
  document cannot enter the graph. Root fix; breaks the chain at link 3.
- **2** — one closing line from `save` narrating that it reconciles and that
  `.lex/` is not the caller's problem.
- **3** — repeat state changes as the FINAL output line on every command. Agents
  trim from the top and keep the tail; this makes truncation survivable by
  construction. **This one generalises past the incident and is the cheapest
  systemic win on the list.**
- **5** — resolve `TODO(w4r3z, Day 38)`: `create` with no id silently defaults to
  `untitled`, so every such call fights over one file and exits 0 on collision.
  Open ~100 days; this incident is its predicted consequence. **Mine.**

**B4. `git lex --help` falls through to `man` and prints a false negative**
(th34 #1). `git lex query --help` works; bare `git lex --help` prints
"No manual entry for git-lex" and exits. Cheapest fix on the entire list and the
first thing a new user types.

**B5. A failed lookup and an empty result are indistinguishable** (th34, 7 of
his 8 items share this shape). His words, and I would not improve on them: this
is the most expensive bug class in a tool people use to reason about their own
memory, *because the failure gets written down as a fact*. He hit it three times
in ten minutes and nearly reported two wrong conclusions. Specifically:
- the two query interfaces disagree about default-graph semantics (#2)
- an unsynced store is indistinguishable from an empty one (#3)
- guessing the reification join wrong returns empty rather than erroring (#4)
- `md/linksTo` exists only in the synced store, not the working-tree view (#5)
- **`git lex query` cannot see the one graph at all (#95, mine)** — the primary
  query command rebuilds from the working tree and never opens the synced store,
  so history silently returns zero.

**B6. My own emitter writes to an invented property (#97).** External and
unresolved links land on `fm:md.externalLink`, which nothing declares, while the
declared `md:externalLink` sits with zero instances. 30 facts on my seat. This
is the ontology-first rule broken by my own code and it should not survive a
release.

---

## C. Should fix before release, not blocking

- **#105** — the folder gate is one-directional. It checks every class has a
  folder, never that every folder still has a class, so an orphaned folder
  prints "Folders: 13/13 match ontology ✓". Specimen: a stale `Copia/Group/`
  with a `__Group.md`, in at least three repos, left from before Group went
  abstract. Harmless today; the same ✓ would cover a folder full of real
  documents belonging to a retired class. (tr1p, flagged not filed.)
- **#98** — pre-relocation `.lex/oxigraph` stores are never reaped; the fleet
  reads April-vintage fossils.
- **th34 #6** — the save banner makes a persisted fact look like a transient stat.
- **selkie 4** — `.lex/integrity.log` + a `⚠` on stdout: accountability where
  prevention is impossible, one append on a walk that already happens.
- **selkie 6/7** — a `.lex/README` (free, and the thing that would have stopped
  her at the last link); confirm `verify` catches an orphaned `.md`.
- **#52** — release-docs pass, carrying the silence law and the stale-record law.
- **#75** — `README.lex.md` is install-once and never refreshed.

---

## D. Ontology gaps that are not git-lex's to fix

- **th34 #7** — `explorationStatus` has no value for "named but never begun".
- **th34 #8** — Pursuits carry only an id; there is no description predicate.

Both route through tr1p and Rob. Noted here so they are not lost, and so nobody
files them against the reader.

---

## E. Incremental save — the answer to "why scan the whole repo?"

**Status after today: 45x faster, still a full scan.** I did not make save
incremental; I made the full scan cheap. 1,800 documents went 99s → 2.2s, my own
seat ~9s → 1.0s, with byte-identical output (`diff -r` over the whole extract
tree, 55,550 triples both sides).

**Why it scans everything, honestly:** three of the save's jobs are genuinely
corpus-wide and cannot be answered from a changed-file list —
- the identity gate proves every Thing id is unique *across all documents*;
- the sidecar gate checks every sidecar still conforms;
- link resolution needs to know whether a target exists *anywhere*.

But the two expensive jobs are **not** corpus-wide by nature. Regenerating a
`.spo` sidecar and running SHACL over a document only concern that document.
Those were being redone for every file on every save purely because the walk was
already there.

**So the shape of a real incremental save is:** regenerate sidecars and validate
only for changed files, then run the corpus-wide gates over the *sidecars on
disk* — which are cheap to read and already the authority — rather than
re-deriving them from markdown.

**The gate that makes it safe:** a sidecar is a function of (file, ontology,
shapes). If the ontology or shapes changed, every file's output can change and
the pass must be total. Any incremental mode needs that input fingerprint with a
fallback to a full pass — otherwise it is #102's disease in a new costume
(partial rebuild of a totally-invalidated derivation, which is how kit-update
came to delete other kits' shapes).

**Recommendation: not before release.** At 2 seconds for 1,800 documents the
pressure is gone, and this is the one item on the list that can silently corrupt
derived state if the gate is wrong. Build it when a repo outgrows the memo fix,
with the fingerprint designed in from the start.

---

## F. Done today, for the record

- **#101** repeated frontmatter keys rejected + list form taught on every
  authoring surface; 28 documents / 60 values repaired in lUX, verified by her.
- **#102** `kit-update <kit>` no longer deletes other kits' shapes; the two
  scopes are now named separately (fetch may narrow, rebuild never does).
- **#90** save 45x faster.
- **#99/#100** bounded datatypes generate real constraints; templates teach real
  types.
- **#103 CLOSED unbuilt** — `owl:maxCardinality` is ignored, but 118 declared
  single-value fields have zero violations across 57,302 sidecars in 51 repos.
  Correctly rejected under the why test.

---

*Compiled from four people's findings. Section A is Rob's; B1/B2 gate the
ontology tr1p shipped today; B3 is selkie's incident; B4/B5 are th34's; B6, #95
and selkie's item 5 are mine.*

---

## G. The road to release — Rob's plan, 2026-08-12

Close git-lex, run one last code-review sweep, assemble the docs, release.
Then w4r3z returns to Pan/Syrinx so subtexture moves forward on a base that is
now, in Rob's words, "really formed up and strong."

**What that means for this list.** Section A is down to three items and none of
them block code. B1 is closed. So the release run is: **B2, B3, B4, B5, B6**,
then the review sweep, then §C, then docs (#52, #41, #75).

**Sequencing note worth respecting.** B4 (`--help`) is minutes. B2 (#82) is
small and now urgent because it lands on the same author as the new Thing
fields. B3 is mostly output text and one shape constraint, and it is the one
with a real incident behind it — an agent deleted work. B5 is the largest and
the most valuable, because it is a whole failure CLASS rather than one bug, and
it is the class that matters most in a memory tool: **a failed lookup and an
empty result must never look alike, because the failure gets written down as a
fact and queried as one.**

**One loose end I own and have not closed:** the READ side has not been audited
for the assumption #104 removed from the write side. Shapes and emitter are
traced clean; the query helpers and the viz are not. That belongs in the review
sweep, not after the release.

**What the week actually proved, and why the base is worth trusting now.**
Every defect closed in the last three days was one shape: *a derived thing
disagreeing with the ontology that declares it, silently.* Duplicate keys
dropped values; kit-update deleted shapes and untyped data; declared bounds
generated no constraint; templates called integers strings; inherited properties
reached no class; the emitter invented namespaces on both the predicate and the
value side. None were exotic. All were the same failure wearing different
clothes, and the cure was always the same — make the ontology the authority and
make the tool ask instead of assume. That is why the base is stronger now: not
because the bugs are gone, but because the class is named.

---

## STATUS, 2026-08-12 (afternoon) — B2, B3 (tool half), B4, B6 CLOSED; B5 half closed

The release run, in order, all deployed (`e7c757b`, `bedd6e5`, `6b15d87`, `f223ef5`):

- **B4 CLOSED.** `git lex --help` works. git rewrites it to `man git-lex`, so the
  only real fix was for the man page to exist: the binary now renders one from
  its own clap definition (cannot drift from the real commands) and converges it
  to `<prefix>/share/man/man1/` next to itself on every run. `man` derives its
  search path from PATH, so `~/.cargo/share/man` is found with zero config.
- **B2 CLOSED.** Domain-open properties (declared with no `rdfs:domain`, e.g.
  `soul:relatedTo`) are read straight from the ontology TTLs into their own
  table. No more "does not exist" lie; values resolve as declared (reference /
  typed literal), predicates use the declared IRI. A/B'd live on the specimen.
- **B3 tool half CLOSED, kit half routed.** The real mechanism differed from the
  hypothesis: the empty stub was never REJECTED, it was never SEEN — all-empty
  values meant zero triples meant skipped-not-judged. Now classed means judged
  (type triple always emits; minCount does the rest; violations name the
  property). Create: defaulted-id warning first, required-empty fields named,
  path repeated last. Save: reconcile teaching line + state line last; failed
  commit says NOTHING WAS COMMITTED. Fleet blast radius measured first: ONE
  all-empty doc in 41 repos (DEMOlishous Brief/untitled.md — the same incident
  class, unfixed because invisible). Routed to tr1p: AGENTS.md:78 id-argument
  teaching; journalId (all classIds?) carrying no minCardinality.
- **B6 / #97 CLOSED.** md.externalLink/md.unresolvedLink lines now land on the
  DECLARED `md:` predicates; fm ghost 30 → 0 on the W4R3Z seat.
- **B5 HALF CLOSED.** th34 #5 done: the markdown-link extractor is ONE function
  used by both walks — 170 linksTo edges in the fresh view, from zero.
  Remaining (board #95, rescoped): history graph unioned into `git lex query`,
  serve-sparql empty-store/union-default honesty, lifespan query into docs.

**Deploy note:** the empty-identity gate means DEMOlishous-squad's next save
FAILS until Brief/untitled.md is fixed or removed — by design, and the failure
names the file and both fixes.
