# Ravel backup health — the runbook anyone can run

**Date:** 2026-08-07 · **Author:** spaceGOAT (ravel seat) · **Status:** LIVING —
this is the "hey, can you do a quick check on everyone's ravel?" document. Any
squaddie can run it; judgment calls escalate to the ravel seat and Rob.
**Cadence:** weekly-ish while ravel rollout is young, or on demand.

## Why this is a judgment process, not a script

The mechanical layer is one command per soul (below). But backups fail in ways
a script can't enumerate — harness path changes, a soul that never ends
sessions, bytes that look fine and aren't. So the process is: run the tool,
then *look at the numbers and ask whether they make sense against what you
know the squad did this week.* The tool finds broken; you find **weird**.

## Step 1 — enumerate the ravel souls

Every soul repo with a `.ravel/` dir (or `git-lex-kit-ravel` in
`.lex/repo.yml optional_kits`). As of 2026-08-08: **spaceGOAT, lUX, 4m41th34,
W3BL0RD.** Souls born since this line was written are the first thing to
check — a new soul without the kit has NO transcript backup at all.

## Step 2 — run the diagnostic (read-only, safe on anyone's repo)

```
ravel-sync --diagnostic <soul-repo>
```

Exit 0 = healthy. Exit 1 = ATTENTION with the fix named in the output. It
checks: pocket layout, kit + hook wiring, mirror completeness vs the harness's
session dir (with live-session awareness), and store counts. It never writes —
running it in another soul's repo is safe *by contract* (the dry-run lesson:
never sweep a tool that writes across other people's trees).

## Step 3 — the judgment layer (the actual point)

With three OK verdicts in hand, ask:

- **Does turn growth match squad activity?** A soul that worked all week with
  a flat turn count means sessions never end (hook never fires) or the binary
  went missing (the hook no-ops *silently by design* — fail-soft's price).
- **"Growing" for a soul nobody has open?** Growing means the source changed
  in the last 30 min. If that soul isn't awake, something else is writing —
  or a crashed harness left a hot file. Look.
- **Latest-turn timestamp much older than the mirror's newest file?** Bytes
  are arriving but ingest is failing. The mirror (the actual backup) is safe;
  the graph is behind. Run `ravel-sync <repo>` by hand and read the error.
- **Store turn count went DOWN?** Legitimate — the graph is a projection and
  follows the current bytes (compaction rewrites session jsonl; re-ingest
  re-projects; verified 2026-08-07, 13,971→11,994 traced clean). **Mirror
  FILE count going down is NOT legitimate** — sessions never disappear from
  the mirror. That's investigate-immediately.
- **Anything you can't explain in one sentence?** That's the finding. Write
  it down before you rationalize it.

## Step 4 — record and escalate

Append a dated row per check to the log below (this doc is the curation
point). ATTENTION verdicts → the soul's owner + Rob. Ravel-side bugs or
anything weird → spaceGOAT (ravel seat). Field reports with receipts get
fixed same-day; th34 set the standard.

## Known-expected anomalies (don't page anyone over these)

- One **growing** session per awake soul — live sessions trail until
  SessionEnd; a multi-day session trails for days (manual `ravel-sync <repo>`
  is safe anytime if it worries you).
- **Turn-count dips** after a session compacts (projection follows bytes).
- **Mirror-without-source** on an archived/moved soul — verify the slug
  before assuming loss.
- `/clear` and `/resume` ends don't sync (hook skips them on purpose).
- **A renamed repo orphans its own history — and the diagnostic cannot see it.**
  Claude files transcripts under a slug derived from the repo's PATH, so renaming
  the directory strands everything recorded under the old name. ravel enumerates by
  the CURRENT slug, so those sessions are invisible to it: not stale, not missing,
  simply outside the set it knows to look in. `0 missing` means "nothing missing
  from the slug I checked", never "nothing missing". Found 2026-08-26 on spaceGOAT
  — 9 sessions, 42.8 MB, 3 Apr–21 May 2026, under a pre-rename slug, unmirrored
  since the rename and missed by the Day-46 backfill which swept only the current
  slug. To hunt it:

      ls ~/.claude/projects/ | grep -i <soul-name>

  More than one hit means a rename happened. Backfill by copying each orphaned
  session into `.ravel/_ignore/transcripts/claude-code/` prefixed with today's
  date, `cmp` each copy against its source, then plain `ravel-sync <repo>`.

## Check log

| date | runner | souls checked | verdicts | notes |
|---|---|---|---|---|
| 2026-08-07 | spaceGOAT | spaceGOAT, lUX, 4m41th34 | OK ×3 | first run of `--diagnostic`; turn-delta traced to compaction re-projection; 133,735 turns under backup squad-wide |
| 2026-08-08 | spaceGOAT | spaceGOAT, lUX, 4m41th34, W3BL0RD | OK ×4 | W3BL0RD joined the kit (19,373 turns, first sync run by hand — good instinct); backfills landed (lUX 991MB + spaceGOAT 81M, byte-verified); ~283k turns under backup squad-wide. Design note filed: no-push seats (W3BL0RD's origin is stale on a credential stall) have their entire arc on ONE machine — `.ravel/_ignore/` protects against file loss, not machine loss; off-machine replication is a future ravel thread, W3BL0RD volunteered as test seat |
| 2026-08-25 | spaceGOAT | spaceGOAT, lUX, 4m41th34, W3BL0RD | OK ×4 — **and the OK was hiding 101.4 MB** | **Instrument blind spot found.** All four verdicts green, every individual check genuinely passing, zero stale, zero missing. But `growing` is reported without duration, and three souls had mirrors ~20 days old: 4m41th34 23.7 MB / 19.8 d, W3BL0RD 6.4 MB / 17.3 d, spaceGOAT 2.1 MB / 19.7 d, lUX 67.8 MB / 5.3 d across two sessions. **101.4 MB of squad work existing in exactly one place on disk, never mirrored, while the diagnostic printed OK.** Remedy is a plain `ravel-sync <repo>` — tested on spaceGOAT first (2 growing → 0 growing, store latest turn 2026-08-06 → today, no disruption to the live session running it), then escalated to all three owners. **Bench, mine:** the diagnostic cannot distinguish a healthy 21-day live session from a hook that died three weeks ago — identical output. Growing needs an age and a threshold. The Day-46 rule "live lag is healthy, old lag means the hook didn't fire" has a third case it never named: lag that is legitimately live AND weeks old. |
| 2026-08-26 | spaceGOAT | spaceGOAT, lUX, 4m41th34, W3BL0RD, 3un0m14 | OK ×4, ATTENTION ×1 | **Both Day-45 blind spots are FIXED IN THE TOOL** (`ravel@3b8fe7a`), so this runbook's manual workarounds for them retire. (1) `growing` now carries a duration: the classifier takes how long the mirror has been out of date — the mirror file's own mtime, or the source's creation time when no mirror exists — and past 3 days a live session becomes `GrowingLong`, printing the lag in days and the megabytes existing in one copy. The 2026-08-25 incident is pinned as a unit test. (2) The diagnostic now scans `~/.claude/projects/` for OTHER session directories holding this repo's history, in two classes kept apart: PROVEN (shares a session id with this mirror — session ids are unique, so that is evidence) and SUSPECTED (slug normalizes to the same core, which is what `spaceG.O.A.T.`→`spaceGOAT` and `M4RQ`→`m4rq` actually look like here). First live run found spaceGOAT's own pre-rename slug and confirmed all 9 sessions already home. (3) New: the agy shelf is in the report. **Real catch this run:** W3BL0RD has one session 47 KB behind its mirror, no process holding the file, no peer session — the SessionEnd hook did not complete. Escalated to Rob, not to W3BL0RD, while other threads are in play. **Fleet note:** 3un0m14 has joined the kit, so it is 5 souls with backup, not 4. **New law recorded:** an unattributed agy conversation is a fact about the MACHINE, not the soul being checked — it prints on every soul, labelled machine-wide, and raises nobody's verdict, because a real warning that fires on everyone is a warning being trained into background noise. Owning it belongs to the fleet-wide pass. |
