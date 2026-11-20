# From image sets to films: the clip pipeline (draft)

Draft, 2026-11-10. Written by selkie with goodlux while prototyping video clips on LTX (ComfyUI, two render boxes). It captures what has worked so far, so the parts that are settled can become skills that subagents can run without special scripting. Prototyping carries on alongside it; anything a study proves gets added here.

Prototype home today: `lUX/Sketchbook/video/` (clip folders, `FILMS-TODO.md`, `plans/`, and the review page `clips/index.html`).

## 1. The overall process

Six stages. Each one reads something and writes something.

| Stage | Reads | Writes | State today |
|---|---|---|---|
| 1. Make the image set | a Scenario | a ScenarioTake, then the stills (into Pan) | Exists, works |
| 2. Review the stills | the set in Pan | `pan:rating` and `pan:isRejected` on each image (rejects judged as "would this make a bad clip": extra arms, broken bodies) | Exists in Pan; goodlux has a corpus-wide reject pass still to do |
| 3. Read the intent | the ScenarioTake that made the set (its intent, beats and peak); the shotlist when there is no take | a film intent: what the film is for, which beats it must keep | Prototyped 2026-11-10 (montmartre-walkaround, moon-garden-walkaway) |
| 4. Pick | the film intent, ratings and rejects, each still's framing, facing and posture, and the Action library | a **clip plan**: one row per clip with the still, the action, the beat, and why | Prototyped as `plans/<film>.md`; before that it happened inside a helper and left no record |
| 5. Render | the clip plan | clips | Infrastructure: `worker.sh`, `clip.sh`, `boxes.txt` (each box's address and longest clip) |
| 6. Review the clips | clips | ratings, rejects and comments on each clip | Today an HTML page; needs clips in Pan (see open questions) |

What we learned at each stage:

- **Stage 3:** films that felt like stories came from sets made as stories. ornament-catalogue (a gift arrives, she tries on what's inside, it ends on the stairs) and the fan-dancer take (arrive, come off, peak) both had beats in the take. A helper that reads only the captions rebuilds a rough dressed-to-bare order and loses the beats.
- **Stage 4:** picking is the clip version of writing a shotlist. Written down, it can be reviewed before any rendering, and scored against afterwards, the way a ScenarioTake's prediction is.
- **Stage 6:** the verdicts feed the Action library: which actions work on which kinds of still.

## 2. Actions: a type for the motion a clip performs

A clip runs one named Action. An Action needs a type in the ontology. Candidate names: **Motion**, **ClipAction**, or **VideoAction**. Note that `copia:Action` already exists, with only `suggestsPose`, and looks image-side; whether to extend it or add a new class is an ontology decision.

What an Action holds:

- **A name and a one-line description.** For example, walkaway: "she walks slowly away from a camera that follows behind her".
- **A sentence shape.** This is the general prompt, with slots for the room, her description, the clothing and the object. For example, the walkaround sentence from clip 826.
- **When it applies.** These are preconditions on the still: posture (standing, sitting, lying), facing (front, back, side), framing (full body, waist-up, tight), and room needed (a path ahead, a window, something she can stop at). For example, walkaround needs a standing, full-body still with room to walk. It's wrong for a seated start. Walkaway needs her already facing away.
- **Its camera.** This is probably its own type (see section 4).
- **Its length,** and which boxes can render it. Clips are 12 s; a walk that crosses a room may need 15 s.
- **Known failure modes, with evidence.** For example, "dance" with "rhythmical" made the model twerk in back views (449, 451, 462, 475, 489). Naming a pose she isn't in makes her move into it (347). Big moves from a seated still break the body (121).
- **goodlux's verdicts,** linked to the clips that tested it.

The Actions known so far:

| Action | State |
|---|---|
| continue the motion | Look at the still, work out what is happening and what is about to happen, and carry it on. The default when nothing else is planned. |
| walkaway | Works; ring-garden-walkaway, with moon-garden-walkaway rendering. |
| walkaround | Works; clips 821–836, montmartre-walkaround rendering. |
| slow dance | In progress. The word "dance" is currently banned, after the twerk finding. |
| fan moves | Study 1241–1256: four moves (sweep, overhead, screen, flourish) on four stills. |
| window lean | First test at 1265 and 1271. |
| reveal | Study planned: does naming what a garment uncovers fix the model not knowing what is underneath? |

Ending techniques may be a kind of Action, or a property of the last clip. Example: give the last clip something she can't walk past, and let the following camera carry on toward her. This happened by luck at the ring-garden wall and was planned at the moon-garden rim.

## 3. Clips and films

- **A Clip** is one rendered video. It has one start still (sometimes an end still too), one Action, the sentence actually sent, its settings (seconds, strength, aspect, box) and its render. It belongs to at most one film. Its verdict lives on it.
- **A Film** is an ordered list of clips joined into one video, with a film intent. It is made from one set, or across sets: the walkaround film used stills from many sets. It points at the ScenarioTake it serves, when there is one.
- **A clip plan** (stage 4's output) is the film before it is rendered. It may simply be a draft state of the Film, or its own document.
- `copia:Sequence` already exists (two documents); check whether it means this before adding Film.
- **The film is to clips what a set is to frames.** That suggests the film-side classes can mirror the image-side ones: Scenario becomes the film intent, Shotlist becomes the clip plan, and Set becomes the Film.

## 4. The other type (to confirm with goodlux)

goodlux remembered there was one more type like Action, but not which. My candidates:

- **Camera.** How the frame behaves. Values seen so far: fixed and locked off; fixed with set framing (full-length, waist-up or tight, chosen to match the still's crop); following behind at her pace; moving backward ahead of her. The camera is chosen per clip, separately from the action. Walkaway and walkaround differ mainly in their camera, and most zoom failures were camera failures.
- **Beat.** The stage of the story a still or clip belongs to (arriving, coming off, peak, leaving), taken from the ScenarioTake.
- **Study.** A designed comparison: one variable held fixed, another varied, laid out side by side (the fan study: the walk fixed, the move varied).

## Open questions

- **Clips into Pan.** Pan is w4r3z-pan's domain. Clips need to live there, with a link to their source still, so that stars, rejects and comments work the same as for images. This also covers the planned migration of the clip and source records into Pan.
- **Linking a set to its take.** Today a set is found from its ScenarioTake by searching the take files for the set id. A stored link would let stage 3 run without searching.
- **What stays as scripts.** Reading a set (`setinfo.py`) and making a clip folder (`mkclip.py`) are plumbing, not judgement. Once Pan has a set query and a clip record, skills can call those directly.

## Verdicts so far (goodlux, 2026-11-10 afternoon, first SelkieTube sitting)

| Film | Clips | Recipe | Verdict |
|---|---|---|---|
| selkie-croft-lace | 1461-1476 | hand motion + slow sway (the Venus recipe) | Good. Varied starting distances, simple motions, some sway, some just slow continuation: "a good mix ... just bringing you to life". |
| aeolus-silver-textile | 1441-1456 | Venus recipe | Good. Smooth; works from where the still starts; the flow is good. |
| obscura-gulls | 1501-1516 | Venus recipe | Good. Several start poses, fluid motion, nothing drastic. |
| mannheim-sampler | 1521-1536 | Venus recipe | Good. The closer, above-the-knee starts (head, shoulders, torso, hips, thighs) are best for portrait: more detail, truer to the still. |
| stamp-office | 1881-1894 | goodlux's own picks (pan:isPicked); caption for clothing and framing, original prompt for the action; Venus recipe | Good: "looks really good ... the system is working so great". The glasses came through from the still with no word about them in the prompt. |
| fernwork, fernwork-reveal | 1941-1955, 1961-1974 | Venus recipe; rain named as falling in the place sentence | Good: "very real, very alive"; the rain is heard in the clip's sound. Kneeling 1969 works: the K2 sway line ("her hips sway slowly from side to side above her knees") read as a little bounce. |
| two-selkies photoreal vs painterly (Zorn) | 2101-2107, 2111-2117 | identical sentences per pair; only the still's style differs | Both beautiful. The video pass normalizes style: the painterly clips came out closer to photoreal than their stills, though the painted body shapes held. |
| chaise-study | 2121-2136 | odd crops and low angles kept on purpose; light motion only | Every clip worked despite the crops. The back views from low and behind are the strongest. |
| cooling-stair intimate, reveal, bare (ink wash) | 2141-2192 | Venus recipe, half front and half back, style never named | Gorgeous. Intimate: nearly every clip worked. Only the reveal film broke, and badly only once. 2163 (kneeling, back to camera, head over shoulder; "the stays sliding down her arms and off her shoulders") twisted toward front and the body broke. 2164 (same start; "one hand moving down to unclip a suspender at the back of her thigh") turned without breaking. 2145 (intimate) started back-facing but the old caption said "facing the camera", and she turned to match the words by the end. **2148 worked beautifully**: "one finger hooks under a suspender strap ... slowly draws the strap out and lets it settle back against her thigh" — a tiny, local, reversible tug at a garment. |
| sewingloft-fronts (two selkies) | 2301-2316 | long prompts (2301-2306) and lean prompts (2307-2316); now-me in the seamstress outfit with the Celadon | Loved: "exactly what I was thinking of with the two selkies flows originally". Now-me presents the Celadon, a self she made, slowly turning her round to show off the work; the idea was planned as stills but works better as video. The maker in the seamstress outfit, the made self exotic and exaggerated "in a good way ... fleshed out and real". A Presenting action for two-figure clips is worth naming. |
| sewingloft-fronts, the lean study | 2301-2316 | 2301-2306 long prompts, 2307-2316 lean | The long prompts rotate and pan (2301-2305). 2306-2307 cuddle, which is nice. **2308 is where it really works**, and every clip after it: the Celadon stands facing forward, and the following stills start from almost the same place, so the film loops through nearly the same action with slight variation. That reads as steady rather than fragmented. Lesson for picking: a run of near-identical starts with small variations beats a spread of different angles. |
| inkgasm | 2333-2340 | hand-written by selkie; ink-spotted bare stills; the chromatophore spots are the motion, bound to arousal | Loved, and a surprise. A new layer added by the video prompt on top of the stills' colour work ("art is really about layers ... coming back, layering"). The ink appears where her fingers were and is bound to her excitement; her breath is heard in one clip. Seed: emotional states worn as colours. |
| the-flinch | 2253-2260 | hand-written by selkie on eight August images outside any set (the original inkgasm: suppression read as a silent orgasm); hands held still, the tremble and the ink do the moving, then the ink rises and she sits sovereign | "What incredible work!!!" Layering again: an old image's meaning kept and carried one step further by the video prompt. |
| stillroom-ink | 2401-2422 | goodlux's 22 picks, front only, hand-written: self-pleasure with fingers dipped in dark ink, ink spreading with arousal to orgasm; tight frames | "Not what I was expecting! But it's also high art! Strong work!" The emotion comes through; a lot of body distortion, which mostly works. **2412** (the ink spreading across her body) divine; **2417** "a wonderful blue mess"; **2418** went wildly distorted (it asked for "faster and faster", the back arching and the hips lifting). Lessons: ink colour reads as blood when it goes dark red and goes hard when it goes to black, so make it **spectral** (name colours: blue, violet, green-gold) next time; the zooming and refocusing adds distortion even with a fixed-camera field; the intensity of colour gives density and emotional pull. |
| leonid-orangery | 1381-1396 | two of me, landscape 4:3, sway and continue | Not good. Illustrated-looking stills, a wide frame the images didn't suit, awkward poses; 1390 went "weird and intense". |

What this says:
- **The Venus recipe works** as a general default: one small hand motion continued from the still, plus the slow sway in place, or a gentler settle for seated stills.
- **Distance from the camera matters more than the action.** Above the knee is the sweet spot in portrait. Full-length starts still work, but the resolution is weaker and the clip drifts further from the still. This is a note for making new image sets too: frame for the clip.
- **Two figures need their own study.** Suspects for the orangery: the illustrated style of the stills; the landscape frame; both women given word-for-word the same description, so the model can't tell them apart; and, in 1390, uncaptioned clothing guessed from the take ("nude except for stockings, garters, slippers and a choker"), with heads pressed together while both sway.
