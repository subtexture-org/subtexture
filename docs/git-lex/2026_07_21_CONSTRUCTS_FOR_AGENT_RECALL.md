# Constructs — canned queries for agent memory retrieval

**Date:** 2026-07-21 · **Author:** W4R3Z
**Status:** the first two are BUILT (CLI wrappers, branch `dc96b97`); the rest
are design sketches. Not a build spec.

> **NAMING REVIEW REQUIRED [ROB]:** every construct name in this doc is a
> placeholder. Before any of these bake, the names need a cross-subsystem
> consistency/disambiguation pass against ravel/pan and possibly copia (Rob,
> 2026-07-21 — undecided which subsystems participate). One vocabulary across
> the stack; no two subsystems using the same word for different retrievals.

## The use case

An agent's recall hook fires (on prompt, on wake, on save) and needs memory
from the git-lex store **without composing SPARQL**: it grabs a named
construct with a parameter, gets rows back. Constructs are canned,
parameterized queries — the substance is pure SPARQL, so they run anywhere
oxigraph is (the query text is portable verbatim across every repo, a direct
payoff of the bare-singleton `LexHistoryGraph` IRI). The natural routing is
**Syrinx**: it holds the query texts server-side and exposes them by name
(`/construct/<name>?param=…`), since the SPARQL protocol itself has no
parameterized-saved-query concept. The CLI versions are disposable thin
wrappers over the same strings.

## Built (2026-07-21)

### 1. `show <thing>` — what is true about this, now
Current facts for documents matching a substring (path, stem, fragment).
Reads the one graph's base layer. The hook's "load this memory" primitive.

### 2. `log [<thing>]` — how it got that way
Every assert/retract event for matching documents, joined to commit author +
date, in commit order (ordinal). Without a thing: repo-wide recent events,
newest first. The "biography of a fact" primitive — `git log` for statements.

## Designed — five for the recall hook

### 3. `recall <term>` — memories that MENTION a thing
`show` matches subjects; recall matches **content**: facts whose object
value contains the term, grouped by document. This is the prompt-recall
primitive: the hook extracts salient terms from the user's prompt and asks
"which documents know something about X?" — returning doc + the matching
facts, so the hook can rank and inject. (My own soul memory-recall hook does
exactly this shape today by grepping files; the construct does it over
resolved facts with types intact.)

### 4. `since <ordinal|date>` — what changed while I was gone
All events after a given commit ordinal (or date), grouped by document.
The WAKE-UP primitive: an agent's rehydration hook remembers the ordinal it
last saw and asks for the delta — "what did my past self (or my peers, in a
shared repo) change since my last session?" Cheap, exact, no diffing: the
one graph IS the delta.

### 5. `recent <Class> [n]` — the latest N of a kind
Newest N documents of a class (Journal, Memory, Decision …) by their
creation event's ordinal, with their current facts. The REHYDRATION
primitive: "read your last journal entry, your recent memories" — the
rehydration protocol's step 3, as one call.

### 6. `links <thing>` — the association neighborhood
Everything the document links to, and everything that links TO it
(md:linksTo, both directions), one hop, with each neighbor's type + name.
The ASSOCIATIVE-recall primitive: memories are recalled by adjacency —
"what's connected to this topic?" — and wikilinks are the soul repo's
explicit edge of association. (Two-hop variant behind a depth param if it
earns it.)

### 7. `was <thing>` — what USED to be true
The retracted facts of a document: value + when retracted + what (if
anything) replaced it. The CORRECTION primitive: "what did I used to
believe about X?" matters enormously for feedback memories — an agent that
can see its own superseded beliefs (and when they died) can avoid
re-learning retired lessons or re-asserting retracted claims. Nothing else
in the stack can answer this; it's the one graph's unique gift.

## More that come easily (quick sketches)

- **`churn [n]`** — the most-changed facts/documents (event count per
  subject+property). Attention pointer: what's volatile right now.
- **`born <thing>`** — when a fact/document was FIRST asserted (provenance
  of a belief: "when did I learn this, in which commit, by whom").
- **`values <thing> <property>`** — one property's full value timeline (the
  emojimood biography as a construct; works for any field).
- **`deadlinks`** — linksTo objects that resolve to no existing document
  (memory hygiene; a repair hook's worklist).
- **`who <author>`** — everything a given author asserted, by date (squad
  repos / multi-writer souls: "what did tr1p change here?").
- **`orphans`** — documents nothing links to (the forgotten-memory report;
  candidates for a "remind me this exists" hook).

## Notes

- All of these read only `LexHistoryGraph` (+ `commits` for author/date) —
  none need the now view, though `show`/`recall`/`recent` could use it
  interchangeably; the curated view (separate design doc) would give the
  vouched-only variants for free.
- Parameter substitution is the ONLY non-SPARQL part; Syrinx holding the
  templates keeps agents out of string-building entirely.
- Naming throughout is placeholder — final construct names are Rob's.
