# NOTE (park) — settings.json should ship with all options + defaults visible

**Raised by Rob, Day 48 (2026-07-03). Park; fold into the convergence work.**

## The idea

A git-lex soul repo's `.claude/settings.json` should be scaffolded at init with the
**full set of available Claude Code options, defaults set explicitly** — so a future
user can see what's tunable *without a research project*. Self-documenting config.

Concrete first instance: `"disableAllHooks": false` — the global hooks kill-switch
exists but is invisible unless you know to look. Ship it set to `false` at init so
its existence + default are discoverable in the file itself.

## Why this fits the convergence design (not a one-off)

- The identity/kit-convergence spec (2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md)
  already makes settings.json a **converged file** — git-lex writes/reconciles the
  `env` block and the `hooks` block. Adding a "defaults scaffold" is the same
  machinery: converge a known set of keys to their documented defaults, leave
  user-overridden values alone (the archive protects anything replaced).
- It's the config-legibility twin of the ontology-in-the-kit convention: "the system
  should explain what it offers, in-place, so nobody has to go read source."

## Open questions (for when we pick this up)

1. WHICH options to scaffold? The full CC settings surface is large and evolves.
   Candidate: a curated set git-lex knows about (hooks/env/disableAllHooks/…), not
   an attempt to mirror every CC key (that would rot as CC adds keys — the same
   allowlist-maintenance cost as CC_HOOK_EVENTS).
2. Comments-in-JSON problem: JSON has no comments, so "what does this option do" can't
   live inline. Options: a sibling `settings.README.md`, or JSON5/JSONC if CC accepts
   it, or a `git lex config --explain` command. Leaning: a generated companion doc.
3. Convergence interaction: a scaffolded default must NOT clobber a user's explicit
   value on re-converge. The default is written only if the key is ABSENT; present =
   user owns it. (Same rule as the email-clobber guard already in setup_substrate_claude.)

## Where it lands

Fold into the convergent kit-update build (identity spec §3.2/§3.3) as a "defaults
scaffold" pass, OR a standalone `git lex config-scaffold`. Decide at build time.
Not urgent; note so it's not lost.
