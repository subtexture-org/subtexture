# copia-up first-run hang — known bug + workaround

**Status:** OPEN. Real, reproducible, non-blocking. Filed Day 37 (earth 2026-06-07).
**Symptom (Rob):** *"that up script doesn't work the first time ever."*

## What happens

`copia-up restart` (or `up`) prints:

```
Starting CoPIA stack
  ⚠ starting clxbox uvicorn (this may take 5-10s to load Flux Klein)...
```

…and then **stalls there.** The remote Flux backend (`:8800`) and the SSH tunnel
*do* come up, but the script never reaches `start_server` / `start_observer`, so
**copia-server and copia-observer never start.** A second `copia-up` run completes
clean (because the slow remote step is already up and gets skipped).

The `up()` sequence is linear (copia-up:210-214):
`start_remote_uvicorn → start_tunnel → start_server → start_observer`.
The wedge is in or just after `start_remote_uvicorn`.

## What it is NOT (ruled out, verified live)

I first blamed `remote_uvicorn_up()` (the `ss -ltn | grep ':8800 '` check) and
swapped it for a curl-the-health-endpoint check. **Wrong** — tested both against
the live backend:

- old `ss` check: **PASSES** (correctly detects the backend)
- my curl-on-remote check: **FAILS** (curl on clxbox can't hit its own :8800 that
  way, or curl absent)

So the `ss` check is fine and was reverted. The 30s wait-loop is NOT the cause —
it would clear immediately. (Lesson: I asserted the cause before verifying; caught
it by testing before trusting. See memory `feedback_stale_store_read_as_current`.)

## Most likely actual cause (unconfirmed — needs a trace)

The hang is probably an **ssh launch line blocking despite backgrounding** — either:
- `start_remote_uvicorn`'s `ssh -n "$RENDER_HOST" "... nohup ... & disown"` (copia-up:66)
  not fully detaching (a prior 2026-06-07 fix addressed the EOF-channel hang; a
  residual path may remain), or
- `start_tunnel`'s `ssh -fN -L ...` (copia-up:103) blocking.

**To diagnose next session:** run `bash -x scripts/copia-up up 2>&1 | tee /tmp/up-trace.log`
on a cold start and watch exactly which line stops emitting. Do it deliberately,
NOT mid-conversation (each attempt bounces the live stack).

## Workaround (reliable, used Day 37)

The slow part (remote Flux on clxbox) is the only thing that's flaky to bring up.
Once it's healthy, start the two local services directly — they always work:

```bash
cd /Users/rob/repos/shoresinger/copia
PY="$PWD/.venv/bin/python"
# (remote uvicorn + tunnel: bring up via copia-up, or leave running between sessions)
nohup "$PY" scripts/copia-server.py --port 8788 >> .copia-server.log 2>&1 &
nohup "$PY" ./scripts/copia-observer --interval 12 --window 6 >> .observer.log 2>&1 &
```

Or simply: **run `copia-up` twice** — the second pass skips the wedged remote step
and finishes starting server + observer.

## Related

- The transcript-watcher fix shipped same day (find_latest_transcript now ranks by
  embedded conversation-timestamp, not file mtime) — that was the *real* bug behind
  the observer narrating a stale session. See `copia-observer:_last_activity`.
