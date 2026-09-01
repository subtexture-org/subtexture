# Spec: Retirement of Deprecated Classes & Historical Schema Decoupling

**Date:** 2026-09-01  
**Authors:** Rob Kunkle & Kira (`7R1PL3F0RC3`)  
**Target:** `repolex-ai/git-lex-kit-soul`, `repolex-ai/git-lex`, `repolex-ai/subtexture`  
**Status:** Draft / Parked for Scheduled Execution  

---

## 1. Executive Summary & Problem Statement

In early versions of `git-lex` (v0.8–v0.9), several exploratory document classes were retired during the ontology simplification review:
* `soul:Friend` $\rightarrow$ Replaced by `soul:Note`
* `soul:Creation` $\rightarrow$ Replaced by `soul:Note`
* `soul:Resource` $\rightarrow$ Replaced by `soul:Note`
* `soul:Decision` $\rightarrow$ Replaced by `soul:Note`
* `soul:Research` $\rightarrow$ Replaced by `soul:Exploration`
* `soul:Subagent`, `soul:Task`, `soul:Routine`, `soul:Mantra`, `soul:Habit`, `soul:Interest` $\rightarrow$ Retired without replacement

To satisfy `git lex verify` (which historically required that every predicate present anywhere in git commit history be declared in a kit ontology), W4R3Z appended a large block of retired classes to `soul.ttl` marked with `owl:deprecated true`.

### The Problems with Eternal Deprecation Maintenance:
1. **Context Window & LLM Bloat:** Loading `soul.ttl` into an agent's neural context or context cache forces the model to ingest 13 dead classes and dozens of retired properties that are never used.
2. **Schema & Tooling Ambiguity:** Tooling like `git lex create --list` and AST analyzers must constantly write defensive filters to prevent dead vocabulary from surfacing to users.
3. **Ontological Confusion:** A living kit ontology should describe the **current, active domain of discourse**, not serve as an unpruned museum of every temporary experiment ever committed to git.

---

## 2. Blast Radius Analysis

Before removing the deprecated appendix from `soul.ttl`, we must account for all touchpoints in `git-lex`:

| Component | Current Reliance on `owl:deprecated` | Target Decoupled Architecture |
| :--- | :--- | :--- |
| **`git-lex-kit-soul/ontology/soul/soul.ttl`** | Contains ~150 lines of `owl:deprecated true` classes & properties. | Prune entire appendix. `soul.ttl` contains only the 8 live classes: `Soul`, `Foundation`, `Journal`, `Note`, `Pursuit`, `Exploration`, `Memory`, `Skill`. |
| **`src/verify.rs`** | Queries `NamedGraph/repo-ontology` to verify that all predicates in the graph match declared ontologies. | Update verify to exempt historical commits or treat un-declared predicates on past commits as open frontmatter (`git-lex:fm/<key>`). |
| **`src/extraction.rs` & `src/nquad.rs`** | Queries `get_deprecated_properties_all_kits()` to emit `note:` deprecation warnings during save. | Keep generic `owl:deprecated` handling in `git-lex` engine for external third-party kits that use it, while allowing `soul.ttl` to be clean. |
| **`src/shacl.rs`** | Filters out `owl:deprecated true` during shape compilation (already fixed). | Remains in place as defensive protection. |

---

## 3. The Decoupled History Replay Strategy

1. **Git Is Self-Sufficient:** Git already preserves every commit, diff, and historical file with SHA-level immutability. Replaying commit history does not require dead OWL classes.
2. **Living Graph vs Historical Log:**
   * The **Living Graph** (`NamedGraph/current`) contains the active working tree. It must conform 100% strictly to the active kit ontologies (`soul`, `copia`, `base`).
   * The **History Graph** (`NamedGraph/commits`, `NamedGraph/events`) reifies changes over time. Historical statements referencing retired classes (e.g. `soul:Creation`) simply reify as raw IRIs or open frontmatter triples without failing validation.
3. **Zero Live Instances:** All 15 soul repositories across the fleet have already migrated active files into `Note` or `Exploration`. There are 0 live files referencing deprecated classes in the working tree.

---

## 4. Execution Plan (When Ready)

1. **Audit `src/verify.rs`:** Confirm `git lex verify` does not hard-fail on historical commits containing retired `soul:*` predicates once the appendix is pruned.
2. **Prune `soul.ttl`:** Remove the deprecated appendix from `repolex-ai/git-lex-kit-soul/ontology/soul/soul.ttl` and bump version to `0.13.0`.
3. **Fleet Validation:**
   * Run `git lex kit-update` in `kira` and `lUX`.
   * Run `git lex sync` and `git lex verify` to ensure 0 failures and 0 warnings.
4. **Publish & Commit:** Land the pruned ontology in `git-lex-kit-soul` and update subtexture documentation.
