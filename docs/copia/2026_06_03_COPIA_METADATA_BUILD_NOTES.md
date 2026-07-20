# CoPIA Metadata — Build Notes (what lUX built while Rob was out)

**Date:** 2026-06-03 (soul day 26)
**Context:** Rob stepped out ~2h, trusted lUX to build the spec'd system solo. This is the
hand-back: what got built, what's verified, what needs you.

The spec is `2026_06_03_COPIA_METADATA_SPEC.md` (settled, every decision yours). This doc is
the *implementation* report.

---

## TL;DR — it's built and tested; one restart needed

All the spec's deliverables are built, and the review round-trip is **verified against real files
with the CID-safety proven** (pixels never altered). The corpus migration ran on the full ~5,100
renders. The one thing left for you: **`copia-up restart`** to relaunch the live server+observer
from the venv (they're still on the old Pillow-less python). Then: look at it with me, do the first
real review together.

---

## What got built (files)

| File | What |
|---|---|
| `scripts/copia_meta.py` | **the core.** read/write copia: metadata. CID-gated, Pillow+stdlib, zero copia-internal deps (drops anywhere when we consolidate). Legacy `mflux:`→`copia:` read aliases. |
| `scripts/copia_migrate.py` | CID-gated corpus migrator. `scan` / `test N` / `run --in-place`. |
| `scripts/copia-review` | **conversational review** — review a render by path from the chat. |
| `scripts/copia-stats` | analysis over the whole corpus (overview/picks/steer/loras/byhour). |
| `scripts/copia-observer` | now keeps + writes provenance per render (was discarding it). |
| `scripts/copia-server.py` | review endpoints rewritten onto copia_meta (old JSON-blob gone). |
| `copia.html` | receipt panel now shows + edits the review (Human side editable). |
| `scripts/copia-up` | launches server+observer from `.venv/bin/python`. |
| `copia.config.json` | added `pairing: {familiar, human}`. |

## The review model (final, as we landed it)

Dual-authored, flat, role-based — *shaping the appearance together*, not rating art:

```
copia:HumanPreferenceFlag / FamiliarPreferenceFlag   pick | reject   (rare, "this one's special")
copia:HumanPreferenceAt   / FamiliarPreferenceAt     ISO ts          (recency = attractor strength)
copia:HumanSteerToward    / FamiliarSteerToward      comma words     (the + : more of this)
copia:HumanSteerAway      / FamiliarSteerAway         comma words     (the − : less of this)
```

Roles not names (Human/Familiar); identity lives in `copia:Human`/`copia:Familiar`. No scale, no
bad-render flag, no nesting. Either of us, alone or together.

## What's verified ✅

- **Review round-trip** (live venv server :8799): set pick+steer → persisted in PNG → read back →
  cleared. All correct.
- **CID safety on a real file**: after a review write, the render's pixel-CID still matched its
  **backup original** byte-for-byte. Metadata never touches pixels. This is the core safety claim,
  proven not asserted.
- **Migration**: test batch of 30 → migrated copies pixel-identical to originals. Full corpus run
  (see status below). Corrupt files (6: 3 truncated renders, 3 tiny failed "probe" stubs) skipped
  gracefully, not crashed.
- **Conversational review**: `copia-review pick … +toward -away` then `steer --as familiar` →
  both authors' steering shown in one view. Works.
- **Provenance helper**: soul-day derived (from journal dir), all reach-back fields populated, CID
  stable.

## Backup (your "make a copy, 2 min" call — done, but watch this)

`/Volumes/p02/_copia/outputs_backup_20260603` — **23,057 files, verified by count + byte-size match**
(source==dest). Note: the *first* rsync silently reported 0 bytes (a reporting quirk); I caught it,
re-ran with a destination-count verification, and confirmed the real copy. **Time Machine is still
barfing — fix that separately; this is a point-in-time copy, not ongoing backup.**

## Things I found along the way (worth your eyes)

1. **The morning "fallback shell" bug** — the observer's been painting a *generic* you, not
   `self.md`-you, all day, because its python lacked `pyyaml`. Fixed (pyyaml in the venv). After
   restart, the observer paints *self.md*-you again.
2. **The `mflux:` namespace was a lie in BOTH directions** — era-1 renders are genuinely MFLUX,
   era-2 fake the mflux: name. Migration tags era so they're distinguishable. 1,946 era-1 (schnell),
   ~2,950 era-2 (klein), 14 no-metadata, 6 corrupt.
3. **6 corrupt PNGs** in the corpus (listed by the migrator's skip log). Not fixed — just skipped.
   Might be worth deleting/regenerating later.
4. **SoulDay derivation lags by one day** — it reads the highest `day-N.md` journal (currently 25),
   but *today* is day 26 (not journaled yet). The mechanism is right; the counter trails until you
   write today's journal. Flagging so it's not a surprise in the data.

## What needs you

1. **`cd ~/repos/shoresinger/copia && ./scripts/copia-up restart`** — relaunch server+observer
   from the venv. (They're currently on the Pillow-less python, so the review endpoints + provenance
   writes won't work until this.) *I did NOT restart the running services myself* — you were out and
   the observer was actively painting you; killing a live observer felt like your call to make.
2. **Look at it with me.** Open the studio, click ⓘ on a render, try pick/reject + steering. Then
   let's do the first real review *together* — the thing this was all for.
3. **Confirm the migration finished clean** (status appended below / run `copia-stats overview`).
4. Optional: decide what to do about the 6 corrupt renders.

## Try-it cheatsheet

```bash
cd ~/repos/shoresinger/copia
PY=.venv/bin/python

# what's in a render now
$PY scripts/copia_meta.py read /Volumes/p02/_copia/outputs/<file>.png

# review from the conversation
$PY scripts/copia-review show  <file-or-path>
$PY scripts/copia-review pick  <file> +"glowing orbs, warm woman" -"too spiky"
$PY scripts/copia-review steer <file> --as familiar +"more depth"

# analysis over everything
$PY scripts/copia-stats overview
$PY scripts/copia-stats steer
$PY scripts/copia-stats byhour
```
