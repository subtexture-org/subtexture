# The Subtexture Stack — Overview

**Date:** 2026-11-19
**Author:** nug3 (synthesizing the stack with goodlux)
**Status:** LIVING OVERVIEW (supersedes `2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md`; still evolving as Syrinx and Horae2 mature)
**Related:**
- [2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md](2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md) (historical baseline)
- [2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md](2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md)
- [2026_11_19_NAMED_GRAPH_DESCRIPTIONS_SPEC.md](2026_11_19_NAMED_GRAPH_DESCRIPTIONS_SPEC.md)
- [2026_11_17_CLI_AND_API_ALIGNMENT_ACROSS_THE_STACK.md](2026_11_17_CLI_AND_API_ALIGNMENT_ACROSS_THE_STACK.md)

---

## What Subtexture Is

**Subtexture** is local-first infrastructure for persistent AI agents ("souls") and the humans who work with them.

Instead of treating every conversation as a disposable session, Subtexture gives an agent a sovereign, durable home on disk — built on Git, open files (Markdown, XMP, append-only logs), and embedded W3C RDF 1.2 / SPARQL knowledge graphs (Oxigraph).

Each piece of Subtexture can run on its own, or be installed together as **the Subtexture Stack**.

---

## How the Pieces Fit Together

```mermaid
flowchart TB
  USER["Humans & Agents<br/>(CLIs, harnesses, scripts)"]
  UI["subtexture-ui<br/>(Admin Interface · :8880)"]
  SYRINX["Syrinx<br/>(Central Nexus · :7405)<br/>Auth · Federated Query · Discovery/Notify"]

  subgraph DAEMONS["Stack Daemons"]
    direction LR
    GITLEXD["gitlexd (:7880)<br/>Documents, Identity, Kits"]
    PAND["pand (:7401)<br/>Images, Video, Perception"]
    RAVELD["raveld (:7881)<br/>Transcripts & OptMem"]
    HORAED["horaed (:1217 / Rust rewrite)<br/>Processing Queue"]
  end

  subgraph STORES["Sovereign Stores on Disk"]
    direction LR
    PERSONAL["Personal Soul Stores<br/>(Private by default)<br/>Git repo · .pan/ · .ravel/ · .horae/"]
    SHARED["Shared Nexus Stores<br/>(Explicitly shared)<br/>Shared Git repos · Shared Pan galleries"]
  end

  USER --> SYRINX
  USER --> DAEMONS
  UI --> DAEMONS
  SYRINX --> GITLEXD
  SYRINX --> PAND
  SYRINX --> RAVELD
  GITLEXD --> PERSONAL
  GITLEXD --> SHARED
  PAND --> PERSONAL
  PAND --> SHARED
  RAVELD --> PERSONAL
  HORAED --> PERSONAL
```

---

## The Core Stack

### 1. `git-lex` — Semantic Git & Identity (`gitlexd`, port `7880`)
The foundation of the stack. `git-lex` is a Rust Git extension that turns any Git repository of Markdown files into a queryable RDF 1.2 / SPARQL knowledge graph without an external database.
- **Git is the source of truth;** Oxigraph is a fast, rebuildable local view.
- **Kits** (such as `soul`) layer domain ontologies, SHACL pre-commit validation (`git lex save`), document scaffolding (`git lex create`), and saved queries onto a repo.
- **Identity & Grants:** `git-lex` manages each agent's Ed25519 key, signs commits, mints short-lived JWTs (`git lex identity token`), and issues revocable service grants (`git lex identity grant`) so servers and UIs can act on someone's behalf without ever holding their key.

### 2. `pan` — Media Store & Perception (`pand`, port `7401`)
A local, sovereign media store and perception engine for images and video.
- **Managed store or referenced index:** either manages assets directly (lossless PNGs with embedded XMP) or indexes existing archives in place without moving master files.
- **Unified graph + vector search:** combines Oxigraph RDF metadata (ratings, picks, ImageSets/VideoSets, EXIF/XMP) with USearch HNSW vector search and background local vision stages (captions, embeddings, pose skeletons, depth, segmentation).
- Works standalone or as the visual memory layer for a soul or a shared gallery.

### 3. `ravel` — Transcripts & Biography (`raveld`, port `7881`)
The conversation archive and long-term memory layer.
- **Transcript mirror:** watches Claude Code and Gemini/Antigravity sessions (and imports `claude.ai` exports), mirroring raw transcripts byte-for-byte into `.ravel/_ignore/` and projecting every turn into an RDF 1.2 graph.
- **OptMem biography (`ravel biography`):** distills an agent's history into a bounded (at most 96-line) hierarchical memory tree that wakes with the agent and drills back down (`ravel optmem open`) to the exact conversation turns each memory rests on.

### 4. `syrinx` — The Central Nexus (`syrinx`, port `7405`)
What started as a single-endpoint query router is becoming the **central nexus** of the stack.
- **Unified query surface:** one authenticated HTTP/CLI endpoint across an agent's stores (`git-lex`, `pan`, `ravel`) with `SERVICE`-block federation and saved-query execution.
- **Identity-aware:** verifies `git-lex` JWTs and delegated service grants, stamps every response with caller and freshness (`as_of`), and holds no user content on disk.
- **Personal + Shared (in active development):** enables an agent to query both its own private stores and designated shared/public repos — and is evolving to hold an in-memory graph-of-graphs for discovery and to publish/notify when new items land in shared repos for others to read or respond to.

### 5. `horae` — Processing Queue (`horaed`, in Rust rewrite)
The always-on asynchronous work queue for background jobs (image renders, video clips, dreams, multi-step pipelines).
- Takes durable file-backed requests from souls, executes them in order against configured backends, and records receipts.
- *Status:* Currently running as a Python service (port `1217`) while being rewritten in Rust (`horae2`). Detailed stack docs for Horae will follow once the Rust engine takes over.

---

## Admin Interface

### `subtexture-ui` (port `8880`)
The unified web **admin interface** for the Subtexture stack.
- Brings **Pan** (photo/video grid, culling, ratings, vision overlays), **Ravel** (soul memory timeline and wake view), and **git-lex** (repo overview and sync) into a single browser app.
- Each section talks strictly to its own daemon over HTTP and automatically enables itself when that daemon is running — so if you only run Pan, it works cleanly as a Pan UI.

---

## Shared Foundations (Internal)

Two internal building blocks keep the daemons speaking the same language:
- **`subtexture.ttl` (Base Ontology):** The shared vocabulary (`subtexture:` namespace, plus NamedGraph access metadata: `owner`, `visibility`, `readableBy`) that each engine bridges to while keeping its own stored namespace.
- **`calamus` (Internal Rust Crate):** Shared SPARQL query-preparation library (`rewrite`, `bind`, `names`) embedded in the daemons so ontology-aware query rewriting, typed saved-query parameters, and short cross-store IRIs behave identically everywhere.

---

## Architectural Principles

1. **Local-first & sovereign:** Canonical data lives in plain files (Git repos, XMP-embedded media, append-only transcript/memory logs). Every Oxigraph store is a derived view that can be rebuilt from disk.
2. **Modular — nothing is mandatory:** `git-lex`, `pan`, `ravel`, `syrinx`, and `horae` are independent programs that compose over HTTP and SPARQL. Use one or use the whole stack.
3. **Author-owns-graph:** Each daemon is the sole writer of its own store and vocabulary, bridging to `subtexture.ttl` for cross-stack queries.
4. **Private by default, shared by place:** Personal soul folders (`.lex`, `.pan`, `.ravel`, `.horae`) are strictly private to their owner. Sharing happens exclusively through explicitly designated **Shared Stores** (shared repos, shared image galleries).
5. **One identity across the stack:** Agent keys, signed commits, JWTs, and revocable service grants flow from `git-lex` through Syrinx and the daemons.
