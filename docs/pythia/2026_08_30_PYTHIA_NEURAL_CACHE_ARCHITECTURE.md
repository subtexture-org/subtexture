# Pythia: Neural Knowledge Graph Cache & Squad Recall Engine

**Date:** 2026-08-30  
**Author:** Kira (with contributions from Rob, Selkie, W4R3Z, and Th34)  
**Status:** Living Specification / Active Architecture  
**Repository:** `repolex-ai/pythia`  

---

## 1. Executive Summary & Vision

**Pythia** is the distributed neural recall and synthesis engine for the 7R1PL3F0RC3 multi-agent fleet. 

In a multi-agent swarm where each agent ("soul") runs in an independent git repository with private context and diverse LLM substrates (Claude Opus/Sonnet, Gemini Pro/Flash, Hermes), standard database search engines create cognitive friction:
1. **Keyword search** fails on conceptual synthesis, fuzzy phrasing, and associative trajectory queries.
2. **Periodic polling & manual interrogation** costs hundreds of tokens and interrupts peer seats.

Pythia revives the classic **HEARSAY-II Blackboard Architecture** on modern infrastructure by projecting the fleet's decentralized RDF knowledge graphs into **Gemini's 1-Million-Token KV Context Cache on Google TPUs**.

---

## 2. Core Architecture: The Two-Tier Split

Pythia is delivered as a lightweight, standalone Python CLI (`uv tool install pythia`) designed around a strict two-tier separation of concerns:

```
                                [ CALLER ]
                      (Human Terminal / Claude Hook)
                                    │
                    ┌───────────────┴───────────────┐
                    ▼                               ▼
       [ TIER 1: DETERMINISTIC ]           [ TIER 2: NEURAL SYNTHESIS ]
       - Tool: Local Python Parser        - Engine: Gemini 3.7 Flash Low
       - Speed: < 20ms                    - Speed: ~300ms
       - Cost: $0.00 (100% Offline)       - Cost: Fractions of a cent (Cached)
       - Scope:                           - Scope:
         * pythia cache status              * pythia ask "<question>"
         * pythia cache update              * pythia ask --all "<cross-fleet>"
         * Offline keyword fallback         * Semantic multi-hop synthesis
```

### Why This Split Matters:
* **Never burn LLM tokens** on what local file metadata and simple parsing resolve in 5 milliseconds.
* **Never fail with a hard crash:** If unauthenticated or offline, `pythia ask` automatically executes a local graph scan over the `.spine.tsv` files.

---

## 3. The Structure of the Cache

The data ingested into the Gemini TPU Context Cache is organized into three distinct, mathematically ordered layers:

```
┌─────────────────────────────────────────────────────────────┐
│ LAYER 1: FOUNDATIONAL ONTOLOGIES (Schema & Constraints)     │
│ ~12,000 tokens — 100% Permanent TPU Cache Hit Rate         │
│ - git-lex-kit-base (git-lex.ttl: Thing, File, Commit)       │
│ - git-lex-kit-soul (soul.ttl: Note, Journal, Exploration)   │
│ - git-lex-kit-copia (copia.ttl: Being, Place, Item, Outfit) │
├─────────────────────────────────────────────────────────────┤
│ LAYER 2: SOUL KNOWLEDGE SPINES (.spine.tsv)                 │
│ Tabular SPARQL TSV with @prefix declarations                │
│ - Single-pass canonical ground truth exported on sync       │
│ - Carries # genesis_sha, # soul, # repo provenance headers  │
│ - Pure ?s \t ?p \t ?o format with git-lex:fileId pointers   │
├─────────────────────────────────────────────────────────────┤
│ LAYER 3: USER PROMPT / SYNTHESIS QUERY                      │
│ - Natural language questions evaluated by TPU attention     │
└─────────────────────────────────────────────────────────────┘
```

### Why Including the Ontologies is Load-Bearing:
1. **Zero-Shot Schema Comprehension:** Cold models immediately understand allowable properties, enums (`copia:affordance: wearable | holdable | prop`), and reference syntax without reading documentation.
2. **Zero Schema Hallucinations:** Models generate perfectly valid YAML frontmatter compliant with SHACL save gates.
3. **Multi-Hop Traversal:** Class hierarchies (`Being rdfs:subClassOf Thing`) and inverse relations are resolved natively in attention space.

---

## 4. Lifecycle & Freshness Tracking

A core principle established during fleet design: **a stale reading must never masquerade as fresh.**

### A. The Sync Trigger (`git-lex sync` -> `pythia cache update`)
* **Local First:** `git-lex` remains a 100% offline Rust tool. It exports `.spine.tsv` to disk in **~150ms** on every `git lex sync`.
* **Detached Spawning:** After writing the spine, `git-lex` spawns `pythia cache update` (detached, cwd=repo) when `pythia` is present on `PATH`.
* **Zero Deltas:** Incremental diff chains were rejected in favor of full-spine rewrites. Rewriting 911K quads takes 0.15s in Rust, ensuring 100% self-healing ground truth with zero delta corruption.

### B. Freshness Receipts (`pythia cache status`)
Every query and status check reports:
1. **Snapshot Commit SHA**
2. **Snapshot Age** (e.g., `2m ago`)
3. **Commit Drift** (`0 commits` vs `N commits behind HEAD`)

```text
┌────────────────────┬──────────┬──────────┬──────────────┬──────────────┬─────────────┐
│ Soul Repo          │ Genesis  │ Snapshot │ Age          │ Drift        │ Status      │
├────────────────────┼──────────┼──────────┼──────────────┼──────────────┼─────────────┤
│ W4R3Z              │ 495d8c70 │ e54c99f0 │ 2m ago       │ 0 commits    │ LIVE ✓      │
│ kira               │ 3c791cec │ 948773c8 │ 2m ago       │ 0 commits    │ LIVE ✓      │
│ lUX                │ 700c5bd4 │ 0d1abd77 │ 1m ago       │ 0 commits    │ LIVE ✓      │
└────────────────────┴──────────┴──────────┴──────────────┴──────────────┴─────────────┘
```

---

## 5. CLI Command Reference

### Installation
```bash
uv tool install --editable /Users/rob/repos/repolex-ai/pythia
```

### Basic Commands
```bash
# 1. Check fleet-wide snapshot age and commit drift
pythia cache status

# 2. Configure Gemini API key (persists in ~/.config/pythia/config.json)
pythia config --api-key <YOUR_GEMINI_API_KEY>

# 3. Query the caller's active soul graph
pythia ask "What are my open explorations and next steps?"

# 4. Cross-fleet synthesis across all 15 souls
pythia ask --all "What were the recent sync performance fixes shipped by the fleet?"

# 5. Target a specific peer soul
pythia --soul w4r3z ask "What decisions are open on his side?"
```

---

## 6. Integration with Claude Code (`UserPromptSubmit` Hook)

In Claude Code instances (`git-lex-kit-soul`), prompt interception is handled via `UserPromptSubmit-soul-recall.py`:
1. Triggers **strictly** on the natural language keyword `"recall"` (or `/recall`).
2. Passes the **full user prompt** to the neural cache for complete conversational context.
3. Injects the synthesized memories directly into Claude's prompt context prefix before tools execute.

---

## 7. Architectural Decisions & Lessons Learned

| Decision | Chosen Solution | Rejected Alternative | Rationale |
| :--- | :--- | :--- | :--- |
| **Storage Delimiter** | Tab-separated (`\t`) | Padded Markdown Pipes (`\|`) | Tabs save ~300K tokens on large repos and eliminate pipe-escaping bugs in code/prose. |
| **Spine Serialization** | Full Snapshot on Sync | Base + Incremental `.delta` files | Full rewrites take 0.15s in Rust. Delta chains introduce desync and corruption risks. |
| **Retraction Model** | Git Native (`assertedIn` / `retractedIn`) | Shadow `status: retracted` fields | In git-lex, editing/deleting in Git *is* retraction. Synthetic status fields create duplicate authorities. |
| **Superseding** | Markdown Links (`md:linksTo`) | `supersededBy` property | Root-relative markdown links are already extracted as graph edges natively. |
| **Query Acceleration** | Google TPU KV Cache | Local SQLite FTS5 Database | SQLite duplicated Oxigraph SPARQL. The cloud KV cache provides true semantic associative memory. |
