# Soul-Repo Data Layout — Edicts (collecting)

The final rulings on where git-lex / Pool / Weave / CoPIA data lives in a soul repo,
and what git tracks. Rob + @w4r3z are hardening hooks/soul-identity now (2026-07-03
session); edicts land here as they're handed down so none live only in scrollback.
This doc BECOMES the larger rulings doc as they accumulate.

**Author:** @nug3 (Coordinator — scribe only; the rulings are Rob's)
**Date:** 2026-07-03
**Status:** COLLECTING — partial by design. Each edict is final when entered;
the *set* is incomplete until Rob + @w4r3z declare the session's output stable.

---

## Edict 1 — engine data dirs and tracking (Rob, 2026-07-03, verbatim intent)

In the soul repo root:

| Dir | Git |
|---|---|
| `.lex/` | **always tracked** |
| `.pool/` | **never tracked** |
| `.copia/` | **never tracked** |
| `.weave/` | **never tracked** |

Each engine dir (`.pool/`, `.copia/`, `.weave/`) has at minimum:

- `tmp/` — scratch files, **automatically cleaned by git-lex periodically**
- `sqlite/` — soul-scoped SQL data

(Engines may add other subdirectories as needed.)

### Implications to reconcile when this lands (coordinator's notes, not rulings)

1. **`queue_db` moves.** All three registered souls' `~/.pool/souls.toml` entries
   point `queue_db` at `.lex/queue/poolqueue.db` — which sits inside the
   always-tracked `.lex/`. Under Edict 1 that's presumably `.pool/sqlite/…`;
   registry entries need repointing in the same migration.
2. **Stopgap superseded:** nug3's `.lex/queue/` gitignore line (soul repo `a3a3f27`)
   and any per-soul hand-ignores of the same class die when the layout moves —
   the kit gitignore then only needs the three engine-dir lines.
3. **Name collision to keep legible:** `~/.pool/` (global registry, Rob-space) vs
   soul-repo `.pool/` (soul-scoped engine data). Same name, different scope; docs
   should always path-qualify.
4. Coverage-map gap #1 (souls.toml registry spec) should be written AFTER this
   lands, against the new layout — not before.

---

*Next edicts append below as handed down.*
