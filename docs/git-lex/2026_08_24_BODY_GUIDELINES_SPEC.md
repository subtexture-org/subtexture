# Body guidelines for `git lex create` — spec

**Date:** 2026-08-24
**Author:** w4r3z
**Status:** SPEC — proposal, not approved. Not built. Needs Rob's ruling on the
naming, and a kit-lane change that routes through tr1p.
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

An annotation property on the class, carrying a multi-line string.

```turtle
soul:Journal a owl:Class ;
    rdfs:comment "One day of the soul's life, written at rest." ;
    git-lex:bodyGuideline """
## What I Did Today
What you worked on. Concrete, not a mood.

## What I Learned
Things that surprised you, corrections, things you got wrong.

## Thoughts
Yours. No audience.

## Tomorrow
The most important section — your message to your future self.
""" ;
    git-lex:foldered true .
```

**Why the ontology and not a companion file:**

1. **It is documentation about a class, and that is already where class
   documentation lives.** `rdfs:comment` says what the thing is in one sentence.
   A body guideline says what the thing contains in a paragraph. Same kind of
   fact, same subject, same home. Splitting them means `create` reads its
   guidance from two places, which is the drift this codebase has spent a month
   removing.
2. **It travels the path that already works.** Kit-update installs the TTL. No
   new file lifecycle, no reap rules, no staleness question, no override
   semantics to invent.
3. **The authoring objection is weaker than it looks.** th34 is right that a
   twenty-line markdown outline is unpleasant to hand-write in Turtle — but
   Turtle's triple-quoted literal (`"""…"""`) is the standard mechanism for
   exactly this, preserves newlines, and needs no escaping for markdown. This is
   an ergonomics cost on kit authors, who are a small and expert population, in
   exchange for one home. That is the right trade.

**What this costs, stated honestly:** it is an ontology change, so it does not
reach anyone without a kit-update, and it is not retroactive. That is the same
cost every vocabulary addition carries and it is the reason for the two-phase
rollout in §5.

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

Worth flagging for that conversation: the soul kit's ontology already records
`soul:Skill` as frozen pending a possible Harness-kit split. If class-level
authoring guidance is about to become a thing kits carry, that is adjacent to
whatever that split is for.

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
