# Subtexture

Subtexture is user-owned semantic infrastructure for persistent agents: Git-backed documents and ontologies (`git-lex`), structured conversation transcripts and biography (`ravel`), content-addressed media and perceptual vectors (`pan`), federated OWL 2 QL SPARQL (`syrinx`), durable work queues (`horae`), and personal preference probes (`punctum`).

Every engine in the stack can run standalone or coordinate together under one shared configuration directory (`~/.config/subtexture/`).

This repository holds:
- **`subtexture`** — the pure-Rust umbrella CLI for host initialization, store registration, `<500 ms` service health inspection, non-destructive daemon supervision, diagnostics, and component installation.
- **[`ontology/subtexture.ttl`](ontology/subtexture.ttl)** — the foundational OWL 2 base ontology (`Thing`, `Set`, `Query`, `NamedGraph`, and universal metadata properties).

Documentation and architecture guides live at [subtexture.org](https://subtexture.org).

---

## Quick Start

Build and install the `subtexture` CLI:

```bash
cargo install --path .
```

Initialize the host configuration and state layout (`~/.config/subtexture/` and `~/.local/state/subtexture/`):

```bash
subtexture init
```

Register a repository folder and inspect stack health:

```bash
subtexture store add /path/to/your/repository
subtexture status
subtexture doctor
```

Preview or run component installations from `repolex-ai`:

```bash
subtexture install --dry-run
subtexture install git-lex ravel pan
```

Start or stop installed local daemons (running daemons are left untouched by `up`):

```bash
subtexture up
subtexture down
```

Add `--json` to any command for structured machine-readable output.

---

## Host Directory Layout

Resolved through [`tessera::paths::SubtexturePaths`](https://github.com/repolex-ai/tessera):

- `~/.config/subtexture/config.toml` — global `auth_mode` (`"permissive"` or `"enforced"`), `bind_host`, optional `agents_root`, and `[ports]`.
- `~/.config/subtexture/stores.toml` — atomic folder-list registry of repositories (while `.lex/repo.yml` inside each repository owns per-repository identity).
- `~/.config/subtexture/identity/` (`0700`) — Ed25519 keyring and grants.
- `~/.config/subtexture/secrets/` (`0700`) — credential files referenced by path.
- `~/.config/subtexture/<app>/config.toml` — per-service TOML configuration (with standalone fallback to `~/.config/<app>/config.toml` when Subtexture is not installed).
- `~/.local/state/subtexture/{run,logs,<app>}/` — daemon PID files, logs, and mutable application caches.

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
