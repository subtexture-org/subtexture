# Identifier Notation for Graph Objects — working doc

**Date:** 2026-08-10
**Status:** NOT RULED. Working notes toward Rob's decision. Nothing here is built.
**Participants:** Rob, tr1p-l3x, w4r3z

---

## 1. What this is about

git-lex supports two kinds of linking, and they are different things:

**File linking** — a markdown link in body text, pointing at a file.
`[the entry](/Soul/Journal/this-is-the-entry.md)`
The path from the repo root IS the file's identifier. Markdown links were
standardised on (2026-08-06) because "markdown link" means the same thing in
every application, whereas "wikilink" does not.

**Graph linking** — one ontology object pointing at another ontology object.
Independent of where any file sits. This is the notation being decided here.

**Why they must be separate.** Move a file and you get a NEW File object but
the SAME graph object:

```
Soul/Journal/this-is-the-entry.md  ->  Soul/Journal/subfolder/this-is-the-entry.md

graph object   soul/Journal/this-is-the-entry            UNCHANGED
File object    git-lex/File/Soul/Journal/this-is-the-entry.md
               becomes
               git-lex/File/Soul/Journal/subfolder/this-is-the-entry.md
```

This two-plane model is already declared and already working — see §5.

---

## 2. The notation arrived at

```
<soul/Journal/day-7>
```

Read as `namespace / Class / id`. Angle brackets are punctuation meaning
"this is an address". One declaration, once per file or query, supplies the
front:

```
BASE <https://repolex.ai/>
```

Resolving to `https://repolex.ai/soul/Journal/day-7` — which is what git-lex
stores today, unchanged.

This is the standard **relative address** mechanism (RFC 3986 reference
resolution), the same rule a browser uses for `/images/logo.png`. It is not a
git-lex invention, needs no escaping, and works in any RDF tool.

**Verified** on the live W4R3Z graph, 2026-08-10:

| written | resolved | result |
|---|---|---|
| `BASE <https://repolex.ai/>` + `<soul/Journal/day-7>` | `…/soul/Journal/day-7` | 6 facts ✓ |
| `BASE <https://repolex.ai/soul/>` + `<Journal/day-7>` | `…/soul/Journal/day-7` | 6 facts ✓ |
| `BASE <https://repolex.ai/>` + `<git-lex/File/Soul/Journal/day-7--the-history-graph-spike.md>` | full File IRI | 3 facts ✓ |

The File form works identically, differing only in the first segment. In
practice files will be referenced as markdown links in body text and by plain
path in SPARQL, so a frontmatter pointer to a File should be rare — but the
notation covers it if needed.

---

## 3. Why the alternatives were rejected

Two RDF shorthand mechanisms exist and they behave differently. This is the
crux and it is easy to conflate.

**Prefixed names** (`soul:Journal/day-7`) — expansion is pure string
concatenation of the namespace and whatever follows the colon. No
transformation step exists in the spec. The character set is restricted.

**Relative addresses** (`<soul/Journal/day-7>` + BASE) — proper URL
resolution. Slashes are the entire point of the mechanism.

| candidate | verdict | why |
|---|---|---|
| `soul:Journal/day-7` | rejected | bare `/` is illegal in a prefixed name (parse error) |
| `soul:Journal\/day-7` | works, ugly | escape produces the correct address; backslash in every query forever |
| `soul:Journal:day-7` | **rejected** | parses cleanly, then resolves to `…/soul/Journal:day-7` — a DIFFERENT address, silently. Returns nothing, no error |
| `soul:Journal.day-7` | rejected | legal, but `.` already means something in frontmatter keys; an id may not END in `.` |
| `soulJournal:day-7` | works | needs one declared prefix per class; registry grows with the ontology |
| `soul:Journal%2Fday-7` | **rejected** | parses, resolves elsewhere — same silent-miss shape as the colon form |
| `<soul/Journal/day-7>` + BASE | **chosen** | standard, no escape, correct address, reads as namespace/Class/id |

**The colon form cannot be rescued by BASE.** A colon appearing before the
first slash means "this is already a complete address, do not resolve it" —
that is how a parser distinguishes `mailto:rob@…` from a relative path. So
`<soul:Journal:day-7>` is read as an absolute address with scheme `soul:` and
BASE is ignored entirely. Verified: 0 results in every configuration.

**Selection principle worth keeping:** the test for a candidate is not "does
it parse" but "does it resolve to the thing you meant". Two candidates passed
the first test and failed the second, silently. That is the worst failure
shape available and it is the reason both were dropped.

---

## 4. Open questions — NOT decided

**(a) It looks like a file path.** `<soul/Journal/day-7>` resembles
`Soul/Journal/day-7.md`, which is the default location for that very object.
Rob's stated reservation. No resolution proposed yet.

**(b) A universal `id` property.** Current convention writes identifiers as
`classId = identifier` (`journalId: day-7`). This notation carries namespace,
class and id in one string, which is strictly more information. Rob's idea: a
single property named `id` holding this notation — a universal identifier for
the whole corpus. **Rob is still thinking about this.** Transition path from
the existing per-class `classId` convention is unsolved.

**(c) Where the notation is legal.** Frontmatter only, or body text too? Body
text already has markdown links for files; a graph link in body text would
need its own affordance.

---

## 5. Instance base — current state, for the record

Rob raised "save instance data without `/ontology/` for the git-lex base
types" as a code-correction item. Verified 2026-08-10, base-type instances
ALREADY omit `/ontology/`:

```
class      https://repolex.ai/ontology/git-lex/File
instance   https://repolex.ai/git-lex/File/Soul/Journal/day-7--…md
instance   https://repolex.ai/git-lex/NamedGraph/commits
instance   https://repolex.ai/git-lex/git2/Commit/<sha>
```

`git-lex:File` (git-lex.ttl:49) and `git-lex:fileId` (git-lex.ttl:53) are both
declared, in the git-lex ontology `https://repolex.ai/ontology/git-lex/`,
shipped in the BASE kit — so they exist in every repo regardless of domain
kit. `fileId` is live: 274 facts on the W4R3Z seat, e.g.

```
soul/Journal/day-7
  --git-lex:fileId-->  git-lex/File/Soul/Journal/day-7--the-history-graph-spike.md
```

Note the Thing id (`day-7`) differs from the filename
(`day-7--the-history-graph-spike.md`) — the two planes are already fully
independent in live data.

**So this item may already be satisfied.** If Rob is seeing the `/ontology/`
leak somewhere specific, that location needs naming — w4r3z has not found it.

**What IS wrong, and is a separate defect:** link facts are emitted onto
`fm:md.externalLink` / `fm:md.unresolvedLink` (undeclared, in the open user
namespace) while the DECLARED `md:externalLink` and `md:unresolvedLink` sit
with zero instances. 30 facts affected on the W4R3Z seat. Board #97.

---

## 6. Related board items

- **#93** instance-IRI namespace — CONTESTED, blocked on Rob
- **#94** namespace fallback mints non-unique addresses (identity collision)
- **#96** instance base derived from the kit's GitHub repo name, not a declared term
- **#97** the `fm:md.externalLink` emitter defect (§5)
- **#52** release-docs pass — carries the silence law and the stale-record law

---

*Nothing in this document is built. §2 is where the conversation arrived, not
a ruling. Stored-data naming is Rob's call alone.*
