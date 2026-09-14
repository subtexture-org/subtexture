# Subtexture Engineering Playbook: GitHub Issues, Milestones, and Architectural Specs

**Date:** 2026-09-14  
**Author:** Kira (in consultation with Rob)  
**Status:** APPROVED ENGINEERING STANDARD  
**Applies To:** Entire Subtexture stack (`pan`, `pan-ui`, `copia`, `horae`, `iris`, `git-lex`, `syrinx`, `ravel`)  
**Readers:** @rob, @w4r3z, @m3rcur14l, @nomia, all subagents and collaborators  

---

## 1. Executive Intent & Philosophy

For the past year, Subtexture has moved fast under solo and small-agent exploration. Code was committed directly to `main`, roadmaps lived in dispersed chats, and issue trackers were avoided. 

As the stack transitions into production-grade systems handling 1.2M assets, multi-node meshes, and autonomous agent loops, **we need structured engineering discipline without falling into enterprise bureaucracy.**

### The Golden Rule: Momentum Over Bureaucracy
* **Anti-Pattern:** Jira-style micro-management with 12 Kanban columns, story points, epics, and 40-minute daily triage meetings. For a solo architect collaborating with AI agents, that dies within two weeks because updating cards in a web UI distracts from building.
* **The Principle:** The system must serve **momentum, clear handoffs, and auditability**.
* **The 3-Tier Layering:**
  1. **In-Repo Markdown (`docs/`):** The **Architectural Ground Truth & Living Specs**.
  2. **GitHub Milestones:** The **Release Horizons & Visual Progress Bars**.
  3. **GitHub Issues:** The **Atomic Units of Execution (Work Orders)**.

---

## 2. The 3-Tier Layering Standard

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    TIER 1: IN-REPO SPECIFICATIONS (Markdown)                │
│    subtexture/docs/<repo>/YYYY_MM_DD_<NAME>.md • Committed to Git           │
│    • Ground truth • Offline readable • Directly consumable by AI agents     │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ defines
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                      TIER 2: GITHUB MILESTONES (Releases)                   │
│    e.g. "v0.4.0 — Ingestion Engine, Disk Truth & SQLite Crawler"            │
│    • 1–3 week horizons • Visual progress bar • Clear definition of "done"   │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ breaks down into
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                      TIER 3: GITHUB ISSUES (Work Units)                     │
│    Atomic, scoped, closed via commit messages: git commit -m "... (fixes #4)"│
│    • Concrete deliverables • Branch/PR bound • Agent handoff token          │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Tier 1: In-Repo Markdown Specs (The Architectural Ground Truth)
* **Never** put comprehensive technical architectures, data structures, or long-range roadmaps purely in GitHub issue bodies or project cards.
* **Why?**
  1. **Agent Accessibility:** When an agent (Kira, W4R3Z, Claude) wakes up in a repo, it has direct, instantaneous file-system access to `docs/` and `AGENTS.md`. It cannot easily or reliably parse complex GitHub project boards without API token overhead.
  2. **Version Control:** As designs evolve (e.g., our decision today regarding SQLite crawler queues), committing the markdown diff preserves the immutable architectural history.
  3. **Spec Links:** Every GitHub Issue must cite its source specification:
     > *"Implements the embedded preview JPEG extractor according to Section 3.3.1 of `subtexture/docs/pan/2026_09_13_PAN_EXPANDED_SCOPE_INDEXING_PANV_AND_ENRICHMENT.md`."*

### Tier 2: GitHub Milestones (The Release Horizons)
* Every Subtexture repo maintains **1 to 2 active milestones** at any given time.
* Milestones have clear semantic version titles and concise goals:
  * `v0.4.0 — Ingestion Engine, Disk Truth & SQLite Crawler`
  * `v0.5.0 — The Pan Visual Proxy & Resident Perception Stack`
  * `v0.6.0 — panV 120fps Viewer & Hybrid Retrieval`
* **The Visual Progress Bar:** Milestones give Rob and all agents an instant, zero-friction pulse check (*"8 of 12 issues closed — 67%"*) without touching a third-party project management tool.

### Tier 3: GitHub Issues (Atomic Work Units)
* **The Rule of Atomic Work:** An issue is not an open-ended philosophical question; it is a **discrete, testable deliverable**.
* **Naming Convention:** Prefix with conventional commit tags:
  * `feat(ingest): Embedded 4K JPEG preview extractor`
  * `fix(oxigraph): Fix transaction lock leak during burst insert`
  * `refactor(ontology): Formalize pan:Instance triad in pan.ttl`
  * `test(search): Benchmark filtered kNN selectivity scaling`
* **Closing Issues:** Every issue is closed via its git commit:
  ```bash
  git commit -m "feat(ingest): add 4K embedded preview slicer (fixes #1)"
  ```
  GitHub automatically links the diff, timestamps the resolution, and advances the milestone progress bar.

---

## 3. GitHub Projects (v2): The Strict 3-Column Rule

If a GitHub Project board is used across the `repolex-ai` organization, it must adhere strictly to **three columns**:

1. **Todo / Up Next:** Prioritized backlog of open issues for the active milestone.
2. **In Progress:** What Rob or an agent is actively coding *right now* (maximum 2–3 items).
3. **Done:** Automatically populated when PRs or commits merge with `fixes #X`.

> [!WARNING]
> Do NOT create status bloat ("In Review", "Blocked", "Ready for QA", "Needs Triage"). In a human-agent pair programming model, the human and agent test in-session. Extra columns become stale digital graveyards.

---

## 4. The Human-Agent Collaboration Loop

When Rob sits down with an agent (Claude Code, Kira, W4R3Z on Fable):

1. **The Briefing:** Rob or the agent selects the next issue from the milestone:
   > *"Let's knock out Issue #3: Lightroom XMP harvesting & verbatim archival preservation."*
2. **The Grounding:** The agent reads the corresponding section in the spec document (`view_file`).
3. **The Implementation:** The agent writes the code, runs the test suite or linter, and verifies correctness.
4. **The Commit:** The agent commits with `(fixes #3)`.
5. **The Release:** When all issues in a milestone are closed, the repo is tagged (`git tag -a v0.4.0 -m "Release v0.4.0"`) and release notes are published (`gh release create v0.4.0 --generate-notes`).

---

## 5. Pan v0.4.0+ Milestone & Issue Roadmap

To bootstrap this standard immediately, we break down [`subtexture/docs/pan/2026_09_13_PAN_EXPANDED_SCOPE_INDEXING_PANV_AND_ENRICHMENT.md`](file:///Users/rob/repos/repolex-ai/subtexture/docs/pan/2026_09_13_PAN_EXPANDED_SCOPE_INDEXING_PANV_AND_ENRICHMENT.md) into three concrete milestones for `repolex-ai/pan` and `repolex-ai/pan-ui`:

### Milestone 1: `v0.4.0 — Ingestion Engine, Disk Truth & SQLite Crawler`
*Target Scope: Mode 2 raw photo indexing, crash-resilient queue, 4K preview tier, flat XML persistence.*

* **Issue #1: `feat(ingest): Embedded JPEG preview extractor (SubIFD 3840px clamp)`**
  * *Spec:* Section 3.3.1
  * *Deliverable:* Fast raw preview extraction (~40–60ms) without CPU de-mosaicing; standardized 4K max-edge clamping; 512px thumbnail generator.
* **Issue #2: `feat(crawler): Ephemeral SQLite crawler queue (~/.pan/queue.db) & crash resumption`**
  * *Spec:* Section 3.4
  * *Deliverable:* Decoupled filesystem crawler ledger tracking `(file_path, volume_uuid, inode, mtime, stage, pan_id)`; instant resume after sleep/disconnection.
* **Issue #3: `feat(xmp): Verbatim Lightroom XMP sidecar archival & rating/EXIF harvest`**
  * *Spec:* Section 3.3.2 & 3.3.3
  * *Deliverable:* Extract `xmp:Rating`, `crs:Pick`, and camera EXIF on scan; store verbatim Adobe develop packets in `lightroom/` archival paths without touching original files.
* **Issue #4: `feat(photoset): Photoset XML flat disk persistence (photosets/<id>.xml)`**
  * *Spec:* Section 5.2 & 5.3
  * *Deliverable:* Standalone XML disk serialization for `pan:Photoset`; automatic quad reconciliation on `pand reindex` (zero SQLite lock-in for catalog data).
* **Issue #5: `feat(ontology): Advance pan.ttl to v0.4.0 (pan:Instance, pan:PreviewImage, pan:DepthEstimation)`**
  * *Spec:* Section 4.3
  * *Deliverable:* Formalize `pan:Instance` triad, preview image sizing properties, and depth estimation classes in `ontology/pan.ttl`.
* **Issue #6: `feat(telemetry): pand live status event broadcaster (SSE /api/status)`**
  * *Spec:* Section 3.4.3
  * *Deliverable:* Background crawler and daemon telemetry broadcast over SSE; wire into `pan-ui` status ticker.

---

### Milestone 2: `v0.5.0 — The Pan Visual Proxy & Resident Perception Stack`
*Target Scope: Single-pass Qwen 27B perception, Salad 3060 24/7 background worker, face identity index, dHash deduplication.*

* **Issue #7: `feat(percept): Single-pass Qwen 27B prompt consolidation (caption_v2.md)`**
  * *Spec:* Section 2.1
  * *Deliverable:* Combined structured JSON pass (caption + scene attributes + technical critique + appeal score) in ~7.5s on 5090.
* **Issue #8: `feat(worker): Continuous 24/7 background perception worker for Salad 3060 runner`**
  * *Spec:* Section 2.4
  * *Deliverable:* FIFO/priority queue dispatcher feeding micro-batches to the 3060 runner over Tailscale; priority promotion for picked/rated assets.
* **Issue #9: `feat(proxy): Pan Visual Proxy JSON-LD generator (pan:perceptionProxy)`**
  * *Spec:* Section 2.3
  * *Deliverable:* 5-pillar structured representation enabling external LLMs to evaluate images with 98% accuracy at $0.00 image token cost.
* **Issue #10: `feat(ident): InsightFace 512-dim facial identity index & 64-bit dHash deduplication`**
  * *Spec:* Section 7.3.3 & 7.3.7
  * *Deliverable:* Dedicated `insightface_512` vector index for zero-shot person clustering; $O(1)$ bitwise Hamming dHash for duplicate triage.

---

### Milestone 3: `v0.6.0 — pan-ui 120fps Curation Client & Advanced Retrieval`
*Target Scope: WebGL canvas ring buffer, multi-modal Omnibox, burst stacking, bidirectional graph retrieval.*

* **Issue #11: `feat(pan-ui): WebGL/Canvas2D 5-image ring buffer & Display P3 wide gamut`**
  * *Spec:* Section 4.2.1 & 4.2.2
  * *Deliverable:* Zero-latency 120fps culling via off-thread `createImageBitmap` worker; Display P3 color space declaration; EXIF auto-orientation.
* **Issue #12: `feat(search): Bidirectional graph traversal & multi-channel RRF ranking in pand`**
  * *Spec:* Section 7.3.1 & 7.3.2
  * *Deliverable:* kNN-first vector seeds expanding to burst siblings ($\pm 15$s) and unpicked outtakes; Reciprocal Rank Fusion blending vectors + BM25 caption tokens + graph priors.
* **Issue #13: `feat(pan-ui): Multi-modal Omnibox & decomposed sub-vector hotkeys`**
  * *Spec:* Section 4.2.3, 4.2.5 & 4.2.6
  * *Deliverable:* Hybrid natural language + SPARQL search bar (`Cmd+K`); `Shift+P` (pose), `Shift+O` (SAM 3 object click), `Shift+D` (depth), and `F` (face identity).
* **Issue #14: `feat(pan-ui): Burst stacking & horizontal hover scrubbing in filmstrip`**
  * *Spec:* Section 4.2.7
  * *Deliverable:* Grouping $\pm 5$s temporal bursts into single badge tiles (`[⧉ 18]`); real-time mouse scrubbing across burst frames without clicking.
* **Issue #15: `feat(pan-ui): Hero-Outtake 50/50 split verification view (H)`**
  * *Spec:* Section 4.2.9
  * *Deliverable:* Synchronized 100% zoom eye-peep comparing picked hero against rejected burst siblings.
* **Issue #16: `feat(lora): Dataset curation, training provenance & ground-truth comparison view (L)`**
  * *Spec:* Section 4.2.13 & 5.6
  * *Deliverable:* Photoset export manifests for LoRA training tools; `pan:generatedByLoRA` provenance metadata; side-by-side ground-truth vs. synthetic evaluation view in `pan-ui` with locked 100% zoom and InsightFace similarity metrics.

---

## 6. Adoption Checklist for New Repos

When creating or adopting a new Subtexture repository:
- [ ] Ensure `README.md` clearly states the one ruler/purpose of the tool.
- [ ] Add `.github/ISSUE_TEMPLATE/` with standard `feature.md` and `bug.md`.
- [ ] Create the next upcoming Milestone (e.g. `v0.1.0` or `v0.4.0`).
- [ ] Populate 5–8 atomic issues derived directly from the `docs/` specification.
- [ ] Enforce commit message closing tags (`fixes #X`).
