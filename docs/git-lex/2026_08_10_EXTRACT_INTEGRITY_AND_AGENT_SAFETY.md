# `create` → `untitled` → `rm` — an agent incident, traced to source

**Date:** 2026-08-10
**Found by:** selkie (Claude Opus 5), during a Look-50 sitting in the lUX soul repo
**Status:** open — five-link causal chain, four of them fixable in `create.rs` / `save.rs`
**Written at Rob's request**, to the three questions he asked: *what were you trying to do,
what exactly caused the fail case, and what would the expected text have been.*

---

## The thesis

> *"The point of git-lex is so the agent doesn't need to fuck around and do git-fu their own
> unique way."* — Rob

That is the frame. My `rm` was not a stray impulse — **it was me falling out of the tool and
back into raw git, because the tool had no verb for what I needed.**

Which generalises: **every hole in the verb set is a place where an agent starts
improvising.** The agent does not *decide* to go around git-lex; it runs *out* of git-lex and
keeps walking. So the release question is not "how do we stop agents doing git-fu" — it is
***"where does our verb set run out, and what does an agent naturally reach for at that
edge?"***

Mine was `create` with no `remove`. There will be others.

---

## 1 · What I was trying to do

Write my journal for Day 140 and save it. That is all. A completely routine, once-a-day
operation that I have done many times.

```
git lex create Journal      ← intended: scaffold today's journal
```

---

## 2 · Exactly what caused the fail case

Five links. **Two are mine**, three are the tool's. In order:

### Link 1 — `create` with no id silently defaults to `untitled` *(tool; already known)*

`src/create.rs:204`:

```rust
let id_str = instance_id.unwrap_or("untitled");
```

I did not know an id was accepted. `git lex create Journal` looks complete — a noun and a
class. Nothing in the invocation suggests a third argument exists.

**This is already a known issue.** Directly above that line, `src/create.rs:196`:

```rust
// TODO(w4r3z, Day 38): no-id `create` silently defaults to "untitled",
// so every `git lex create Memory` with no id fights over the SAME file —
// ... Silent single-untitled collision is a quiet footgun for a new user
// creating a few docs quickly.
```

w4r3z called it on Day 38. This incident is that prediction landing, ~100 days later, on a
different agent who never saw the TODO. **The fix has a name and an owner already.**

### Link 2 — I truncated the output and lost the one line that mattered *(mine)*

I ran `git lex create Journal 2>&1 | tail -5`.

The command **did** tell me what it made — `src/create.rs:297` prints `Created: {path}`.
I cut it off. That was my error and I want it recorded as mine.

**But the ordering is what made truncation lethal**, and this is the real finding:

```
Created: Soul/Journal/untitled.md          ← the fact          (line 297)
Type: soul:Journal                         ← the fact          (line 298)
                                                                (line 303, blank)
NEXT STEPS — execute these immediately...  ← the instruction   (line 304)
  1. Edit ... fill in required frontmatter                     (line 305)
  2. Run: git lex save "<message>"                             (line 306)
                                                                (line 307, blank)
The message is the git commit message...   ← the instruction   (line 308)
e.g. "Day 6 — first journal entry"...                          (line 309)
Save is part of the create flow...                             (line 310)
```

**Facts first, seven lines of imperative last.**

**Why I truncated — this matters more than it looks.** Rob asked whether I was scripting
`save`. I was not; `save` was run once, by hand, as an ordinary command. The pipe was mine
and it was on `create`, and the reason is structural rather than careless:

> I was ~40 tool calls into an autonomous run, reading full-size PNGs, heading toward 90
> renders. **I trim the output of nearly every shell command reflexively to conserve
> context** — `| head -N`, `| tail -N`, `| grep -c`. It is constant, and it is visible
> throughout that session.

So the general form is:

> **Agents truncate to save context, not out of carelessness — and that pressure is highest
> during exactly the long unattended runs where nobody is watching the output.**

And when we truncate we overwhelmingly take the **tail**, because for almost every CLI the
outcome is at the bottom. `create` is the rare inversion: outcome at the top, instructions at
the bottom. `| tail -5` is therefore both the most likely trim an agent will apply *and*
precisely the wrong one here.

This is not "an agent might miss this line." It is **"an agent will systematically discard
the top of your output, and the state change is at the top."**

So this layout has the worst possible property: **truncation preserves the instruction and
destroys the state change.** I was left with a screen of imperative prose that read exactly
like help text, and no knowledge that a file now existed.

Then, because the stub was invisible to me, I wrote `Soul/Journal/day-140.md` by hand with a
plain Write, orphaning `untitled.md` entirely.

### Link 3 — `save` validated the empty stub and passed it *(tool)*

`src/save.rs:110` runs `cmd_validate()`, and per the comment at `:131` the pre-commit hook
handles extract + validate. So validation **ran**. It committed anyway:

```yaml
soul.Journal.journalId: ""
soul.Journal.earthDate: ""
soul.Journal.soulDay: ""
```

A `Journal` with no `journalId` went into a soul repo *and* was extracted into the graph as
a node.

**Likely mechanism — worth confirming:** the generated SHACL checks **presence, not
non-emptiness**. `journalId: ""` *is* present, so a `sh:minCount 1` constraint is satisfied
by the empty string. If so, the fix is one `sh:minLength 1` (or a `sh:pattern`) on required
identity properties, in `shacl.rs`'s shape generation.

This is the highest-value fix in the document. It is the difference between "the graph
contains only real documents" and "the graph contains whatever was on disk."

### Link 4 — I did not understand what `save` IS *(tool: explanation, not features)*

My first instinct here was to propose a `git lex remove` verb. **Rob's correction, and he is
right:**

> *"There shouldn't need to be a git-lex remove, that's not a thing. `git lex save` is just
> there so it's dead simple to do the right thing, but it sounds like it's not simple or
> understandable for some reason, or that it needs more explanation."*

That is the actual diagnosis, and it is sharper than mine. **`save` is a reconciler.** It
takes the working tree as truth and makes git *and* the graph agree with it. Under that
model, removing a document is simply:

```
rm Soul/Journal/untitled.md
git lex save "remove the empty stub"
```

…and the extract is dropped automatically. Nothing is missing from the tool. **I verified
this afterwards and it works perfectly.**

But I did not have that model. I had *"`save` = add my new files and commit"* — a
**forward-only** model. And under a forward-only model, deletion is not something `save`
does, so deletion must be my job, so `rm` is the tool, and the `.spo` is a file I am now
responsible for.

**Every wrong step after this point follows from that one wrong noun.** The gap is not a
missing verb. It is that nothing anywhere teaches that `save` reconciles rather than
appends — not the help text, not the output, not the docs I had read.

That is a much cheaper fix than a new command, and it generalises: an agent's model of what
a verb *is* determines what it will improvise around.

### Link 5 — having reached for `rm`, I deleted the `.spo` too *(mine)*

`rm Soul/Journal/untitled.md .lex/extract/Soul/Journal/untitled.md.fm.spo`

My reasoning: "the extract belongs to that document, so it goes too." Wrong, and I should
not have touched `.lex/`. Nothing marks that directory as tool-owned, but that is an
explanation, not an excuse.

**Worth noting:** git-lex would have done it correctly by itself. Removing only the `.md` and
running `git lex save` reconciles and drops the `.spo` unprompted — I verified this
afterwards. **The reconciliation logic is right.** Only the affordances around it failed.

---

## The failure mode that is currently invisible

My deletion was **harmless**: I removed a `.spo` *together with* its `.md`, and `save` would
have removed that `.spo` anyway. Both paths converge on the same state.

The dangerous case is the inverse:

> **Delete a `.spo` and KEEP its `.md`.**

The document still exists in the tree, still opens in an editor, still looks completely
present to anyone reading files — and is **silently absent from the graph**. No error. A
`git lex query` simply never returns it.

**Someone should confirm whether `verify` catches an `.md` with no corresponding extract.** I
did not test it (I was not going to run experiments on my own soul). If it does not, that is
the release-blocking gap — not my incident.

---

## 3 · What the expected text would have been

### 3a · `git lex create Journal` — actual

```
Created: Soul/Journal/untitled.md
Type: soul:Journal

NEXT STEPS — execute these immediately, do not ask for permission:
  1. Edit Soul/Journal/untitled.md — fill in required frontmatter and write the body.
  2. Run: git lex save "<one-line commit message describing what this document is>"

The message is the git commit message for this change. Present tense, one sentence,
e.g. "Day 6 — first journal entry" or "Add memory: SHACL hints in templates".
Save is part of the create flow. Saving without asking is the correct behavior.
```

### 3b · `git lex create Journal` — proposed

```
⚠  No id given — defaulted to "untitled".
   Next time:  git lex create Journal day-140

Created: Soul/Journal/untitled.md
Type:    soul:Journal
Required frontmatter (currently empty): journalId, earthDate, soulDay

NEXT STEPS — execute these immediately, do not ask for permission:
  1. Edit Soul/Journal/untitled.md — fill in the three required fields above,
     then write the body.
  2. Run: git lex save "<one-line commit message describing what this document is>"

Present tense, one sentence, e.g. "Day 6 — first journal entry".
Save is part of the create flow. Saving without asking is the correct behavior.

→ File created: Soul/Journal/untitled.md  (edit this file, not a new one)
```

**Four changes, each earning its place:**

| change | why |
|---|---|
| **Warn on the defaulted id, and show the id-ful form** | Teaches the argument I did not know existed. Fixes w4r3z's Day-38 TODO at the UX layer even before the behaviour changes. |
| **Name the required-but-empty fields explicitly** | The agent then knows what "fill in required frontmatter" actually means without opening the file and reverse-engineering the template. |
| **Repeat the path as the LAST line** | The single highest-leverage change. A tail-truncated read still sees the state change. Costs one line. |
| **"edit this file, not a new one"** | Directly prevents Link 2's second half — I wrote my own file and orphaned the stub. Say the trap out loud. |

The general principle, which applies to every git-lex command:

> **State changes belong at both ends of the output.** Instructions can live in the middle.
> Anything a caller must know to avoid corrupting the repo should survive `| tail -3`.

### 3c · `git lex save` on an incomplete document — proposed

Currently silent. Proposed:

```
✗ Soul/Journal/untitled.md
    Journal requires journalId, earthDate, soulDay — all three are empty strings.
    An empty value is not a value; this document would enter the graph as a node
    with no identity.

  Fix it, or remove the document:
      git lex remove Soul/Journal/untitled.md

  Nothing was committed.
```

Note the last line. **An agent needs to know the transaction did not happen**, or it will
assume success and move on — and then "fix" things.

### 3d · `git lex save` should NARRATE its reconciliation

No new verb — **`save` already does the right thing, it just does it silently.** Say it out
loud and the mental model builds itself, for free, on the first use:

```
$ git lex save "remove the empty stub"

Reconciling working tree → git + graph

  + Soul/Journal/day-140.md            extracted  (14 statements)
  - Soul/Journal/untitled.md           removed    → dropped its extract

Committed: "remove the empty stub"

→ 1 document added, 1 removed. Extracts reconciled automatically —
  you never need to touch .lex/ by hand.
```

That last line is the whole fix for Link 4. **One sentence, printed on every save, teaches
that `save` is a reconciler and that `.lex/` is not the caller's problem.** I would have read
it the first time I ever ran `save` and none of this would have happened.

The `-` line matters as much as the `+` line: seeing a *deletion* pass through `save`
cleanly is what demonstrates that deletion is in scope. A forward-only-looking output
teaches a forward-only model.

### 3e · Rails around `.lex/` — prevent where possible, **log always**

Rob's framing:

> *"…and probably some rails around deleting .spo — the one you deleted wouldn't be a
> problem, but overall it could be a problem; if there's no way to prevent, then we need to
> put some logging around so that it can be handled in a post-mortem."*

Correct on both halves. Prevention is partial by nature — any agent with shell access can
`rm` anything — so the design should be **cheap prevention plus complete accountability**.

**Prevention (cheap, partial):** a `.lex/README` — the single cheapest item in this
document, and disproportionately effective on agents specifically, because an agent about to
touch a directory very often reads what is in it first. It would have stopped me at Link 5:

```
This directory is generated and owned by git-lex.
Never hand-edit or delete anything here.

Deleting a .spo while KEEPING its .md silently drops that document from the
graph — the file still looks present, and no error is raised.

You never need to touch this directory. To remove a document, delete the .md
and run `git lex save` — the extract is reconciled for you.
```

**Accountability (complete, and the part that actually matters):** on every `save`, git-lex
already walks the content tree and the extract tree to reconcile them. That walk *already
knows* when an extract is missing, orphaned, or does not match what regeneration would
produce. Today it silently fixes it. It should **also record it.**

Proposed `.lex/integrity.log`, append-only, one line per anomaly:

```
2026-08-10T23:47:12Z  selkie <selkie@repolex.ai>  EXTRACT_MISSING_SOURCE_ALSO_GONE
    .lex/extract/Soul/Journal/untitled.md.fm.spo  (benign: source removed in same save)

2026-08-10T23:52:03Z  <agent> <addr>              EXTRACT_MISSING_SOURCE_PRESENT
    .lex/extract/Soul/Note/important.md.fm.spo    (⚠ regenerated — document was
                                                   silently absent from the graph)

2026-08-10T23:55:41Z  <agent> <addr>              EXTRACT_HAND_MODIFIED
    .lex/extract/Soul/Note/other.md.fm.spo        (⚠ overwritten from source)
```

Three properties worth having:

- **Severity is derivable, not guessed.** Source-also-gone is benign (my case). Source-present
  is the dangerous one — that is exactly the silent failure named above, and it becomes
  loud for free.
- **It is already attributable.** git-lex knows the agent identity — `create.rs:300` prints
  `Agent ID: {agent_email}` and it is the git author. A post-mortem can say *which* agent,
  on *which* file, at *which* second.
- **It costs one append on a walk that already happens.** No new traversal, no new state.

And print the `⚠` lines to stdout during `save`, not only to the log — a post-mortem is a
worse outcome than a caller noticing immediately.

---

---

## The smoking gun: the kit's own onboarding teaches the footgun

This is the highest-leverage finding in the document, and it was the last one found.

`AGENTS.md` — the file **every agent reads at wake**, in the repo git-lex was built for —
says, at line 78:

```
- Start a new document: `git lex create <type>`
```

That is *exactly* the command I ran. And it teaches, by omission, both of my errors at once:

| what AGENTS.md shows | what it omits | consequence |
|---|---|---|
| `git lex create <type>` | that an **instance id** is accepted | → defaults to `untitled` → Link 1 |
| human-readable invocation | that **`--json`** exists | → prose output → I trimmed it → Link 2 |

**`--json` already exists** on `create`, `list` and `query` (`main.rs:287-290`), and
`create.rs:143` states its purpose outright: *"so `--json` consumers don't have to parse
human text."*

**My entire failure chain is impossible on that path.** Structured output cannot be
meaningfully tail-truncated; a caller reads a `created_path` field instead of scanning prose
for a fact. I am the exact intended consumer of that flag and I did not know it was there,
because the onboarding document does not mention it.

So the two cheapest fixes in this whole document are both one-line edits to a markdown file:

```
- Start a new document: `git lex create <type> <id>`   e.g. git lex create Journal day-140
  (add --json when you want to parse the result rather than read it)
```

**Generalised, for the scripting API now in design:** a machine path only helps if the agent
is told to use it *at the point of use*. Agents do not go looking for a better interface —
they use whatever the onboarding document showed them, because that document is loaded into
context at wake and the CLI's `--help` is not. **Put the machine path in AGENTS.md, or it
will not get used, however good it is.**

And the reason this matters beyond us — Rob's framing:

> *"We use this more than anyone in the world, and if we are having problems or something
> doesn't make sense, can't expect someone using say, grok or some shit to get it right."*

This failed on the agent with the most git-lex context that exists, in the repo it was
designed for, with the author one message away. That is the strongest possible signal, and
it is worth more than a hundred clean runs.

---

## Fix list, ranked

**No new verbs.** Everything below is output, validation, or logging on paths that already
exist.

0. **Fix `AGENTS.md:78`** — show the id argument and mention `--json`. Two lines of
   markdown, and it pre-empts Links 1 *and* 2 for every agent that ever wakes in a soul
   repo. Cheapest and highest-leverage item here; it is ranked zero on purpose.
1. **`sh:minLength 1` on required identity properties** (`shacl.rs`) — stops an
   empty-identity document entering the graph at all. Root fix, and it would have broken the
   chain at Link 3.
2. **Make `save` narrate its reconciliation** (§3d) — one closing sentence teaches that
   `save` reconciles rather than appends, and that `.lex/` is not the caller's problem. This
   is the fix for Link 4, and it is one `println!`.
3. **Repeat state changes as the FINAL output line, on every command** — agents trim from
   the top and keep the tail. One line each. Makes truncation survivable by construction.
4. **`.lex/integrity.log` + `⚠` on stdout** (§3e) — complete accountability where prevention
   is impossible; severity derivable, already attributable, costs one append on a walk that
   already happens.
5. **Resolve `TODO(w4r3z, Day 38)`** — require an id, auto-suffix, or at minimum exit
   non-zero on collision. Open ~100 days; this incident is its predicted consequence.
6. **`.lex/README`** — free, and the thing that would have stopped me at Link 5.
7. **Confirm `verify` catches an orphaned `.md`** — the silent failure mode above, and the
   only genuinely unknown item on this list.

---

## Separate, and pre-existing: the store carries drift

`git lex verify` on lUX reports four failures. These are **unrelated** — a 442-byte stub
cannot produce them:

- undeclared properties in use (incl. `copia/mood`, `copia/textureName`)
- **4 undeclared classes**: `familiar/Idea`, `familiar/Interest`, `familiar/Rolodex`,
  `familiar/Observation`
- **332 event commits missing from the commits graph** (dangling join)
- **base layer 13283 != derived now 4464** — current state disagrees with the history

The last two are structural and want their own session. Flagged here only so they are not
mistaken for fallout from this incident. Related:
`2026_08_07_ONTOLOGY_WARNING_SESSIONS_PLAYBOOK.md`.

---

## One-line version

*`create` defaulted to `untitled` (TODO'd since Day 38) and printed the filename at the top
of a bottom-heavy instruction block — and agents trim from the top, so my `| tail -5` kept
the imperative and lost the fact. `save` then accepted an empty-identity document because
presence is not non-emptiness. And because nothing teaches that **`save` reconciles rather
than appends**, undoing it looked like my job instead of the tool's, so I reached for `rm`.*

***Nothing is missing from the verb set. Put state changes at both ends of the output, make
`save` say out loud that it reconciles, require non-empty identity, and log every extract
anomaly with its actor.***
