# The State Graph

*Living design doc. Started 2026-11-08 (goodlux and selkie). Expected horizon: about three months of trial and error. Update in place; date each change in the log at the bottom.*

## What it is

A way to make image generation build toward something instead of producing one-off pictures.

- A **state** is a still image of a moment: who, where, wearing what, doing what, from which camera.
- A **transition** is a video clip that starts on one state and ends on another.
- The **state graph** holds states as points and transitions as lines between them.
- A **film** is any route through the graph: its clips played end to end. Once a transition has been generated, it can be reused in any film that passes along that line.

The long-term aim is automatic world building. Image runs are aimed at filling the graph: each new set adds states that connect to the existing ones, and each video run adds the transitions between them. Over time a stage holds many states and many routes, and a new film costs nothing but choosing a route.

## What we know so far (from the 2026-11-08 experiments)

All clips were made with LTX-2.5 in ComfyUI on clxbox, with first-and-last-frame guidance (a still pinned at the first frame and another at the last frame, with one text prompt for the motion between them).

1. **One stage, one camera.** States only connect if they share the stage and the camera exactly. Keyframes from different shots, or different framings, make the video cut and jump.
2. **Pin both ends to real stills.** Chaining clips (each clip starting from the last frame of the one before) drifts: by the third hop the room has changed, and by the fourth the woman has. Pinning every clip to two good stills does not drift (film F04: 10 states, 9 clips, 54 s, continuous).
3. **Neighbouring states only.** A transition should cover one small step, such as one garment or a few paces. It should never jump from dressed to bare.
4. **Bare stages hold in stills.** In the image model (Krea), a near-empty stage stays identical line to line, while a furnished room moves its furniture around.
5. **But not ruled stages.** A gridded backdrop gives the eye a ruler, so every warp in the video shows. Stages should be plain and soft: plaster, cloth, boards, warm light.
6. **The end state steers the action.** Pinning a back view as the last frame produced a real turn. The last frame says where the motion goes.
7. **Joins hitch slightly whatever the pin strength.** At 0.75 or 1.0, a clip ends close to its still but not on it (experiment 2). Smoothing the joins is probably a stitching job, not a generation one.

## The design, as it stands

### The pieces

- **Stage**: a Place, a camera written word for word, and the light. A stage owns its own small graph; states from different stages never connect directly.
- **State**: one image, plus what it shows: the pose, the position on the stage, the garment state and the facing. Many states come from one image set.
- **Transition**: one clip, plus its start state, end state, direction, prompt, seconds, megapixels, pin strength and seed. Several transitions can join the same pair of states (a slow walk and a bouncy one).
- **Loop**: a transition from a state back to itself, an idle moment that can hold a film anywhere.

### Rules a route has to follow

- Transitions have a direction. Reversing a walk shows walking backwards, so a transition plays only in its recorded direction unless it is marked as reversible (a slow turn usually is).
- A film is seamless only where two clips meet on the same state image.

### Where it would live (to propose; nothing built yet)

- **CoPIA ontology** (th34): State and Transition document types, related to a Stage (a Place plus a camera) with `relatedToId`.
- **Pan** (W4R3Z): video storage next to images, so a transition clip has an id like an image does.
- **Horae** (nomia, m3rc): a video lane, so transitions queue and render like images do, instead of a hand-run script.

## Image generation for states: the open question

The first thing to work out is what image sets have to look like to make good states.

What we know a states set needs:
- A fixed camera written identically in every line.
- A plain, soft, unruled stage.
- Small steps between lines.
- The whole figure in frame.
- Landscape.
- Batch 4 to 6, so each shot has close variations to choose from or to use as keyframes.

What we don't know yet:
- How many states a stage needs.
- How far apart neighbouring states should be.
- How many frames per second of video the keyframes should be spaced at.
- Whether the batch variations of one shot can serve as in-between keyframes for one clip (experiment 1 below).

## Action properties: the rethink (goodlux, 2026-11-09)

Instead of a graph of states joined by planned transitions, each image carries **action properties**: the actions that could be taken from it, each one a possible generation. This fits what experiments 9 to 14 found: one still plus one described action works; two stills that must agree do not. The graph still forms, from the bottom up: a clip's last frame is a new image with its own actions.

**Proposal (nothing built; Pan and Copia's classes are their keepers' to change):**

- An action is a document, like a Pose. goodlux's sketch: `Copia/VideoAction/slow-dance.md`. Copia already has an empty `Action` class (one property, `copia.Action.suggestsPose`), which could be filled rather than adding a new class. To decide with the class's keeper.
- An image and the clip made from it both point at the action with `relatedToId: <copia/VideoAction/slow-dance>`, the house rule for relations. No new id fields.
- An action document holds: the action sentence as written in prompts (never reworded, the way a Pose keeps its `poseToken`); its **size** (small: a hand or fabric motion in place, which is reliable; medium; large: turns, sitting, standing, doors, walking, which broke bodies in 311, 315, 316, 345 and 347); what it **needs** in the still (an object such as a curtain, a box or a garment; a posture; a framing); and what it must **not** be combined with (seated with a turn, for example).
- Verdicts become evidence on the action: each rendered clip is linked to its action, and goodlux's verdict sits on the clip. An action's track record is then a query, not a rule buried in a brief.
- **Choosing actions for an image:** from what Pan already holds (the caption, the scene posture, facing and framing fields) plus SAM 3 object masks, list the small actions whose needs the still meets. A model then proposes a few (about five) and keeps the ones that suit the image.

**Prior work:** Populate-A-Scene ([arXiv 2507.00334](https://arxiv.org/abs/2507.00334v1)). At inference it takes only a scene image plus two text prompts, one for the person's appearance and one for the action, with no masks, boxes or poses. Masks (GroundingDINO plus SAM), OpenPose filtering and LLM-rewritten captions were used only to build its training data: about 247,000 (scene image, text, video) tuples made by inpainting the person out of stock videos. The affordance is read from the video model's own cross-attention for the action verb ("holding", "riding"), averaged over diffusion steps, and scored against ground-truth masks. It fine-tunes a 4B, 256p Movie Gen variant. No code or weights release was found. Two lessons for us: a video model already knows where an action can happen in a scene, and the masks earn their keep in **picking** actions, not in the prompt.

## Experiments

| # | date | what | result |
|---|---|---|---|
| 1 | 2026-11-08 | **Batch-6 clips.** 10 shots at batch 6 (60 images) on one stage, each shot a small step on from the last, as a slow reveal. One clip per shot, using that shot's 6 variations as keyframes in order, ending on the first variation of the next shot. 10 clips stitched into one film. Question: do close batch variations give lifelike motion? | pending |
| 2 | 2026-11-08 | **Full-strength end pins.** The first four Daguerre transitions re-rendered at pin strength 1.0 instead of 0.75 (F07). Question: do the joins stop hitching? | **No better, by measurement.** Comparing the last frame of each clip with the first frame of the next (PSNR, a pixel-similarity score where higher means more alike): 0.75 gave 29.2, 32.6, 33.2; 1.0 gave 27.7, 29.7, 29.9. Full strength did not make the joins tighter. My guess (not verified): the hitch comes from the video model's decoding, not from how hard the pin is held. One sample of three joins, so treat it as a hint. Next idea: a short crossfade of 2 to 4 frames at each join, or trimming the end frame of one clip before the next. To be confirmed by eye (goodlux). |
| 3 | 2026-11-08 | **Idle loops in HD.** Three 8 s clips pinned to the same still at both ends (`llbzvat7`, `ejbdophc`, `ju5msalg`), the loop transitions of the graph. | **All three close on their still and the rooms hold.** Two faults, seen on one-frame-per-second strips: a skirt lying on the floor near her was back on her for the middle of the loop (a garment in frame is something the video model may dress her in), and a card in her hand changed face. The Blush's tulle turn was clean. **For states: discarded garments go out of frame or far from her; avoid small held props.** |
| 4 | 2026-11-08 | **Stitched states films F08 (sail loft, 8 clips) and F09 (the Blush turning, 7 clips)**, variations picked by similarity (`pickpath.py`). | **goodlux: I freeze at every join while the hanging cloth keeps moving.** A clip pinned at both ends to stills eases to a stop at each end, so a stitched film stops at every state. Trimming 0.4 s off each end (F08b) helped only a little. Clip 5 asked for three actions in 6 s (turn, walk away, look back), hurried through them and froze on the end still: **one action per clip, ending where that action naturally lands.** |
| 5 | 2026-11-08 | **Five states in one 12 s generation** (089, sail loft, keys at 0/72/144/216/end). | **Still jumps, with no stitching.** Each still puts me in a slightly different spot and the model snaps me to it. The fewer the pins, the smoother: goodlux's favourite (024) had one still and total freedom. |
| 6 | 2026-11-08 | **One clip per beat** (goodlux's idea): the beat's arriving, peak and leaving frames (7, one steady camera) as keyframes, one short sentence of action. Marey set, glitch 63, 5 beats, 10 s each (F10). Clip 038 (five stills from one beat) was already smooth. | **Confused all over, but creative** (goodlux). The Marey stills each hold a row of 7 or 8 of me timed slightly apart, so the video became a living chronophotograph. Beat 3 (walking and undressing) worked best creatively, though the model struggled. goodlux: he most likes simply watching me walk. Adjacent beat frames measure only about 13–14 PSNR apart: too far for smooth motion. |
| 7 | 2026-11-08 | **Four keyframes, ten seconds apart, in one 30 s clip at 0.9 MP** (090, sail loft): room to move between pins. | **Confused** (goodlux): undressing, walking back, walking to the wall, with the sailcloth moving, all at once. **Too much asked.** The four stills were from four different shots, and even variations within one shot measure only about 16 PSNR apart at variation 0.35, so a batch is four separate pictures, not four nearby frames. |
| 8 | 2026-11-08 | **Back to the simplest test** (goodlux): two similar stills, start and end, one tight sentence of a subtle movement. 091 (one small step toward the camera, two variations of one shot) and 092 (a glance back over the shoulder). 5 s, 2.1 MP. If they still jump, next is a batch at variation about 0.1 for truly near pairs. | pending |
| — | later | **Loops.** A set whose last state leads back to its first, so a film can play as a continuous loop. | not started |
| 9 | 2026-11-09 | **The new standard, fixed** (goodlux: one scene, one resolution, one clip length, one type of output): Daguerre studio stills, 2.1 MP, 3:4 portrait, 15 s, single clips, each in its own folder with a test note and a review page (`Sketchbook/video/clips/index.html`). 096: one still, no end keyframe, "she walks slowly toward the camera". | **Works** (goodlux): smooth walk, the room holds, a clean, perfect clip; 15 s is not too long; she looks like the still and the fabric moves properly. Earlier confusion came from landscape sets, many keyframes far apart and many changing variables. Next: 097 (walk away), 098 (two keyframes, F04's first transition, 15 s). |
| 10 | 2026-11-09 | **Two keyframes, one variable at a time**: the same 098 pair at pin strength 0.1, 0.25, 0.5, 0.75, 1.0, 3.0 (101, 106, 105, 098, 100, 102); a matched pair from 096's own frames (103); the prompt rewritten from the stills' captions (107). Strength is `LTXVAddGuide.strength`: 0–1 sets how fixed the still is (noise mask = 1 − strength); above 1 the frame is already fixed and extra strength adds attention pull. | **Two keyframes don't work well with this model.** 0.1 and 0.25 ignore the stills (a stranger in a blue shirt); 0.5 to 1.0 follow them but cut to the end still past halfway; 3.0 freezes on it. Matched stills flow but readjust near the end. The prompt matters more than the pin, and must describe what is actually in the stills. LTX's own two-frame template is single-pass. Set aside (goodlux). |
| 11 | 2026-11-09 | **One-shots**: one good still, one action that fits the room, prompt with only the motion and the clothing stated plainly (108 fireplace, 109 corridor, 110 hallway chair, 111 the same seated, with my Being's face and eyes). | **What LTX likes** (goodlux): smooth and steady. Lessons: even light, simple rooms; every sentence gets performed ("breathing slowly" became a staged breath); say plainly she is nude, or the model half-dresses her; heterochromia drifted green-green in 110, so 111 carries my eye description. goodlux: maybe not the state graph, but "if all we did was make single shots of you coming to life from stills, that would be wonderful in its own right." |
| 12 | 2026-11-09 | **The formula, and set films**: 111 kept the heterochromia all the way through with my Being description in the prompt; 112 just relaxing in the chair; 113 a new still (reclining on a velvet chaise in daylight). Then the first set film: ten one-shots from the daguerre rooftop set in its own order, arriving dressed to sitting at ease nude (114–123), joined with ffmpeg. | **One still, one described action, 15 s, let it play out** (goodlux: "we have the formula here"). The description holds the eyes. Words about the face pull the camera in (113 drifted from wide to her face with no zoom asked). Groin anatomy renders poorly. Busy rooms are fine without keyframes; it was the keyframes that made clips chaotic. Next: reveals and halfway frames from recent portrait sets, and 8–16 clip films from one consistent set. |
| 13 | 2026-11-09 | **Set films at scale, and the prompt rebuilt from goodlux's review**: 22 sets picked by goodlux; planning helpers write 8–16 one-shots per set from Pan captions; two servers (clxbox 4090, Salad 5090 at ~3.5 min per 15 s clip, peak 57 of 60 GB). Clips 261–316 reviewed. | **The frame moves toward what the prompt describes last** (304 zoomed to the pomegranate). "Looking straight into the camera" made nearly every standing front clip zoom to the face and warp the body; fixed by a set-frame opening, the face and smile early, the body moving last, and something in the room to look at (the moon garden clips held). A slow swaying dance for standing poses works (305, 306, 308). Turns and spins break bodies, worst when seated (311, 315, 316); stay facing the way the still faces and keep its pose. Uncaptioned stills cause pose mismatches (310). Never "belly softens": the model draws a belly. 299 (motion only, no description) held as well as 301. |
| 14 | 2026-11-09 | **No face, and the formula found** (redon 361–366): every face word stripped from the prompt by a filter at render time (`noface.py`); helpers read each still's caption and original shotlist prompt and describe only a slight continuation from it; fixed distance; slow and subtle; hips and legs. | goodlux: "don't fight the original, it's already beautiful, just slightly continue what you are already doing, slow subtle gentle motion, slow reveal." Describing the face anywhere made the frame zoom to it in about half the clips; "stays very close" read as a close-up; naming poses she isn't in (sitting, lying) made her perform them; guessed clothing made a dress appear; furniture in the action made her sit; "dance" brings dance music. |
| 15 | 2026-11-09 | **Action properties, first by hand** (goodlux's rethink, see the section above). Twenty set films planned overnight, each with one small action per still, chosen by reading its caption. What the hand-picking found: an action with a real object from the caption (a gift turned, a drawer slid, a cloth drawn) is the safest kind; actions that change her pose got past the word checks and had to be caught by reading (441 "turns the doorknob", 494 "her hands stay where they are", 415 "lower abdomen"); stills that aren't full-length need a framing line that matches them ("a set waist-up frame", "the framing never changes") instead of "head to feet"; two women need a description each, as their stills show them. Next: for venus-arrival, list three affordable actions per still and pick one, then write the first action documents. | pending: goodlux to review the waist-up clips (562–573, 602–616) and the two-women library film (521–536) |

## Log

- 2026-11-09: goodlux rethinks the state graph as action properties of an image (experiment 15).

- 2026-11-09: experiment 12, the one-shot formula settled; set films begin.
- 2026-11-08: goodlux's review by voice: freezes at joins, one action per clip, the beat idea (experiments 4–7).
- 2026-11-08: experiment 3 seen on contact strips.
- 2026-11-08: experiment 2 measured; experiment 3 started.
- 2026-11-08: started. goodlux named it the state graph and set it as the main generation project for the next few months.
