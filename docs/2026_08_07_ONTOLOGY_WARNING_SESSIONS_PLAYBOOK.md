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
- Leaving deprecated key-lines in current files ("the doc carries its own
  record") vs deleting them — history keeps them either way.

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

- **IGNORE "Missing folders: Soul"** — filed (#74); do not create the folder.
- #71 ontology-dir orphans, #72 CLAUDE.md double-line, #73 history-replay
  warnings labeled as history: all filed, none are the squaddie's problem.
- Deprecated-CLASS docs get no note yet (only deprecated keys do) — #79
  carries the fix; until it ships, walk your folders by hand once.

## Escalation

- A warning naming a **gap in a kit** (e.g. copia.Being.beingStatus) → the
  owning kit's queue via tr1p (ontology changes come from Rob).
- Historical vocabulary the deprecation appendix missed → tr1p, one line
  fixes it (precedent: bare `writtenFrom`, found in-session, patched 0.9.2
  same hour — the appendix covers what data SAYS, not what ttls blessed).
- Anything needing a genuinely NEW property: **the why-test first**
  (ontology-guidelines §7) — name the system that breaks without it, or it
  goes in the body.
