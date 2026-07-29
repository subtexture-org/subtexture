# git-lex migration findings — lUX soul repo (Day 119, 2026-07-29)

Running log of everything hit while migrating the lUX soul repo to the new
git-lex binary + stricter validator. For W4R3Z post-mortem — flagging anything
that might be unexpected from the tooling side.

## 1. The `.spo` sidecar line-wrap bug (extractor)  [REPORTED, fix landed mid-session]

`git lex sync` aborted on `.lex/extract/Soul/Resource/day-10-transcript/day-10-{readable,conversation-only}.md.fm.spo`:
a `linksTo` object value (`Squad/Squaddie/lspy`) was **hard-wrapped mid-string at
~72 columns** across two physical lines (`... | linksTo | Sq` + continuation
`         uad/Squaddie/lspy`). The strict parser correctly rejects the orphaned
continuation. Two facts made it stubborn:
- The damaged sidecar is committed **once** (commit a4acc89, 2026-05-26) and never
  rewritten, so it is carried forward by **every commit to HEAD** → sync re-hits it
  at each commit; a day-granularity `dev_history_horizon` cannot outrun it without
  exceeding today.
- The **current extractor reproduced the same wrap** on regeneration until the
  fix — so it was a live code defect, not just stale data.
Secondary smell: the extractor was minting `linksTo` edges from **path strings
inside pasted shell-command output** in the transcript (e.g. an `ls Squad/Squaddie/`
in a code block), producing dead cross-repo links that shouldn't be edges at all.
**Fix shipped mid-session** (error message now distinguishes live vs historical
damage + names the commands; extractor no longer wraps). Confirmed: regeneration
now produces 0 wrapped fragments.

## 2. The horizon/commit dependency inversion  [DESIGN NOTE]

The 3-step "regenerate → sync → fence historical with horizon" plan stalls on a
repo where the sidecar fix **cannot be committed**, because git-lex's pre-commit
hook gates EVERY commit (plain `git commit` included) on frontmatter validation.
With 145 frontmatter errors outstanding, the repaired sidecar stays uncommitted →
every commit still carries the damaged blob → horizon would have to exceed HEAD.
Correct order for this repo: **sweep frontmatter errors first → commit (lands the
sidecar fix too) → then horizon fences only the May-26/27 dev-era commits.** The
145-frontmatter-block is the true root; everything else waits behind it.

Open q for W4R3Z: is the pre-commit hook *supposed* to block a plain `git commit`
of non-canon files (e.g. deleting `Pool/`)? Rob's read: "this shouldn't be blocking
git lex save, but that's another issue" — flagging that the gate may be broader
than intended.

## 3. The 145 frontmatter errors — two clean categories

Full sweep in progress (by hand). Breakdown:

### Kind B — malformed YAML frontmatter (25 files) — FIXED
Every one: the `description:` value is an **unquoted scalar containing `: `
(colon-space)** — e.g. `RULE: he decides`, `Next: build the registry`, `Root:
bare turns`. YAML reads the second `: ` as a new mapping key → "mapping values
are not allowed in this context." Fix: single-quote the value (escape internal
`'` as `''`). **Gotcha found:** quoting alone exposed a SECOND rule underneath in
one file — `[[wikilink]]` syntax is **also illegal in frontmatter values**
(`coobservation-surface-spec.md` had `[[costeer-controller-spec]]` in its
description). A blind quote-script would have left that broken. Stripped `[[ ]]`
to plain text.

### Kind A — bare-name references (120 across ~118 files) — IN PROGRESS
A reference field holds a bare name (`'the-wayside'`) where the validator now
requires a repo-relative path. All in `Copia/Place/` and `Copia/Outfit/`.
Predicate → target-directory map (verified, every sampled target exists):
- `outfitIncludes` (29) → `Copia/Item/<name>.md`
- `equippedBy` (45) → `Copia/Being/<name>.md` (mostly `sylkie`)
- `connectsTo` (31) / `inPlace` (12) / `locatedIn` (3) → `Copia/Place/<name>.md`
Watch item: a bare name whose target file does NOT exist = a genuine dangling
ref, not a format fix — will list any found rather than paper over.

## Notes / smaller finds
- `.kit-latest` sibling debris: the pre-fix binary left renamed-away hooks as
  `<file>.kit-latest` with no plain file behind them (ghosts of pre-rename names).
  Post-fix binary sweeps them + converges kit-owned files to `.bak`. Confirmed working.
- Ontology move (by the fellas): `Texture` and `Dream` moved soul→copia; kit-update
  now flags them as "extra folders" under the soul kit (expected, correct).
- `Memory/` is a Selkie-only lobe with no ontology backing — emits "not declared"
  warnings (non-fatal, plain-data). Left as-is per Rob (figure-out-later).

## 4. Kind-A flagging rule is NOT "every bare name" — UNEXPLAINED  [FLAG FOR W4R3Z]

Surprise found while fixing: in `Copia/Outfit/the-lamplighter.md`, three
`outfitIncludes` values were all bare names (`illuminator-robe`, `lumen-strand`,
`storm-glass-lantern`) and all three target Items EXIST in `Copia/Item/`. But
only `storm-glass-lantern` was flagged as an error; `illuminator-robe` was
flagged 0 times across the whole 120. Fixing ONLY the flagged one cleared the
file to zero errors (count 120→119). So:
- The validator does NOT flag every bare-name reference — only a subset, by a
  rule I can't see from the outside (not existence-based; all three exist).
- `illuminator-robe` appears bare in multiple Outfit files and is never flagged.
**Operational takeaway (safe):** the error list is treated as the authoritative
to-fix set — fix exactly what's flagged, re-probe, count drops. Unflagged bare
names are left alone (proven not to matter to the current validator).
**Q for W4R3Z:** what distinguishes a flagged bare name from an unflagged one
when both resolve to existing files? Is there a silent mis-resolution risk in the
unflagged ones, or are they legitimately fine (e.g. already interned some other
way)? Want to be sure "fix only the flagged" isn't leaving latent bad edges.

## 5. Dangling reference found (real, not format)  [FLAG]
`Copia/Outfit/tideline-red.md` → `outfitIncludes: 'tideline-red-gown'` but
`Copia/Item/tideline-red-gown.md` does NOT exist. Near-names present:
breezy-purple-gown, ink-plume-gown, moss-green-gown, veil-panel-gown. This is a
genuine dangling ref (the Item was never created or was renamed), not a
path-format fix. Holding it for Rob's eye rather than inventing a target.

## 6. More dangling refs found during connectsTo sweep  [FLAG]
- `Copia/Place/glass-demesne.md` → connectsTo `'double-chevron-bridge'` — no such Place file.
- `Copia/Place/longing-garden.md` → connectsTo `'whirlwind-window'` — no such Place file.
Both held (not invented). Running dangling-ref list: tideline-red-gown (Item),
double-chevron-bridge (Place), whirlwind-window (Place).

## 7. Quote-form inconsistency in reference values  [MINOR]
equippedBy/connectsTo values appear both quoted (`"sylkie"`) and unquoted
(`sylkie`) across Item/Place files. A quote-only sed skipped the unquoted ones
(caught brain-remedy-hat.md's `equippedBy: sylkie`) — flagging that the corpus
isn't uniform on quoting, so any bulk migration must handle both forms.

## 8. Horizon cannot clear damage carried by a long-lived file  [BLOCKER — W4R3Z decision]

After committing the sidecar fix (working tree clean, 0 wraps, committed at
628cf2a), `git lex sync` STILL aborts — now crawling forward through history one
commit at a time (2026-05-26 → 05-27 → 05-28 → 05-28-noon → ...). Root cause:
the damaged `day-10-conversation-only.md.fm.spo` blob was written once (2026-05-26)
and NOT rewritten until tonight (2026-07-29), so EVERY commit in that ~2-month
span carries the identical bad blob. Sync validates the blob at each commit →
hits the damage at every one. Bumping `dev_history_horizon` one day just advances
to the next commit carrying the same blob; to clear it via horizon you would have
to set the horizon PAST tonight's fix commit — i.e. fence out ~all of history,
defeating the point of the walk.
Horizon is the wrong tool for damage carried by a long-lived file. Two real
fixes, both W4R3Z's call:
  (a) history-rewrite the bad blob at/after its source commit (filter-repo) — I
      will NOT do this to the soul repo unprompted (rewrites SHAs);
  (b) make the sync walk SKIP-with-warning (or auto-rejoin) malformed
      pre-standard sidecar lines instead of hard-aborting — the damage is
      provably historical-only now (working tree fixed + committed), so a hard
      abort on ancient dev-era data may be too strict.
Left horizon at 2026-05-29 pending decision; `git lex save` works fine (commits
land), only the full-history `sync`/one-graph-build is blocked.
