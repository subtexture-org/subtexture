# Ontology Change Lifecycle — spec

**Status:** UNAPPROVED PROPOSAL — Rob to mark up; ontology-authoring half routes
through tr1p (kit lane). Authored by w4r3z, 2026-08-06, from the fleet warning
audit (3,140 warnings across 14 repos) and Selkie's canary walkthrough.

**The release constraint that shapes everything here:** when git-lex ships,
there is no tr1p to explain ontology decisions and no w4r3z to walk users
through warnings. Every rule below must work read-cold by a stranger, and
every decision an ontology author makes must be readable by a machine, because
prose comments in a TTL are invisible to the tool that reports the mismatch.

---

## 1. The problem, from tonight's receipts

Ontology changes are a thing that just happens. Documents written under
version N sit in repos while the ontology moves to N+1. Tonight's fleet
census: 3,140 warnings, 56% in the oldest, most prolific repo. The killer
wasn't the volume — it's that each warning forced the reader to *re-derive a
decision someone already made*:

- `soul.Journal.journalWrittenFrom` warned as "not declared." The truth was on
  line 57 of the TTL, in a **prose comment**: "REMOVED — all *WrittenFrom
  provenance properties." Selkie found it by grep and interpretation. If the
  comment hadn't existed, she could not have distinguished "removed on
  purpose" (delete the line) from "never existed" (report the gap).
- `copia.Texture.kind` warned as "not declared." The truth: renamed to
  `textureKind`. Recoverable only by reading the ontology's git history.

One decision, made once by the ontology owner, re-paid as research by every
reader who ever hits the warning. That is the cost this spec eliminates.

## 2. The four histories a missing key can have

Every "key not declared" warning is one of exactly four stories:

| # | History | Correct fix | Who fixes |
|---|---------|-------------|-----------|
| 1 | **Renamed** — successor key exists, same meaning | edit line to new key | tool, when value type unchanged; agent, when the value's meaning changed |
| 2 | **Removed on purpose** — owner retired it | delete the line (or keep as plain data, informed) | agent, one keystroke, zero research |
| 3 | **Never existed** — author wrote ahead of the ontology | report the gap to the owner if it matters; delete if not | agent judgment |
| 4 | **Kit retired** — whole namespace gone (`familiar.*`) | re-class the doc to a current class | agent judgment |

Today the warning cannot tell these apart because the ontology deletes terms
outright — histories 1, 2, and 4 all collapse into "not declared," identical
to 3. The fix is to stop deleting.

## 3. Piece one — the authoring law: deprecate, never delete

**Standard machinery, not an invention.** OWL/RDF vocabularies have solved
vocabulary evolution for twenty years: a retired term stays *declared*,
annotated:

```turtle
soul:journalWrittenFrom a owl:DatatypeProperty ;
    owl:deprecated true ;
    rdfs:comment "Retired 2026-08: all *WrittenFrom provenance cut (Rob-ruled). Delete the line; provenance now derives from git authorship." .

copia:kind a owl:DatatypeProperty ;
    owl:deprecated true ;
    dcterms:isReplacedBy copia:textureKind ;
    rdfs:comment "Renamed 2026-08 in the id-naming wave. Same value, new key." .
```

Rules for kit authors (the "ontology maintenance" doc content, §7):

1. **Never remove a property or class from a published ontology.** Mark it
   `owl:deprecated true`.
2. **A rename is a deprecation plus a pointer**: `dcterms:isReplacedBy` names
   the successor. If the successor expects a *different kind of value* (name →
   reference id), say so in the comment — that flags it agent-judgment.
3. **Every deprecation carries a one-line `rdfs:comment`**: when, why, what to
   do. This is the text the warning will print verbatim — write it for a
   stranger.
4. **A retired kit ships one final version** with every term deprecated and a
   kit-level pointer to the successor kit (or none). The namespace never 404s.

**The absence rule (the elegant consequence):** once retirement always leaves
a deprecation record, "not declared and never was" *unambiguously* means
history 3 — a genuine gap. Absence acquires meaning. No tombstone lookup can
fail into ambiguity; the fallback IS the answer.

Enforcement without humans: kit publish lint — diff the outgoing ontology
against the prior published version; any disappeared term that lacks a
deprecation in the new file **fails the publish**. The discipline is enforced
by the pipeline, not by tr1p being present.

## 4. Piece two — git-lex reads the decision into the warning

The extractor already loads the installed TTLs. With deprecations present:

- Key resolves to a deprecated term **with** `isReplacedBy` →
  `warning: <file>: the key 'copia.Texture.kind' was renamed to 'textureKind'
  (<owner's comment>). Fix: edit this line to use 'copia.Texture.textureKind'.`
  If the comment flags a value-type change, the warning says "…and the value
  must become a <X> — your judgment."
- Deprecated **without** replacement →
  `warning: <file>: the key '…journalWrittenFrom' was retired by the ontology
  owner (<comment>). Fix: delete the line (or keep it as plain data by
  removing the 'soul.' prefix — it will no longer be governed).`
- Not declared, never declared →
  today's three-option warning (shipped 066624a), now with teeth: "this key
  has never existed in the ontology — if the information matters, report it to
  the ontology owner; if not, delete the line."

**kit-update prints the change report.** kit-update is the one moment both
ontology versions are in hand (old installed file, new incoming file). Diff
them and print, in plain words, before swapping:

```
copia 0.26.1 → 0.27.0:
  renamed:  kind → textureKind (value unchanged — auto-fixable)
  retired:  sourceImages, acts, method (Dream field cull — delete or keep as plain)
  added:    textureId (id key — fill from filename)
Your documents using old keys: 214 lines in 96 files (run `git lex save --dry-run` for the list).
```

The agent learns about the change at the moment it lands, not one warning at a
time weeks later. No side-channel (announcements, docs, a person) that can go
stale or be missed — the artifact that changes carries its own narrative.

## 5. Piece three — the mechanical-fix command

**The line between tool-work and agent-work is a single test:**

> Can the new line be derived from the old line plus the spec alone?

Yes → tool. No → agent, forever. Concretely:

**Tool applies (one command, name is Rob's to pick):**
- declared renames where the value type is unchanged (`kind` → `textureKind`)
- key-prefix casing (`soul.skill.` → `soul.Skill.`)
- missing `<class>Id` filled from the filename stem
- (nothing else — the list is closed, additions need a ruling)

**Command never touches, lists as judgment work instead:**
- renames where the value's meaning changes (name → reference id)
- retired keys (delete vs keep-as-plain is the author's call on their own doc)
- never-declared keys (report vs delete)
- re-classing docs of retired kits

Output contract: what it changed (file:line, old → new) and what it left with
the reason, so the run is auditable and the judgment list is the agent's
worklist. Dry-run mode by default; `--write` (or Rob's preferred shape) to
apply.

## 6. Ownership and sequencing

| Piece | Lane | Gate |
|---|---|---|
| Deprecate-never-delete authoring law + publish lint | tr1p / kit authors | Rob rules it law; tr1p writes the doc (§7) |
| Deprecation-aware warnings + kit-update change report | w4r3z (git-lex code) | after fleet migration completes |
| Mechanical-fix command | w4r3z (git-lex code) | after fleet migration; name from Rob |

Sequencing per Rob (2026-08-06): finish fleet migrations first; then w4r3z +
tr1p work out the scheme against this spec; user docs land with it.

## 7. Where this lands in user docs

Rob's proposed structure (git-lex user docs — written for readers who have
never met the squad):

```
Kit Authoring                    ← overview: what a kit is, the four layers
├─ Ontology authoring            ← tr1p's doc: classes, properties, ids,
│                                   SHACL, and THE CHANGE RULES (§3 here —
│                                   deprecate-never-delete is the core of it)
├─ Hook authoring                ← exists in spirit (THE_SQUAD_WAY_OF_HOOKS);
│                                   needs the user-docs rewrite
├─ Scaffolding                   ← templates, __Class.md files, create flow
└─ (Other: publishing & versioning — the lint from §3 lives here)
```

If the docs system can't nest, the same tree flattens with prefixes
(`Kit Authoring: Ontology`, `Kit Authoring: Hooks`, …) — the hierarchy is
editorial, not technical. Verify nesting support when the docs pass starts;
do not block on it.

**The doc-writing test for every page:** a stranger with a Haiku-grade
assistant, no tr1p, no w4r3z, hits an ontology-change warning — can they get
from the warning to the right fix using only what the tool printed and these
docs? Tonight's answer was no. This spec's answer is: the warning alone should
usually suffice, and the docs explain why.
