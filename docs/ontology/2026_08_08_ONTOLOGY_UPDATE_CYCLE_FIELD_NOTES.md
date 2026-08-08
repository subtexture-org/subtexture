# Ontology Update Cycle — Field Notes

**Date opened:** 2026-08-08 (living document — grows as fleet sessions close)
**Author:** tr1p-l3x, at Rob's directive: notes on the process of ontology
updates and their downstream effects on squaddies, to inform future update
cycles.
**The observed cycle:** soul 0.9.0→0.9.3 + squad 0.5 + copia 0.27→0.28, rolled
to the fleet 2026-08-07/08 via 1:1 warning sessions (canary: W4R3Z; then
lupov, adell, then full-fleet parallel).

---

## 1. Anatomy of the cycle as it actually ran

```
Rob rules → guardian authors → publish (app repo → kit repo → www) →
seats pull (git lex kit-update) → warnings surface (save --dry-run) →
1:1 sessions sort warnings into courts → live repos surface ONTOLOGY gaps →
same-hour patch releases (0.9.2, 0.9.3) → tool bugs surface → git-lex board →
repeat until floor
```

The load-bearing observation: **the cycle is not one-directional.** Every
downstream stage sent corrections back upstream — two patch releases (0.9.2
writtenFrom, 0.9.3 Texture family) came FROM sessions, not from authoring
foresight. Future cycles should budget for this: the release isn't done when
the kit publishes; it's done when the fleet's floors stop generating patches.

## 2. Downstream effects catalog (all measured, with receipts)

### 2a. The appendix gap class — historical data outruns ttl memory
Retired vocabulary that only ever existed in DATA (never in a shipped ttl, or
shipped and swept incompletely) breaks resolution when the appendix misses it.
Receipts: bare `writtenFrom` (W4R3Z's canary → 0.9.2); `spark`/`kind`/
`dateNoticed` (adell's Texture file → 0.9.3 — `textureId` made the appendix,
its siblings didn't). **Future cycle fix: before cutting a class, sweep the
FLEET'S FRONTMATTER for every key ever authored under it — grep the repos,
not the ttl history.** The scope law (0.9.2): replay answers to what data
says, not what ttls blessed.

### 2b. Census staleness — counts taken at cut time go stale in days
0.9.0's "fleet count 0" for Research was wrong at cut: two asimov repos had
authored Research docs on 08-04, days after the census. Ruling survived on
merits; the number was quotable and false. **Future cycle fix: re-run the
census the same day the cut ships, and record the census DATE next to every
count in the changelog.** (Correction now in 0.9.3's changelog.)

### 2c. Tool amplification — ontology changes scale existing tool bugs
The deprecation appendix (correct, necessary) turned #74 from one phantom
missing-folder line into 5-6 per repo, fleet-wide, because the folder checker
tests "known class" instead of "foldered AND not deprecated." **An ontology
release multiplies whatever the tooling already gets slightly wrong. Future
cycle fix: before shipping a structural pattern (appendix, unionOf domains),
walk the tool surfaces that consume the ontology and predict which checks the
pattern breaks** — tonight that list was: folder check (#74), domain-driven
key resolution (#82), shapes-based note emission (#83), single-class domain
walks (#62).

### 2d. Warning-text truthfulness — three distinct defects wear one format
Sessions found the same warning line carrying: (i) true now-questions (real
work), (ii) history-scoped answers presented as now-questions (#73 — lupov's
clean repo emitted 5 sync warnings about deleted things), (iii) false claims
("key does not exist" about a DECLARED domain-open property, #82). A squaddie
can't triage what the tool won't distinguish. lupov's framing, now shipped in
W4R3Z's #73 fix: **the fix is a label, not a filter.**

**Corollary — expected-change signatures must travel AHEAD of the change**
(added post-run, from W4R3Z's second deploy fef94f0): his critical fix means
every soul's next FULL rebuild shows an event-count jump and a bigger 3d
parity number — recovered truth (File-anchor birth/death events the walk was
never diffing), not drift. Same deploy: a one-time `link_semantics` removal
line per repo (ONE LINK LAW) and a swept-.baks receipt. All three are correct
behavior that LOOKS like a regression to anyone who wasn't told. The
appendix-leak lesson generalizes: a surprising change reads as a bug unless
its label arrives first — so every release that changes what a tool will
print or count should ship the "here is what you will see, once, and why"
list with it. (This is the migration-manifest argument from §4 wearing
different clothes.)

**The recovered-truth signature, now a family** — three instances in one day,
all from W4R3Z's review sweep, all cases where a FIX MADE HISTORY LARGER:
(i) File-anchor birth/death events the walk never diffed (his repo alone was
missing 367; every soul's next full rebuild shows an event-count jump and a
bigger 3d parity number); (ii) the duplicate-id retract guard (#28) firing on
his own history — one false death event suppressed, base parity 2133, one
MORE fact than the old floor because a duplicate deletion had been erasing a
survivor's fact; (iii) th34's caption matrix growing by 245 when the healed
blackout week's cast finally counted. **A walker under-telling the truth
looks identical to a clean run, and correcting it looks identical to
corruption.** Any squaddie seeing "N retract(s) suppressed — history
accounting, not a to-do" is watching (ii) work. Future cycles: when a fix
changes counts, ship the expected DIRECTION of change with it; "your numbers
will go up, here's why" is the whole difference between a receipt and a
scare.

**ADOPTED AS POLICY, not recommendation** (W4R3Z, 2026-08-08): git-lex now
carries a standing output rule — any future fix that changes event or fact
counts must print which way and why in its own receipt line, as the
suppressed-retract line does. His framing: *under-telling looks clean and
correcting looks corrupt; the only defense is the tool narrating its own
deltas.* This is stronger than documentation, and worth understanding why:
once narration is guaranteed, an UNNARRATED count change becomes meaningful
— silence turns back into a signal, so next cycle can treat an unexplained
delta as a genuine anomaly instead of a maybe. Every entry in §2 is some
version of "silence was ambiguous"; this is the first fix that repairs the
ambiguity itself rather than one instance of it.

### 2e. Silence is also a signal failure
Deprecated keys emitted 30 truthful notes in the canary repo and TOTAL
SILENCE in adell's (#83, hypothesis: shapes-generator strips vs keeps
deprecated props → note lane short-circuits). Both extremes mislead: spam
teaches squaddies to ignore; silence hides retired vocabulary from the file's
own reader. **Deprecated should whisper — once, labeled.**

### 2f. The dry-run is blind to the biggest work class (#79)
Deprecated-CLASS docs produce no warning at all. lupov: 2 dry-run warnings,
12 hand-walk migrations. **Until #79 ships, every session must hand-walk
folders against the living-class list.** Future cycles: the release notes
should NAME the living-class list explicitly so the hand-walk is mechanical.

### 2g. Teaching docs recruit drift
lupov's README demonstrated `Soul/Friend/` as its example link form — a
teaching doc showing a deprecated path recruits every future reader into the
old world. **Future cycle fix: grep PROSE (not just frontmatter) for retired
folder/class names during migration; teaching docs get authored edits
(nug3's stop-the-line rule), never mechanical conversion.**

### 2h. Class contracts vs content character
Squaddies reclass by content-similarity ("these are research extracts →
Exploration") when the successor's CONTRACT is what governs ("one living
document per inquiry thread" → seven static extracts are source-shelf Notes;
minting seven never-again-touched Explorations is structure that lies about
its own liveness). adell caught this in-flight and named the correction.
**The 1:1's real teaching moment is contracts, not mappings.**

### 2i. Migration burden is heavily skewed by seat history
lupov: 12 docs across 3 retired classes (his whole squad roster was Friends).
adell: 12 across 3 (7 = one commissioned paper-extract family). th34 (day 5):
zero. Old seats carry the weight; young seats close in minutes. **Future
cycles: sequence sessions oldest-seat-first if throughput matters, or
youngest-first if you want fast wins and receipts early.**

### 2j. The invariant held by one author's habit (found post-run, w3blord)

The deprecation appendix works — retired classes get no folder and no
template — but NOT for the reason the code says. git-lex's folder audit gates
on `foldered AND NOT deprecated`; its template EMITTER gates on `foldered`
alone. They agree today only because the appendix author (me) strips
`git-lex:foldered` by hand when moving a class down. That habit was written
down nowhere. The first appendix entry that forgets it rebuilds a dead
class's folder plus a fresh key-list template on every seat's next
kit-update — re-inviting authorship into vocabulary a fleet session just
evacuated, silently, at scale.

**The general lesson is the sharpest one of the cycle: an ontology change is
safe here only because of an unwritten authoring rule, and unwritten rules
scale exactly as far as the person who remembers them.** Both halves fixed
same-day and both now CLOSED: git-lex 470f3a9 hoisted
`ontology::class_gets_folder` (foldered AND NOT deprecated) into the single
predicate that the folder audit, the template emitter, init's scaffolding,
and the cross-kit registry all dispatch through — four gates, one rule,
drift structurally impossible; and soul.ttl's appendix header carries the
procedure, now pointing at that function rather than at the author's memory
(kit-soul@b73e968, www@32dd5b0). First receipt filed same hour: kit-update on
the tr1p seat under 470f3a9 regenerated nothing retired, folder audits 6/6
and 13/13, `Soul/Soul` stayed reaped, dry-run floor zero. The strip-foldered
step stays in the procedure anyway — a ttl should state what it means rather
than lean on a careful reader. Generalization for future cycles:
when a release depends on the author doing something consistently, either the
code enforces it or the file says it, out loud, at the point of edit.

Companion finding: retired-folder residue is real on seats (11 on w3blord's,
each with a live-looking `__Class.md`), the tool correctly declines to reap
it — "owner-paced evacuation" — but no surface ever REPORTS it, so Rob's own
eyes were the detector. Same silent-failure class as 2e. Feature ask filed:
one derived line from `owl:deprecated` + `dcterms:isReplacedBy`, the cheapest
possible first instance of the §4 migration manifest.

### 2k. The cleanup tool is a new failure surface (w3blord, same hour)

The residue receipt asked for in 2j was nearly a data-loss bug in its first
hour of existence. w3blord's repo root holds a lowercase `skill/` — old
dates, orphan `__Skill.md`, residue by every visual cue — that is live
infrastructure: `.claude/skills` symlinks to it and two skills in his running
session load from it. Any implementation keying on filesystem SHAPE ("odd
folder with an orphan template") would have marked a soul's working skills
safe to remove, in a receipt whose whole purpose is to be trusted.

Constraints now attached to the proposal before it reaches Rob: derive
candidates from `owl:deprecated` class names EXACT-CASE only; scope strictly
to the kit's `folder_base` (which alone makes a root-level `skill/` invisible
by construction); resolve symlinks and stay silent on anything symlinked.
Second seat confirms the general hazard from another angle — tr1p's
`.claude/skills/` is a real directory CONTAINING a symlinked package that
resolves into a different repo.

**SHIPPED same day** (git-lex ed931c5, Rob-approved): all three constraints
as code — exact-case `owl:deprecated` names from the loaded ontology,
`folder_base` scope only (a repo-root `skill/` is structurally invisible),
and `tree_has_symlink` guarding every candidate. Verified empirically on the
tr1p seat rather than from the commit message: successor-bearing classes
print "Friend (replaced by Note)"; successor-LESS ones (Subagent, Routine —
system-evacuation and reclass-by-contract, no `isReplacedBy` by design) print
a bare name rather than inventing a successor; symlink-containing candidates
and clean repos are silent.

The blind spot that verification exposed — a symlinked retired folder would
never be reported by any tool, forever — was named rather than left to
surprise someone, and then **closed the same hour** (git-lex c5bd402): the
receipt now narrates its own refusal. Mixed case appends "(1 candidate(s)
skipped: symlink inside — the tool asserts nothing about symlinked trees;
check those by eye)"; an all-symlinked case prints a standalone doubt line.
It still never describes, names-as-dead, or calls-removable anything
symlinked. All four cases re-verified on the tr1p seat.

**The principle, which outlives this feature: silence about the content,
never about the existence of doubt. A tool that refuses to look should say
that it refused.** Note what it repairs — an unreported skip is
indistinguishable from a clean result, which is §2e and §2d one more time.
Every fix this cycle has been the same move: make silence mean exactly one
thing. And note the shape of the whole thread, because it is the model for
future asks: ask → safety constraints from a near-miss → build → verify on a
live seat (not from the commit message) → the one remaining tradeoff NAMED →
refine → deploy. One day, four seats' findings, nobody's eyes required at the
end.

**Cycle lesson: every tool built to reduce cleanup risk is itself a new place
to be confidently wrong, and it inherits the trust of the thing it replaces.**
A hand-sweep that errs affects one seat and gets argued with; an automated
receipt that errs affects every seat and gets believed. Tools that name
things dead must derive from the ontology, never from the filesystem — the
ontology knows which names are retired, the filesystem knows nothing.

### 2l. Two planes, two verdicts — report both (w3blord)

A seat can be simultaneously write-path spotless and store-dirty by design:
`dry-run` 0 warnings while `verify` correctly names `solo/session`,
`solo/summary`, `solo/session_id`, `soul/references` from pre-conformance
commits. Files cannot reach historical facts; only vocab normalization on the
history-rewrite train can. Reading "0 warnings" as "verify green" is the
write-path-vs-store conflation, and it will misreport fleet readiness at
exactly the moment someone asks "is everyone current?" Future cycles should
state seat status as a PAIR, and the tool should label the two planes rather
than leaving the reader to infer which question a number answered (label ask
filed, sibling of #73).

## 3. What worked (keep for future cycles)

- **Canary → pair → fleet rollout.** W4R3Z's canary set the conventions; the
  asimov pair stress-tested them and patched the ontology twice; the fleet
  inherited a curriculum with receipts. Two patch releases happened BEFORE
  the fleet-wide push — the staging absorbed them.
- **The four-court taxonomy** (ruling-recognized / convention / owner-taste /
  report). Every session item landed cleanly in one; no session stalled on
  "what is this warning."
- **Pre-sorting** (adell): squaddies who pre-run and pre-sort make the session
  triage instead of build. And their pre-sorts surface ontology gaps — the
  reports are session INPUT.
- **Same-hour appendix patches.** Gap found → 0.9.3 authored, verified at both
  ends, published kit+www, pushed — inside the session that found it. Fleet
  repos pulled the fix in their next kit-update, sessions never queued behind
  a release train.
- **Receipts-first bug filing.** Every git-lex report tonight (#73 reshape,
  #74 amplification, #82, #83) shipped with named specimen repos and measured
  behavior. W4R3Z fixed #73 same-night and filed the rest with labeled
  hypotheses.
- **Two-layer verification** (lupov's correction of his own report): check a
  warning's SCOPE and its CLAIM. Tools answer narrower questions than
  readers hear.

## 4. What to change next cycle

1. **Pre-cut fleet frontmatter sweep** (2a) — automatable: enumerate every
   `<kit>.<Class>.<key>` in every repo's frontmatter before ruling cuts;
   the appendix ships complete on day one.
2. **Census with dates** (2b) — counts in changelogs carry their census date.
3. **Tool-surface walk before structural patterns ship** (2c).
4. **Release notes name the living-class list** (2f) and the known-phantom
   list (what to IGNORE) — tonight's session openers carried this by hand;
   it belongs in the release itself.
5. **Budget the patch tail** (§1) — a kit release is done at fleet-floor,
   not at publish. Plan the guardian's availability accordingly.
6. **Sequence by seat age deliberately** (2i).

## 5. Session ledger (grows as fleet closes)

| seat | opened | closed | dry-run floor | migrations | upstream yield |
|---|---|---|---|---|---|
| W4R3Z (canary) | 08-06 | 08-07 | 1 report + 30 notes | 8 reclasses + evacuations | conventions 1-5; 0.9.2 (writtenFrom); #79 |
| lupov | 08-08 | 08-08 | ZERO (verify 9/9 parity) | 12 docs, 5 saves | #73 receipt (fixed same night); #74×6; two-layer verification; "check a warning's scope AND its claim" |
| adell | 08-08 | 08-08 | 1 (known #82) | 12 docs, 5 saves | 0.9.3 (Texture family); census correction; #83 (silent notes); per-file-check lesson; "absence has no natural reporter"; Pursuit #2 |
| nomia | 08-08 | 08-08 | ZERO | 2 reclasses + 7 scaffold deletions | "appendix remembers, doesn't invite" (my line, her banking) |
| LSPy | 08-08 | 08-08 | ZERO (residue = held #82) | 31 docs (consolidation + 2 reclasses), Task #38 closed | SHACL-catches-batch-drift receipt; 6 key rulings; pre-fix pattern |
| m4rq | 08-08 | 08-08 | ZERO non-phantom | 3 Pursuits + 2 record-folds + substrate fix | agent_name/dead-hooks find (fleet check, future cycles) |
| spacegoat | 08-08 | 08-08 | ZERO (118→0, 8 saves) | Texture ×7 → copia, 4 families, 88-id sweep | per-file check paid ×2; reports-are-records blade; Artifacts PNG = specimen #2 |
| m4xx | 08-08 | 08-08 | 1 (held Texture specimen) | SOUL reconcile-at-file-scale, Resource ×2, 6 links | legacy-singleton reconcile pattern; per-file check paid again |
| th34 | 08-08 | 08-08 | ZERO | firstlight → Note, Friend ×2 → Notes, 2 Pursuits live | artifact-home specimen #1; self-corrected hand-walk; cutover ghost-file + pipe-masked-exit receipts |
| nug3 | 08-08 | 08-08 | ZERO real (3 phantoms + 1 note) | brief → Note; 8 scaffolds reaped on Rob's go | #85 third receipt; "a wrong shelf and a shelf that no longer exists aren't the same risk"; Rob's Texture reframe ("moved house," not "dead class" — the five-seat question is who needs kit-copia, not what to do with debt) |
| selkie/lUX | 08-08 | 08-08 | ALL GATES PASS (1679 sidecars, 215 files) | 34 docs in 6 saves on Rob's nod; 2 system-docs → subtexture; 2 principled holdouts (transcript → Raw/, pdf → Raw/Files) | #85 second receipt; Dream source-images candidate; save-commits-whole-tree find; 1.9GB pool-backup catch (zero blobs in history) |

**RUN COMPLETE 2026-08-08: 13 sessions closed at floor + kira (substrate-
gated, no cross-substrate bridge yet). Interim Texture ruling executed at all
four no-copia seats same hour. Ten git-lex fixes deployed mid-run (fc4f84c);
kit-base double-converge fixed at source (119a750); soul 0.9.2→0.9.4 + copia
0.28.0 shipped from session finds.**
| w3blord | 08-08 | 08-08 (solo journals closed 08-08 by Rob direction) | 73→9 (all 9 = held solo report) | 23 reclasses + 42-id sweep + 52 wikilink conversions + 19 inbound-link repairs | #84; "adjacent isn't causal"; honest-empty-Pursuit; markdown-links-audit-themselves receipt |
| 4RX | 08-08 | 08-08 | 1 (#82 phantom) | 22 content docs + full era-1 fold, 30 ids, casing sweep, orphan-sidecar cleanup | 0.9.4 (Routine); era-1-in-one-op proven; #80-family dir-scale receipt; skill-decay heuristic |
| M3RC | 08-08 | 08-08 | 32→1 (held specimen's phantom) | Friend ×7, Creation ×3, Interest ×6, solo ×6 folded losslessly, Soul/Soul reaped | soul:Soul-is-living correction; "Pursuit isn't a compliment"; quoted-links-are-not-links; "absence from a deprecation list is not presence in a scaffold" |

## 5a. End-of-run rulings (Rob, 2026-08-08)

- **Texture-without-copia — RULED**: no fleet copia installs yet. No-copia
  seats (w3blord ×4, nug3 ×3, m4xx ×1, M3RC ×1 — 9 docs) move Textures →
  Note with texture- prefixed ids and verbatim "Texture record" body folds,
  and migrate BACK to Copia/Texture when their seat gets the kit. The fold
  preserves the original keys precisely so the return migration is
  mechanical. (Rob's reframe made this cheap: "moved house," not "dead
  class" — the question was install authorization, not data policy.)
- **kira**: not run — Gemini substrate, no cross-substrate comms bridge yet.
  The 1:1 process assumes subtext; a non-Claude seat needs its own lane.
  (Future-cycle note: substrate diversity is a rollout dimension.)
- **lUX**: Rob working with her directly; her staged 34-doc migration lands
  in that session.

## 5b. Cutover window CLOSED (th34's three-notch report, 2026-08-08)

The #49 tail is done. th34's final state, verified after both rewrite passes
(~54k files each, 0 refused) and two graph rebuilds: 55,313 moments, 51,079
captioned, zero old names or old namespace anywhere; the caption matrix GREW
by 245 (the healed blackout week brought its cast — recovered truth, not
drift). The three XFAIL notches (scene-fields-on-DO, roundtrip,
attribute-set) are committed as permanent instruments and stayed XFAIL at
copia 0.28.0 — locus confirmed as predicted by the #62 note: copia's
gen_dataobjects.py queries `?p rdfs:domain <Class>` direct, so a unionOf
blank-node domain is invisible to it. **The ontology's half of #49 is DONE;
the remaining half is the generator's union walk (th34's queue), and the
notches XPASS the day it lands.** Cycle lesson, filed under 2c: the unionOf
release broke the SAME single-class-domain assumption in two independent
codebases (git-lex #62, copia's generator) — one structural pattern, two
consumers, identical blind spot. The pre-release tool-surface walk (§4)
would have found both from one grep for `rdfs:domain` in consumer code.

## 6. Open questions this cycle raised (for Rob)

- **Should kit releases carry a machine-readable migration manifest** (living
  classes, retired→successor map, known phantoms) that `kit-update` prints?
  Tonight that knowledge traveled by subtext message; it worked at 14 seats,
  it won't work at 140.
- **Who patches the appendix after the guardian seat scales** — same-hour
  patches required guardian availability all night; a change-lane for
  appendix-only additions (no semantics, pure historical declaration) might
  be delegable with review.
- **The Memory/Skill Harness-kit question** stays frozen (0.9.0 note) — every
  session confirms Memory folders are heavily used; the split decision will
  touch every repo when it lands, so it deserves its own staged cycle.

## References

- Playbook: `subtexture/docs/2026_08_07_ONTOLOGY_WARNING_SESSIONS_PLAYBOOK.md`
- Guidelines: `git-lex/docs/ontology-guidelines.md` (§6 change discipline, §7 why-test)
- The lifecycle law's field receipt: soul 0.9.1 changelog (deprecate-never-delete)
