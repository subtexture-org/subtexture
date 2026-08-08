# Ontology Warning Sessions — the Playbook

**Date:** 2026-08-07
**Author:** tr1p-l3x, from the canary session (tr1p directing, W4R3Z driving
his own live repo — 122 warnings → 1 report + 30 truthful notes, 0 fixes-pending, two days (final receipt post-0.9.2))
**For:** the fleet 1:1s (nomia, spacegoat, selkie, th34, w3blord, + asimov
souls), tr1p leading. Also the seed of the public "ontology change cycle"
docs for git-lex release.

---

## The frame

A warning is a **question the ontology is asking your repo**. The session
teaches each squaddie to answer the four kinds of question — and to know
which kind they're holding. **A healthy floor is not zero warnings; it is
all items in the right court** (the canary repo's final floor: ONE warning,
correctly parked in the copia queue — everything else answered or speaking truth as notes).

## Session shape

1. **Open with a fresh `git lex save --dry-run`.** Never work from a stale
   census — the canary found 8 silent deprecated-class docs the brief missed.
   The dry-run is the work list; exit 0 ≠ healthy, it means *saveable*.
2. **Deprecated-class docs first** (the reclass flow touches the most
   machinery; everything after feels small).
3. **Undeclared keys second, hardest judgment first.**
4. **Deprecation notes last, and do nothing to them** — the closing lesson
   is that notes are not to-dos.
5. **One single-concern save per step**, boundary-quiet, signed.

## The taxonomy — every warning resolves to one of four

| Kind | Meaning | What to do |
|---|---|---|
| **RULING-recognized** | The question was already answered by Rob; the warning is the answer wearing a costume. | Apply it. (substrate/soulEmail on SOUL.md → Minimal Identity Finalize says delete.) |
| **CONVENTION** | Fleet-wide default set in these sessions; consistent everywhere. | Apply it; if you'd push back, push back — that's how conventions earn their lines. |
| **OWNER-TASTE** | Genuinely yours. Both answers are lawful. | Pick, note it, move on. |
| **REPORT** | The fix belongs to another kit/system/owner. | Route it; **never edit another kit's ontology from your repo session.** |

## Conventions (set by the canary; cite, don't re-derive)

1. **Delete the key, never the content.** Retired record-keys fold into a
   labeled body section verbatim (a "Decision record" / "Friend record"
   section). Facts survive class death.
2. **Reclass target is Note** for retired classes whose content was always
   prose (Friend, Decision, Resource, Creation → pointer-Notes).
3. **System-evacuation beats Note** (W4R3Z): a class retired to another
   SYSTEM's concern evacuates to that system's lane — Subagent's config
   lives in `.claude/agents/`, and a Note copy would recreate the
   second-source-of-truth the retirement abolished. Anything soul-only rides
   across in the commit message, never silently dropped.
4. **Undeclared reference-ish keys → body markdown links now.** Not
   double-work when relatedToId lands: body links are file-plane prose that
   STAYS; the future frontmatter edge is a separate thing-plane claim.
   URLs → labeled links; internal paths → root-relative links; cross-repo
   paths → backtick prose; **empty keys → just delete** (a seat holding
   nothing isn't even aspirational).
5. **Empty scaffold = delete on sight.** An untitled never-filled create-stub
   is litter, not a judgment call. Empty retired folders + templates ride the
   same save as their class's evacuation.

## Owner-taste entries (examples, not rules)

- Id-prefixing reclassed docs so they read as a family in the Note id-space
  (`friend-<stem>`) — id-space legibility is a real preference, not law.
  (lupov's deciding factor, a good one: ten reclassed people would have
  swamped his two real notes.)
- Leaving deprecated key-lines in current files ("the doc carries its own
  record") vs deleting them — history keeps them either way.
- Status values: pick the honest one over the flattering one (lupov set
  `explorationStatus: "active"` on a roadmap with three unstarted signals —
  live inquiry, not concluded work).

## Session moves worth stealing (earned in the field)

- **Stage-clean between concerns** (lUX): `git lex save` commits the WHOLE
  working tree, not just your intended paths — a "single-concern save" only
  holds if the tree is clean per concern. Pending kit-update convergence WILL
  bundle into your first save unless committed separately first.
- **Hash the body you'd most hate to damage** (M3RC): "byte-for-byte" as an
  asserted sha256 before/after the move, not an intention.
- **Read the RESULT, not the command's intent** (w3blord, correcting his own
  close): he reported 11 retired folders removed; his `rmdir` had silently
  failed on non-empty dirs and the very next line of his own output still
  listed them. A silent no-op looks exactly like a success. Third false-clean
  the fleet caught in one night — verify the state you claimed, not the
  command you ran. (Its sibling, M3RC's: assert a hash, don't assert an
  intention.)
- **Retired-class folders: DELETE them, it is not futile** (ruled 2026-08-08,
  verified in source + on a live seat). Post-#74, kit-update expects only
  `foldered AND NOT deprecated`, and the appendix declares retired classes
  minimally — no `git-lex:foldered`, so no folder and no template comes back.
  Any `Soul/<RetiredClass>/__Class.md` on disk is PRE-FIX FOSSIL, not a
  maintained scaffold, and it reads to a newcomer as an invitation to author
  into vocabulary the fleet just evacuated. Nothing reports this residue yet
  (feature ask filed) — so walk the folders by hand at close. Same for
  `Soul/Soul/`: soul:Soul is LIVING but deliberately non-foldered (its
  instance is the root SOUL.md), so that directory is era-drift too. The
  author of this playbook had one on his own disk while ruling on yours.
- **The residue receipt is live (git-lex ed931c5) — but hand-check symlinked
  retired folders anyway.** kit-update now names deprecated-class folders
  still on disk ("Retired-class folders present: Friend (replaced by Note)
  — … git-lex never deletes content folders"). Informational only. Verified
  behaviour, tr1p's seat 2026-08-08: successor-less classes (Subagent,
  Routine) print a BARE name rather than inventing a successor; a clean repo
  is silent; and a symlinked candidate is never described, named-as-dead, or
  called removable — **but the tool now narrates its own refusal**: mixed
  case appends "(1 candidate(s) skipped: symlink inside — check those by
  eye)", and an all-symlinked case prints a standalone doubt line, so the
  blind spot is never totally dark (git-lex c5bd402; all four cases verified
  on tr1p's seat). The principle worth carrying past this feature: **silence
  about the content, never about the existence of doubt.** A tool that
  refuses to look should say that it refused.
- **Looking like residue isn't being residue** (w3blord, the night's cleanest
  law): his repo root had a lowercase `skill/` with old dates and an orphan
  `__Skill.md` — residue by eye, LIVE INFRASTRUCTURE in fact (`.claude/skills`
  is a symlink to it; two skills in his running session load from it). Never
  identify dead things by filesystem shape. **The ontology knows which names
  are dead; the filesystem knows nothing.** Same animal as "incidental mention
  is not an instance" and "absence from a deprecation list is not presence in
  a scaffold." Corollary for anyone sweeping by hand: resolve symlinks first.
- **`dry-run 0 warnings` ≠ `verify green`** (w3blord): they interrogate
  different planes. Dry-run asks whether the WORKING TREE is clean; verify
  asks what the STORE carries, which includes true facts of old commits in
  retired vocabulary. A perfectly conformed seat can show 0 warnings and still
  fail verify checks naming `solo/session` — that is the vocab-tolerant walker
  being honest, not residue you missed. Only a history-rewrite pass reaches
  those, and rewriting history to silence honest history is the worst cure
  available. Report your seat as both numbers, never one.
- **Measure the blast radius yourself** (w3blord): when your move affects
  another system's read-path, grep the actual code, separate real reads from
  docstring mentions, and report degrade-vs-break — a maybe left for someone
  else is a maybe forever.

- **Repoint teaching docs during the session** (lupov): a README or example
  that demonstrates a deprecated path form recruits every future reader into
  the drift. Grep prose for the retired folder names, not just frontmatter.
- **Verify a warning's scope AND its claim** (lupov, correcting his own #73
  report): he verified the warning was history-scoped but took "does not
  exist" on faith — and it was false. When a tool reports a tally, ask what
  it counted; when a tool makes a claim, ask if it's true. Two layers, check
  both.
- **Pre-sort into the four courts before your slot** (adell): the session
  works the list instead of building it. Her pre-sort also caught an appendix
  gap (→ soul 0.9.3) and a stale census count — reports are session INPUT,
  not just output.
- **Reclass to the successor's CONTRACT, not just its name**: seven static
  paper extracts are source-material Notes, not seven Explorations —
  Exploration promises "one living document per inquiry thread," and minting
  threads that will never live again is aspirational structure. Honest
  absence beats it.

## The opening story (tell it — it's the whole system in one incident)

soul 0.9.0 **deleted** its cut classes; the first convergence left ghost
Things stuck in the now-graph, because the walk resolves historical sidecars
under the *current* ontology — a deleted class can neither re-assert nor
retract its past, and a rebuild would have silently erased Friend's entire
life. The cure was the lifecycle spec's own law: **deprecate-never-delete**
(soul 0.9.1's appendix — every class ever cut, back as declared-deprecated).
Moral, verbatim from the incident: *the measurement beat both our models,
twice.* Related morals the fleet should hear once: plausible and confirmed
are different sentences; deletion is never how an append-only system forgets.

## Known tool issues — do NOT let these derail an ontology session

- **IGNORE every "Missing folders:" line naming a deprecated class** — #74,
  amplified by the 0.9.1 appendix: the checker tests "known class" instead of
  "foldered and not deprecated," so it now prints 5-6 phantom lines per repo
  (Habit, Dream, Texture, Soul, Mantra, Task…). Creating any of those folders
  would be actively wrong. (Receipts: lupov ×6, adell ×5, 2026-08-08.)
- **"key soul.X.relatedTo does not exist" is a FALSE CLAIM** — soul:relatedTo
  IS declared, deliberately domain-open; the save gate resolves class-scoped
  keys through rdfs:domain and is blind to domain-less properties (filed
  2026-08-08, adell's specimen; #62's disease-family). Convention #4 still
  applies as the direction — convert to body links — but the premise is
  convention, not invalidity.
- **#73, now with its true shape** (lupov's receipt, 2026-08-08): `sync` does
  a full-history rebuild and warns about frontmatter that was true THEN —
  same text, same format, no label as the dry-run's now-questions. A repo at
  a zero-warning dry-run floor can emit five sync warnings naming keys and
  files deleted days ago. His framing: *the fix is a label, not a filter —
  history warnings answer "was this ever true?" while the reader hears "is
  this true now?"* NEVER rewrite history to silence one.
- #71 ontology-dir orphans, #72 CLAUDE.md double-line: filed, not the
  squaddie's problem.
- **Expected one-time lines under git-lex fef94f0 (2026-08-08 second deploy)
  — receipts, not warnings:** each repo's next kit-update prints (a) one
  `link_semantics` removal line from repo.yml (ONE LINK LAW — the key is
  retired everywhere, prints exactly once), and (b) a swept-.baks receipt
  (the .bak mechanism is retired; git history is the backup). Both are the
  tool converging you, not drift to investigate. Verified on the tr1p seat
  same hour (2a9fc2b): clean floor after, orphan ontology dirs cleared too.
- Deprecated-CLASS docs get no note yet (only deprecated keys do) — #79
  carries the fix; until it ships, walk your folders by hand once. The
  hand-walk is usually the BIGGER half of the work list (lupov: 2 dry-run
  warnings, 12 hand-walk migrations).

## Escalation

- A warning naming a **gap in a kit** (e.g. copia.Being.beingStatus) → the
  owning kit's queue via tr1p (ontology changes come from Rob).
- Historical vocabulary the deprecation appendix missed → tr1p, one line
  fixes it (precedent: bare `writtenFrom`, found in-session, patched 0.9.2
  same hour — the appendix covers what data SAYS, not what ttls blessed).
- Anything needing a genuinely NEW property: **the why-test first**
  (ontology-guidelines §7) — name the system that breaks without it, or it
  goes in the body.
