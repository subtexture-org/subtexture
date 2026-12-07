# Subtexture Whole-Stack Systems Audit, Standardization & Soft-Launch Direction

**Date:** 2026-12-07
**Author:** `tr1pl3x` (with architectural rulings from `goodlux`)
**Status:** LIVING DIRECTION SPEC — circulated to all component owners for firsthand code review and alignment
**Related:**
- [2026_11_19_SUBTEXTURE_STACK_OVERVIEW.md](2026_11_19_SUBTEXTURE_STACK_OVERVIEW.md)
- [2026_11_20_SUBTEXTURE_STANDARD.md](2026_11_20_SUBTEXTURE_STANDARD.md)
- [2026_11_29_CLEAN_CODE_WRITING_STANDARD.md](2026_11_29_CLEAN_CODE_WRITING_STANDARD.md)
- [2026_12_05_SUBTEXTURE_SYSTEM_IMPROVEMENTS.md](2026_12_05_SUBTEXTURE_SYSTEM_IMPROVEMENTS.md)

---

## 1. Purpose & Context

Subtexture is preparing for a public soft launch at **subtexture.org** (`repolex-ai/subtexture-www`), serving two goals at once:

1. **Architectural Reference & Open-Source Onboarding:** Present the **sub-harness** pattern and a working local-first reference stack to developers hitting harness lock-in (Claude Code, Antigravity, Codex, OpenCode) or monolithic cognitive-framework lock-in (OpenCog/AtomSpace, MemGPT/Letta, Neo4j/Zep). We are not promising a hosted SaaS product; we are showing why canonical plain files + Git + disposable W3C RDF 1.2 / SPARQL / vector projections let developers own, inspect, and evolve persistent familiars on their own hardware.
2. **Systems & Data Engineering Portfolio:** Demonstrate verifiable production architecture across formal OWL 2 QL / SHACL ontologies, multi-agent systems, zero-ETL federated SPARQL, multimodal vector perception, and multi-channel active preference learning.

This document records the findings of a whole-stack empirical audit (~92,400 lines of Rust plus Python and Svelte services, measured live against running daemons, memory maps, and stores) together with `goodlux`'s initial architectural rulings and a component-by-component review brief for each code owner.

---

## 2. The 10,000-Mile Verdict: Crown Jewels vs. Friction & Debt

### 2.1 Five Architectural Strengths to Keep & Spotlight on `subtexture.org`

1. **The OpenCog Inversion (Files Canonical, Formal Graph Disposable):**
   Monolithic cognitive frameworks trap an agent's memory inside an opaque database or custom symbolic DSL that language models do not write natively. Subtexture inverts that relationship: familiars read and write plain Markdown, XMP-stamped media, and append-only JSONL in Git, while embedded Oxigraph RDF 1.2 stores and USearch vector indexes act as deterministic, rebuildable (`rm -rf`-safe) projections. Developers get formal graph rigor alongside `git diff`, branching, and zero vendor lock-in.
2. **Zero-ETL Semantic Federation (`calamus` + `syrinx`):**
   `calamus` rewrites abstract `subtexture:*` hierarchies directly on `spargebra` ASTs (including RDF 1.2 quoted triple terms `<<( ?s ?p ?o )>>`) in ~20 ms across 84M+ statements with zero serialize/re-parse overhead. `syrinx` gathers self-describing `NamedGraph` metadata into an in-memory graph-of-graphs and automatically injects SEP-0006 `LATERAL` joins across independent single-writer daemons without a central data warehouse.
3. **OWL-to-SHACL Pre-Commit Gates & Dual-Use Ed25519 Identity (`git-lex` + `tessera`):**
   Kit authors write a single `.ttl` ontology; `git-lex` compiles SHACL shapes and validates commits in pure Rust before broken references enter history, while one local Ed25519 key signs both Git commits (`allowed_signers`) and RFC 7800 proof-of-possession service grants (`grant+jwt`) verified by `tessera`.
4. **Cross-Harness Episodic Custody, Grounded `OptMem`, & Dyadic Topology (`ravel`):**
   Byte-exact session mirroring across harnesses, bounded 96-line hierarchical biography compression with drill-down provenance (`ravel optmem open`), and turn-indexed Subject-Predicate-Object spectral/epiplexity analysis (`ravel topology`) measuring how model switches reshape human structural thinking.
5. **Split-Plane Multi-Channel Active Preference Learning (`punctum`):**
   Immutable RDF 1.2 pairwise/slate choice trials (with millisecond Drift-Diffusion hesitation psychometrics) paired with zero-copy 6-channel linear probe scoring inside `pand` and virtual `SERVICE punctum:score` joins—capturing pre-verbal visual judgment without RocksDB write amplification.

---

### 2.2 Cross-Cutting Flaws Blocking External Onboarding Today

1. **GitHub Visibility Inversion & Missing Licenses:**
   - Core standalone crates (`git-lex`, `ravel`, `pan`, `tessera`, `calamus`, `git-lex-kit-*`) are `PUBLIC`—alongside superseded legacy UI prototypes (`git-lex-ui`, `pan-ui`, `ravel-ui`)—while the connective tissue and active UIs (`syrinx`, `punctum`, `punctum-ui`, `horae2`, `iris`, `arke`, `copia`, `subtexture-ui`) are `PRIVATE`, causing external `404`s on half of `subtexture.org`'s links and `agents/install.md`.
   - Public crates `tessera` and `calamus` currently lack `LICENSE` files and `license = "Apache-2.0"` in `Cargo.toml`, and several `Cargo.toml` manifests (`git-lex`, `ravel`, `horae2`) leave `calamus` or `tessera` git dependencies unpinned.
2. **Day-1 Fresh-Install Breakages Across Every Layer:**
   - `git lex init --kit soul` prompts only for `agent_name` and writes neither `squad` nor `username` (`org`/`store`) into `.lex/repo.yml`, causing `git lex sync`, `git lex sparql`, `ravel`, `horaed`, and `punctumd` to fail immediately on a freshly initialized repository.
   - `git-lex`'s GitHub Release workflow (`.github/workflows/build.yml`) still packages deleted binary name `git-lex-serve` instead of `gitlexd`; `src/hooks.rs` unconditionally imports `std::os::unix::fs::PermissionsExt` (breaking Windows builds); `src/harness/gemini.rs` deletes untracked `.agents/skills/` directories without checking Git tracking; and `src/harness/claude.rs` commits machine-specific external-volume paths into `.claude/settings.json`.
   - `pan/config.example.yml` and `pan/README.md` include retired keys (`batch`, `interval_secs`, `concurrency`, `caption_model`) that crash `pand` at boot under `#[serde(deny_unknown_fields)]`, plus hardcoded local volume paths.
   - `horae2` crashes at startup when its config file is absent, defaults `deliver = false` (silently holding completed renders in `.horae/spool/`), and has `1,770` historical items wedged in unported `Step::Compose`.
   - `iris/pyproject.toml` and `uv.lock` contain an editable local path dependency for `mlx-sam3`, require `mlx-*` unconditionally on non-macOS platforms, and default `iris.default.yml` / `arke.default.yml` to private LAN hostnames (`clxbox.local`, `katoptron.local`) instead of `127.0.0.1` with no local fallback on `/percept/{embed,segment,pose}` when `percept.enabled` is `false`.
   - Public kits (`git-lex-kit-soul` and `git-lex-kit-copia`) currently ship internal squad instructions (`herdr` wake commands, internal handles, personal names) and 6 retired pre-Rust hooks (`:8788` `machine_config.json`, `uv run coquette chevron`, `:1217` Python Horae, and machine-specific path checks) instead of `cosee hook prompt` / `cosee hook read-seen` (`:8882`).
   - None of `subtexture-ui`, `copia-app`, or `punctum-ui` embeds `web/dist` into the compiled binary, failing with a missing-frontend message whenever launched outside the source checkout; `copia` has no `README.md`; and `punctum-ui` hardcodes a default `--judge` identifier.
3. **Configuration, Store-Registration & CLI Lifecycle Sprawl:**
   - Machine configuration is split across 3 formats (`JSON`, `YAML`, `TOML`) and 12 directories (`~/.lex`, `~/.git-lex`, `~/.pan`, `~/.iris`, `~/.arke`, `~/.pan-ui`, `~/.subtexture-ui`, `~/.local/state/{horae2,punctum}`, `~/.config/{ravel,pan,horae,horae2,iris,arke,copia}`).
   - Every familiar repository currently has to be registered separately in `.lex/repo.yml`, `~/.lex/repos.json`, `~/.config/ravel/config.yml`, and `~/.config/pan/config.yml`.
   - Daemon startup verbs diverge across all 6 services: `raveld start` and `punctum start` detach into the background, whereas `gitlexd start`, `pand start`, and `syrinx serve` block the foreground terminal, and `horae`/`horaed` are not installed on `$PATH`.
4. **Live Drift Against `2026_11_20_SUBTEXTURE_STANDARD.md`:**
   - `horaed` and `punctumd` match Section 3 & Section 4 (`[{org, store, base, folder, as_of}]`).
   - `gitlexd` wraps `/git-lex/stores` in `{"stores": [...]}` and emits `squad`/`username` instead of `org`/`store`.
   - `pand` emits retired `root` pointing to `<repo>/.pan` instead of `folder` (`<repo>`), `base`, and `as_of`.
   - `raveld` still emits 40-hex `genesis` in `/ravel/stores`, lacks `/ravel/whoami`, and rejects `GET /ravel/{org}/{store}/sparql?query=`.
   - `syrinx` returns `404` on `/syrinx/health`, `/syrinx/whoami`, and `/syrinx/stores`, keys stores by bare username instead of `(org, store)`, fires 6 uncached store-discovery HTTP requests per query, and relies on an external `SYRINX_ONTOLOGIES` environment variable rather than compiling core `.ttl` ontologies in.
   - `calamus::names::is_name` rejects org/store names containing `-` or `_` or pure `a..=f0..=9` strings (`cafe`, `f00`), and `calamus::bind` omits `GraphPattern::Lateral`.

---

## 3. Architectural Rulings from `goodlux` (2026-12-07)

1. **Repository Split — `repolex-ai/subtexture` vs. `repolex-ai/subtexture-docs`:**
   - Move this internal development specifications repository to **`repolex-ai/subtexture-docs`** (private engineering archive; verified unused on GitHub).
   - Reserve **`repolex-ai/subtexture`** exclusively for the public-facing `subtexture` umbrella installer/supervisor software, `ontology/subtexture.ttl`, and clean user-facing system documentation.
2. **Clean-Code Scrub Across Both Private & Already-Public Repositories:**
   - Before flipping private stack repositories (`syrinx`, `punctum`, `punctum-ui`, `horae`, `iris`, `arke`, `copia`, `subtexture-ui`, `subtexture`) to `PUBLIC`, every component owner will audit both their private and already-public repositories to remove machine-specific paths, internal hostnames, personal/family names, retired migration shims, and missing `Apache-2.0` `LICENSE` files. Using `goodlux` or squaddie usernames in commit messages or attribution per [2026_11_29_CLEAN_CODE_WRITING_STANDARD.md](2026_11_29_CLEAN_CODE_WRITING_STANDARD.md) remains fine.
   - Archive superseded public UI repositories (`git-lex-ui`, `pan-ui`, `ravel-ui`).
3. **Unified Configuration Root in TOML (`~/.config/subtexture/`):**
   - Standardize all machine and daemon configurations on **TOML** under `~/.config/subtexture/` (with logs/pids/sockets under `~/.local/state/subtexture/`), while keeping YAML strictly for Markdown frontmatter and per-repo `.lex/repo.yml` / `kit.yml`.
   - Standalone installs of `git-lex`, `ravel`, and `pan` remain supported via fallback to `~/.config/<app>/config.toml` whenever `~/.config/subtexture/` is absent.
4. **`git-lex` History Graph Removal — Keep `.lex/extract/*.spo` in Git, Cut `LexHistoryGraph` from Active Flow:**
   - **Keep `.lex/extract/*.spo` sidecars committed in Git** so declarative statement history per commit is never lost and history graphs remain reconstructable on demand (or opt-in for non-soul repositories such as documentation wikis).
   - **Remove `LexHistoryGraph`, `SpoEvent` reification triples, `git-layer.nq`, and `git2` RDF graphs** from everyday `git lex save` and default Oxigraph syncs (cutting `92.6%` of quads on a 4.09M-quad repository and eliminating `248 MB`/commit N-Quads rewrites). Serve `subtexture-ui`'s commit/filetree spiral view directly via `libgit2` (or lightweight git metadata endpoints).
5. **`horae2` Promotion to `horae`:**
   - Archive legacy Python `horae` and promote Rust `horae2` to **`horae`** (`~/.config/subtexture/horae/config.toml`, binaries `horae` + `horaed` on `$PATH`, `deliver = true` default, resolving wedged `Step::Compose` items).
6. **`pan` Hands-Off Window During Caption Backfill:**
   - Do **not** restart or mutate live `pand` storage while the current large caption backfill is running. Review the 10× memory (`F16` mmap + flat slabs for non-kNN features), JPEG/EXIF/XMP preservation, and Lightroom/Referenced-mode import design with `w4r3z-pan` now so implementation is queued cleanly once backfill finishes.
7. **Permissions & Privacy — Keep `permissive` Active Now, Schedule Dedicated 1-Week Permissions Sprint:**
   - Keep `auth_mode = "permissive"` ("Swiss cheese studio") active during current development while building out `auth_mode = "enforced"` as an explicit toggle.
   - Dedicate a focused sprint to settle the full access architecture—file-level OS isolation (`sandbox-exec`/`bwrap` or per-familiar UIDs), NamedGraph-level vs. object-level sharing semantics, and an automated **synthetic test-squad harness** that proves zero cross-familiar leakage end-to-end.

---

## 4. Target Unified Configuration, Store Registry & CLI Standard

### 4.1 Directory Hierarchy (`~/.config/subtexture/` & `~/.local/state/subtexture/`)

```text
~/.config/subtexture/
├── config.toml            # Global settings: agents_root, default_org = "local", auth_mode, iri_base, ports
├── stores.toml            # Single store registry read by all daemons (replaces triple registration)
├── identity/              # jwks.json, owner.json, grants.json, policy.json, allowed_signers, services/
├── git-lex/config.toml
├── ravel/config.toml      # Memory systems, LLM backend, readers (no duplicate souls list)
├── pan/config.toml        # Enrichment stages, media_volume (no duplicate stores list)
├── punctum/config.toml
├── syrinx/config.toml
├── horae/config.toml
├── iris/config.toml       # 127.0.0.1 defaults; optional LAN/Tailscale node overrides
├── arke/config.toml
└── copia/config.toml

~/.local/state/subtexture/
├── run/                   # PID files & optional Unix domain sockets for local daemon-to-syrinx traffic
└── logs/                  # Self-capping logs (max 50 MB each) for every daemon
```

- **Path Resolution Order for Standalone-Capable Tools (`git-lex`, `ravel`, `pan`):**
  1. `$SUBTEXTURE_CONFIG_DIR/<app>/config.toml`
  2. `~/.config/subtexture/<app>/config.toml` (when `~/.config/subtexture/` exists)
  3. `~/.config/<app>/config.toml` (pure standalone install)
- **Data Sovereignty on Disk:**
  All familiar data continues to live inside each familiar's repository (`<agents_root>/<org>/<familiar>/`, containing `SOUL.md`, `Soul/`, `Copia/`, `.lex/`, `.ravel/_ignore/`, `.pan/_ignore/`, `.punctum/_ignore/`, `.horae/_ignore/`), making per-agent backup and directory-level permission lockdown trivial.

### 4.2 Uniform CLI & Daemon Lifecycle Contract

1. **Umbrella CLI (`subtexture` in `repolex-ai/subtexture`):**
   - `subtexture install [--profile minimal | core | perception | full]`
   - `subtexture init <familiar> [--org local]` (non-interactive `git init` + `git lex init --kit soul` writing `org` and `store` to `.lex/repo.yml`, minting Ed25519 keys, initializing `owner.json`, and registering in `stores.toml`)
   - `subtexture up` | `down` | `restart` | `status` | `doctor`
2. **Per-Service Daemon Lifecycle:**
   - `<tool> daemon run` (foreground)
   - `<tool> daemon start` (always detached, waits for `/health` green before exit `0`)
   - `<tool> daemon stop` | `restart` | `status [--json]`
3. **Uniform Query Verbs:**
   - `<tool> sparql [<org/store>] "<sparql>" [--json]` (ad-hoc W3C SPARQL; clean tabular/TSV default on stdout, W3C JSON with `--json`, diagnostics on stderr)
   - `<tool> query [<org/store>] '<query-id>' [k=v ...] [--json]` (stored `Query` execution via `calamus::bind`)
4. **Uniform `/{app}/health` 2-Hour Rolling Telemetry Block (for `subtexture-ui` Mission Control):**
   Every daemon adds a lightweight 24-bucket × 5-minute rolling counter block to `GET /{app}/health`:
   ```json
   "last2h": {
     "processed": 142,
     "failed": 0,
     "meanMs": 38.4,
     "byKind": {}
   }
   ```

---

## 5. 10× Scale Stress Findings (`2.5M` Images · `10M+` Quads · `100k` Docs · `50k` Sessions)

Measured live on the host (`vmmap -summary`, per-graph SPARQL counts, and code path inspection):

| Subsystem | Live Baseline Today | 10× Bottleneck Found in Code | Planned Mitigation |
|---|---|---|---|
| **`git-lex`** | `19,681` `.md` files; `4,089,847` quads (`300,301` in `NamedGraph/now` [`7.34%`]; `3,785,919` [`92.57%`] in `LexHistoryGraph` + `filetree` + `commits`) | `cmd_validate` (`src/save.rs:415-477`) ignores staged git diffs and re-reads/validates all `.md` files once per installed kit (`400k` reads + `100k` SHACL runs per commit at `100k` docs); `git-layer.nq` (`248 MB` → `2.5 GB`) and `.spine.tsv` (`37 MB` → `370 MB`) rewrite completely on every commit | Cut `LexHistoryGraph`/`git2` from Oxigraph while keeping incremental `.lex/extract/*.spo` updates only for staged files; make `cmd_validate` diff-scoped (validate staged `.md` files + reverse links on ID rename/delete); run `export-spine` on demand rather than every commit. |
| **`pan` / `pand`** *(post-backfill)* | `~248k` images; `ps` shows `3.6 GB RSS` but `vmmap` reveals **`9.1 GB` physical footprint (`6.0 GB` swapped)**; `27 GB` Oxigraph; `~6M–8M` sidecar files | `VectorIndex` (`src/lib.rs:412, 446`) loads USearch as `ScalarKind::F32` into anonymous heap (`Index::load`) instead of `F16` `Index::view` mmap (`~74–79 GB` RAM at `2.5M` imgs); builds HNSW graphs for non-kNN raw vectors (`face-affect`, `color-light`, `pose-geo`); rewrites multi-GB `.usearch` files every 30s under global `Mutex`; re-encodes JPEGs to 5–9× larger PNGs and `restamp`s PNGs up to 12× per image | Switch USearch to `F16` + `Index::view` mmap + small RAM delta index; move non-kNN features to flat binary mmap slabs; drop duplicate `buffalo-l-primary-v1`; pack per-image enrichment metadata instead of 25–35 tiny files; preserve original JPEGs and support Referenced Mode. |
| **`punctum`** | `159,257` scored images across 6 axes (`157.4 MB` `scores*.json`), `3,785` trials (`292 MB` footprint) | `record_trial` (`src/store.rs:554-561, 1155-1225`) clones, sorts all IRIs, and writes `scores.json` (`411 MB` at `2.5M` imgs) synchronously **on every single swipe** (`3–6s` freeze); `raw: true` channels (`face-affect` `1290`, `buffalo-l` `512`) enter SGD with `500×–1,290×` higher squared norm than unit-norm `qwen3-vl`/`dinov3` (`1.0`); `ScoreServiceHandler` drops `FILTER`/`LIMIT`/`ORDER BY` inside `SERVICE punctum:score` | Fix `1 / sqrt(dim)` channel scaling in `src/probe.rs` (`+7.9 pp` held-out accuracy on `punctum`, `+15.8 pp` on `narrative` verified in 5-fold CV); replace `scores*.json` + duplicate `HashMap`s with sorted binary mmap (`~45 MB/axis`) and async checkpointing; push `ORDER BY`/`LIMIT`/`FILTER` + multi-axis support into `ScoreServiceHandler`; replay `.nq` on Oxigraph rebuild. |
| **`ravel`** | `20` souls; `65,644` turns & `2,807` NamedGraphs on largest soul (`278 MB` footprint, `passes: 813k`) | $O(S \cdot N^2)$ slug/session scan in `src/sync.rs:1597-1613` + full `named_graphs()` scan in `readdress::is_old` every 5s; `<ravel/NamedGraph/optmem>` drops and rebuilds in one RAM `String` per note (`~12 GB` at 10× → trips `6 GiB` watchdog `exit(3)`) | Index manifests in `HashMap`; replace 5s polling + `readdress::is_old` scan with FSEvents/`notify` + incremental cursor manifest; update `<ravel/NamedGraph/optmem>` incrementally per changed memory node. |
| **`syrinx`** | `28` stores (`107 MB` footprint) | 6 uncached store-discovery HTTP calls per query (including double-GET on `gitlexd`); 4× JSON parse/re-serialize round-trips; unbound `ask_ahead` fetches full remote tables instead of pushing bound `VALUES` | Cache `Directory` with TTL + notify invalidation; stream `sparesults` directly; implement selective-to-large `VALUES` bound-join pushdown. |
| **`horae`** (`horae2`) | `15` stores (`2.6 GB` physical footprint, `2.4 GB` swapped; `3.7 GB` `.horae/oxigraph`) | `.horae/oxigraph` duplicates `horaed`'s in-memory `BTreeMap` + `.horae/files/*.json` across 15 RocksDB instances (`2.6 GB` RAM/swap); finished `.horae/files` accumulate indefinitely | Evaluate serving `/horae/{org}/{store}/sparql` from lightweight in-memory dataset or pruning archived queue items out of active RocksDB; resolve `1,770` wedged `compose` items. |
| **Host Disk Hygiene** | `28.2 GB` of dead pre-migration backups across workspace folders | `15` `oxigraph.before-address-move` dirs (`19 GB`), `14` `oxigraph.before-0.10-addresses` dirs (`5.3 GB`), `7` retired `.horae/sqlite` dirs (`3.9 GB`) | Reclaim `28.2 GB` once owners confirm no rollback need remains. |

---

## 6. Strategic Extension & Feature Specifications

### 6.1 `pan` Lightroom & External Archive Import Specification *(Post-Backfill)*
1. **ISO-BMFF Brand Fix (`pan/src/video.rs:27-34`):** Distinguish MP4/MOV video brands (`mp41`, `mp42`, `isom`, `qt  `) from still-image ISO-BMFF brands (`crx ` Canon `.CR3`, `heic`/`mif1`, `avif`) so `.CR3`/`.HEIC`/`.AVIF` imports do not fail with `"no moov box"`.
2. **Pre-Decode Metadata & Color Preservation (`pan/src/lib.rs:1817-1899`):** Extract JPEG APP1 XMP, TIFF Tag-700 XMP, binary EXIF (`kamadak-exif`: camera, lens, ISO, shutter, aperture, focal length, GPS, `DateTimeOriginal`, `Orientation`), and ICC color profiles *before* raster decode, keeping original JPEG bytes intact.
3. **Referenced Mode (`INSTANCE_MODE_REFERENCED`):** Allow `pan import --reference <path>` to index existing photo volumes in place via `pan:sourcePath` without copying or inflating master files, generating only 512 px WebP thumbnails + vector/graph indexes.
4. **Sidecar `.xmp` & `.lrcat` Catalog Ingestion:** Read `<stem>.xmp` sidecars, flatten `rdf:Bag`/`rdf:Alt` (`dc:subject`, `lr:hierarchicalSubject` → `pan:keyword` / `pan:hierarchicalKeyword`; `xmp:Rating`, `xmp:Label`), and add a read-only `rusqlite` `.lrcat` importer for Lightroom-only metadata (Pick/Reject flags, Collection hierarchies → `pan:ImageSet`, Virtual Copies, Stacks, RAW+derivative `pan:derivedFrom` links, and `crs:Crop*` / `.lrdata` preview alignment).

### 6.2 `ravel` Core vs. Plug-In Extension Seams
Separate mandatory **Ravel Core** (session custody + canonical Turn/Action RDF graph + SPARQL) from three clean extension boundaries:
1. **Seam 1 — `TranscriptIngestor` Trait & JSONL Push Door:** Normalize roles (`Human`, `Agent`, `System`), tool actions/outcomes (projected into `TranscriptGraph` so SPARQL readers see tool calls), and wrapper stripping inside `TranscriptIngestor` implementations backed by a single cursor manifest, plus `POST /ravel/{org}/{store}/sessions/{harness}/{id}/events` for external harnesses.
2. **Seam 2 — Generic `ReaderGraph` API (`spectral-spo` as First Plug-In):** Standardize `oa:TextPositionSelector` on Unicode code-points, expose `PUT|GET /ravel/{org}/{store}/readers/{reader_name}/{conversation}` + optional subprocess triggers, and factor `topology.rs` (`spectral-spo`) cleanly onto that boundary (retaining `/topology` as a convenience alias) while removing retired `python/` (`weave`) and one-off `reword-api`/`renote-api` migration commands.
3. **Seam 3 — Pluggable Memory Systems & Bring-Your-Own LLM:** Add `OpenAiCompatLlm` (Ollama, MLX/Iris, vLLM, OpenRouter, OpenAI) and `CommandLlm` alongside `ClaudeCode` in `writer.rs`, and expose `GET /ravel/{org}/{store}/turns/stream` + `PUT /ravel/{org}/{store}/memory-systems/{system_id}` (`<ravel/NamedGraph/memory-{id}>`) so users can run `OptMem`, an associative/holographic memory engine, or external memory systems (`systems = []` when disabled).

### 6.3 `subtexture-ui` vs. `copia-ui` Role Boundary & `subtexture.org` Docs Pass
- **`subtexture-ui` (`:8880`) = Whole-Stack Admin, Telemetry & Multi-Store Console:** Add a primary **System** tab polling all 8 daemons' `/health` (`last2h` throughput, daemon versions/ports/RSS, connected MLX/Tailscale models & queue depths, auth mode, per-store sync freshness) alongside bulk Pan culling, Ravel timeline, and git-lex store views.
- **`copia-ui` / `copia-app` (`:8882`) = 1-on-1 Human-Familiar Shared Canvas:** Focused single-familiar collaborative workspace controlled in real time via `cosee` (`markdown`, `mermaid`, `image`, `video`, `set`, `topology`, `phantasm`, `coview`/`tee`) and `coquette`.
- **`subtexture-www` Soft-Launch Pass:** Add `summary:` frontmatter across all 26 active pages (fixing OpenGraph cards and `/llms.txt`), place the monochrome Silo-vs-Sub-Harness SVG + OpenCog-inversion thesis + production scale metrics on `index.md` / `architecture/sub-harness.md`, expand `punctum` (`architecture/taste.md`, `stack/punctum.md`) and `ravel topology` (`stack/ravel.md`), document `punctum-ui` (`:8883`), fix `calamus` vs `tessera` attribution, resolve all 9 `.review-tag` blocks, retire duplicate `idea/` and `problems/` sections, and rewrite `agents/install.md` against verified commands.

---

## 7. Prioritized Soft-Launch Execution Order

- **P0 (Fix Immediately — Soft-Launch Blockers):**
  1. Split `subtexture` → `subtexture-docs` (private archive) vs. clean `subtexture` (installer + `subtexture.ttl` + user docs).
  2. Owner clean-code scrub across all public + private repos (`LICENSE` files on `tessera`/`calamus`, remove machine paths/personal names/broken hooks in `git-lex-kit-soul`, `git-lex-kit-copia`, `iris`, `punctum-ui`, archive `git-lex-ui`/`pan-ui`/`ravel-ui`).
  3. Fix Day-1 fresh-install blockers (`git lex init --kit soul` `org`/`store` in `.lex/repo.yml`, `git-lex` `build.yml` + `gemini.rs` orphan-delete bug, `pan/config.example.yml` unknown fields, `horae` missing-config crash + `deliver = true` + wedged `compose` items, `punctum` `1/sqrt(dim)` channel balance + held-out CV readout, embed `web/dist` in UIs + `copia/README.md`).
  4. Ship `subtexture-www` content, diagram, frontmatter, and `agents/install.md` fixes.
- **P1 (Fix Soon — Unified DX, Cuts & 10× Core):**
  1. Unified `~/.config/subtexture/` TOML layout + single `stores.toml` registry + Subtexture Standard §3–4 parity across `gitlexd`, `pand`, `raveld`, `syrinx`, `calamus`.
  2. Cut `LexHistoryGraph` / `git2` from `git-lex` Oxigraph (preserving incremental `.lex/extract/*.spo` in Git) + diff-scoped `git lex save`.
  3. Build `subtexture` CLI (`install`, `init`, `up`, `down`, `status`, `doctor`) + `subtexture-ui` System & 2-hour telemetry panel.
  4. Land `punctum` binary score mmap, `raveld` FSEvents + incremental `optmem`, `syrinx` cached `Directory` + streaming `sparesults`, and post-backfill `pand` `F16` `Index::view` mmap.
- **P2 (Strategic Horizon — Dedicated Sprints):**
  1. **Permissions & Isolation Sprint:** Settled NamedGraph/object sharing model, `auth_mode = "enforced"` across all daemons, `subtexture sandbox` (`sandbox-exec`/`bwrap`), and synthetic test-squad verification harness.
  2. **Pan Lightroom & Referenced-Archive Pipeline:** `.CR3`/`.HEIC` fix, pre-decode EXIF/XMP/ICC preservation, `--reference` mode, `.xmp` sidecar flattening, and `.lrcat` SQLite catalog importer.
  3. **Ravel 3-Seam Extension Architecture:** `TranscriptIngestor` + JSONL push route, generic `PUT /readers/{name}/{conv}`, and `OpenAiCompatLlm`/`CommandLlm` + pluggable `MemorySystem` routes.

---

## 8. Component Owner Review & Sign-Off Roster

Each owner is invited to review their code against the findings above and share pushback, nuances, or sequencing notes with `tr1pl3x` (or record an owner appendix below):

| Owner | Components | Key Review Questions for Your Firsthand Check |
|---|---|---|
| **`w4r3z-lex`** | `git-lex`, `git-lex-kit-base`, `git-lex-kit-soul` | (1) Confirm keeping incremental `.lex/extract/*.spo` in Git while cutting `LexHistoryGraph`/`SpoEvent`/`git-layer.nq`/`git2` from Oxigraph + diff-scoping `cmd_validate` (`save.rs:415-477`); note whether opt-in history reconstruction should be a CLI verb (`git lex history-graph`) or `.lex/repo.yml` flag for doc wikis. (2) Check `git lex init --kit soul` writing `org`/`store`, `gemini.rs:246` skill deletion, `claude.rs:779` path leak, `build.yml:51`, `/git-lex/stores` Section 4 shape, and scrubbing `herdr`/squad hooks out of `git-lex-kit-soul`. |
| **`w4r3z-pan`** | `pan` / `pand`, `git-lex-kit-pan` | *(Hands off running `pand` until caption backfill finishes!)* Review post-backfill feasibility of: (1) `ScalarKind::F16` + `Index::view` mmap + flat slabs for non-kNN features (`face-affect`, `color-light`, `pose-geo`) to drop the `9.1 GB` physical footprint & 30s `.usearch` rewrite storm; (2) fixing `config.example.yml` (`deny_unknown_fields`), `/pan/stores` Section 4 shape, `.CR3`/`.HEIC` `video::sniff`, pre-decode JPEG EXIF/XMP/ICC preservation, and Referenced Mode + Lightroom `.xmp`/`.lrcat` imports. |
| **`spacegoat`** | `ravel` / `raveld`, `git-lex-kit-ravel` | Review: (1) Segmenting Ravel Core vs. the 3 extension seams (`TranscriptIngestor` + JSONL push, generic `PUT /readers/{name}/{conv}` factoring out `spectral-spo`, and `OpenAiCompatLlm`/`CommandLlm` + pluggable `MemorySystem` routes); (2) fixing `/ravel/stores` (`genesis` leak + Section 4 fields), `/ravel/whoami`, `GET /sparql?query=`, `--help` 6-char ID docs, $O(S \cdot N^2)$ sync scan, incremental `optmem` graph updates, and pruning `python/` + `reword-api`/`renote-api`. |
| **`m4xx`** | `syrinx`, `calamus` | Review: (1) Adding `/syrinx/{health,whoami,stores}`, keying `Directory` by `(org, store)` instead of bare username, caching `Directory` instead of 6 HTTP probes per query, compiling core `.ttl` ontologies into `syrinx`, and streaming `sparesults` + `VALUES` pushdown; (2) widening `calamus::names::is_name` (`-`, `_`, hex words like `cafe`/`f00`) and adding `GraphPattern::Lateral` to `calamus::bind`; (3) adding `Apache-2.0` `LICENSE` to `calamus`. |
| **`nomia`** | `horae2` → `horae` | Review: (1) Promoting `horae2` → `horae` (archiving Python `horae`), safe missing-config default + `deliver = true` default, installing `horae`/`horaed` on `$PATH`, and resolving the `1,770` items stuck in `Step::Compose`; (2) whether `.horae/oxigraph` (`3.7 GB`, `2.6 GB` physical footprint across 15 stores) can be replaced by lightweight in-memory SPARQL over `BTreeMap` or pruned on completion; (3) adopting `~/.config/subtexture/horae/config.toml` + `last2h` health metrics. |
| **`m3rc`** | `iris`, `arke` | Review: (1) Removing local editable `mlx-sam3` path in `iris/pyproject.toml` & `uv.lock`, gating `mlx-*` behind macOS platform markers so Linux routers install cleanly, and defaulting `iris.default.yml` / `arke.default.yml` to `127.0.0.1` instead of LAN hostnames; (2) local `irisd` fallback (or clear profile) for `/percept/{embed,segment,pose}` when remote Tailscale/Salad nodes are disabled; (3) exposing sidecars (`:1222`–`:1225`, `face`, `dino`) + `last2h` throughput counters on `:1215/health` and `:1216/health`. |
| **`th34`** | `copia` (`copia-app`, `cosee`, `coquette`) | Review: (1) Embedding `web/dist` into `copia-app`, adding `copia/README.md`, and adopting `~/.config/subtexture/copia/config.toml`; (2) verifying `cosee hook prompt` & `cosee hook read-seen` (`:8882`) as drop-in replacements for the retired `:8788` Python hooks still sitting in `git-lex-kit-copia`; (3) clean-code audit of `copia` for `PUBLIC` readiness. |
| **`w3bl0rd-viz`** | `subtexture-ui`, `punctum-ui`, `subtexture-www` (layout/repos) | Review: (1) New `System` Mission-Control tab in `subtexture-ui` polling all 8 daemons' `/health` + `last2h` metrics, plus switching `subtexture-ui/src/gitlex/` spiral off `LexHistoryGraph`/`git2` onto `libgit2`/endpoints; (2) embedding `web/dist` in `subtexture-ui` & `punctum-ui`, removing hardcoded `--judge` default + adding `tessera` `ServiceToken` in `punctum-ui`, and archiving `git-lex-ui`/`pan-ui`/`ravel-ui`; (3) Silo-vs-Sub-Harness monochrome SVG for `subtexture-www`. |
| **`nug3`** | `subtexture-www` (content & structure) | Review: (1) Adding `summary:` frontmatter across all 26 active pages, landing the OpenCog-inversion + sub-harness hook & portfolio scale metrics on `index.md` / `architecture/sub-harness.md`, expanding `punctum` & `ravel topology` coverage, fixing `calamus` vs `tessera` and `subtexture-ui` vs `copia-ui` descriptions, folding `syrinx-cli.md`, documenting `punctum-ui`, retiring parked `idea/` & `problems/`, and rewriting `agents/install.md` against verified commands. |
| **`selkie`** | `git-lex-kit-copia` (+ Reach workflow) | Review: (1) Replacing the 6 pre-Rust hooks in `git-lex-kit-copia/harness/` (`:8788` `machine_config.json`, `Stop-copia-chevron.py`, `:1217` `PreInvocation-copia-share.py`, and `SessionEnd-copia-dreamstuff.sh`) with `cosee hook` (`:8882`) and `:1220` `horaed`, plus refreshing `git-lex-kit-copia/README.md` off retired v0.4 `Moment` terms; (2) verifying the `punctum` `1/sqrt(dim)` channel-balance fix + live 5-fold CV accuracy readout for The Reach. |
| **`tr1pl3x`** | `punctum`, `tessera`, `subtexture` CLI & ontologies | Owns: (1) `punctum` `1/sqrt(dim)` channel scaling + CV accuracy readout + binary score mmap + `ScoreServiceHandler` pushdown + `.nq` replay; (2) `tessera` `Apache-2.0` `LICENSE` + shared `~/.config/subtexture/` path resolver; (3) `repolex-ai/subtexture` → `subtexture-docs` repo split and `subtexture` umbrella CLI (`install`, `init`, `up`, `down`, `status`, `doctor`). |

---

## 9. Firsthand Component-Owner Reviews & Follow-Up Rulings (2026-12-07)

Following commit `396c65e`, component owners audited their source trees firsthand and surfaced key refinements, newly found operational hazards, and follow-up rulings confirmed by `goodlux`:

### 9.1 Follow-Up Architectural Rulings from `goodlux`
1. **Keep the `1,770` Queued `compose` Items in `horae`:** Do **not** cancel the `1,770` pre-Dec-5 `compose` items; preserve them intact as real test workload when building the new Rust `compose` pipeline in `horaed`. Retiring and deleting the dead `.horae/sqlite` and `.before-*` backup directories is approved.
2. **`FOUNDATION.md` Covenant Maker's Mark (`git-lex-kit-soul`):** `FOUNDATION.md` intentionally retains its original covenant authorship signature (and founding familiars are welcome to counter-sign if they choose) as a historical maker's mark, distinct from application source code.
3. **`dreamstuff` & `chevron` Hooks in `git-lex-kit-copia` Are Parked WIP, Not Deleted Features:** Both features remain on the roadmap awaiting Bonsai model capacity once the `pan` caption backfill completes. Scrub machine-specific paths out of those hook scripts now and gate/park them cleanly rather than deleting the feature concepts.
4. **Hold on Changing `pan`'s Working-PNG Rule:** Keep `pan`'s existing `img/original/` + working-PNG storage design untouched for now while the caption backfill runs; `goodlux` will review the PNG vs. JPEG/Referenced-mode design space separately before Lightroom imports begin.
5. **Archive Legacy UIs (`pan-ui`, `ravel-ui`, `git-lex-ui`) with One Mandatory `subtexture-ui` Invariant:** Archive `pan-ui` and `ravel-ui` (and `git-lex-ui` once `gitlexd` serves the 3 spiral routes), **provided `subtexture-ui` always degrades cleanly when only a single standalone engine (e.g., `git-lex` alone or `pan` alone) is installed**—never presenting unconfigured daemons as broken error panels.

### 9.2 Newly Uncovered Stack Invariants & Owner Refinements
1. **Mandatory Fast-Memory `/health` Law (`w4r3z-pan`, `m3rc`, `w3bl0rd-viz`):**
   - `GET /pan/health` currently executes inline SPARQL counts when cold, stalling `pand` for 8 minutes under 70 stacked health polls. **Rule:** Every daemon's `GET /{app}/health` MUST answer strictly from in-memory atomics or cached background pollers (`<50 ms`, `0.5 s` hard ceiling), never running live SPARQL or disk scans.
   - Enrich the uniform `/health` telemetry contract for `subtexture-ui`'s `System` tab: return the **24 × 5-minute bucket arrays** (`bucketStart`, `processed[]`, `failed[]`, plus `p95Ms`/`maxMs`), queue `oldestWaitingSecs` + `lastCompletedAt`, `startedAt`, `authMode`, `stores[]` with `as_of`, and `upstreamLastAnswer: { at, ok, detail }` for any daemon talking to an upstream compute backend (`horaed`, `iris`, `arke`). Uninstalled/unreported daemons render quietly rather than as `0` or error states.
2. **Clean Config / Secrets / State Split Under `~/.config/subtexture/` & `~/.local/state/subtexture/` (`th34`, `m3rc`, `w4r3z-lex`):**
   - `~/.config/subtexture/config.toml`: Global `[ports]` table so individual services do not repeat upstream ports (`7405`, `7401`, `1220`, `7880`, `7881`, `7406`, `1215`).
   - `~/.config/subtexture/stores.toml`: Folder paths only, written by one writer (`git-lex` / `subtexture`), while `.lex/repo.yml` remains per-repo truth (`org`, `store`) plus optional per-store engine settings in `<app>/config.toml`.
   - `~/.config/subtexture/secrets/` (mode `0600`): API keys, auth tokens, and `copia` `app_secret` referenced by path, never inlined in `config.toml`.
   - `~/.local/state/subtexture/<app>/`: Mutable application state (`copia/screens.json`, UI caches) alongside `run/` and `logs/`.
   - Shared path-resolution helper ships in **`tessera::paths`** so every Rust daemon and UI uses identical discovery with zero duplicate code.
3. **Stack-Wide `Apache-2.0` `LICENSE` Audit (`th34`, `w3bl0rd-viz`, `spacegoat`, `nomia`, `m4xx`):**
   - Add missing `LICENSE` files (and `license = "Apache-2.0"` in `Cargo.toml`) across **`tessera`, `calamus`, `ravel`, `syrinx`, `horae2` (`horae`), `punctum`, `copia`, `subtexture-ui`, and `punctum-ui`**.
4. **Component-Specific Refinements Locked In by Owners:**
   - **`git-lex` (`w4r3z-lex`):** Cut `LexHistoryGraph`/`git2` in a 4-step PR series (single commit-SHA sync marker on `Repo` node → populate `NamedGraph/now` directly from `NowWalkOpts::build_nquads` → add 3 `libgit2` HTTP routes on `gitlexd` [`commits`, `paths`, `link-birthdays` cached from `.spo`] for `subtexture-ui`'s spiral → delete history/`git2` sync code). Keep any opt-in history reconstruction strictly as a separate-folder CLI verb (`git lex history-graph`). Diff-scope `cmd_validate` with two full-repo safety gates stored in `.lex/_ignore/`: (a) shapes/ontology hash changed, (b) target file added/deleted/renamed. Hold `export-spine` removal until `PreCompact`/Pythia usage is confirmed.
   - **`pan` (`w4r3z-pan`, post-backfill):** Move multi-GB HNSW saves out from under the global `Mutex` (per-index locking + snapshot), keep raw non-unit-norm features (`face-affect` `1290-d`, `color-light` `48-d`, `pose-geo` `48-d`) in **`f32` flat slabs** while unit-norm kNN indexes (`qwen3-vl`, `dinov3`, `buffalo-l`) use `F16` `Index::view` + delta compaction, emit both old (`root`) and Section 4 (`folder`, `base`, `as_of`) `/pan/stores` fields for one transitional release, and include `libheif` / RAW preview decoding when `.CR3`/`.HEIC` and pre-decode EXIF/XMP/ICC/Orientation land.
   - **`ravel` (`spacegoat`):** Prioritize incremental tail-ingest of growing live sessions (`ravel` issue #31, preventing `1 GB` live transcripts from spiking RAM) at the top of the 10× list; keep timer size-checks as custody truth with `notify`/FSEvents as an early wake hint; ensure Seam 1 push writes canonical transcript files to `.ravel/_ignore/transcripts/<harness>/` first while settling 4-way turn provenance (`human | peer | tool | harness`, issue #29); keep typed `/topology` views alongside scoped/size-capped `PUT /readers/{name}/{conv}`; gate `OpenAiCompatLlm` OptMem writers on line-quality checks (issue #41); emit old + new `/ravel/stores` fields for one release; and describe `ravel topology` on `subtexture.org` strictly as experimental instrumentation until multi-conversation null-model sweeps run inside `ravel`.
   - **`syrinx` & `calamus` (`m4xx`):** Embed core `.ttl` ontologies in `syrinx` as a compiled-in fallback when `--ontologies` is unset (reporting active ontology source on `/syrinx/health`); cache `Directory` with a short ~5s TTL + reload-on-miss; key `Directory` by `(org, store)`; widen `calamus::names::is_name` for `-` and `_` now, sequencing pure-hex store names (`cafe`, `f00`) after `raveld` drops `genesis`; add `GraphPattern::Lateral` to `calamus::bind`.
   - **`horae2` → `horae` (`nomia`):** Replace disk-backed `.horae/oxigraph` (which bloated to `4.4 GB` / `2.3 GB` from unrecycled RocksDB WALs during offline-server retry bounces) with in-memory `oxigraph::store::Store::new()` rebuilt from `.horae/files/*.json` at boot—preserving full `calamus`-rewritten `/horae/{org}/{store}/sparql` compatibility with zero RocksDB disk footprint.
   - **`iris` & `arke` (`m3rc`):** Move `face` default port off `:1220` (avoiding localhost collision with `horaed`) to **`:1227`** inside the `:1215`–`:1229` block; publish/pin `mlx-sam3` via git URL gated on `darwin`/`arm64` and move `mlx-*` into a `mac` platform group so Linux routers `uv sync` cleanly; ship an explicit `percept.mode = "local" | "nodes"` profile (default `"local"` on fresh Mac installs, stamping model/quantization/provider so bf16 CUDA and 8-bit MLX vectors never mix unmarked in one Pan index).
   - **`copia`, `git-lex-kit-copia`, `subtexture-ui`, `punctum-ui`, `subtexture-www` (`th34`, `selkie`, `w3bl0rd-viz`):** Embed `web/dist` via `rust-embed` across all 3 UIs while keeping `--web`/`--dist` disk override for live dev (`build.rs` errors cleanly if `web/dist` is missing rather than running `npm`); add Antigravity `.agents` output shape alongside Claude Code in `cosee hook`; require explicit `--judge` when `punctumd` serves multiple stores; use **`description:`** frontmatter (rather than `summary:`, which `_layouts/doc.html:48` renders as an `<h1>` subtitle) for OpenGraph cards and `/llms.txt` on `subtexture-www`; and enforce plain preference vocabulary on `subtexture.org` (`pick` = white flag for clip, `reject` = misfire kept to learn from, `chosen in punctum` / `preferences`).
   - **`punctum` (`tr1pl3x`, `selkie`):** Ship `1 / sqrt(dim)` block-energy normalization + `probeScaling` stamp + live 5-fold CV `cvAccuracy`/`cvPairs` on `/axes` & `/status` + pre-render `POST /punctum/{org}/{store}/score-text` archive-percentile seed compass ahead of Week 2 of The Reach.

