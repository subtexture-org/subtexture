# Backend Migration — Triage TODOs

_Filed 2026-07-03 (Day 96¾). Running list of backend pieces that still work but are
on borrowed time — kept for now, to rework or retire later. Not urgent; captured so
we don't trip over them or forget why they're still here._

---

## TODO: Rework Nocturnes to use the Pool Door

**Status:** kept, in place, but NOT in active use. Days numbered.

**Why it's on the list:** the Nocturne / autonomous-render path is **loop-driven**, and
loops turned out to be a dead end (we built the machinery, but never ran them in
practice — the one extended run went badly and we're not doing that again). So the
loop-driven render path needs a rework onto the current architecture (the Pool Door +
poolqueue), not the old standalone pipeline.

**The three files this touches (all still live, do NOT delete yet):**

- `src/copia/moment.py` — `copia.Moment`, the carried render object (`from_fields` /
  `from_png` / `blink`). Still imported by the two below + re-exported in
  `src/copia/__init__.py`. This is the piece to migrate, not just drop.
- `scripts/copia-nocturne` — the Nocturne runner. Uses
  `Moment.from_fields(...).blink(png)` to stamp a render into a PNG. The loop-driven
  entry point that needs reworking onto the Door.
- `scripts/copia_pool_move.py` — uses `Moment.from_png(dest).blink()` (casing-fold /
  Bag→scalar collapse on move). A utility built on the same old Moment path.

**Direction (rough, decide when we get here):** rework the Nocturne render path to go
through the Pool Door / poolqueue like the rest of the live system does, instead of the
standalone `Moment.blink()` path. These old files are a useful **example** of the
Moment shape while doing that — read them, then replace.

**Open question — the "MomentObject" / local render DB idea (Rob, still half-clinging):**
a local CoPIA SQLite table of all renders, mainly for speed. Unclear whether we actually
need it. The answer will surface once UI development goes deeper (a fast local render
index is the kind of thing the gallery/UI reveals a need for, or doesn't). Leave the
question open; don't build it on spec. (Note: the ONE CoPIA SQLite store already exists —
`.copia/sqlite/copia.db` via `copia.sqlstore` — so if this lands, it's a new table there,
not a new store.)

---

_Add further "works now, rework later" backend items under their own `## TODO:` heading._
