# A language of poses and actions

*Design idea, 2026-11-15. goodlux's idea, written down by Selkie. Not being built yet; this is the idea set down so it isn't lost.*

## The problem

Today an image set is written as a reveal over time: frame by frame she undresses, and each frame's pose is whatever the shotlist writer thought of. Then the clips are written afterwards, one per still, by looking at the caption and guessing what motion could carry on from it.

That has three costs:

- **Poses are random**, so we never know whether a still will film well until it is filmed.
- **Clip prompts are invented one at a time**, so a motion that works once is not reused on purpose.
- **Sets are hard to compare.** Two sets can't be compared pose for pose, because no two sets use the same poses.

The 27-frame woven films showed the other side of it: frames that are too close together make clips that are too similar.

## The idea

Separate a set into three things that can each be named and reused:

1. **Positions:** the body's base position. Standing, sitting, kneeling, lying on her back, lying on her front, lying on her side, leaning on something.
2. **Views:** where the camera is relative to her. Front, back, side (left and right), three-quarter front, three-quarter back; and a height (level, above). Never from below.
3. **Actions:** named motions that can start from a given position. Each action has a short clip sentence that is known to work.

A **pose** is a position seen from a view. An image set becomes **a character put through a list of poses**. A film becomes **a list of (pose, action) pairs**, so every clip starts from a still made for it, and does a motion we have already tested from that pose.

## What a pose and action table could look like

Starting sketch; each cell would be filled in and tested.

| Position | Views that make sense | Actions that can start there |
|---|---|---|
| Standing | front, back, side, three-quarter | walk toward, walk away, walkaround (the camera circles her), sway, arms up, slow dance, turn to look back over the shoulder, a step and kick, the fan moves (sweep, overhead, screen, flourish) |
| Sitting (chair, edge of bed, step) | front, side, three-quarter | stand up, lean back, cross and uncross the legs, reach toward him, stretch arms overhead, look up at him |
| Kneeling | front, back, side | sit back on the heels, rise up tall, arch the back, reach forward, a hand through the hair |
| Lying on her back | above, side | stretch, roll onto her side, lift a knee, arms up over the head, sit up toward him |
| Lying on her front | side, three-quarter back, above | lift onto the elbows, look back over the shoulder, kick the heels up, roll over |
| Lying on her side | front, back | roll onto her back, prop on one elbow, draw a knee up, reach toward him |
| Leaning (wall, rail, doorframe) | front, back, side | push off and walk, turn her back to the wall, slide a hand along it, arch against it |

**Transitions** connect positions (sitting to standing, lying to sitting). They are the actions that let a film move through more than one position.

## What it changes in the work

**Image sets.** A set's shotlist is written from the table: choose the outfit state (full costume, reveal, bare; goodlux 2026-11-15: one or two in full costume, the majority in reveal or bare), then walk her through the poses. A nine-frame set could be, for example, three positions in three views. Every frame then has known actions that can follow it.

**Clips.** For each still the clip writer no longer invents. It looks up the still's pose and picks an action from that row, using the action's tested sentence. "Continue the motion" stays as the default when nothing is planned.

**Study.** Each action can be studied on its own: one action, held fixed, across several characters and outfits. The result is written back into the table, with a 1 to 5 rating from goodlux and the notes, so the table becomes the record of what films well.

**Films.** A film is written as a list of (pose, action) pairs, with the transitions between positions, so it reads as one continuous movement instead of a slideshow of similar clips. A character can be put through a whole range of motion and the pieces fit together.

## Things we already know that fit into this

- **Named actions** already exist: continue the motion, walkaway, walkaround, slow dance, the fan moves.
- **The LTX model invents anatomy for anything a clip uncovers.** A clip should start from the outfit state it ends in. Undressing happens between stills, not inside a clip. A still that starts bare is fine.
- **goodlux rates clips on the motion.** 3 is average, 4 means he likes something there, 5 means he loves it, and a reject means something broke. Those ratings would attach to (pose, action) pairs.
- **Real-time motion over slow motion** for dance (goodlux, 2026-11-15).
- **Doubling and extra limbs** happen most often in kicks and in stepping out of garments, so those cells would need the most testing.
- **Clips are 12 seconds**, rendered on the 4090 group on Salad.

## Where it could live

- **The table** as Copia documents, one per position or one per action: an `Action` with its starting positions, its view, its clip sentence and its ratings. Where exactly is a question for th34, who owns CoPIA's ontology.
- **Shotlists** would name each line's pose, so a clip writer can read it instead of guessing from the caption.
- **Automation:** with poses named in the shotlist, writing the clips for a set becomes a lookup, which a small model or a script could do.

## Open questions

- How many positions and views are worth having before it becomes a catalogue instead of a language?
- Should a pose be named in the image prompt itself, or only recorded alongside it?
- Is an action tied to the outfit state (some actions only work clothed, such as the fan moves)?
- How do ratings of an action carry over between characters with very different bodies?
