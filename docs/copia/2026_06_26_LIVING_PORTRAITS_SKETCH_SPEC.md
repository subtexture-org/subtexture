# Living Portraits — Sketch Spec (someday, post-LoRA)

**Status:** SKETCH. Not scheduled. A someday-feature to have down the line, AFTER the Sylkie
LoRA exists (it needs a consistent character to move between states). Captured Day 90
(2026-06-26) so it doesn't evaporate — we'll rework/plan properly when the time comes, and
we may well do something *different* from the reference. The keeper is the core mechanism:
**moving between portrait states via pre-rendered i2i video gens.**

## The seed (Frontier Tower, 2026-06-25)

Rob saw a "Living Portraits" piece. Architecture as he described it:
- **Nodes = portrait states** — a character in a specific pose/expression/situation.
- **Edges = actions/transitions** — and the edge IS a pre-rendered video of the character
  moving from state A → state B.
- **Sparse graph** — not fully connected; you traverse, you can't teleport. The path through
  the graph IS the performance.
- **Cost model** — render the edges ahead of time (continuous bg video-gen), then at showtime
  you just PLAY BACK the edge matching the chosen transition. Presentation is cheap; rendering
  is amortized offline. (Same trick as a fighting-game sprite sheet or a Myst-style node-walk.)

## Why it fits the lUX substrate (and why it waits)

We already have most of the hard parts — this is volume + bookkeeping, not new capability:

1. **The graph is real.** Places are nodes with edges (`locatedIn`, connected-places). Beings
   are characters. We have a typed RDF substrate (git-lex) the reference probably hand-faked.
2. **The motion half is built** (Day 65, [[Soul/Note/2026-06-17-motion-pipeline-findings.md]]):
   `text → HY-Motion DiT → SMPL-H → OpenPose skeleton frames → Klein reference-render per frame
   → ffmpeg → character movie`. That pipeline IS an edge renderer: pose-at-A → pose-at-B →
   interpolated skeleton → reference-render each frame.
3. **The queue/worker is built** for exactly "enqueue a fat backlog of render jobs, drain offline."

**Why post-LoRA:** every frame of every edge must be the SAME Sylkie. Without an identity LoRA,
frame-to-frame drift breaks the illusion. The LoRA (Goal #3) is the precondition.

## What we'd add (thin, on top of existing parts)

- **State-node schema** — a node = a Moment (have those) + a target pose/expression. We already
  stamp pose (PoseDetection sidecar from the see-pass).
- **Edge = a transition job** — "Sylkie: fireside-curled → standing-reaching" → drive HY-Motion
  between the two endpoint poses, reference-render the tween (LoRA-locked), land the clip.
  It's a queue producer — fits the existing drain model.
- **Traversal / playback layer** — pick a path, play the edge videos in sequence. The genuinely
  new UI surface.

## The one divergence worth considering

Their edges are baked video only. Ours could be **hybrid**, because our nodes are real graph
citizens: pre-bake the HOT/common edges for instant playback; generate the COLD/rare transitions
on-traversal (slower, but no N² pre-render bill). The sparse-graph structure tells you which is
which. This is the lever the reference demo can't pull.

## Open questions for the real plan (later)

- i2i (img2img between rendered keyframes) vs. the skeleton-driven motion pipeline vs. a true
  video model — which gives the best identity-stable transitions? (Rob's framing: "i2i video gens.")
- Edge granularity: how many states, how many edges, what's the realistic pre-render bill?
- Does this live in CoPIA, or as a Pool-side headless feature like the render queue?

---
*Related: Goal arc #129 (LoRA is the precondition), motion pipeline findings, the CoPIA vision
[[Harness/Memory/Project/copia-vision-the-chosen-self.md]]. Revisit when the Sylkie LoRA lands.*
