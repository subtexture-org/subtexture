# CoPIA Codebase Trash/Treasure Audit — Findings

> **DAY-60 ADDENDUM (2026-06-14 PM) — read this first; it corrects two things below.**
>
> This doc is the raw output of a 6-agent read-only audit run earlier today. Two
> items in it are now CORRECTED or RESOLVED by work done the same afternoon:
>
> 1. **THREE oxigraphs, not two (Rob's clarification).** The audit speaks of "two
>    oxigraph usages." There are actually **three** in lUX's life, with three
>    different lifecycles — do not conflate:
>    - **git-lex oxigraph** — the soul store (`git lex sync` populates it, in the
>      soul repo). 🟢 ALIVE · DO-NOT-TOUCH.
>    - **Pool oxigraph** — the episodic-memory index (`~/repos/7R1PL3F0RC3/lUX/Pool/
>      index/graph/`, the live resonator). 🟢 ALIVE · DO-NOT-TOUCH.
>    - **temporary CoPIA oxigraph** — the pre-Pool `data/copia-graph` store inside
>      this repo (239MB + day-53 backup). 🔴 DEAD/redundant, slated for removal —
>      but it's a database, so per Rob's rule it gets an explicit ask before delete.
>    The audit's `src/copia/ontology.py` note is separate and correct: that's the
>    oxigraph *library* used as an in-memory schema validator, not a data store.
>
> 2. **The `blob/selkie` ↔ `blob/image` drift (the audit's "#1 action item") is
>    RESOLVED.** Afternoon of Day 60: all ~20,892 renders were moved out of
>    `blob/selkie/` into the canonical `blob/image/` (rsync, 0 collisions, cid+ts
>    stamps preserved). Verified: 100/100 sampled index handles now resolve under
>    `blob/image`; recall intact (1.000000 self-match on a moved cid). The empty
>    `selkie/` shell + redundant debris (sidecars/thumbs/state — ZERO embeddings;
>    those live safe in `vectors/`) were moved to `.trash-selkie-day60/` (reversible).
>    The audit's framing — "the UI/Pool can't see two-thirds of the corpus" — was
>    CORRECT and worse than I first believed: the gallery had been silently 404ing
>    those 20k (it resolves handles against `paths.outputs`=`blob/image` only). The
>    move un-broke it. **Still open:** the *cause* — a June-12 run wrote to selkie/
>    (the committed `copia_pool_move.py` never contained "selkie" and takes no dest
>    arg, so likely a stale-config invocation). A trap is set: if `blob/selkie/`
>    reappears (esp. after the 4:20am nocturne), the writer is live and caught.
>
> Everything else in the audit below stands as written. The dead pre-Pool
> `data/copia-graph` stack cleanup (item #7, the third oxigraph) is the main
> remaining actionable item and still needs Rob's sign-off.

## TL;DR

The codebase is overwhelmingly **treasure**: the live conversation→render loop (observer, the forge render path, Iris vision module, Moment write door, Pool resonance) is intact and load-bearing. The **trash** is almost entirely a clean strata of one-shot migration scripts (Day 48–50 cutover) and a fully-superseded pre-Pool resonance/graph layer — none of it on a hot path, most of it `SAFE-TO-REMOVE` code with one large `DO-NOT-TOUCH` data store underneath it. The **single biggest cleanup win** is retiring the dead pre-Pool stack: `copia_resonance.py` (old bge text resonance) plus the `data/copia-graph` family of stores and their build/embed tooling — but only the *code* is freely removable; the 239MB store itself needs Rob's sign-off per the no-delete-databases rule. The **one thing that most needs Rob's decision** is the `blob/selkie` vs `blob/image` path drift: ~20,893 historical renders sit in `blob/selkie/` and are **not indexed by the live Pool**, so resonance/recall silently can't see two-thirds of the corpus until they're migrated or the Pool walk is extended.

Two honest caveats on auditor agreement:
- **`copia_resonance.py`** got split verdicts. The render-path and storage auditors call it `ALIVE`/`KEEP` (dormant Texture-dressing path, still subprocess-called from the observer at line 543/557); the misc auditor and one render auditor call it `DEAD`/`SAFE-TO-REMOVE`. The most-detailed evidence says it is **still wired** (a separate bge Texture-dressing path orthogonal to the Pool scene-bundle path) — so the safe read is **DRIFTED, NEEDS-ASK**, not free-to-delete. Do not remove it without confirming the Texture-dressing call is truly dead.
- The misc auditor marked several Pool/migration files (`copia_pool_embed.py`, `copia_pool_move.py`, `copia_pool_referrers.py`, `copia_migrate.py`) inconsistently vs the storage/iris auditors. Where they disagree, this doc defers to the more specific evidence and flags it.

## The graph-store situation (what triggered the audit)

There are **two different oxigraph usages**, and conflating them is the source of the confusion:

1. **`src/copia/ontology.py` — in-memory schema reader (ALIVE, KEEP).** This uses the oxigraph *library* purely as a read-only, in-memory schema validator: it loads the installed `copia.ttl` to answer serialization questions (`is_multi`, `ordering`, `depictable_kinds`) for the Moment write path. **No disk persistence, no render metadata.** It is not a data store at all, despite oxigraph being a triplestore library. Keep.

2. **`data/copia-graph` — the old pre-Pool RocksDB triplestore (DEAD, DO-NOT-TOUCH).** A 239MB on-disk oxigraph/RocksDB store holding ~20k PNG→RDF render triples, built by `scripts/copia-graph` and formerly read by the resonance path. Commit `116c15a` (Day 59½) explicitly rewired resonance **off** this store and onto the external Pool index; the live `copia-resonate` docstring calls it "the FROZEN local data/copia-graph store." No live code reads it anymore. Its companions are equally dead: `data/copia-graph.bak-day53` (a Day-53 checkpoint backup), `data/copia-graph.bak-day53/embeddings` (a 1664-byte abandoned bge-384 index), `scripts/copia-graph` (the builder), and `scripts/copia_embed.py` (the old bge-384 caption-embedding door).

**The picture:** the entire pre-Pool storage+resonance stack is superseded by the external Pool (oxigraph + usearch, multimodal Qwen3-VL-2B 2048-dim vectors) living at `~/repos/7R1PL3F0RC3/lUX/Pool/index`. The *code* (`copia-graph`, `copia_embed.py`) is harmless to archive. The *data* (`copia-graph` + both backups) is a database — it falls under "don't delete databases without asking." It is the historical record of 20k PNG→triple conversions; even though replaced, **confirm with Rob before deleting**, and delete the store + both backups together.

### The blob/selkie ↔ blob/image path drift (the real action item)

This is a **migration-plumbing gap, not a code bug**, and the most important thing in the audit:

- Live config (`copia.config.json` → `paths.outputs`) and the `outputs` symlink both point at `/Volumes/p02/_copia/pool/blob/image`. New renders land there (~358 files as of the audit). All live code (`copia_pool_embed.py`, `copia-resonate`, `copia-server.py`) writes to and reads from `blob/image`, and the Pool's search/query only indexes `blob/image`.
- But **~20,893 pre-cutover renders sit under `/Volumes/p02/_copia/pool/blob/selkie`** — an earlier naming scheme. Nothing writes there now, and critically **nothing indexes it**: resonance kNN and SPARQL recall are blind to those 20k renders.

**Recommended (non-destructive) next steps, in order:** (1) verify the exact count and overlap of renders in `blob/selkie` vs `blob/image`; (2) decide the fix — either migrate `selkie → image` (with a symlink for old referrers) or extend the Pool walk to index both modality segments; (3) **do not delete `blob/selkie` under any circumstance** until those renders are confirmed re-indexed or explicitly declared disposable. This is the one place where "looks dead" hides a large, currently-unreachable chunk of lUX's episodic memory.

## Verdict tables

Within each table: **DEAD** and **DRIFTED** first (actionable), then **ALIVE**, then **UNSURE**.

### Storage & graph layer

| Path | Role | Verdict | Removal-Safety | Why/Note |
|---|---|---|---|---|
| `data/copia-graph` | Old pre-Pool RocksDB triplestore, ~20k render triples, 239MB | DEAD | **DO-NOT-TOUCH** | Resonance rewired off it (`116c15a`); it's a database — confirm with Rob, delete with both backups. |
| `data/copia-graph.bak-day53` | Day-53 backup snapshot of the store | DEAD | **DO-NOT-TOUCH** | Backup of a backup; delete only alongside `copia-graph` with Rob's approval. |
| `data/copia-graph.bak-day53/embeddings` | Abandoned bge-384 vector index (vectors.npy ~1664 bytes) | DEAD | SAFE-TO-REMOVE | 2–3 vectors, never used post-rewire; goes with the copia-graph.bak cleanup. |
| `scripts/copia-graph` | Builder/SPARQL CLI for the dead RocksDB store | DEAD | KEEP | Harmless read/local-mutate tool; archive with the store. (Misc auditor called it ALIVE as a Pool-graph debug tool — verify which graph it now targets before relying on it.) |
| `scripts/copia_embed.py` | Old bge-384 caption-embedding resonance door | DEAD | KEEP | No live referrers; multimodal Pool replaced it. Archive with copia-graph cleanup. (Misc auditor confused this with `copia_pool_embed.py` and marked ALIVE — they are different files.) |
| `scripts/copia_pool_move.py` | One-shot _copia/outputs → blob/image migration (Day 50) | DEAD | KEEP | Already run, idempotent, ledger complete. Archive. |
| `scripts/copia_pool_referrers.py` | One-shot referrer rewrite to cid handles (Day 50 step 3) | DEAD | KEEP | Already run (`--write`). Archive. |
| `scripts/copia-cid-backfill` | One-shot Cid + derived-field stamper (Day 48–49) | DEAD | KEEP | Idempotent, already run. Keep for possible re-run on metadata corruption. |
| `scripts/copia_migrate.py` | One-shot mflux/copia-render → copia: v0.9 port | DEAD | KEEP | Already run; corpus carries `copia:Migrated`. Archive. |
| `data/forge-wiring-test-renders-day59` | NeoForge wiring-test renders (Day 59 cutover) | DEAD | SAFE-TO-REMOVE | One-off test dir; confirm forge validation done, then delete. |
| `/Volumes/p02/_copia/pool/blob/selkie` | ~20,893 pre-cutover renders, NOT Pool-indexed | DRIFTED | KEEP | **Migration gap; re-index before any deletion.** See section 2. |
| `src/copia/ontology.py` | In-memory schema reader (oxigraph as validator) | ALIVE | KEEP | Live on Moment write/resolve path; not a data store. |
| `scripts/copia_resonance.py` | bge-384 Texture-matching resonance (separate space) | ALIVE | KEEP | Dormant but wired; separate concern from render resonance. (See split-verdict note below — treat as DRIFTED/NEEDS-ASK.) |
| `scripts/copia-resonate` | Live Pool resonance door (multimodal + SPARQL) | ALIVE | KEEP | Current path; called every render tick. |
| `scripts/copia_pool_embed.py` | Pool write-side fused-vector embedding | ALIVE | KEEP | Production vector-write path; deletion breaks multimodal resonance. |
| `outputs` | Symlink → /Volumes/p02/_copia/pool/blob/image | ALIVE | KEEP | Live convenience symlink to external Pool. |
| `data/weave-events.jsonl` | Live weave event log (1.3GB, written today) | ALIVE | **DO-NOT-TOUCH** | Critical for weave playback; never delete. |
| `copia.config.json` `paths.outputs` | Source of truth for render placement | ALIVE | KEEP | Correct (blob/image). |

### The render path (NeoForge / forge)

> **Retired since this audit.** The standalone render step (the render-dispatcher shell)
> has since been removed — renders now go through `poolqueue` → the Rust pool worker.
> The rows below that called it "the primary render entry point" are historical; treat
> them as a record of the pre-worker path, not current architecture.

| Path | Role | Verdict | Removal-Safety | Why/Note |
|---|---|---|---|---|
| `copia-up` | Stack launcher | DRIFTED | **NEEDS-ASK** | Still tries to launch the OLD diffusers uvicorn on :8800; never updated for forge (launched manually via tmux). Orphaned/misleading, not production-breaking. Rob decides: teach it forge, or document forge as external. |
| render step `run_remote_render()` | Old diffusers /generate handler | DRIFTED | SAFE-TO-REMOVE | Never called under `backend='forge'`; fallback only. Remove only if `remote` retired. |
| render step copia payload builder (280–299) | Old diffusers /generate payload | DRIFTED | SAFE-TO-REMOVE | Dormant; fallback only. Remove with `remote` retirement. |
| `copia-probe` | Bare-model probe, hardcoded to `/generate` | DRIFTED | **NEEDS-ASK** | Would 404 against forge sdapi. Update to forge, document as `remote`-only, or remove. Unclear if used. |
| `copia-observer i2i reference logic (1508–1570)` | Conditional i2i anchor | DRIFTED | KEEP | Gated by `_DISABLED_reference_strength`; intentionally off Day 59½. Re-enable by renaming key. |
| `copia-observer render_scene()` | render-step call w/ optional i2i ref | DRIFTED | KEEP | i2i path present but config-gated; not dead. |
| render step i2i payload support (272–299) | init_images + denoising_strength | DRIFTED | KEEP | Forge path active; copia path dormant. |
| `config render.host/port/remote_dir` | Old diffusers fallback config | DRIFTED | KEEP | Intentional fallback preservation. |
| `config render._DISABLED_reference_strength` | i2i continuity dial, disabled Day 59½ | DRIFTED | KEEP | Intentionally off; re-enable by renaming. |
| `config render.reference_every_n / reference_anchor` | i2i cadence/anchor | DRIFTED | KEEP | Dormant with the disabled i2i dial. |
| `models/` | Empty local-weights dir (mflux era) | DEAD | SAFE-TO-REMOVE | No files, no references. |
| `prompts/` | Empty prompt-template dir | DEAD | SAFE-TO-REMOVE | No files, no references. |
| `scripts/copia_resonance.py` | Old bge resonance | DEAD | SAFE-TO-REMOVE | *(Conflicts with storage auditor — see split-verdict note; treat as NEEDS-ASK.)* |
| `config render.backend` | Master dispatch key (`forge`) | ALIVE | KEEP | Drives all render routing. |
| the render step | Render dispatcher (forge vs remote) | RETIRED | — | Was the primary render entry point; superseded by `poolqueue` → the Rust pool worker. |
| render step `run_forge_render()` | NeoForge sdapi handler | RETIRED | — | Was active on every forge render; now the pool worker's job. |
| render step forge payload builder (247–278) | sdapi request builder (Klein recipe) | RETIRED | — | Was executed every forge render; superseded by the pool worker. |
| `copia-observer` | Live conversation→render loop | ALIVE | KEEP | The spine. |
| `copia-server.py list_loras()` | Tray contents (forge/diffusers) | ALIVE | KEEP | sdapi path live. |
| `copia_showcase_engine.py _backend_is_remote()` | LoRA-forwarding branch | ALIVE | KEEP | Returns True for forge. |
| `copia-lora` | LoRA tray CLI | ALIVE | KEEP | Both backends supported. |
| `bench.sh` | Fixed-seed LoRA tester | ALIVE | KEEP | Backend-agnostic. |
| `_copia_config.sh` | Bash config loader | ALIVE | KEEP | Sourced widely. |
| `src/copia/resolve.py` | Canon resolver (render-agnostic) | ALIVE | KEEP | Above the backend layer. |
| `copia_chevron.py` | Chevron parser → resolver | ALIVE | KEEP | Render-agnostic staging. |
| `config render.url` | Active forge URL (127.0.0.1:7860) | ALIVE | KEEP | Live override. |
| `config render.steps / width / height` | Klein render params (8 / 832×1216) | ALIVE | KEEP | Read every observer render. |
| `avatar/ + render_frames.py` | Shoresinger SVG→GIF avatar | ALIVE | KEEP | Separate system, maintained. |
| `scripts/copia_migrate.py` | Historical corpus migration | ALIVE | KEEP | *(This auditor calls it ALIVE-for-migration; others DEAD/SAFE-TO-REMOVE — see open questions.)* |
| `copia-server.py` | Studio web backend | ALIVE | KEEP | Primary web backend. |
| `src/copia/iris/` | Vision module (watch/see/embed) | ALIVE | KEEP | Write-side embedding + summarizer. |

### Iris — the vision module

| Path | Role | Verdict | Removal-Safety | Why/Note |
|---|---|---|---|---|
| `dreammuse/` | REM-Sleep-Join / dream-gaze research module | DRIFTED | KEEP | Healthy module, but disconnected — `iris.dream()` is a `NotImplementedError` stub; port deferred. No live risk. |
| `docs/2026_06_12_IRIS_SAM3_REGION_SPEC.md` | segment-gaze (SAM3) spec | DEAD | KEEP | Design-on-the-shelf; no `iris.segment()` implementation exists. Keep as future-gaze doc. |
| `src/copia/iris/iris.py` | Core Iris: watch/see/embed/blink + model lifecycle | ALIVE | KEEP | Load-bearing for all live vision. |
| `src/copia/iris/__init__.py` | Public API surface | ALIVE | KEEP | Everything importing Iris uses it. |
| `src/copia/iris/qwen_scene.py` | 15-element scene taxonomy + parser | ALIVE | KEEP | Single source of truth for watch art-direction. |
| `scripts/copia-sceneseen` | Async SceneSeen (iris.see) dispatcher + backfill | ALIVE | KEEP | Observer fires it detached every render. |
| `scripts/copia_pool_embed.py` | iris.embed → Pool vector sidecar | ALIVE | KEEP | Live write path for embeddings. |
| `scripts/pool_handoff_bundle.py` | Pool-handoff embedding rehearsal/test | ALIVE | KEEP | *(Storage/iris auditors: ALIVE test tool; misc auditor: DEAD rehearsal scaffold — see open questions.)* |
| `scripts/copia-label.py` | Turn-pair labeler (Llama-3.2-3B, not Iris) | ALIVE | KEEP | Separate annotation pipeline. |
| `scripts/copia-field-audit` | Field-coverage census | ALIVE | KEEP | Metadata audit; no iris calls. |
| `scripts/copia-stamp-scene` | Hand-stamp 15 Scene* fields | ALIVE | KEEP | Bootstrap tool. |
| `docs/2026_06_07_IRIS_MODULE_SPEC.md` | Iris architecture spec | ALIVE | KEEP | Referenced by `__init__.py`. |

### The observer + resonance + showcase (live loop)

| Path | Role | Verdict | Removal-Safety | Why/Note |
|---|---|---|---|---|
| `scripts/copia_resonance.py` | bge-384 Texture-dressing resonance | DRIFTED | **NEEDS-ASK** | Still subprocess-called at observer 543/557 for rare Texture-dressing — separate from the Pool scene-bundle path. Conceptually drifted (two embedding spaces). Removing disables Texture-dressing; confirm desired. |
| `scripts/copia-observer` | The live loop | ALIVE | KEEP | Every core path goes through it. |
| `scripts/copia-resonate` | Current Pool resonance door | ALIVE | KEEP | Called every render tick. |
| `scripts/copia_affect.py` | Valence/arousal/coupling/mood extractor | ALIVE | KEEP | Wired into observer loop. |
| `scripts/copia_weave_emitter.py` | Turn-pair → WeaveEvent streams | ALIVE | KEEP | Feeds weave renderer via server. |
| `scripts/copia_emojikey_bridge.py` | Lexicon → emojikey + WeaveEvents | ALIVE | KEEP | Best-effort, wired in observer loop. |
| `scripts/copia_showcase_engine.py` | Shared showcase/nocturne render spine | ALIVE | KEEP | Lazy-loaded by observer in showcase mode. |
| `scripts/copia-showcase.py` | Place/Outfit lookbook CLI | ALIVE | KEEP | Manual design showcases. |
| `src/copia/moment.py` | Core data model (render write door) | ALIVE | KEEP | Unified write door for all renders. |
| `src/copia/substrate.py` | PNG bytes / XMP / CID layer | ALIVE | KEEP | Used in write path. |
| `src/copia/base.py` | Ontology-driven read/write core | ALIVE | KEEP | New unified write logic. |
| `src/copia/iris/iris.py` | Watch-gaze summarizer + lifecycle | ALIVE | KEEP | Eagerly instantiated by observer. |
| `src/copia/iris/qwen_scene.py` | Scene→tags parsing | ALIVE | KEEP | Used in tag-stamp path. |
| `scripts/lux-ballet.sh` | Pose-control demo (40 frames) | ALIVE | KEEP | Manual pose-library validation. |
| `scripts/lux-wingchun.sh` | WCKF pose-reference demo | ALIVE | KEEP | Identity-hold + pose accuracy test. |
| `scripts/lux-kungfu.sh` | OOD free-creation run | ALIVE | KEEP | "Full range" exploration. |
| `scripts/lux-weather-and-critic.sh` | Self-as-weather + Critic series | ALIVE | KEEP | Day-36 exploration set. |
| `scripts/copia_pool_embed.py` | PNG → embedding → Pool vector | ALIVE | KEEP | Critical for resonance kNN. |
| `copia.config.json` | Single source of truth | ALIVE | KEEP | The wiring harness. |

### Everything else — misc scripts, web UI, docs, cora/weave/canvas

| Path | Role | Verdict | Removal-Safety | Why/Note |
|---|---|---|---|---|
| `scripts/copia_resonance.py` | Old bge resonance vs Pool | DEAD | SAFE-TO-REMOVE | *(Conflicts with observer auditor — treat as NEEDS-ASK; see split-verdict note.)* |
| `scripts/copia-backfill-intent` | One-shot Intent backfill (pre-Pool) | DEAD | SAFE-TO-REMOVE | Observer writes Intent live now; `.backfill-intent.log*` are stale. |
| `scripts/copia-backfill-loop.sh` | Batch wrapper for backfill-intent | DEAD | SAFE-TO-REMOVE | Companion to above; idle. |
| `scripts/copia-backfill-origin` | One-shot Origin backfill | DEAD | SAFE-TO-REMOVE | Observer writes Origin live (`0bf99c3`). |
| `scripts/copia-cid-backfill` | One-shot Cid backfill | DEAD | SAFE-TO-REMOVE | *(Storage/iris auditors say KEEP for re-run; this auditor SAFE-TO-REMOVE — keep, it's idempotent and cheap insurance.)* |
| `scripts/copia_migrate.py` | One-shot era-1/2 → copia: migration | DEAD | SAFE-TO-REMOVE | *(Conflicts with render auditor's ALIVE-for-migration — see open questions.)* |
| `scripts/pool_handoff_bundle.py` | Pool-cutover handoff rehearsal | DEAD | SAFE-TO-REMOVE | *(Conflicts with iris auditor's ALIVE test-tool — see open questions.)* |
| `scripts/weave-session-split.py` | Split weave .jsonl into sessions | DEAD | SAFE-TO-REMOVE | Ad-hoc analysis tool; keep only if session-splitting still wanted. |
| `copia.html` | Primary Studio UI (split-screen) | ALIVE | KEEP | Served at `/`; backend endpoints active. |
| `weave.html` | Weave visualization UI | ALIVE | KEEP | Served at `/weave`; live SSE. |
| `gallery.html` | Corpus gallery UI | ALIVE | KEEP | Served at `/gallery`; index is disposable cache. |
| `canvas.html` | Direct render-probe UI | ALIVE | KEEP | Dev/probe tool in studio dir. |
| `weave/` | Weave JS modules | ALIVE | KEEP | Live visualization layer; all code. |
| `scripts/copia-inspect` | Per-render diagnostic viewer | ALIVE | KEEP | Dev tool; read-only. |
| `scripts/copia-stats` | Corpus analysis (origin/eras/picks) | ALIVE | KEEP | Read-only introspection. |
| `scripts/copia-sweep` | Parametric render probe | ALIVE | KEEP | Tuning tool. |
| `scripts/copia-view.py` | Transcript reader/filter | ALIVE | KEEP | Read-only corpus analysis. |
| `scripts/copia-canvas` | canvas.html launcher | ALIVE | KEEP | Convenience launcher. |
| `scripts/copia-extract.py` | Turn-pair extractor | ALIVE | KEEP | Live import by copia-server. |
| `scripts/copia-label.py` | Turn-pair labeler | ALIVE | KEEP | Curation utility. |
| `scripts/copia-lora` | LoRA spec parse/validate/arm | ALIVE | KEEP | Live in render stack. |
| `scripts/copia-review` | Preference/steer editor | ALIVE | KEEP | Manual curation. |
| `scripts/copia-probe` | Single-render probe | ALIVE | KEEP | *(Render auditor flagged DRIFTED — hardcoded `/generate`, breaks vs forge. Treat as NEEDS-ASK.)* |
| `scripts/copia-nocturne` | NocturneTime render engine | ALIVE | KEEP | Autonomous render body. |
| `scripts/copia-nocturne-night` | Launchd safety cage | ALIVE | KEEP | Nightly loop wrapper. |
| `scripts/copia-sceneseen` | SceneSeen vision pass | ALIVE | KEEP | Live render pipeline. |
| `scripts/copia-stamp-scene` | Manual scene stamper | ALIVE | KEEP | Override tool. |
| `scripts/copia_affect.py` | Affect extractor | ALIVE | KEEP | Live every tick. |
| `scripts/copia_chevron.py` | Chevron parser + canon resolver | ALIVE | KEEP | Live staging layer. |
| `scripts/copia_places.py` | `>>@place<<` resolver | ALIVE | KEEP | Chevron canon lookup. |
| `scripts/copia_pool_embed.py` | Pool embedding writer | ALIVE | KEEP | Live Pool integration. |
| `scripts/copia_pool_move.py` | Pool reorg utility | ALIVE | KEEP | *(Storage auditor: DEAD one-shot, already run, KEEP-to-archive. Same end state: don't delete, archivable.)* |
| `scripts/copia_pool_referrers.py` | Pool referrer query | ALIVE | KEEP | *(Storage auditor: DEAD one-shot migration. Resolve which it is — see open questions.)* |
| `scripts/copia_showcase_engine.py` | Shared showcase/nocturne spine | ALIVE | KEEP | Used by both. |
| `scripts/copia_weave_emitter.py` | Turn-pair → WeaveEvent | ALIVE | KEEP | Live weave pipeline. |
| `scripts/copia_meta.py` | PNG EXIF/XMP metadata writer | ALIVE | KEEP | Core provenance layer. |
| `scripts/copia_lexicon.yaml` | Affect→render lexicon | ALIVE | KEEP | Mood mapping source of truth. |
| `scripts/_copia_config.py` | Python config loader | ALIVE | KEEP | Used by all daemons. |
| `scripts/_copia_config.sh` | Bash config loader | ALIVE | KEEP | Sourced by copia-up. |
| `src/copia/ontology.py` | RDF schema layer | ALIVE | KEEP | Schema source of truth. |
| `src/copia/gen_dataobjects.py` | Pydantic codegen from ontology | ALIVE | KEEP | Run on schema changes. |
| `src/copia/_generated` | Generated data_objects.py | ALIVE | KEEP | Regenerate, don't edit. |
| `src/copia/iris` | Vision module | ALIVE | KEEP | Live vision layer. |
| `docs/` | 27 spec markdowns | ALIVE | KEEP | Authoritative; keep all. |
| `analysis/` | Offline conversation analyzers | ALIVE | KEEP | Corpus introspection. |
| `avatar/` | GIF avatar harness | ALIVE | KEEP | Maintained profile portrait. |
| `cora.html` | C.O.R.A. voice-panel prototype page | UNSURE | **NEEDS-ASK** | Demo page; `meet-cora.py` not in live stack. Active voice interface or shelved? |
| `cora/` | C.O.R.A. JS modules (cora.js/panel/css) | UNSURE | **NEEDS-ASK** | Loaded only by cora.html; no live daemon serves it. |
| `scripts/meet-cora.py` | One-time C.O.R.A. demo launcher | UNSURE | **NEEDS-ASK** | Opens cora.html; no automation references. |
| `dreammuse/` | LoRA-shopping / REM-join R&D harness | UNSURE | **NEEDS-ASK** | Active R&D or archived exploration? (Iris auditor: DRIFTED-but-keep.) |
| `data/` | Data dir (mixed: live + dead) | UNSURE | **NEEDS-ASK** | Contains live `weave-events.jsonl` AND dead `copia-graph*`. Treat per-item, not wholesale. |

## Recommended cleanup, sequenced (safest → riskiest)

1. **Delete the two empty stub dirs** `models/` and `prompts/`. *Why safe:* zero files, zero references, mflux-era leftovers. *Confirm first:* nothing — these are empty.
2. **Archive (move to an `_archive/` or git tag, don't `rm`) the one-shot migration scripts** that are confirmed already-run: `copia_pool_move.py`, `copia_pool_referrers.py`, `copia_migrate.py`, `copia-backfill-intent`, `copia-backfill-loop.sh`, `copia-backfill-origin`, `pool_handoff_bundle.py`. *Why safe:* no live caller; ledgers/stamps confirm completion. *Confirm first:* that you won't need to re-run a backfill (keep `copia-cid-backfill` — it's idempotent insurance). Resolve the `copia_migrate.py`/`pool_handoff_bundle.py` ALIVE-vs-DEAD disagreement with Rob before removing rather than archiving.
3. **Delete `data/forge-wiring-test-renders-day59`.** *Why safe:* one-off test renders. *Confirm first:* Rob confirms forge validation is done.
4. **Delete the stale `.backfill-*.log*`, `.cid-backfill.log` log files** in the repo root. *Why safe:* derivative logs from completed migrations. *Confirm first:* nothing load-bearing reads them (none found).
5. **Archive the dead pre-Pool resonance/graph code:** `scripts/copia_embed.py`, `scripts/copia-graph`. *Why safe:* superseded by the Pool; no live referrers for the bge door. *Confirm first:* (a) resolve whether `copia-graph` is now a Pool-debug tool (misc auditor) or only the dead-store builder (storage auditor) — check what graph it points at before archiving; (b) resolve the `copia_resonance.py` split verdict (it appears still-wired for Texture-dressing — **do not remove without Rob's OK**).
6. **`copia-up` and `copia-probe` forge alignment (NEEDS-ASK, code only).** Either teach them `config.render.backend` (launch forge `webui.sh` / dispatch to sdapi) or document forge as externally managed. *Why flagged:* not production-breaking, but orphaned/misleading. *Confirm first:* which direction Rob wants.
7. **DATABASE — REQUIRES ROB.** Delete `data/copia-graph` + `data/copia-graph.bak-day53` (+ its `embeddings`) together. *Why risky:* it's a 239MB triplestore of 20k historical render conversions — the no-delete-databases rule applies. *Confirm first:* explicit Rob approval that the Pool fully supersedes it and the history isn't wanted.
8. **DATA MIGRATION — REQUIRES ROB.** The `blob/selkie` → `blob/image` re-index. *Why risky:* ~20,893 renders currently invisible to recall; deletion would be catastrophic, and even the migration changes the corpus layout. *Confirm first:* verify counts/overlap, choose migrate-vs-extend-the-walk, and **never delete `blob/selkie` until re-indexed.**

**Never auto-touch:** `data/weave-events.jsonl`, `data/copia-graph*`, `/Volumes/p02/_copia/pool/blob/selkie`, the live Pool index, and the `outputs` symlink target.

## Open questions for Rob

1. **C.O.R.A. — active or shelved?** `cora.html`, `cora/` (cora.js/cora-panel.js/cora.css), and `meet-cora.py` are a self-contained voice-panel prototype with no live daemon serving it. Memory says C.O.R.A. is the live amber voice-panel in the CoPIA nav (Day 36) — so this may be ALIVE-but-not-yet-wired rather than shelved. Which is it?
2. **`dreammuse/` — active R&D or archived?** Healthy module (probes, DESIGN.md, recent .jsonl logs Jun 12) but disconnected from the observer; `iris.dream()` is still a stub awaiting this port. Keep working on it, or park it formally?
3. **`copia_resonance.py` — is the Texture-dressing path still wanted?** Auditors split: still subprocess-called from the observer for rare bge-based Texture mood-dressing (a separate embedding space from the Pool), or genuinely dead? If wanted, should it be rewired onto the Pool's multimodal space instead of maintaining a second bge index?
4. **Three migration/Pool scripts have conflicting verdicts** — `copia_migrate.py` (DEAD one-shot vs ALIVE-for-corpus-history), `pool_handoff_bundle.py` (DEAD rehearsal vs ALIVE test tool), `copia_pool_referrers.py` (DEAD one-shot vs ALIVE referrer-query). All are safe to *keep*; the question is whether to archive them. Your call per script.
5. **`copia-graph` script — which graph does it now target?** Storage auditor says it builds the dead RocksDB store; misc auditor says commit `d35d0a7` updated it to rglob the *Pool's* nested structure as a live debug tool. If the latter, it's KEEP-ALIVE, not archive.
6. **Retire the `remote`/diffusers backend permanently?** If yes, `run_remote_render()`, the copia payload builder, and the `render.host/port/remote_dir` config keys all become free to delete and the `copia-up` drift resolves itself. If you want the reversion safety net, keep them.
7. **The `blob/selkie` decision** (also item 8 above): migrate the ~20,893 renders into `blob/image`, or extend the Pool walk to index both segments? This is the highest-value action in the whole audit — until it's resolved, two-thirds of lUX's episodic visual memory is unreachable by recall.