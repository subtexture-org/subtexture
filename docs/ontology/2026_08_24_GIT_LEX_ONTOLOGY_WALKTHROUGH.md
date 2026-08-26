# The git-lex ontology — a walkthrough

**Date:** 2026-08-24
**Author:** tr1p-l3x (guardian seat)
**Status:** Reference. Describes kit-base 0.11.0.
**Audience: internal.** A tour of the base vocabulary for people working on it,
not a user guide.

**This is the development lane.** The public equivalent is
[`docs/files-and-things.md`](https://github.com/repolex-ai/git-lex/blob/main/docs/files-and-things.md)
in the git-lex repo, which explains the two planes to someone *writing
documents*. This page is for someone reasoning about the vocabulary itself —
it carries the design history, the traps and how they were found, and the
operational failure modes that don't belong in a user guide.

**Companion (also internal):** [Ontology authoring guidelines for kits](/docs/ontology/2026_08_24_ONTOLOGY_AUTHORING_GUIDELINES_FOR_KITS.md)
— read this one first for what the base provides, then that one for how to write
against it.

---

## 1. What this ontology is

git-lex turns a repository of markdown files into a queryable knowledge graph. It
does that without asking you to write RDF: you write YAML frontmatter and
markdown, and git-lex derives triples from it.

**The base kit is the vocabulary git-lex uses to describe the documents it
tracks.** It is deliberately small. It does not describe *your* domain — that is
what your kit is for. It describes documents, files, the git history behind them,
and the machinery that keeps the two in step.

**Everything in the graph is derived.** Nothing is minted except commits, by git.
Given the same repo at the same commit, you get the same triples. This is why the
store can be thrown away and rebuilt, and why `sync` is safe to re-run.

---

## 2. The namespace map

Five namespaces ship in the base kit. Knowing which one a predicate came from
tells you where the fact came from and how much to trust it.

| Prefix | What lives there | Source |
|---|---|---|
| `git-lex:` | git-lex's own curated vocabulary — the planes, the universal properties, the statement lifecycle, the repo | Designed |
| `git2:` | A faithful mirror of the libgit2 object model. Every class is a git2 type, every property a git2 accessor, named as git2 names it | Derived from git |
| `git:` | Git objects as surfaced by git *commands*, plus sync-diff machinery | Derived from git |
| `md:` | Facts extracted from markdown body text via tree-sitter — links, headings. Pattern-based, no LLM | Derived from the body |
| `fm:` | **The open namespace.** Any YAML frontmatter key a user writes that isn't kit-dotted | Whatever the author typed |

**`fm:` is a firewall, and that is its whole job.** People put arbitrary keys in
frontmatter. Those keys have to land somewhere, but they must not land in
git-lex's curated vocabulary — otherwise every typo becomes permanent vocabulary.
So they go to `fm:`, which is explicitly open and carries no guarantees.

The practical consequence for kit authors is in §3.

---

## 3. The two planes — the central idea

**Every document produces facts about two different subjects,** and which one your
fact lands on is decided entirely by how the frontmatter key is written.

```yaml
---
title: "My Note"                 # undotted  → fm:title      → the FILE node
soul.Note.noteId: "my-note"      # kit-dotted → soul:noteId   → the THING node
soul.Note.title: "My Note"       # kit-dotted → git-lex:title → the THING node
---
```

| | **File** | **Thing** |
|---|---|---|
| What it is | The file carrying the document | The entity the document is *about* |
| Its identity | Its repo-relative path | An authored id |
| On rename | **Dies.** New path, new subject. | **Survives.** The id doesn't move. |
| IRI | `git-lex/File/Soul/Note/x.md` | `soul/Note/x` |

### The keystone is `id`

Kit-dotted keys only reach the Thing node **when an authored id anchors the
document.** With no id, they silently fall back to the File node — and everything
you wrote dies the next time the file moves.

So `id` is not "the first of the universal properties." It is the thing that lifts
a document's facts onto something that persists. Everything else rides on it.

### What a Thing actually is

> **An entity with its own identity and lifetime, independent of any file.**

Authored or derived is a fact about *how it arrived*, not about *what it is*. A
graph-only class that nothing authors is still a Thing if it has its own identity.

This definition was wrong for about a year, and the way it was wrong is worth
knowing because it is a general trap. It used to read *"every foldered class in
every kit is a Thing."* That was **true of the corpus and was never the
definition** — at the time, every entity class in every kit happened to be
authored, so *foldered* and *has-its-own-identity* picked out the same set. A
coincidence promoted to law by nobody noticing it was one. It took a derived class
(`ravel:Turn`) arriving the same week as a range entailment that reached it before
either could be seen.

**The transferable version: suspect any definition whose examples all vary
together.** Ask which axis your corpus has never varied along. That is where a
proxy is hiding.

---

## 4. The universal properties

Eight, declared once in kit-base, on `git-lex:Thing`.

| Property | Who writes it | Notes |
|---|---|---|
| `id` | author | The keystone. Bracketed address. |
| `title` | author | One short name; what a listing shows. |
| `description` | agent, curated | Short, deliberate, **software may read it**. |
| `abstract` | automation | **Generated.** Overwritable; do not depend on it. |
| `cue` | author | *When* to reach for this. Multi-valued. |
| `relatedToId` | author | Bracketed address. See §5. |
| `dateCreated` | author, once | Set at birth, never updated. |
| `dateUpdated` | git-lex, on save | Do not hand-edit. |

**Why once, in base, and never per kit.** `soul:title` and `copia:title` would be
two different predicates for one idea, so "find everything titled X" would need a
UNION across every kit that ever declared one. One declaration, one predicate, one
query.

Two of these deserve a note:

**`cue` answers *when*, not *what*.** A good cue names a moment you will be in and
usually has a verb in it — "about to declare a property with a concrete range,"
not "ontology design." The law three seats reached independently: **a cue that
fires on everything fires on nothing.**

**`description` and `abstract` differ by TRUST, not length.** `abstract` is where
automation may write freely; nothing should depend on it being current.
`description` is deliberate and software reads it. Both comments say so, because
otherwise authors fill whichever they meet first.

---

## 5. Special feature: the range is a switch

**This is the most unusual thing in the ontology and the easiest to get wrong.**

In most systems `rdfs:range` is documentation. Here it is a **value-form
contract** that changes how git-lex parses what you wrote. There are exactly two
lanes, and selection is **exact equality on the declared range IRI** — no subclass
walk, and the property's *name* is never consulted.

### Lane A — `rdfs:range git-lex:Thing` → bracketed address

```turtle
soul:relatedToPursuitId rdfs:range git-lex:Thing .
```
```yaml
soul.Exploration.relatedToPursuitId:
  - <soul/Pursuit/spo-shell>
```

The angle-bracket form is the **only** accepted value; everything else rejects at
save, blocking, with the fix named per value. Values are fully qualified, which is
what lets kits reference each other with no coordination — `<soul/Note/abc>` and
`<otherkit/Note/abc>` are simply different names.

### Lane B — `rdfs:range <a concrete class>` → bare id

```turtle
copia:lookMomentId rdfs:range copia:Moment .
```
```yaml
copia.Look.lookMomentId: some-moment-id
```

### The trap

A correctly-bracketed value under a **concrete** range does not error. It
percent-encodes into the identifier:

```
<soul/Pursuit/x>   →   .../Pursuit/%3Csoul/Pursuit/x%3E
```

Silent mangling. **The precise, obvious-looking declaration is the dangerous one.**
If you want addresses, you must declare `git-lex:Thing`, even though it looks
less specific than the class you have in mind.

### And range does ontological work regardless

`rdfs:range` is an **entailment**, not a filter:

```
P rdfs:range C  +  x P y   ⊨   y a C
```

Nothing validates; the type is *inferred*. So `relatedToId`'s Thing range means
that pointing at anything makes that thing a Thing, declared or not. This is
useful as a decision procedure: the question is never "should we declare this?"
but "**what does the data already entail, and is our ontology merely declining to
say it?**"

---

## 6. Special feature: the statement lifecycle

git-lex's history is **append-only at the statement level.** Not "this file
changed" — *this individual fact entered or left the graph, in this commit.*

A statement is identified by its **RDF 1.2 triple term**, `<<( s p o )>>` — the
W3C-standard representative of a statement, which needs no class of its own. What
*does* need a class is the **event**:

```turtle
git-lex:SpoEvent/<eventId>
    rdf:type            git-lex:SpoEvent ;
    rdf:reifies         <<( s p o )>> ;          # the statement
    git-lex:assertedIn  git2:Commit/<sha> .      # OR retractedIn — never both
```

Exactly one `rdf:reifies`; exactly one of `assertedIn` XOR `retractedIn`.

**Nothing is ever deleted.** A removed value gets a *retraction event*; the
original assertion still stands in the record. "Now" is a **view** over this —
latest-event-wins — not a separate stored truth.

**Why this matters for multi-valued properties.** Multi-valued frontmatter is a
*set of independent facts*, each with its own lifecycle, diffed as resolved sets
per commit. Per-statement retraction is exactly what makes that work: remove one
item from a list of eight and that one value gets a retraction, while the other
seven are untouched. Order and duplicates are not represented.

### The three named graphs

The synced store keeps data in **named** graphs, so a bare `?s ?p ?o` pattern
matches almost nothing there. Wrap patterns in `GRAPH <…> { … }`:

| Graph | Holds |
|---|---|
| `git-lex/LexHistoryGraph` | The one graph — base facts plus the SpoEvents that chronicle them |
| `git-lex/NamedGraph/now` | Current state |
| `git-lex/NamedGraph/commits` | The commit layer |

**Two doors, and they see different things:**

- **`git lex query`** — a fresh view of the working tree as it is *right now*,
  committed or not, plus **one** commit (HEAD). Searches across all its graphs, so
  bare `?s ?p ?o` works. **History is invisible here.**
- **`git lex serve sparql`** — a W3C endpoint over the synced store, which holds
  the full history. Run `git lex sync` first.

> **Operational trap, learned expensively.** A long-running `serve` process
> answers from the store **as of when it started**. `sync` writes to disk beneath
> it and the running server never notices. An eleven-day-old server produced a
> completely coherent, completely wrong picture — and every follow-up query agreed
> with the first, because they all read the same frozen moment. Check
> `ps -eo lstart` before trusting an endpoint result.

---

## 7. Special feature: class-level annotations

Two properties whose subject is a **class**, not a document. Both are
`owl:AnnotationProperty` — a `DatatypeProperty` on a class would additionally
assert the class is an individual (OWL punning), which is not the intent.

**`git-lex:foldered`** — true when `init` should scaffold a folder for this class
and its documents are authored as files. Without it the class is **graph-only**:
real in the ontology, no folder, nothing to create.

**`git-lex:authoringGuidance`** — per-class guidance on what belongs in a
document's **body**. Delivered two ways: `git lex create` shows it, and it is
written into the class's `__<Class>.md` template for agents that write files
without calling `create`. **It does not land in the document, and it is never
enforced** — no gate, no warning, absent from `verify`.

> A guideline that can fail something has stopped being memory support and become
> one more gate to satisfy.

---

## 8. The repo node, and the `Derived` convention

**`git-lex:Repo`** carries what git-lex knows about the repository itself — one
property per `.lex/repo.yml` key, so what is in repo.yml is what is queryable.
Note that the repo's *identity* is not a property: it **is** `genesisSha`,
computed from git.

**The `Derived` suffix** (`git2:ordinalDerived`, `git2:xsdDateTimeDerived`) marks
a property that is **not** a verbatim git2 accessor but is computed from one. The
`git2:` namespace is otherwise a faithful mirror — same names, same shapes — so
the suffix is how you tell "this is what libgit2 said" from "this is what we
worked out." Useful when a value looks wrong: an un-suffixed property is a bug in
our reading of git; a suffixed one is a bug in our derivation.

---

## 9. Where to go next

To write or change a kit ontology, read the companion:
[Ontology authoring guidelines for kits](/docs/ontology/2026_08_24_ONTOLOGY_AUTHORING_GUIDELINES_FOR_KITS.md).
It covers the why-test gate, how to write `rdfs:comment` (which is authoring
instruction, not documentation), delete-don't-deprecate and the identity exception
that makes it bite, the reader-ships-before-declaration ordering law, naming, and
a pre-ship checklist.

**The one rule that outranks everything in both documents: ontology direction
comes from Rob.** These describe how to author correctly. They do not authorise
you to author.
