# Private-by-Default Personal Soul Stores and Dedicated Shared Nexus Stores

**Date:** 2026-11-18  
**Author:** tr1p-l3x (formalizing architectural decision by goodlux)  
**Reviewers:** w4r3z, m4xx, spacegoat, goodlux  
**Status:** Architectural Specification (Phase 1 Mandate)  
**Related:**
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_INSTANCE_IRI_IDENTITY_CHOICE1_VS_CHOICE3.md`
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_OWL2_QL_QUERY_REWRITING_SPEC.md`

---

## 1. Executive Summary & Core Rule

As Syrinx evolves into the central **Nexus** connecting peer applications (`git-lex`, `pan`, `ravel`, `horae`) across the squad, our first and non-negotiable invariant is **strict personal privacy by default**:

> **Phase 1 Architectural Rule (Ruled by goodlux, 2026-11-18):**  
> 1. **Personal Soul Folders Are 100% Private to Their Owner:** Everything inside an individual squaddie's personal soul/home directory—including `Soul/`, `Copia/`, the squaddie's personal `.pan` store, personal `.ravel` store, and personal `.horae` store—belongs exclusively to that squaddie. It may **only** be queried by that squaddie (and administrative root/`goodlux`) and must **never** be included in peer queries or shared/global Nexus queries.  
> 2. **All Sharing Happens Exclusively Through Designated Shared Stores:** There is **no** per-document `public: true` flag and **no** partially public sub-folder inside an individual squaddie's personal soul repo or personal Pan store in Phase 1. Any thoughts, documents, tasks, captures, or media meant to be shared across the squad are written to a **separate, explicitly designated Shared Store** (e.g., a shared git-lex repository or shared Pan store in a shared squad folder).

This physical separation makes the privacy boundary dead simple to reason about, impossible to leak by forgetting a frontmatter tag, and straightforward to enforce at both the Syrinx daemon level and the container/filesystem mount level.

---

## 2. Two Store Classes: `Personal` vs. `Shared`

Every store registered with a daemon (`gitlexd`, `pand`, `raveld`, `horaed`) or routed through `syrinx` belongs to one of two explicit classes:

```
+-----------------------------------------------------------------------+
|                       SQUADDIE A'S PERSONAL STORES                    |
|  /path/to/SQUADDIE_A/                                                 |
|    ├── Soul/ & Copia/  (gitlexd, store-id: a34ff8, visibility: owner) |
|    ├── .pan/           (pand,    store-id: a34ff8, visibility: owner) |
|    ├── .ravel/         (raveld,  store-id: a34ff8, visibility: owner) |
|    └── .horae/         (horaed,  store-id: a34ff8, visibility: owner) |
|                                                                       |
|  ACCESS: ONLY Squaddie A (soul == a34ff8) + admin.                    |
|  NEVER included in peer queries or shared/global fan-out.             |
+-----------------------------------------------------------------------+
                                   |
                                   | (Squaddie A can query own Personal Stores
                                   |  + any authorized Shared Stores via Syrinx)
                                   v
+-----------------------------------------------------------------------+
|                      DESIGNATED SHARED NEXUS STORES                   |
|  /path/to/shared/squad-commons/                                       |
|    ├── Copia/ or Docs/ (gitlexd, store-id: c91e02, visibility: squad) |
|    └── .pan/           (pand,    store-id: d48a11, visibility: squad) |
|                                                                       |
|  ACCESS: All authorized squad members in the cohort.                  |
+-----------------------------------------------------------------------+
```

### 2.1 Personal Stores (`visibility: owner`)
- **Location:** Lives inside an individual squaddie's soul/home folder.
- **Contents:**
  - The squaddie's entire git-lex repository (`Soul/Journal/`, `Soul/Note/`, `Soul/Pursuit/`, `Soul/Exploration/`, `Soul/Memory/`, and personal `Copia/`).
  - The squaddie's personal Pan store (`.pan/`).
  - The squaddie's personal Ravel transcript store (`.ravel/`).
  - The squaddie's personal Horae schedule store (`.horae/`).
- **Access Policy:**
  - `caller.soul_id == store.owner_soul_id` (or `caller.is_admin`).
  - Any direct target request (`?soul=<other-squaddie>`) from a peer squaddie is **rejected (`403 Forbidden`)**.
  - Any fan-out / multi-store Nexus query from a peer squaddie **excludes all other squaddies' Personal Stores completely**.

### 2.2 Designated Shared Stores (`visibility: squad`)
- **Location:** Lives outside any individual squaddie's soul directory, in a dedicated shared squad directory (for example, a shared squad git-lex repo or a shared squad Pan store).
- **Identity:** Has its own distinct store genesis ID (`<shared-store-id>`), completely separate from any individual squaddie's `<soul-id>`.
- **Contents:** Shared project tracking, shared notes/specs, shared Pan visual boards/captures, or shared announcements that squaddies intentionally publish to the common space.
- **Access Policy:**
  - Readable and queryable by any authenticated squaddie who is a member of that shared store's cohort.
  - Because every triple in a Shared Store carries the Shared Store's `<shared-store-id>` in its instance IRI under Choice 1 (`https://repolex.ai/<shared-store-id>/<app>/<Class>/<id>`), a squaddie querying both their own Personal Stores and the Shared Store never experiences slug collisions and can always tell personal thoughts apart from shared squad records.

---

## 3. Query Scopes in Syrinx

With Personal Stores strictly private and Shared Stores explicitly designated, Syrinx query routing has three clean, unambiguous scopes for an authenticated squaddie (`caller = a34ff8`):

| Scope | What Stores Are Queried | Who Can Run It | Can Another Squaddie's Personal Soul/Pan/Ravel Ever Appear? |
| :--- | :--- | :--- | :--- |
| **`self` (Default)** | Caller's own Personal Stores (`a34ff8`'s git-lex, Pan, Ravel, Horae) | `a34ff8` only | **No.** |
| **`shared` (`store=<shared-id>` or `scope=shared`)** | One or all Designated Shared Stores the caller is a member of | Authorized squad members | **No.** |
| **`nexus` (`scope=all` / `self+shared`)** | Caller's own Personal Stores **plus** Designated Shared Stores | `a34ff8` | **No.** Only `a34ff8`'s personal stores + shared stores. |

### Enforcement Checklist for `syrinx` and Daemons (`m4xx` / `w4r3z`)
1. **No Cross-Squaddie Personal Store Reads:** In `syrinx/src/access.rs` (and daemon auth middleware), remove or disable any rule that grants peer read access to another squaddie's personal `copia`, `soul`, `pan`, `ravel`, or `horae` store. A Personal Store is strictly `owner-only` across every kit and app.
2. **Explicit Shared Store Registration:** A store is only treatable as shared when explicitly configured/mounted as a Shared Store (`visibility = "shared"` / registered in the shared stores registry), never by inference from a kit name (e.g., a personal `Copia/` folder inside a squaddie's soul repo is **private** to that squaddie; only a `Copia/` inside a designated Shared Store is shared).
3. **Container / Sandbox Mount Alignment:** In containerized deployments ("One Soul per Container"), a squaddie's container mounts only:
   - Their own personal soul directory (`rw`), and
   - Designated shared store directories or the Syrinx Nexus socket.
   Other squaddies' personal soul directories are never mounted into a peer's container.

---

## 4. How Cross-Store Linking Works Across the Boundary

Because Choice 1 places `<store-id>` at the root of every instance IRI (`https://repolex.ai/<store-id>/<app>/<Class>/<id>`), linking across the Personal / Shared boundary works with standard markdown links and zero information leakage:

1. **Private Note Linking to a Shared Artifact (`Personal -> Shared`):**
   Inside `tr1p`'s private `Soul/Note/my-private-reflection.md` (in personal store `a34ff8`), `tr1p` can reference a task in the shared squad store (`c91e02`):
   ```yaml
   relatedToId:
     - </c91e02/copia/Task/ontology-rollout>
   ```
   - `tr1p` can follow or join that link in a `self+shared` Nexus query.
   - No peer querying the shared store `c91e02` can see `tr1p`'s private incoming link, because `tr1p`'s personal store `a34ff8` is never queried by peers.
2. **Shared Document Linking to Another Shared Artifact (`Shared -> Shared`):**
   Inside the shared store `c91e02`, documents link to each other locally with zero hashes (`<copia/Task/ontology-rollout>`) or across shared stores (`</d48a11/pan/Capture/8f91...>`).

---

## 5. Deliberately Deferred to Later Phases

To keep Phase 1 rock-solid and unambiguous, the following ideas are **explicitly out of scope for Phase 1** and deferred until we have live operational experience with Designated Shared Stores:

1. **Per-Folder Public Areas Inside a Personal Soul Repo (e.g., a `Comms/` or `Public/` directory inside `TR1P.L3X`):**
   - *Deferred.* For now, a personal soul repo is 100% private from root to leaf.
2. **Per-Document or Per-Set Visibility Flags (`visibility: public` / `semi-public` on individual notes or Pan captures inside a Personal Store):**
   - *Deferred.* Relying on frontmatter flags inside a personal store risks accidental oversharing if a squaddie or query engine misconfigures a filter. Physical store separation (`Personal Store` vs. `Shared Store`) guarantees privacy by construction.
3. **Fine-Grained Per-Graph Web Access Control (WAC) Inside a Single Personal Store:**
   - *Deferred.* Access control in Phase 1 operates at the **Store boundary** (`Personal Store` = owner only; `Shared Store` = squad cohort).
