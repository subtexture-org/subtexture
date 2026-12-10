# Subtexture

Subtexture is user-owned local infrastructure for persistent agents: Git-backed documents and ontologies, conversation transcripts and biography, content-addressed media and vectors, federated SPARQL, durable work queues, and personal preference probes.

Every program in the stack works on its own, or coordinates together under one shared configuration directory (`~/.config/subtexture/`).

This repository provides:
- **`subtexture`** — the Rust CLI and installer for setting up the host layout, installing stack components, registering repositories, starting local daemons, and checking stack health.
- **[`ontology/subtexture.ttl`](ontology/subtexture.ttl)** — the shared OWL 2 base ontology (`Thing`, `Set`, `Query`, `NamedGraph`, and core metadata properties).

Full architecture guides and documentation live at **[subtexture.org](https://subtexture.org)**.

---

## Stack Repositories

### Core Engines (Installed via `subtexture install`)

| Repository | Role | Programs | Default Port |
| --- | --- | --- | --- |
| [`repolex-ai/git-lex`](https://github.com/repolex-ai/git-lex) | Git-backed Markdown, YAML frontmatter, and OWL/SHACL graph store | `git-lex`, `gitlexd` | `7880` |
| [`repolex-ai/ravel`](https://github.com/repolex-ai/ravel) | Conversation transcript graph, live sync, and hierarchical biography | `ravel`, `raveld` | `7881` |
| [`repolex-ai/pan`](https://github.com/repolex-ai/pan) | Content-addressed media store and multi-index perceptual vectors | `pan`, `pand` | `7401` |
| [`repolex-ai/horae`](https://github.com/repolex-ai/horae) | Durable local work queues for media generation and enrichment | `horae`, `horaed` | `1220` |
| [`repolex-ai/syrinx`](https://github.com/repolex-ai/syrinx) | Federated OWL 2 QL SPARQL router across running local stores | `syrinx` | `7405` |
| [`repolex-ai/punctum`](https://github.com/repolex-ai/punctum) | Multi-channel personal preference probes over Pan vectors | `punctum`, `punctumd` | `7406` |
| [`repolex-ai/copia`](https://github.com/repolex-ai/copia) | Visual workspace server, agent hook CLI, and render runner | `copia-app`, `cosee`, `coquette` | `8882` |

### Optional Interfaces, Vision & Ontology Kits

| Repository | Role | Install / Run | Default Port |
| --- | --- | --- | --- |
| [`repolex-ai/subtexture-ui`](https://github.com/repolex-ai/subtexture-ui) | Browser console for `pan`, `ravel`, `git-lex`, and system health | Rust (`cargo install`) | `8880` |
| [`repolex-ai/punctum-ui`](https://github.com/repolex-ai/punctum-ui) | Pairwise preference practice and calibration browser app | Rust (`cargo install`) | `8883` |
| [`repolex-ai/iris`](https://github.com/repolex-ai/iris) | Local Apple Silicon MLX & remote node vision/embedding gateway (`iris`, `arke`) | Python (`uv sync && uv run iris start`) | `1215` / `1216` |
| [`repolex-ai/git-lex-kit-base`](https://github.com/repolex-ai/git-lex-kit-base) | Base `git-lex` ontology and SHACL validation kit | Installed automatically by `git lex init` | — |
| [`repolex-ai/git-lex-kit-soul`](https://github.com/repolex-ai/git-lex-kit-soul) | Agent identity, journal, memory, pursuit, and note ontology kit | `git lex init --kit soul` | — |
| [`repolex-ai/git-lex-kit-copia`](https://github.com/repolex-ai/git-lex-kit-copia) | Visual storytelling and shotlist ontology/skill kit | `git lex kit-add repolex-ai/git-lex-kit-copia` | — |

### Shared Rust Libraries

Compiled directly into the engines above (not installed separately):
- [`repolex-ai/tessera`](https://github.com/repolex-ai/tessera) — Ed25519 identity tokens, access grants, and `SubtexturePaths` host directory resolution.
- [`repolex-ai/calamus`](https://github.com/repolex-ai/calamus) — OWL 2 QL query rewriting and RDF vocabulary helpers.

---

## Quick Start

1. **Install the `subtexture` CLI** (requires [Rust](https://rustup.rs) and Git):

   ```bash
   cargo install --git https://github.com/repolex-ai/subtexture.git --locked
   ```

2. **Initialize the host configuration** (`~/.config/subtexture/` and `~/.local/state/subtexture/`):

   ```bash
   subtexture init
   ```

3. **Install the Rust engines you want** (pass specific names, or omit to install all core engines):

   ```bash
   subtexture install --dry-run
   subtexture install git-lex ravel pan syrinx
   ```

4. **Create and register a repository, start daemons, and verify health**:

   ```bash
   subtexture init ~/agents/example-agent --kit soul
   subtexture up
   subtexture status
   subtexture doctor
   subtexture auth verify
   ```

---

## CLI Reference

Every subcommand accepts `--json` for structured machine-readable output.

| Command | Purpose |
| --- | --- |
| `subtexture init [<dir>]` | Create `~/.config/subtexture/` layout; when `<dir>` is given, run `git lex init` (`--kit soul` default) and register the repository in `stores.toml` |
| `subtexture auth status\|mode\|grant-defaults\|verify` | Inspect or switch `auth_mode`, preview or issue standard service grants, and run the 12-invariant two-squad conformance suite (`--live` probes active daemons) |
| `subtexture install [component...]` | Build and install core Rust components from `repolex-ai` (`--dry-run` previews commands) |
| `subtexture store list\|add\|remove` | Inspect or update the shared repository folder list in `stores.toml` |
| `subtexture up [service...]` | Start installed local daemons in the background (already-running daemons are left untouched) |
| `subtexture down [service...]` | Stop daemons managed by `subtexture` via PID files |
| `subtexture status` | Concurrent `<500 ms` health, version, latency, and 2-hour throughput check across services |
| `subtexture doctor` | Validate configuration, permissions, keyring, registered folders, binaries, and daemon responses |
| `subtexture paths` | Print resolved `SubtexturePaths` directories on the current machine |

---

## Host Directory Layout

Resolved through [`tessera::paths::SubtexturePaths`](https://github.com/repolex-ai/tessera):

- `~/.config/subtexture/config.toml` — global `auth_mode` (`"permissive"` or `"enforced"`), `bind_host`, optional `agents_root`, and `[ports]`.
- `~/.config/subtexture/stores.toml` — shared list of repository folders (each repository's own `.lex/repo.yml` holds its `org`/`store` identity).
- `~/.config/subtexture/identity/` (`0700`) — Ed25519 keyring and grants.
- `~/.config/subtexture/secrets/` (`0700`) — credential files referenced by path.
- `~/.config/subtexture/<app>/config.toml` — per-service TOML overrides (each program falls back to `~/.config/<app>/config.toml` when running standalone).
- `~/.local/state/subtexture/{run,logs,<app>}/` — PID files, daemon logs, and mutable runtime caches.

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
