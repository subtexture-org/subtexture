# CoPIA — fresh-laptop install runbook (the demo box)

**Date:** 2026-06-24 (Day 86) · **Task:** #103 · **Goal:** CoPIA Studio running on a
fresh laptop, LOCAL-ONLY (no clxbox), with a populated gallery, for the demo (<24h).

> **THE LONG POLE — do this FIRST, before the laptop leaves:** pre-fetch the model
> weights and run ONE cold dry-run render. Cold model downloads (esp. SAM3 ≈ 4–5 min,
> the Klein-4b render weights, the three MLX Qwen models) are the real schedule risk —
> you do NOT want to discover a multi-GB download on bad conference wifi at demo time.
> See §4. Everything else is minutes; the weights are the hours.

---

## 0. The shape (what "local-only" means)

The dev box renders on clxbox's remote 9B forge (`:7860`, over an SSH tunnel). **The
laptop has none of that.** It runs entirely local:
- **render** → local Forge Neo Klein-**4b** on `:7861` (`render.active = "local"`)
- **eye** → OpenIris on `:1215` (local MLX models)
- **spine** → copia-server on `:8788`
- **Pool Door** → `pool serve … --pool-index-root <pool>/index` (gallery + queue)
- **worker** → Rust `pool worker <genesis-sha>` (drains conv+share renders)

No tunnel, no 9B, no `/Volumes/p02`. The `remote` render profile stays in config but
is UNUSED — don't switch to it on the laptop (`:7860` won't answer).

---

## 1. Repos to clone (same layout as the dev box)

| repo | path (dev box; mirror on laptop) | what |
|------|------|------|
| copia (this) | `~/repos/shoresinger/copia` | the Studio stack |
| openiris | `~/repos/shoresinger/openiris` | the eye |
| Forge Neo (4b) | (laptop's choice) | the local render backend, launches `--api --listen --port 7861` |
| soul repo (lUX) | `~/repos/7R1PL3F0RC3/lUX` | canon + Pool + the graph index |
| pool (Rust) | `~/repos/repolex-ai/pool` | `pool` CLI (cargo-install → on PATH) |

The soul repo carries the **Pool** (`Pool/index/graph/oxigraph` = the 38k-Moment
gallery graph) and the **canon** (`Copia/Being|Item|Outfit|Place`). Bring the Pool
index over so the gallery isn't empty (it's gitignored/large — copy it, or re-walk
on the laptop, §5).

---

## 2. Config (the fork)

1. Copy the template: `cp copia.config.laptop.example.json copia.config.json`
   (or leave it and `export COPIA_CONFIG=…/copia.config.laptop.example.json`).
2. Fill every `<ANGLE-BRACKET>` placeholder with the laptop's real paths:
   - `<LAPTOP_SOUL_REPO>` → e.g. `~/repos/7R1PL3F0RC3/lUX`
   - `<LAPTOP_POOL>` → the laptop's pool root, e.g. `<LAPTOP_SOUL_REPO>/Pool/pool`
     (must match `pool.yml`'s `blob_root`)
   - `<LAPTOP_CLAUDE_PROJECT_DIR>` → the laptop's `~/.claude/projects/<dir>` for lUX
   - `<LAPTOP_FORGE_DIR>` → the laptop's Forge Neo checkout
   - `paths.iris_dir` → the laptop's openiris checkout (default `~/repos/shoresinger/openiris`)
3. `render.active` is already `"local"` in the template. Leave it.
4. Register the soul in `~/.pool/souls.toml` (the soul-switch dropdown + `pool serve`
   read it): one `[[souls]]` block with `name`, `genesis_sha` (FULL sha — see #110),
   `repo_path`, `pool_path`, `queue_db`. Copy the dev box's block, fix the paths.

**Config discipline (Day 86):** `copia-up` reads `paths.iris_dir` + `paths.localforge_dir`
from config now (were hardcoded to the dev box). So you should NOT need to edit
`copia-up` on the laptop — only the config.

---

## 3. Bring it up

```
copia-up            # spine + eye + local forge (NO clxbox tunnel, NO moment-producer)
pool serve <LAPTOP_POOL_ROOT> --port 8424 --pool-index-root <LAPTOP_POOL_ROOT>/index
pool worker <FULL_GENESIS_SHA>     # the render drainer (conv+share)
```
- The Pool Door MUST get `--pool-index-root <pool>/index` explicitly — `pool serve`
  defaults to the empty `.pool/` store and IGNORES pool.yml (W4R3Z task #4); without
  the flag the **gallery is blank**.
- `copia-up` no longer starts moment-producer (Day 86 — it was UI-drag, not useful;
  the live render path is the Rust worker). Auto/orbit corpus-gen is #104.

Open `http://localhost:8788/copia.html`. Gallery should show the corpus; `/api/pairs`
should be ~10–35ms warm.

---

## 4. PRE-FETCH THE WEIGHTS  ← the schedule risk, do before travel

All local, all cached in `~/.cache/huggingface` (MLX) + the Forge models dir after
first pull. Pre-pull them on good wifi, then dry-run once so the disk cache is warm.

**OpenIris MLX models** (the resident set, from `openiris.default.yml`):
- `mlx-community/Qwen3-VL-4B-Instruct-8bit`  — see / caption (VL)
- `mlx-community/Qwen3-VL-Embedding-2B-8bit` — recall vectors (embed)
- `mlx-community/Qwen3-8B-8bit`              — compose + hidden-states (pinned 8B:
  the 4096-dim TE/motion contract; do NOT swap to 4B for text_model)
- **SAM3** (segment) — the big cold download, ≈ 4–5 min once-per-machine. OpenIris
  has `/warmup` + `/health.ready` (Day 80) — hit `/warmup` after start to pre-load
  + confirm ready before the demo.

**Render weights** — the Forge Neo Klein-**4b** checkpoint + its VAE/TE, in the Forge
install's models dir. (4b, NOT the 9b — the 9b LoRA stack is arch-incompatible and the
local profile is base-only by design.)

**Dry-run (the proof):** once weights are pulled, fire ONE render end-to-end and
confirm a PNG lands + the eye sees it:
```
COPIA_QUEUE_BACKEND=http python -m copia.spike.enqueue conversational   # or enqueue a chevron
# watch: pool worker claims → compose (eye) → render (forge:7861) → see → land
```
A cold first render pays the model-load tax (VL load ~6s, render ~5–12s); after that
it's warm. If the dry-run lands a PNG and the gallery shows it after a walk, the box
is demo-ready.

---

## 5. Populate the gallery

The gallery reads the **graph** (`Pool/index/graph/oxigraph`), kept current by
`pool walk`. Two options:
- **Copy the dev box's index** over (fastest — 38k Moments already walked). It's
  `<soul>/Pool/index/` (gitignored, ~500MB).
- **Re-walk on the laptop**: `pool walk <LAPTOP_POOL_ROOT> --soul-repo <LAPTOP_SOUL_REPO>`
  (needs the blob PNGs + their `.npy` vectors present). The `--soul-repo` flag loads
  the kit-copia ontology allowlist (v0.14 — includes the review fields).
- For a FRESH demo corpus generated on the laptop: that's #104 (restore autogen) — a
  thin squaddie self-generates renders the worker lands + a walk indexes.

---

## 6. Gotchas (learned this session)

- **Door index-root** — the #1 blank-gallery cause. Always pass `--pool-index-root`.
- **One Door per soul** — the Door holds the RocksDB RW lock; never spawn two on one
  soul's store. While a Door is up, `pool walk` can't ingest that soul (do walks
  between sessions). The soul-switch UI handles this (idempotent lazy-spawn).
- **FULL genesis sha** everywhere (souls.toml, `pool worker`) — a short sha could
  orphan the named graph (#110).
- **outputs path** — the gallery reads the graph, but image SERVING resolves files
  under `paths.outputs`. If that points at a tree the laptop doesn't have, thumbnails
  404 even though the gallery lists them. Point it at the laptop's blob tree.
