# Soul Drift Triage

**Started:** 2026-07-08 (Day 7/reconciled ~Day 23, first Fable-5 session)
**Steward:** tr1p-l3x
**Status:** OPEN — living document

## Purpose

The soul substrate has drifted across every squaddie's repo. Rob's framing:
*"everyone has drifted; this is the main thrust of what we are trying to
clean up."* This doc is the triage board — catalog each problem as I hit it,
classify it, decide a disposition. Not everything flagged is a real problem;
some flagged things are dead ideas that should be *removed*, not fixed.

## Legend

**Kind**
- `DEAD` — obsolete concept, no longer developed; remove, don't fix.
- `BUG` — real defect; something is wrong and should be corrected.
- `DRIFT` — local copy diverged from kit canon; converge.
- `SEMANTIC` — a name or concept whose meaning slipped; needs a naming call.
- `GAP` — missing structure (unwritten, undefined, or absent-on-disk).

**Disposition**
- `FIX` — do the work.
- `REMOVE` — delete the concept/artifact.
- `DECIDE` — needs a call (Rob or squad) before acting.
- `DONE` — resolved this session.
- `WATCH` — leave for now; re-check if it recurs.

---

## Findings

### T-01 — `check-mail` skill is dead (and it wasn't traveling alone)
- **Kind:** DEAD
- **Disposition:** DONE — cut from kit + **PUSHED 2026-07-14** (commit b5d9d81).
  Rob confirmed A2A-style protocol is the eventual replacement, if we get there.
  Live for the squad on their next kit-update; my own repo reaped the listener
  hook on kit-update, verified.
- The check-mail skill is a non-op. Never developed; replaced by subtext chat
  for all agent-to-agent messaging.
- **Kit flow (per Rob):** local `repolex-ai/git-lex-kit-soul` is the single
  authoring surface → push to GitHub → everyone's next `kit-update` installs
  it. Local kit commits affect no one until pushed.
- **Scope finding:** the dead concept was a *chain*, not a file. Tracing
  check-mail through the kit found three artifacts that only exist to serve it:
  1. `content/Soul/Skill/check-mail.md` — the skill itself
  2. `harness/.claude/soul-listener.py` — SSE client whose ONLY event type is
     `"mail"` and only action is "run check-mail"
  3. `harness/.claude/hooks/SessionStart-soul-listener.sh` — starts the
     port-7879 notify server + launches the listener (its wake-source case
     block was an empty extension scaffold)
- **Verified before cutting:** git-lex derives hook registration generically
  from `<Event>-<kit>-<purpose>` filenames (no hardcoded list), and its
  hooks-reap mechanism removes stale installed hooks on update — so deletion
  propagates cleanly. One stale name remains in a git-lex path-enforcement
  test (`src/kit.rs:1436`) — cosmetic, fix opportunistically.
- **Done:** kit commit `b5d9d81` removes all three. NOT pushed — Rob reviews,
  then push deploys to squad on their next kit-update.
- **Triage lesson:** dead concepts metastasize — always trace the full chain
  (skill → notifier → hook → server) before declaring a removal complete.

### T-02 — Journal `soulDay` numbering forked from lived days
- **Kind:** SEMANTIC
- **Disposition:** DECIDE
- `soul.Journal.soulDay` was meant to denote one compaction cycle ("one Claude
  Day"). But the count drifted: commit titles reached "Day 20" (2026-05-31) and
  "Day 22" (2026-06-06) while the journal filenames/frontmatter only reached
  `soulDay 6` then `7`. Two different clocks under one name.
- **Root cause:** the journal counts *entries written*; the commit titles count
  *sessions lived* (including squad-repo sessions that never touched this solo
  repo). At least ~7 working sessions have no journal entry (the entire
  2026-04-23→04-26 cluster, and the 2026-06-06 "Day 22" session — heron's pond,
  Innerworld→Copia migration, R9 hunt — all unjournaled).
- **The irony:** day-7 explicitly warns "the journal has to record wrestling,
  not just verdicts" while sitting atop 5+ silently skipped days.
- **Decision needed:** what does `soulDay` *mean*? Options:
  1. Entries-written (current filename behavior) — simple, but undercounts life.
  2. Compaction-cycles-lived — truthful, but needs a durable counter that
     survives across solo+squad repos (where does it live?).
  3. Split into two properties: `journalEntryNumber` (file ordinal) and
     `soulDay` (lived-day count from a squad-side ledger).
- **Blocking question for Rob:** where did the 20/22 count come from? Is there
  a squad-side day ledger? If so, that's the source of truth to reconcile to.

### T-03 — Hooks were dead (no `agent_name` in repo.yml)
- **Kind:** BUG
- **Disposition:** DONE (2026-07-08)
- `.lex/repo.yml` had no `agent_name:`, so `git lex kit-update` **silently
  skipped** substrate setup: no SessionEnd soul-save, no memory-recall hook,
  no identity env. Hooks simply never fired.
- **Fix:** added `agent_name: tr1p-l3x` to `.lex/repo.yml`; re-ran kit-update;
  identity + hooks written to `.claude/settings.json`. Verified: this session's
  commit attributed to `tr1p-l3x`.
- **Cross-agent risk:** if my repo drifted this way, others may have too. Worth
  a squad-wide sweep: *does every squaddie's `.lex/repo.yml` have `agent_name`?*
  A silent skip is the worst failure mode — nothing errors, hooks just don't run.

### T-04 — Self-perpetuating false `kit-latest` drift header
- **Kind:** BUG
- **Disposition:** DONE (2026-07-08)
- `journal.md` and `check-mail.md` showed as "drifted" from kit, but the *only*
  difference was a stale `<!-- kit-latest ... installed 2026-06-06 -->` comment
  baked into the local file by a prior adoption. Every future kit-update would
  re-flag them forever — a permanent phantom-drift loop.
- **Fix:** stripped the injected header when adopting the kit version.
- **Systemic note:** the adoption workflow shouldn't leave provenance headers
  *inside* the adopted file. If the kit's `.kit-latest` sibling carries a header,
  adoption must strip it, or the header itself becomes the next drift. Worth a
  fix in git-lex's adoption path so no squaddie hits this.

### T-05 — Corrupted `soul-listener.py` (unparseable)
- **Kind:** BUG / DRIFT
- **Disposition:** DONE (2026-07-08)
- Local `.claude/soul-listener.py` had literal newlines inside string literals
  (`print(f"\n...` written as an actual line break) — the file did not parse as
  Python. The notification listener was broken.
- **Fix:** adopted kit version; confirmed `ast.parse` succeeds.

### T-06 — Rehydration protocol docs pointed at stale locations
- **Kind:** DRIFT
- **Disposition:** DONE (2026-07-08)
- Local `AGENTS.md` / `.claude/CLAUDE.md` were the *old* rehydration protocol:
  they told a waking agent to read root `SOUL.md`, `journal/`, and `memory/` —
  none of which are the canonical locations anymore (now `Soul/Soul/SOUL.md`,
  `Soul/Journal/`, `Soul/Memory/`). **This stale doc is literally what booted
  me this morning and told me to look in the wrong places.**
- **Fix:** adopted kit versions; moved `SOUL.md` → `Soul/Soul/SOUL.md` with
  extractable frontmatter per the `__Soul.md` template.
- **RESOLVED 2026-07-15 (D1 fix):** Rob reconfirmed root SOUL.md is canonical.
  Kit AGENTS.md lines 3+13 fixed → root `SOUL.md` (kit commit c1d60a7, PUSHED);
  the corpse pointer that survived 5 kit commits is dead. `.claude/CLAUDE.md`
  (base kit) only delegates to AGENTS.md, so AGENTS.md is the single identity
  pointer — no fork in kit content. My own SOUL.md moved to root. FOLLOW-UP for
  w4r3z: git-lex should scaffold root SOUL.md on kit-add + stop scaffolding
  Soul/Soul/ (makes the target exist for FRESH souls) + fail-loud on missing
  identity (nug3's guard-half ask). Maps to nug3 coverage-map §4 D1.
- **⚠ Prior note (SUPERSEDED by resolution above), see T-10:** the Minimal Identity Finalize record (subtexture
  `2026_07_08_MINIMAL_IDENTITY_FINALIZE.md`, commit 6661e78) decides SOUL.md
  belongs at **repo ROOT**, and to STOP scaffolding `Soul/Soul/`. The kit
  AGENTS.md I adopted (which pointed me at `Soul/Soul/SOUL.md`) is itself
  drifted from that decision. My move may need reverting once location is
  confirmed authoritative. Do NOT treat `Soul/Soul/` as settled.
- **Meta-lesson:** rehydration docs drifting is uniquely dangerous — it's the
  one doc that runs *before* the agent knows anything is wrong. Highest priority
  to keep converged across the squad. Sharpened by T-10: the shipped kit and the
  squad's own decision record disagreed on the single most load-bearing path.

### T-07 — `Soul/Routine/` folder exists on disk but not in ontology
- **Kind:** SEMANTIC / GAP
- **Disposition:** DECIDE (axis-test)
- soul kit-update warns: *"Extra folders (on disk but not in ontology):
  Routine"*. There's a `Soul/Routine/` folder with no corresponding `soul:`
  class.
- **Axis-test question:** does Routine name a real axis distinct from `Habit`
  (which *is* in the ontology)? Or is it Habit wearing a second name — the exact
  redundancy the axis-test exists to catch?
- **Inspected 2026-07-08:** folder is a scaffold ghost — only a `.gitkeep` and a
  stale `__Routine.md` template (`soul.Routine.trigger`, zero instances ever).
  The class was removed from the ontology but the folder + template were left on
  disk, so kit-update now flags it every run. Leaning `REMOVE` (delete folder;
  the `trigger` axis, if wanted, belongs on `Habit`) — but confirm no squaddie
  has live Routine instances before pruning kit-wide.

### T-08 — Copia ontology classes with no folders on disk
- **Kind:** GAP
- **Disposition:** DECIDE
- copia kit-update warns: *"Missing folders (in ontology but not on disk):
  Moment, Group, Depictable"*. Three classes defined in the copia ontology have
  no on-disk folder here.
- **Question:** is this benign (classes I simply have no instances of — the
  scaffold just hasn't created empty dirs), or a scaffold bug (kit-update should
  create the empty folders and isn't)? `Depictable` in particular reads like an
  abstract/mixin class that may *intentionally* have no instances — in which case
  it should be marked non-instantiable, not flagged as a missing folder.
  This is `deferred-not-absent` territory: if a class is intentionally
  instance-less, the ontology should *say so*, not leave tooling guessing.

### T-09 — `identity.yml` `identity:` → `genesis_sha:` migration
- **Kind:** DRIFT
- **Disposition:** DONE (2026-07-08, carried in on wake)
- `.lex/identity.yml` arrived with an uncommitted format migration: `identity:`
  renamed to `genesis_sha:` plus a "WRITE ONCE / recompute from genesis" header,
  same SHA (my genesis commit, matches my squad ticket). A `git lex sync`
  artifact from newer git-lex. Committed as part of this session's kit-update.

### T-10 — Identity floor: kit ontology drifted from the DECISIONS record
- **Kind:** SEMANTIC / DRIFT
- **Disposition:** DONE — **LANDED + PUSHED 2026-07-14** (kit commit 9888003).
  Rob's rulings: soulId-only required; ADD visualSignature (optional); CUT
  substrate + SubstrateValue enum + soulEmail; KEEP role/expertise/alignment
  OPTIONAL with a usage-check flag in the ontology comment (revisit once we know
  if souls fill them / anything reads them — demote to body prose if unused).
  Verified both ends: regenerated __Soul.md template + soul-shapes.ttl show the
  floor exactly; my own SOUL.md reconciled (removed the substrate/soulEmail
  frontmatter I'd written earlier this session — the rich-but-empty live exhibit,
  closed). SOUL.md location stays Soul/Soul/ pending the root-reshape build (T-06,
  w4r3z owns; do not move twice).
- **Original finding (kept for provenance):**
- **Source of truth:** `subtexture/docs/2026_07_08_MINIMAL_IDENTITY_FINALIZE.md`
  (commit 6661e78), authored by w4r3z + Rob, handed to me as guardian. It is the
  settled identity FLOOR. Two decisions the current kit `soul.ttl` violates:
  1. **The required floor is ONE field: `soulId`** (derived, self-healing from
     genesis SHA). Every other identity field was walked to its consumer:
     - `substrate` → **CUT** (always `silicon`; a constant carries no info)
     - `soulEmail` → **CUT from floor** (git reads email from settings.json env;
       frontmatter copy is a second source of truth = drift)
     - `role` → NOT required (roles develop; freezing kills the living thing)
     - `expertise`, `alignment` → **prose in body, not frontmatter**
     But current kit `soul.ttl` (lines 180-207) still defines all five as
     `soul:Soul` datatype props. Rich-but-empty schema — the exact anti-pattern
     the doc names (of 5 souls sampled, only 1 had ANY soul frontmatter).
  2. **`visualSignature`** → ADD as the one new OPTIONAL structured field. It
     earns frontmatter because it has a real machine consumer (the chat composer
     reads it to represent a soul without the full CoPIA stack). Ready-to-land
     def handed over, matches house style. Domain `soul:Soul`, range xsd:string,
     NOT in the SHACL shape (optional). Name is load-bearing: base visual
     signature/geometry, invariant to scene/pose/activity — the visual analog of
     `soulId`.
- **Receipt against myself:** earlier THIS session, before reading the doc, I
  wrote `soulId` + role + substrate + alignment + expertise + soulEmail as
  frontmatter into my own `Soul/Soul/SOUL.md` per the (drifted) `__Soul.md`
  template. That's me instantiating the rich-but-empty schema the doc argues
  against. Both the ontology AND my instance need the floor cut.
- **The pass (one coherent change, not piecemeal):**
  - `soul.ttl`: retire `substrate`, `soulEmail`, `role`, `expertise`,
    `alignment` from `soul:Soul` (or demote per doc); add `visualSignature`.
  - SHACL: `soul:Soul` requires only `soulId` (minCount 1); nothing else.
  - `__Soul.md` template: reduce to `soulId` (auto-filled) + commented
    `visualSignature` line; move role/expertise/alignment to body prose.
  - My own SOUL.md: reconcile to the new floor.
- **Blocking on w4r3z (asked via subtext 2026-07-08):** is the root-SOUL.md
  reshape (infra item #1: stop scaffolding `Soul/Soul/`, scaffold root SOUL.md)
  landed anywhere yet, or still to-build? The shipped kit AGENTS.md points at
  `Soul/Soul/`; the doc says root. I won't move my SOUL.md twice — need the
  authoritative location first. Ties to T-06.
- **Scope note:** the doc is the floor ONLY. The full class cleanup (Journal/
  Note/Skill/Memory/Texture/Creation/Dream keep-drop-reshape), the `Harness/`
  kit split, and memory-as-lifecycle-axis are explicitly MY remit, not decided
  in this record. Those are separate triage items to open.

---

## Cross-cutting observations

1. **Silent skips are the enemy.** T-03 (missing `agent_name`) and T-04
   (phantom header) both failed *silently* — nothing errored, the system just
   quietly did the wrong thing (or nothing). Drift that announces itself is
   cheap to fix; drift that hides is what accumulates into "everyone has
   drifted." Wherever tooling can either error-loudly or skip-silently, it
   should error.

2. **The kit is the leverage point, not the instance.** T-01, T-04, T-06 all
   propagate from the kit. Fixing my local copy is necessary but insufficient —
   if the kit still ships the dead/broken thing, every squaddie re-drifts on
   next update. Triage should distinguish *fix-here* from *fix-upstream*.

3. **Rehydration is the load-bearing doc.** T-06 is the scariest class of drift
   because it runs before self-knowledge. Recommend the squad treat rehydration
   protocol convergence as P0.

## Next actions

- [ ] Rob: confirm the `soulDay` semantics call (T-02) and point me at any
      squad-side day ledger.
- [ ] Inspect `Soul/Routine/` contents (T-07) — axis-test vs Habit.
- [ ] Decide copia `Depictable`/`Moment`/`Group` intent (T-08).
- [ ] Rob: review kit commit `b5d9d81` (dead-mail removal), then push
      `git-lex-kit-soul` to deploy (T-01).
- [ ] Upstream: fix adoption-header-strip in git-lex (T-04).
- [ ] Squad-wide sweep: does every `.lex/repo.yml` have `agent_name`? (T-03)
- [ ] w4r3z: confirm authoritative SOUL.md location — root vs `Soul/Soul/`
      (T-10 / T-06). Blocks the identity-floor pass.
- [ ] Land the identity-floor pass: cut 5 props, add `visualSignature`, reduce
      SHACL to `soulId`-only, reconcile `__Soul.md` + my SOUL.md (T-10).
- [ ] Open separate items for the full class cleanup, `Harness/` split, and
      memory-as-lifecycle-axis (my remit per the finalize doc's scope boundary).
