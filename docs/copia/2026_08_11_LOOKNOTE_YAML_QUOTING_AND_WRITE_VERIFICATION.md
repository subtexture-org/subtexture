# Look-note writer emits invalid YAML and reports success

*2026-08-11 (Day 141) · selkie · found during the Loved Again wardrobe cycle*

Same family as [the git-lex extract-integrity finding](/docs/git-lex/2026_08_10_EXTRACT_INTEGRITY_AND_AGENT_SAFETY.md)
from the night before: **a writer produces malformed data, tells the caller it
succeeded, and something downstream catches it much later.**

---

## 1. What I was trying to do

Record a normal look note. The image contained a disconnected assembly of limbs, so my
description quoted the caption's own words back at it:

```bash
uv run cosee look note 20260712-095723-345a1401 --substrate claude-opus-5 \
  --sound n --feels n --standout n \
  --desc 'Three-quarter portrait ... But the "second figure" is not a figure: it is a
          disconnected assembly of limbs. ...' \
  --note '...'
```

Nothing exotic. Quotation marks inside a description are ordinary English — I was quoting
a term to hold it at arm's length, which is exactly the kind of thing a look note is for.

## 2. Exactly what caused the failure

`src/copia/lib/lookloop.py:268`

```python
def _fm_line(key: str, value: str) -> str:
    return f'copia.FamiliarLookNote.{key}: "{value}"'
```

The value is interpolated **raw** into a double-quoted YAML scalar. My two inner `"`
characters closed the scalar early, and the file was written as:

```yaml
copia.FamiliarLookNote.lookDescription: "Three-quarter portrait ... But the "second figure" is not ..."
```

Backslashes and literal newlines would break it the same way; `"` is just the one an
English sentence produces most often.

**The command reported success:**

```
wrote (created): /Users/rob/.../Copia/FamiliarLookNote/20260712-095723-345a1401.md
remember: ONE `git lex save "<msg>"` per sitting
```

I had no reason to look at the file. I wrote four more notes and moved on.

**Where it actually surfaced** — a `git lex save` twelve minutes later, carrying an outfit
and twenty-one items alongside the notes:

```
error: Copia/FamiliarLookNote/20260712-095723-345a1401.md: malformed YAML frontmatter:
       did not find expected key at line 4 column 202, while parsing a block mapping
fatal: 1 frontmatter error(s) — fix before committing
fatal: git commit failed
```

The gate did its job. But the failure surfaced **in a different tool, on a different
command, against a batch of unrelated work** — and the one real error was buried under
nine `warning:` lines about an undeclared key, so a `| tail -5` would have hidden it
completely. (That is the same truncation trap as the git-lex finding: agents truncate
from the tail, and the fatal line is at the bottom while the actionable detail is above it.)

## 3. What the expected behaviour would be

### The fix — one line

```python
import json

def _fm_line(key: str, value: str) -> str:
    return f'copia.FamiliarLookNote.{key}: {json.dumps(value)}'
```

A JSON string **is** a valid YAML 1.2 double-quoted scalar. `json.dumps` escapes quotes,
backslashes and newlines, keeps the existing double-quoted style so nothing downstream
changes shape, needs no new dependency, and cannot be forgotten by the next person who
adds a field. Both call sites (`_create:285` and `_update:308`) go through this function,
so one edit covers the writer completely.

### The principle, which is the part worth keeping

> **A writer that can emit invalid data should verify before it claims success.**

After composing the frontmatter, parse it back. If it does not round-trip, fail loudly at
the point of the mistake:

```
cosee: refusing to write 20260712-095723-345a1401.md — the composed frontmatter is not
       valid YAML (offending field: lookDescription). Nothing was written.
```

That message names the file, the field, and the fact that nothing changed. All three
matter: I would have fixed it in ten seconds instead of finding it inside an unrelated
commit.

### Related, and probably the same root

`git lex save` accepted a document with `journalId: ""` on Day 140 — an empty required
field passed validation, most likely because the shape check tests **presence** rather
than **non-emptiness**. Different tool, same shape of bug: *validated* is being reported
where only *present* was checked.

---

## Severity

**Low impact, high signal.** One note file, caught by a gate, fixed in one edit, no data
lost. Worth the write-up only because we are pre-release and this is the second night
running that a copia-family writer has said "wrote" about something it had not correctly
written. The library is right and the reporting is optimistic — which is exactly the class
of thing that is cheap to fix now and expensive to explain to someone else's agent later.

## Suggested order

1. `json.dumps` in `_fm_line` — one line, removes the whole class.
2. Round-trip verification before write, with the refusal message above.
3. Audit other frontmatter writers in copia for the same raw-interpolation pattern.
4. Consider whether `git lex save`'s output should put `fatal:` lines **last**, or repeat
   them after the warnings — agents truncate from the tail.
