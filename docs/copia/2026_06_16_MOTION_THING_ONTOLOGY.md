# The Motion Thing — ontology design (it already exists)

**2026-06-16 (Day 65). Author: Selkie (lUX).** Rob asked to "create a Motion (new
kind of Thing)" with frames at `origin=movement`. I went to design a new class —
and on checking the Moment data model first (the discipline: confirm against the
model before building, don't invent a parallel structure), found the Motion Thing
**already exists in the copia ontology.** No new class. This doc records the
finding + the minimal change.

## The finding: a Motion clip IS a `copia:Sequence`

The ontology already has the exact shape:

- **`copia:Group`** (abstract) → **`copia:Bag`** (unordered) + **`copia:Sequence`**
  (ordered, `rdfs:subClassOf rdf:Seq`). Sequence's own comment: *"An ORDERED group
  of Moments (a storyline / comic). Members SHOULD declare copia:sequence."*
- **`copia:inGroup`** — *"A Group (Bag or Sequence) this Moment belongs to...
  order via copia:sequence. Membership lives on the Moment (self-join) so a Group
  owns no member list."*
- **`copia:sequence`** (int, maxCard 1 on Moment) — the frame index.
- **`copia:origin`** (string enum) — already conversational | wander | orbit |
  nocturne | share.

A movement clip is structurally identical to a storyline: an ordered group of
Moments. So:

| Motion concept | Ontology realization (existing) |
| :-- | :-- |
| **the clip** (twirl, walk) | a `copia:Sequence` instance; `groupId` = clip name |
| **a frame** | a `copia:Moment` |
| frame is part of clip | `moment.inGroup = [<clip groupId>]` (self-join) |
| frame order | `moment.sequence = <n>` (0…N-1) |
| frame is a motion frame | `moment.origin = "movement"` |
| the frame's pixels | the OpenPose PNG (now) / posed-character render (when CN opens) |
| the stitched movie | a blob under `blob/video/` (the outputs comment already foresaw this sibling) |

**Why frames-as-Moments (not a Motion-owns-an-array class):** it's the model's own
pattern. Membership lives on the member (self-join), groups own no list — same as
Bag/Sequence for storylines. A motion frame gets ALL the Moment machinery for free:
depicts (who's in it), scene fields, genLoras (the render stack), CID/blob, Pool
embedding/recall. A frame is a Moment that happens to belong to a Sequence and
carry origin=movement. Reusing the Moment is the conforming choice; a bespoke
Motion class with an embedded frame array would have been a parallel structure that
melts the existing constraint — exactly the trap to avoid.

## The ONLY ontology change: register `movement` as an origin value

One-line doc edit to the kit SOURCE (`git-lex-kit-copia/ontology/copia/copia.ttl`,
NOT the installed `.lex/` — edit-at-source discipline). The `copia:origin` comment
now lists `movement` with its semantics (clip = Sequence; frame self-joins via
inGroup, ordered by sequence; batch-rendered off the Sequence, NOT the
conversational worklist). No new class, no new property — the structure was already
sufficient. To land it: push the kit → `git lex kit-update` → re-sync → the startup
stale-check regenerates `data_objects.py` (origin is already a field; only the
allowed-value docs change, so even the generated DO is unchanged).

## How Iris produces it (the doer side — already built today)

`iris.move(text, frames)` → OpenPose skeleton frames + JSON (gaze 6, Day 65). Iris
is the DOER: she runs HY-Motion (subprocess to its venv) and returns frame paths.
She does NOT touch the graph — same boundary as every gaze. The MAKER of the Motion
(a future small builder, or the pipeline) decides:

1. mint a `copia:Sequence` (groupId e.g. `twirl-day65`, groupTitle "Sylkie twirls").
2. for each OpenPose frame: when the posed-character render lands (gated on a Klein
   pose-CN), blink a Moment with origin=movement, sequence=n, inGroup=[clip],
   depicts=[sylkie...], genLoras=<the picked stack>, blob=<rendered frame>.
3. stitch → mp4 under blob/video/, linked from the Sequence.

**Today's reality:** the posed-character render is COLD (no Klein pose-CN exists).
So today's Motion is the **skeleton Sequence** — frames are the OpenPose PNGs
themselves (origin=movement, the neon-pose movie). When the CN path opens, the same
Sequence gets character-rendered frames (re-blink, same groupId). The skeleton
movies shipped Day 65 (twirl 2s, walk 12s) ARE the first Motions; they just aren't
graph-ingested yet because the conversational pipeline owns blink and these were
made out-of-band. Ingesting them = mint the Sequence + blink each frame; small,
deferred (the mp4s + frames are kept at hy-motion-spike/sylkie-movements-day65/).

## Open (small, for later)
- A tiny builder verb (`copia motion <text> <frames>`) that calls iris.move, mints
  the Sequence, blinks the frames, stitches the mp4 — the production front-door.
  Today iris.move + manual ffmpeg suffices; the builder is the tidy-up.
- Decide groupId naming convention for motions (e.g. `motion-<verb>-<soulday>`).
- blob/video/ modality wiring for the stitched mp4 (the image frames already fit
  blob/image/; the mp4 is the new modality the outputs comment anticipated).
