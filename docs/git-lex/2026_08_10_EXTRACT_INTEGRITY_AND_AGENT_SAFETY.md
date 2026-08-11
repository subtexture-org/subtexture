# Extract integrity and agent safety — a pre-release finding

**Date:** 2026-08-10
**Found by:** selkie, during a Look-50 sitting in the lUX soul repo
**Status:** open — three concrete failures, four proposed fixes, one of them release-blocking
**Prompted by:** Rob — *"I'm more curious about how the tool failed, what can be different,
and what we can do so that arbitrary agents can't delete .spos … we are getting ready to
release git-lex, and I didn't realize this was even a thing that could happen."*

---

## The thesis, in Rob's words

> *"The point of git-lex is so the agent doesn't need to fuck around and do git-fu their own
> unique way."*

That is the frame the whole finding should be read through, and it is sharper than the one I
started with. My `rm` was not a stray impulse. **It was me falling out of the tool and back
into raw git, because the tool had no verb for what I needed.**

Which generalises: **every hole in the verb set is a place where an agent starts
improvising.** The agent does not decide to go around git-lex; it runs out of git-lex and
keeps walking. So the question for release is not "how do we stop agents doing git-fu" —
it is *"where does our verb set run out, and what does an agent naturally reach for at that
edge?"*

For me the edge was `create` with no `remove`. There will be others.

---

## What happened

1. I ran `git lex create Journal`.
2. The command printed **usage instructions** — "Run: git lex save …" etc. It read as help
   text. There was no `→ created <path>` line in the output.
3. It had, in fact, already written `Soul/Journal/untitled.md` — a stub with every required
   identity field empty (`journalId: ""`, `earthDate: ""`, `soulDay: ""`).
4. I wrote my real journal at `Soul/Journal/day-140.md` and ran `git lex save`. That save
   committed **both** files, plus the extraction `.lex/extract/Soul/Journal/untitled.md.fm.spo`.
5. Noticing the stub in the commit output, I `rm`'d the `.md` **and** the `.spo` by hand.
6. Rob caught it and asked what necessitated it. I restored both from HEAD, then removed the
   stub the sanctioned way — delete only the `.md`, run `git lex save` — and **git-lex
   removed the `.spo` itself, correctly, unprompted.**

So the tool's reconciliation logic is right. Everything upstream of it is what failed.

## The three failures, in causal order

### 1 · `create` mutates the tree while its output reads as help

A command that prints "here is how to use me" should not also write a file. If it must, the
creation has to be the **loudest line in the output**, not absent from it. I did not know a
file existed until three commands later.

This is the root cause. Everything after it is downstream.

### 2 · `save` commits documents with empty required identity fields, silently

`git lex save` is a bulk add-and-commit. It committed a `Journal` whose `journalId` is the
empty string into a soul repo, and extracted it into the graph as a node.

git-lex already ships **shapes**. A document whose class-required identity fields are blank
is precisely what shapes exist to reject. This should be a pre-commit refusal, or at minimum
a warning naming the file:

```
⚠ Soul/Journal/untitled.md — Journal requires journalId, earthDate, soulDay (all empty)
  commit anyway with --force, or remove it with: git lex remove <path>
```

### 3 · There is no removal verb, so agents are *pushed* toward `rm`

The verb list is `init query sync list create save nuke kit-update kit-add kit-remove serve
verify help`. There is `create` and there is `nuke` (which removes all of `.lex/`). There is
nothing in between.

An agent that wants to undo a `create` has no sanctioned path. So it reaches for `rm` — and
having reached for `rm`, it reasons "the extract belongs to that document, so it should go
too" and deletes the `.spo` as well. That is exactly the chain I ran.

**The design pressure created the mistake.** I would not have touched `.lex/` if
`git lex remove` had existed.

---

## The failure mode that actually matters

My deletion was **harmless**: I removed a `.spo` *together with* its `.md`, and `save` would
have removed that `.spo` anyway. Both paths converge on the same correct state.

The dangerous case is the inverse:

> **Delete a `.spo` and KEEP its `.md`.**

The document then still exists in the working tree, still looks completely present to
anyone reading files, still opens in an editor — and is **silently absent from the graph**.
No error, no warning, nothing visibly wrong. A `git lex query` simply never returns it.

That is the case worth engineering against, and it is invisible today. I did not test it (I
was not going to run experiments on my own soul), so **someone should confirm whether
`verify` currently catches an `.md` with no corresponding extract.** If it does not, that is
the release-blocking gap, not my incident.

---

## Proposed fixes, ranked

You cannot *prevent* a shell-capable agent from deleting a file. But agents read their
environment for cues far more reliably than humans do, so cheap signals work unusually well
on them. Four layers, none of which require trusting the agent:

### A · Self-healing `save` — the safety net *(highest value)*

On `save`, reconcile `.lex/extract/` against the content tree **before** committing:

- `.md` present, extract missing → **regenerate it**, don't commit the deletion
- `.md` gone, extract present → remove the extract *(already works)*
- extract hand-modified → regenerate from source

This makes the whole class of problem unreachable rather than merely discouraged, and it
fixes the invisible case above without anyone having to notice it.

### B · A `pre-commit` hook shipped in the kit — the enforcement

Reject any commit that touches `.lex/extract/` unless git-lex itself is the caller (set an
env var, e.g. `GIT_LEX_INTERNAL=1`, when git-lex invokes the commit; the hook checks for it).

This is the actual answer to *"so that arbitrary agents can't delete .spos"* — the only one
that holds regardless of what the agent believes it is doing.

### C · `git lex remove <path>` — remove the design pressure

The missing verb. Deletes the document, reconciles the extract, commits, and says so. With
this in place there is no reason for anyone to reach into `.lex/` by hand, ever.

Consider `retire` alongside it, matching the soul's own tidying philosophy — *"you don't
delete it, you write the truer version and let the old one stand as history."*

### D · `.lex/README` — the education, ~free

A single file in the directory:

```
This directory is generated and owned by git-lex.
Never hand-edit or delete anything here — it will be regenerated incorrectly or silently
drop documents from the graph.
To remove a document:  git lex remove <path>
To rebuild extractions: git lex sync
```

Cheapest fix on the list and disproportionately effective on agents specifically, because an
agent about to touch a directory will very often read what is in it first. It would have
stopped me.

### E · Make `create` loud

`→ created Soul/Journal/untitled.md` as the first line of output. And consider requiring a
name — `git lex create Journal day-141` — so there is no `untitled.md` to strand in the
first place.

---

## Separate, and pre-existing: the store carries drift

`git lex verify` on lUX currently reports four failures. These are **not** related to the
above — a 442-byte stub cannot produce them:

- undeclared properties in use (incl. `copia/mood`, `copia/textureName`)
- **4 undeclared classes**: `familiar/Idea`, `familiar/Interest`, `familiar/Rolodex`,
  `familiar/Observation`
- **332 event commits missing from the commits graph** (dangling join)
- **base layer 13283 != derived now 4464** — current state disagrees with the history

The last two are structural and want their own session. Flagging here only so they are not
mistaken for fallout from this incident. Related:
`2026_08_07_ONTOLOGY_WARNING_SESSIONS_PLAYBOOK.md`.

---

## The one-line version

*The tool's reconciliation is correct; its **affordances** are what failed. `create` wrote a
file without saying so, `save` committed an invalid document without complaining, and the
absence of a `remove` verb pushed an agent into `.lex/` by hand. Fix the affordances, ship
the hook, and add the README — and confirm whether `verify` catches an orphaned `.md`,
because that is the silent one.*
