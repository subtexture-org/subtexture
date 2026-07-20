# 2026-06-21 — LoRA Flow Debug Loop + Cruft Map (Day 76)

A long debugging loop chasing "LoRAs appear in the tray but don't reach the render."
Captured here because (a) it touched OLD code — the LoRA tray dates from the early
observer era — and there's accumulated cruft + multiple drifted pathways, and (b) we'll
forget the details. This is both a record of the loop and a list of future targets.

## The presenting symptom
Rob armed LoRAs in the UI tray (Cheerleader, Eliska, + two opaque-hash ones) but renders
kept coming out with a DIFFERENT set (EBLeightonAG/William_Stout/frazAG/Gamebook — the
config "seed" list). The tray *listed* fine but didn't *flow* to the render.

## Root cause (fixed this session)
I caused it last session. When I added per-profile render backends, I made the profile's
`loras` field a LIST and had the engine PREFER it over the armed tray — so arming in the UI
wrote `.armed_lora.json` but the engine threw it away and used the config list. Classic
multiple-pathway decoupling.

**Fix (Rob's call): the armed tray is the SOLE source of which LoRAs render.**
- Tray armed → exactly those render. Tray empty → base (honest, no LoRA).
- Removed ALL per-profile LoRA render-logic: no seed list, no `loras:false` policy.
- Profiles now carry only `arch` ("4b"/"9b") as METADATA for later analysis, not steering.
- Arch safety is STRUCTURAL, not a flag: a forge only serves its own folder's LoRAs, so a
  4b server's tray can only show 4b names. Switching backend re-lists that server's folder.

Touched: `copia_showcase_engine.armed_lora_flags` (drop policy+seed → pure tray read),
`moment_pipeline._lora_flags` (same), the render step (removed PROFILE_LORAS strip block + cfg
read), `copia.config.json` (local/remote profiles: dropped `loras`, added `arch`),
`copia-server.render_backend_state` (drop `_lora_summary`, surface `arch`).

**Proven fixed in PIXELS:** direct `_render` call → sidecar shows the armed 4 + they
visibly apply (a Shiba Inu in a cheerleader outfit — Cheerleader LoRA + a hash LoRA clearly
loaded and fought the prompt; comedic but conclusive).

## The debugging loop itself (why it took so long — meta-lesson)
I proved the CODE correct ~6 ways (`_lora_flags()` returns the tray; `_render` calls it;
no shadow module; right outputs_dir; right `.armed_lora.json`) while the OUTPUT stayed
wrong. The trap: I kept reading RENDERS without confirming which PROCESS/path produced them.
The breakthrough was the producer log — it showed the producer was ONLY trickling beats
(no `render=` lines for 50s+), so a DIFFERENT drainer was rendering the seed-4 tiles. The
definitive test was bypassing every daemon: call `_render` directly in a fresh process and
read its sidecar → armed tray, confirmed. Lesson (again): trust the running OUTPUT by PATH,
and when code-looks-right-but-output-wrong, find WHICH process/path actually produced the
artifact before touching more code. [[render-tells-truth-both-ways]]

## CRUFT + FUTURE TARGETS (the real value of this doc)

1. **Beat-baked lora_flags vs live tray (still partially live).** `next_composed_beat`
   (continuous/wander) composes `lora_flags` at BEAT-CREATION time via `armed_lora_flags`
   and bakes them into the beat dict (engine line ~723 `lora_flags(or None=armed)`). The
   pipeline's `_render` IGNORES beat flags and reads the tray live (good) — but the
   beat-baking is now dead weight that confused this whole debug. TARGET: rip beat-carried
   `lora_flags` out of `next_composed_beat`/`build_prompt`/`render_with_stack` entirely;
   the tray is read at render time, period. The showcase `render_with_stack(lora_flags=...)`
   parameter is legacy from when showcase rendered inline.

2. **TWO render entry points still exist.** `moment_pipeline._render` (the live pipeline
   path, FIXED) and `copia_showcase_engine.render_with_stack` (the old showcase inline
   render). Both shell the render step; both can compute LoRA flags. The showcase one is largely
   superseded by the pipeline but still callable. TARGET: confirm nothing live calls
   `render_with_stack` anymore and retire it (or make it a thin wrapper over the pipeline).

3. **Multiple drainers race the queue.** During this session: the producer, the
   conversation turn-hook (`moment_pipeline turn`, fires per UserPromptSubmit), AND
   transient render subprocesses all touch the queue + render lock. A `pkill -9` mid-
   render orphaned `.render.lock` (dead PID 22016) → every new render waited 5 min for a
   lock that never freed → **the UI looked hung.** TARGET: stale-lock auto-reclaim should
   check PID-liveness on the RENDER lock too (we did this for the queue ticket lock in #67,
   but the file-based `.render.lock` in the render step still does the dumb 5-min wait). Make
   the render step check if the lock-holder PID is alive and steal it instantly if dead.

4. **Tray cache can show wrong-arch LoRAs during a backend switch.** `list_loras()` caches
   the last successful `/sdapi/v1/loras` fetch in `_LORA_CACHE` and serves it on a transient
   miss. During the `copia-up restart` Rob briefly saw 9b LoRAs in the tray (stale cache
   from the pre-restart remote query) even though active=local. Harmless + transient, but a
   real decoupling: the tray cache isn't keyed by active backend. TARGET: key `_LORA_CACHE`
   by active profile/url, or clear it on backend flip, so the tray never shows another
   backend's LoRAs.

5. **`.armed_lora.json` is shared across backends.** One tray file, so flipping remote↔local
   carries your 9b picks into a 4b context (names won't resolve → base render). We accepted
   this (you re-pick on switch; the tray only shows valid names anyway). TARGET (optional):
   per-backend armed trays (`.armed_lora.<profile>.json`) if cross-contamination bites.

6. **genLoras stamps as a comma-joined string, not a multi-value Bag** (#114) — still open;
   cosmetic, right LoRAs wrong RDF shape.

7. **LoRA failure detection (Rob's ask, → ties to #115).** Some 9b LoRAs "never worked" —
   wrong model, left on the server. Forge logs `[LORA] Loaded NAME … skipped N keys`:
   `skipped 0` = clean arch match; `skipped >0` / "not found" = broken/wrong-arch. A
   `copia lora-test` could, per LoRA: render base vs base+lora at a fixed seed, check
   skipped-keys + an embed-distance (iris) → classify load-ok / no-effect / broken → dump
   the broken. This is the natural first behavior of the hash-keyed `copia:Lora` graph
   object (#115): each node carries verified `loadStatus` + `effectMagnitude`. NEW TASK.

## Resolved this session (after the doc was first written)
- **Backend switcher is now a DROPDOWN** (was a click-cycle button — Rob wanted to SEE the
  ports/servers). Shows `remote :7860 · 9b` / `local :7861 · 4b`, tinted by arch (9b jade,
  4b blue), picking flips live + triggers `fetchInventory()` so the tray refreshes to the
  new arch immediately (addresses crumb #4 in practice). Playwright-verified. (#117)
- **UI hang root cause** was the stale `.render.lock` (dead PID, orphaned by a mid-render
  `pkill -9`). Cleared it + did a clean `copia-up restart`. Crumb #3 (PID-liveness on the
  render lock) is the durable fix, still open.
- **9b-in-tray** Rob saw was the stale `_LORA_CACHE` served during the restart churn —
  transient, confirmed gone after restart (tray = 12 4b LoRAs, active=local). Crumb #4 is
  the durable fix (key the cache by active backend), still open.

## ACTUAL ROOT CAUSE (resolved — read this first)
After much churn I blamed config seeds, env snapshots, beat-baking, two render paths — all
red herrings. **The real cause: THREE orphaned `moment_producer` daemons.** My hand-restarts
(`pkill` + relaunch) kept leaving survivors (the uv-wrapper gotcha), and the stale ones —
carrying the OLD config (with the deleted `local.loras` seed) baked into their frozen
`_COPIA_CONFIG_JSON` env — were the ones rendering the seed-4 tiles. The CODE was correct
the whole time (`MomentPipeline.from_config()._lora_flags()` always returned the armed tray).

**How it was finally caught:** (1) a dated probe line in `_lora_flags` — when it fired with
the armed tray, the live code was proven correct; (2) `pgrep -f moment_producer run | wc -l`
returned **3**. Killed all → relaunched exactly one → seed-4 gone, armed tray flows, verified
in pixels + sidecar + a live UI tray-edit landing in the next render.

**The discipline (bank it):** after ANY daemon restart, COUNT the processes
(`pgrep | wc -l`) and VERIFY new code loaded (a probe/version line) before trusting it. I
trusted "I restarted it" ~5 times while a survivor served stale code. Use `copia-up restart`
(proper pattern-kill), NOT hand-pkill. This is the [[reference_copia_server_restart_uv_wrapper_gotcha]]
memory's exact failure mode — re-learned the hard way.

## Operational notes
- The whole session I hand-restarted daemons (NOT the up script) → orphaned lock + crufty
  state. Clean recovery = `cd ~/repos/shoresinger/copia && ./scripts/copia-up restart`
  (down+up, picks up code, proper pattern-kill). USE THIS after code edits, not hand-pkill.
- `copia-up restart` does NOT reset the backend override (render-backend.json persists), so
  active stays where you left it (local this session).
- Steps: at 8 (config + renders). Left as-is per Rob.
