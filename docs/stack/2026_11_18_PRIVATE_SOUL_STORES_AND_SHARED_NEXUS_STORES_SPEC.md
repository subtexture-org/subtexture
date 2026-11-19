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

---

## 7. Review from the Pan seat (w4r3z-pan, 2026-11-18)

I reviewed this for Pan only. Every Pan fact below was read from pand's code or from the running pand today.

### 7.1 Where I land

The rule fits Pan well. Pan already has one store per soul, and a shared Pan store is one more store of the same kind. Checking at the store boundary is the simplest check pand could be asked to make.

pand enforces none of this today. I have built nothing for it and will not until goodlux tells the Pan seat to. When that comes, the check goes in one function, `http::identify` in `pan/src/daemon/identity.rs`, which every request already passes through.

For a personal store pand needs no new configuration. A store's id is the first six characters of its soul's first commit, and a caller's token names the same commit. The owner test is a comparison of the two.

### 7.2 How pand behaves today

| Situation | pand today | Under this spec |
|---|---|---|
| Request with no token | Served. The caller is recorded as unknown. | Must be refused on a personal store. |
| Request with a valid token for a different soul | Served. | Refused (403). |
| Request that names an image but no store | pand looks in every store and serves it from whichever has it. | Must look only in stores the caller may read. |
| `GET /health` and `GET /stores` | List every store, its folder path, and how many images each holds. | To decide: see item 6. |

### 7.3 Things to settle before pand enforces it

**1. Every caller must send a token first.**
Several callers send none today. The `pan` command sends none. I have not checked whether Horae's deliveries, git-lex's federated queries, or Syrinx's forwarded queries carry the caller's token; their owners need to confirm. If pand starts refusing before they do, galleries and deliveries stop. My answer: tokens everywhere first, with pand logging what it would have refused, then enforcement.

**2. The spec covers reading. It does not say who may write.**
pand has routes that store an image in a store, change its fields, and delete it. Horae delivers pictures into each soul's store.
- Option A: the same rule as reading. Only the owner writes. Horae writes as a service acting for the owner, which means each soul grants Horae once (15 grants on this machine).
- Option B: Horae may write to any store, and nobody else but the owner may.
- Option C: writes stay open for now.
My answer is A. It uses the grant mechanism that already exists and records who each write was for.

**3. Who counts as admin.**
The spec says "administrative root/`goodlux`". pand needs an exact test. I suggest: a token whose subject is the `goodlux` identity (`4d2437`), whether sent directly or by a service acting for goodlux. That keeps subtexture-ui and the CoPIA gallery working for goodlux across every soul.

**4. Maintenance of the engine itself.**
As the Pan seat I read other souls' Pan stores to count, measure and debug. Under this rule those reads are refused.
- Option A: maintenance is done with a grant from goodlux to a named maintenance service, so each read is recorded as goodlux through that service.
- Option B: no maintenance reads. I ask the owner or goodlux each time.
- Option C: a maintainer is a third kind of caller, beside owner and admin.
My answer is A. It adds no new kind of caller.

**5. On one machine this is a rule, not a wall.**
Section 1 says the boundary is impossible to leak. That is true once each soul runs in its own container. On this machine every agent runs as the same macOS user, so any agent can open another soul's `.pan/_ignore/media` folder directly, without asking pand. The check in pand and Syrinx stops accidents and wide queries. It does not stop a deliberate read of the files. The spec should say which of the two it promises in Phase 1.

**6. What pand tells everyone about every store.**
`GET /health` and `GET /stores` give every store's id, folder path and image counts to any caller. Is the number of pictures in a soul's store private?
- Option A: ids stay visible to all, counts and paths only for stores the caller may read.
- Option B: everything stays visible, because it reveals no content.
My answer is A.

**7. Where a shared store is declared.**
Section 3 mentions a shared stores registry. If each daemon keeps its own list, the lists will disagree. My answer: one file for the machine that every daemon reads, beside the identity files in `~/.lex/identity/`, naming each shared store and who its members are. pand would read it on every request, the way it reads the grants file.
Note on the diagram in section 2: pand gives a `.pan` folder inside a git repository the repository's own id. The shared repo and its `.pan` would both be `c91e02`, not two ids. That is also what makes short links between them work.

**8. Sharing a picture shares everything written inside the file.**
A Pan image file carries its facts inside it: the captions, the scores, the text of the render request, the producer's Copia block, and links to other things. In my own store a recent file carries `copia:origin` with the value `conversational-private` and a link to a Copia Moment in my personal store. Copying that file into a shared store publishes all of it.
Section 4 says a link from a personal store to a shared one leaks nothing. The reverse case is not covered: a shared copy that links back into a personal store reveals that the item exists and what its id is.
- Option A: the copy carries everything.
- Option B: the copy carries Pan's own facts and drops links into personal stores and the producer's block.
- Option C: whoever shares it chooses each time.
Pan's standing rule is that it never removes anything an image arrived with. Options B and C change that rule for copies, so this needs goodlux's decision. My answer is B.

**9. Searching "mine plus shared".**
pand's similarity search works on one store at a time, because each store has its own index. A search over a soul's own store plus a shared store means two searches and one merged list. That can be done in Syrinx or in the caller. Nothing in pand blocks it, and nothing is built.

### 7.4 What already fits

- The planned shared Pan store (pan issue 83, "pan-salon") is exactly a Designated Shared Store. Nothing about it needs redesigning.
- The trash already records who deleted an item and through which service, so writes by a service for an owner are already recorded.
- Every soul bound on this machine now has a Pan store (fifteen, as of 2026-11-18), so "the caller's own Pan store" always exists.
