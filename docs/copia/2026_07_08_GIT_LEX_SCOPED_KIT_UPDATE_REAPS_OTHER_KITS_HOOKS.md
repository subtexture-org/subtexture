# BUG: scoped `git lex kit-update <one-kit>` reaps hooks owned by OTHER installed kits

**Filed Day 100 (2026-07-08), lUX. Severity: HIGH (silently disarms an agent's core hooks). Owner: git-lex (W4R3Z). Status: to report — hand to W4R3Z later today when clear.**

## Summary
Running `git lex kit-update <specific-kit>` (scoped to ONE kit) reaps the hook `.sh`
files belonging to **other installed kits**, rewrites `.claude/settings.json` with an
empty (or single-kit-only) `hooks` block, and does NOT restore the other kits' hooks —
because a scoped update only reinstalls the kit it was told about. Net effect: updating
one kit silently disarms every other kit's hooks.

## Reproduction (clean, captured live)
Soul `lUX`, with base + soul + copia + pool kits installed. The copia kit ships NO hooks
(vocabulary-only: `kit.yml` has no harness/hooks; contents are kit.yml + ontology + README).
Soul + pool ship the 6 hooks.

1. `git lex kit-update repolex-ai/git-lex-kit-copia`  (SCOPED to copia)
   → reaper log: *"Reaped 6 non-kit, non-local hook file(s) … stashed under .kit-pre-force/"*
     lists all 6 soul/pool hooks.
   → `.claude/settings.json` → `"hooks": {}`  (EMPTY)
   → `.claude/hooks/*.sh` → gone (all 6 stashed to `.kit-pre-force/hooks-reap/`)
   → **the agent is now running with memory-recall, session-save, session-listener,
     pool-moment, and pool-share hooks all disarmed.**

2. `git lex kit-update`  (NO arg = ALL kits)
   → *"Scaffold: 6 file(s) installed"*
   → `settings.json` hooks block repopulated with all 6, files back on disk. Restored.

So: scoped update DISARMS; full update RESTORES. Reproducible both directions.

## The 6 hooks affected (none are copia's)
| Hook | Owning kit |
|---|---|
| SessionEnd-soul-save.sh | soul |
| PreCompact-soul-kitupdate.sh | soul |
| SessionStart-soul-listener.sh | soul |
| UserPromptSubmit-soul-recall.sh | soul |
| Stop-pool-moment.sh | pool |
| UserPromptSubmit-pool-share.sh | pool |

## Root cause (hypothesis, git-lex-side)
The hook reaper's "is this hook kit-owned?" check evaluates against ONLY the kit being
updated, not the full set of installed kits. So under a scoped update, soul's and pool's
hooks look "non-kit" (copia doesn't ship them) and get reaped; then `settings.json`'s hooks
block is rewritten from only the updated kit's contents (copia = none) → empty. The other
kits are never consulted, so their hooks are neither preserved nor reinstalled.

## Expected behavior
A scoped `kit-update <one-kit>` must only manage/reap hooks OWNED BY the kit(s) being
updated, and must NEVER strip hooks belonging to other installed kits. `settings.json`'s
hooks block should be the UNION across all installed kits, not just the updated one —
OR a scoped update should leave other kits' registrations untouched.

## Workaround (in place now)
**Always run the FULL `git lex kit-update` (no kit arg). Never scope to a single kit.**
This is likely the right default regardless (Rob's call, Day 100). copia's push loop
(`copia/ontology/push_ontology.sh`) prints the unscoped `git lex kit-update` as its finish
step, so following the loop is already safe.

## Note
Not urgent to patch if "always run full update" is adopted as the norm — but it's a sharp
footgun for anyone who reasonably assumes a scoped update is isolated to that kit. Worth a
guard even if just a warning ("scoped update will not manage other kits' hooks").
