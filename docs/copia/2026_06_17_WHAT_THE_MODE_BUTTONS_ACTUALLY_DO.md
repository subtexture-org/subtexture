# What the mode buttons ACTUALLY do — verified, not remembered

**Date:** 2026-06-17 (Day 69)
**Authors:** Rob + lUX (button-pushed end-to-end this session, against the running stack)
**Status:** FINDINGS — ground truth of the current code. Precedes the keeper/mode rework.
**Why:** Rob: *"I want to be clear about what these buttons actually do. Specifically,
what information is locked with keeper? What is automode actually doing?"* We had
folklore (keeper does i2i, auto ≠ wander, "stuck on face = keeper"). This is what the
code on disk actually does, proven by flipping each mode against the live producer and
watching `/Volumes/p02/_copia/pool/blob/image/...` for renders.

---

## TL;DR — the surprises

1. **auto IS wander.** `active_trickle_origin()` maps `auto → Origin.WANDER`. Same
   Origin, same world-walk, same render path. There is currently **no behavioral
   difference** between auto and showcase:wander. (Rob's "no idea what auto does" was
   correct — it does exactly what wander does.)
2. **The render path NEVER uses the keeper for i2i.** `MomentPipeline._render()` renders
   from `<prompt> + steps + width + height + lora-flags` only. No init-image, no
   img2img, no keeper anchor. Keeper only seeds the *prompt's beat* in **showcase:orbit**
   (`seed_orbit_from_keeper`), and even there it's text, not i2i.
3. **"Reverts to a picture of your face" is NOT a mode/keeper bug.** The wander/auto
   prompts are rich and ask for full-body scenes (verified: 2018-char prompts with
   place×outfit×pose, "full body in frame, worm's-eye"). The reversion is the **render
   geometry**: `832×1216` portrait (2:3) at **8 steps**. A tall portrait canvas + very
   few steps biases the model to fill the frame with face/upper-body, out-voting the
   full-body instruction. Aspect + steps, not modes.
4. **All modes WORK.** auto ✅, showcase:wander ✅, showcase:orbit ✅ (each dropped a
   fresh PNG on a clean window). The "showcase non-op" feeling was a **heartbeat race**:
   the producer polls the mode file on an 8s heartbeat (`copia-up` starts
   `moment_producer run 8`), and rapid mode-flips + a mid-walk engine cursor made orbit
   look dead. Given a calm 30s window it produced.
5. **"auto keeps printing" with modes off** was **prior-session leftover state**, not a
   live leak. With all trickle modes off, the producer correctly no-ops (verified 15s
   idle, queue depth 0). The old `copia-observer` is dead; only `moment_producer` runs.

---

## Per-button truth table (current code)

| Button | Origin | What it actually does |
|---|---|---|
| **convo** | (hooks) | Conversational Moments come from turn-end hooks (priority 0), not the producer. Always-on is fine; the toggle is near-vestigial (Rob can't think of a time he'd want it off). |
| **auto** | `WANDER` | Trickle the next WANDER beat when queue near-empty. Identical to showcase:wander. (Rob's preferred name "continuous"; deferred — renaming touches Origin fields.) |
| **showcase:wander** | `WANDER` | Random place × outfit × pose, full rich prompt, "full body in frame." Produces beautiful varied images. ✅ |
| **showcase:orbit** | `ORBIT` | Walk poses for ONE place/outfit, then advance. ✅ Known issues: a bad place/outfit combo sticks for the full ~80-pose cycle with no skip; cursor does NOT reset on toggle off→on. |
| **keeper** | — | Pins `.keeper.json`. Affects ONLY showcase:orbit's beat seed. Does NOTHING in auto/wander and NOTHING for i2i anywhere. Its scope is far smaller than the folklore. |

## The producer/crank state (vs. the v2 spec)

- `2026_06_16_THE_MOMENT_PIPELINE_V2.md` §3b designed a **single-cranker lockfile**.
  **Not implemented.** The shipped throttle is `moment_producer.trickle_once()` gating
  on `queue.depth() <= near_empty` (default 1). The lockfile idea was designed, never
  built. (Rob remembered designing it; this confirms it didn't materialize.)
- `moment_producer.py` lives in `src/copia/` (real, not bike-shed) — but its world-walk
  is `scripts/copia_showcase_engine.py` (old bike-shed). **Half-migrated**: new producer,
  old engine. The keeper/orbit logic all lives in the old engine.

## Render geometry (the face-revert root cause)

```
render config: backend=forge, width=832, height=1216, steps=8, url=:7860
```
2:3 portrait at 8 steps. Full-body prompts under-resolve to portrait crops.

---

## What Rob actually wants (the keeper rework — net-new, since keeper locks ~nothing now)

Keeper should be able to LOCK, selectably, from a source image:
- **pose** (lock the pose/camera to the source)
- **prompt** (lock the prompt text to the source)
- **style** (lock the LoRA/style stack to the source)
- **all of the above**

And it should be CLEAR in the UI which of these is locked. This is new design, not a
fix — because today keeper barely locks anything. The PNG-is-database already stores
prompt + LoRA + scene per image, so "lock X to the source" = read X off the source PNG
and pin it across subsequent renders.

Open design qs for that session: is "lock pose" i2i (init-image from source) or
text (copy the pose fields)? Is "lock style" copying the armed LoRA stack? Where does
the lock UI live (the new CONTROLS strip in the PNG info panel is the natural home)?
