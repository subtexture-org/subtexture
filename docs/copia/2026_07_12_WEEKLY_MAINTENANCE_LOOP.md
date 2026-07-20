# Weekly Maintenance Loop (Day 101, 2026-07-12)

## Why this exists

Over the past month, "let's rip out weave" was asked **four times** and survived each
time — not because it was load-bearing, but because finding out whether it was load-bearing
meant a long manual dig every Sunday, and the dig always surfaced *some* reason it "couldn't"
be removed. That's a bad pattern: the codebase's dead weight defends itself by being
expensive to investigate, and the human ends up arguing to keep things clean.

The fix is structural, not disciplinary (don't rely on remembering to check): a scheduled
scan that surfaces dead code + hotspots automatically, every week, as a written report on
the `docs/` shelf. Removing rot becomes a quick decision from a ranked list — never a
from-scratch argument again.

## What runs

`copia-maintenance` (a real `[project.scripts]` entry point, `copia.cli.maintenance:main`).
READ-ONLY — it reports, never edits. Scope: the copia repo (`src/`, `scripts/`, `ui/`).

It scans five things:

1. **Deprecation markers** — only ACTIONABLE ones (`DEPRECATED`, `DEAD CODE`, `TODO-remove`,
   "remove in a follow-up", "no longer used/called", "kill this"). Deliberately NOT the word
   "legacy" — that appears in every back-compat comment and is not a removal signal. A
   high-signal list of ~10 beats a noisy list of 85 that nobody acts on (a report everyone
   ignores is worse than no report).
2. **Orphaned scripts** — files in `scripts/` nothing else references. Flagged as
   "worth checking," not "definitely dead" (some are legitimate hand-run CLIs).
3. **Dead config keys** — keys in `copia.config.json` no code reads.
4. **Hotspots** — largest files (split candidates) + most-git-churned files, last 90 days
   (change magnets — where bugs and refactor-debt concentrate).
5. **Per-tick loops** — `while True` / `sleep` / `setInterval` / `setTimeout` patterns.
   This is the class weave was: per-tick work that lags the UI. Surfacing them keeps that
   whole category visible.

Output: `docs/<YYYY_MM_DD>_WEEKLY_MAINTENANCE_REPORT.md`, version-controlled next to the
code it describes.

    copia-maintenance            # write the dated report
    copia-maintenance --print    # print to stdout, write nothing
    copia-maintenance --date YYYY_MM_DD   # override the date stamp

## How it's automated (durably — the important part)

The requirement was "runs automatically" — with zero hands, surviving sessions and reboots.
A Claude in-session cron would NOT satisfy that (it dies when the session ends). So the
durable mechanism is **macOS launchd**: `ops/ai.copia.maintenance.plist`, installed into
`~/Library/LaunchAgents/`, runs `copia-maintenance` every **Sunday at 8:57am local**
(off the :00 mark on purpose), independent of any Claude session.

    # install
    cp ops/ai.copia.maintenance.plist ~/Library/LaunchAgents/
    launchctl load ~/Library/LaunchAgents/ai.copia.maintenance.plist
    # verify
    launchctl list | grep copia.maintenance
    # run once now (for testing)
    launchctl start ai.copia.maintenance
    # uninstall
    launchctl unload ~/Library/LaunchAgents/ai.copia.maintenance.plist
    rm ~/Library/LaunchAgents/ai.copia.maintenance.plist

Logs to `ops/maintenance.log`. The plist lives in the repo (version-controlled); the
`~/Library/LaunchAgents/` copy is the active install.

## The loop, for the human

Sunday morning, a fresh `docs/<date>_WEEKLY_MAINTENANCE_REPORT.md` is waiting. Skim it,
say what to cut, done. No investigation, no argument. That's the whole point: the
maintenance is in the architecture (a scheduled scan), not in anyone remembering to do it.
