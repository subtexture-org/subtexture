# Dotdir `_ignore/` Pocket — stack-wide layout law

**Ruled:** Rob, 2026-08-05 (in-channel with W4R3Z; briefed to spaceGOAT same day)
**Status:** stamped; no open items (§6 resolved same day)

## 1. The law

Every tool in the stack keeps its per-repo state in one visible root dotdir
(`.lex/`, `.pan/`, `.ravel/`, `.copia/`). Inside that dotdir:

- **`_ignore/` is the machine-local pocket** — gitignored, never committed,
  always rebuildable-or-relocatable state (graph stores, indexes, caches,
  transcript mirrors).
- **Everything else in the dotdir is committable** — config, extraction
  sidecars, anything that belongs in the shared record
  (e.g. `.ravel/config/config.yml`, `.lex/extract/`).

One sentence a squaddie can hold: *in any tool's dotdir, `_ignore/` is
machine-local; everything else is committed.*

Why `_ignore`: the name literally states its git status, and the underscore
sorts it to the top of the dotdir in file browsers — visibly "special."
Why not `.git/<tool>/`: nothing in `.git/` is ever committed (it *is* the
repository), the engines are standalone tools that can't assume a `.git/`
exists at all, and `.pool`-class dirs hold original (authority) data that
must not read as "dies with the clone."

## 2. Layout after adoption

```
.lex/_ignore/oxigraph     ← graph store (moves from .git/lex/oxigraph)
.lex/extract/             ← committed, unchanged (history substrate)
.lex/repo.yml             ← committed, unchanged

.pan/_ignore/oxigraph     ← Pan adopts while young

.ravel/_ignore/…          ← spaceGOAT owns the migration (store + transcripts)
.ravel/config/config.yml  ← becomes committable

.copia/_ignore/…          ← on the owner's timeline

.pool/                    ← UNTOUCHED. Whole-dir ignore stays until the Pool
                            conversion. (Rob: "don't mess with pool at all,
                            it's hanging on by a thread.")
```

## 3. Genesis safety

The law moves **only never-committed state**. No committed path changes
anywhere — `.lex/extract/` and `.lex/repo.yml` stay where every genesis
commit already has them. No history rewrite, no dual-path history reader,
soulId/genesis untouched fleet-wide. (A `commit/` sibling label was
considered and rejected for exactly this reason: relocating committed paths
would either rewrite genesis or force a permanent two-era reader.)

## 4. Standalone clause (Pan, and every engine)

**One layout, no modes.** A free-standing engine (Pan as a standalone media
server, no git repo anywhere) uses the identical `_ignore/` layout. The
engine never detects or branches on the presence of git — that would bake
git-awareness into the engine, which is the exact mistake this stack keeps
refusing. The *name* carries git meaning; only the git-side adapter
(git-lex's managed ignore block) ever interprets it. Standalone, the pocket
is inert and harmless.

## 5. Managed gitignore block — layout-aware convergence (git-lex side)

git-lex's kit-update converges the managed ignore entries. The flip from
whole-dir (`.ravel/`) to pocket (`.ravel/_ignore/`) is **gated per-repo on
the actual layout**: the narrow entry is emitted only when no legacy
machine-local paths exist outside the pocket in that dir; otherwise the
whole-dir entry is retained.

This kills the sequencing hazard spaceGOAT flagged (the th34-82fe1d7 failure
mode, inverted): if the block flipped before an engine physically moved its
data, existing stores — including files over GitHub's 100MB reject
threshold — would become committable and the next `git lex save` would
sweep them in. With the layout-aware gate, each engine's data migration is
itself the trigger; the flip lands automatically on the next kit-update
after the move. Both-shapes window, never a flag day.

Owner map: git-lex emitter + pin tests — W4R3Z. Ravel data migration
(3 live installs) — spaceGOAT. Pan — adopts at build. Copia — owner's
timeline. Pool — nothing.

## 6. Ravel transcript path — RESOLVED

Rob stamped (2026-08-05, in-channel): **`.ravel/_ignore/transcripts/claude-code/`**
— the two-level `transcripts/<dialect>/` shape, preserving the earlier
open-door-for-other-harnesses ruling. (The flat
`claude-code-transcripts/` sketch is retired.) spaceGOAT owns the ravel
constants and the three live-install migrations.
