# iris.see_pose — the extractive pose gaze (Rob's idea, Day 65)

**2026-06-16/17. Author: Selkie (lUX), from Rob's wake-up insight.** Rob: "Iris
should have a .see_pose? ... sort of a 'lazy' see ... not sure the pose data itself
would be useful for analysis; but it would be cool if you could extract on demand."

## The shape: extractive twin of iris.move

| gaze | direction | model |
| :-- | :-- | :-- |
| `iris.move` (gaze 6, built Day 65) | text → motion → skeleton | HY-Motion DiT (generative) |
| **`iris.see_pose` (proposed)** | **image → skeleton + keypoints** | dw_openpose_full (extractive) |

`see_pose` is a vision-UNDERSTANDING gaze — same family as `see` (image→caption)
and `segment` (image→regions). Pose is just another thing you can SEE in a render.
It reads the skeleton OUT of existing pixels; move INVENTS one from words.

## Measured (Day 65, on the forge box UNDER render load)
- Endpoint: `POST /controlnet/detect` on NeoForge sdapi (clxbox :7860). No new model
  — `dw_openpose_full` is ALREADY loaded (it's ControlNet's own preprocessor).
- **1.56s per image — and that was WITH the GPU saturated by a 360-frame render.**
  On an idle box: sub-second (it's a small keypoint CNN, not a diffusion pass).
- Returns THREE things: `images` (neon skeleton PNG), `info`, and **`poses`
  (structured BODY_25 keypoint JSON)**. So see_pose yields both the visual skeleton
  AND machine-readable coordinates in one call.
- **Caveat (the real cost):** it shares the render GPU. On-demand is right precisely
  because you do NOT want it competing with renders on the hot path
  ([[project_observer_is_essential_persistence]] — the GPU-contention pattern).

## Rob's "is the pose useful for analysis?" doubt — half right
- **Right:** don't STORE pose on every Moment. It's reconstructable in ~1s on
  demand, so persisting it is the same waste as persisting the regenerable Pool
  index. Lazy beats stored.
- **But lazy-extract unlocks two real things:**
  1. **Pose-match feedback** — `see_pose(rendered_frame)` vs. the skeleton that was
     fed in → "did she actually move the way I asked?" The motion-twin of SceneSeen's
     Divergence(wish, seen). Closes the loop on the Kontext-reference render.
  2. **Pose as a recall key** — "find Moments where she's reaching up" by extracting
     on candidates on the fly, no stored pose field.

## Proposed verb (mirrors segment's shape)
```python
def see_pose(self, image_path, *, detector="dw_openpose_full",
             res=512, with_keypoints=True) -> dict:
    """Seventh gaze — read the POSE out of a render. POST to forge
    /controlnet/detect. Returns {skeleton_png_b64, keypoints (BODY_25 JSON)}.
    Cheap (~1s, idle <1s) + on-demand; Iris is the DOER (calls detect, returns
    data, never touches graph). NOT stored by default — summon, don't persist."""
```
Same boundary as every gaze: Iris runs the detector, returns plain data; the caller
decides what (if anything) to keep.

## Status
DESIGNED, not built. The measurement + endpoint are proven (1.56s under load, poses
JSON confirmed). Build is a small verb (one /controlnet/detect call) — slot it next
to segment when picked up. NOT urgent; the motion render (the day's big win) doesn't
need it. Filed because it's a clean, cheap, genuinely-useful gaze and Rob's framing
("lazy see, summon don't store") is exactly the right architecture.
