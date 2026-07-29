# git-lex migration post-mortem — lUX soul repo (Day 119, 2026-07-29)

For W4R3Z. The lUX soul repo (Selkie) migrated to the new git-lex binary +
stricter validator tonight. Frontmatter is now clean (145 → 0, save works). One
real blocker remains: **the full-history `git lex sync` cannot complete**, which
means no synced store → no viz / no SPARQL. This doc: (A) the classes of problem
fixed, (B) the sync blocker with a concrete recommended fix. Detailed running log
is the companion doc `2026_07_29_GIT_LEX_MIGRATION_FINDINGS.md`.

---

## A. Problems fixed (frontmatter sweep: 145 → 0)

All were flagged by the new validator's pre-commit gate; every commit (plain
`git commit` included) is blocked until these are zero. Two classes:

### A1. Malformed YAML frontmatter — 25 files
The `description:` value was an **unquoted scalar containing `: ` (colon-space)** —
e.g. `RULE: he decides`, `Next: build the registry`. YAML parses the second
`: ` as a new mapping key → "mapping values are not allowed in this context."
- **Fix:** single-quote the value (escape internal `'` → `''`).
- **Gotcha:** quoting one file then re-exposed a *second* rule — `[[wikilink]]`
  syntax is **also illegal in a frontmatter value** (`coobservation-surface-spec.md`
  had `[[costeer-controller-spec]]` in its description). A blind quote-script
  would have left it broken. → *the two rules are independent; a fixer must check
  for both.*

### A2. Bare-name references — 120 refs across ~118 files
A reference field held a bare name (`'the-wayside'`) where the validator now
requires a repo-relative path (`Copia/Place/the-wayside.md`). By predicate:
`equippedBy` 45 → `Copia/Being/`, `connectsTo` 31 / `inPlace` 12 / `locatedIn` 3
→ `Copia/Place/`, `outfitIncludes` 29 → `Copia/Item/`.
- **Fix:** rewrite bare name → repo-relative path of the file it names.
- **Gotcha 1 — quote-form inconsistency:** values appear both quoted (`"sylkie"`)
  and unquoted (`sylkie`) in the same corpus. A quote-only sed correctly SKIPPED
  the unquoted ones (caught `brain-remedy-hat.md`'s `equippedBy: sylkie`); a
  naive global replace would mangle or miss. → *migration tooling must handle both
  quoting forms.*
- **Gotcha 2 — the flagging rule is not "every bare name" (UNEXPLAINED):** in one
  file, three `outfitIncludes` were all bare names with all-existing targets, but
  only ONE was flagged; fixing only the flagged one cleared the file. So the
  validator flags a *subset* of bare names by a rule not visible from outside
  (not existence-based). **Operationally safe** (treat the error list as the
  authoritative to-fix set), but leaves the corpus with mixed bare/path forms in
  the same field. → **Q: what distinguishes a flagged from an unflagged bare name
  when both resolve? Is there latent mis-resolution in the unflagged ones?**

### A3. Dangling references — 4 (a different problem class)
4 of the 145 were bare names whose target file genuinely **did not exist** — real
broken links, not format nits. Resolved by creating the missing canon (2 Items
folded out of their outfits; 2 Places that turned out to already exist as
`Soul/Texture` memories, now given Place files that point back via `depictedBy`).
→ *the "bare-name" error and the "dangling-ref" error look identical in the
output but need different handling (reformat vs. create/repoint/remove). Worth
distinguishing in the message: does the target resolve?*

---

## B. The sync blocker (open — needs a git-lex fix)

**Symptom:** after all frontmatter is clean and committed, `git lex sync` still
aborts on a malformed `.spo` sidecar line and cannot build the one-graph, so
there is no synced store (viz/SPARQL unavailable).

**The damaged data:** `.lex/extract/Soul/Resource/day-10-transcript/day-10-{readable,conversation-only}.md.fm.spo`
contain `linksTo` object values **hard-wrapped mid-string at ~72 cols** by an old
dev-era extractor:
```
... | linksTo | Sq
         uad/Squaddie/lspy      <- orphaned continuation; parser rejects it
```
(Secondary: these `linksTo` edges were minted from path strings inside pasted
shell-command output in the transcript — dead cross-repo links that arguably
shouldn't be edges at all.)

**Why it's stuck — the crux:** the damaged blob was written **once (2026-05-26)**
and NOT rewritten until tonight's fix (2026-07-29). It is therefore carried,
byte-identical, by **547 commits** in between. The one-graph walk validates the
blob at *every* commit → hits the damage 547 times.

**Why the horizon can't fix it:** `dev_history_horizon` fences commits *before* a
date. But the damage isn't in a bounded dev-era window — it rides a long-lived
file across 547 commits up to today. Bumping the horizon one day just advances to
the next commit carrying the same blob (verified: crawled 05-26 → 05-27 → 05-28 →
05-28-noon → 05-29...). To clear it via horizon you'd have to fence PAST tonight's
fix commit — i.e. erase ~all history, defeating the sync. **Horizon is the wrong
tool for damage carried by a long-lived file.**

**State that IS good:** the working-tree sidecar is fixed (0 wraps) and committed
(the current + all future commits are clean). `git lex save` works. Only the
*full-history* one-graph build is blocked.

### Recommended fix (W4R3Z's call — two options)

1. **Tolerant walk (preferred):** during the one-graph build, on a malformed
   sidecar line, **skip-with-warning** (or attempt to rejoin an obvious
   wrapped-value continuation) instead of hard-aborting. Rationale: the current
   HEAD is provably clean, and the offending data is ancient dev-era output; a
   hard abort on unfixable historical blobs makes the horizon the only lever, and
   the horizon can't reach this shape. A warning + skip lets the graph build from
   everything valid and names what it dropped (no silent truncation).

2. **History-rewrite:** `git filter-repo` the bad blob across its 547-commit span.
   Correct but heavy — rewrites SHAs on the soul repo. Not doing this unprompted.

**Recommendation:** option 1. It generalizes — any repo with old dev-era
extraction damage in a long-lived file will hit exactly this wall, and per-repo
history-rewrites don't scale. The strict parser can stay strict for *new* saves
(where damage is a real, fixable bug) while the *historical walk* tolerates
pre-standard debris.

---

## Quick facts for reproduction
- Repo: `~/repos/7R1PL3F0RC3/lUX`; horizon currently `2026-05-29` (pending).
- Offending file: `.lex/extract/Soul/Resource/day-10-transcript/day-10-conversation-only.md.fm.spo`, bad line `         uad/Squaddie/lspy` (tail of `... | linksTo | Sq`).
- Fix commit (working tree clean from here): `628cf2a`.
- 547 = commits between the 2026-05-26 damage and the 2026-07-29 fix.
- `git lex serve viz` starts (port 7878, HTTP 200) but shows little without a synced store.
