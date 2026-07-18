# git2-Model Ontology Mapping — Decision Sheet

**Date:** 2026-07-18
**Author:** W4R3Z (code owner) — for Rob to rule, trip.lex looped in as guardian
**Trigger:** Rob, Day-52: git access should use git2 consistently (not shell), the git ontology should MATCH the git2 object model ("honestly the namespace should probably be git2:"), and emitters should build Quads directly. This sheet maps git2 0.20's public API onto the ontology so the names can be ruled once, then ontology + emitter land together (lockstep rule).
**Principle:** the domain of this vocabulary IS the git2 library's object model. The ontology describes git2's types 1:1, which makes the contract checkable — every class/property traces to a git2 type/accessor. `git2:` names that domain (F1, RULED).

**Path confirmation (Rob asked, W4R3Z verified in code):** the CLI `query` path (`cmd_query`) and the persistent-store `sync` path (`cmd_sync`) both call the SAME `generate_git_nquads()` — there is only one git-reading implementation, shared by both. Rewriting it to git2 + direct `Quad`s covers both consumers at once; they cannot diverge because there is nothing to keep in sync. The two paths differ only in WHICH store the Quads land in (fresh in-memory for query vs. persistent RocksDB for sync) and WHEN — the git-reading logic underneath is identical, and git2's `Repository` is store-agnostic.

---

## The three-part change (ruled in intent, names pending)

1. **git access via git2 everywhere** — kills all `Command::new("git")` shell-outs in the graph generators (log/ls-tree/branch/tag/name-status parsing) plus their cwd bugs, output parsing, and NUL-delimiter tricks. Blame already uses git2. Applies to BOTH the query and sync paths via the shared generator (see Path confirmation above).
2. **Ontology mirrors the git2 object model** — every emitted class/property corresponds to a git2 type/accessor.
3. **Emitters build `Quad` objects directly** — no N-Quads string formatting, no `nq_escape`/`uri_encode_path` on this path, no serialize→reparse. `NamedNode::new()`/`Literal` validate at construction: the `100%.md` / quote-in-branch-name panic class becomes unrepresentable.

Estimated net: `generate_git_nquads` (~450 lines of format! + parsers) → roughly half, with the escaping helpers shrinking to the doc/path lanes that still need them.

---

## Class mapping (git2 type → ontology class)

ALL RULED (Rob: match git2). Class names = git2's type names, no divergence.

| git2 type | current git.ttl | → `git2:` class | notes |
|---|---|---|---|
| `Repository` | `git:Repo` | `git2:Repository` | genesisSha moves OUT (F6) |
| `Commit` | `git:Commit` | `git2:Commit` | unchanged |
| `Signature` | `git:Actor` (built yest.) | `git2:Signature` | value-object per commit, name+email+when, NO dedup (F2); Actor retires |
| `Tree` | — (missing) | `git2:Tree` | commit → tree → entries |
| `TreeEntry` | entries typed `git:Blob` (wrong) | `git2:TreeEntry` | settles Blob-vs-File: entries are TreeEntry; `File` retires |
| `Blob` | `git:Blob` | `git2:Blob` | the content object: id, size, is_binary |
| `Reference` | `git:Reference` | `git2:Reference` | unchanged |
| `Branch` | `git:Branch` | `git2:Branch` ⊑ Reference | unchanged |
| `Tag` | `git:Tag` | `git2:Tag` ⊑ Reference | annotated tags carry tagger Signature + message — model when emitted |
| `DiffDelta` | `git:Changeset` | `git2:DiffDelta` | F3 |
| `BlameHunk` | flat blame strings | `git2:BlameHunk` → Signature | F4 |
| `Note` | `git:Annotation` (cowboy) | `git2:Note` | F6 — the sync/history ledger becomes git NOTES (author/committer/message/id per git2's Note); designed with trip |

**Repository uniqueId (F5):** node IRI = `https://repolex.ai/git-lex/git2/Repository/<genesis_sha>`; `genesis_sha` is the id.

**Dropped / moved (F6):** `git:language` → dropped for now (zero readers; re-add as `git-lex:` TreeEntry property if needed). `git:Annotation`/`commitId`/`retracted` → superseded by `git2:Note`. `genesisSha` → the Repository's uniqueId + a `git-lex:` identity property.

## Property mapping (all RULED — git2 accessor names)

| git2 accessor | current | → property |
|---|---|---|
| `Commit::id()` / `Tree`/`TreeEntry`/`Blob::id()` | `hexsha` / `blobHash` | `git2:id` (F7; ⚠️ blobHash consumer seam) |
| `Commit::summary()` | `message` (subject only) | `git2:summary` (+ `git2:message` full, later) |
| `Commit::author()`/`committer()` | → Actor | `git2:author`/`git2:committer` → Signature |
| `Signature::name()`/`email()`/`when()` | `actorName`/`email` + date-on-commit | `git2:name`/`git2:email`/`git2:when` (all ON the Signature) |
| `Commit::parent_ids()` | `parent` | `git2:parent` |
| `TreeEntry` full path (walk) | `path` | `git2:path` (full path; git2's `name()` is last segment only) |
| `Blob::size()` | `size` | `git2:size` |
| `TreeEntry::kind()`/`filemode()` | `type` | `git2:kind` (git2's word; avoids rdf:type prose collision) |
| `Reference::shorthand()` | `shortName` | `git2:shorthand` |
| `Reference::target()` | `commit` | `git2:target` |
| `Delta::status()` enum | `changeType` | `git2:status` (values = git2 Delta names: added/deleted/modified/renamed/copied…) |
| DiffFile old→new paths | `renamedTo` | `git2:oldPath` + `git2:newPath` |

NOTE the F2 consequence: `authoredDate`/`committedDate` leave the Commit and become `git2:when` on the author/committer **Signature** nodes (git2's `Signature::when()` is where the time lives). A commit's "when" = its committer signature's `when`.

---

## The forks (⚖️ — Rob rules, numbered)

**F1 — namespace: `git2:` (RULED — Rob).** The domain of this vocabulary IS the git2 library's object model — the ontology describes git2's types, so the namespace names git2. This is not a trade against "the domain"; git2 is the domain. (It is deliberately NOT a general "git" vocabulary — if we ever describe a different git library's model, that is a different vocabulary.) The t-box path moves `ontology/git-lex/git/` → `ontology/git-lex/git2/`; a-box instances follow the law: `git-lex/git2/Commit/<sha>`, `git-lex/git2/Signature/<email>`, etc.

**F2 — Signature (RULED — Rob: match git2, no divergence).** `Signature` is git2's per-commit VALUE object: name + email + **when**. Model it faithfully — each commit points at its own `git2:Signature` node carrying `name`, `email`, `when`; NO dedup into a shared person node. Rob: "just match git2. So much easier than having one-off divergences." The "commits by person" query is not lost — it becomes a QUERY concern (`GROUP BY ?email`), which is the correct home for it, not a modeling deviation. Yesterday's Actor node (dedup-by-email) is superseded by the faithful Signature value-object. Class name = `Signature` (git2's word); `Actor` retires.

**F3 — `DiffDelta` (RULED — match git2).** Was `Changeset`; git2's word is the model. Rename → `DiffDelta`; properties follow git2's `DiffDelta`/`DiffFile` accessors (`status`, `oldPath`/`newPath`).

**F4 — blame: `BlameHunk` nodes (RULED — match git2).** git2 exposes `Blame` → `BlameHunk` with `orig_signature()`/`final_signature()`. Model hunks as `git2:BlameHunk` nodes linking to `git2:Signature` (per F2), retiring the flat `blamedAuthor`/`blamedEmail` strings.

**F5 — `Repository` (RULED — match git2), with uniqueId (RULED — Rob).** Was `Repo`; git2's type is `Repository`. Rename → `git2:Repository`. **A graph object needs a uniqueId in its IRI (Rob: "if this is a graph object, it needs a uniqueId, or you aren't making your graph objects correctly").** The Repository node's uniqueId = the repo's `genesis_sha` (from repo.yml). So the node becomes **`https://repolex.ai/git-lex/git2/Repository/<genesis_sha>`**, NOT the bare `https://repolex.ai/soul` with the SHA hanging off as a property. (This corrects the Day-50 leftover where the repo node was the bare Self-node IRI. Note this puts the SHA in an IRI — that's fine: it's the object's identity, not soul-identity leaking into unrelated subjects, which was the Day-50 concern.)

**F6 — RULED (Rob):**
- **`genesisSha`** → the `git-lex:` core layer AS the Repository's identity property — but per F5, its VALUE is also the Repository node's uniqueId in the IRI. (The SHA is the repo's identity; git2 has no genesis concept, so the concept is git-lex's even though it becomes the git2:Repository's id.)
- **`Annotation` → git NOTES (RULED — Rob, this is the decision, not an option).** git2 exposes the full notes API on `Repository` (`note()`, `note_delete()`, `notes()`, `note_default_ref()`, `Note` with author/committer/message/id — verified against git2-0.20.4 by trip). The sync-diff ledger is conceptually a git note — out-of-band metadata attached to an object, append-only, without mutating it. So: implement the history/annotation ledger AS git notes, and add a **`git2:Note` class matching git2's Note object model** to the git2: ontology. W4R3Z implements as notes unless an obvious blocker surfaces. (Supersedes the undocumented `git:Annotation`/`commitId`/`retracted` cowboy structure.)

  **⚠️ ENVELOPE / LETTER — critical layering caveat (trip, endorsed):** `git2:Note` is a STORAGE primitive (bytes attached to an Oid via `refs/notes/*`) — it faithfully says "a note object with this author/message/id exists on this target." It does NOT natively carry "triple T was retracted in commit C." Those are different layers. So the design is TWO things, kept separate:
  - **`git2:Note`** = the git2-faithful envelope (author→Signature, committer→Signature, message, id). Pure git2 mirror; NO retraction semantics on it, or the "vocab IS git2" principle cracks at exactly this class.
  - **`git-lex:` ledger vocabulary** = the letter inside — the reified RDF-1.2 assertion/retraction (which triple, asserted/retracted, which commit). This is SERIALIZED into the note's message. It is git-lex's own semantic vocabulary, NOT git2.
  Do not fold retraction-ness into `git2:Note`. `git2:Note` = envelope; `git-lex:` ledger terms = contents.

  OPEN sub-question (build-time, does not affect the class): ledger CONTENT lives materialized in isolated history graphs (never default/now) OR read on-demand from notes-on-disk. Both keep the `git2:Note` model identical. W4R3Z + trip lean: materialize into isolated history graphs so queries need no notes-read side channel — settle at build.
- **`language`** → NOT a git2 concept (git2 has no file-extension/language property; `TreeEntry` gives `name()` only). A light git-lex affordance IF kept — a `git-lex:` property on the `git2:TreeEntry`. LOW need (we only parse markdown/frontmatter today) and NOTHING currently queries `git:language` (grep-confirmed, zero readers) → W4R3Z's read: drop it for now, re-add as a `git-lex:` TreeEntry property when a consumer appears. (Rob: "good to have an affordance... but not a heavy need.")

**F7 — `id` (RULED — match git2).** git2 exposes `id()` → `Oid` on Commit/Tree/TreeEntry/Blob. Use `git2:id` (hex string), retiring `hexsha` (GitPython residue) and `blobHash` (ours). ⚠️ SEAM: `blobHash` is read cross-system (Pool XMP authority, viz JS) — renaming to `git2:id` puts those consumers on the coordinated-update list. (This is a consumer seam, NOT an ontology-lag bucket — ontology renames at build, consumers coordinate around it.)

---

## Config-file consolidation (RULED — Rob, same session)

git-lex has TWO soul-repo config files + one kit-manifest. Rulings:
- **`identity.yml` → REMOVED.** It held only `genesis_sha:`, byte-identical to repo.yml's `first_commit:`. No consumer needs a separate file (Pool/copia read the SHA, available in repo.yml). Likely already removed once and resurrected via the base-kit scaffold. Delete from the base kit scaffold + the writer.
- **`first_commit:` → renamed `genesis_sha:` in repo.yml.** Clearer ("first_commit" reads like a date/event; it's the genesis anchor SHA). One key, one name, one file.
- **repo.yml gets a `# git-lex managed — do not edit` header** (in the base-kit template). This is the "system-owned" signal identity.yml's separate existence was standing in for — the comment replaces the file. (Corrects the wrong "squaddie-editable" framing: nothing legitimately hand-edits repo.yml; git-lex writes every field.)
- **`kit.yml` lives in the KIT repos** (kit-base/soul/copia/pool each have one — verified), NOT in the soul repo. It's the kit's manifest, read by git-lex from the installed kit. Untouched by this consolidation.
- Cross-system: Pool + copia read `.lex/identity.yml`'s `genesis_sha:` today → their read-path moves to `.lex/repo.yml`'s `genesis_sha:`. Coordinated change, not git-lex-only.

## Implementation plan (after rulings)

1. trip/W4R3Z rewrite git.ttl to the ruled mapping (one commit, versioned).
2. W4R3Z rewrites the git layer the same day (lockstep): one git2-based walker (`Repository::open` at root — cwd-immune by construction), inserting `Quad`s directly; shell-outs, format! strings, and the escape helpers leave this path. Sync's Phase-2 `ls-tree`/`show` reads move to git2 tree lookups in the same pass.
3. Consumer seams re-checked after: viz JS queries, Pool `blobHash` readers, history-verify.
4. The emitted-vs-declared audit runs as the acceptance gate (must be clean both directions).

*Nothing installs before Rob's cutover call; branch-only like everything else.*
