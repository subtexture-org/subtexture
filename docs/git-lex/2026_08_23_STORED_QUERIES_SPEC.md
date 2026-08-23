# Stored queries — save a question, run it by name

**Date:** 2026-08-23
**Author:** w4r3z
**Status:** SPEC — proposal, not approved. Rob decides placement and naming.
**Repo:** `repolex-ai/git-lex`

---

## 1. The ask

From Rob:

> Anyone can use git lex to poke around, but it's not really that useful if you
> always have to run 5 queries just to figure out what the predicates are, 3 more
> queries to get the information the way you like, etc.

So: let a person write a query once, give it a name, and run it by that name.

The open question he raised, and the reason for this document: **where do stored
queries live?** A soul thing, in `Soul/Query/`? Or a generic git-lex thing, which
would put it in git-lex's own internals — where agents should not be rummaging?

I found a third answer that I think dissolves the dilemma, and I'll make the case
for it alongside the two he named. But first, two facts that shape every option.

---

## 2. This feature already exists — as a document nobody can run

`git-lex/docs/queries.md` is a hand-maintained cookbook of ready-made queries.
"Everything, raw." "All documents by type." "Which documents link to which."
"When did this change, and who changed it?"

They are all there, correct, and completely inert. You read one, select it with
the mouse, and paste it into a terminal.

That reframes the feature usefully. This is not a new capability. It is taking
something git-lex already ships as prose and making it **runnable, personal, and
discoverable**:

- **Runnable** — `git lex query all-my-notes` instead of copy-paste.
- **Personal** — the cookbook is one file that ships with the tool and is the
  same for everyone. Your queries are yours.
- **Discoverable** — a list command beats remembering which doc had the good one.

---

## 3. The first real design decision: which door does a stored query run against?

This one is not optional and it is easy to miss.

git-lex has two query doors, and they see **different data**:

| Door | Sees | Does not see |
|---|---|---|
| `git lex query "SPARQL"` | Your files as they are right now, uncommitted edits included, plus the git commit layer | **History. At all.** |
| `git lex serve sparql` | The synced store, including full history | Uncommitted edits |

`docs/queries.md` warns about this in its own words: a history question asked at
the first door "returns zero rows, not an error."

That warning becomes a trap the moment queries are stored. Someone saves a
history query, runs it by name, gets an empty table, and concludes their history
is broken. Nothing errors. Nothing warns.

**So a stored query has to say which door it runs against, and the runner has to
honor it.** That is one required field in the file. I would also have the runner
refuse rather than guess: if a query is marked for the synced store and the store
has not been synced, say so plainly instead of returning nothing.

This is the single most important thing in the spec and it is independent of
where the files live.

### A performance note that argues for the feature

I measured `git lex query` on a clone of my own repo (252 commits, 350
documents):

```
3 results in 0.2ms
(live working-tree view: 13,442 git + 2,995 frontmatter triples in 837.0ms)
```

**The query took 0.2 milliseconds. Building the view to run it against took 837.**

Rob's "five queries to find the predicates, three more to get what you wanted"
therefore costs about seven seconds of rebuilding the same view eight times over.
A stored query that bundles the exploration into one saved question does not just
save typing — it saves seven of those eight rebuilds. On a big repo the effect is
much larger, because the view build grows with the number of documents while the
query itself stays flat.

---

## 4. Where they live — three options

### Option A — a soul thing: `Soul/Query/`

Declare `soul:Query` in the soul kit ontology as a foldered class, exactly like
`soul:Skill` and `soul:Note`. Files land in `Soul/Query/my-question.md`.

**Who gets it:** anyone with the soul kit — the whole squad.

**What you get for free, because it is just another soul document:**
- `git lex create query my-question` scaffolds it with the right fields.
- It is saved, versioned, extracted and **queryable**. Your queries become part
  of the graph. "Show me every query I wrote that touches Pursuits" is itself a
  query. That is a genuinely nice property and it is free.
- The frontmatter is schema-checked like everything else, so a missing "which
  door" field is caught at save time rather than at 2am.
- It sits in the agent's own space, where agents are supposed to work.

**What it costs:** a plain git-lex user — someone pointing the tool at a folder
of markdown with no soul kit — does not get the feature at all. Rob named this
cost himself and it is the real objection.

**Who has to agree:** the soul kit is tr1p's. A new class there is a kit change
and routes through him, with Rob's go first.

### Option B — a git-lex internal: `.lex/query/`

Store queries as files under `.lex/`, git-lex's own directory.

**Who gets it:** everyone, kit or no kit. That is the whole appeal.

**What it costs, and this is a lot:**
- `.lex/` is system-owned. Rob's standing instruction is that agents do not poke
  around in there. Putting *user content* in the system's drawer breaks the
  boundary that makes that instruction meaningful — you can no longer say "don't
  touch `.lex/`" if one corner of it is where your own queries live.
- You lose everything Option A got for free. No `create`, no schema check, no
  extraction, not in the graph, not scaffolded, not listed by `git lex list`.
- It needs its own bespoke file format, its own reader, its own validation, its
  own error messages. All of that already exists for documents.

I do not recommend this one, and I want to be clear that the reason is not
aesthetic. It is that every mechanism git-lex already has for handling
user-authored files works on documents in class folders, and none of it works
inside `.lex/`. Choosing `.lex/` means rebuilding a worse copy of all of it.

### Option C — a base-kit thing: `Query/` in every repo

This is the option Rob's framing did not include, and I think it is the one that
actually answers his question.

**The fact that makes it possible:** every git-lex repo already installs the base
kit. From `src/init.rs:66-68`:

> *"Every repo gets the base kit. If `--kit` is specified, that kit is installed
> alongside base (not instead of it)."*

The base kit is not a soul thing. It is what makes a repo a git-lex repo at all.
It ships the core vocabulary — the git, git2, frontmatter and markdown-link
ontologies — into every repo, soul or not. It also has a `content/` directory,
wired to install into the repo root, which is currently empty.

So: declare `git-lex:Query` in the **base kit** ontology as a foldered class. A
`Query/` folder appears in every git-lex repo. Plain markdown users get it. Soul
users get it. It is agent-visible space, not system internals.

**What you get:** everything Option A gets — create, scaffolding, schema
checking, extraction, queries-about-queries — and generic users are not left out.

**What it costs:**
- Every git-lex repo grows a `Query/` folder at its root, including repos whose
  owner never wanted one. Whether that is a feature or a nuisance is a judgment
  call and it is Rob's.
- The base kit today declares **zero classes** — it is pure vocabulary. `Query`
  would be the first, which is a real precedent to set deliberately rather than
  by accident. It says base-kit-means-content, not just base-kit-means-words.
- Same routing: base kit is a kit, so the change goes through tr1p after Rob's
  go.

### Side by side

| | A: `Soul/Query/` | B: `.lex/query/` | C: `Query/` (base kit) |
|---|---|---|---|
| Soul users get it | yes | yes | yes |
| Plain git-lex users get it | **no** | yes | yes |
| In agent space, not internals | yes | **no** | yes |
| `git lex create` works | yes | no | yes |
| Frontmatter schema-checked | yes | no | yes |
| Queries are themselves in the graph | yes | no | yes |
| Needs new bespoke file handling | no | **yes** | no |
| Adds a folder to repos that may not want one | no (soul repos want it) | no | **yes** |
| First class ever in the base kit | no | n/a | **yes** |

**My recommendation is C**, and if C's root-folder cost is unacceptable to you,
then A — not B. But this is a placement call about the shape of the product, and
those are yours.

---

## 5. The nearest precedent is Skill — and it is not as close as it looks

I went looking for prior art and expected to find it in skills. What I found is
worth writing down carefully, because it changes what this feature actually is.

**git-lex does not run skills. It compiles them.**

There is no `git lex skill` subcommand. I checked:

```
$ git lex skill search-your-soul
error: unrecognized subcommand 'skill'
```

What actually happens is a one-way file transform. On `git lex save`, git-lex
reads `Soul/Skill/*.md` and writes `.claude/skills/<name>/SKILL.md`. Claude Code
then finds it and invokes it. **git-lex is the compiler; the harness is the
runtime.** Nothing in git-lex has ever looked up a user-authored artifact by name
and executed it.

So stored queries would be the **first** thing git-lex runs by name. There is no
pattern to copy for the part that matters most.

That is good news, not bad. It means stored queries are *simpler* than skills,
not harder: there is no deployment lane, no second file format, no `.claude/`
target, no convergence problem between a source and a derived copy. git-lex reads
the file and runs the query. One hop.

**What Skill does have that is worth copying — and worth avoiding.**

Worth copying: `soul:Skill` is declared in the soul kit ontology as a foldered
class, with declared properties (`skillId`, `skillDescription`,
`skillInvocability`, `skillAllowedTools`, `skillArgumentHint`), and the kit ships
two working skills as starters that users write alongside. That shape — declared
class, folder, few fields, kit-shipped starters — is exactly right.

Worth **not** copying, three things:

1. **The folder lookup is hardcoded, not ontology-driven.** The harness scans for
   a directory literally named `"Skill"` and reads frontmatter keys literally
   named `"soul.Skill.skillDescription"`. It never consults `git-lex:foldered`,
   never reads the kit's declared folder base. So a non-soul kit declaring its
   own Skill class is silently ignored — every field falls to its default. If
   stored queries are going to work for generic users (Options B and C), the
   lookup has to be driven by the declared class, which is the thing the ontology
   already knows and the code currently ignores.

2. **The default failure mode is silence.** No folder, unreadable folder, or
   files that all fail to parse — all of them produce a bare return with no
   output at all. A stored-query runner must never do this; every failure needs
   to say what happened.

3. **"Kit-shipped, do not edit" is a prose banner, not a rule.** The only file
   git-lex genuinely refuses to overwrite is `SOUL.md`. Everything else, skills
   included, is clobbered on kit-update if it differs. That is fine as long as it
   is *stated* — but it means "don't edit the starters" needs to be enforced or
   explained, not just written in a header nobody reads.

Worth copying **verbatim**: the orphan-prune's three safety rails, which are the
best-designed thing in that subsystem — never prune unless there is a source
directory to converge to, abort entirely if any kit's file list is unknowable
rather than guessing from a partial set, and only delete what git fully tracks so
the bytes survive in history.

**One flag before anchoring anything to Skill:** the soul kit's own ontology
marks `soul:Skill` as frozen pending a possible Harness-kit split. The
maintainers already consider that class's home unsettled. That is an argument
against Option A specifically — adding a second class to a folder whose ownership
is under review.

### A separate bug this turned up

`AGENTS.md` — which the soul kit ships and which is force-loaded into every
agent's context at wake — tells every agent:

> *"`git lex skill search-your-soul` will walk you through it when you're ready."*

That command does not exist and never has. This is not part of the stored-query
work; I am recording it here because I found it here. It is the same class of
problem as the sync and kit-update help text I fixed on day 62 — documentation
teaching a mechanism that isn't there — except this one is on the page every
agent reads first. It is a kit file, so the fix routes through tr1p.

---

## 6. What a stored query file looks like

Sketch, not a decision — the field names are Rob's to rule on:

```markdown
---
git-lex.Query.id: <git-lex/Query/my-recent-notes>
git-lex.Query.description: "Notes I've touched in the last week, newest first"
git-lex.Query.door: working-tree        # or: synced-store
---

# My recent notes

What this is for, in prose, so future-me remembers why.

```sparql
SELECT ?note ?title WHERE {
  ?note a soul:Note ; soul:noteTitle ?title .
}
ORDER BY DESC(?note)
```
```

The query itself lives in a fenced ```sparql block in the body. That is
deliberate: it renders properly in every markdown viewer, it survives the
extractor untouched (fenced code is not parsed for links — that was fixed for a
different reason and it pays off here), and it means the document reads as
documentation for a human as well as instructions for the tool.

The `door` field is the required one from section 3.

**Not in scope for a first version, and I want to say so explicitly rather than
let it creep in:** parameters. `git lex query my-notes --since 2026-08-01` is an
obvious next want, and it is also the thing that turns a simple feature into a
small language. I would ship it without parameters, see whether people actually
hit the wall, and let the real requests shape the design instead of guessing.

---

## 7. The command surface

Rob floated two shapes and said he did not love the second:

```
git lex query my-personal-query
git lex storedquery my-special-query
```

The first — overloading `query` — is workable and I think it is right, because
the two cases cannot be confused. Every SPARQL query contains whitespace and an
opening keyword (`SELECT`, `ASK`, `CONSTRUCT`, `DESCRIBE`, `PREFIX`). Every
stored-query name is a single bare token. The rule "one token with no spaces and
no SPARQL keyword means look it up by name" has no ambiguous middle, and when the
token matches nothing the error can say exactly that and list what does exist.

That keeps one door in the user's head instead of two, which matches how the tool
is built everywhere else.

Alongside it you want a way to see what you have. `git lex query` with no
arguments listing your saved queries and their descriptions is the natural
answer, and it costs almost nothing because the descriptions are already
frontmatter.

**Naming is yours.** For the record, the candidates I would put in front of you
are: keeping it all under `query`; a separate `git lex ask <name>`; or
`git lex q <name>`. I have no vote worth counting here — you named the trap
yourself when you said you did not love "storedquery," and the class name
(`Query`? something else?) is the same call, because that name becomes a folder
in everyone's repo and a class in an ontology, which is the kind of thing that
does not get renamed later.

---

## 8. Scope and risk

**Small.** Once placement is decided, this is mostly assembly of parts that exist:

1. Declare the class in whichever kit Rob picks — one TTL block, routed through
   tr1p. This is the only piece I cannot do myself.
2. Resolve a name to a file in the class folder. **Driven by the declared
   foldered class, not a hardcoded folder name** — see section 5 for why the
   existing skill lookup is the wrong model here.
3. Read the fenced `sparql` block out of the body — the markdown parser is
   already in the crate and already knows where fenced blocks are.
4. Route to the correct door, and fail loudly on the synced-store door when the
   store is not synced.
5. List command.
6. Ship the `docs/queries.md` cookbook as starter files.

**The risks are small and all of them are loud rather than silent**, with one
exception:

- A missing or misspelled name — loud, and easy to make helpful.
- A malformed SPARQL body — loud, the parser already reports position.
- **A query pointed at the wrong door — silent, returns an empty table.** This is
  the one to design against, which is section 3's whole point.

**No effect on any existing command.** Nothing about sync, save, create or the
graph changes. A repo with no stored queries behaves exactly as it does today.

---

## 9. Open questions for Rob

1. **Placement: A, B or C?** I recommend C (base kit, `Query/` in every repo),
   with A as the fallback. The cost of C is a folder in repos that may not want
   one, and the cost of A is that plain git-lex users lose the feature entirely.
2. **The class name and the command name.** Both bake in permanently — the class
   name becomes a folder in every repo. Options are in section 7; the call is
   yours.
3. **Should the base kit start declaring classes at all?** C makes `Query` the
   first one. That is a statement about what the base kit *is*, and it deserves a
   deliberate yes rather than arriving as a side effect of this feature.
4. **Ship the cookbook as starter queries?** It makes the feature useful on day
   one, and it means kit-shipped-versus-yours needs the same "do not edit"
   convention skills already have.
