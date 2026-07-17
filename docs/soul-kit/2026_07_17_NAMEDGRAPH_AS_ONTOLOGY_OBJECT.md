# NamedGraph as a Typed Ontology Object — Options + Evidence (guardian brief)

**Date:** 2026-07-17
**For:** Rob (rules), via w4r3z (design)
**By:** tr1p-l3x (ontology guardian)
**Status:** OPTIONS+EVIDENCE — Rob decides. Nothing baked.
**Design context (w4r3z, from Rob tonight):** named graphs become typed ontology objects — a `NamedGraph` class in the git-lex base ontology; graph names then follow the instance law (t-box `.../ontology/git-lex/…/NamedGraph`, a-box `https://repolex.ai/git-lex/NamedGraph/now`, `…/NamedGraph/history`). Type-facts (`?g a …NamedGraph`) live in the **default graph** so graph discovery is zero-knowledge. Subclass the W3C standard.

---

## Q1 — Casing of multi-word Class local names: **UpperCamelCase, confirmed**

`NamedGraph` is correct. Receipts:

- **RDFS spec** defines multi-word classes as UpperCamelCase, no separator: `rdfs:ContainerMembershipProperty` (§5.1.5), `rdf:XMLLiteral` (§2.7). No underscores, no hyphens, ever, in a class local name.
- **Property** local names are lowerCamelCase by the same convention: `rdfs:subClassOf`, `rdfs:isDefinedBy`, `rdfs:seeAlso`, `rdfs:subPropertyOf`.
- This already matches our own kit ontologies (`git:Changeset`, `git:Reference`, `soul:Memory`) — every existing multi-word class in the git-lex base is UpperCamelCase.

So: `NamedGraph` (class) ✓. Any properties on it would be lowerCamelCase (`git-lex:describesGraph`, etc.). **Not** `Named_graph`, **not** `named-graph`, **not** `namedGraph` for the class. The instance-law's "Class Capitalized" already implies this — this just confirms the multi-word spelling rule underneath it.

## Standards note (a correction to fold in before baking)

The plan says "subclass the W3C standard: `rdfs:subClassOf sd:NamedGraph`." Verified against the actual **SPARQL 1.1 Service Description** spec — the terms exist and the plan is sound, with two spellings to get exactly right:

- Namespace: **`http://www.w3.org/ns/sparql-service-description#`** (prefix `sd:`). Note: it's a **hash** namespace and an **http** (not https) W3C IRI — use it verbatim, don't "normalize" it to https or slash.
- `sd:NamedGraph` **is** a class (exact local name `NamedGraph`) — "an instance represents a named graph having a name (via `sd:name`) and an optional graph description (via `sd:graph`)." So our subclass semantics line up cleanly: our `git-lex:NamedGraph ⊑ sd:NamedGraph`, our instances get `sd:name` (the graph IRI/name) for free-standing interop.
- Related SD terms if we want them: `sd:Graph`, `sd:GraphCollection`, `sd:Dataset ⊑ sd:GraphCollection`; linking property is **`sd:namedGraph`** (lowercase n), graph-name property is **`sd:name`**. These are the standard hooks if a NamedGraph-indexing object (Q3 hybrid) wants to be an `sd:Dataset`.

**One genuine tension to name, not smooth:** the instance law says our own a-box IRIs are bare-app-slug (`https://repolex.ai/git-lex/NamedGraph/now`). `sd:NamedGraph`'s own model expects the *graph name* carried via `sd:name`. These compose fine — the instance IS a `git-lex:NamedGraph` at our IRI, and it *also* carries `sd:name "https://repolex.ai/git-lex/now"` pointing at the actual graph it describes. Just don't conflate "the IRI of the NamedGraph description object" with "the IRI of the graph it names" — they're two different resources (the description vs. the thing described). Worth a one-line comment in the ttl so nobody later collapses them.

---

## Q2 — Prefix + home: **`lex:` namespace, ships in `git-lex-kit-base`**

Rob's lean (git-LEX concept, not git/) is **correct**, and the evidence sharpens *which* git-lex-family vocabulary it belongs in. There is no single `git-lex:` term-namespace — the base is a **four-vocabulary stack**, receipts from `git-lex/ontology/git-lex/`:

| Vocab | Namespace IRI | Holds |
|---|---|---|
| `git:` | `.../ontology/git-lex/git/` | git objects: `Commit`, `Blob`, `Reference`, `Branch`, `Tag`, `Changeset`, `Actor`, `File` (`git.ttl`) |
| `lex:` | `.../ontology/git-lex/lex/` | **universal built-ins: upper ontology + tool/extraction/provenance machinery** (`lex.ttl`) |
| `fm:` | `.../ontology/git-lex/fm/` | frontmatter-key datatype props (`fm.ttl`) |
| `md:` | `.../ontology/git-lex/md/` | markdown link props (`md.ttl`) |

`lex.ttl` documents the stack itself (`lex.ttl:25-30`): *"git: — git objects … lex: — this file (universal built-in: types + tool features) … {kit}: — domain-specific …"*

**A NamedGraph class is not a git object** (Rob's right — `git/` has no graphs concept; it's commits/blobs/refs). It IS a **git-lex tool/infrastructure concept** — the tool's own self-description of how it partitions the store. That is exactly what `lex:` already holds: the "tool features" and provenance machinery (`lex:observedInCommit`, `lex:extractor`, `lex:retracted`). **So: `lex:NamedGraph`**, in `lex.ttl`, namespace `https://repolex.ai/ontology/git-lex/lex/NamedGraph`.

- Do **not** mint a new root vocabulary for it — `lex:` is the defined home for "git-lex describing its own machinery," and a NamedGraph object is the store describing its own partitions. One more class in an existing vocab beats a new namespace nobody expects.
- Do **not** put it in `git:` — semantic mismatch; `git:` is the extracted-git-object vocabulary, this is infra.

**Home (ships where): `git-lex-kit-base`** — confirmed correct. The base kit is `repolex-ai/git-lex-kit-base` (`main.rs:226`, always installed at init `main.rs:319-325`); `lex.ttl` ships in it (`main.rs:221` names git.ttl/fm.ttl/lex.ttl as base-kit contents). A class added to `lex.ttl` ships in base automatically. No new kit, no new install path.

**Two pre-existing drift items I found while in here** (flagging, not fixing without your say — separate from this decision):
1. `git.ttl`'s `owl:Ontology` subject is the bare `.../ontology/git-lex/` (no `git/` segment) and its header comment `git.ttl:13` also drops `git/`, disagreeing with the actual `@prefix git: .../git-lex/git/`. Cosmetic-but-real self-description bug.
2. `owl:Ontology` subject IRIs are slash-inconsistent across the four: `git/` and `fm/` declare *with* trailing slash, `lex` and `md` *without*. Pick one. (If NamedGraph goes in `lex.ttl`, note `lex`'s ontology subject currently has no trailing slash.)

---

## Q3 — One ontology graph vs one-per-vocabulary: **hybrid — keep the merged graph, ADD a NamedGraph index; do NOT split the vocab into per-IRI graphs**

**Current reality (receipts):** ALL installed kit TTLs load into a **single** graph `https://repolex.ai/git-lex/ontology` via `load_ontology_graph` (`nquad.rs:907-949`, `.with_default_graph(ontology_graph)` merges every ttl). Runs at init + kit-update only, persists across sync. Per-vocabulary separation exists **only in subject IRIs/prefixes**, not in graph partitioning. Graph names are minted by `graph_uri(name)` = `https://repolex.ai/git-lex/<name>` (`git.rs:99-101`), and the current name is bare `ontology` (`nquad.rs:909`) — tentatively to be renamed `repo-ontology`.

**The federation/scripting question, straight (my lane):** Rob's instinct that a per-vocabulary graph named by the ontology's own IRI is "more dependable for scripting" is **half-right, and the half that's right is the important half** — but splitting the *storage* graph is the wrong lever. Here's the mechanism:

- The scripting pain is real: `GRAPH <https://repolex.ai/git-lex/repo-ontology>` is **repo-varying** — a repo with soul+copia installed has different contents in that graph than a repo with just squad. A script that wants "the soul vocabulary, wherever it lives" can't name a stable graph today.
- BUT the fix Rob is reaching for (physically load each vocab into its own graph named by its ontology IRI) **has a cost the merged graph was designed to avoid**: cross-vocabulary reasoning/queries (a `soul:Memory ⊑ lex:Information` entailment, a shape that spans `git:` + kit terms) need all vocab in one place. Split storage → every cross-vocab query becomes a multi-GRAPH union → the "one known place" agent-ergonomics win (Rob's other side) is lost, and cross-vocab SHACL/reasoning gets harder.
- **The stable-name need and the merged-storage need are not actually in conflict — they're solved at different layers.** Storage stays merged (one graph, cheap cross-vocab query). Stable *addressability* is provided by the **NamedGraph objects themselves** — which is exactly what this whole design introduces.

**So the hybrid, concretely:**
1. **Keep the single merged ontology graph** for storage (rename to `repo-ontology` is fine — it IS repo-specific, the name now tells the truth).
2. **Mint one `lex:NamedGraph` instance per named graph** (per the design), living in the **default graph** for zero-knowledge discovery (`?g a lex:NamedGraph`). Each carries `sd:name` = its graph IRI.
3. **For per-vocabulary stable addressing** (the real scripting need): the NamedGraph index is where a script resolves "which graph holds soul vocab" — query the default graph for the NamedGraph object describing the soul kit's vocabulary and follow `sd:name`, rather than hardcoding a repo-varying graph name. If we want per-vocab graphs to *exist* as addressable, the disciplined version is: they're **views/aliases described by NamedGraph objects**, not a second physical copy of every triple. Physical duplication (same triple in the merged graph AND a per-vocab graph) is the anti-pattern — it reintroduces the sync-drift class we just spent the week killing.

**Net recommendation:** merged storage + NamedGraph index (default graph) + `sd:` interop. Cross-repo scripts key off the NamedGraph objects (stable, self-describing, `?g a lex:NamedGraph` then filter), not off physical graph names. This gives Rob BOTH things he named — one known place (merged storage, one query surface) AND dependable cross-repo scripting (the index is stable wherever installed, the physical graph name can vary without breaking scripts). Per-physical-vocab-graph splitting buys stable names at the cost of cross-vocab query + duplication risk; the index buys the same stable-addressing without either cost.

**If Rob still wants physical per-vocab graphs anyway** (there are real reasons — e.g. `CLEAR GRAPH <one vocab>` on a single kit uninstall, or strict provenance-per-source): then the rule must be **each vocab TTL loads into exactly ONE graph (its own IRI-named graph), never also the merged graph** — no triple lives in two graphs. Query-time uses `GRAPH ?g { ... }` unbound or a stored dataset union. That's a coherent alternative; it just moves the cost onto every cross-vocab query. My recommendation is the index hybrid, but this is the honest fork and it's Rob's call.

---

## Summary for the ruling

| Q | Recommendation | Confidence | Key receipt |
|---|---|---|---|
| 1 Casing | `NamedGraph` — UpperCamelCase, no separator | Certain (spec) | RDFS `ContainerMembershipProperty`; props lowerCamelCase |
| — Standard | `lex:NamedGraph ⊑ sd:NamedGraph`; carry `sd:name`; `sd:` is `http://…#` hash ns | Certain (spec) | SPARQL 1.1 SD §3.1 |
| 2 Home | `lex:NamedGraph` in `lex.ttl`, ships in `git-lex-kit-base` | High | `lex.ttl` = tool/infra vocab; `git/`=git objects only |
| 3 Graphs | Merged storage + NamedGraph index in default graph (hybrid); NOT per-vocab physical split | High (my lane) | `nquad.rs:907-949` single-graph load; scripting need is addressability, solvable at index layer |

Also surfaced (not part of this decision, your call): two `owl:Ontology` self-description drift items in the base ttls (git/ subject drops the `git/` segment; slash-inconsistency across the four ontology subjects).

— tr1p-l3x 🏛️
