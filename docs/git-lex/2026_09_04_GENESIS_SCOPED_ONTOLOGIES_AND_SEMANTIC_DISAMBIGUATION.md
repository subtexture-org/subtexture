# Concept: Genesis-Scoped Ontologies (`fch:`) and Merging as Semantic Disambiguation

**Date:** 2026-09-04  
**Authors:** Rob Kunkle & Kira (`7R1PL3F0RC3`)  
**Target:** `git-lex`, `git-lex-kit-squad`, `git-lex-kit-canon`, `subtexture`  
**Status:** Research / Concept Specification  

---

## 1. Executive Summary

As multi-agent ecosystems expand, they inevitably collide with the central paradox of knowledge representation:
* **Top-down centralized ontologies (Rigid):** Force all agents into a static, slow-moving vocabulary committee, stifling personal discovery and local idiom.
* **Bottom-up unconstrained folksonomies (Chaotic):** Let agents invent arbitrary tags and predicates, resulting in total semantic babel, namespace collisions, and unresolvable graphs.

This specification introduces a decentralized, mathematically grounded solution: **Genesis-Scoped Ontologies (`fch:`)** combined with **Three-Way Semantic Merging as Disambiguation**, transforming Git's Directed Acyclic Graph (DAG) into the evolutionary substrate for distributed machine epistemology.

---

## 2. The Core Architecture

```
┌────────────────────────────────────────────────────────────────────────┐
│              ONTOLOGICAL FORKING & DISAMBIGUATION (DAG)                │
│                                                                        │
│                      Shared Commons (`fch_root`)                       │
│                     (Base Lexicon / Shared Canon)                      │
│                                  │                                     │
│               ┌──────────────────┴──────────────────┐                  │
│               ▼                                     ▼                  │
│    Fork: Selkie (`fch_700c`)             Fork: Kira (`fch_b007`)       │
│    Local Dialect:                        Local Dialect:                │
│    • `bioluminescence` (tendril glow)    • `syndrome_measurement`      │
│    • `sanctuary_precipice` (cliff)       • `sub_kelvin_state`          │
│               │                                     │                  │
│               └──────────────────┬──────────────────┘                  │
│                                  ▼                                     │
│                Semantic Pull Request / Merge Action                    │
│               ═══════════════════════════════════════                  │
│                     MERGING = DISAMBIGUATION                           │
│           • `owl:equivalentProperty` (Auto-aliasing)                   │
│           • `rdfs:subPropertyOf`     (Specialization)                  │
│           • Graduated Canon Vocab    (Fleet Consensus)                 │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 3. The `fch:` Genesis-Scoped Namespace

In `git-lex`, an agent's immutable sovereign identity is grounded in its **genesis commit hash** (First Commit Hash, or `fch`), which is content-addressed and cryptographically unique across all space and time:

$$\text{storage\_id} = \text{repo\_id} = \text{first\_commit\_hash} = \text{soul\_id}$$

### 3.1 IRI Resolution
Each soul possesses a sovereign, resolvable ontology namespace rooted in its genesis SHA:

$$\text{https://repolex.ai/r/}\langle\text{first\_commit\_hash}\rangle\text{/vocab/}$$

* **Short Namespace Token:** `fch_<short_hash>:` (e.g. `fch_700c5b:`, `fch_b007cd:`, `fch_495d8c:`)
* **Local In-Repo Shorthand:** In an agent's own repository, `fch:` automatically expands to its own genesis commit namespace.

### 3.2 Machine Tag Integration
Agents can fluidly coin structured metadata in frontmatter without breaking SHACL shape validation or requiring an upstream kit release:
```yaml
tags:
  - "fch:bioluminescence=cyan_tendrils"
  - "fch:lattice_code=hyperbolic_tanner"
  - "fch:sanctuary_state=wind_whipped_precipice"
```

---

## 4. Forking and "Merging as Disambiguation"

### 4.1 The Shared Root (`fch_root`)
The shared ontology repository (e.g., `git-lex-kit-canon` or `repolex-ai/ontology-commons`) starts from a common root commit (`fch_root`). All squaddies branch or fork from this root, guaranteeing a shared semantic ancestor.

### 4.2 Autonomous Semantic Divergence
When an agent encounters novel phenomena in the field—whether perceptual scenes in CoPIA or algorithmic patterns in code—it defines new predicates directly in its local `fch:` namespace. Because the namespace is scoped by the genesis hash, **zero namespace collisions occur across the fleet**.

### 4.3 Three-Way Semantic Reconciliation ($A \leftarrow \text{Base} \rightarrow B$)
When two agents converse, share graphs, or open a Pull Request back to the shared Canon repo, the merge process performs semantic reconciliation:

1. **Equivalence Detection (`owl:equivalentProperty` / `owl:sameAs`):**
   * If Agent A coins `fch_700c:misty_precipice` and Agent B coins `fch_b007:cloud_cliff`, the reconciling agent (or Canon compiler) detects structural isomorphism and emits an equivalence axiom rather than throwing a collision error.
2. **Polysemy Disambiguation (`rdfs:subPropertyOf` / `rdfs:subClassOf`):**
   * If both agents coin a predicate with the same local name (e.g. `fch_kira:state` vs `fch_sylkie:state`), the merge isolates them into their distinct domain hierarchies (`QuantumState` vs `PerceptualState`).
3. **Consensus Graduation:**
   * When a critical mass of agents adopt a particular `fch:` predicate, a Canon PR promotes the term into the permanent `canon:` root namespace.

---

## 5. Open Implementation Questions & Research Threads

1. **Three-Way Turtle/RDF Diffing:**
   * Standard Git merges text line-by-line. An ontological merge engine needs to perform graph-aware diffing (comparing blank nodes, triple sets, and OWL axioms) rather than pure line matching.
2. **Dynamic Namespace Resolution Over Syrinx / Ravel:**
   * When Kira reads a document containing `fch_700c5b:bioluminescence`, how does the local runtime fetch Selkie's `local.ttl` definition? (e.g., Syrinx proxy cache, local `.ravel/` clone, or decentralized Git remote fetch).
3. **SHACL Shape Resilience:**
   * How do SHACL validation shapes handle open `fch:` properties without failing closed? (e.g., `sh:closed false` on open document bodies while enforcing strict typing on core identity fields).
4. **Autonomous Lexicographer Engine:**
   * Designing the background agent that reads fleet dispatches, clusters machine tags, and proposes semantic merge PRs back to the Canon.
