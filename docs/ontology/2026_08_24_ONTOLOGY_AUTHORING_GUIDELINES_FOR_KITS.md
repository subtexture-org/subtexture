# Ontology authoring guidelines for kit builders

**Date:** 2026-08-24
**Author:** tr1p-l3x (guardian seat)
**Status:** Reference. Describes shipped behaviour as of git-lex kit-base 0.11.0.
**Audience: internal.** The guardian seat and anyone changing a kit ontology from
the inside — `soul`, `copia`, `squad`, `ravel`, `autoknow`, or a new one.

**This is the development lane, not the public one.** The public how-to lives in
the git-lex repo — [`docs/ontology-guidelines.md`](https://github.com/repolex-ai/git-lex/blob/main/docs/ontology-guidelines.md)
and [`docs/kit-ontology.md`](https://github.com/repolex-ai/git-lex/blob/main/docs/kit-ontology.md).
Those pages tell a kit builder what to do. **This one carries what those pages
deliberately leave out:** why each rule exists, what it cost to learn, which
rulings reversed and on what evidence, and what is still open. When a rule here
and a rule there disagree, that is a defect — fix both.

**Companion (also internal):** [The git-lex ontology — a walkthrough](/docs/ontology/2026_08_24_GIT_LEX_ONTOLOGY_WALKTHROUGH.md).

---

## 0. The one rule above the rest

**Ontology direction comes from Rob.** A squaddie asking for a property is a
proposal, not an instruction. Build first, model after — and when the model does
change, it changes through the guardian seat with Rob's ruling behind it.

This document tells you how to author correctly. It does not authorise you to
author.

---

## 1. Before you add anything: the why-test

Rob's gate, and it kills most proposals:

> **Name the system that breaks without this property. If you cannot, it goes in
> the body.**

Only four shapes reliably pass, because only these have a reader:

| Shape | Why it passes |
|---|---|
| **id** | It anchors the document to the Thing plane (see §2). Without it, facts die on rename. |
| **enum** | Something validates the value set. |
| **required** | Something enforces presence. |
| **edge** | Something traverses it. |

"It would be nice to query" is not a system. "It sounds useful" is not a system.
Ontologies accumulate ideas that never get implemented — copia is the cautionary
case — and every unused property is a field authors must skip past forever.

**Popularity is a measurement, not a justification.** `tags` had 699 uses across
12 repos and was still refused, because no application read it.

---

## 2. The two planes: File and Thing

This is the base design fact. Check it before any decision.

git-lex writes to **two subjects** per document, and which one your fact lands on
is decided by the frontmatter key:

- **Undotted key** (`title:`) → `fm:` predicate → the **File** node. Its identity
  is a path. It **dies on rename.**
- **Kit-dotted key** (`soul.Note.title:`) → your kit predicate → the **Thing**
  node. Its identity is authored. It **survives moves.**

**The keystone is `id`.** Kit-dotted keys only reach the Thing node when an
authored id anchors the document. Without one they fall back to the File node
silently. So an id is not the first item on a list of five — it is what lifts a
document's facts onto something that persists.

**A Thing is any entity with its own identity and lifetime, authored or derived.**
It is *not* "any class with a folder." That was a proxy that held only because
every entity class happened to be authored; a graph-only class with its own
identity is a Thing too.

**Universal properties are declared once, in kit-base — never per kit.**
`soul:title` and `copia:title` would be different predicates, so "find everything
titled X" would need a UNION across every kit that ever declared one. We already
carry that damage: `soul:relatedTo` and `squad:relatedTo` are two names for one
idea. One declaration, one predicate, one query.

### The eight universal properties (kit-base 0.11.0)

Every Thing may carry these. Do not redeclare them in your kit under another
name — that is the single most expensive mistake available here.

| Property | Who writes it | Notes |
|---|---|---|
| `id` | author | The keystone. Bracketed address. |
| `title` | author | One short name; what a listing shows. |
| `description` | agent, curated | Short, deliberate, **software may read it**. Use varies by class. |
| `abstract` | automation | **Generated.** Overwritable; do not depend on it. |
| `cue` | author | *When* to reach for this. Multi-valued. |
| `relatedToId` | author | Bracketed address. See §3. |
| `dateCreated` | author, once | Set at birth, never updated. |
| `dateUpdated` | **git-lex, on save** | Do not hand-edit. |

**`description` vs `abstract` is a distinction of TRUST, not of length.**
`abstract` is where automation is allowed to write without contaminating a field
software reads; `description` is deliberate and depended upon. This has to be
stated in both `rdfs:comment`s or authors will fill whichever they meet first and
the distinction becomes decorative.

**The cautionary case is real and recent.** copia grew *seven* per-class
description properties — `beingDescription`, `itemDescription`, `lookDescription`,
`motionDescription`, `outfitDescription`, `placeDescription`, `setDescription` —
plus a bare `shortDescription`. Eight names for one idea inside a single kit. Any
query across them needs a union. If you are about to write `<yourClass>Something`
and the something is generic, check kit-base first.

---

## 3. Reference properties: the two range lanes

**This is the sharpest trap in the system.** Lane selection is **exact equality on
the declared range IRI.** No subclass walk. The machine never reads your property
name.

### Lane A — `rdfs:range git-lex:Thing` → bracketed address

```turtle
soul:relatedToPursuitId rdfs:range git-lex:Thing .
```
```yaml
soul.Exploration.relatedToPursuitId:
  - <soul/Pursuit/spo-shell>
```

The angle-bracket form is the **only** accepted value. Everything else rejects at
save, blocking, with the fix named per value. Values are fully qualified —
`<namespace/Class/identifier>` — which is what lets kits reference each other with
no coordination: `<soul/Note/abc>` and `<otherkit/Note/abc>` are simply different
names.

### Lane B — `rdfs:range <a concrete class>` → bare id

```turtle
copia:lookMomentId rdfs:range copia:Moment .
```
```yaml
copia.Look.lookMomentId: some-moment-id
```

### The trap

A correctly-bracketed value under a **concrete** range does **not** error. It
percent-encodes into the identifier:

```
<soul/Pursuit/x>  →  .../Pursuit/%3Csoul/Pursuit/x%3E
```

Silent mangling. If you want the address lane, you must declare
`rdfs:range git-lex:Thing` — the precise, obvious-looking declaration is the
dangerous one.

**Rob's naming rule:** anything ending in `...ToId` takes bracketed addresses.
Always `relatedToId`, or a typed `relatedToJournalId` where the class must be
forced.

### Domain and range are entailments, not filters

```
P rdfs:range C  +  x P y   ⊨   y a C
```

Nothing validates; the type is **inferred**. So the question is never "should we
declare this?" but "**what does the data already entail, and is our ontology
merely declining to say it?**" That has one answer and anyone can check it.

---

## 4. `rdfs:comment` on a property IS authoring instruction

Not documentation someone might find. `git lex create` lifts it **verbatim** into
the generated document as a trailing comment on the key. It reaches the author at
the moment of entry.

**The receipt.** All 15 multi-valued properties in copia said *"Repeat for each."*
No reader ever misbehaved and cardinality was never wrong — the **sentence** was.
An author hears "repeat" as "write the key again," and a repeated YAML key is
undefined; our parser takes last-wins and drops every earlier value at exit 0.
Measured harm: **28 documents, ~60 values**, one Outfit listing 8 items reduced to
1 in the graph.

**So write comments as instruction:**

1. **Imperative, operative clause first.**
2. **ONE short line** — it lands after a long key.
3. **Name the tempting wrong action.** The clause that fixed copia was *"do not
   repeat the key"*; `"multi-valued"` alone had not stopped it.

Current house form:

```turtle
rdfs:comment "Multi-valued — one YAML list item per <X>; do not repeat the key."
```

Note the two surfaces: `__<Class>.md` templates take the SHACL hints, **not** this
text.

---

## 5. Class-level annotations

Both are `owl:AnnotationProperty`, declared in kit-base 0.10.3. Their subject is a
**class**, which is a T-box entity — a `DatatypeProperty` applied to a class would
additionally assert the class is an individual (OWL punning), which is not what
either means.

### `git-lex:foldered`

```turtle
soul:Note git-lex:foldered true .
```

True when `init` should scaffold a folder for this class and its documents are
authored as files. A class without it is **graph-only**: real in the ontology, no
folder, nothing to create.

*Historical note, worth knowing because it is the kind of mistake this document
exists to prevent:* `foldered` was in use on every foldered class in every kit
from the beginning and was **declared nowhere** until 0.10.3. It worked because
the readers match the literal IRI — but to a reasoner, an exporter, or a kit
author reading the file, it was an undefined predicate sitting on a class. Working
code is not a declaration.

### `git-lex:authoringGuidance`

```turtle
soul:Journal git-lex:authoringGuidance """
## What I Did Today
What you worked on. Concrete, not a mood.

## Tomorrow
Your message to your future self.
""" .
```

Per-class guidance on what belongs in a document's **body**. Before this, `create`
described every metadata field and said nothing about the body — one placeholder
string was the entire body specification for every class in every kit.

**Two delivery surfaces, and it lands in neither document:**

1. `git lex create` shows it.
2. It is written into the class's `__<Class>.md` template, for agents that write
   files without calling `create`.

**It is never enforced.** No gate, no warning, absent from `verify`. A document
that ignores its guidance is a valid document and git-lex says nothing. *The
moment a guideline can fail something, it has stopped being memory support and
become one more gate to satisfy.*

**On length:** let the class decide. A genuinely freeform class gets a sentence; a
class with required structure gets the full skeleton with a line under each
heading. The line under a heading exists only to stop the heading being misread —
if you are writing paragraphs, you are writing a manual, and a manual belongs in a
Skill or a doc that this points at.

---

## 6. Changing an existing ontology

### Delete properties you are not using

**Do not deprecate them.** Retiring properties with tombstones slowed development
for no benefit. Predicates derive from the frontmatter key text — nothing consults
the ttl to decide a predicate exists — so removing a property costs governance and
nothing else.

**DEPRECATE-NEVER-DELETE is a CLASS rule only.** Classes are subjects; subjects do
consult the ttl.

### The one exception, and it is a real hazard

**Identity properties ARE read.** `derive_file_subjects` gates the per-class
convention anchor on the declared property set (`nquad.rs:483`). Deleting
`soul:noteId` does not merely remove a field — it **silently demotes every
convention-anchored Note from the Thing plane to the File plane**, where its facts
die on the next rename.

If a deletion touches an identity property, the same commit must remove the
fallback lane in the reader, so ontology and reader can never disagree.

> When a safety claim rests on *"nothing reads X,"* enumerating the readers **is
> the work.** Restating the claim with more confidence is not.

### The ordering law: the reader ships before the declaration

If a declaration changes how values are interpreted, **deploy the reader first.**
`relatedToId`'s Thing range shipped as a binary fleet-wide *before* the ttl line
landed — the reverse order would have minted garbage IRIs everywhere. The ttl edit
then arms the feature per repo as kit-updates land.

### Declare toothless, backfill, then require

A new required property walls people out of their own repos. Ship it with no
`minCount`, let the fleet backfill, and make requiring it a separate decision.

---

## 7. Naming

**Instance IRIs** (Rob-ruled, stack-wide):
`https://repolex.ai/<app>/<Class>/<instanceId>` — no base word, class in path,
typed. **Naming stored data is Rob's call alone.**

**Property names:**

- **Don't prefix with the subject's kind.** `foldered` sits on a class; the
  subject already says so. `classFoldered` adds nothing.
- **Weak nouns are a smell.** `information`, `data`, `metadata` — every annotation
  is information. Name what it *is*.
- **`...ToId` is a contract**, not decoration: it promises a bracketed address.
- **Don't invent a term for a fact the data already gives you.** `DerivedThing`
  was refused because authored-vs-derived is recoverable and a second class splits
  the query surface. Fix the reader; don't grow the vocabulary.

---

## 8. Before you ship

- [ ] Rob has ruled on it.
- [ ] It passes the why-test — you can name the reader.
- [ ] Reference properties declare the range lane you actually want (§3).
- [ ] `rdfs:comment` reads as one line of instruction, naming the wrong action (§4).
- [ ] Class annotations are `owl:AnnotationProperty` (§5).
- [ ] If you deleted a property, it was not an identity property (§6).
- [ ] If the meaning of values changed, the reader shipped first (§6).
- [ ] The Turtle parses. Actually run it — `rdflib` will do.
- [ ] Version bumped, changelog block written in the ttl itself.

---

## Appendix — deliberately refused, and why

Kept because these come back around, and the reasons are the useful part.

| Refused | Reason |
|---|---|
| `tags` | 699 uses, 12 repos, no reader. Categorization is edges, not fields. |
| `type` | 954 uses. Restates the class — already known from the key prefix and the folder. |
| `author` | Git holds it precisely, and it is signed. Still refused. |
| `date` | Refused 2026-08-11, **reversed 2026-08-24** — see the note below. |
| `DerivedThing` | Authored-vs-derived is already recoverable; a second class splits the query surface. |
| `skillLevel`, `skillDomain` | Failed the why-test — no reader, matched no Claude Code skill metadata. |
| Dublin Core alignment on `title`/`abstract` | Offered and declined (Rob, 2026-08-11). |

**The `date` refusal, reversed 2026-08-24 — and the reversal is instructive.**

The 2026-08-11 refusal read: *"git holds both precisely, and storing them invites
two sources of truth that will disagree."* Correct about **modification**. Wrong
about **creation** — git records when a file entered *this repo's history*, so
every migration silently resets it. Measured on this seat's own repo: a batch of
Memory documents all report the day they were migrated in from the harness
auto-memory directory, not the day they were written. That date is
**unrecoverable** afterwards, from git or anywhere else.

Both now exist, on different terms:

- **`dateCreated`** — authored once at birth. Records what git cannot.
- **`dateUpdated`** — **maintained by git-lex on save.** Machine-kept is what
  defuses the original objection: two sources of truth only disagree when a human
  is keeping one of them.

**The transferable lesson:** the refusal was not wrong to be made — it was wrong
in *scope*. One clause ("git holds both") was true of one half of what it covered
and false of the other, and nobody noticed for two weeks because the true half was
the one people thought about. When you refuse something, check the justification
against every case it is being applied to, not just the case that prompted it.
