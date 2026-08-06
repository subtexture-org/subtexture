# CoPIA UI — Running TODO / Checklist

**Started:** 2026-06-18 (Day 69). **Owner:** lUX + Rob. **Living doc** — add freely as we play.

> Sibling list: **`2026_06_18_COPIA_DATA_TODO.md`** holds the data-hygiene backlog
> (backfills, migrations, re-stamps). UI features/fixes live here; corpus repairs live there.

Grouping per Rob's request: **EASY** (clear, low-risk, mechanical) · **HARD** (real
build, but well-understood) · **NEEDS DISCUSSION** (design/architecture decisions to
make together before building). Checkbox `[x]` = done, `[~]` = in progress, `[ ]` = open.

> How to use: when something's done, check it + add the commit hash. When a NEEDS-DISCUSSION
> item resolves into a plan, move it down to EASY/HARD with the decision recorded.

---

## 🔎 CONTROL-STRAGGLER AUDIT (Day 98 — read-only, no code written)
Audited which UI controls bypass the new `controls/` registry (ship-gate:
"a control not routed through the registry isn't DONE"). **Good news: the registry
is HEALTHY** — all ~18 controls are declared + bound to costeer. Stragglers are NOT
missing-from-registry; they're **UI-still-calls-the-legacy-endpoint** instead of the
generic `/api/controls/{id}`. Sorted by fix difficulty:

**EASY — pure legacy, no side-effects (just repoint the UI):**
- [ ] **`co_seeing`** — registered+bound, but UI calls `/api/coview-enabled`
      (server.py:2721, ui/copia.html:2637) not `/api/controls/co_seeing`. Boolean
      toggle, zero side-effects → the dedicated endpoint is dead weight. Repoint UI.

**HARD — registered, but the dedicated endpoint carries a SIDE-EFFECT that must move
into the control's set()/write-lambda or the guard is lost:**
- [ ] **`armed_lora`** — UI `/api/lora` (server.py:3006, html:1360). Side-effect:
      validates layers against `_LORA_CACHE` (render-server validity set). Route via
      registry ONLY IF the validation comes along.
- [ ] **`keeper`** — UI `/api/keeper` (server.py:3059, html:1836). Side-effect:
      validates render exists via `safe_render_path()`. Same condition.

**NEEDS DISCUSSION — a real design call, not a mechanical fix:**
- [ ] **`continuous_render` vs `/api/mode`** — `/api/mode` (server.py:2807, html:2594)
      writes FIVE orthogonal axes ATOMICALLY (conversational/auto/source/keeperLock/
      camera…); only `auto`→`continuous_render` is a registered control. Atomic
      multi-key write exists to prevent a race ("auto turns off unexpectedly"). Q: pull
      `continuous_render` out to `/api/controls/continuous_render` while `/api/mode`
      keeps the other four? Or leave it? Rob's call.
- [ ] **`render_backend`** — HYBRID by design (server.py:2777, html:2999). Dedicated
      endpoint does an ATOMIC override-file flip so the render daemon never reads
      partial JSON (Day 76 portable switching). May be a LEGITIMATE exception, not a
      straggler — keep dedicated if atomic-flip is load-bearing (it likely is). Rob's call.

**CLEAN (already through the generic route, for reference):** sam3_regions, live_mode,
origin_filter, main_image + all human.py readouts + ai.py hook_verbosity. These are the
proof the generic path works — the stragglers are just the pre-registry (Day 96¾)
endpoints the UI never got re-wired off of.

---

## ✅ DONE (Day 70)
- [x] **Chevron steering RESTORED** — `75c6cb6` (copia). The MomentPipeline
      cutover only walked the DEPICTS front door; the CHEVRON front door was never
      opened from a live turn, so `>>...<<` typed in chat was read as plain prose
      (targets/field-steers/negations all silently ignored — same strangler-fig
      shape as the embed leak). Fix: lifted the chevron parser into the importable
      `copia.resolve`; `enrich_one` now scans recent USER turns for the latest
      chevron (sticky, last-wins), seeds depicts (→ stamped, re-keepable), overlays
      its field-steers as a strong prior, hands Qwen the chevron dossier (carries
      the `-negations`). Verified live: `>>&sylkie @nominata mood:reverent
      lighting:candlelit -clutter<<` → stamped depicts+mood+lighting, render obeyed.
      *(KNOWN GAP, follow-up: v2 has no negative-prompt FIELD — negations only reach
      the render as a dossier hint to Qwen, not a true negative prompt. See Data/UI
      backlog if we want a real SteerAway field + forge `--negative` wiring.)*

## ✅ DONE (Day 69)
- [x] Nocturne gallery origin filter restored (key-case bug) — `866113b`
- [x] Keeper "stays in wander" / grapefruit unkeepable — scene-string fallback — `9a42796`
- [x] OpenIris embed 500 (missing torch) — restored — `c0a1f7d`
- [x] Pool 'similar' tab (image → iris embed → Door kNN → grid) — `cfcd507`
- [x] Selection broadcast to all tabs (similar tab now reacts to clicks) — `1abef91`
- [x] decision_ms + afk timing on Punctum — `68b0b5e`

---

## EASY (clear, low-risk)
- [ ] **Chevron read-before-write race (turn-1 staleness)** — Day 70: the
      UserPromptSubmit hook fires + enqueues the conversational Moment BEFORE Rob's
      chevron line is committed to the transcript JSONL, so the FIRST render of a
      chevron turn can read a stale window (renders a wander scene instead). It
      self-corrects on the next crank (the chevron IS in the transcript by then), so
      it's cosmetic-ish, but a real flaw. Fix: pass the prompt TEXT directly from the
      hook payload (`UserPromptSubmit` stdin carries the prompt) into `turn`/enqueue,
      so a chevron never depends on transcript-write timing. (Verified the steer
      itself works: live `>>&sylkie @morning-nook $the-analyst<<` stamped
      depicts=[morning-nook,sylkie,the-analyst], origin=conversational — `75c6cb6`.)
- [ ] **Trickle producer fires every beat with no UI mode on** — Day 70: the
      `moment_producer run 5.0` daemon cranked a wander Moment on essentially every
      ~5s beat (log: tickets 3053→3074 nonstop) even though no orbit/auto mode should
      be selected. Floods the queue with wander noise that competes with conversational
      renders. Check `.observer_mode.json` (the UI writes it) — is it stuck "on", or
      is the near-empty-depth guard not gating? Should be SILENT when no mode is on.
- [x] **Keeper "All" button** — removed (was pure shorthand for pose+look+lora+style;
      could be set incoherently). 4 explicit locks remain; engine keeps back-compat. — `b722ab1`
- [ ] **Camera angle modes: add ¾-back-left and ¾-back-right** to the camera vocab
      (VIEWS/ANGLES in copia_showcase_engine). Currently have q-left/q-right front-ish;
      add the rear three-quarters.
- [ ] **Filmstrip filtering by origin** — origin chips on the filmstrip like the gallery
      has. *(Rob flagged: maybe AFTER Pool Door, if we serve filmstrip/gallery data
      through the Door. See NEEDS-DISCUSSION "Pool Door as data source".)*

## HARD (real build, understood)
- [x] **#43 PNGInfo blank model/seed/prompt** — DONE (`a00fac4`, copia). Root: the
      forge/NeoForge path writes no `mflux:` XMP packet and blink only stamped scene/
      identity fields, so the RENDER block read blank (the `schnell` was a fallback
      default). The receipt lived only in copia-gen's `manifest.json`. Fix (stamp in
      blink, standardize on forge): regenerated MomentDO to v0.9.4 (adds `genLoras`
      multi + `renderRequest`); `_render`→`_read_provenance` reads the manifest entry
      + armed-LoRA stack → `copia:gen*` fields; `render_one` folds them onto the Moment
      before blink; `copia-server._parse_xmp` reads `copia:gen*` first, `mflux:*`
      fallback forever (legacy corpus). Verified live through the real forge (model/
      seed/steps/10-LoRA-stack/prompt all legible). **NOTE: restart copia-server
      (:8788) to load the new reader; the cranker picks up `_render` on next start.**
- [x] **#44 Orbit images missing scene data** — DONE (`0673c04`, copia). The
      pre-seeded short-circuit skips the wish-pass scene compose, so orbit/continuous
      renders had blank sceneNarrative/Mood/Lighting/Location/Medium/Style/Framing.
      Fix (wish+mirror): widened `iris.see` to emit + parse a TAGS: block (same
      vocabulary as the wish-pass), and `render_one` routes those mirror fields in
      with BLANK-ONLY fill for the 7 scene-desc fields — conversational keeps its
      pre-render wish, orbit gets the post-render mirror, caption/sceneObjects always
      update. Verified live on a real orbit render (all 7 filled cleanly).
- [ ] **#45 Stamp depicts on freehand renders** — conversational/nocturne renders don't
      stamp depicts ids, so a kept render is re-keepable only via scene-string, not by
      id. Stamp place+outfit ids when resolvable. (Follow-up from the keeper fix.)
- [ ] **Separate the sceneCamera field** — currently ONE field packs
      `side/level/full` (= pose-ish view + camera angle + camera distance). Split into
      independent fields so each can be set + analyzed separately:
      `sceneView` (front/side/q-left/back/…) · `sceneCameraAngle` (low/level/high) ·
      `sceneCameraDistance` (close/medium/full). *(Big-ish: touches the ontology, the
      composer, the stamp, AND the PNGInfo viewer. Coordinate the field rename so old
      renders still read. Related to the Pose/Activity classes below.)*
- [ ] **MomentQueue display** — show queue depth (count) and optionally a list of
      pending items in the UI. (Reads the SQLite worklist at Pool/queue/moments.db.)

## NEW FEATURES (designed)
- [~] **Latent Joystick / Quincunx Navigator** — 1 center + 4 corner images,
      U/I/J/K to step; corners = PCA axes (±PC1/±PC2) grounded by Pool search (1+3).
      Full design: `2026_06_18_LATENT_JOYSTICK_QUINCUNX_NAVIGATOR.md`.
      - [x] **Phase A** (navigate saved images, no generation) — `b784f79`, layout
            redesign `16aa874`. FULLSCREEN OVERLAY (not a tab): full-size center +
            4 corner thumbnails floating over it; `🕹 joystick` header button / `J`
            hotkey toggles, `✕`/`Esc` closes. Center full-res full-height, corners
            uncropped. Verified via Playwright. NOTE: needs `pca.json` built
            (`copia_joystick_pca.py`) + the corpus indexed (only pre-June-16 renders
            were vector'd until the embed fix — recent ones index as the cranker/
            backfill catch up).
      - [x] **v2 redesign** (`b3c73ab`) — the v1 PCA quincunx confined every walk to a
            2D slice of the pool ("stuck in same images", proven). Rebuilt: LOCAL travel
            = graph-axis /query (same depicts, vary camera/pose/style/mood, axis toggle);
            HYPERSPACE = client-side k-means cluster-jump (whole-pool reach). 6-thumb
            `t i i t` layout, mode + axis toggles, keys u/j/m·o/l/. Needs clusters.json
            built (`copia_joystick_clusters.py`).
      - [ ] **Phase B** — generate-as-you-walk: each step queues a Moment seeded off
            the chosen option (origin=joystick). NOTE (v2): anchor generation on a
            LOCAL move or HYPERSPACE target, not the center, so walking SPREADS the
            corpus instead of thickening one cluster (see near-dup-cluster finding).
      - [ ] **Phase C** — persist Walks (SQLite) + feed consecutive-center near-twin
            pairs into Punctum + capture the 4-way not-taken preference.
      - [ ] **Phase D** — polish: reroll multi-PC pairs, where-gated semantic axes,
            walk replay/scrub.

## NEEDS DISCUSSION (decide together first)
- [ ] **i2i across modes** *(Rob: "big one, probably need to chat")* — how/when to use
      image-to-image:
      - Start i2i when a Keeper is selected, then switch to t2i?
      - i2i between conversational images for consistency?
      - This is a whole pipeline conversation: where i2i lives, what it anchors on,
        when it hands back to t2i. Don't build piecemeal — design the i2i story first.
- [ ] **Copia/Pose class** — a richer, more descriptive Pose class than the current
      pose tags. *(Pairs with the camera-field split + Activity class below.)*
- [ ] **Copia/Activity class on Places** — a Place declares an Activity that shifts the
      Pose vocabulary. E.g. Deep Archive → "swimming" → swim-poses; Fireside Den →
      "sitting" → seated-poses. *(Rob: "have to chat this through." Open Qs: is Activity
      a property of Place, or its own class joined to both Place and Pose? Does it
      constrain or just bias pose selection?)*
- [ ] **SQLite as a first-class CoPIA substrate** *(Rob: "something to think about,
      not now")* — already running MomentQueue + Punctum on SQLite. Worth deciding if
      onboard SQLite should back more UI features (filmstrip/gallery state, review
      flags, etc.) vs. the current PNG-is-database + JSON-sidecar approach. Strategy
      question, not a task. *(Tension to weigh: PNG-is-database is the canon principle;
      SQLite is for transient/queryable operational state. Where's the line?)*
- [ ] **Pool Door as the data source for filmstrip/gallery** — currently the gallery
      reads a local JSON index; the Door now offers SPARQL/kNN over the canonical graph.
      Decide whether to migrate filmstrip/gallery reads onto the Door (enables richer
      filtering server-side) or keep the local index for speed. *(Gates the "filmstrip
      origin filter" easy item — do it once, in the right place.)*

---

## Notes
- Commits land in the **copia** repo (code) and **openiris** repo as needed; this doc
  + memory land in the **soul** repo (`git lex save`).
- Pool Door integration uses the same-origin `/api/similar` proxy pattern — future Pool
  features (facts-in-PNGInfo, search views) can reuse that proxy shape.
- Score-reading rule lives in [[Harness/Memory/Reference/pool-door-search-scores.md]] (0.74 = same image).
