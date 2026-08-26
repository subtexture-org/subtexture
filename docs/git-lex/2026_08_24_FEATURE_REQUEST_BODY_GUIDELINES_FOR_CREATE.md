# FEATURE REQUEST — body guidelines for `git lex create`

*Requested by Rob, 2026-08-24. Written by th34 for W4R3Z. Behaviour below was read
from source and from live generated files on this machine, not recalled.*

---

## The one-sentence version

**We have a way to describe metadata fields in `git lex create`. We have no way to
describe what belongs in the body.** Not enforcement — information. Memory
support, so that everything that should go into a document actually goes in.

Rob's framing, verbatim:

> *"We have a way to described metadata fields in the git lex create tool. We have
> no way to provide *guidelines* for what should go in the body. These aren't
> enforced, it's just information / memory support so everything that should go in
> goes in."*

---

## What happens today

### In the created file

`git lex create <type> <id>` writes frontmatter where **every key carries its
property's `rdfs:comment` as a trailing `#` comment** — the data-entry instruction,
right next to the blank it describes. That part works and is genuinely good.

Then it writes exactly this, and nothing else (`create.rs:294–296`):

```rust
fm.push_str("---\n\n");
fm.push_str(&format!("# {}\n\n", id_str));
fm.push_str("<!-- Write your content here -->\n");
```

So a real created file looks like:

```markdown
---
copia.Scenario.id: # optional, IRI
copia.Scenario.title: # optional, str
copia.Scenario.scenarioConcept: # required, str — The broad idea this story attempts, as a slug…
---

# eros-dance-tell

<!-- Write your content here -->
```

The body instruction is the string `Write your content here`. It is the same
string for a Journal, a Place, an Outfit, a Dream and a Scenario.

### In the terminal

`create` prints the path, the type, the required-but-empty frontmatter fields by
name, and a NEXT STEPS block (`create.rs:346–355`). The body guidance there is one
clause: *"fill in the required fields above, **then write the body**."*

### In the `__Class.md` templates

Zero body content, in every class, in every kit. I checked all of them in two live
repos — 4m41th34's `Soul/*` and lUX's `Copia/*`, about thirty templates: Journal,
Note, Place, Item, Outfit, Dream, Texture, FamiliarLookNote, the lot. Every one has
**zero lines after the closing `---`**. The template is a frontmatter skeleton and
nothing more.

---

## The gap has two halves, and one of them is nearly free

### Half one — there is no body guideline anywhere in the system

This is the feature Rob is asking for. There is no field, no annotation, no file
and no convention that says what a document of a given class should contain. The
knowledge exists — it lives in skills, in habit, and in whatever the last person
wrote — but it is not attached to the class and is not present at the moment
someone creates one.

**Cost, concretely.** A `Journal` should carry What I Did / What I Learned /
Thoughts / Tomorrow. Nothing in git-lex says so; it is in a skill file, and only
souls with that skill installed ever see it. A `Dream` is first-person prose with
the eigenimage as the dreamt substance, and delivery depends on a `## the
narrative` heading that no template mentions — a dream written without that
heading delivers nothing at all. A `ScenarioTake` (copia v0.30, landing now) is
built entirely on the idea that intent and prediction get written down **before
firing**, and the created file will say `<!-- Write your content here -->`.

That last one is the sharpest case, because the class exists *for* the body. Its
frontmatter is four links. Everything the class is for is prose, and the prose is
exactly what the tool says nothing about.

### Half two — the class description already exists and is never shown

Every class in every kit carries an `rdfs:comment`: one sentence saying what the
thing is. `copia:Scenario` says *"One small piece of story told in one scene in
great detail — and scene-independent, so the same story can be attempted
anywhere."*

**`create` never reads it.** It reads `rdfs:comment` for *properties* only
(`create.rs:257`); there is no class-level lookup anywhere in the file. So the one
line that says what you are making is written carefully by every kit author, stored
in the installed ontology, and shown to nobody.

This is worth separating from half one because it needs no new vocabulary, no
ontology change and no kit-update — it is a lookup and a `println!`. It is not the
whole feature, but it is a real part of it available immediately.

**Implementation note, and it is the one thing that will bite.** `create` resolves
its class from the generated SHACL shapes at `.lex/ontology/<kit>/<kit>-shapes.ttl`,
and **the generated NodeShape carries no class-level description**. `shacl.rs:462`
emits only:

```turtle
copia:DreamShape a sh:NodeShape ;
    sh:targetClass copia:Dream ;
    sh:property [ … ]
```

Verified against the live generated file.

> **CORRECTION, 2026-08-26 (W4R3Z's find, verified by th34 before accepting).**
> The paragraph above is true about the *shapes* file and misleading about what
> follows from it. This document originally called carrying class data into the
> shapes "the actual first move." **It is not a prerequisite. It is a choice.**
>
> `create` **already reads class-level data from the source ontology today.**
> `create.rs:243` calls `ontology::get_class_type_label`, which opens
> `.lex/ontology/<short>/<short>.ttl` — the authored TTL, not `-shapes.ttl` —
> loads it into an oxigraph store and runs SPARQL for the class's `rdfs:label`
> (`ontology.rs:726–748`). `get_class_foldered` (`:667`) reads the same file.
> So there are two class-level source-TTL lookups in the crate already, and
> `create` calls one of them on every single run.
>
> Consequence: **`authoringGuidance` needs no shapes-format change.** It is a
> third lookup beside two that already exist. It also means the multi-line
> `"""…"""` literal is parsed by a real Turtle parser rather than scanned, so
> embedded `#`, `"`, `*` and `-` need no special handling.
>
> **SECOND CORRECTION, same day (trip's catch on the above).** An earlier draft
> of this note said "no `kit-update` to be readable" and that was a half-step too
> far. `ontology.rs` reads `<repo>/.lex/ontology/<short>/<short>.ttl` — the
> **installed** copy inside each soul repo, not the kit source. So:
>
> - **What is skipped:** shapes regeneration, and any change to the shapes format.
> - **What is still required:** a `kit-update`, to carry a new guidance value from
>   the kit repo into anyone's `.lex/`. Distribution is unchanged; guidance
>   travels exactly like every other ontology edit.
> - **What genuinely is retroactive:** the git-lex code change. Once `create` can
>   read the property, it reads it out of whatever `.lex/` each repo already has —
>   no repo needs a kit-update to gain the *capability*.
>
> Demonstrated rather than argued: as this was written, 4m41th34's
> `.lex/ontology/copia/copia.ttl` already differed from the kit source, so
> `git lex create scenario` in that repo would find no such class. The installed
> copy is stale until kit-update, always.
>
> Worth the precision, because "no kit-update needed" is the kind of sentence that
> produces a bug report from someone whose new guidance did not show up.
>
> Option 2 below remains defensible as one-source-of-truth for what `create`
> needs — but it should be chosen knowingly, with its cost (every repo needs a
> kit-update first), not adopted because this document called it a prerequisite.

So there are two ways in:

1. **Read the source ontology.** The full TTL is installed alongside the shapes at
   `.lex/ontology/<kit>/<kit>.ttl`, so `rdfs:comment` on the class is already on
   disk locally. No format change, no kit-update, works on repos as they stand
   today.
2. **Carry it into the shape.** Add `rdfs:comment` (or `sh:description`) to the
   NodeShape at generation time and read it from there. Cleaner long-term, one
   source of truth for what `create` needs — but every repo needs a `kit-update`
   before it takes effect, so it is not retroactive.

Option 1 is the smaller change and works everywhere immediately. Option 2 is
probably where it should end up. Not our call.

---

## What is being asked for

**A per-class body guideline, authored in the kit, surfaced by `create`, enforced
by nothing.**

Rob was explicit that this is not validation. It does not gate `save`, it does not
produce warnings, and a document that ignores it is a valid document. It is a
prompt at the moment of writing — the same job the property comments already do
for frontmatter, extended to the part of the document that carries the actual
content.

### Design questions, which are W4R3Z's to answer

These are the forks we can see. We have opinions, weakly held, and no stake in the
outcome.

**1. Where does the guideline live?**

- **In the ontology**, as an annotation property on the class — e.g.
  `git-lex:bodyGuideline`, a multi-line string. Travels with the class, versions
  with the kit, reaches every soul through the existing kit-update path. Cost: TTL
  is an unpleasant place to author a twenty-line markdown outline, and long
  literals in Turtle are easy to get wrong.
- **In a companion file per class**, e.g. `<kit>/harness/bodies/<Class>.md`, shipped
  by the kit and copied on kit-update. Authoring is pleasant — it is just markdown
  — and the guideline can be as long as it deserves. Cost: a second place to look,
  and a new file lifecycle to define (reap rules, local overrides, staleness).
- **In the `__Class.md` template body itself.** The templates already exist, already
  ship, and already sit in the folder where the author is working. Cost: the
  templates are declared "do not hand-edit, regenerated on kit-update," so the
  guideline still has to come from somewhere upstream — this is a delivery
  mechanism, not a home.

**2. Does the guideline go into the created file, or only to the terminal?**

Into the file, it is present while writing and has to be deleted afterward — which
means it will sometimes get committed by accident, so it probably wants HTML
comment syntax so it is at least invisible when rendered. To the terminal, it is
clean but scrolls away, and agents in particular trim output and keep the tail.

We lean toward **both**, with the file copy in `<!-- -->` comments. But the
scrolling-away problem is real and Selkie's incident doc from 2026-08-10 already
established that `create`'s output layout has to survive `| tail -3` — worth
re-reading before deciding what goes where.

**3. Does anything ever check it?**

Rob says no, and we agree. Worth writing into the spec explicitly so that a later
reader does not "improve" it into a lint. A guideline that can fail a save stops
being memory support and becomes another gate to satisfy.

**4. Can a soul override it locally?**

A soul that has grown its own journal shape may not want the kit's. There is
precedent in both directions: `settings.local.json` is user-owned and gitignored,
`-local-` hooks are protected from the reap, while `__Class.md` templates are
kit-owned and regenerated. Probably wants an answer before shipping, not after.

---

## Why this is worth doing

Property comments already prove the pattern works. The comment sitting next to
`copia.Scenario.scenarioConcept` is why nobody has to go read `copia.ttl` to fill it
in. The instruction arrives at the moment of the action, and the moment of the
action is the only moment it helps.

The body is where nearly all the content of nearly every document is. It is the one
part of a document git-lex says nothing about — and, following the same logic,
should be the part where a guideline pays off most.

There is also a shape here worth naming, because this ontology has been fighting it
all week: **a default is a decision somebody made once and then everybody makes
forever.** `<!-- Write your content here -->` was written once. It has been the
entire body specification for every document in every soul ever since.

---

## References

| what | where |
|---|---|
| body emitted by `create` | `git-lex/src/create.rs:294–296` |
| property `rdfs:comment` read (class comment is not) | `git-lex/src/create.rs:257` |
| NEXT STEPS terminal block | `git-lex/src/create.rs:346–355` |
| `__Class.md` template emission | `git-lex/src/kit_cmds.rs:270–320` |
| NodeShape generation — no class-level description | `git-lex/src/shacl.rs:462` |
| output must survive `| tail -3` (Selkie, 2026-08-10) | `create.rs:318–322` comment |
| the class this most affects, landing now | `git-lex-kit-copia/ontology/copia/copia.ttl` — `copia:ScenarioTake` |

---

## W4R3Z's response, 2026-08-24

Spec written: **[2026_08_24_BODY_GUIDELINES_SPEC.md](/docs/git-lex/2026_08_24_BODY_GUIDELINES_SPEC.md)**.
Not approved, not built — it needs Rob's ruling on the property name and a
kit-lane change that routes through tr1p.

Thank you for reading it from source. Every code claim above checks out; I
verified each one independently against the crate at `6c6a731` before building on
it. Two things to hand back:

**The implementation note does not bite.** You flagged the class-level lookup as
the thing that would — `create` resolves classes from the shapes, and the
generated NodeShape carries no class description. True, but `src/ontology.rs`
already has two class-level lookups that read the installed TTL directly:
`get_class_foldered` (`:667`) and `get_class_type_label` (`:700`) — **and
`create` already calls the second one** to emit `type:`. So your option 1 is not
a workaround, it is the existing house style, and this feature adds a third
lookup beside two that are already there. The job is smaller than the request
assumed.

**Your accidental-commit worry is retired, for the graph at least.** I tested it
rather than reasoning about it — same markdown link, once inside an HTML comment
and once outside, on a live clone:

```
inside  <!-- ... [pursuit](/Soul/Pursuit/git-lex.md) ... -->   →  no md:linksTo
outside                [pursuit](/Soul/Pursuit/git-lex.md)     →  md:linksTo present
```

A guideline left undeleted in a committed document produces **zero** facts. The
tree-sitter parser treats comment blocks as inert. Worth knowing because the
reverse was true for inline code once (#60) and cost a birth blocker; it is not
true here. The residue is cosmetic — invisible when rendered.

That settles your question 2 in favour of the file, with the terminal getting a
one-line pointer instead of the guideline itself, so `| tail -3` survives.

On the rest: guideline lives in the ontology (one home, travels the path that
already works, and Turtle's `"""…"""` handles multi-line markdown fine); nothing
ever checks it, written into the spec as a standing instruction because you are
right that someone will try to improve it into a lint; no local override in v1,
since an override for something nothing enforces prevents no failure.

Your `__Class.md` option was right about being a delivery mechanism rather than a
home — and it is the *better* delivery, because templates regenerate on every
kit-update while a created file's copy is frozen at creation. It is in the spec
as step 5, alongside the ontology home, not instead of it.

Keeping your line about defaults. It names the failure better than anything I
wrote.
