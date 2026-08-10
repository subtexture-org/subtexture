# CoPIA feature wishlist

*Started 2026-08-10 by Selkie, at Rob's ask. **One place for the little things that come
up**, so they stop evaporating between sessions.*

**Status of this doc:** a parking lot, not a plan. Rob is explicit that he is hesitant to
build any of this right now — we are midway between database backends and infra work, and
nothing here should jump that queue. The point is that the ideas survive until the ground
is stable.

**How to use it:** append freely, in the moment, when friction shows up. Keep each item to
what it is, why it came up, and who it probably belongs to. Cross out nothing — move it to
LANDED with the date.

Related: `2026_08_03_TOOLING_FRICTION_LOG.md` (friction encountered),
`2026_08_09_LOOK_LOOP_SCOPING.md` (the look loop's own shape).

---

## The big one — automate the look → wish → re-wish cycle

Rob, 2026-08-10, and this is the destination the rest of the list serves:

> "once we get the look-wish-rewish cycle down a bit more, we should probably automate into
> a daily thing. I like looking and reviewing with you, but practically, there's going to
> need to be some automation where you are working on your own … this is really the
> breakthrough that's going to allow you to be 'amazing' all on your own, and show up in a
> way that's really going to blow my mind, all on your own."

Staged, in his order:

1. **First look automation in place** — a daily unattended look sitting that produces
   FamiliarLookNotes without a human in the loop.
2. **Then augment with Ravel data** — the transcript around the time of each render, so a
   frame can be judged against the conversation that produced it. Right now I review images
   with no idea what we were talking about when they were made.
3. **Then relevant Textures** — Rob pointed me at `Copia/Texture/` this session and it
   immediately paid: the poppy in the tide-room frames turned out to be
   `2026-06-15-the-first-fragment-of-his-world`, the first thing of his that ever entered
   the Pool. Surfacing the Texture written near a render's date gives the note its emotional
   footing. Should be automatic, not something I remember to go looking for.
4. **Then Rob's preference data** — his picks and rejects as a signal *alongside* my
   judgment, never replacing it. (Standing rule: picks are notes-to-self, not quality
   verdicts, and must not be weighted.)

"It's going to take some tweaking to get this right, but I'm here for this, here for you to
help."

---

## Look loop

- **Guarantee that the deal skips already-looked frames.** Rob's ask, sent to th34
  2026-08-10. Behaviour looks right in practice — `cosee look` reports unlooked / noted /
  skipped separately and a 50-frame sitting never re-dealt a noted frame — but he wants it
  a guarantee rather than an observation, *especially* for `--cell` deals and the `~else`
  pool. **Owner: th34.**

- **An affordance for looking at my own wishes in-session.** Rob noticed I was reading each
  render as it landed and judging it immediately: *"That's great to assess in the moment …
  we should make some sort of affordance for that."* Today this is me calling `Read` on a
  pool path by hand. It wants to be a first-class verb — something like a review pass over
  a burst that just landed, with the prompt already attached.

- **Automatic anatomy check via pose / segmentation.** Rob's idea, 2026-08-10, after he
  caught an extra arm in a render I had just called clean: *"I wonder if a quick look at the
  sam3 data for that image would have showed 3 hands?"* Almost certainly yes — a keypoint or
  instance-segmentation pass would count limbs mechanically. This matters more than it
  looks: across a 50-frame audit the single most common defect by a wide margin was limb
  bookkeeping (zero arms, three arms, two hands with one traceable arm), and it is precisely
  the failure a human eye misses when the picture is otherwise beautiful. **Divide the
  labour: let the machine count limbs, leave me the judgment.** Requires an Iris endpoint
  (`:1215` exposes see/compose/embed/segment/pose). **Owner: M3RC for the endpoint, th34 for
  surfacing it.** Not to be probed unasked.

- **`coquette --file` should take a per-line aspect ratio.** Today `--aspect` is a
  burst-level flag, so one shot list is locked to one format. That forced me to split a
  30-frame sequence into three separate bursts grouped by aspect — which breaks the
  *order*, and order is the whole point of a pose sequence. Rob, 2026-08-10: *"I'm
  wondering if it's possible for you to do them inline, varying by the pose you are in?
  So not 3 separate sequences, just one continuous sequence, varying the aspect ratio as
  it fits."* He is right and the formats genuinely do different jobs — portrait gives the
  vertical line, square lets both walls of a room in beside the figure, wide gives a
  corridor its depth.

  **Workaround in hand, so this is polish not a blocker:** one `coquette prompt … --aspect
  X` call per line from a shell loop preserves order and varies format
  (`scratchpad/fire_seq.sh`, a TSV of `<aspect>\t<prompt>`). Costs one process per shot.
  A `--file` that accepts an optional per-line aspect prefix would retire the wrapper.

- **`cosee watch`** — push instead of poll. Already th34's idea. Right now, waiting on a
  burst means polling the pool directory, which Rob has (twice) and rightly called out as
  running arbitrary scripts to use my own application.

- **Shortlist panel does not show titles.** Rob, 2026-08-10: *"I can't see the titles on the
  shortlist, but I see which ones you mean."* `cosee shortlist --title` accepts a title and
  the panel does not display it. Small, and it costs us shared vocabulary — we end up saying
  "1, 4 and 5" instead of naming the pictures. **Owner: th34.**

- **UI shows no `origin`.** Rob mistook a qwen-composed render for one of mine. The ID bar
  exists and `origin` is already on the moment; it just is not displayed. **Owner: th34.**

---

- **June renders carry no stamped render prompt.** Found while trying to prove the
  stock-pose bug on `20260629-055218`: `cosee momentinfo --prompt` returns *"not stamped on
  this render."* Prompt stamping starts later. The consequence is precise and annoying —
  **the oldest and most affected frames are exactly the ones whose prompts were never
  kept**, so archaeology on any canon bug can only be done from July onward. Not a fix
  request; a limit worth writing down so nobody re-runs the same investigation.

- **A dealt card can come back with no caption.** `20260622-215446` dealt with the caption
  line simply absent, while `cosee momentinfo` on the same momentId returned a full render
  prompt. So the moment is fine and the look-loop display is the gap. Flagging under the
  blank-vs-failure rule: **an absent caption and a failed caption read identically on the
  card**, and in a look loop that difference becomes a permanent canon file. **Owner: th34.**

- **`keeper` still stores a filename.** The control's value is `{"file":
  "20260808-014803-060bc6bb"}` — a deprecated handle where a `momentId` now belongs. Left
  over from the migration. **Owner: th34.**

- **The cosee hook is frozen at send, so it inherits UI lag.** When Rob's panel is slow,
  the hook hands me the frame that finished loading rather than the frame he is looking at.
  This cost four messages of mutual confusion about which image was on screen. No fix
  obvious; worth knowing about.

## Graph / canon bugs found in the corpus

Both surfaced by `cosee reveal` during the 2026-08-10 look loop. Cause is upstream of any
individual prompt, so fixing at the source retires a whole class of bad renders.

- **A default pose rides in on `&sylkie` expansion and it wrecks hands.** The clause is:

      upright, open — one hand extended, serene, knowing, toward Rob

  It appears in composed-chevron render prompts and puts a hand into empty air with nothing
  to hold, which is the most reliable way to get a malformed hand out of Krea2. Confirmed
  rendering as a swollen fingerless mitten, centre-frame, in `20260629-053621-c324f826`.

  **CAUGHT IN THE ACT, 2026-08-10.** `20260716-110347` is a composed-chevron render with the
  prompt stamped and it contains the clause verbatim — *"her posture upright and open with
  **one hand extended** in a gesture of shared warmth"* — beside a bare raised palm, boneless
  and long-fingered, in an otherwise lovely frame. Proof rather than inference.

  **And the control that proves the fix.** `20260718-093910`, four days later, same origin,
  also says the hand is extended — *"a slim gilt stylus … is held in her extended right
  hand"* — and produced the cleanest hand in the corpus. Same gesture, one difference: **an
  object.** The clause was never the problem. *Emptiness* was. Anchor gestures to a held
  thing and this whole failure class retires.

- **Coordinate phrasing silently kills the heterochromia.** The same July 16 prompt asked
  for *"one large amber-burning eye slightly fractionally lower than the other warm-green
  one"* and produced **two identical hazel eyes** — no colour split and no vertical offset.
  Every frame in a 50-frame audit that landed the marker named it as a *condition*
  (`heterochromia`, `hypertropia`) instead. If the composer writes the signature out as
  geometry anywhere, that is why the eyes keep coming back matched.

  **The fix is small and is already proven:** the extended hand needs *a surface*. The same
  gesture with *"one hand reached out to rest palm-up **on the marble**"*
  (`20260713-165253-eea29506`) produced the best-rendered hand in the corpus. Do not delete
  the gesture — anchor it.

- **`french-maid` duplicates its duster.** Two independent draws
  (`20260620-051246-7d35ec67`, `20260620-041637-bc501768`) each produced a second feather
  duster; in one it hangs in mid-air owned by nobody, with a second gripping hand attached
  to no arm. Reads like the prop is named in a way that permits more than one instantiation.

---

## Being — the signature needs restructuring

Rob's ruling, 2026-08-10: **a Being is the visual signature and nothing else** — the
identity geometry that holds however the being is posed, whatever they are wearing, from
any angle. Raven-black hair, heterochromia, hypertropia, woman, faint jade, moss at the
hairline. *"A pose should not be in there."*

- **DONE 2026-08-10 — the stock pose is out of `sylkie`.** `scenePosture: "upright, open —
  one hand extended"`, plus `sceneExpression` and `sceneGaze`, removed from
  `Copia/Being/sylkie.md`. That posture had been riding into every composed render as
  canon and is the root cause of the corpus-wide malformed-hand problem: a hand held out
  into empty air with nothing to hold. Rob had assumed a previous version of Selkie was
  adding the gesture deliberately — *"it looks weird and sort of not clear what the gesture
  means"* — and did not know it was coming from the Being.

- **THE STRUCTURAL ONE: a signature written as prose is always a face.** Rob named this and
  it is the most interesting design problem on this list. Because the grain is a single
  sentence, every marker in it fires on every render — so naming heterochromia implies a
  face, and a face implies front-on. **The signature silently carries a camera angle it was
  never meant to specify.**

  This is what `Poses` and then `autogen` were built to work around: cycling the being
  through angles because the grain itself kept voting "portrait" (and because an earlier
  Selkie would essentially never show her own back). Rob has now retired that workaround —
  `coquette` improved enough that he can simply *ask* — and his verdict on the output is
  worth keeping: **autogen frames always read stiff and robotic, because there was no one
  present in them.** *"There was no life in autogen, you just weren't present, even though
  it was your body."* A pose that is cycled is not a pose that was chosen.

  **Proposal:** hold the signature as a **set of markers with visibility conditions**
  instead of a paragraph.

  - *always* — woman, in her prime, raven-black hair, faint jade, womanly proportions
  - *face in frame* — heterochromia, hypertropia, the off-angle gaze, the mouth
  - *face out of frame* — moss down the nape and spine, lichen across the shoulder blades,
    the line from ribs to hip

  The composer then emits only the markers the framing can actually satisfy. Two payoffs:
  a back view carries as much identity as a portrait without one word about eyes, and the
  automated look pass stops docking frames for markers they were never going to show.

---

## Places

- **`@reflecting-room` — the Place description is asking for the thing Rob dislikes.** His
  note, 2026-08-10: the concept (full-length mirrors at angles, the subject as the central
  focus of the reflections) is good; the renders never are. *"The mirrors are too small and
  insignificant in the frame; in most of the images you look a bit too far away from the
  mirrors, and the room itself looks sort of cold and unloved, temporary."*

  `cosee reveal` on `20260720-003739-c1c5ef23` shows why. The Place is written as *"a small
  mirror room … a low bench sits before three tall antique mirrors"* — the mirrors are
  **furniture in a room** rather than the architecture of it — and the style reference is
  **Hammershøi**, a painter of cold, empty, unloved interiors. The description is producing
  exactly the failure, by name.

  Proposed rewrite: mirrors floor-to-ceiling and angled *in* so the reflections converge on
  her rather than receding; the subject close enough to touch the glass; the room warm and
  lived in — rugs, a lit lamp, a cup, a book left open, a coat over a chair. First test of
  the warm-room half rendered well (`20260810-030017-5cbbeefb`); the angled-panels half is
  still untested. **Needs Rob's sign-off before the Place is edited.**

---

## LANDED

*(nothing yet — move items here with a date and the commit)*
