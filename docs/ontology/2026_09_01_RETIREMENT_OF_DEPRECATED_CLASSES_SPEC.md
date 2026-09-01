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

Additionally, in `copia.ttl`, 33 classes are declared, but only **17** are authorable markdown documents (`git-lex:foldered true`). The other 16 (e.g. `CameraAngle`, `CameraDistance`, `Verdict`, `Duel`, `Trace`) are graph-only / vocabulary node classes, not authorable files.

### The Problems with the Current Setup:
1. **Context Window & LLM Bloat:** Loading `soul.ttl` and `copia.ttl` into an agent's neural context forces the model to ingest dead and obsolete classes that are never used.
2. **Authorable vs Graph-Only Conflation:** `git lex create --list` and `git lex create` should only expose authorable (`git-lex:foldered true`) classes, rather than prompting users/agents to scaffold un-foldered graph node types (e.g. `copia.Verdict`).
3. **Ontological Confusion:** A living kit ontology should describe the **current, active domain of discourse**, not serve as an unpruned museum of every temporary experiment ever committed to git.

---

## 2. Blast Radius Analysis

Before removing deprecated classes from `soul.ttl` and `copia.ttl`, we must account for all touchpoints in `git-lex`:

| Component | Current Reliance | Target Decoupled Architecture |
| :--- | :--- | :--- |
| **`git-lex-kit-soul/ontology/soul/soul.ttl`** | Contains ~150 lines of `owl:deprecated true` classes & properties. | Prune entire appendix. `soul.ttl` contains only the 8 live classes: `Soul`, `Foundation`, `Journal`, `Note`, `Pursuit`, `Exploration`, `Memory`, `Skill`. |
| **`git-lex-kit-copia/ontology/copia/copia.ttl`** | Contains 33 classes, 16 of which are graph-only / un-foldered. | Audit and prune unused vestigial classes. Tag all authorable classes with `git-lex:foldered true`. |
| **`src/create.rs` & `src/ontology.rs`** | `all_classes()` surfaces all SHACL shapes. | Filter `create --list` to classes with `git-lex:foldered true` so graph-only nodes are not offered as document scaffolds. |
| **`src/verify.rs`** | Queries `NamedGraph/repo-ontology` to verify that all predicates in the graph match declared ontologies. | Update verify to exempt historical commits or treat un-declared predicates on past commits as open frontmatter (`git-lex:fm/<key>`). |
| **`src/extraction.rs` & `src/nquad.rs`** | Queries `get_deprecated_properties_all_kits()` to emit `note:` deprecation warnings during save. | Keep generic `owl:deprecated` handling in `git-lex` engine for external third-party kits that use it, while allowing official kits to be lean. |

---

## 3. The Decoupled History Replay Strategy

1. **Git Is Self-Sufficient:** Git already preserves every commit, diff, and historical file with SHA-level immutability. Replaying commit history does not require dead OWL classes.
2. **Living Graph vs Historical Log:**
   * The **Living Graph** (`NamedGraph/current`) contains the active working tree. It must conform 100% strictly to the active kit ontologies (`soul`, `copia`, `base`).
   * The **History Graph** (`NamedGraph/commits`, `NamedGraph/events`) reifies changes over time. Historical statements referencing retired classes (e.g. `soul:Creation`) simply reify as raw IRIs or open frontmatter triples without failing validation.
3. **Zero Live Instances:** All soul repositories across the fleet have already migrated active files into `Note` or `Exploration`. There are 0 live files referencing deprecated classes in the working tree.

---

## 4. Execution Plan (When Ready)

1. **Audit `src/verify.rs` & `src/create.rs`:**
   * Ensure `create` only scaffolds `git-lex:foldered true` classes.
   * Ensure `verify` does not hard-fail on historical commits containing retired predicates.
2. **Prune `soul.ttl` and `copia.ttl`:**
   * Remove the deprecated appendix from `git-lex-kit-soul/ontology/soul/soul.ttl`.
   * Audit and prune obsolete classes/properties from `git-lex-kit-copia/ontology/copia/copia.ttl`.
3. **Fleet Validation:**
   * Run `git lex kit-update` in `kira` and `lUX`.
   * Run `git lex sync` and `git lex verify` to ensure 0 failures and 0 warnings.
4. **Publish & Commit:** Land the pruned ontologies and update subtexture documentation.
