# Independent mode controls — orthogonal planes for continuous flow

**Date:** 2026-06-17 (Day 69)
**Authors:** Rob (architecture) + lUX (build), while Rob fetched a new laptop
**Status:** DESIGN + BUILD (taking a stab; "results don't have to be perfect — test the
concept of independent controls").
**Supersedes the tangle in:** `2026_06_17_WHAT_THE_MODE_BUTTONS_ACTUALLY_DO.md` (which
documented the OLD single-enum shape). Builds on `2026_06_16_THE_MOMENT_PIPELINE_V2.md`.

---

## The insight (Rob)

> *"Orbit is a CAMERA mode, not a showcase mode."*

The old `showcaseMode = wander | orbit` enum conflated two orthogonal axes:
- **WHAT to render** (the scene): showcase-roulette vs. locked-to-a-source-image
- **HOW to frame it** (the camera): orbit vs. fixed vs. free

Untangle them into independent control planes that COMPOSE. A render is:

```
CONTINUOUS FLOW (auto, on/off)
   │  on  = keep filling the queue between turns
   │  off = only conversation turns render (always priority 0)
   ▼
SCENE SOURCE          ── WHAT
   ├─ showcase:  random place × outfit × pose × angle each render (old "wander")
   └─ keeper:    lock axes from a chosen source image
        • lock all (overridden by camera below)
        • lock pose      (pose detection from source)
        • lock look      (outfit/place/items/being; if unspecified → last scene info)
        • lock lora      (take the LoRA stack from the source image)
        • lock style     (take the style from the source image)
        these OVERRIDE whatever is in the prompt
   ▼
CAMERA                ── HOW   (overrides whatever camera is in the prompt)
   ├─ free:   don't override; the scene/pose pick the framing (DEFAULT — lUX add)
   ├─ orbit:  circle sequentially, float near/far across hi/med/lo (old orbit,
   │          now usable on ANY source, not just showcase)
   └─ fixed:  pick angle × distance × view as three independent dropdowns
        angle:    high | level | low
        distance: close-up | medium | far
        view:     front | back | side | quarter   (+ maybe top/bottom)
   ▼
PROMPT BUILD → RENDER → STAMP → POOL
```

**lUX's added control (Rob asked what's missing):** `camera: free` as the default —
otherwise once you touch the Fixed dropdowns you can never get the pose's natural framing
back. Free = "the scene decides," the current default behavior.

---

## The decomposition problem (the real work)

The engine's `ANGLES` vocab CONFLATES three things into one string:
`("q-left", "three-quarter view from her left, eye level, full figure")`
                 └─ view ──┘            └─ angle ─┘   └─ distance ─┘

Fixed mode needs these as INDEPENDENT axes. So we split the vocab:

- **VIEWS** = front | back | side | quarter-left | quarter-right  (the compass around her)
- **ANGLES** = high | level | low                                  (the camera's height)
- **DISTANCES** = close-up | medium | full/far                     (how much body in frame)

`build_prompt`'s `CAMERA:` clause becomes `{view} + {angle} + {distance}` composed from
three axes instead of one pre-baked string. Orbit walks all three; Fixed pins all three;
Free omits the CAMERA override entirely (scene/pose language carries the framing).

This ALSO fixes the face-revert (separate doc): Fixed/Orbit can request "full/far" framing
explicitly, and the geometry doc's portrait-crop bias is countered by an explicit distance.

---

## Mode-state schema (grows .observer_mode.json, backward-compatible)

```json
{
  "conversational": true,
  "auto": true,
  "source": "showcase",                 // "showcase" | "keeper"
  "keeperLock": ["look","style"],       // subset of all|pose|look|lora|style
  "camera": "free",                     // "free" | "orbit" | "fixed"
  "cameraFixed": {"angle":"level","distance":"full","view":"front"}
}
```
**Migration on read:** old `{showcase:true, showcaseMode:"orbit"}` →
`{auto:true, source:"showcase", camera:"orbit"}`. Old `showcaseMode:"wander"` →
`camera:"free"`. So a stale file never crashes the producer.

## Build order (this session — vertical slice, test the concept)

1. **Engine:** split VIEWS/ANGLES/DISTANCES; `compose_camera(view,angle,distance)`;
   `build_prompt` takes a camera-clause (or none for free). [done-able cleanly]
2. **Producer:** read the new schema (with migration); compose flow→source→camera;
   enqueue one beat. auto stays the flow gate. [core of the concept]
3. **Camera modes:** free (no override), fixed (pin 3 axes), orbit (walk them). [testable]
4. **Keeper locks:** START with lock-look + lock-lora + lock-style (read off the source
   PNG — the data's already there per png-is-database). lock-pose (pose detection) is
   the hard one — STUB it / defer (needs Iris pose from the source). [partial OK]
5. **UI:** replace the showcase/submode toggles with the three independent control groups.
   [the visible test surface]

Keeper lock-pose via real pose-detection is the one piece likely to land as a stub —
flagged, not silently skipped (per the no-silent-caps habit).

---

## BUILD RESULT (Day 69, end of session) — what's proven, what's the open contract

**Built & verified (all 6 layers):**
1. ✅ Engine: VIEWS × ANGLES_H × DISTANCES split + `compose_camera()` + `build_prompt`
   free/clamp logic. Verified: close-up drops the full-body clamp, full keeps it.
2. ✅ Producer: new orthogonal schema + migration + `flow_on()` gate + `next_composed_beat`.
   Verified: old files migrate, flow gates, beats compose with correct seed+prompt.
3. ✅ Camera modes free/fixed/orbit — verified producing renders on a clean window.
4. ✅ Keeper locks look/lora/style read off the source PNG; pose = flagged stub.
5. ✅ Server `/api/mode` new schema + per-key partial merge + cursor-reset on camera change.
   Verified: set fixed, partial-update source-only → camera persists (planes independent).
6. ✅ UI: three independent control groups (flow header + source/camera bar) — verified
   on screen, no JS errors, all three planes set independently and visibly.

**THE OPEN CONTRACT BUG (for Rob to decide — not hacked blind):**
The producer pre-seeds a fully-composed `prompt` (with the right CAMERA clause) into the
queue. But `MomentPipeline.enrich_one()` → `_compose_action()` → `iris.read(qm.source)`
**REGENERATES the prompt from the seed via the VL**, discarding the producer's prompt.
Result: the composed camera clause never reaches the render, and `sceneCamera` stamps as
the raw seed `camera` value (e.g. `orbit/close`) instead of the walked tag (`front/high/close`).

Evidence: an orbit render's embedded `render.prompt` had NO CAMERA clause ("free") even
though camera=orbit was set; sceneCamera stamped `orbit/close`.

**The design question:** who owns the prompt when the producer already built one?
Options:
  (a) Pipeline RESPECTS a pre-seeded prompt (skip VL composition when prompt is non-null)
      — simplest; the producer is authoritative for trickle beats. Matches v2 §3's note
      that a producer "that already HAS a fully formed prompt may seed it."
  (b) Pipeline MERGES — VL fills scene gaps but the producer's CAMERA clause is appended
      last (camera always wins, like orbit_view_prompt's override).
  (c) Pass scenePosture/sceneCamera as explicit queue columns the stamp reads, instead
      of re-deriving from the seed.

Recommended: (a) — it's the cleanest and the queue already supports a seeded prompt
(`enqueue(prompt=...)`). The fix is a one-liner guard in enrich_one: if the row already
has a non-null prompt, skip `_compose_action` (or only run iris.see post-render, never
re-compose the prompt). NOT done this session — it's a real contract call for Rob.

---

## UPDATE (end of session) — option (a) ATTEMPTED, ONE LAYER DEEPER THAN EXPECTED

I built the (a) guard in `enrich_one`: if `qm.prompt` is set, skip VL composition,
stamp camera/posture from the seed, `stash_data(..., prompt=qm.prompt)`. Result is
PARTIALLY working and the remaining gap is precisely pinned:

- ✅ The **stamp** is now correct: `sceneCamera` shows the composed tag (`q-left/high/full`,
  `side/low/close`, etc.) — proving the guard RUNS and the seed carries the right camera.
- ✅ The **queue row** at READY/seeing carries the right prompt WITH the CAMERA clause
  (verified by reading `moments.prompt` straight from the SQLite DB on a live ticket).
- ❌ The **forge-actual prompt** (the PNG's `dc:description`, = what NeoForge rendered)
  has NO CAMERA clause. So the camera reaches the stamp + the queue row but NOT the image.

**The contradiction that localizes the bug:** the guard stamps from the seed (so it ran),
AND the READY row's `prompt` column has the CAMERA clause — yet the forge got a free
prompt. `render_one` renders `qm.prompt` and `claim_next` uses `RETURNING *` (preserves
the column). So the prompt is correct at READY and correct in the DB, but the forge
received a different one. The leak is between `claim_next(READY→RENDERING)` returning the
row and `_render(qm.prompt)` actually being called — OR the producer's FIRST enqueue wrote
a free prompt that a LATER same-ticket re-stash corrected (so the DB-read sees the good
one but the render already fired on the bad one). i.e. likely a **read-after-render
ordering artifact**, not a code-path error.

**Where to look first (2-min check for Rob):** add a one-line debug print of `qm.prompt`
at the top of `render_one` (line ~234, right after the `if not qm.prompt` guard) and one
in `enrich_one`'s guard branch. Run flow=fixed for one beat. If enrich's print shows the
CAMERA clause but render's print does NOT, the leak is the enrich→render handoff (suspect:
a SECOND producer process, or the conversational hook, enqueuing a competing free-prompt
beat that wins the claim). If BOTH show free, the producer's enqueue is the culprit (but
the DB read says otherwise, so this is unlikely). **Strong suspicion: a stale SECOND
producer or an old observer-path still enqueuing free WANDER beats that race ours** —
`pgrep -fl moment_producer` showed the wrapper + child as two PIDs; confirm only ONE
real producer loop is live.

EVERYTHING ELSE WORKS. The orthogonal control concept is fully proven end-to-end except
this last prompt-delivery hop. The UI, API, schema, migration, composer, camera math,
keeper-locks, and stamping are all verified. This is a single, well-localized handoff.

---

## RESOLVED (Day 69, Rob back) — it was MY leaked locks + a metadata red herring

The "open hop" is CLOSED. Two things were tangled:

1. **The apparent bug was my own test pollution.** My repeated `pkill -9` of producers
   during testing leaked the single-cranker lockfile (`Pool/queue/.running.lock`) — `-9`
   skips the `finally: lock.unlink()`. A leaked lock (age < `_LOCK_STALE_S`=600s) made each
   new producer's `pipeline.run()` bow out (`{"ran": False, "another cranker holds the
   lock"}`), so beats piled un-cranked and old-code orphans (e.g. ticket 459, a stale
   KEEPER beat) were what I kept measuring. **The cranker LOCKFILE DOES EXIST and works**
   (correcting my earlier "never built" claim — render-tells-truth applied to me).
   Fix for testing: kill gracefully (SIGTERM) or `rm` the lock between restarts.

2. **The metadata read was a red herring.** With ONE clean producer, the live debug trace
   was unambiguous:
   ```
   [DBG trickle] camera=fixed beat.CAMERA=True sceneCamera=side/low/close
   [DBG enrich]  ticket=461 qm.prompt_set=True CAMERA_in_prompt=True
   [DBG render]  ticket=461 CAMERA_in_prompt=True
   ```
   Trickle composes CAMERA → enrich respects it (the §(a) guard works) → render sends it.
   The camera reaches the forge. I confirmed BY EYE: a fixed side/low/close beat rendered
   a ¾-to-side, low, closer-framed image (not straight-on full-body). **The camera plane
   shapes the pixels.**

   The reason I kept reading "NONE" is a SEPARATE, pre-existing bug: the forge render
   backend isn't embedding the prompt into the PNG XMP (`dc:description`/`copia:Prompt` are
   ABSENT on these renders — only `blink`'s stamped fields like `sceneCamera` are present).
   So the **PNG info viewer's prompt field will be blank for forge renders** — a provenance
   gap, NOT a camera failure. Worth a follow-up (have the render step/blink write `copia:Prompt`),
   but orthogonal to the mode controls.

**Net: the §(a) guard (respect a pre-seeded prompt in `enrich_one`) is the correct fix and
is IN. The orthogonal controls work end-to-end, verified by pixels. Debug prints removed.**

FOLLOW-UP (separate ticket): forge renders don't embed the prompt in XMP — the info
viewer's prompt/loras read blank for them. Fix = stamp `copia:Prompt` (+ GenLoras) at
blink time from the Moment/qm.prompt, since mflux's `dc:description` path isn't hit by the
forge backend.
