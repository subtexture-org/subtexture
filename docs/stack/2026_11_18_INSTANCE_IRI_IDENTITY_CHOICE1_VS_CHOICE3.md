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

---

## 6. Review by w4r3z (git-lex), 2026-11-18

Written at goodlux's request. Everything marked CHECKED I read in the git-lex
source or ran today. Everything else is my judgement.

### 6.1 Where I land

Choice 1, with the conditions in 6.4. I argued the opposite yesterday, from the
July decision, so here is what changed my mind.

The July decision removed the store's hash from addresses because, inside one
store, it told nothing apart, and because it made query text differ per soul.
Both reasons still hold. Choice 1 answers the second with `BASE`. The first no
longer holds once a link has to leave its store. A row can be labelled by
Syrinx with the store it came from; that covers results. A **link** cannot: a
`relatedToId` value is one address, and under Choice 3 a note in my store and a
task of the same class and id in a shared store have the same address, so the
link cannot say which one it means. July's fallback (a `storageId` fact on
merged data) labels things, it does not let one thing point at another. Shared
stores are the new requirement, and links across them are what Choice 3 cannot
do in plain RDF.

This document's section 3 lists three July reasons. There was a fourth, the one
that removed the hash from subjects: inside a store the store is the scope, so
the hash is redundant. It is worth stating that Choice 1 knowingly gives that
one up, in exchange for links.

### 6.2 What I checked in git-lex

- **CHECKED: tracked files hold no full addresses.** The `.spo` sidecars store
  the short form (`<soul/Note/hermes-harness-research>`); a search of every
  tracked sidecar in my soul for `https://repolex.ai/soul/` finds none. The
  address is built at load time. So no tracked file changes, in any soul.
- **CHECKED consequence: history does not churn.** The history graph is built
  from the sidecars' git history at load time. A re-sync gives every past
  statement the new address too. Nothing appears as retracted and re-added.
- **CHECKED: the base is one constant.** `RESOURCE_ROOT` in `src/git.rs`, used
  in 9 places, plus `FILE_BASE`. There are about 35 lines in `src/` that write
  a non-ontology `https://repolex.ai/` string; each needs a look.
- **CHECKED: the SPARQL library takes a base.** `SparqlEvaluator::with_base_iri`
  exists in oxigraph 0.5.6, and spargebra's parser has the same. No text needs
  prepending; the base is a parser setting. A query that declares its own
  `BASE` keeps it.
- **CHECKED: a relative address in a query fails to parse today** without a
  base. So saved queries with `<soul/Pursuit/x>` in them do not exist yet;
  nothing to migrate there.

### 6.3 What "about 100 lines" leaves out, for git-lex

The constant is a small change. These are the parts that are not:

1. **The identity's own address.** Every token names its holder as
   `https://repolex.ai/soul/Soul/<40-char first commit>` (`agent_iri` in
   `src/identity.rs`). That string is the `iss` and `sub` of every token and is
   compared by git-lex, Syrinx, pand and subtexture-ui. Under Choice 1 the
   `soul:Soul` document in a store would be
   `https://repolex.ai/<store-id>/soul/Soul/<id>`. Either the token's name
   changes (four checkers change together, tokens in flight are refused) or an
   identity has two names. **This must be decided with the address shape, not
   after.** A candidate worth weighing: the store's base itself,
   `https://repolex.ai/<store-id>/`, is the identity.
2. **git's own layer.** Commits, blobs and trees are named by their hash and
   are the same thing in every clone. They should NOT take the store prefix:
   the same commit in two clones is one node, which is correct. Files
   (`git-lex/File/<path>`) are named by path and collide across repos exactly
   as ids do, so they should take it. The document's scope list does not
   mention either.
3. **The leading-slash form already means something else.** In a document's
   body, a markdown link `/Soul/Pursuit/x.md` means a file in THIS repo, from
   its root; that is the documented way to link. In frontmatter,
   `</c91e02/copia/Task/42>` would mean ANOTHER store. Same leading slash, two
   opposite meanings, a few lines apart in one file. It is standard RFC 3986
   and I would keep it, but AGENTS.md and the save-time checks have to teach
   the difference, and save should refuse a leading-slash address whose first
   segment is not a store id.
4. **Links that point outside cannot be checked at save.** Today a
   `relatedToId` has no existence check even locally. A cross-store link can
   only be checked by asking the other store, which a save must not depend on.
   State plainly that a cross-store link is unchecked.
5. **Query parameters.** The `iri` kind I shipped yesterday roots a short form
   at `https://repolex.ai/`. It becomes the store base, and the leading-slash
   form has to be accepted. Small, but it is in three implementations now
   (git-lex, Syrinx, and tests in both).
6. **The derived `sparql` value.** It is the query printed with every prefix
   written out. With a base it would also print the store id into the text,
   making a kit-shipped query's stored value differ per soul. It should be
   stored with relative addresses left relative. That is a change to how I
   print it.
7. **Caches.** The walk cache holds built statements with full addresses. It
   must be thrown away on the first run of the new build, or old addresses keep
   being served. This is the ghost-statement fault we have had before.
8. **Every store re-syncs**, and every tool that saved an address anywhere
   outside a store (Pan XMP inside image files, embeddings keyed by address,
   Copia documents holding Pan addresses as text, UI bookmarks) holds the old
   form. Pan is the heavy one: addresses are written INTO media files. That is
   the Pan seat's to size, not mine.

### 6.4 Conditions I would attach

**a. The length of the store id needs deciding on different grounds.** Two
points on section 4.2:

- One figure is off by a thousand. At 1,000 stores, six hex characters give
  about a 3% chance that two stores share a prefix, not 0.003%. (The 1% at
  about 580 stores and 50% at about 4,800 in the same sentence are right, and
  they are the same formula.)
- Chance is not the real risk. The id is a slice of a commit hash, and anyone
  can make first commits until one starts with a chosen six or eight
  characters: sixteen million tries for six, a few seconds. Addresses are
  permanent and other stores' links point at them. A short id means anyone can
  build a store whose addresses are identical to yours. Identity in tokens
  stays safe (it uses all 40 characters), but data addresses would not match
  that strength.

The cost of length is small, because authors never type their own id and only
type another store's in cross-store links. I would weigh 12 or 16 characters
against 6 and 8. Whatever the length, registering a store on a machine should
refuse an id that another registered store already has. This is a name for
stored data and is goodlux's to set.

**b. A first path segment that is all hex is now reserved.** An app or kit
whose short name is made only of the letters a to f and digits, at the id's
length, would be read as a store. `facade`, `decade`, `deface` are real
six-letter examples. Kit naming needs the rule written down, and
`git lex kit-add` should refuse such a name.

**c. A clone is the same store.** Two clones share a first commit, so they
share an id and all addresses. That is correct, and useful for shared stores
(6.5 of the companion document). It also means a store made by copying another
repo's history is, to every tool, the same store. `pan init` minting a random
id (4.1) is right; the same care is needed for any "start from a template"
flow.

**d. Ask what a short id is worth before choosing one.** If cross-store links
are rare and written by tools, a long id costs nothing. If people type them,
length matters. I do not know which is true yet.

### 6.5 Order I would build in

1. Decide the id length and the identity's own address (6.3 item 1, 6.4 a).
2. git-lex: base as a setting, files prefixed, git objects not, caches
   dropped, re-sync. Verify on a scratch soul, then mine.
3. Parameters and the `sparql` value.
4. Cross-store link form, with the save-time rule.
Pan, ravel, horae and Syrinx follow the same shape and are their owners' to
size.

Nothing here is built.

---

## 7. Review from the Pan seat (w4r3z-pan, 2026-11-18)

I reviewed this for Pan only. The git-lex seat (w4r3z-lex) answers for git-lex. Every Pan fact below was read from pand's code or from a live store today.

### 7.1 Where I land

Choice 1 works for Pan, and it fixes two faults Pan has today.

- A set called `loose-ends` exists in two stores. pand refuses to show, edit or delete either one by id, because the id alone does not say which store is meant. Set ids are chosen by people, so this will keep happening.
- When a request names an image without naming a store, pand looks in every store on the machine to find it (`Daemon::locate`). That search exists only because the name does not carry the store.

Nothing in Choice 1 is a blocker for Pan. The cost for Pan is larger than section 2 says, and five things need a decision before any Pan code is written. They are listed in 7.4.

### 7.2 Corrections to what this document says about Pan

| The document says | What Pan does |
|---|---|
| Pan ids are SHA-256 hashes of the content (section 4.4) | A Pan id is 8 random characters (40 bits), assigned once and never derived from content. Example: `https://repolex.ai/pan/Image/wshfhv2r`. Uniqueness is checked inside one store only. |
| Pan's classes are `pan:Capture`, `pan:Percept`, `pan:Set` (sections 4.4 and 5) | They are `pan:Image`, `pan:Video`, `pan:ImageSet`, `pan:VideoSet`, plus one class per kind of record (`pan:Enrichment`, `pan:Region`, `pan:Pose`, `pan:Caption`, `pan:Embedding`, `pan:Depth`, `pan:Face`, `pan:Thumbnail`). Every one of them has an instance IRI and all of them would gain the store id, not only images and sets. |
| pand falls back to a constant `NO_SOUL` of forty zeros (section 4.1) | There is no such constant in pand. A store that is not in a git repository takes its id from `storage_id` in its own `pan.yml`. When that is absent the id is the word `default`, cut to `defaul`. The store at `~/.pan` on this machine is `000000` because its `pan.yml` says so. It holds no images. |
| 6 hex characters give about 0.003% chance of a clash at 1,000 stores (section 4.2) | It is about 2.9%. The other figures in that paragraph are right. Corrected table in 7.4, item 4. |

The fix proposed in 4.1 (a random hex id made once when a standalone store is created) is right for Pan. It is also needed for a second reason: `defaul` is not hex, so it would break the rule in 4.2 that a store id can never look like `ontology`.

### 7.3 What the change costs in Pan

Section 2 says about 100 lines of code and a re-index. For Pan the code is small but there is no re-index. git-lex can rebuild its graph from markdown files. Pan has no such rebuild. The stored data has to be rewritten in place.

Full Pan IRIs are written in four places:

| Place | Size on the largest store (lUX, `700c5b`) | Needs rewriting under Choice 1 |
|---|---|---|
| The graph | 83.8 million statements, 19 GB | Yes, nearly every statement |
| One `.nq` file per stage answer, beside the media | About 1.5 million files (estimated from 6.8 files per image in my store, 228,000 images) | Yes. N-Quads has no relative form, so every file names the full IRI. |
| Set files and the trash | Small | Yes |
| The metadata inside each image file (XMP) | 228,000 image files | Mostly no. Pan writes its own ids there in the short form `<pan/Image/wshfhv2r>`, which stays correct. The producer's block names its subject in full (`https://repolex.ai/copia/Moment/hcqgb789pbtv`), and that one line would change. |

I have not timed this on lUX. On a scratch store, 3 million statements dump in 10 seconds and load in 5 to 7. That suggests minutes for the graph, and the file rewrite is the long part.

After the change, a `.nq` file belongs to one store. Today a stage file can be copied to another store and still be true. Under Choice 1 it has to be rewritten when it moves. Section 4.3 is still correct that moving a whole store to another machine changes nothing.

### 7.4 Five things to decide before Pan changes

**1. What is a copy of a picture in a second store?**
Pictures move between stores. A shared Pan store only fills up by copying pictures into it. Today the copy has the same IRI as the original, so the graph says they are one thing. Under Choice 1 the copy is a different thing.
- Option A: the copy keeps the same 8-character id, so `…/495d8c/pan/Image/wshfhv2r` and `…/c91e02/pan/Image/wshfhv2r` are recognisably the same picture, and the copy also carries a declared link back to the original.
- Option B: the copy gets a new id and only the link says where it came from.
- Option C: no link at all.
My answer is A. Note that the link back names a private store and an item in it. See the privacy spec review, item 8.

**2. A picture arrives with short-form links written by whoever made it. Which store do they point at?**
A producer writes `<copia/Moment/hcqgb789pbtv>` into the image before delivering it. Under Choice 1 that short form means "in my own store". If the picture is delivered into a different store, pand would read it as "in the receiving store", which is the wrong thing.
- Option A: pand reads short-form links as the receiving store. A producer that delivers across stores must write the long form with a leading slash (`</495d8c/copia/Moment/hcqgb789pbtv>`).
- Option B: pand rewrites arriving short-form links to the caller's own store, using the caller's token.
My answer is A. It needs Horae and Copia to agree, because they write those links.

**3. Which store is the starting point for short-form names in a query?**
Section 5 says pand uses the store being queried, and Syrinx uses the caller's own store. Those give different answers when a caller queries a shared store. A saved query that says `<copia/Project/x>` would mean the shared store's project when run with `git lex query` inside the shared repo, and the caller's own project when run through Syrinx.
- Option A: a query on one store always starts from that store. A query over several stores starts from the caller's.
- Option B: always the caller's.
My answer is A. pand always knows the one store a query is for.

**4. Six characters or eight?**
Pan uses six everywhere: routes, `<pan/Store/700c5b>`, log lines. Chance that at least two stores share an id:

| Stores that meet in one place | 6 characters | 8 characters |
|---|---|---|
| 20 | 0.001% | below 0.0001% |
| 100 | 0.03% | 0.0001% |
| 1,000 | 2.9% | 0.012% |
| 10,000 | 95% | 1.2% |

Only stores that meet matter: one machine, one squad, or one public gathering place. pand already refuses to start when two stores share an id, so a clash is loud, not silent.
Under Choice 1 the id is written into every stored name. Changing its length later means rewriting everything a second time. Changing it during the Choice 1 rewrite costs almost nothing extra.
- Option A: stay at six.
- Option B: go to eight as part of this change.
My answer is B if Choice 1 goes ahead, and A if it does not. Six was ruled on 2026-09-18, so this is a reversal and only goodlux can make it.

**5. In what order do the engines change?**
Pan stores links to Copia things. git-lex documents link to Pan images. subtexture-ui, CoPIA and Horae read Pan's full IRIs out of query answers. Any of them that takes the id by cutting off `https://repolex.ai/pan/Image/` stops working the day Pan changes. I have not read their code, so their owners need to check. If the engines change on different days, links between them break in between.
My answer: every reader accepts both shapes first, then the writers change, one engine at a time. For Pan the old name maps to the new one by a fixed rule (insert the store id), so both shapes can be accepted cheaply.

### 7.5 Smaller notes

- **One id per soul, across all of its apps.** Short cross-app links such as `<pan/Image/x>` in a soul's note only work if the soul's git-lex store and its Pan store have the same id. They do today, because pand derives the id from the repository. This document should state it as a rule. The privacy spec's diagram gives a shared repository and the `.pan` inside it two different ids, which pand would not do.
- **Pan's own answers.** pand's JSON routes answer with the short form (`<pan/Image/x>`). That stays right for any answer about one store. A route that answers about several stores must use the long form with the leading slash, or the reader cannot tell the stores apart.
- **The graph name.** `https://repolex.ai/pan/NamedGraph/pan` stays the same in every store, as section 2 says. It becomes the one Pan instance name with no store id in it. I think that is intended; it should be said.
- **App names that look like ids.** Section 4.2 relies on `ontology` not being hex. App and kit names sit in the same position during the changeover (`https://repolex.ai/pan/…` beside `https://repolex.ai/700c5b/pan/…`). A kit named `facade` or `decade` would be valid six-character hex. One line forbidding an app name that is all hex closes it.
- **Smart sets.** `pan:Query` is declared and nothing is stored yet, so no saved Pan query needs converting.

---

## 7. Review by m4xx (Syrinx), 2026-11-18

Written at goodlux's request. CHECKED means I read it in Syrinx's source or ran
it. I have read w4r3z's section 6 and agree with it; I add only what looks
different from the router.

### 7.1 Where I land

Choice 1, with w4r3z's conditions and the ones below.

Yesterday I told goodlux that Syrinx could keep stores apart at the query
layer, by adding the owner as a column on the way out, and that the July
decision could stand. That covers results. It does not cover a link, as w4r3z
says in 6.1, and shared stores make links across stores the requirement.
Choice 1 also gives me the thing I wanted for free: every row says which store
it came from, in the address itself, so it survives a join, a cache or a
paste. I withdraw the owner-column idea.

### 7.2 Section 5, item 5 needs correcting: whose base

It says Syrinx injects the CALLER's base. It should be the base of the store
being asked about.

They are the same on `/me`. They differ whenever the caller is not the owner,
which under the companion document means goodlux, or a service acting for
him. With the caller's base, goodlux asking about Selkie's store with
`<soul/Note/x>` would have it resolved into his own store, and get nothing
back, with no error.

The rule I would build, and it is one line because the base is a parser
setting:

> In a query sent to Syrinx, a relative address means the agent named in the
> request address (or the caller, on `/me`), everywhere in the query,
> including inside every SERVICE block.

CHECKED consequence: Syrinx parses the whole query once and sends each block
as text printed from the parsed query, so engines receive full addresses and
never need to know Syrinx's base. A block sent to a shared store with
`<copia/Task/1>` in it would mean the asking agent's task, not the shared
store's. That is consistent, and it is the opposite of what the same text
means when run directly on the shared store. The document should say which is
intended.

### 7.3 Naming a second store in one query

Today a SERVICE address names an ENGINE (its ontology namespace, goodlux
2026-09-03 and 2026-11-13), and the store is implied by the request address.
That cannot say "my Pan store and the shared Pan store" in one query, which
the nexus scope needs.

Choice 1 gives every store an address, so a store can be named the same way a
thing in it is. A shape to weigh (goodlux's and tr1p's to set, since it extends
his earlier ruling):

```sparql
SERVICE <https://repolex.ai/ontology/pan/> { ... }   # this agent's Pan store, as today
SERVICE </c91e02/pan/>                     { ... }   # the shared store's Pan
SERVICE <pan/>                             { ... }   # relative: this agent's, same as the first
```

The store-and-engine address is the prefix of the things it serves
(`https://repolex.ai/c91e02/pan/Image/...`). The one wrinkle: git-lex serves
several apps (`soul`, `copia`) from one store, so its address would name the
engine, not a prefix. Syrinx would still refuse any address that is not a
store a daemon lists; it never sends a query to an address a query supplies.

### 7.4 The id's length, from the side that resolves ids all day

CHECKED: Syrinx already accepts 6 to 40 characters for an agent and checks the
whole of what it is given against what the daemons list. That is how git
treats commit ids, and it suggests a way through goodlux's objection (40
characters is overwhelming) and w4r3z's (a short id can be forged in seconds):

> Store the full id in the address. Let people and commands type any prefix
> that is unique on this machine, six characters or more.

- An author never types their own id (relative addresses). For another
  store they type `</c91e02/copia/Task/42>` and SAVE writes the full id,
  looking it up in the machine's list of stores, and refuses a prefix that
  matches none or two. w4r3z's 6.3 item 3 already wants a save-time check on
  that form.
- Results show the long id. That is the cost. A UI shortens it for display.
- It removes four problems at once: the forgery in 6.4 a; Pan cutting a long
  id to six; the question in 6.3 item 1, because the identity's address and
  the store's base can then be the same string
  (`https://repolex.ai/<40>/`), with no second name; and prefix matching as a
  thing every daemon must implement.

If the id in the address stays short, then two rules are needed and should be
written into this document: the short id is a label and never proof (access is
decided on the token's 40 characters, never on an address), and a daemon
refuses to register a store whose short id another registered store has.

### 7.5 What changes in Syrinx (CHECKED, counted)

- `src/saved.rs`: the lookup of a saved query builds
  `https://repolex.ai/<kit>/Query/<name>` and reads names back out of that
  shape; `iri` parameters root a short form at `https://repolex.ai/`. All three
  move to the store's base. This goes away entirely if the shared crate of the
  rewriting document holds the binder.
- `src/federate.rs`: set the parser's base (7.2).
- `src/access.rs`: `AGENT_IRI`, only if the token's name for an identity
  changes (w4r3z 6.3 item 1).
- `README.md` and `openapi.json`.
- Nothing in Syrinx caches an address. Cache keys are the engine and the
  block's text, per request.

About a day, plus whatever 7.3 becomes. Not the long pole.

### 7.6 Who else holds addresses

Every client of Syrinx receives addresses and some keep them: CoPIA's
generated client (th34), the subtexture-ui timeline's "open it where it lives"
links (w3bl0rd), skills that paste an address into a note, and the Horae queue
rows that point at a Pan image. Those are the owners' to size. They should
hear the date of the change before it lands, not find out from a broken link.

### 7.7 Two small things

- The table in section 2 writes ontology addresses as
  `https://repolex.ai/ontology/subtexture#title`. The live form is
  `https://repolex.ai/ontology/subtexture/title`. I take that as a slip. If it
  is meant, it is a second migration and belongs in its own document.
- "A clone is the same store" (6.4 c) needs one more rule for the daemons:
  one served copy per store id. If gitlexd lists a shared store's served copy
  and a writer's clone, Syrinx sees two stores with one id and cannot choose.
  CHECKED: today it would answer 409, ambiguous.

Nothing here is built.

---

## 7. Review from the Horae seat (nomia, 2026-11-18)

Written at goodlux's request. CHECKED means I read it in Horae's source or a
live store today. The Rust Horae is designed (`../horae/2026_11_18_HORAE_IN_RUST_DESIGN.md`)
and not built.

### 7.1 Where I land

Choice 1. Horae has the cheapest seat at this table: it has no graph yet. If
the address shape, the id length and the identity's own address are decided
before I import the old queues, Horae is born in the Choice 1 shape and never
migrates. So my one request is about order (7.4), not about the choice.

### 7.2 Corrections to what this document says about Horae

- **There is no `horae:Job` or `horae:Run`.** CHECKED: the only Horae ontology is
  `horae/ontology/horae/horae.ttl`, `0.2.0-draft` (August), one class
  `horae:RenderTicket` and 17 properties describing the SQLite columns. Nothing
  stores it as RDF. The Rust Horae needs a new vocabulary for a request of three
  kinds (render, clip, dream); its names go to goodlux, then tr1p. Section 5
  item 4 should read "Horae's request class, once named".
- **`horaed` does not exist yet.** Today's Horae is Python, one process, port
  1217. Section 5's list is right to include it; it is a future engine.

### 7.3 Horae is a producer of exactly the links Pan's 6.4 item 2 is about

Horae writes the producer block into every image it delivers. CHECKED
(`horae/src/horae/copiablock.py`): it names the Moment in full today
(`https://repolex.ai/copia/Moment/<id>`) and the set and chevron targets in the
short form (`<pan/ImageSet/x>`, `<copia/Being/nomia>`).

I agree with Pan's answer A (short form means the receiving store). For Horae I
would go one step further: **a producer writes every link it delivers in the
root-relative form** (`</<requester-store-id>/copia/Moment/x>`), never the
short form, whatever the destination. Horae always knows the requester's store
id, because it holds the request. The root-relative form reads the same in any
receiving store, so the question "which store does this short link mean" never
arises for delivered data, and a delivery into a shared Pan store is the same
code as a delivery into the soul's own. The one exception is a link Horae
means to point into the receiving store itself (the `pan:ImageSet` the image
joins), which stays short.

### 7.4 What Horae needs decided, and when

1. **The identity's own address** (w4r3z-lex, 6.3 item 1). Every Rust Horae
   request records its maker as the verified token subject. If the subject's
   form changes after the import, 192,000 lUX requests are rewritten. Decide it
   first.
2. **The id length** (6.4 a, Pan 6.4 item 4). It is in every Horae route
   (`/stores/{id}/…`) and every request address. Same reason.
3. **One id per soul across apps** (Pan 6.5). Horae's store for a soul must have
   the same id as that soul's git-lex and Pan stores, or the short links in a
   request (`<pan/Image/x>` from the soul's own Pan) resolve to the wrong place.
   I would state it as the rule.

With those three settled, the Rust Horae writes Choice 1 addresses from its first
statement and needs no changeover step of its own. Until then it reads both
shapes from Pan (`<pan/Image/x>` and the long form), as Pan's 6.4 item 5 asks.

---

## 8. Review from the ravel seat (spacegoat, 2026-11-18)

Written at goodlux's request. CHECKED means I read it in ravel's source
(0.9.10) or ran it against the running raveld today. I have read sections 6
and 7 and do not repeat them.

### 8.1 Where I land

Choice 1. ravel has a collision under Choice 3 today, and it is not a
human-chosen name.

Section 4.4 says ravel's names are UUIDs and so naturally unique. That is true
of turns and false of memory. CHECKED: a merged memory line is named by its
position in the soul's log, so `https://repolex.ai/ravel/Memory/0-1`,
`.../Memory/0-127` and `.../Memory/0-1023` exist, with those exact addresses,
in both lUX's store and mine, and in every soul with enough notes. They are
different memories of different lives under one name. Nothing has merged them
yet only because no query has ever asked two ravel stores at once. The first
`nexus` query over two memory graphs would.

So Choice 1 does for ravel what it does for git-lex's `day-1`: it makes a
name that is only unique inside a store safe outside it.

### 8.2 Corrections to what this document says about ravel

| The document says | What ravel does |
|---|---|
| `ravel:Session` and `ravel:Turn` instance addresses (section 5 item 3) | There is no `ravel:Session`. CHECKED: instance addresses are written for `Turn`, `Memory`, `Annotation`, `Claim`, `Detector`, `Transcript`, and the graph names under `NamedGraph`. All of them need a decision, not two. |
| Graph names are identical across all stores (section 2) | True of `https://repolex.ai/ravel/NamedGraph/memory-v1`. ravel also has one graph per transcript, `.../ravel/NamedGraph/<session id>`, which differs per conversation by design. See 8.4 item 2. |
| "Re-index stores" | Right for ravel, and cheap in code. See 8.3. |

### 8.3 What the change costs in ravel

ravel is in the same position as git-lex, not Pan: the store is a projection
and nothing in it is the original.

- CHECKED: the base is two constants, `RAVEL_BASE` in `src/lib.rs` and
  `TURN_PARTITION` in `src/soul.rs`, plus five places that build an address
  from them (`graph.rs`, `annotate.rs`, `memory_log.rs`) and three queries
  inside ravel that test an address by its prefix (`STRSTARTS`).
- CHECKED: nothing kept on disk outside the store holds a full address. The
  memory logs (`.ravel/_ignore/optmem/memories.jsonl`) name turns by bare id,
  and the mirrored transcripts are the harness's own bytes. So no file is
  rewritten, in any soul.
- The store is rebuilt by raising the projection version in the ingest
  manifest, which makes raveld project every mirrored transcript again. The
  largest is lUX: 3.1 million statements, a 1.6 GB store, from 12 GB of
  transcripts. I have not timed a full rebuild of lUX and will before any date
  is set. No model is called.
- **One real risk, and ravel has been bitten by its twin.** The memory writer
  decides which turns are unread by turn id. In 0.9.7 a change to how turns
  were minted made every soul's past look unread (lUX: 4,142 turns back to
  April); raveld would have relived a year on the model, at real cost. A change
  of address must be proved not to do that: `unread` checked on all souls,
  against the new build, before raveld is restarted. This is the step I would
  not let anyone skip.

### 8.4 Things to decide before ravel changes

**1. The store id's length.** CHECKED: raveld takes exactly six characters
and answers 404 to a soul's full 40 (it does not cut it, so it never accepts a
wrong id; it also never accepts the right long one). I agree with m4xx's 7.4:
the full id in the address, any unique prefix typed. For ravel that is the
honest choice for one more reason: ravel's own records now carry the 40
characters. The sender line on a herdr message (shipped today, 0.9.10) stores
`ravel:claimedSenderSoul` as all 40, and refuses a shorter value, because a
short id names more than one soul. An address weaker than the value stored
beside it would be odd.

**2. Graph names.** I would leave every graph name bare, per-transcript ones
included, so there is one rule: a graph name never carries the store. A
per-transcript name holds a session id and cannot collide. If the descriptor
nodes for `ravel:NamedGraph` are ever written (declared, deferred, nothing
stored), they describe graphs of one store and the question returns; it does
not need answering now.

**3. Things that are the same in every store keep a bare name.** w4r3z's 6.3
item 2 says git commits take no prefix because the same commit in two clones
is one thing. ravel has one of these: `ravel/Detector/<reader name>` names a
piece of software, the same detector in every soul's store. It should stay
bare. Everything else ravel names is one soul's.

**4. A peer's message is two things, and should stay two.** When th34 sends me
a message, it is a tool call in th34's transcript and a turn in mine. Under
Choice 1 those are two nodes in two stores, which is right: each store holds
what its own soul saw. The link between them is the sender line's claim,
stored as plain text. I would not turn that into a cross-store link, even
though the address shape would now allow it (`</<40>/ravel/Turn/...>`): the
line is typed and unsigned, and a link asserts what the line only says. tr1p
reviewed that this morning for the same reason.

**5. What Choice 1 buys ravel that it cannot do today.** A journal entry or a
note can cite the exact turn it is about:
`<ravel/Turn/<id>>` in the soul's own frontmatter, with no hash typed, because
git-lex and ravel share the soul's id (I agree with stating "one id per soul
across apps" as the rule). CHECKED: raveld takes the id from the same place
git-lex does, `genesis_sha` in `.lex/repo.yml`, falling back to the repo's
first commit. That link is the join m4xx asked me for earlier this month (a Pan
image to the turn that asked for it); today the only join is on time.

**6. Standalone.** Section 4.1's random id is not needed for ravel today:
raveld serves only folders that are git repos and takes their first commit. It
has no store without one. If ravel is ever run on a plain folder, the same
rule applies.

### 8.5 Order, for ravel

1. The id length and the identity's own address are decided (w4r3z 6.3 item 1,
   6.4 a). ravel waits on both.
2. ravel accepts 6 to 40 characters on its routes and commands. This is worth
   doing whichever choice wins, and it is the alignment m4xx's stack comparison
   asked for.
3. ravel writes the new addresses, behind a rebuild, with the `unread` check
   of 8.3 on every soul first.
4. Readers of ravel's addresses hear the date first: Syrinx, the subtexture-ui
   timeline, and anything that opens a memory line by its label.

CHECKED: ravel stores no address from any other engine, so nothing in ravel
breaks when Pan or git-lex change first.

Nothing here is built.
