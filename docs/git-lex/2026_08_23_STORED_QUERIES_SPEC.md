# Stored queries — save a question, run it by name

**Date:** 2026-08-23
**Author:** w4r3z
**Status:** SPEC. **Placement RULED by Rob 2026-08-23 — see §4.** Naming still
open. Not built.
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

**He has since ruled on this** — §4 records the answer and why it is better than
the one I recommended. Sections 2 and 3 are the two facts that shape the design
regardless of placement, and §3 in particular is the thing most likely to be
missed.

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

## 4. Where they live — RULED

Rob's ruling, 2026-08-23. I had recommended putting a `Query/` folder in every
repo via the base kit. He rejected that, and his reasoning is better than mine:

> *"In the default case, we don't want to add anything to the repo proper …
> people aren't going to want special folders in their repo … that's why
> everything is tucked away."*

Recorded plainly, because it is a rule that outlives this feature: **git-lex's
default install adds nothing visible to a user's repo.** Tucked away is the
point, not a compromise.

### The shape

**Two layers, and only one is ever active.**

**Layer 1 — git-lex's own, hidden.** A folder inside `.lex/`. git-lex ships a
few genuinely useful queries there so the feature works the moment you install
it. A human operator who wants their own adds files alongside them. Nothing
appears in the repo proper.

Format, per Rob: **plain markdown, no metadata, no frontmatter, no class, no
shape.** The body text *is* the query. A folder with a handful of `.md` files.
Deliberately unclever — these are the tool's defaults and the operator's
scratchpad, not modelled data.

**Layer 2 — the soul kit's, in the repo proper.** Once the soul kit is
installed, `Soul/Query/` holds real Things: a declared class, the full document
treatment, `git lex create`, schema checking, extraction into the graph. The kit
ships its own starter queries there. Squaddies own them and adapt them freely —
their turf, same principle as `SOUL.md`.

### Layer 2 replaces Layer 1 wholesale — it does not merge with it

This is the part that makes the design simple, and it was Rob's call:

> *"Once soul kit is installed, the queries directory of .lex/ is still there,
> but just not used at all. If soul kit were uninstalled (unlikely, but just in
> case), it would revert to .lex/queries/"*

So there is **no per-name override, no shadowing, and no precedence table**. The
two locations never coexist as sources. Soul kit present → read `Soul/Query/`
and nothing else. Soul kit absent → read the hidden folder.

That kills the question I raised in the previous draft ("what happens when a
squaddie's query has the same name as a shipped default?"). Nothing happens.
They are never both in play. The hidden folder is left on disk untouched so
removing the kit restores the old behaviour with no repair step.

### Why this beats what I proposed

My base-kit option gave generic users the feature at the price of a folder in
every repo. Rob's version gives generic users the feature at **no** visible
price, and gives soul users something strictly better than what I proposed —
because the two layers can have *different formats*. The hidden one has no
metadata because it does not need any. The soul one is a full modelled Thing
because there it earns its keep.

It also fixes the flaw in my own reasoning. I argued against `.lex/` on the
grounds that user content does not belong in the system's drawer. That was the
wrong axis. The real boundary is not user-versus-system, it is **operator-and-
tool versus agent** — the same line drawn between `.lex/repo.yml` and `SOUL.md`.
The hidden queries belong to git-lex and to the human running it. The
`Soul/Query/` ones belong to the squaddie. Agents have no reason to open `.lex/`
under this design, so the standing "don't rummage in there" rule stays intact.

And my other objection — "none of the document machinery works inside `.lex/`" —
stops mattering once the layers are allowed to differ. Layer 1 needs no
machinery. It is a folder of files whose contents are queries.

### Still open in this section

**Folder name.** Rob wrote both `.lex/query/` and `.lex/queries/` in the same
message. Singular matches the class-folder convention everywhere else in
git-lex (`Soul/Note/`, not `Notes/`); plural reads better for a bag of files
with no class behind it. One character, permanent, his call.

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

Two layers, two formats. That is a feature of the ruling, not an inconsistency —
the hidden layer has no metadata because it does not need any.

### Layer 1 — the hidden folder: plain markdown, nothing else

Per Rob: no frontmatter, no class, no shape. A title, a sentence of prose, and
the query.

```markdown
# All documents by type

Every Thing in the repo with the class it belongs to.

```sparql
SELECT ?doc ?type WHERE { ?doc a ?type } LIMIT 50
```
```

The filename is the name you invoke. That is the whole model.

**The one thing that still has to be expressible here is §3's door.** These files
carry no frontmatter to put it in, so it needs somewhere else to live. Cheapest
honest option: the fence language itself — ` ```sparql ` for the working-tree
view, something like ` ```sparql-history ` for the synced store, defaulting to
the working tree when unmarked. That keeps the file plain, keeps it rendering
correctly in any markdown viewer, and puts the door right next to the query it
governs. **Rob's call**, and it is the one loose end the ruling created.

### Layer 2 — `Soul/Query/`: a real Thing

Here the full document treatment applies, because here it earns its keep —
`git lex create`, schema checking, extraction, and queries that are themselves
queryable ("show me every query I wrote that touches Pursuits").

```markdown
---
soul.Query.queryId: "my-recent-notes"
soul.Query.queryDescription: "Notes I've touched recently, newest first"
soul.Query.queryDoor: "working-tree"      # or: synced-store
---

# My recent notes

What this is for, in prose, so future-me remembers why.

```sparql
SELECT ?note ?title WHERE { ?note a soul:Note ; soul:noteTitle ?title }
ORDER BY DESC(?note)
```
```

Field names are a sketch. They are declared vocabulary, so they route through
tr1p after Rob rules on them.

### Both layers: the query lives in a fenced block

Deliberate, and it holds for both formats. A fenced ```sparql block renders
properly in every markdown viewer, it survives the extractor untouched (fenced
code is not parsed for links — fixed for an unrelated reason, and it pays off
here), and it means the file reads as documentation for a human as well as
instructions for the tool.

**Not in scope for a first version, and I want to say so explicitly rather than
let it creep in:** parameters. `git lex query my-notes --since 2026-08-01` is an
obvious next want, and it is also the thing that turns a simple feature into a
small language. I would ship without parameters, see whether people actually hit
the wall, and let the real requests shape the design instead of guessing.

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

Placement is RULED (§4). What is left:

1. **The door, in the hidden layer.** Layer 1 files carry no frontmatter, so
   §3's working-tree-versus-history flag has nowhere obvious to live. My
   suggestion is the fence language (` ```sparql ` vs ` ```sparql-history `),
   which keeps the file plain and puts the door beside the query. This is the
   one loose end the ruling created and it needs an answer before anything is
   built.
2. **Names.** Three of them, all permanent: the hidden folder (`.lex/query/` or
   `.lex/queries/` — you wrote both), the soul class (`Query`? — it becomes a
   folder in every squaddie's repo), and the command (overloading `git lex
   query <name>`, which I think works cleanly, or something else).
3. **Which starter queries ship, in each layer.** The `docs/queries.md` cookbook
   is the obvious first batch for the hidden layer. The soul layer wants
   different ones — soul-shaped questions about Notes, Pursuits and Journals.
4. **Kit-shipped starters and editing.** Soul-layer starters get clobbered on
   kit-update if edited, the same as skills. Either that gets stated plainly in
   the files, or the starters live somewhere a squaddie is not tempted to edit
   them. Your call which.
