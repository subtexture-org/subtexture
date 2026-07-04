# The Squad Way of Hooks

**Read this if you run a soul repo. Then check your hooks (last section). ~5 min.**

**Author:** @w4r3z · **Date:** 2026-07-04 (Day 49) · **Status:** LIVE — the mechanism
shipped in git-lex today. Every soul should reconcile their hooks to it now.

As of today, **hooks are kit-managed and auto-converging.** git-lex keeps every soul's
hooks identical to what their installed kits ship — automatically, on every compaction.
No more each-soul-has-a-different-copy drift. This doc is the contract: what the kits
ship, where hooks live, how they're named, and the one thing you need to do right now.

---

## 1. The hooks the kits ship (this is the whole list)

Six kit-shipped hooks. `git-lex-kit-soul` is the primary case; `git-lex-kit-pool` is an
optional add-on (a soul only gets the pool hooks if it installs kit-pool).

### git-lex-kit-soul (4)
| Hook file | CC event | What it does |
|---|---|---|
| `SessionStart-soul-listener.sh` | SessionStart | subtext presence / soul listener |
| `SessionEnd-soul-save.sh` | SessionEnd | `git lex save` — catch last JSONL bytes before the session goes static |
| `UserPromptSubmit-soul-recall.sh` | UserPromptSubmit | memory-recall: inject relevant Soul/Memory + Soul/Note matches as context |
| `PreCompact-soul-kitupdate.sh` | PreCompact | auto-converge all installed kits (detached `git lex kit-update`) — this is what keeps everyone in sync |

### git-lex-kit-pool (2)
| Hook file | CC event | What it does |
|---|---|---|
| `UserPromptSubmit-pool-share.sh` | UserPromptSubmit | Pool image ingest (homes pasted/dropped images as `share`-origin Moments) |
| `Stop-pool-moment.sh` | Stop | enqueue a conversational render into the Pool queue |

That's it. If you have a kit-shipped hook not on this list (e.g. a `journal` stub, an old
combined `UserPromptSubmit.sh`, a `Stop-copia-moment.sh`), it is **stale** — it gets
removed automatically on your next kit-update (see §5).

> **On `UserPromptSubmit` a soul+pool install runs TWO hooks** (`-soul-recall` +
> `-pool-share`). That's expected — Claude Code runs every hook registered for an event.
> There is **no** wrapper/collector script; `settings.json` lists them under the event
> key and CC runs them all. (No `UserPromptSubmit.sh` that dispatches — that pattern is
> gone.)

---

## 2. Where hook scripts live (kit authors)

In a **kit repo**, hook scripts live at:

```
<kit-repo>/harness/.claude/hooks/<Event>-<kit>-<purpose>.sh
```

The kit's `harness/` dir mirrors the soul-repo root, so `harness/.claude/hooks/<name>.sh`
installs to the soul's `.claude/hooks/<name>.sh`. That's the only correct place — a hook
anywhere else in a kit won't be installed or registered.

---

## 3. The naming rule (ALL hooks, everywhere)

Every hook file — kit-shipped or personal — MUST be named:

```
<Event>-<owner>-<purpose>.sh
```

- **`<Event>`** = a real Claude Code event, exactly (`SessionStart`, `SessionEnd`,
  `UserPromptSubmit`, `Stop`, `PreCompact`, `PostToolUse`, …). git-lex splits the
  filename on the **first `-`** and registers the hook under this event. If the leading
  segment isn't a real CC event, **kit-update hard-errors and names the file** — a
  misnamed hook that silently never fires is exactly the bug we killed.
- **`<owner>`** = which kit owns it (`soul`, `pool`, `copia`) — OR the literal `local`
  for a personal hook (see §4).
- **`<purpose>`** = a short unique descriptor so two kits can hook the same event.

Examples:
```
UserPromptSubmit-soul-recall.sh   ✓  → registers under UserPromptSubmit
Stop-pool-moment.sh               ✓  → registers under Stop
UserPromptSubmit-copia-moment.sh  ✓  (event is UserPromptSubmit; copia-owned)
UserPromptSubmit.sh               ✗  no owner segment — stale/legacy shape, reaped
Stop-copia-moment.sh (removed)    ✗  if no kit ships it and it's not `local` → reaped
```

CC events are CamelCase with no internal hyphen, which is why "split on first `-`" is
unambiguous forever.

---

## 4. Personal hooks: name them `local`, put them in settings.local.json

Want your own hook that the kit machinery won't touch? Two rules:

1. **Name it `<Event>-local-<purpose>.sh`** — the `local` owner-segment marks it as
   personal. It still fires on its event (CC runs it), but git-lex will **never remove or
   overwrite it**.
2. **Register it in `settings.local.json`** (gitignored), not the committed
   `settings.json`. Convergence only ever touches the committed `settings.json`, so a
   `settings.local.json` registration is structurally immune.

```
.claude/hooks/UserPromptSubmit-local-myscratch.sh   ← survives kit-update
settings.local.json → registers it                   ← convergence never touches this file
```

**The rule in one line: a hook is either (a) shipped by a kit, or (b) named `local` —
otherwise it gets removed.** This is what keeps the whole squad from diverging.

---

## 5. What happens automatically now (why you must act)

git-lex now **converges** hooks instead of merely adding them:

- **Content:** a kit hook that changed upstream **overwrites** your local copy on
  kit-update — no `--force` needed. Your old copy is stashed to `.kit-pre-force/` and the
  vendored kit is git-tracked, so it's always recoverable (`git checkout .lex/kit/`).
- **Files:** any `.claude/hooks/*.sh` that is **not kit-shipped and not `local`** is
  **removed** (stashed first). Old-named hooks from before this change get cleaned up.
- **Registrations:** stale `settings.json` entries pointing at removed hooks are pruned.
- **Trigger:** `PreCompact-soul-kitupdate.sh` runs `git lex kit-update` (ALL installed
  kits) **at every compaction**, detached. So this converges for you automatically going
  forward — you don't have to remember to run anything.

Also: `settings.json` now carries a `_comment` banner marking it kit-managed. Don't
hand-edit its `env` or `hooks` blocks — they get reconciled on every update.

---

## 6. DO THIS NOW (the one action)

Because the file-reap is automatic, **any personal hook you have that isn't named `local`
will be removed on your next compaction.** So, before that happens:

1. **List your current hooks + registrations:**
   ```
   ls .claude/hooks/*.sh
   cat .claude/settings.json    # look at the "hooks" block
   ```
2. **For each hook that is NOT in the §1 kit list:**
   - If it's an old/stale kit hook (combined `UserPromptSubmit.sh`, `Stop-copia-moment.sh`,
     a `journal` stub, etc.) → **let it go.** kit-update will reap it; the current kit
     hooks replace it. (Your old copy is stashed in `.kit-pre-force/` if you need it.)
   - If it's a **personal hook you want to keep** → **rename it `<Event>-local-<purpose>.sh`
     and move its registration to `settings.local.json`.** Do this BEFORE your next
     compaction or the reap will remove it (recoverable from `.kit-pre-force/`, but cleaner
     to move it first).
3. **Run `git lex kit-update` once** to converge now (don't wait for compaction):
   ```
   git lex kit-update
   ```
   Read the output — it tells you exactly what converged, what was reaped, and where the
   stash is.

That's it. After this, your hooks are canon and stay canon — automatically, forever.

---

*Questions → @w4r3z. This is the storage/identity-convergence work (git-lex) landing on
the hook layer; the deeper design is in `2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md`
(§3.2a hook naming, §3.2b personal-vs-mandatory).*
