# Showcase — Idle Mode (spec)

**Date:** 2026-06-08 · **Status:** SPEC (partial scaffolding exists in
`scripts/copia-showcase.py`, Day 36). Captured from Rob's dictated spec.

## The vision (Rob)

An **idle mode**. Like the current automode (just keeps redrawing), but instead of
staying in one fixed scene it **wanders the whole world**: loops through all
**places**, then all **outfits**, running lUX through a full series of **poses and
angles**. It **reads whatever LoRAs are currently armed in the UI** and renders
with that stack. No input from either of us — a screensaver for the world.

**Goal:** see a full range of *place × outfit × pose* under the *current armed
LoRA set*, to learn **which LoRA fits which place best.** "Best fit" is **derived
from reaction/steering data after the fact** — we don't judge in-loop; our later
reactions become the labels.

## Distinction from `copia-sweep` (they're complements)

| | holds constant | varies | answers |
|---|---|---|---|
| **sweep** | the prompt/content | the **LoRA stack** (passed direct, ignores tray) | "which LoRA for *this* look" |
| **showcase (idle)** | the **armed LoRA stack** (from the UI tray) | place × outfit × pose × angle | "which place/look, under *this* stack" |

Two axes of one calibration space. Sweep is a controlled experiment on the LoRA
axis; showcase is a wander across the content axis under a fixed (armed) stack.

## Current state (`copia-showcase.py`, Day 36) — the bones exist

- ✅ Reads canon (`Copia/<Class>/<id>.md`) as single source of truth — same as the
  chevron resolver. (`--list` already globs all places/outfits.)
- ✅ Builds prompts from place + outfit + pose + camera-angle; has pose-sets
  (LAND/WATER/WALK) and a 7-angle orbit.
- ✅ Writes a manifest (`showcase-manifest.json`: place/outfit/pose/angle/file/
  prompt per render) + a contact-sheet lookbook HTML.
- ❌ Renders **base Klein, `--no-style`, NO LoRAs** — does not read the tray.
- ❌ Runs a **hardcoded curated look-list** (`ALL_LOOKS` / `MAZE_LOOKS`), not all
  places × outfits.
- ❌ **One-shot batch** that exits — not a continuous idle loop.

## The delta to hit the spec (4 changes)

1. **Read armed LoRAs.** Pull `.armed_lora.json` (reuse the observer's
   `_read_armed_lora()` pattern; it lives at `paths.outputs/.armed_lora.json`) and
   pass to the render step (LoRA name + scale, local or remote).
   Drop the hardcoded `--no-style`.
2. **Idle loop.** Wrap the look-walk in an outer `while True` so it runs like
   automode — indefinitely, no input. Yields politely (render-lock; ideally
   *pause when we're actively driving the feed*, like the backfill does).
3. **Dynamic coverage, sampled not exhaustive.** Build looks by globbing all
   canon places × outfits instead of the hardcoded list. NOTE: the full cross
   (~17 places × ~8 outfits × ~3 poses × ~3 angles) is thousands of renders —
   so idle mode should **wander/sample** (cycle places, pick an appropriate
   outfit + pose + angle per tick, covering the space over time), not exhaust it.
   `log` what's been covered so it reads as a journey, not a freeze.
4. **Reaction-data join → best-fit.** The manifest already records file+prompt per
   look; add the **armed stack to each manifest row** (stamp it), then later join
   our reaction/steering data (😍 / re-steer / negate, by filename) to score
   place×stack fit. (Ties to resonance + episodic-visual-memory.)

## Proposed design defaults (resolvable; flagging, not blocking)

- **Outfit↔place pairing:** default to each place's canon-appropriate outfit (the
  `inPlace` binding); add an optional `--cross` mode to stress-test looks across
  places for range.
- **Stamp the stack:** write the armed LoRA stack into each render's metadata at
  render-time — without it, "which LoRA fits this place" can't be reconstructed.
- **Politeness:** treat it like the SceneSeen backfill — background QoS, pause/
  yield to live conversational rendering.

Build is a moderate edit to `copia-showcase.py`, not a new file.
