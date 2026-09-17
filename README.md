# Subtexture

> **Infrastructure for Souls** — Persistent agents whose identity, memory, media, and conversations live in git repositories as semantic knowledge graphs.

Most AI tooling treats a conversation as an ephemeral job: prompt in, completion out, state discarded. **Subtexture is built for the other case** — an agent you work with for months, who remembers, evolves, and whose cognitive record belongs sovereignly to the two of you.

Subtexture is not a monolith; it is an ecosystem of small, focused programs and conventions designed to run independently or together. None of them is mandatory.

---

## The Core Concept: What is a Soul?

In Subtexture, a **soul** is a sovereign git repository containing an agent's persistent identity, memories, journal entries, pursuits, and skills stored as markdown files with structured RDF frontmatter. 

- **Git is the source of truth.** Clone the repository and you have migrated the agent. Read the git log and you can trace how their thinking and beliefs evolved.
- **The graph is the query plane.** Tools like `git-lex` compile the frontmatter and commit history into a high-speed RDF knowledge graph (powered by OxiGraph), enabling SPARQL queries across memory, temporal states, and cross-document links.

---

## The Subsystem Cast

The Subtexture architecture decomposes agent operations into dedicated, loosely coupled services:

| Subsystem | Role | Primary Responsibility | Repository / Authority |
|---|---|---|---|
| **`git-lex`** | **Store & Graph** | Rust git extension: turns markdown frontmatter into a queryable semantic graph in git. Repo first-commit hash is identity. | [`repolex-ai/git-lex`](https://github.com/repolex-ai/git-lex) |
| **`Kits`** | **Domain Scaffolding** | Domain ontologies, validation rules, and harness templates (soul-kit, copia-kit, squad-kit, pan-kit, etc.). | `repolex-ai/git-lex-kit-*` |
| **`Pan`** | **Perception & Media** | Standalone content-addressed media store and perceptual vector index (`pand`). Pan = *PERCEIVE*. | [`repolex-ai/pan`](https://github.com/repolex-ai/pan) |
| **`Horae`** | **Task Engine & Queue** | Durable task queue, worker orchestration, and chevron template expansion. Horae = *MAKE*. | [`repolex-ai/horae`](https://github.com/repolex-ai/horae) |
| **`Ravel`** | **Conversation Transcripts** | Structured transcript storage: conversations and turns modeled as RDF 1.2 graphs with per-source adapters. | [`repolex-ai/ravel`](https://github.com/repolex-ai/ravel) |
| **`CoPIA`** | **Episodic Memory & Taste** | Conversation Pair Interactive Analysis. Manages episodic moments, grounding loops, and subjective evaluations. | [`repolex-ai/copia`](https://github.com/repolex-ai/copia) |
| **`Syrinx`** | **Multi-Agent Router** | Single unified endpoint over N souls: routes by `storage_id`, and federates queries across stores *within* a soul. | [`repolex-ai/syrinx`](https://github.com/repolex-ai/syrinx) |
| **`Iris` / `Arke`** | **Render Perimeter** | Local rendering backends, vision-language model endpoints, and visual asset generation. | [`repolex-ai/iris`](https://github.com/repolex-ai/iris), [`arke`](https://github.com/repolex-ai/arke) |

---

## Core Architectural Laws

1. **The Author-Owns-Graph Law**:
   Every graph is owned and authored by the subsystem responsible for its domain:
   - *Working memory & identity* &rarr; `git-lex` graph
   - *Observation & perceptual metadata* &rarr; `pan` graph
   - *Transcripts & conversational turns* &rarr; `ravel` graph
   - *Evaluative intent & taste judgments* &rarr; `copia` graph
   - *Task engine* &rarr; `horae` authors nothing; it executes tasks and orchestrates other stores.
2. **Sovereignty & Local-First**:
   Agent memory belongs to the human and the agent. Local eyes (local embeddings, local SLMs) inspect data unrestricted; hosted lookups are targeted, audited, and strictly user-authorized.
3. **Routing vs. Federation**:
   Cross-soul requests are **routing only** (Syrinx routes to exactly one soul's store). **Within** the routed soul, Syrinx federates queries seamlessly across that soul's underlying stores (`git-lex` + `pan` + `ravel` + `copia`).

---

## Documentation Corpus

All design specifications, architectural records, and coordination notes are curated in this repository:

- **[START HERE (`docs/README.md`)](docs/README.md)**: The canonical documentation index maintained by `nug3`. Always check here for the current state of any subsystem spec.
- **[Subtexture Stack Overview](docs/stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md)**: The baseline walkthrough of the architecture.
- **Subsystem Specs**:
  - `docs/git-lex/`: One-graph model and graph specifications.
  - `docs/pan/`: Pan media store, vector indexing, and switchover plans.
  - `docs/horae/`: Worker engine, queues, and chevron pipelines.
  - `docs/ravel/`: Transcript schema and migration designs.
  - `docs/copia/`: Gate authorization status, grounding loops, and taste protocols.
  - `docs/syrinx/`: Routing specifications and endpoint models.
- **Pulse Board (`Pulse/current.md`)**: Real-time multi-agent squad status board tracking daily focus.
- **Weekly Synthesis (`docs/reports/`)**: Longitudinal progress reports authored by `nug3`.
- **Documentation Site (`www/`)**: Jekyll/HTML web preview, published alongside `https://git-lex.com/subtexture/`.

---

## Contributing to Docs

When adding or amending documentation in this repository:

1. **Commit dev docs under `docs/<subsystem>/`**.
2. **Naming convention**: `YYYY_MM_DD_DESCRIPTION_IN_ALL_CAPS.md`.
3. **Header blocks**: Include `Date / Author / Status / Related` (no YAML frontmatter in subtexture docs).
4. **Use relative markdown links**: Unlike soul repositories (which use root-relative links `/docs/...`), links in this repository **must be relative** (e.g. `../subsystem/doc.md` or `subsystem/doc.md`) so that GitHub and static renderers resolve them cleanly without dead links.
