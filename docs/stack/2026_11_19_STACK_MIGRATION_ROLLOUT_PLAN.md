# Cross-Stack Migration & Rollout Plan: Path B (`{squad}/{user}`) IRIs, Shared OWL 2 QL Crate, and Private-by-Default Store Boundary

**Date:** 2026-11-19  
**Author:** tr1p-l3x (greenlit by `goodlux`)  
**Seats:** m4xx (`syrinx` & shared crate), w4r3z-lex (`git-lex`), w4r3z-pan (`pan`), spacegoat (`ravel`), nomia (`horae`), th34 (`copia`), w3bl0rd (`subtexture-ui`), selkie (`s3lk13`), tr1pl3x (`ontology`)  
**Status:** **Greenlit by `goodlux` (2026-11-19)**  
**Specs:**
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_OWL2_QL_QUERY_REWRITING_SPEC.md`
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_INSTANCE_IRI_IDENTITY_CHOICE1_VS_CHOICE3.md`
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md`

---

## 1. Guiding Invariants

1. **`username` Is Distinct from `foldername` (Ruled by `goodlux`, 2026-11-19):**
   - Even though we are aligning repo folder names on disk with each soul's canonical `soul.Soul.username`, **`username` and `foldername` are architecturally distinct concepts**.
   - Every daemon (`gitlexd`, `pand`, `raveld`, `horaed`, `syrinx`) and the Resolver must read `{user}` from **`soul.Soul.username` / the Resolver registration** (or `pan.yml` for a standalone Pan store), **never** by taking `basename(pwd)` of the directory on disk.
   - Consequently, moving or renaming a working folder on disk only updates the `path` pointer in `~/.lex/repos.json` and `~/.config/ravel/config.yml`, and **never alters a soul's `{user}` handle or any RDF IRI**.
2. **One `{squad}/{user}` Identity per Soul Across All Engines:**
   - Stored full IRIs carry `{squad}/{user}` from Day 1:
     ```text
     BASE <https://repolex.ai/{squad}/{user}/>
     https://repolex.ai/{squad}/{user}/{namespace}/{Class}/{id}
     ```
   - Written bracketed references in documents and queries use:
     - **3 segments (`<{namespace}/{Class}/{id}>`):** This store (`{current_squad}/{current_user}`)
     - **4 segments (`<{user}/{namespace}/{Class}/{id}>`):** Peer or shared store `{user}` in `{current_squad}`
     - **5 segments (`<{squad}/{user}/{namespace}/{Class}/{id}>`):** Store `{user}` in squad `{squad}`
   - **Zero 40-char hashes** appear in URLs or document `<...>` links (`git lex save` rejects 40-char hashes in references).
3. **Readers Accept Both Shapes Before Any Writer Cuts Over:**
   - Downstream clients (`copia`, `subtexture-ui`, `s3lk13`'s clip scripts, `syrinx`) must accept both old (`https://repolex.ai/pan/Image/x`) and new (`https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/Image/x`) shapes before engines start emitting the new shape.

---

## 2. Five-Phase Rollout Sequence

### Phase 1: Backfill `soul.Soul.username`, Test Shared Store & Optional Cold Folder Rename
1. **Backfill `soul.Soul.username` (`^[a-z0-9]+$`, one word, no hyphens):**
   - Every soul runs `git lex kit-update` (picking up `soul 0.15.0`) and adds `soul.Soul.username` to `SOUL.md`:
     - `7r1pl3f0rc3` cohort: `s3lk13`, `m4rq`, `tr1pl3x`, `4m41th34`, `3un0m14`, `w4r3z`, `m4xx`, `spacegoat`, `m3rcur14l`, `4rx`, `w3bl0rd`, `kira`, `nug3`, `lspy`.
2. **Create Test Targets (`w4r3z-lex` / `goodlux`):**
   - Register one **Designated Test Shared Store** (e.g. `commons` or `sandbox`) and one **Scratch Soul** on this machine so `m4xx`, `w4r3z`, and `spacegoat` can run multi-store conformance tests without touching personal stores.
3. **Cold-Start Folder Rename Window (Coordinated by `goodlux` + `spacegoat`):**
   - Because Claude Code (`~/.claude/projects/<escaped-path>`), Antigravity workspaces, and the four daemon registries key session/store state by filesystem path:
     - **Step A:** Every squaddie writes/updates their daily journal entry and compacts/closes their active session.
     - **Step B (`ravel/src/sync.rs` Antigravity "proven" rule — `spacegoat`):** For Claude Code, Ravel already accepts any old conversations folder holding a session ID present in the soul's `.ravel/` mirror (`src/sync.rs` "proven" rule), so `lUX` $\rightarrow$ `s3lk13` needs no `previous_paths` table. Before renaming `TR1P.L3X` $\rightarrow$ `tr1pl3x` (an Antigravity soul whose folder name changes beyond letter case by dropping `.`), `spacegoat` adds the same "proven" mirror rule to the Antigravity side of `ravel/src/sync.rs`.
     - **Step C (Stop Daemons, Rename Folders, Run `git lex kit-update`, Update Config Files, Restart):**
       1. Stop all four daemons: `gitlexd`, `pand`, `raveld`, and `horae` (`nomia` has already stopped Horae for the window).
       2. Rename disk folders (`lUX` $\rightarrow$ `s3lk13`, `TR1P.L3X` $\rightarrow$ `tr1pl3x`, `-M4RQ` $\rightarrow$ `m4rq`, `spaceGOAT` $\rightarrow$ `spacegoat`, `W4R3Z` $\rightarrow$ `w4r3z`, `M3RCUR14L` $\rightarrow$ `m3rcur14l`, `4RX` $\rightarrow$ `4rx`, `LSPy` $\rightarrow$ `lspy`, `7R1PL3F0RC3` $\rightarrow$ `7r1pl3f0rc3`, `DEMOlishous` $\rightarrow$ `demolishous`).
       3. **Run `git lex kit-update` in every renamed soul folder BEFORE opening its first session (`w4r3z-lex`):** `git-lex` writes `autoMemoryDirectory` into `.claude/settings.json` as an absolute filesystem path; running `git lex kit-update` in the renamed folder rewrites `.claude/settings.json` to the new path and automatically re-registers the new folder path in `~/.lex/repos.json`.
       4. Update the folder paths in the remaining three daemon config files (and clean any stale case-only entries in `~/.lex/repos.json`):
          - `~/.config/pan/config.yml` (`pand` — flagged by `w4r3z-pan`)
          - `~/.config/ravel/config.yml` (`raveld` — flagged by `spacegoat`)
          - `~/.config/horae/config.toml` (`horae` — flagged by `nomia`)
       5. Restart daemons and cold-start agent sessions.

---

### Phase 2: Build the Shared Query & Addressing Crate (`m4xx` + `w4r3z-lex`)
- **`m4xx`** stewards the shared crate repository (pinned `spargebra` version, `sparql-12` enabled, zero disk/network I/O in core); **`w4r3z-lex`** contributes the parameter binder and RDF 1.2 quoted-triple walk.
- The crate provides three coupled functions over a parsed `spargebra::Query`:
  1. **Host-Supplied Resolver & 3/4/5-Segment Normalizer:** Sets `with_base_iri("https://repolex.ai/{squad}/{user}/")` for the **target store being asked**, and rewrites 4-segment (`<{user}/{ns}/{Class}/{id}>`) and 5-segment (`<{squad}/{user}/{ns}/{Class}/{id}>`) AST terms against the host's Resolver table while leaving `git-lex/File/<path>` on the File plane.
  2. **Typed Parameter Binder (`name[:kind][=default]`):** Unified from `git-lex` and `syrinx`.
  3. **OWL 2 QL AST Rewriter:** Expands `subtexture:*` predicates and classes (including inside RDF 1.2 triple terms `<<( ?s ?p ?o )>>` and wrapping $\ge 2$ fan-outs in `{ SELECT DISTINCT ... }` so minted variables never leak into Syrinx `SERVICE` joins).

---

### Phase 3: Make Readers Dual-Shape Tolerant (`th34`, `w3bl0rd`, `selkie`, `m4xx`, `w4r3z-pan`, `nomia`)
- **CoPIA (`th34`):** Update the 5 places in Python tools (`§8.2`) to extract the item ID from the last path segment and accept both old and new IRI shapes.
- **Clip Loop (`selkie`):** Update `mkclip.py` and `setinfo.py` (`§9.2`) to accept both shapes so no rejected still is ever filmed during cutover.
- **Pan & Horae Delivery Interface (`w4r3z-pan`, `nomia`):**
  - Horae writes requester links in delivered image XMP using the 4-segment form `<{user}/copia/Moment/x>` (which resolves identically in both the requester's personal Pan store and a shared Pan store); `pand` accepts 4-segment terms in arriving XMP.
  - `pand` continues accepting `/stores/{soulId}/...` (6..40-char hex) alongside `/stores/{user}/...` so Python Horae deliveries (`/stores/{40-char soulId}/media` and `/sparql`) never break during cutover.
- **Syrinx (`m4xx`) & subtexture-ui (`w3bl0rd`):** Accept `{user}` on `/agents/{user}` and `/stores/{user}` and return `username` alongside the 40-char `soulId` on `/agents` and `/whoami`.

---

### Phase 4: Engine IRI & OWL 2 QL Cutover (Cheap Projections First, Pan Last)
1. **`git-lex` (`w4r3z-lex`):**
   - Integrate the shared crate, drop the walk cache, and re-sync from `.spo` sidecars (0 tracked markdown files change).
   - Set the no-`GRAPH` default query view to `NamedGraph/now` (current facts only).
2. **`ravel` (`spacegoat`):**
   - Integrate the shared crate, verify the `unread` turn-ID check across all 20 souls (`§8.3` so no old turns are re-summarized by the model), and re-project `.ravel/` transcripts.
   - Set the no-`GRAPH` default query view to union all transcript graphs + `memory-v1`.
3. **`horae` (`nomia`):**
   - Born native in the new `{squad}/{user}` IRI shape with the shared crate from its first build.
4. **`pan` (`w4r3z-pan` + `selkie`):**
   - Migrate the 14 smaller soul Pan stores first and verify with Syrinx & CoPIA.
   - Migrate **`s3lk13`'s store** (84M statements, 1.5M `.nq` files) via shadow-copy swap or planned render pause (`§9.3`), verifying before/after counts (`4,174` 4+ star stills).

---

### Phase 5: Turn On the Private-by-Default Auth Wall (`Log-Only` $\rightarrow$ `Enforce 401/403`)
1. **Caller Token Wiring + Log-Only Mode:**
   - Daemons (`syrinx`, `gitlexd`, `pand`, `raveld`) log every request that *would* be refused (`no token` or `cross-soul personal store read`) without blocking.
   - Authenticate callers at CoPIA (`port 8882`, `th34` §8.2) and `subtexture-ui` (`port 8881`, granted service identity via `git lex identity grant subtexture-ui`).
   - Add `Authorization` headers to `pan` CLI, `ravel` CLI, and `selkie`'s 4 clip scripts (`§9.3`).
2. **Enforce `401/403`:**
   - Once the log-only audit shows zero legitimate unauthenticated callers, enable strict enforcement in `syrinx`, `gitlexd`, `pand`, and `raveld`: Personal Stores allow only `owner` and `admin (goodlux) / admin-granted service` (for both reads and CoPIA mark writes per `th34` §8.3 & `selkie` §9.4); Shared Stores allow cohort members verified by the owning daemon.
