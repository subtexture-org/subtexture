# Weekly Maintenance Report — copia — 2026_07_12

Automated dead-code + hotspot scan (copia-maintenance). READ-ONLY — this is a
report; nothing was changed. Skim, decide what to cut, tell me. The point is to
never argue about dead code from scratch again — it's surfaced here every week.

## Deprecation markers — flagged for removal in the code itself  (10)

- src/copia/api/server.py:213  DEPRECATED (Day 101, 2026-07-11): mflux is DEAD (~1 month gone). This whole
- src/copia/api/server.py:255  # DEPRECATED (Day 101): "guidance" is mflux/pre-sdapi vocab — send path now
- src/copia/api/server.py:290  # DEPRECATED (Day 101): "guidance" is mflux/pre-sdapi vocab — send path now
- src/copia/api/server.py:316  DEPRECATED (Day 101, 2026-07-11): mflux is dead; the send path is now sdapi-native
- src/copia/api/server.py:336  DEPRECATED (Day 101, 2026-07-11): mflux is dead. This display reader carries mflux-era
- src/copia/api/server.py:810  # marked DEPRECATED on Day 86 when the gallery + filmstrip cut over to the Pool GRAPH
- scripts/copia_meta.py:45  # DEPRECATED (Day 101): mflux is dead; "guidance"→GenGuidance is pre-sdapi vocab. The
- ui/canvas.html:150  <!-- DEPRECATED (Day 101): "guidance" is mflux/pre-sdapi vocab; send path now uses cfg_scale. TODO: 
- ui/canvas.html:215  // DEPRECATED (Day 101): entry.guidance is mflux/pre-sdapi; send path uses cfg_scale. TODO: read ent
- ui/copia.html:1737  // DEPRECATED (Day 101): 'render.guidance' is mflux/pre-sdapi vocab — the send path

_Orphaned scripts = not imported/referenced by other code. Some are legitimate hand-run CLIs (launched by name, not imported) — treat this as 'worth checking', not 'definitely dead'._

## Orphaned scripts — no references outside the file  (25)

- scripts/copia-backfill-loop.sh  (no references outside itself)
- scripts/copia-nocturne-night  (no references outside itself)
- scripts/copia-cid-backfill  (no references outside itself)
- scripts/copia-inspect  (no references outside itself)
- scripts/dummy.png  (no references outside itself)
- scripts/copia-lora  (no references outside itself)
- scripts/copia_resonance.py  (no references outside itself)
- scripts/copia-label.py  (no references outside itself)
- scripts/punctum-ab.py  (no references outside itself)
- scripts/copia-canvas  (no references outside itself)
- scripts/copia_emojikey_bridge.py  (no references outside itself)
- scripts/copia-backfill-intent  (no references outside itself)
- scripts/thumbnail_backfill.py  (no references outside itself)
- scripts/copia-view.py  (no references outside itself)
- scripts/copia-sweep  (no references outside itself)
- scripts/copia-nocturne  (no references outside itself)
- scripts/copia-review  (no references outside itself)
- scripts/copia-field-audit  (no references outside itself)
- scripts/copia-probe  (no references outside itself)
- scripts/copia-stats  (no references outside itself)
- scripts/meet-cora.py  (no references outside itself)
- scripts/copia-backfill-origin  (no references outside itself)
- scripts/copia_pool_referrers.py  (no references outside itself)
- scripts/copia_pool_move.py  (no references outside itself)
- scripts/prefetch-models.sh  (no references outside itself)

## Dead config keys — declared but not read  (1)

- paths.transcripts  (key not read in any source file)

## Hotspots — largest files (refactor/split candidates)

-   3178 lines  src/copia/api/server.py
-    662 lines  scripts/copia_emojikey_bridge.py
-    660 lines  src/copia/resolve.py
-    506 lines  src/copia/pooldoor/client.py
-    496 lines  src/copia/moment.py
-    424 lines  scripts/copia_meta.py
-    398 lines  src/copia/ontology.py
-    376 lines  src/copia/base.py
-    362 lines  src/copia/flows/orbit.py
-    359 lines  scripts/punctum-ab.py
-    347 lines  src/copia/cli/cosee.py
-    332 lines  src/copia/controls/costeer.py

## Hotspots — most-churned files, last 90 days (change magnets)

-   60 changes  copia.html
-   56 changes  scripts/copia-server.py
-   31 changes  src/copia/api/server.py
-   31 changes  src/copia/moment_pipeline.py
-   28 changes  scripts/copia_showcase_engine.py
-   24 changes  ui/copia.html
-   17 changes  src/copia/pooldoor/client.py
-   15 changes  src/copia/config.py
-   15 changes  src/copia/iris/iris.py
-   13 changes  src/copia/spike/worker.py
-   12 changes  src/copia/poolqueue/client.py
-   12 changes  src/copia/moment.py

## Per-tick loops — while/sleep/poll/interval (the 'lags the UI' class)  (21)

- src/copia/substrate.py:98  while True:
- src/copia/api/server.py:1503  while True:
- src/copia/api/server.py:2067  while True:
- src/copia/api/server.py:2100  while True:
- src/copia/api/server.py:3161  threading.Thread(target=httpd.shutdown, daemon=True).start()
- src/copia/api/server.py:3168  threading.Thread(target=_continuous_loop, daemon=True).start()
- src/copia/flows/orbit.py:357  time.sleep(SLEEP_SECONDS)
- src/copia/flows/drift.py:100  time.sleep(SLEEP_SECONDS)
- src/copia/flows/fireworks.py:89  time.sleep(gap)
- scripts/punctum-ab.py:234  if(el){el.classList.add('flash');setTimeout(()=>el.classList.remove('flash'),140);}
- scripts/copia_meta.py:104  while True:
- ui/canvas.html:248  setInterval(poll, POLL_MS);
- ui/copia.html:1094  if(n>0) setTimeout(()=>tryseed(n-1), 300); };
- ui/copia.html:1095  setTimeout(()=>tryseed(3), 250);
- ui/copia.html:1098  setTimeout(()=>{ try{ joystickFrame.contentWindow.focus(); }catch(_){} }, 100);
- ui/copia.html:1610  setTimeout(() => { btn.title = 'Re-scan server LoRA inventory'; }, 2000);
- ui/copia.html:1880  if(hint){ hint.classList.add('show'); setTimeout(()=>hint.classList.remove('show'), 1200);
- ui/copia.html:3159  setInterval(poll, 2500);
- ui/copia.html:3160  // Background tabs throttle setInterval (browsers slow it to ~1/min or pause it),
- ui/cora/cora-panel.js:84  setTimeout(tick, 110);
- ui/joystick/index.html:124  function flash(t){ const h=$('hint'),o=h.textContent; h.textContent=t; setTimeout(()=>h.te

