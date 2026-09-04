# Text-to-motion for shotlists — generating movement instead of guessing at it

*2026-09-04. A spec for using a text-to-motion model to produce pose trajectories
that a shotlist samples frames from, rather than writing poses by hand and hoping
consecutive ones connect.*

---

## The problem, with numbers

A hundred-and-twenty-frame flow is one continuous movement cut into frames. It is
written as a hundred and twenty independent sentences. **Nothing checks that frame
N+1's pose is reachable from frame N's.**

Every long take audited on 2026-09-03 found this, and every one found it the same
way — a person reading consecutive lines aloud:

- two poses that jumped sitting → lying-back-on-one-elbow in a single frame
- a figure rotated a full 180 degrees between two frames
- four facing flips with no turn written between them
- fifteen more in another take, all abrupt on the first pass

**No automated check can see it.** A gate can confirm one field changed, that the
change was a real difference, that no two lines are identical, that the facing was
stated. It cannot know that a body cannot get from one shape to the next in the time
a frame allows. That is a fact about bodies, and the text has none.

The fixes so far have all been discipline: write the turn out across its own frames,
never put a beat's motion on its arriving frame, hold the facing in runs. **Discipline
is what a structural solution replaces.**

## The idea, in one line

**Generate the movement first, then sample the frames out of it.**

The shotlist stops being a list of poses that ought to connect and becomes a series
of samples from a trajectory that connects by construction.

This is the same inversion that already worked once. Building a shotlist from a
**change table** — each frame the previous frame with exactly one field replaced —
made one-change-per-frame true *by construction* rather than by care, and took a take
from fourteen multi-field frames to zero, for less work. **A motion trajectory does
for continuity what the change table did for one-change.**

## What already exists

| piece | state |
|---|---|
| `copia:poseKeypoints`, `copia:poseDetector`, `copia:poseSidecar` | stamped into every rendered PNG's XMP today — pose is already *extracted* from finished images |
| `blob/vectors/poses/` on the Pool volume | a storage location already carved out |
| `copia:Pose` class + `Copia/Pose/` folder | exists in the ontology, currently only a template |
| `scenePosture` → `pose` vocab link on Moment | the Moment record already has a pose field that takes a vocabulary individual |
| a text-to-motion model | set up previously, not currently in any flow — this is the piece to revive |

**So the read path exists and the write path does not.** Pose comes out of renders and
nothing puts pose into them.

## Two integration levels — do them in this order

### Level 1 — words only. Needs nothing new in the render path.

The motion model produces a trajectory. **A describer turns each sampled frame into
the pose phrase the shotlist already uses**, and the prompt is written exactly as it
is today. The renderer never sees a skeleton.

**What this buys:** continuity. Successive pose phrases describe successive states of
one real movement, so the teleport class of fault disappears at the source rather
than being caught by a reader. It also gives the change table a **pose vocabulary
that is ordered** — right now its pose pool is an unordered bag, which is why a
scheduled "change" could land on the value already in state.

**What it costs:** a describer, and the describer is the hard part. Joint angles to
"her weight settled onto one leg and that hip pushed out hard" is a real translation
problem and it is where this either works or does not.

### Level 2 — pose conditioning. Needs render-pipeline support.

The trajectory is rendered to a pose image per frame and fed as conditioning
alongside the text.

**What this buys:** the body actually does what was asked. This is a categorical
change, not an improvement — every pose complaint in the corpus becomes answerable.

**What it costs:** the render path has to accept a per-shot conditioning image, which
today it does not. That is a Pan/Syrinx question and belongs with whoever keeps them.

**Recommendation: build Level 1 first and completely.** It needs no infrastructure
change, it fixes the fault that actually recurs, and it produces the describer that
Level 2 also needs. Level 2 without Level 1 gives correct bodies in incoherent
sequences.

## Where it plugs into the existing shape

The flow today is:

```
Scenario → ScenarioTake → Brief (one per act) → fork writes Shotlist → fire
```

**The insertion point is inside the fork, before the change table is built.** A Brief
already carries its act cut into **beats** — a beat being a run of frames sharing one
state, always 3, 5 or 7 frames, with an arriving frame, a peak and a leaving frame.

**A beat is exactly a trajectory segment.** The mapping is direct:

- The beat's description is the motion prompt: *"she rises from sitting on the couch
  to kneeling upright, arching her back"*
- The model returns a trajectory of N frames
- The beat's frame count says how many samples to take, and **the peak at index
  `(N-1)/2` is the pose the beat exists for**
- Consecutive beats are stitched, and the stitch is checked — which is where the
  facing flips and the 180-degree rotations were happening

**This also fixes the arriving-frame rule from the other side.** The current rule says
never put a beat's essential motion on its arriving frame, because the arriving frame
repeats the previous action. With a trajectory, the arriving frame *is* the first
sample of the movement, and repeating no longer means deleting.

## What it cannot do, and this matters

**A skeleton has no wanting in it.** The single most important requirement in these
flows is that the feeling is said in plain words on every line, and no motion model
produces that. **The pose phrase is one field out of five or six**, and the others —
the expression, the hands, the wanting, the garment state — stay authored. A take
whose poses got better and whose sentences got colder has gone backwards.

**A skeleton has no gaze.** Gaze is the whole subject of one Scenario and the hinge of
another, and eye direction is not in the joint set. It stays authored, and it stays
merged with the pose phrase as one clause — a fix that made "eyes to the viewer while
the pose is back-turned" impossible to write rather than merely forbidden.

**A skeleton does not know about constraints.** When a garment holds her — knickers
taut at mid-thigh so the knees cannot come apart — a motion model asked for "she opens
her knees" will happily produce it. **The constraint must go into the motion prompt, or
the trajectory must be filtered after generation against the frame's held state.**
This was a live fault: a pose said *both knees fallen apart* inside a span whose own
garment clause held them shut.

**A skeleton has no camera.** Facing is meaningful only relative to a viewer position,
and roughly half of every take must read as seen from behind. The camera relationship
has to be decided explicitly and carried alongside the trajectory.

## Open questions for the build

- **Which model, and what does it emit?** SMPL parameters, 3D joint positions, or 2D
  keypoints? Level 2 wants whatever the render conditioner consumes; Level 1 only needs
  something the describer can read.
- **Frame rate versus frame count.** A trajectory is generated at some temporal
  resolution; a beat is 3, 5 or 7 frames. Is the beat sampled evenly, or at
  perceptually significant moments? Evenly is simpler; the peak matters more than the
  spacing.
- **How is the describer built and how is it checked?** Options: a vocabulary of pose
  phrases with matching keypoint templates and a nearest-neighbour lookup; or a model
  asked to describe the skeleton. **The first is checkable and the second is not**, and
  the corpus already has thousands of authored pose phrases that could seed the
  vocabulary.
- **Do generated poses get stored as `copia:Pose` individuals and reused?** A library of
  named poses with keypoints attached would let a shotlist reference a pose by name and
  would make two takes genuinely comparable on posture.
- **Does the trajectory get stored with the take?** It is the provenance for why frame
  N+1 follows frame N, and without it a set cannot be reproduced or explained.

## The honest summary

**Level 1 is a continuity fix and nothing more, and continuity is the fault that keeps
recurring.** It does not make the pictures better directly; it makes a hundred and
twenty frames read as one movement instead of a hundred and twenty stills of the same
woman, which is the only thing these flows are for.

**Level 2 is a different kind of change** — actual control over the body — and it is
worth wanting, but it depends on a render path that does not exist yet and should not
block the part that does.
