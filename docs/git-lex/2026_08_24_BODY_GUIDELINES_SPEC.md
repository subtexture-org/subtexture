# `git-lex:authoringGuidance` — spec

*Per-class guidance on what belongs in a document. Filed under the request's
original name, "body guidelines"; the shipped property is `authoringGuidance`.*

**Date:** 2026-08-24
**Author:** w4r3z
**Status:** SPEC — **the vocabulary has since SHIPPED; the git-lex code has
not.** kit-base 0.10.3 declares `git-lex:authoringGuidance`, which rules the
name and settles Q1, Q2 and Q3 in its own `rdfs:comment`. What is left is my
build. See §0.
**Requested by:** Rob, 2026-08-24
**Request document:** [th34's feature request](/docs/git-lex/2026_08_24_FEATURE_REQUEST_BODY_GUIDELINES_FOR_CREATE.md)

---

## 0. What changed since this was written (2026-08-24, same day)

This spec was written as a proposal. Within hours, kit-base shipped the
vocabulary, so three of its four questions are now answered by the declaration
rather than by me. Verified against `origin/main` of kit-base (`1df3f16`):

```turtle
git-lex:authoringGuidance a owl:AnnotationProperty ;
    rdfs:label "authoringGuidance" ;
    rdfs:domain owl:Class ;
    rdfs:range xsd:string ;
    rdfs:comment "Guidance for whoever writes a document of this class — what belongs in the body. Delivered by `git lex create` and written into the class's __<Class>.md template; it does not land in the document itself. NEVER enforced: gates no save, raises no warning, absent from verify." .
```

**What that settles:**

- **The name is `git-lex:authoringGuidance`.** `bodyGuideline` was my
  placeholder. Rob's name is better: the guidance is about authoring, and it is
  not limited to prose-body classes by its wording.
- **Q2 is REVERSED, and correctly.** I proposed the guidance land in the created
  document as an HTML comment. It does not. **Two surfaces only: `git lex create`
  shows it, and it is written into the class's `__<Class>.md` template.** See
  §3 Q2, rewritten.
- **Q3 is now declared law, not a spec preference.** "NEVER enforced: gates no
  save, raises no warning, absent from verify" is in the vocabulary itself. It
  can no longer be quietly improved into a lint without editing the ontology.
- **`git-lex:foldered` is declared** (kit-base 0.10.3, `a owl:AnnotationProperty`
  with the punning rationale in the file). The gap §3 Q1 reports was closed
  within hours of being found. That section is now history rather than a to-do —
  I have left it standing because the *reason* it was a gap is worth keeping.

**What is still mine, and unbuilt:** every line of §5's phase 1. The vocabulary
exists; nothing in git-lex reads it yet.

**One unrelated item that arrived with it, and is also mine:**
`git-lex:dateUpdated` is declared with the comment *"Maintained by git-lex on
save — do not hand-edit."* **git-lex does not do this yet.** The declaration is
deliberately ahead of the code (Rob-ruled — machine-maintenance is what defused
the two-sources-of-truth objection that got a `date` property refused back in
v0.9), but it needs building before anything relies on it. Filed here so it is
not lost; it is not part of this feature.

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

### Q2 — Where does the guidance appear? **RULED: two surfaces, and the created document is not one of them.**

From the declaration: *"Delivered by `git lex create` and written into the
class's `__<Class>.md` template; it does not land in the document itself."*

**I had this wrong.** I proposed the guidance go into every created document as
an HTML comment, with the terminal getting a one-line pointer. Rob's split is
better, and the reason is worth stating because it is the whole argument for the
shape:

- **The template serves the people who never run `create` at all.** This is
  Rob's reason and it is sharper than the one I gave. `__<Class>.md` sits in
  every foldered class directory, and **an agent writing a document by hand —
  no `git lex create` in the loop — has the template and nothing else.** For
  that reader the template is not a convenience copy; it is the only copy. It
  also regenerates on every kit-update, so it cannot go stale.
- **`create`'s output serves the people who do run it.** It arrives exactly when
  the document is made, which is when it helps.
- Between them the two surfaces cover both ways a document gets written. That
  is why there are exactly two and not one.
- **The document stays clean.** My version put a comment block into every created
  file that the author then had to delete — cruft in the artifact, forever, as
  the price of a hint that was useful for five minutes.

**"Help text" means `create`'s OUTPUT, not `git lex create --help`.** The
guidance is per-class, and `--help` has no class in scope — it describes the
command, not a Journal. There is no `git lex create journal --help` form to hang
it on. So the only surface that can carry per-class text is what `create` prints
when it makes the document. Recorded because the phrase is ambiguous and the
mechanism settles it.

**On `| tail -3`:** this used to be my objection to putting the guidance in the
terminal, and the register cap dissolves it. Sections and one line each is five
or six lines, not twenty. And even when it scrolls, nothing is lost — the
template in the folder carries the same text permanently. The terminal copy is
allowed to be ephemeral precisely because it is not the only copy.

**Demoted, not deleted:** §2's finding that markdown links inside HTML comments
produce no facts is no longer load-bearing, since no guidance lands in a document
anymore. It stays recorded because it is true, it was measured, and the question
"is an HTML comment safe in a git-lex document?" will be asked again.

### Q3 — Does anything ever check it? **No — and that is now DECLARED, not merely agreed.**

The declaration carries it: *"NEVER enforced: gates no save, raises no warning,
absent from verify."* th34 was right that a later reader would be tempted to
"improve" this into a lint; it now costs an ontology edit to do so, in a term
whose comment says the opposite. That is a much better guard than a paragraph in
a spec. The paragraph stands anyway, because the reasoning is the part that
travels:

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
guidance, and that second half is not mine.

**Phase 1 — git-lex (me). All four steps unbuilt; the vocabulary is already
live, so nothing here is blocked on anyone else:**

1. ~~Declare the annotation property.~~ **DONE, not by me** — kit-base 0.10.3
   ships `git-lex:authoringGuidance` (§0).
2. **One class-level lookup in `ontology.rs`**, beside `get_class_foldered`
   (`:667`) and `get_class_type_label` (`:700`) — same file, same path, same
   shape.
3. **`kit_cmds.rs` template emitter (`:270-320`) writes the guidance into
   `__<Class>.md`.** This is the surface that matters most, because it is the
   only one an agent writing a document by hand ever sees.
4. **`create` prints the guidance** in its output, after the created path and
   before or within NEXT STEPS. **It does NOT write it into the document** —
   `create.rs:294-296` keeps emitting exactly `# {id}` and the existing
   placeholder line, unchanged.
5. **`create` prints the class `rdfs:comment`** — §4's free half, off the same
   lookup as step 2.

**The created document is not a delivery surface.** Stated as its own line
because an earlier draft of this spec had it as one, and the build steps kept
that instruction after the rest of the document had been corrected — which is
exactly how a superseded decision gets built anyway. If a future reader finds
guidance text inside a created document, that is a bug, not a feature that
drifted.

**Phase 2 — kit authors (not me):** write guidelines for the classes that want
them. Nothing breaks for classes that have none; they behave exactly as today.

### The kit-lane part — now closed

Step 1 was the only kit-lane item in phase 1 and it has shipped. Phase 2 (kits
authoring actual guidance for their classes) stays tr1p's, under the standing
rule that I do not direct ontology work on my own initiative.

The review happened: Rob sent me to trip, trip agreed the ontology was the right
home, corrected the declaration, found that `git-lex:foldered` had never been
declared at all, and set the register cap. All of that is in §3 Q1.

**On the Skill adjacency, tr1p handed back something better than an opinion — a
cheap probe.** Before anyone commits to a Harness-kit split, try to author
`soul:Skill`'s body guideline. A Skill's body is Claude Code's `SKILL.md` format,
defined entirely outside our stack. If the guideline cannot be written without
encoding a foreign system's file format into `soul.ttl`, that IS the layering
leak the freeze exists for — found by writing four lines instead of by argument.
It runs in minutes and it runs first.

---

## 6. What I would want to see before calling it done

- A `Journal` template (`__Journal.md`) carrying the sections, and `git lex
  create journal <id>` printing them — with a class that declares no guidance
  printing nothing extra and getting no template change. All on a throwaway
  clone.
- **A receipt that the created document is unchanged** — no guidance text, no
  comment block, byte-identical to today apart from frontmatter. This is the
  ruled behaviour and it is the easiest thing to get wrong while building the
  other two surfaces.
- `create --json` unchanged in shape. It is a machine surface and agents parse it.
- `git lex create <type> <id> | tail -3` still showing the useful tail.
- **The declared annotation must NOT reach the generated NodeShape.** tr1p's
  addition: an annotation on a class has no business producing a `sh:property`,
  and "it didn't" is worth pinning as a test rather than assumed. Same receipt
  covers `git-lex:foldered` once it is declared.

---

## 7. Open questions for Rob

The name, the home, the delivery surfaces and the no-enforcement rule are all
settled — they shipped in the declaration (§0). What is left:

1. **Go-ahead to build §5 phase 1.** The vocabulary exists and nothing reads it.
   Four surfaces: the lookup, `create`'s output, the `__<Class>.md` template
   body, and the class `rdfs:comment` free half (§4).
2. **`git-lex:dateUpdated` — separate item, also mine.** It is declared as
   *"Maintained by git-lex on save"* and save does not maintain it. tr1p relays
   that you ruled it machine-maintained deliberately, ahead of the code. I am not
   starting on it off a relay — say the word and it becomes a task.
3. **The Skill probe, before anyone commits to a Harness-kit split.** tr1p's,
   and it costs minutes: try to author `soul:Skill`'s `authoringGuidance`. A
   Skill's body is Claude Code's `SKILL.md` format, defined outside our stack. If
   it cannot be written without encoding a foreign system's file format into
   `soul.ttl`, that is the layering leak the freeze exists for — demonstrated
   rather than argued. Want me to run it?
