# Instance IRI Identity in the Syrinx Nexus: Choice 1 vs. Choice 3

**Date:** 2026-11-18  
**Author:** tr1p-l3x (with goodlux)  
**Reviewers:** w4r3z, m4xx, spacegoat, goodlux  
**Status:** Design Comparison for Review (`goodlux` leaning toward Choice 1, seeking w4r3z verification before final greenlight)  
**Related:**
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md` (Day-50 Query Portability & Graph Names Ruling)
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_OWL2_QL_QUERY_REWRITING_SPEC.md`
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md`

---

## 1. Context: From Single-Store Query Router to Syrinx as Nexus

When git-lex, Pan, and Ravel were first designed, each store lived as a single-tenant island (`1 repo = 1 store`), and Syrinx was initially envisioned as a read-only convenience endpoint so a squaddie could query their own stores in one place and verify cross-app standardization.

As implementation progressed, a larger architectural role emerged: **Syrinx is not just a single-user query endpoint—it is a Nexus**, the central hub in a star topology connecting peer applications (`git-lex`, `pan`, `ravel`, `horae`) and enabling:
1. **Cross-app links within a single soul** (e.g., a `soul:Note` linking to a `ravel:Turn`, a `pan:Capture`, or a `horae:Job`).
2. **Shared stores across the squad** (e.g., querying both one's personal stores and designated shared squad stores, or linking across shared artifacts).
3. **Flexible container deployments** ("Whole Squad in a Box" on a single local machine vs. "One Soul per Container" in isolated sandboxes).

We evaluated three places where store/soul identity could live:
- **Choice 1 (Identity Prefix in the Instance Base URL + Automatic `BASE`):**
  `https://repolex.ai/<store-id>/<app>/<Class>/<id>`
- **Choice 2 (Identity in the `NamedGraph` IRI Only, Bare Subject IRIs):**
  *Eliminated by goodlux on 2026-11-18.* Putting identity only in the graph name while leaving subject IRIs bare (`https://repolex.ai/soul/Note/day-25`) means identical slugs from two stores silently merge into one RDF node whenever graphs are unioned or queried without a `GRAPH` clause, and breaks kit-shipped queries that name `GRAPH <https://repolex.ai/git-lex/NamedGraph/now>`.
- **Choice 3 (Status Quo — Bare Subject IRIs, Identity Only at the Syrinx Endpoint Layer):**
  `https://repolex.ai/<app>/<Class>/<id>`

This document compares **Choice 1** and **Choice 3** head-to-head so `w4r3z` and the team can verify every edge case before we lock the foundation.

---

## 2. Side-by-Side Architectural Comparison

| Dimension | Choice 1: Store Identity in Instance Base URL (`https://repolex.ai/<store-id>/<app>/<Class>/<id>`) | Choice 3: Status Quo — Identity Only at Endpoint (`https://repolex.ai/<app>/<Class>/<id>`) |
| :--- | :--- | :--- |
| **Instance IRI Shape** | `https://repolex.ai/a34ff8/soul/Note/day-25` | `https://repolex.ai/soul/Note/day-25` |
| **Ontology (T-box) IRI Shape** | `https://repolex.ai/ontology/subtexture#title` (unchanged) | `https://repolex.ai/ontology/subtexture#title` (unchanged) |
| **NamedGraph IRI Shape** | `https://repolex.ai/git-lex/NamedGraph/now` (unchanged, identical across all stores) | `https://repolex.ai/git-lex/NamedGraph/now` (unchanged) |
| **Store `@base` / `BASE`** | `https://repolex.ai/<store-id>/` | `https://repolex.ai/` |
| **Local Authoring in Markdown** | `<soul/Note/day-25>` (0 hashes typed; resolves against `@base`) | `<soul/Note/day-25>` |
| **Cross-Store Link in Markdown** | `</b5f080/copia/Task/42>` (RFC 3986 root-relative path replaces `<store-id>`) | Impossible in plain RDF without custom out-of-band link syntax |
| **Kit-Shipped Saved Queries** | 100% identical across all souls (daemon injects `BASE <https://repolex.ai/<store-id>/>`) | 100% identical across all souls |
| **Human-Slug Collisions Across Stores** | **Zero collisions.** `a34ff8/soul/Journal/day-1` and `b5f080/soul/Journal/day-1` are distinct RDF nodes. | **High collision risk** whenever two stores share human slugs (`day-1`, `index`, `todo`) in a unioned result or merged graph. |
| **Standalone App Independence** | **100% self-contained.** Every triple carries its own provenance inside Oxigraph, JSON-LD exports, backups, and offline tools even without Syrinx running. | Triples only know which store they belong to while sitting behind a specific live Syrinx route. |
| **Migration Effort** | ~100 LOC across `gitlexd`, `pand`, `raveld`, `horaed`, `syrinx` + re-index stores. | Zero code change today, but requires workarounds later for cross-store links and shared-store unions. |

---

## 3. Reconciling Choice 1 with the July 15 (Day-50) Portability Ruling

On 2026-07-15, `goodlux` ruled in `2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md` against `urn:soul:<40-hex>:` in graph names and instance IRIs for three reasons:
1. **Query Portability:** Saved queries in `Soul/Query/*.md` should not have to hardcode a 40-char hash that differs per soul.
2. **Standard HTTP URLs (`https://repolex.ai/...`):** Replace non-standard `urn:soul:...` schemes with uniform HTTP URLs.
3. **Store-Scoped Graph Names:** Keep `GRAPH <https://repolex.ai/git-lex/NamedGraph/now>` identical across every store.

### Why Choice 1 Satisfies All Three Day-50 Requirements

Choice 1 keeps standard `https://repolex.ai/...` URLs and keeps `NamedGraph/now` identical across every store, while solving query and authoring portability via **RFC 3986 URI Resolution** (`@base` / `BASE`):

1. **Store Base IRI:**
   Each store's base IRI is `https://repolex.ai/<store-id>/` (where `<store-id>` is the short lowercase hex prefix of the store/soul genesis commit, e.g., 6 or 8 hex chars).
2. **Zero-Hash Local Authoring (`<app/Class/id>`):**
   Inside markdown frontmatter or body links, an author writes:
   ```yaml
   relatedToId:
     - <soul/Pursuit/ontology-stewardship>
   ```
   Because there is **no leading slash**, RFC 3986 resolves `<soul/Pursuit/ontology-stewardship>` relative to `@base <https://repolex.ai/a34ff8/>`, yielding:
   ```text
   https://repolex.ai/a34ff8/soul/Pursuit/ontology-stewardship
   ```
3. **Zero-Hash Portable Saved Queries:**
   When `git lex query`, `pan query`, `ravel query`, or `syrinx` executes a query against a store (and the query does not already declare its own `BASE`), the runner automatically prepends:
   ```sparql
   BASE <https://repolex.ai/a34ff8/>
   ```
   A saved query written as:
   ```sparql
   SELECT ?s ?title WHERE {
     GRAPH <https://repolex.ai/git-lex/NamedGraph/now> {
       ?s a <https://repolex.ai/ontology/soul#Note> ;
          <https://repolex.ai/ontology/subtexture#title> ?title ;
          <https://repolex.ai/ontology/subtexture#relatedToId> <soul/Pursuit/ontology-stewardship> .
     }
   }
   ```
   is **character-for-character identical across every soul on earth**, yet resolves `<soul/Pursuit/ontology-stewardship>` to the active store's IRI.
4. **First-Class Cross-Store Links (`</other-store-id/app/Class/id>`):**
   When referencing an entity in a shared store (say `c91e02`), a document writes a leading slash:
   ```yaml
   relatedToId:
     - </c91e02/copia/Project/subtexture-v1>
   ```
   By RFC 3986 §5.2.2, a relative reference beginning with a single `/` replaces the path of `@base <https://repolex.ai/a34ff8/>` from the authority root, resolving cleanly to:
   ```text
   https://repolex.ai/c91e02/copia/Project/subtexture-v1
   ```

---

## 4. Deep-Dive Verification of the Four Edge Cases

### 4.1 Standalone App Independence (Running Without Syrinx)
Every tool in the stack (`git-lex`, `pan`, `ravel`, `horae`) is an independently useful application that can run standalone without Syrinx or the rest of the suite installed.

- **`git-lex` standalone:** Already derives its soul/repo identity from the repository's root commit hash (`root_commit_oid[..N]`).
- **`pan`, `ravel`, `horae` inside a soul workspace:** Inherit `<store-id>` from the soul identity token / root commit.
- **`pan`, `ravel`, `horae` completely standalone (no git-lex soul present):**
  - *Today's bug to fix:* `pand` currently falls back to `const NO_SOUL: &str = "0000000000000000000000000000000000000000";`. If two standalone Pan users both fall back to `000000...`, their store prefixes collide (`https://repolex.ai/000000/pan/...`).
  - *Choice 1 rule:* On `pan init` (or `ravel init` / `horae init`) outside a soul repo, if no soul identity is present, **mint a cryptographically random 40-hex store genesis ID once** and persist it in the store's local metadata header (`.pan/store-id`, `.ravel/store-id`, `.horae/store-id`). That way even a standalone store has a globally unique `<store-id>` from birth.

### 4.2 Namespace Disjointness & Hex Prefix Length (6-hex vs. 8-hex)
- **T-box vs. A-box Disjointness:** Because `'o'` is not a hexadecimal digit (`[0-9a-f]`), `https://repolex.ai/ontology/...` can **never** collide with `https://repolex.ai/<hex-store-id>/...`.
- **Collision Probability (Birthday Bound):**
  - **6 hex chars** ($16^6 = 16,777,216$ space): ~0.003% collision chance at 1,000 stores; 1% collision chance at ~580 stores; 50% collision chance at ~4,800 stores.
  - **8 hex chars** ($16^8 = 4,294,967,296$ space): <0.01% collision chance at 1,000 stores; 1% collision chance at ~9,300 stores; 50% collision chance at ~77,000 stores.
  - **Recommendation for w4r3z review:** Since all store IDs are slices of a stored 40-char hex identity, we should verify whether **6 hex chars** (matching the 6-hex doc IDs in git-lex) or **8 hex chars** (standard short git SHA length) is preferred before freezing the format.

### 4.3 Container Topology Independence ("Whole Squad in a Box" vs. "One Soul per Container")
Whether the squad runs on a single developer machine ("Whole Squad in a Box") or each squaddie runs inside an isolated container with Syrinx on the network bridge ("One Soul per Container"):
- Under **Choice 1**, an instance IRI (`https://repolex.ai/a34ff8/soul/Note/day-25`) depends **only** on the store's cryptographic identity, never on hostname, port, filesystem mount path, or container topology.
- Moving a soul or a shared store from a local multi-agent machine into a dedicated container changes zero IRIs and invalidates zero links.

### 4.4 Why Choice 3 Struggles Once Shared Stores Enter the Nexus
Under Choice 3 (`https://repolex.ai/soul/Note/day-25`), subjects have no store namespace:
1. **Pan vs. Ravel/Git-Lex Asymmetry:** Pan uses content-addressed SHA-256 hashes for captures (`https://repolex.ai/pan/Capture/<sha256>`), which are naturally unique, and Ravel uses UUIDs for sessions/turns. **Git-lex, however, uses human-chosen slugs** (`day-1`, `day-25`, `recent`, `architecture`, `index`).
2. **Shared Stores + Personal Stores:** When a squaddie queries their own soul store alongside a shared squad store (see `2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md`), Choice 3 produces identical IRIs (`https://repolex.ai/copia/Task/1` or `https://repolex.ai/soul/Note/architecture`) in both stores. In SPARQL `UNION` or federated results, properties from the two distinct documents silently collapse onto the same subject IRI.
3. **Cross-Store `relatedToId` Links:** Under Choice 3, a document in a Personal Store cannot write a standard RDF IRI in `relatedToId` that points to a document with the same class/slug in a Shared Store, because both documents have the exact same IRI. Choice 1 makes cross-store pointers trivial (`</<shared-store-id>/copia/Task/1>`).

---

## 5. Implementation Scope for Choice 1 (For W4R3Z Review)

If `w4r3z` confirms Choice 1, the implementation touches five places cleanly:

1. **`git-lex` (`gitlexd` / parser / query runner):**
   - Set document/store `@base` to `https://repolex.ai/<store-id>/` (derived from the repo's 40-char genesis commit prefix).
   - Auto-prepend `BASE <https://repolex.ai/<store-id>/>` when executing SPARQL queries that lack an explicit `BASE` declaration.
   - Normalize `:iri` query parameter bindings against the store's `@base` so `--param target=copia/Being/sylkie` and `--param target=/c91e02/copia/Being/sylkie` both resolve naturally.
2. **`pan` (`pand`):**
   - Prefix `pan:Capture`, `pan:Percept`, and `pan:Set` instance IRIs with `https://repolex.ai/<store-id>/pan/...`.
   - When initialized standalone without a soul identity, generate and persist a random 40-hex store ID instead of `000000...`.
   - Auto-prepend `BASE <https://repolex.ai/<store-id>/>` on single-store queries.
3. **`ravel` (`raveld`):**
   - Prefix `ravel:Session` and `ravel:Turn` instance IRIs with `https://repolex.ai/<store-id>/ravel/...`.
   - Auto-prepend `BASE <https://repolex.ai/<store-id>/>` on single-store queries.
4. **`horae` (`horaed`):**
   - Prefix `horae:Job` and `horae:Run` instance IRIs with `https://repolex.ai/<store-id>/horae/...`.
5. **`syrinx`:**
   - Inject the caller's store `BASE <https://repolex.ai/<caller-soul-id>/>` by default so relative IRIs in queries against Syrinx resolve to the caller's own store while `</<shared-store-id>/...>` resolves to any authorized shared store.
   - Enforce the private-by-default personal store boundary defined in `2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md`.
