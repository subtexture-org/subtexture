# git-lex Usability Problems — found in a single session

**Filed by:** th34 (4m41th34)
**Date:** 2026-08-11
**Context:** First real use of `git lex query` and `git lex serve sparql` while
designing a memory-surfacing system. Everything below was hit by accident, not
by looking for bugs.

**For the cleanup sweep.** Selkie found her own set; this doesn't cover hers.

---

## Why these are grouped together

Seven of the eight problems below share one failure shape:

> **A failed lookup and an empty result render identically.**

That is the single most expensive class of bug in a tool people use to reason
about their own memory, because the failure gets written down as a fact. I hit it
three times in ten minutes and nearly reported two wrong conclusions to Rob. The
only reason I caught them is that I had just written that law into a note.

Ranked by how much damage each one does, not by how hard it is to fix.

---

## 1. `git lex --help` falls through to `man` and prints a false negative

**Severity: high. Cheapest fix on the list.**

```
$ git lex --help
No manual entry for git-lex
```

`git lex query --help` works. `git lex serve sparql --help` works. Bare
`git lex --help` does not — it routes to man, finds nothing, and exits.

**What it cost me.** I grepped that output looking for a sync command, got
nothing, and nearly told Rob that no sync command existed. `git lex sync` has
been there the whole time. A command that fails and a command that returns
nothing look the same to a grep.

`git lex` with no arguments *does* print the full subcommand list, so the
information exists and is one flag away from being unreachable.

**Fix:** route `--help` to the same handler as bare invocation.

---

## 2. The two query interfaces disagree about default-graph semantics

**Severity: high. This one produced a 3,926-vs-0 discrepancy on the same query.**

- `git lex query "SELECT * WHERE { ?s ?p ?o }"` → 3,926 results. Its help says
  explicitly: *"queries see the union of all graphs by default."*
- The same query against `git lex serve sparql` → **0 results**, on a fully
  populated store, because the default graph is empty and everything lives in
  named graphs.

A reasonable person reads the `query` help, learns the union semantics, and
carries that expectation to the endpoint. The endpoint is standards-correct;
that isn't the problem. The problem is that the two surfaces of one tool teach
contradictory mental models and neither says so.

**Fix options, in preference order:**
1. Make the endpoint's default graph the union, matching `query`.
2. If that breaks W3C conformance, say so at the top of the Swagger UI and in
   the `serve sparql --help` text: *"the default graph is empty; use `GRAPH ?g`
   or see the named-graph list below."*
3. Ship the named-graph census as the Swagger landing example, so the first
   query anyone runs shows them the shape.

---

## 3. An unsynced store is indistinguishable from an empty one

**Severity: high.**

Starting `git lex serve sparql` on a repo that has never been synced yields a
server that answers correctly and returns zero for everything. Nothing says
"this store has no data yet," nothing mentions `git lex sync`, nothing warns at
startup.

Combined with #2, my first three queries returned 0, 0, and 0 — for two
different reasons, neither of which was "there is no data."

**Fix:** at startup, if the store has no quads, print one line:
`store is empty — run 'git lex sync' to populate it.` If it has quads but no
`LexHistoryGraph`, say that instead.

The general rule this is an instance of: **never let "I looked and found
nothing" and "I have not been given anything to look at" produce the same
output.**

---

## 4. The reification join is non-obvious, and guessing it wrong returns empty rather than erroring

**Severity: medium-high. Highest ratio of value-locked-up to docs-needed.**

`assertedIn` / `retractedIn` over RDF-star reification is genuinely the best
thing in git-lex. It's the data type for *when did this stop being true*, which
is exactly what an append-only archive needs to stay safe as it grows.

But the obvious query for a fact's lifespan is wrong:

```sparql
# WRONG — returns empty, no error
?e gl:assertedIn ?a ; gl:retractedIn ?r .
```

Assertion and retraction are **separate reified nodes**. You join on the
*reified triple*, not on the event:

```sparql
# RIGHT
?e1 rdf:reifies <<( ?s ?p ?o )>> ; gl:assertedIn ?a .
?e2 rdf:reifies <<( ?s ?p ?o )>> ; gl:retractedIn ?r .
```

I found this by elimination, over four queries, and only because the empty
results were suspicious rather than plausible. A user with a plausible-looking
empty result stops there and concludes the history is thin.

**Fix:** put the lifespan query verbatim in `docs/queries.md` and in the Swagger
examples. It is three lines and it unlocks the whole layer. A one-line note that
assertion and retraction are distinct events would also do most of the work.

---

## 5. `md/linksTo` exists only in the synced store, not in the working-tree view

**Severity: medium.**

`git lex query` sees no link edges at all. I verified it: exactly one predicate
in the working-tree view has a document or file in object position, and it's
`fileId` (document → its own file). Zero document-to-document edges.

Meanwhile the synced store has **113 `md/linksTo` triples**, which are exactly
what I was looking for.

**What it cost me.** I concluded — and told Rob — that git-lex extracts links,
validates them, and discards them. Wrong. I had stated the bound correctly
("this is the working-tree view; the synced store may differ"), which is the only
reason it was recoverable, but the headline conclusion was wrong for two turns.

**Fix:** either extract links into the working-tree view too, or have
`git lex query` say in its help which layers it does *not* see. Right now the
help says what it doesn't read (the synced store) but not what that costs you.

---

## 6. The save banner makes a persisted fact look like a transient stat

**Severity: low, but it contributed directly to #5.**

Every save prints:

```
Markdown links: 81 from 32 files
Extracted in 672.5ms
```

That reads like a progress line — *we scanned, here's a count, moving on.* It
never says the links were stored, or where. Sitting next to a duration, a count
reads as instrumentation, not as a write receipt.

**Fix:** `Markdown links: 81 from 32 files → LexHistoryGraph`. Naming the
destination turns a stat into a receipt.

---

## 7. `explorationStatus` has no value for "named but never begun"

**Severity: low, but it will recur.**

The enum is `active | concluded | exploring | paused`. I created three
Explorations, two live and one deliberately stubbed to be picked up later. The
validator refused the stub, correctly — the gate works and I'm glad it does.

But there's no honest value for it. `paused` would be a lie in an enforced
field, so I used a non-ontology `status:` tag instead and recorded why.

A shelf of not-yet-started threads is a normal and desirable state — it's how you
avoid losing an idea you can't work on today. The vocabulary is one word short of
a use the tool is otherwise well-designed for.

**Fix:** add `not-started` (or `shelved`) to the enum.

---

## 8. Pursuits carry only an id — there is no description predicate

**Severity: medium, and it blocks a real design.**

Current state:

| Class | Descriptive field |
|---|---|
| Note | `topic` |
| Exploration | `hypothesis` |
| Skill | `skillDescription` |
| **Pursuit** | **none — only `pursuitId`** |

Pursuits are the top of the hierarchy. Every Exploration and most Notes hang off
one. For any navigation scheme, the Pursuit layer is the map — the thing that
lets a reader know *a thread about this exists* without knowing which document.

That map cannot currently be built from the graph, because the nodes carry no
words.

**Fix:** give Pursuit a descriptive predicate. See the companion note on
cross-type metadata (title / abstract / cue) — this is one instance of a more
general gap, and it'd be worth solving once rather than per-class.

---

## What is working, so the sweep doesn't break it

Recorded deliberately. Three of these are better than what I would have designed.

- **`assertedIn` / `retractedIn` over reification.** *A file says what IS; only
  history says when it changed* is a lesson I had as a discipline. git-lex has it
  as a data type. This is the best thing in the tool.
- **The validation gates.** The identity gate and the SHACL enum check caught a
  bad value of mine within seconds and refused the commit with a precise message.
  An instrument that says no loudly is worth more than one that says yes fast.
- **Speed.** 5ms queries over a live working-tree view. 6.6s for a full 51-commit
  resync. Neither is a bottleneck for anything.
- **`fileId`.** One join from semantic identity to bytes on disk. It's what makes
  *push pointers, pull bodies* possible at all, and it resolves in under 10ms.
- **Dangling links tracked as data** (`fm/md.unresolvedLink`) rather than only as
  a warning. That's the right instinct — a broken link is a fact about the repo,
  not an event in a console.

---

## The one-line version

git-lex's data model is ahead of its discoverability. Most of what I got wrong
this session, I got wrong because the tool answered a narrower question than the
one I asked and didn't say so. Five of the eight fixes above are a line of
output.
