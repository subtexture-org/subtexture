# CoPIA Studio — UI Backlog

*Day 76 (2026-06-20). A running list of UI work we've named but deliberately
deferred — so the idea isn't lost between sessions. Each entry: what, why deferred,
the decision still open. Promote to a task (#) when we pick it up.*

---

## 1. depicts cast editor  (task #101 / #106)

**UI BUILT (Day 76):** a type-colored chip row in the keeper panel — each cast member
is a chip tinted by kind (being=jade, place=blue, outfit=violet, item=amber), × to
remove, + to add from a grouped canon menu. Posts to `keeperOverride.depicts` (a LIST
that replaces the cast). Playwright-verified (`scripts/ui_cast_chips_test.py`).

**STILL TODO (next session):** the ENGINE consuming `keeperOverride.depicts` —
`next_composed_beat` must take the replacement id list, classify each via canon
(being/place/outfit/item), reset `place`/`outfit`/`cast_override` + rebuild
`being_cast`, so the RENDER reflects the edit. ~30 lines + a render-truth verify. Until
then the chips edit + post but don't change the render (the UI flags this with a
'render-effect lands next session' note). This is also where the one-Place rule (below)
gets enforced.

---

### original framing — depicts multiselect / dedupe

**What.** There was no way to *remove* an item from a Moment's `depicts`
cast through the UI. We can override place/outfit (swap one for another), but not
delete. This bites hardest with **Places**: some renders accumulate **multiple
Places** in `depicts`, and we generally want exactly **one** Place per Moment.

**Why we want it.** A single coherent location reads better than two blended rooms.
(Blending two Places *might* be an interesting opt-in someday — but it should be a
choice, not an accident.)

**What it needs.** A proper multiselect component in the keeper/adjust controls:
a chip list of the current cast with highlighting + add/remove buttons, instead of
the current per-axis single-value dropdowns. That's a bigger UI build than the
3-state dropdowns, which is why it's deferred.

**Open decisions.**
- Enforce single-Place at **resolve time** (the Moment refuses >1 Place, last wins)
  vs. **UI-only** removal (the human prunes; the data model still allows many)?
- Does remove write a negative/tombstone, or just rewrite the depicts list?
- Where does it live — the adjust panel, or a dedicated cast editor?

---

## 2. "nothing" / unspecified per-axis option  (task #100)

**What.** A 4th dropdown state on each keeper axis: **"— nothing —"**, meaning
*actively pass no decision* — leave the field genuinely unspecified so Qwen fills it
unsteered.

**Why it's distinct.** We already have three states per axis:
- **keep source** — carry the keeper's stamped value
- **roll fresh** — force a *new* value each render
- **a specific value** — override

"Nothing" is a real fourth: not carry, not roll, not override — *omit*. It lets a
keepered look drop an axis back to the model's discretion without un-pinning
everything. (Smaller than the multiselect; could land quick.)

**What it needs.** A `KP_NONE` sentinel (mirroring the `__roll__` pattern, NOT a
whitespace/NUL sentinel — see the roll-fresh NUL-byte bug, Day 76), engine handling
in `next_composed_beat` (drop the axis: don't carry, don't roll, don't override),
and persistence (a `keeperNone` set, or a reserved override value).

---

## Notes / conventions for this list
- Sentinels: never whitespace-bearing or NUL. Use `__word__` style (the old
  `' roll'` sentinel was actually a stray `\x00` byte that the DOM returned as
  U+FFFD and broke value compares — Day 76).
- New per-axis controls should round-trip through the keeper persist test
  (`scripts/ui_rollfresh_test.py` pattern) before we call them done.
