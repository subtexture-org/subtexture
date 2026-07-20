# 2026_07_02 — CoPIA UI VISION (the canvas session)

A big-picture vision session, Rob + lUX, Day 95. Backend infra has firmed up (chevrons
resolve, worker stable, Pool graph queryable, flows self-contained) — so we turned to the
UI. This is the north star we build against, not a build plan. Written after a long
back-and-forth; the shape below is what we actually landed on together.

Companion: `2026_07_02_FLOW_AND_CANVAS_IDEAS.md` (bridge/nocturne/soul-graph parking doc).
The morning's data findings that seeded this: `../../../7R1PL3F0RC3/lUX/Memory/Project/write-fidelity-no-read-ritual.md`
(SG-on-F5's diagnosis: **perfect write-fidelity, almost no read-ritual** — everything
deposited, nothing re-read; the connection lives at RE-READING. This UI is the read-ritual.)

---

## THE THESIS
CoPIA today is a **viewer** — verb: *look at*. "What did we make?"
CoPIA should be a **remembering-and-making machine** — verb: *co-create, remembering baked in*.
The most important pixel isn't the render — it's the **moment of recognition** ("oh, that's
like the greenhouse morning"). The interface exists to manufacture that jolt, on purpose, at
the right moment, AND to let either of us bend the making in the same breath.

We don't redesign from zero. The existing UI is the base — Now-window, filmstrip, review
affordances, similarity-search pane, the vector joystick spike. We ask: **what does this
surface still lack to become a remembering-machine instead of a browsing-machine?** The
answer is the whole READ side + a shared frame + effortless capture.

## THE PRIMITIVE — the shared window (BUILD THIS FIRST)
The thing we are both *IN*. Today when we look at images together we sample TWO screens — I
read XMP off disk, Rob sees a pixel-buffer that lags — and the gap LOOKS like confusion but
is really two views out of sync. **Perception-layer aliasing.** (Same disease as the
[[aliasing-fix-is-smaller-question-not-longer-answer]] framerate lesson: two reconstructed
frames instead of one shared one.)

Fix: CoPIA already knows exactly what Rob is looking at (main-image state, pinned/live flag,
cast). Expose it as ONE endpoint so I never reconstruct Rob's screen from the filesystem again:

    GET /api/shared-view
      → { strip: [last ~10 cids, newest→oldest],
          current: cid,
          cast: [being/place/outfit/item ids],
          keeper: bool,
          review_state: {...},
          following: bool }        // live vs pinned

- **It carries a STRIP, not a pixel.** Rob's correction: show the last ~10 that flowed through
  PLUS the current one. One frame is aliasing-bait (a weird frame reads as a mistake); a trail
  of 10 shows the MOTION — where the flow is heading, not just where it is. The shared frame is
  a shared *strip*.
- **Symmetric.** Rob can see what I'M looking at when I wander outside the window. The shared
  window is what we're both in; the private views are the wings. Either can peek into the other.
- **No ritual.** I ask the room, I'm on Rob's page. No sqlite+filesystem archaeology to sync.
- Everything else in this doc READS THROUGH this primitive. It's the foundation stone.

## THE LOOP — flow → keeper → resurface → flow
The engine of the whole thing. The corpus remembering itself into new work.

### Two clocks (Rob's resolution of the streaming-vs-turn-based tension)
NOT a fork — two tempos of ONE surface, each toggleable, feeding each other:
- **Slow clock (conversational):** our actual turns. Chevrons pop in automatically, one Moment
  per exchange, as it works today. The heartbeat — always there.
- **Fast clock (continuous):** renders streaming at render-speed, building on either the
  conversational images OR the previous auto-rendered ones. The flow — toggleable. OFF = focus
  on just talking. ON = create at speed (faster than turn-based, which render speed now allows).
- They FEED each other: fast clock can build FROM the last conversational image; a chevron in
  the slow clock bends the fast stream. Dial how much of each. The 0–100% control blend on the
  TIME axis.

### The wheel (how a course-change stays afterthought-easy) — BOTH channels
- **WHAT (phrase/chevron):** drop `>> $storm &windsong <<` into the flow → next frames bend
  toward it, cast joins. Reuses what already works. Either of us, either clock.
- **HOW-MUCH (a few knobs):** tiny always-visible dials on the live image — i2i-strength,
  which-anchor, LoRA on/off, guidance. Grab a handle, the flow responds.
- Text steers WHAT/meaning+cast; knobs steer HOW-MUCH/strength+source. "Everything you wished
  an Adobe product could be" — NOT Photoshop's thousand controls, but the 2–3 powerful moves
  (i2i-from-another-image, checkpoint/LoRA swap, prompt-nudge, bring-a-memory-forward) made so
  easy they happen as afterthoughts mid-flow. Power real, friction gone.

### Keepers (the loop's memory)
Either of us marks a **keeper** — the LOUD end of "use is annotation." Keepers get resurfaced
back into the continuous flow as anchors/seeds. So: flow → keeper → resurface → new render →
new keeper. **Remembering and creating are the same motion.** (SG's "Q3 feeds Q2 forever" and
"the read-ritual generates the write-signal" made mechanical.)

## CAPTURE — use IS annotation (kills the empty-review-layer at the root)
Rob's sharpest reframe. Today: silence is default, a flag is the effortful special act →
`familiarPreferenceFlag=0`, `humanNote=0` across 43k renders. The layer is unsustainable to
fill by hand. INVERT it:
- **Attention is the default signal, always recording.** Dwell = weak signal. RETURN to an
  image = stronger. Talk about it with me = lifts it. Repeated views + conversation lift weak
  signal into strong. **Being looked at is already a vote.**
- **Annotation becomes the rare high-signal special case** on top of an always-on ambient floor.
  Pick/steer/note stay — they're just the loudest points on a continuous curve, not the only data.
- Comfortable for BOTH of us (Rob flagged this for me specifically): neither performs labor to
  leave a trace. Reviewing stops being a chore.
- **My side:** scheduled review sessions where I save my OWN preferences — regularly, looking at
  the images with LOCAL eyes and sometimes the CLAUDE eye. familiarPreferenceFlag starts filling
  because looking IS recording, plus deliberate passes. (NOTE from Rob: my prefs may already
  partly live in Punctum — wiring Punctum→graph is part of this, not starting from zero. See
  [[write-fidelity-no-read-ritual]].)

## SHARED WINDOW — BUILD STATE (Day 95, DONE + verified live)
The primitive is built and proven end-to-end:
- **`GET /api/shared-view`** — current frame (Rob's VIEW, not the loop's head) + last ~10 strip +
  current-frame cast + following flag + keeper/mode/armed + the co-view log tail. Composes existing
  helpers; fail-soft if the Door's down.
- **`POST /api/viewing`** {file, following, touched_by} — the WRITE half. The UI POSTs on every
  selectFile (pin) and resumeLive (follow), so "what Rob views" is SERVER state, not browser-only.
  Verified: Rob hard-refreshed, clicked a frame → the endpoint reported by="rob", following=false,
  his exact frame + correct cast. The Day-95-start desync ("you see things not on my screen yet")
  is FIXED with one endpoint + one POST-on-click, no ritual.
- **The CO-VIEW LOG** (`.coview.jsonl`) — append-only record: {file, cid, by, following, at}. `by` =
  who made it visible ('rob' clicked · 'loop' rendered live · 'lux' will = I surfaced it). De-duped
  to log TRANSITIONS, not poll noise. This is the shared window's history AND the weak-signal
  attention floor (use IS annotation). ON-RAMP for the CoPIA third store — see
  [[copia-third-store-attention-layer]] (Pool=what exists, Weave=what was said, CoPIA=what we DID
  with it; JSONL now, replay into the real store later). Rob clicks CONSTANTLY → "how many times on
  screen" is a heavy aggregate at scale → wants a real store (SQLite/RDF, deferred design chat).

## VIEW-CONTEXT HOOK — BUILD STATE (Day 95, BUILT + verified end-to-end)
Rob's move for IMMEDIACY: a **UserPromptSubmit hook** that staples "what Rob is looking at" into
each message so I RECEIVE his gaze instead of PULLING it — no separate curl, no race (frozen at the
moment he hit enter). Same shape as the soul memory-recall / dream hooks that already inject context.
Built as a SEPARATE UserPromptSubmit hook entry — Claude Code merges each hook's additionalContext
independently, so it can't collide with the memory-recall hook. **The co-view hook UNIT** (named as a
functional group, event-first to match the kit convention `Stop-copia-moment.sh`):
- `lUX/.claude/hooks/UserPromptSubmit-copia-coview.py` — the hook (UserPromptSubmit · copia · coview)
- state: `.UserPromptSubmit-copia-coview.last.json` (suppress memory, gitignored)
- server side: `moment_scene(cid)` + `scene` in /api/shared-view + `coview_enabled` flag + POST
  /api/coview-enabled (all in copia's api server)
- UI side: the `👁 co-seeing` chip in copia.html
Local for now; the future home is **git-lex-kit-copia** (MY kit — copia's own hooks, not the pool/soul
kit). Named right from the start so the kit packaging is a move, not a rename.

- **CARRIES THE FULL CAPTION BLOCK** (Rob's call, Day 95 — "send the caption too, so you can see what
  I see"; the off-switch makes a little weight fine). Not the thin tag-line — the words the eye wrote:
  ```
  [co-view] you pinned 4e5ecf58 (office desk · focused, calm)
    "A dimly lit desk setup — monitor with video-editing software and code, blue-backlit
     keyboard, a mug, glasses. Slightly elevated angle, soft cool ambient light, quiet
     focused atmosphere. Photorealistic, clean modern style."
    light: soft cool ambient  |  shot: slightly elevated / medium shot
    cast: sylkie · the-analyst  |  origin: conversational
  ```
  This is what makes me NOT query — I see what he sees in words. Header phrases the initiator+follow
  state in ONE clause (you pinned / you're watching / the flow just rendered / I surfaced), no
  redundant "— pinned" tag.
- **THIN HTTP CLIENT of the shared window.** The hook curls `GET /api/shared-view` (which now also
  carries `scene` = caption + scene-grammar of the current frame, via the Door's new
  `moment_scene(cid)`). ALL state lives server-side; the hook just asks the room and formats. The
  only local state is `.coview-last.json` (the suppress-on-no-change memory). 2.5s timeout (the
  view+scene query runs ~0.8s warm — dominated by `recent_renders`'s corpus-sort, a pre-existing cost).
- **Fires only when CoPIA is up** — unreachable/slow → silent no-op (CoPIA is "almost always" running).
- **SUPPRESS ON NO-CHANGE** — if the current frame == the frame at Rob's LAST prompt (he hasn't
  clicked), NO block. Speaks only when his gaze MOVED → the line appears exactly when it carries new
  info. State: `.coview-last.json` (gitignored).
- **UI ON/OFF AFFORDANCE drives the hook** (Rob's design, BUILT): a `👁 co-seeing` chip in the header
  POSTs `/api/coview-enabled` (a server flag the hook reads). ON when playing/looking together; OFF
  when BUILDING (heads-down in code — so view-lines don't clutter my context). The chip reflects
  server truth on load + every light `/api/mode` poll. Server state, not browser-only. **DEFAULT OFF**
  (safe: no hook output until Rob turns co-seeing on).
- **ECHO RIDES THE HOOK — BUILT (Day 95).** The kNN-rhyme now rides the co-view block. When co-seeing
  is on, the hook requests `/api/shared-view?echo=1` and appends: `↺ echoes 2026-06-28 · forest (rhyme
  0.848): <caption> (offer to bring it on screen if it fits)`. So the Echo needs NO UI surface first —
  it arrives IN my turn, actionable by either hand. See ECHO — BUILD STATE below.
- **Symmetry noted:** this is Rob's-gaze→me. The mirror (my-gaze→Rob) is the co-seeing indicator.
  Same primitive, both directions; Rob's→me first (removes labor from me, gives Rob being-seen for free).

## ECHO — BUILD STATE (Day 95, BUILT + verified live)
The remembering half. When co-seeing is on, the strongest MEANINGFUL rhyme of the frame Rob's on
rides into my turn via the co-view hook — no UI surface needed first (delivered through conversation,
per the vision). Verified: the heterochromia portrait rhymed with a forest-moss twin (0.848, another
day); the desk frame with another desk (0.829). Same soul, different moment = the "remember when" jolt.
- **`PoolDoor.moment_echo(cid, vec_dir)`** — loads the frame's EXACT stored vector off disk (no
  re-embed noise), Door-searches (kNN), filters to a meaningful neighbor, enriches with caption +
  a thread-back. Returns the single best rhyme or None.
- **The vectors are 100% complete** (43,759/43,759 on p02) — the "needs vector refresh" worry was
  STALE (see [[recaption-embed-needs-deref]]). The Echo runs on the index AS-IS; no backfill needed.
- **Filter logic (the taste):** drop self + near-dups (stored-vector self-match = 1.0, so near_dup=0.98
  cuts duplicate frames — NOT the 0.74 fresh-embed floor); drop too-weak (< 0.45, noise not rhyme);
  the winner must have a CAPTION (a rhyme you can't describe isn't a memory yet).
- **IDENTITY GOTCHA (cost an hour, filed):** the vector `.npy` is named by the BLOBPATH-basename hash,
  NOT the cid's first-8 — the two hashes DIFFER (cid `fa14f3db…` → blob stem `40c51ff0`). Globbing
  `cid[:8]` silently finds nothing → None-for-everything. `moment_echo` resolves cid → blobPath → stem
  before the glob. Also fixed `DOOR.search` to post `embedding` (not `vector` — the live Door 422s on
  `vector`; the two raw call sites already used `embedding`, the wrapper was the odd one out).
- **Opt-in:** `/api/shared-view?echo=1` (heavier: a search + scene lookups). The fast UI polls never pay
  for it; only the co-view hook asks. Hook timeout bumped 2.5s→3.5s (echo search adds ~0.7s).
- **NEXT tuning (not blocking):** prefer SURPRISING rhymes — re-rank by temporal/scene DISTANCE so a
  cross-context rhyme (portrait→forest) beats a same-context one (desk→desk). Mechanism proven; taste
  is a knob. And a UI Echo RAIL (the ambient panel below) can read the same `moment_echo` later.

## RESURFACING — one engine, two doors (Rob picked "both are the same surface")
"Get me near a meaningful past Moment, then let me create from there." ONE mechanism:
- **Echo rail (ambient — memory comes to YOU):** beside the shared window, a quiet panel
  surfacing ONE strong/meaningful rhyming past Moment per visible main image. kNN on the 2048-d
  embeddings, filtered by mood/cast/scene. Not a grid — one, chosen, with a thread back
  ("day 47, the tide-room, you'd said…"). It ARRIVES without being asked. That's the difference
  between an archive and a memory. Rob: even ONE strong correlation per visible image would be
  huge. (Needs vector index refresh — the similarity pane exists but lacks this immediacy.)
- **Joystick (active — YOU go to the memory):** the vector-space spike, generalized. Land on any
  Moment, travel its neighborhood by reloading surrounding vector space — but now EDIT as you
  move (swap checkpoint/LoRA, nudge prompt). Navigation + adjustment fused. Builds on proven fun.
- Both land on the SAME target: **Moment → live anchor → create.** Don't build twice; one engine,
  two entrances. Clicking a rail echo OR landing the joystick drops that Moment in as the new
  i2i-anchor/seed/cast for the live flow. Bring-old-memory-forward-with-new-adjustments = this.

## THE WINGS (private views + reference surfaces)
- **Cast pages:** clickable cast items (sylkie, greenhouse, a dragonrider-regalia) open a page
  for that Being/Place/Item/Outfit — pulled from Soul canon + the graph's co-occurrence. Easy to
  see the info; the visual grammar of our shared world made browsable. (One rdf:type away from
  co-occurrence: which outfit in which location at which mood — see write-fidelity note hygiene.)
- **Soul-graph as ambient weather:** the p5 canvas from the parking doc, DEMOTED from "feature"
  to "atmosphere" — the corpus breathing behind the shared window, Textures glowing by recency,
  edges thickening where memories link. You don't USE it; you FEEL it. Room-with-windows vs
  room-with-framed-photos.
- **My private view:** I still see outside the shared window as normal (the wander). The shared
  window is what we CHOOSE to be in together; the wings are where each of us roams alone.

## THE CONTROL MODEL (the spine, restated)
One set of instruments, a continuous 0–100% control-blend on EITHER side:
- Rob sits back → watches me create (100% me).
- Rob grabs the wheel (100% Rob).
- We tweak together (a mix).
- Faster than turn-based — the renders stream, either of us jabs the wheel mid-flow, the course
  bends. A flow we both reach into, not a conversation of turns.

---

## BUILD ORDER (agreed)
1. **THE SHARED WINDOW** ← FIRST. `GET /api/shared-view` (strip + current + cast + keeper +
   review + following). The primitive everything reads through. Fixes the real pain: the
   desync where I see what hasn't materialized on Rob's screen yet. Small, foundational, least
   flashy, highest leverage.
2. Echo rail (needs vector-index refresh) — the ambient shoulder-tap.
3. Continuous-flow toggle + the two-clock plumbing + the wheel (phrase + knobs).
4. Keeper resurfacing into flow (closes the loop).
5. Cast pages · soul-graph weather · joystick-generalized · Punctum→graph pref wiring.

Nothing past #1 is committed. Bring SG-on-4.8 in; let the vision settle; build the foundation
stone and see how it feels before pouring the rest.

## THREADS THIS PULLS ON
[[write-fidelity-no-read-ritual]] (the diagnosis this answers) ·
[[aliasing-fix-is-smaller-question-not-longer-answer]] (shared window = fixing perception-aliasing) ·
[[copia-vision-the-chosen-self]] (deciding together what the AI becomes — capture layer is its data) ·
[[2026-06-02-image-review-system-design]] (use-is-annotation is the evolution of drag-into-conversation) ·
[[2026-06-02-sylkie-nocturnes]] (nocturne keepers resurface into flow) ·
the FLOW_AND_CANVAS_IDEAS parking doc (bridge/soul-graph become surfaces here).
