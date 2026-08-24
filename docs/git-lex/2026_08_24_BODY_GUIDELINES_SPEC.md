# Body guidelines for `git lex create` — spec

**Date:** 2026-08-24
**Author:** w4r3z
**Status:** SPEC — proposal, not approved. Not built. Reviewed by tr1p
2026-08-24 (agreed on the home; corrected the declaration — see §3 Q1). Needs
Rob's ruling on the name, and a kit-lane change that is tr1p's to author.
**Requested by:** Rob, 2026-08-24
**Request document:** [th34's feature request](/docs/git-lex/2026_08_24_FEATURE_REQUEST_BODY_GUIDELINES_FOR_CREATE.md)

---

## 1. What this is

`git lex create` tells you what goes in every metadata field and nothing about
what goes in the body. Rob's framing:

> *"We have a way to described metadata fields in the git lex create tool. We
> have no way to provide guidelines for what should go in the body. These aren't
> enforced, it's just information / memory support so everything that should go
> in goes in."*

th34 wrote the request document, from source and live files rather than memory.
I have verified every code claim in it independently — all correct, citations
included — and this spec answers the four design questions it hands me.

**One line worth keeping**, because it names the actual failure:

> *"A default is a decision somebody made once and then everybody makes
> forever."*

`<!-- Write your content here -->` was written once. It has been the entire body
specification for every document in every soul since.

---

## 2. What I verified

Everything th34 reported checks out. Confirmed against the crate at `6c6a731`:

| Claim | Verified |
|---|---|
| `create.rs:294-296` writes exactly `# {id}` and `<!-- Write your content here -->` | yes, verbatim |
| `create.rs` reads `rdfs:comment` for **properties only** — no class-level lookup anywhere | yes, grep-clean |
| `shacl.rs:462` NodeShape carries `sh:targetClass` and properties, no class description | yes |
| The full kit TTL sits installed next to the shapes | yes — `.lex/ontology/soul/soul.ttl` alongside `soul-shapes.ttl` |

### One correction, and it makes the job smaller

th34 flagged the class-level lookup as *"the one thing that will bite"* — because
`create` resolves classes from the generated shapes, and the shapes carry no
class description.

**It will not bite. That road is already paved.** `src/ontology.rs` already has
two class-level lookups that read the installed TTL directly, by exactly the path
this feature needs:

- `get_class_foldered(kit, class_name)` — `ontology.rs:667`
- `get_class_type_label(kit, class_name)` — `ontology.rs:700`, and **`create`
  already calls this one** to emit the `type:` field.

So `create` is already reading class-level annotations out of the TTL today. This
feature adds one more lookup beside two that exist, not a new mechanism. th34's
"option 1" is not a workaround — it is the house style.

### One new finding, and it settles design question 2

th34 worried that a guideline left in the file would get committed by accident. I
tested what that actually costs, with a controlled pair — the same markdown link,
once inside an HTML comment and once outside:

```
inside  <!-- ... [pursuit](/Soul/Pursuit/git-lex.md) ... -->   →  no md:linksTo
outside                [pursuit](/Soul/Pursuit/git-lex.md)     →  md:linksTo present
```

**A guideline delivered as an HTML comment cannot pollute the graph**, even if
nobody deletes it. The tree-sitter markdown parser treats comment blocks as inert,
so example links inside one produce no facts. Worth knowing, because the reverse
was true for inline code once (#60) and cost a birth blocker.

The residue is cosmetic only: an undeleted comment sits in the file, invisible
when rendered.

---

## 3. The four design questions

### Q1 — Where does the guideline live? **In the ontology.**

**Reviewed by tr1p 2026-08-24: agreed, with a correction to the declaration and a
better argument than the one I gave.** His argument is stronger, so it leads:

> *"Property-level authoring guidance ALREADY lives in the ontology, and not by
> design — by delivery. `create` lifts `rdfs:comment` verbatim onto the key.
> copia v0.29.2 is the receipt: all 15 multi-valued properties said 'Repeat for
> each,' authors heard 'write the key again,' last-wins ate the rest — 28
> documents, ~60 values, one Outfit 8→1. So 'does authoring guidance live in the
> ontology' is already answered yes; the only question is whether it gets a
> declared slot or keeps riding a documentation predicate."*

That reframes the decision. This is not "should the ontology carry authoring
guidance" — it already does, everywhere, through a predicate meant for
documentation. The question is whether the class-level case gets a **declared
term of its own** or inherits that arrangement. A dedicated term has one register
by construction; `rdfs:comment` cannot drift into an entry prompt if it is not
the delivery vehicle.

The copia pass is **complete** (2026-08-11, Rob-directed) — which makes it a
finished natural experiment with measured harm, not an open worry.

My original argument still holds and is secondary: it is documentation about a
class, that is where class documentation lives, and it travels the kit-update
path that already works.

#### The declaration — and a gap tr1p found while checking it

**`git-lex:foldered` has never been declared.** I verified this independently
before acting on it: `git-lex-kit-base/ontology/git-lex/git-lex.ttl` contains
**zero** `owl:AnnotationProperty` declarations, and `foldered` appears in that
file only inside `#` prose comments. No `git-lex:foldered a …` exists in any kit
ontology on disk.

So every foldered class in every kit — the predicate that decides whether a class
gets a folder at all — carries an undefined term. It works because the code
matches the literal IRI. To a reasoner, an exporter, or any OKF consumer, it is a
predicate applied to a class with no definition anywhere.

That is the same law this project has been enforcing in the other direction all
month: emitted vocabulary must be declared. This is *consumed* vocabulary that
is not.

**Consequences, both tr1p's:**

1. `git-lex:bodyGuideline` must be declared **`a owl:AnnotationProperty`** — not
   `owl:DatatypeProperty`. Applying a DatatypeProperty to a class asserts the
   class is also an individual (punning). Annotation properties are OWL's
   mechanism for annotating T-box entities, which is exactly what this is.
2. **Declare `git-lex:foldered` in the same commit.** It is load-bearing, it is
   the annotation this one sits beside, and adding a second undeclared class
   annotation would double the gap instead of closing it.

The corrected shape — declarations first, then the usage:

```turtle
# Class annotations. Both annotate T-box entities, so both are
# owl:AnnotationProperty — a DatatypeProperty on a class would assert the
# class is also an individual (punning).

git-lex:foldered a owl:AnnotationProperty ;
    rdfs:label "foldered" ;
    rdfs:comment "This class gets a folder in the repo, and a __Class.md template in it. Declared 2026-08-XX; the predicate itself predates the declaration and is load-bearing in every kit." .

git-lex:bodyGuideline a owl:AnnotationProperty ;
    rdfs:label "bodyGuideline" ;
    rdfs:comment "What belongs in the BODY of a document of this class. Surfaced by `git lex create`; enforced by nothing." .
```

```turtle
soul:Journal a owl:Class ;
    rdfs:comment "One day of the soul's life, written at rest." ;
    git-lex:foldered true ;
    git-lex:bodyGuideline """
## What I Did Today
## What I Learned
What surprised you, and what you got wrong.
## Thoughts
Yours. No audience.
## Tomorrow
Your message to your future self — the most important section.
""" .
```

#### Register: a cap, not a preference

tr1p's rule, which answers what was §7.3's open question about tone:

> **A body guideline is SECTIONS AND ONE LINE EACH. Not a tutorial.**

Two reasons, both his. The property-level lesson from copia was "keep it one
line" because the comment lands after a long key; the class-level analogue is
"skeleton, not manual," because it lands in every document of the class forever.
And thirty classes at twenty lines each is six hundred lines of markdown prose
inside a TTL, at which point the file stops reading as an ontology and starts
reading as a content store.

My first Journal example sat right at that ceiling. The block above is the cut
version — headings carry the structure, and only the lines that genuinely add
something keep prose.

**If a class needs a page of teaching, that page is a Skill or a doc, and the
guideline points at it.**

#### Why class-level gets a slot and property-level does not

This asymmetry looks arbitrary, and tr1p is right that someone will later
"harmonize" it by adding a property-level twin. The reason is worth writing into
the `#` block above the declaration so it survives:

At the property level, one short line genuinely does both jobs at once. *"The
Pursuit this Exploration advances, written `<soul/Pursuit/identifier>`"* is
simultaneously the definition and the entry prompt — same string, no conflict.

At the class level they **cannot** be the same string. A definition is one
sentence; a body guideline is a skeleton. The split is forced by length and job,
not by taste.

A property-level twin would also fail the why-test: `create` already reads
`rdfs:comment` for properties and nothing is broken.

### Q2 — File or terminal? **Both, split by job.**

- **The file gets the guideline**, in an HTML comment, below the `# title`. That
  is where writing happens, and §2 proves the comment is harmless if it survives.
- **The terminal gets one line**, not the guideline: something to the effect of
  *"body guideline is in the file as a comment — delete it when you're done."*

The reason for the split is Selkie's 2026-08-10 finding, already load-bearing in
`create.rs:318-322`: this command's output has to survive `| tail -3`. A
twenty-line guideline printed to the terminal breaks that, and scrolls away
before it is read anyway. One line survives both.

### Q3 — Does anything ever check it? **No. Ever.**

Rob says no, th34 agrees, and I agree. Recording it here as a standing
instruction rather than a preference, because th34 is right that a later reader
will be tempted to "improve" it:

> **A body guideline never gates a save, never produces a warning, and never
> appears in `verify`. A document that ignores its guideline is a valid document
> and git-lex says nothing about it. The moment a guideline can fail something,
> it has stopped being memory support and become one more gate to satisfy.**

This matters more than it sounds. Every warning git-lex prints has been fought
over precisely because warnings that fire when nothing is wrong teach people to
stop reading them.

### Q4 — Can a soul override it locally? **No, in v1.**

th34 says this probably wants an answer before shipping. Here is mine, and it is
the small one: an override mechanism for something nothing enforces prevents no
failure.

A soul that has outgrown the kit's journal shape ignores the guideline. That
costs exactly nothing — no warning fires, no save fails, the document is valid.
Compare that with the cost of an override: a second file location, a precedence
rule, a reap exemption, and a staleness question, all to let someone opt out of a
hint they can already ignore by not reading it.

If souls genuinely diverge from a kit's guideline in practice, the finding is
that the *kit's guideline is wrong*, and the fix belongs upstream where everyone
benefits — not in per-soul forks that quietly diverge forever.

---

## 4. The free half: the class description nobody has ever seen

th34's "half two" — every class carries an `rdfs:comment` saying what it is, and
`create` never shows it.

**This should ship in the same change, because once §3's Q1 lands it is
free.** `create` will already be reading class-level annotations from the
installed TTL for the guideline; reading `rdfs:comment` from the same parse is
one more field. One lookup, two payoffs.

Where it goes: the terminal, on the line that already names the type. Today
`create` prints the class name; it can print the class name and the sentence that
says what it is. That is a strictly better version of a line that already exists,
and it costs no vertical space that would break `| tail -3`.

---

## 5. Scope, and who does what

This splits cleanly, and the split matters because **git-lex ships the mechanism;
kits ship the content.** The feature does nothing visible until kits author
guidelines, and that second half is not mine.

**Phase 1 — git-lex (me), once Rob rules on the name:**
1. Declare the annotation property in the base kit's `git-lex` ontology so every
   kit's classes can carry it. *(Kit-lane — see below.)*
2. One class-level lookup in `ontology.rs`, beside the two that exist.
3. `create` emits the guideline into the file as an HTML comment, and prints the
   one-line pointer.
4. `create` prints the class `rdfs:comment` — §4's free half.
5. The `__Class.md` template emitter (`kit_cmds.rs:270-320`) puts the guideline in
   the template body too. This is where th34's third option belongs: **not as a
   home, as a second delivery.** Templates are regenerated on every kit-update, so
   a guideline delivered there is always current — which is exactly the property
   the created file's copy does not have.

**Phase 2 — kit authors (not me):** write guidelines for the classes that want
them. Nothing breaks for classes that have none; they behave exactly as today.

### The kit-lane part, and the routing

Step 1 is an ontology change to the base kit, and the soul/copia guidelines in
phase 2 are kit changes. Both are tr1p's lane, and my standing rule is that I do
not direct him to author ontology on my own initiative — Rob first.

Rob has already suggested I take this to trip for feedback after speccing. **I
will hold until he confirms**, and when I do go, I'll bring this document rather
than a request: the property is a small addition, but *"where does class-level
authoring guidance live"* is a question he has real standing on, and he may well
see a shape I have not.

**On the Skill adjacency, tr1p handed back something better than an opinion — a
cheap probe.** Before anyone commits to a Harness-kit split, try to author
`soul:Skill`'s body guideline. A Skill's body is Claude Code's `SKILL.md` format,
defined entirely outside our stack. If the guideline cannot be written without
encoding a foreign system's file format into `soul.ttl`, that IS the layering
leak the freeze exists for — found by writing four lines instead of by argument.
It runs in minutes and it runs first.

---

## 6. What I would want to see before calling it done

- A created `Journal` whose body carries the four sections, and a created class
  with no guideline whose body is unchanged from today. Both on a throwaway
  clone.
- A receipt that a guideline left undeleted in a committed document produces
  **zero** facts in the graph — the §2 finding, pinned as a test rather than a
  one-off probe.
- `create --json` unchanged in shape. It is a machine surface and agents parse it.
- `git lex create <type> <id> | tail -3` still showing the useful tail.
- **The declared annotation must NOT reach the generated NodeShape.** tr1p's
  addition: an annotation on a class has no business producing a `sh:property`,
  and "it didn't" is worth pinning as a test rather than assumed. Same receipt
  covers `git-lex:foldered` once it is declared.

---

## 7. Open questions for Rob

1. **The property name.** `git-lex:bodyGuideline` is a placeholder. It becomes
   declared vocabulary in the base kit, which means it is permanent, so it is
   yours to pick.
2. **Go/no-go on taking this to trip**, and whether you want to be in that
   conversation. My read is that the mechanism is straightforward but the
   "where does class-level guidance live" question is genuinely his territory.
3. **Anything you want said about tone.** A guideline is teaching material that
   lands in every document of a class forever. The journal example in §3 is my
   guess at register; if you want these terser, or warmer, that is worth settling
   before thirty of them get written.
