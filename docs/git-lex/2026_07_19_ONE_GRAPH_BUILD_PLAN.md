# One-Graph — Actionable Build Plan

**Date:** 2026-07-19 (Day 53)
**Author:** W4R3Z
**Status:** ✅ EXECUTED 2026-07-20→21 (Parts 0–6 complete; see
`2026_07_21_ONE_GRAPH_AS_SHIPPED.md` for what IS). Originally: Synthesizes the spike triage
(`2026_07_19_ONE_GRAPH_SPIKE_BUG_TRIAGE.md`), the git2-namespace switchover, and
the ontology-vs-emitted-vocab audit into one ordered build list.

**Companion docs:** `…_ONE_GRAPH_SPIKE_BUG_TRIAGE.md` (the bug detail),
`2026_07_19_ONE_GRAPH_SESSION_STATE.md` (the verified model + open questions).

**Ground rules baked into this plan (Rob's, from the session):**
- The ontology is the source of truth. Every predicate the code emits MUST be
  declared. No emitting undeclared vocab.
- No picking names for stored data / properties. Wherever a NAME is needed
  (predicates, reifier IRI shape, class names) it is flagged **[ROB-NAME]** — the
  plan proposes, Rob decides, then it bakes.
- Don't hide malformed data behind clean output; drops must be measured, not
  silently swallowed.
- **[ROB 2026-07-20] Kit-independence:** this is PURE git-lex. `soul` is a kit
  layered ON TOP; base git-lex must function completely without it. Anything
  `soul:`-flavored in core code is suspect — call it out.
- **[ROB 2026-07-20] v1.0 framing:** this is the last big structural push before
  open-sourcing. Everything VERY clear, VERY understandable, VERY well
  documented; no cruft. The spike is NOT conclusive — it showed "this could
  work," nothing more; everything gets rebuilt deliberately.

---

## Part 0 — What the one graph emits today (the audit that drives Part 1)

Queried the built one graph for every distinct predicate. Three buckets:

**A. Structural / temporal (from the spike code) — UNDECLARED:**
- `rdf:reifies` (W3C, fine, no action)
- `git-lex:assertedIn`  — **NOT declared** in kit-base. [ROB-NAME]
- `git-lex:retractedIn` — **NOT declared** in kit-base. [ROB-NAME]
- the reifier IRI itself: `soul:reifier/<hash16>` — placeholder shape. [ROB-NAME]

**B. Frontmatter/content vocab (`git-lex/fm/*`, `git-lex/md/*`) — open by design
[corrected 2026-07-20]:**
- `fm.ttl` declares zero per-key properties **on purpose** — it documents itself
  as the open namespace for user-authored frontmatter keys, each predicate derived
  at sync time (the firewall keeping user keys out of curated `git-lex:` vocab).
  Not a defect; namespace-level governance. (~40 `fm/*` predicates in this repo,
  all legitimate under that ruling.)
- `md/linksTo` + `md.externalLink` are produced by git-lex's own extractor — see
  Part 1.2 for their placement question.

**C. Kit vocab (`ontology/kit/<kit>/*`) — partially declared, MUCH is drift:**
- Real kit props: `soul/soulDay`, `soul/emojimood`, `solo/notes`, `copia/beingId`,
  `squad/author`, etc. — these SHOULD map to declared kit ontology props.
- DRIFT / junk emitted right now (must not survive cleanup):
  - `fm/@<filename>` predicates (e.g. `fm/@SOUL.md`, `fm/@Soul/Journal/…`) — the
    retired `.md.spo` body-extract format. ~40 of these. (Triage BUG 3.)
  - Cased duplicates: `solo/contact_type` AND `solo/contactType`,
    `solo/research_status` AND `solo/researchStatus` — same field, two predicates,
    from the lowercase→Capital prefix migration.
  - `kit/@README/md` — malformed, same @filename family.

**Takeaway:** the one graph currently emits a LOT of undeclared and drifted vocab.
The ontology work in Part 1 is not "add 2 temporal props" — it's "declare the
temporal vocab AND reconcile the frontmatter/content vocab AND stop emitting the
junk families."

---

## Part 1 — Ontology (source of truth) — declare everything the one graph emits

**Do this FIRST. Nothing emits until it's declared.**

1. **Declare the temporal vocabulary. ✅ DONE — AUTHORED (kit-base `9e6f4bf`,
   git-lex.ttl v0.5, tr1p + Rob, 2026-07-21).** Final contract:
   - Class = **`git-lex:SpoEvent`** — ONE class, both directions (Rob ruled:
     half the instances are retractions; the class names the EVENT).
   - Properties = `git-lex:assertedIn` / `git-lex:retractedIn` (names final),
     domain SpoEvent, range `git2:Commit`.
   - Event IRI derived from triple + commit + direction. XOR contract is prose
     in the ttl; enforcement = the emitter's integrity checks (Part 4.5) — NO
     shipped SHACL shape (SpoEvents are machine-derived; the save-time gate
     never sees them). Wire the shape into the Part-4.5 verify.
   - Emitter note (in the ttl): Turtle 1.2 `{| |}` ASSERTS as it annotates —
     unusable for retractions; bare-reifier form uniformly, both directions.
   - Multivalue contract is IN the class comment: multivalued frontmatter =
     SET of independent facts, diffed as RESOLVED sets per commit.
   - Graph-typing class **RULED + AUTHORED [kit-base `4b53902`, v0.7]:
     `git-lex:LexHistoryGraph ⊑ git-lex:NamedGraph`** — "the one graph: a
     repo's statement history … base facts alongside the SpoEvents; 'now' is
     a view derived from it." Lex- prefix disambiguates from the retired
     legacy history graph (which let it land early instead of waiting for the
     rebuild wave). No graphContents property (Rob rejected). Instance slug +
     IRI shape still Part-3 naming (class-in-path vs stay under /NamedGraph/
     dual-typed — the Repo precedent went dual-typed).
   - **SEAM RULED [ROB 2026-07-21, kit-base `2ef6928`]: ONE graph, Option B.**
     Base facts asserted standalone ALONGSIDE their SpoEvents in the single
     one graph (the verified 7496-quad spike shape). **THE NOW GRAPH DIES
     as a separately-maintained first-class graph** — "now" is a VIEW: a
     query, or a materialized graph, of the latest unretracted assertions,
     derived from the one graph (either implementation allowed). Verified the
     amended ttl sentence directly; **Rob confirmed the view ruling DIRECT
     2026-07-21.** Rob's frame: git's own architecture — history is the
     substance, the present is a checkout.
   - **DISTINCTION Rob pinned (2026-07-21) so old confusion doesn't return:
     `git lex query` is a SEPARATE mechanism that does not use oxigraph at
     all** — it derives git info as RDF on demand (fresh in-memory derivation
     per call, verified in `cmd_query`: `generate_git_nquads` +
     `generate_frontmatter_nquads`, no persisted store read). The
     now-graph-dies ruling governs the PERSISTED store product only. Three
     lanes, kept separate: (1) `git lex query` = git→RDF passthrough, no
     store; (2) the one graph = persisted one graph, built at sync; (3) "now" =
     a view OF THE ONE GRAPH (SPARQL or materialized). The now-VIEW is not
     `git lex query` and neither replaces the other. Part 5's now-graph
     removal must not touch the query passthrough (shared producer functions
     get re-scoped consciously — BUG 4's shared-emitter caveat applies).
     **AMENDED [Rob, via tr1p-confirmed ttl amendment 2026-07-21]: the
     "now graph dies" ruling is scoped to THE STORE. The direct path's
     DISPOSITION — whether `git lex query` survives v1.0 and what it emits
     in the new world — is an OPEN ruling. Shared implementation (one
     producer) is settled; do not assume the path's fate in the build.
     [ROB-DECISION]**
   - **GRAPH IRI RULED [ROB 2026-07-21]:
     `https://repolex.ai/git-lex/LexHistoryGraph`** — bare singleton,
     class-in-path, NO tail, no trailing slash. Same IRI in every git-lex
     repo, so canned/kit-shipped/documented queries work verbatim everywhere
     (the genesisSha-tail variant was considered and BACKED OUT — it would
     force per-repo query rewrites or a discovery preamble on every query;
     which-repo provenance is already a FACT on the Repo node, one join away).
     Instance dual-typed in the default graph for zero-knowledge discovery:
     `a git-lex:LexHistoryGraph, git-lex:NamedGraph` (store does no
     inference). Class authored at kit-base `4b53902` (v0.7). The old
     `NamedGraph/one` placeholder retires when Part 3 emits the real graph.
   Original step (superseded):
   - `assertedIn`  : ObjectProperty, domain = the reifier, range = `git2:Commit`
     (see Part 2 for the git→git2 range decision).
   - `retractedIn` : same shape.
   - PENDING Rob confirm: adopt the names `assertedIn`/`retractedIn` as-is
     (they were W4R3Z placeholders). [ROB-NAME]
   - **[ROB-RULED 2026-07-20]: the event node is NOT a "reifier" (mechanism
     word) — it is a first-class Thing with a class (working label:
     `SpoAssertion`).** Named IRI (no blank nodes — Rob dislikes them, and the
     dup/ASK demo settled it), typed. IRI shape follows the EXISTING Rob-ruled
     universal law (instance IRI = t-box IRI minus `ontology/`, trip's
     namespace-pattern doc — same law as `git/Commit/<sha>`):
     class `https://repolex.ai/ontology/git-lex/SpoAssertion` →
     instance `https://repolex.ai/git-lex/SpoAssertion/<id>`. (NOT
     "resource/…" — that segment never existed; it was W4R3Z shorthand from
     the internal `resource_uri` fn name, corrected 2026-07-20.) The id tail =
     the Thing's composite identity (triple + commit + direction), encoded —
     not an arbitrary label — nothing here is invented, only derived.
     Unexpected duplicate events = LOUD FAIL, never silent dedup.
   - PENDING Rob: (a) bake `SpoAssertion` as the class name or rename;
     (b) does ONE class cover both directions (asserted + retracted events),
     or does the "Assertion" name imply a separate class for retraction
     events? [ROB-NAME]

2. **~~Reconcile the frontmatter/content vocab~~ RESOLVED [ROB-RULED 2026-07-20]:
   `fm:` is the intentionally OPEN namespace — no per-key declaration.** This was
   never actually a fork: `fm.ttl` itself already documents the design ("This
   file therefore declares NO fixed properties. The vocabulary is the user's,
   grown per-repo from their own frontmatter" — it's the firewall keeping
   arbitrary user keys out of the curated `git-lex:` vocab). The namespace is
   governed at the NAMESPACE level (declared `owl:Ontology`), predicates are
   derived per-key by design. Consequence for Part 4.5 check #1: per-predicate
   declaredness applies to the GOVERNED namespaces (kit ontologies, `git-lex:`,
   `git2:`); `fm:` is exempt as documented open vocabulary. The `fm/@<filename>`
   junk is still caught by check #5 (known-junk families).
   - Small placement item, Rob's call: `md/linksTo` + `md.externalLink` are
     produced by git-lex's OWN extractor (tool vocab, not user frontmatter) —
     declare in `git-lex.ttl`/`md.ttl` alongside the temporal props, or fold
     under the same open ruling. [ROB-DECISION]

3. **Audit kit vocab emission against the declared kit ontologies.** For every
   `kit/<kit>/<prop>` the emitter produces, confirm it's declared in that kit's
   `.ttl`. The dotted-key→predicate resolver currently derives predicates from keys
   without checking the ontology — so drift (cased dupes, retired props) leaks in.
   Output: a list of emitted-but-undeclared kit predicates to either declare or
   stop emitting.

4. **git2 ontology is already authored** (`git2.ttl`, trip) — no new authoring
   needed for the git layer itself. Part 2 is the CODE to emit it.

5. **FINDING (2026-07-20, from Rob's kit-independence rule): the a-box base in
   CORE git-lex is soul-flavored.** `git.rs:53`:
   `const SOUL_RESOURCE_BASE = "https://repolex.ai/soul"` — every instance
   subject base git-lex derives (docs, entities) lives under `…/soul/…`,
   regardless of whether the soul kit is installed. The `Soul/`
   scaffold-root stripping and the "Self node" concept are also in core
   (`git.rs:64-84`), and the base is hardcoded in `resolve.rs:153`,
   `nquad.rs:663,1094`, `main.rs:1158,2569`. Under "git-lex functions
   completely without Soul," the kit-neutral a-box base is a genuine open
   question: what base does a pure git-lex repo derive its Thing IRIs under, and does
   the soul kit then overlay/configure the base?
   **RELAYED-PENDING-ROB (tr1p relay 2026-07-21, NOT yet Rob-direct): git-lex
   is PRIOR to souls — the base tool must not know souls exist. Subject-IRI
   base derives from the installed kit's config at runtime; no-kit repos →
   `git-lex/Document/<path>`.** The direction matches Rob's kit-independence
   rule (Rob-direct), but the specific mechanism (kit-config-derived base +
   the `Document/<path>` fallback shape) needs Rob's direct confirm before it
   bakes. Rebuild alignment item.

---

## Part 2 — git: → git2: switchover (the commit layer the one graph joins to)

Currently the commit layer (`generate_git_nquads`) emits the old command-faithful
`git:` vocab; the `git2.ttl` ontology exists but NO code emits `git2:`. The one
graph joins to `git:Commit` IRIs + `git:authoredDate`. (Triage: "git2 authored,
not implemented.")

0. **[ROB-RULED 2026-07-20]: Changeset GOES AWAY.** It was invented in code with
   no ontology backing; its purpose (surface changes between syncs) is subsumed
   by the one graph — new commits just add new SpoAssertions. Receipts on blast
   radius: the entire Changeset feature is ONE emit block
   (`nquad.rs:288-330`) and **nothing in src/ reads changeset graphs** (zero
   non-emit references) — clean kill. Consequences:
   - The `<NamedGraph/changeset/<sha>>` graphs + `git:changed`/`git:Changeset`
     vocab are not carried into the git2 emitter (scope below shrinks).
   - The "document-creation event" finding in the triage RESOLVES by
     definition: a doc's lifecycle IS its one-graph record — creation = the
     commit its first facts (incl. `rdf:type`) were asserted, deletion = the
     commit all its facts were retracted, rename = correctly a no-op (stable
     Thing IRI). No separate file-lifecycle layer.
   - What survives from the old purpose: **tracking the last commit the graph
     was updated to** (the incremental marker, Part 3.4) — Rob confirmed this
     is needed; it must be ontology-declared this time. [ROB-NAME]
1. **Reimplement `generate_git_nquads()` to read via the git2 LIBRARY and emit
   `git2:` per `git2.ttl`.** Scope after the Changeset ruling: Commit/Signature/
   refs (Branch/Tag) — the layer the one graph joins to. NOT DiffDelta/Changeset
   persistence. Open: git2.ttl declares DiffDelta/BlameHunk/IndexEntry — leave
   declared-but-unemitted, or trim the ontology to what's emitted? [ROB-DECISION]
   This replaces the shell-out-to-git-commands approach with library reads.
   **✅ BUILT + CUT OVER 2026-07-21 (branch commits `515ce4f` + `9d60acf`).**
   All four call sites swapped, `generate_git_nquads` deleted, 142 tests green
   incl. CLI-parity/structure/declared-vocab-only guardrails; verified
   end-to-end on the soul-repo copy (SpoEvent → git2:Commit join via
   git2:author→git2:when). Killed with it (Rob-ruled, consumer-less,
   receipts checked): Changesets, blame strings, git:language, git:Actor.
   **PART 2 COMPLETE (2026-07-21, branch `b35b998`).** Repo node RULED +
   BUILT: `git-lex:Repo ⊑ git2:Repository` (git-lex.ttl v0.6, kit-base
   `0bf10d7`), node dual-typed at `git2/Repository/<genesisSha>`, one
   property per repo.yml key (camelCase; lists one-triple-per-value;
   `first_commit` ignored — it IS the computed genesisSha; unknown keys
   warned loudly, never emitted undeclared). Signature IRI ruled final:
   `Signature/<full-40-sha>-<role>`. Time = seconds + offsetMinutes +
   xsdDateTimeDerived (git2:when retired). All verified on the soul-repo
   copy; 142 tests green.
   NOTE for Part 3 naming round: SpoEvent id currently truncates its
   content-hash to 16 hex (spike-era); rule the id length explicitly
   alongside slug + ordinal (no-truncation principle may reach it). [ROB-NAME]
   - **[ROB-RULED 2026-07-21] `git2:when`:** emit BOTH — the raw git2 values
     (seconds + offset_minutes) AND the converted `xsd:dateTime`, all declared
     in git2.ttl with the derived value CLEARLY MARKED as derived in the
     ontology. (tr1p authors the ttl addition, routed through Rob.)
   - **[ROB-RULED 2026-07-21] Signature:** use git2's exact class structure —
     per-commit `git2:Signature` records, faithful to the library. NO invented
     shared person-node; if an authors rollup is ever wanted, it's a derived
     view/graph created later. The old email-deduped `git:Actor` dies with
     `git:`. Signature instance id derives from its identity: owning commit +
     role (author|committer) — pending light confirm on that derived shape.
   - **[ROB-RULED 2026-07-21] git2.ttl trim rule:** declared-but-unemitted
     classes STAY if they are legit git2 library types (DiffDelta, BlameHunk,
     IndexEntry are — keep). Anything that does NOT match the git2 library AND
     is unused gets removed. Note: `Changeset` was NEVER a git2 type — it was
     invented in code (old `git:` vocab); already ruled dead.
2. **Point the one graph's `assertedIn`/`retractedIn` at `git2:Commit` IRIs**
   (was `git:Commit`). One-line target change in the annotation emitter once the
   commit IRIs move to git2.
3. **The performance decision (Rob raised it):** persist the git2 commit layer INTO
   oxigraph (via sync) instead of regenerating it fresh from git on every
   `git lex query`. This is what makes the one-graph↔commit JOIN a single in-store
   SPARQL query rather than a per-query git passthrough. Decide: does sync own the
   commit-layer build, and does query read the persisted copy? [ROB-DECISION]

---

## Part 3 — Build the one graph FOR REAL (wire into sync, not a spike command)

**✅ PART 3 CORE COMPLETE (2026-07-21, branch `d1612f4`).** Sync now builds
`<https://repolex.ai/git-lex/LexHistoryGraph>`: incremental append (resume =
MAX git2:ordinalDerived in the previous commits graph — no marker, the data
is the marker), LOUD full rebuild on first build / invalid resume,
persistent + append-only (Phase-1 keep-list), fast-path falls through when
the one graph is absent (migration), discovery dual-typing in the default
graph, structural integrity check every build (one-statement/one-direction,
id collisions fail loud). Verified on the soul-repo copy: full rebuild via
sync (159 commits / 3355 events), incremental append of a real frontmatter
edit (retract+assert pair, correct commits), stale graph families
(changeset/blame/old-one) swept by Phase 1. All naming ruled: graph IRI,
git2:ordinalDerived (ttl v0.3.0), SpoEvent id 16-hex collision-checked.
REMAINING in Part 3 scope: nothing — BUG fixes are Part 4, deletion Part 5,
verify command Part 6.

Today it's `git lex spike-onegraph`, a standalone command that loads the git
layer itself and does a full rebuild each run.

1. **Move one-graph construction into the sync pipeline** so it's produced on
   `git lex save`/`sync`, not a manual command. The spike's `onegraph_walk_engine`
   is the starting point.
2. **Adopt the agreed model shape (Option B), verified this session:**
   - base fact asserted STANDALONE (`s p o .`) so "now" is a plain triple query,
   - PLUS reified event: `<reifier> rdf:reifies <<( s p o )>>` +
     `<reifier> assertedIn|retractedIn <commit>`.
3. **Reifier IRI:** decide the final shape (currently `soul:reifier/<hash16>`,
   content-addressed over `op|commit|s|p|o`). [ROB-NAME]
4. **Incremental build — [ROB-RULED 2026-07-21]: NO stored marker property.**
   The commits graph is persisted into oxigraph at sync and receives EVERY
   walked commit (including no-change commits), so "last commit synced" =
   newest commit in the store — a QUERY over data that already exists, not an
   invented fact. The old `lastHistorySync` marker vocab dies unreplaced.
   Staleness model (Rob): sync → oxigraph (stale between syncs);
   `git lex query` → straight from git, always current regardless of sync
   (verified live 2026-07-21: newest commit served from the working repo in
   one call). Incremental sync = walk commits newer than the store's newest.
5. **Commit ordering — [ROB-RULED 2026-07-21]: (b) materialize a sequence
   number.** Sync already walks `Revwalk TOPOLOGICAL|REVERSE`; stamp each
   commit with a monotonic ordinal as walked; the now-view orders by that,
   never by authoredDate (ties + rebase/amend carry stale dates). DOCUMENT IN
   CODE clearly, including the WHY of the choice (Rob explicit). Needs one
   declared property + name (tr1p, routed through Rob). [ROB-NAME]

---

## Part 4 — Fix the data-correctness bugs (from triage), deliberately

1. **✅ BUG 1 FIXED (2026-07-21, branch `20df3b1`) — resolved-set diffing.**
   Per commit, the full old and new content of every touched sidecar is
   resolved through the real emitter and the RESOLVED TRIPLE SETS are
   diffed — raw .spo lines are never compared. Verified on the copy: 107
   spurious events gone (3355→3248), zero same-commit retract+assert pairs
   graph-wide, pure moves and prefix recases churn nothing, IRI-changing
   moves produce the honest old-Thing-ends/new-Thing-begins record. Also
   landed the BUG 4 accounting foundation (lines-in / dropped-by-resolver
   counted per walk: 5419 in / 31 dropped on the full W4R3Z history).
   Original statement:
   **BUG 1 — rename / raw-line-vs-resolved-triple no-op churn.** A `.spo` edit that
   changes a raw line but resolves to the SAME triple (e.g. `soul.friend.` →
   `soul.Friend.` prefix recase) currently emits a retract + assert of identical
   resolved triples. Fix: diff RESOLVED triples, not raw `.spo` lines, so a
   no-op-after-resolution produces no event. (This is the corrected, narrowed
   BUG 1 — NOT a Thing-identity/person problem; that framing was retracted.)
   - **Decision:** confirm "diff resolved triples" is the chosen rename→event
     model. [ROB-DECISION]
2. **✅ BUG 2 FIXED (2026-07-21, branch `469b8b8`) — real root cause was NOT
   time-dependence.** The trace found a cross-kit property-name collision:
   soul:source (Datatype, prose citation) vs copia:source (ObjectProperty,
   Moment lineage edge), pooled by BARE NAME in the lookup tables
   (last-writer-wins — the code's own comment said to document that contract
   before introducing a collision; copia:source v0.15 introduced it). soul
   prose was comma-split + slug-resolved into fragments/garbage IRIs in the
   now view; the one graph's single literal was the CORRECT side. FIX
   (Rob-ruled: kit+class scoping): tables key {kit}/{Class}/{prop}; all four
   builders + every lookup site qualified; used-on-undeclared-class = plain
   literal + LOUD warn when behavior-affecting. Verified on the copy:
   soul:source intact single literal, one-graph stream byte-stable (2992),
   innerworld/copia beingStatus collision also neutralized. The remedies
   proposed below (time-pinning / excluding link facts) are MOOT — wrong
   diagnosis. Test gap: positive object-prop resolution path uncovered (no
   current data reaches it) — closes with Part 4.5.
   Original statement:
   **BUG 2 — wikilink/slug objects resolve differently at walk-time vs now.** The
   object of a `linksTo`/`source` slug can resolve to different IRIs depending on
   the file index at resolution time. Decide: pin wikilink resolution to the
   commit being walked, or exclude ambient-link facts from the temporal graph.
   [ROB-DECISION] (Still a hypothesis — trace the exact resolver branch first.)
3. **✅ BUG 3 FIXED (2026-07-21, branch `9a497be`).** `src/legacy_spo.rs` —
   quarantined DEPRECATED shim exactly as ruled; walker skips retired
   `@filename` lines counted, never silently. Copy rebuild: ZERO junk
   predicates in the graph (was ~40 families), 256 junk events gone
   (3248→2992). Itemized drop accounting live (walker-side; shared emitter
   untouched): 5419 lines read → 458 retired-body-extract, 31 empty-object,
   0 malformed-shape, 0 resolver-other. PENDING Rob (BUG 4): which reasons
   hard-fail vs warn, over these real numbers.
   Original ruling:
   **BUG 3 — junk `@filename` predicates. [ROB-RULED 2026-07-21]: walker-side
   validation, and the retired-format rejection is a QUARANTINED LEGACY SHIM.**
   - A validation layer rejects malformed `.spo` lines from git history
     (counted in the completeness accounting, never silent).
   - Rob's broader point, adopted: validation is TWO-SIDED — rules for what
     may be WRITTEN INTO `.spo` going forward, and rules for what is a valid
     spo COMING OUT of history. The write-side prevents the next generation
     of this bug.
   - The retired-`@filename`-format skip specifically is an IMPLEMENTATION
     DETAIL of our squad's own history (~10 repos in existence will ever hit
     it; new users never will). It must be clearly demarcated in code as
     DEPRECATED legacy-history handling, isolated (own module/fn with a
     banner comment), and eventually removed from the codebase.
4. **BUG 4 — malformed `.spo` lines dropped with no accounting.** Add a
   completeness accounting to the build: lines-in / facts-out / dropped-by-reason
   (the 6 drop paths). Decide which silent drops become loud, and whether the
   casing-mismatch type-skip should hard-fail or auto-correct. NOTE: these drop
   paths are in the SHARED emitter `emit_spo_line_nquads`, so changes here also
   affect the now-graph builder and `git lex query` — scope the change
   consciously.

---

## Part 5 — Remove the superseded code (history-graph + sync-graph)

**✅ COMPLETE (2026-07-21, branch `191a773`): −1,263 lines, +38.** Everything
listed below is deleted: the history subsystem (walker, annotation, spo:
vocab, marker, HistoryVerify), the sync/<sha> delta builder (git:Annotation),
and the now-graph STORE LOAD (extraction still runs — sidecars are the one
graph's source; the derived now-view text is discarded pending the direct
query path's disposition). Fast path re-anchored to HEAD-in-commits-graph.
Keep-list = one graph + repo-ontology; the Phase-1 sweep removes all retired
graph families from pre-cutover stores automatically. Copy verified: store =
exactly 6 graphs, fossils gone, cased-dupe finding vanished with the sync
graphs, base==derived parity held through an incremental append. The
history-verify INTENT is carried by verify check 3d (structural, on-demand,
stronger: exact parity, not sampled diff).

Not in use (history OFF by default; nothing consumes either). The one graph
replaces them. Delete:
- `sync_history_phase`, `build_history_on_sync` + `.lex/repo.yml` switch,
  `HistoryVerify`/`cmd_history_verify`.
- `history_walk_engine`, `history_annotation`, `spo:addedIn/removedIn/inFile`
  emission, `lastHistorySync` marker.
- `/sync/<sha>` delta builder + `git:Annotation` emission + the special-casing of
  `NamedGraph/sync/` in the sync loop.
- the `ontology/spo/*` undeclared vocab (9 src refs).

**Carry over the INTENT of `history-verify`:** rebuild an equivalence check
against the one graph (derived-now == working-tree-now) so we can trust the
temporal layer reconstructs the current state.

Sequencing: Part 3 (one graph built by sync) must land + verify parity BEFORE the
`/sync/<sha>` delta builder is deleted, since that delta is the current
persistent temporal artifact. History path can go anytime (unused).

---

## Part 4.5 — Automated data-quality tests (build EARLY, run routinely)

**✅ BUILT (2026-07-21, branch `e8a7a2f`): `git lex verify`** (command name =
W4R3Z proposal, renameable). Read-only, exit-1-on-failure. Checks 0/1/2/3a-d/
5a-b live; check 4 (completeness accounting) is walk-side and already loud.
Check 3d is new beyond the spec: base layer == derived-now EXACT PARITY —
building it exposed and fixed a real contract defect (base facts were
emitted for both directions and never removed; retracted values lingered as
plain triples; now the base layer is the true materialized now — parity at
1018 facts on the copy). FIRST FULL AUDIT of the W4R3Z copy: 15 undeclared
predicates (git-lex/foldered emitted-undeclared; squad kit vocab unvouched —
kit not in installed set; soul title/tags/day/mood/date/references/
writtenFrom/substrate/soulEmail/resourceUrl emitted-but-undeclared = the
Part-1.3 audit, automated), 1 undeclared class (squad:Brief), 2 fm
cased-dupe families (both living in the DYING sync/ graph — Part 5 erases
them). PENDING Rob: declare-vs-stop-emitting for the 15+1 (routes tr1p);
placement (CLI-only vs also CI/build gate) + hard-fail-vs-warn per check.

**Rob's direction:** stand these up early — having them in place would have caught
the undeclared temporal vocab, the empty `fm.ttl`, and the `@filename` junk
automatically instead of by hand. Not a final-polish step; a guardrail that runs
from the start and on every build.

Concrete checks (each is a query + an assertion, runnable against a built store):
1. **Every predicate is declared in the ontology.** For every distinct predicate
   emitted into the graph, assert it exists as a declared property in some loaded
   `.ttl`. Fail loudly listing any undeclared predicate. (This ONE check catches
   the whole class of bugs we hit: `assertedIn`/`retractedIn`, all `fm/*`, the
   `@filename` junk, cased-dupe kit props.)
2. **Every rdf:type object is a declared class.** Same idea for classes.
3. **Structural integrity of the one graph:** every reifier has exactly one
   `rdf:reifies` + exactly one event (`assertedIn` XOR `retractedIn`); every event
   object is a commit IRI that EXISTS in the commit graph (no dangling join); no
   triple-term appears as a subject.
4. **completeness accounting assertion** (ties to BUG 4): lines-in == facts-out +
   dropped, and dropped is itemized by reason. Fail if anything is dropped
   silently / unaccounted.
5. **No known-junk families:** assert ZERO `fm/@<filename>` predicates and ZERO
   cased-duplicate pairs survive (guards BUG 3 + the migration dupes).

Where they live (decide): a `git lex` verify subcommand, a test suite run in CI,
or both. At minimum they must be runnable on a built store on demand and wired
into the build so a bad build fails LOUD rather than shipping drift. **[ROB-DECISION]**
on placement (CLI vs CI vs test) and on whether an undeclared predicate is a hard
build failure or a warning during migration.

---

## Part 6 — Verify + document

**✅ COMPLETE (2026-07-21).** The verify command shipped as Part 4.5 (`git
lex verify`, incl. the base==derived parity check that carries the old
history-verify intent, stronger). Completeness accounting prints on every
walk. The as-shipped model documentation is
`2026_07_21_ONE_GRAPH_AS_SHIPPED.md` — supersedes the temporal sections of
the 07_17 respec + both 07_18 docs. Companion designs:
`2026_07_21_CURATED_VIEW_DESIGN.md`, `2026_07_21_CONSTRUCTS_FOR_AGENT_RECALL.md`.
**ALL SIX PARTS OF THIS PLAN ARE COMPLETE.** Open rulings tracked in the
as-shipped doc's final section.

1. **One-graph verify command** (the ported `history-verify`): derived-now vs
   working-tree-now, symmetric diff, clean = faithful.
2. **Completeness report** (from Part 4.4): every build prints lines-in/out/dropped.
3. **Update the graph-model spec** (task #41) to describe the one-graph model as
   shipped: the Option-B shape, the temporal vocab, the git2 commit join, the
   removed history/sync graphs.
4. **Re-run the full-history build on a soul-repo COPY** and spot-check known
   lifecycles (e.g. `SOUL.md gitEmail` asserted→retracted; a tag added/removed)
   against git ground truth before touching any live store.

---

## What's specific vs. what needs a Rob ruling (so nothing's lost)

**Specific / ready to build once unblocked:** the git2 emitter reimplementation
(git2.ttl exists), the Option-B one-graph shape (verified), wiring into sync,
the BUG-1 resolved-triple-diff fix, the history/sync-graph deletion, the
completeness accounting, the verify command.

**RULED (2026-07-20):** temporal props live in `git-lex.ttl`, tr1p authors
(names pending confirm); `fm:` is open-by-design, no per-key declaration
(Part 4.5 check #1 exempts it); event node = first-class typed Thing
(working label `SpoAssertion`), class-path IRI per the universal law, no blank
nodes; **Changeset removed entirely** (one graph subsumes it; only the
last-synced-commit marker survives, ontology-declared); kit-independence is a
standing review rule (soul is an overlay; core must run without it).

**Blocked on a Rob ruling [ROB-NAME / ROB-DECISION] — keep the step, don't guess:**
- confirm the names `assertedIn`/`retractedIn`
- bake `SpoAssertion` as the class name; one class for both directions or a
  sibling class for retraction events
- the incremental-marker property name (Part 3.4 / Part 2.0)
- kit-neutral a-box base (the `SOUL_RESOURCE_BASE` finding, Part 1.5)
- git2.ttl: trim declared-but-unemitted classes (DiffDelta/BlameHunk/IndexEntry)
  or leave declared
- `md/linksTo`/`md.externalLink` placement (tool vocab: declare vs open)
- `git2:Signature` node IRI + dedup rule; `git2:when` faithful vs pragmatic
- persist-commit-layer-in-oxigraph vs passthrough (performance)
- commit-ordinal materialization vs authoredDate ordering
- rename→event model (diff resolved triples) confirmation
- wikilink resolution time-pinning (BUG 2)
- `@filename` junk: clean data vs walker-skip (BUG 3)
- which silent drops become loud; casing-mismatch hard-fail vs auto-correct (BUG 4)

**All ontology changes route through Rob, never directly to trip.**
