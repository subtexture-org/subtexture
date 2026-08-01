# The .spo Sidecar Format

**Status: DRAFT — for Rob review. Nothing here is frozen until ruled. Once
ruled, this page promotes to git-lex `docs/` (the public site) and the rules
freeze at v1.**

**Author:** W4R3Z, 2026-07-30. Companion to the Thing & File Identity Model
(`2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md`).

---

## 0. Why this page exists

This is the point where text files become meaning. A sidecar line is the
single seam between "markdown someone wrote" and "a fact in the graph" —
and for three months a malformed seam (one value wrapped across two
physical lines) silently poisoned five blobs across two repos, because the
format was defined only by what the code happened to do. This page defines
it on purpose, above the code. The code conforms to this page, not the
other way around.

## 1. What a sidecar is

- One file per extracted source document:
  `.lex/extract/<source-path>.fm.spo`
- Written by extraction during `git lex save` (pre-commit hook), committed
  alongside the source. It is DERIVED data, but deliberately committed:
  the one-graph walk reads sidecars at every commit in history, which is
  how facts get their temporal dimension.

## 2. The line grammar

```
file  = line*
line  = subject " | " operator " | " object LF
```

- Fields split on `" | "` (space-pipe-space), **splitn(3)**: the first two
  separators bind; everything after the second is the object, verbatim.
  Consequence: the OBJECT may legally contain `" | "`; the subject and
  operator may not.
- **Exactly one triple per physical line.** A raw newline inside any field
  is unrepresentable — by design. (The 3-month bug was exactly a newline
  captured into a value; the format now makes that a parse error, not a
  silent split.)
- A line with the wrong field count is a **hard error** at walk, naming
  the commit, file, line, and repair path. The planned write-gate (§6)
  makes it a hard error at save, before it can ever be committed.

## 3. The three line shapes (as-built, honest)

Surveyed 2026-07-31 across the full extract tree AND the emitter code —
every live line is one of exactly three shapes:

**Thing-plane** (from frontmatter keys):
```
<kit>.<Class>.<property> | hasValue | <value>
soul.Journal.soulDay | hasValue | 50
```

**File-plane, wikilinks** (from body `[[...]]`):
```
<repo-relative-source-path> | linksTo | <target-path>
Copia/Texture/self.md | linksTo | Soul/Journal/day-15.md
```

**File-plane, markdown links** (from body `[text](url)` / autolinks):
```
md.<linkKind> | hasValue | <url-or-path>
md.externalLink | hasValue | https://github.com/repolex-ai/git-lex
```
where `<linkKind>` ∈ {externalLink, internalLink, unresolvedLink}. Like
frontmatter keys, the source file is implicit (the sidecar's own path).

**Out-of-spec emitter found in the audit (PENDING ROB):** a `.jsonl`
session extractor (claude-code kit only — dormant since April, zero
repos use it, zero sidecars exist from it anywhere) emits `session-*`
subjects with 13 ad-hoc operators (`isA`, `sessionId`, `startTime`,
`toolUsage`…), none declared in any ontology. It violates both the
closed vocabulary (§4) and the ontology-is-source-of-truth law.
Recommendation: DELETE it — transcripts moved off GitHub deliberately,
and ravel/Weave owns that domain now. (Rob's call; flagged, not done.)

Note the asymmetry: the Thing-plane and md.* subjects name a key (the
source file is implicit — it's the sidecar's own path); the wikilink
subject names the source file explicitly. **Blessed as-is at v1 (Rob
agreed 2026-07-31):** zero-cost today — the emitter derives correct IRIs
from any shape plus the sidecar path; unifying would be a format change
and a full-history concern, exactly what v1 freezes exist to avoid.

Under the identity model, the Phase-3 emitter re-anchor changes the IRIs
DERIVED from these lines, not the lines themselves. Sidecar format and
graph model version independently.

## 4. The operator vocabulary — CLOSED

```
hasValue   frontmatter key → literal value
linksTo    source file → wikilink target path
```

That is the entire set. The survey found zero strays. Any other operator
is an error (write-gate + walk). Adding an operator is a spec revision,
not a code change someone makes on a Tuesday.

## 5. The object field — PROPOSAL, needs Rob's ruling

The question (Rob, 2026-07-30): constrain the object with a *standard*
rather than writing our own parser. Two candidate standards:

**Option A — Unicode character-class constraint (recommended for v1):**
- Encoding: UTF-8 (already structurally guaranteed).
- **No control characters** — Unicode general category Cc (this bans raw
  newlines, carriage returns, tabs, NUL, ANSI escape bytes — every
  non-printing troublemaker). Checked with the standard Unicode property
  (`char::is_control` — the Unicode Character Database's own definition,
  not homegrown code).
- Format characters (category Cf) stay LEGAL — banning them would break
  emoji ZWJ sequences (`👨‍👩‍👧`) in ANY value, and ordinary text in some
  scripts (Arabic/Persian shaping marks are Cf). (Rob 2026-07-31: the
  emojimood field itself is not the deciding factor here — it may retire
  when ravel lands and emojikeys ride conversations instead. The Cf call
  stands on general grounds, not on that one field.)
- Whitespace normalization at extraction: multiline YAML values collapse
  to one line, single spaces (`one_line()`, shipped 2026-07-29).
- Empty object = "field present, no value" — legal, produces no fact,
  counted at walk.

**Option B — N-Triples literal encoding (W3C):** backslash-escape the
value (`\n`, `\"`, `\\`) exactly as N-Triples does. Pro: the W3C standard
for one-triple-per-line text; newlines become representable and
round-trippable; any RDF tool can parse it. Con: sidecars stop being
directly human-readable (`Day 20.\nSausage Party` in a diff), and we don't
currently NEED newline preservation — present semantics deliberately
collapse them.

**Recommendation:** Option A at v1 — it keeps sidecars human-readable,
matches the format as it exists on disk today (zero migration), and the
enforcement is one standard-library check in the write-gate. Option B is
the documented escape hatch if a future version ever needs lossless
multiline values (that would be a spec revision + migrator, per §8).

**Canonical path form — REOPENED (2026-08-01), needs a real ruling.**
The 08-01 "bare, no leading slash" call was made on W4R3Z's incomplete
evidence (the Obsidian comparison) and collides with the **already-ruled
2026-07-28 path law**, which the resolver implements today:

> a link target is a path — **relative to the source file's folder**, or
> **repo-rooted with a leading `/`** — resolved by pure path arithmetic.

That is markdown-link semantics, where the slash is MEANINGFUL. Obsidian's
convention is different: bare = vault-ROOT-relative, relative links not
expressible. The two models cannot merge by stripping slashes — W4R3Z
tried exactly that (2026-08-01, reverted same day): every root-anchored
`[[/Soul/Note/x]]` silently re-bound to source-folder-relative.

The actual choice (Rob's):
- **(a) Keep the July-28 law** (markdown semantics). Slash stays legal
  and semantic in prose AND sidecars; the gate accepts both forms; this
  spec documents the two forms. Zero migration. Current state.
- **(b) Switch to Obsidian semantics** (bare = repo-root-relative,
  slash outlawed). Simpler mental model, matches the wikilink tradition —
  but it is a PATH-LAW change: every currently-source-relative bare link
  in every repo re-binds, so it ships with an audit + prose migration
  (per the freeze law), not as an extraction tweak.

Until ruled: the emitter passes targets through verbatim and the gate
accepts both forms.

## 6. Enforcement map (who checks what, where)

| Layer | Checks | Failure mode |
|-------|--------|--------------|
| Extraction | one-line normalization; wikilink regex cannot cross newlines | can't produce a bad line |
| **Write-gate at save** (Phase 3, to build) | re-parse every just-written sidecar with the walker's own parser; closed operator vocab; object charset (§5); field count | hard reject, file + line named |
| Walk (`git lex sync`) | field count; operator vocab | hard error naming commit/file/line + repair instructions |
| Walk | empty object | counted skip ("empty-value, no fact") |

The write-gate is the keystone: the walker's parser IS the gate's parser
(same code path), so nothing can be written that history can't later read.

## 7. Ontology vs. spec — where this definition lives

The git-lex ontology already declares **`SpoEvent`** — the graph-side
entity (one assert/retract of one triple, annotated with its commit).
That is the right ontology citizen, and it stays.

The LINE format on this page is a **wire format**, and wire formats live
in specs, not ontologies — the same convention as RDF itself: no ontology
defines the N-Triples grammar; the grammar lives in a W3C spec and the
ontology describes the resulting data. Declaring a `SpoLine`-style class
would put bytes-on-disk rules in a vocabulary meant for meaning, and
nothing could enforce it from there anyway — enforcement is the
write-gate's job (§6). The two layers reference each other: git-lex.ttl
gets a comment pointing at this spec; this spec names `SpoEvent` as what
a line BECOMES in the graph.

## 8. The freeze law

Format rules on this page freeze at v1. After release:
- **Vocabulary** (kit ontologies) evolves freely — history keeps retired
  vocab as retracted facts; no migration.
- **Format** changes ship with an automated migrator, or they don't ship.

---
*Draft for review — W4R3Z 🐺⚒️*
