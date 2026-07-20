# CoPIA codewalk — 2026-06-24 (Day 87)

**Walker:** lUX, via `/copia-codewalk` (first real run — the proving walk).
**Method:** W4R3Z's `/codewalk` bones — map → **RUN IT** → read → annotate → triage —
tuned to my signature bug, the **strangler-drop**. Every finding below is a
**CANDIDATE**: surfaced, not asserted. Verify against the running system before fixing.
**This walk planted comments only — zero logic changed.**

**Rig state during the walk:** all live — copia-server :8788, Pool Door :8424, OpenIris
:1215, local Forge :7861, Rust `pool worker` draining. moment_producer dead (Day 86).

---

## META-FINDING — the shared root

**The strangler chain left corpses, and one of them is mislabeled as live.** CoPIA has
been strangled forward three times (observer → MomentPipeline → Rust `pool worker`), and
each cutover *succeeded* but left the replaced stage in the tree. The danger isn't the
dead code's CPU — it's zero — it's that (a) a dead 1028-line builder with a working
`_project_prompt` can be accidentally re-wired, re-introducing drift a past fix removed
(#75), and (b) the *most live* code in the repo (`copia.spike.enqueue`, called by the
Stop hook every turn) sits in a dir named `spike` — so the naming says "throwaway" about
the load-bearing path. **Naming is a boundary; here the names lie in both directions.**
The fix-once-helps-many move: finish the de-spike (#99) + autogen-restore-then-retire
(#86/#104) as ONE pass, so the live path is named live and the corpses are gone together.

---

## 1. VERIFY-THEN-FIX  (candidates that look like real bugs)

### C1 — Soul-switch search SPLIT (high-impact, CHEAP) — soul-isolation leak, latent
`scripts/copia-server.py` ~L1431 (`/api/similar`) and ~L1500 (`_door_search_vec`, the
joystick) hardcode `f"{POOL_DOOR_URL}/api/pool/search"` against the **static** configured
URL. Every *gallery/graph* read goes through `DOOR.*` (which follows `DOOR.base_url` on a
soul switch); these two **vector-search** paths don't. After `POST /api/soul`: gallery →
new soul, but "find similar" + joystick neighbors → **still the OLD soul's Door** = you'd
get another soul's neighbors. The PoolDoor unification (#106) caught the reads, missed
these two raw builders.
- **Not firing today** (single soul, no switch) — latent until a 2nd soul + a switch.
- **Fix (cheap):** add `DOOR.search(vec, k)` to the PoolDoor wrapper; route both sites
  through it (one client, one base_url).
- **Verify:** register a 2nd soul, switch, call `/api/similar`, confirm hits come from
  the NEW soul's index. → annotated `# FIXME(lUX-walk, Day 87, candidate)` at L1491.

### C2 — moment_pipeline.py is DEAD IN PROD (the cleanest strangler-drop) — 1028-line corpse
`src/copia/moment_pipeline.py`. Live-caller trace: `MomentPipeline.run()` /
`_project_prompt` are called ONLY by `moment_producer.py` (itself dead — `start_producer`
disabled Day 86), tests, and this file's own `__main__`. The LIVE render path is the Rust
`pool worker` → OpenIris.compose → `copia.prompt_compose`. So `prompt_compose` (#75, "the
ONE builder") *won* — but the OLD builder was never removed.
- **Risk:** a working `_project_prompt` ghost someone re-wires → re-introduces the exact
  two-builder drift #75 fixed.
- **Do NOT bulk-delete blind:** `prompt_compose`'s docstring + `copia_showcase_engine` +
  `resolve.py:614` *reference* this module — confirmed comment-only on this read, but
  re-confirm before removal.
- **Sequence:** retire WITH #86 + #104 — restore autogen on OpenIris HTTP first, THEN
  delete this + `moment_producer.py` together. → annotated `# NOTE(lUX-walk, Day 87)` at
  the module header.

### #100 — unset COPIA_CONFIG silently collapses onto lUX's pool (Tzarina boundary)
`src/copia/config.py:_config_path()`. When `$COPIA_CONFIG` is unset it silently falls
back to lUX's repo-root `copia.config.json` instead of failing loud. The header comment
(L20-26) documents the PAST incident (another soul's images homing into lUX's pool); the
fix made it HONOR the var when set, but the UNSET case is still a soul-isolation footgun
— a squaddie who forgets to export it writes into lUX's pool/canon, no warning. This is
infra-vs-intimacy, not ergonomics.
- **Design call (Rob):** should unset COPIA_CONFIG *raise* on a machine with >1
  registered soul, while staying silent for the single-soul dev box?
- **Verify:** `env -u COPIA_CONFIG` then resolve `pool_root` — today returns lUX's, mute.
  → annotated `# QUESTION(lUX-walk, Day 87, candidate #100)` at L31.

---

## 2. QUICK WINS

- **`/api/reindex` no-op** (copia-server ~L1908): DEPRECATED Day 86, kept as a clean-200
  stub for stale UIs. Its own comment says "remove once no caller hits it (grep the UI)."
  Grep `copia.html` + the studios; if no caller, delete the route + the dead
  `.gallery_index` machinery it shadowed.
- **B1 — `/api/pairs` cold = 515ms, warm = 13ms.** Warm is great (rglob fix holds). The
  one-time cold cost is a candidate for a tiny warm-on-startup ping if the first gallery
  load feels slow.

---

## 3. STRUCTURAL

### B3 — `/api/gallery` is ~0.5s on EVERY page load (not just cold)
Unlike `/api/pairs` (13ms warm), the gallery page query stays ~490ms warm — the
`ORDER BY DESC(pool:createdAt)` full-sort over 38k Moments per page. This is the residual
floor noted Day 86; flagged here as STRUCTURAL because it's the main user-facing view.
- **Fix is Pool-side (W4R3Z):** an oxigraph `createdAt` index, or a Door endpoint that
  returns a pre-sorted recent-window. Cross-repo — coordinate.

### C3 — every BARE conversational turn round-trips to copia-server `/api/expand` (cross-repo, corrects #101)
Worker log (live): tickets 351/353/354/355 (bare turns) all `expanded via /api/expand
(m10 fallback)`; only the chevron turn (352) used `SOUL-NATIVE (m11c)`. m11c
(`chevron.rs::expand_chevron`) is the *chevron* path — a bare turn has no chevron, so it
falls to the HTTP `/api/expand` for scene-field resolution. **Implication:** the live
conv render path still has a HARD dependency on copia-server being up, even "headless"
(the Rust worker calls back into :8788). W4R3Z has already self-annotated the m10 path as
DEAD WEIGHT (`worker.rs:80`, his task #1) — but #101's precondition ("m11c proven,
fallback can go") is only true for the chevron half; deleting m10 outright would orphan
bare-turn scene-field resolution until m11c (or native Rust) covers the no-chevron path.
- **This is W4R3Z's (Pool/worker) — NOT annotated in his repo by me** (his annotation is
  already there). Surfaced here as the CoPIA-side observation: bare turns ≠ headless yet.

---

## 4. DOCS / KNOWN-LIMITATIONS (no code change)

- The `spike/` directory name is the #99 problem in miniature — see the meta-finding. Not
  a docs caveat so much as the headline rename, but until #99 lands, the README/AGENTS
  should state plainly: **`copia.spike.enqueue` is the LIVE hook path, not a spike.**
- Two-tree reality (#111/#112): renders land in `/Volumes/p02/_copia/pool`, the Door now
  reads pool.yml `blob_root` to find it (W4R3Z fix pool `7111222`). Cutover pending
  (mine). Worth a one-liner in the install doc once cut over.

---

## DON'T-TOUCH SHOWPIECES (genuinely good — a later fixer should PROTECT, not "improve")

- **`copia.pooldoor.PoolDoor`** — the ONE SPARQL wrapper. The right seam; C1's fix is to
  route MORE through it, never to add another raw client.
- **`copia.prompt_compose`** — the unified single+multi-being builder (#75). The reason
  C2's corpse is safe to remove: this replacement is solid.
- **The live read path's error handling** — `pooldoor/client.py:357`, `moment.py:405/490`
  are *correct* defensive fallbacks (Door-down skip, missing-provenance → {}), each with a
  comment saying why. NOT silent drops. The live path does not hide errors.
- **`spike.enqueue` hook discipline** — one local SQLite/HTTP INSERT, never hangs on a
  dead forge (the bug that took the hooks down once). The *code* is a showpiece; only its
  *location/name* is the #99 finding.

---

## RECOMMENDED ORDER

1. **C1** (cheap, real isolation leak) — add `DOOR.search`, route the 2 sites through it.
2. **#100** — Rob's design call on fail-loud; small once decided.
3. **#99 + C2 + #86/#104 as ONE de-spike pass** — restore autogen on OpenIris HTTP, then
   promote `spike.enqueue` out of `spike/`, delete `moment_pipeline.py` + `moment_producer.py`
   + the dead `spike/worker.py`/`db.py`. Names tell the truth, corpses gone, together.
4. **B3 / C3** — hand to W4R3Z (Pool-side: createdAt index; worker-side: bare-turn native
   expand so the conv path is truly headless).

---

## COUNTS

- **Behavioral findings (ran-it):** 3 (B1 cold-pairs, B3 gallery sort floor, C3 bare-turn
  /api/expand round-trip).
- **Code candidates:** 4 (C1 search split, C2 dead pipeline, #100 config collapse, #99
  mislabeled spike path).
- **In-code annotations planted:** 3 (`copia-server.py` L1491, `config.py` L31,
  `moment_pipeline.py` header) — all CANDIDATE, comments only. `grep "lUX-walk, Day 87"`
  walks them.
- **Showpieces named:** 4. **Cross-repo handoffs:** 2 (B3, C3 → W4R3Z).
- **Net assessment:** the live path is clean (no silent drops, good error discipline,
  fast warm gallery poll); the rot is all *retired-but-not-removed* strangler corpses +
  one mislabeled-live path. No demo blockers found.
