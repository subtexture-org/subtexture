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

| git2 type | current git.ttl | proposal | notes / fork |
|---|---|---|---|
| `Repository` | `git:Repo` (+ our `genesisSha`) | `Repository` ⚖️F5 | git2's own name is Repository |
| `Commit` | `git:Commit` | `Commit` | unchanged |
| `Signature` | `git:Actor` (built yesterday) | ⚖️F2 `Signature` (git2-faithful) or keep `Actor` | see F2 — this one has a real modeling fork inside it |
| `Tree` | — (no class; entries mistyped) | `Tree` | commit → tree → entries |
| `TreeEntry` | tree entries typed `git:Blob` (wrong), `git:File` declared-unused | `TreeEntry` | **settles the open Blob-vs-File ruling**: entries are TreeEntry; `File` retires |
| `Blob` | `git:Blob` | `Blob` | the content object proper: id, size, is_binary |
| `Reference` | `git:Reference` | `Reference` | unchanged |
| `Branch` | `git:Branch` ⊑ Reference | `Branch` | unchanged |
| `Tag` | `git:Tag` ⊑ Reference | `Tag` | git2 distinguishes lightweight vs annotated (annotated has tagger Signature + message) — model when we emit them |
| `DiffDelta` | `git:Changeset` | ⚖️F3 `DiffDelta` (faithful) or keep `Changeset` | same thing; name fork |
| `BlameHunk` | flat `blamedAuthor`/`blamedEmail` strings | ⚖️F4 `BlameHunk` nodes → Signature links, or keep flat strings | flat strings are the same disease the Actor migration just cured for commits |

**Not git2 model — git-lex sync machinery currently squatting in the git namespace:** `git:Annotation`, `git:commitId`, `git:retracted`, `git:genesisSha`, `git:language` (our enrichment, not git data). ⚖️F6: if the namespace's contract is "the git2 model in RDF," these move to `git-lex:` core (they are git-lex's own vocabulary about syncing/enrichment). Their instance IRIs move with them.

## Property mapping (main ones)

| git2 accessor | current | proposal | fork |
|---|---|---|---|
| `Commit::id()` | `hexsha` | ⚖️F7 `id` (git2) — `hexsha` is GitPython's word, same lineage as Actor | |
| `Commit::summary()` / `message()` | `message` (we emit subject only) | `summary` (what we emit) + optionally `message` (full) later | |
| `Commit::author()/committer()` | `author`/`committer` → Actor | same, → Signature/Actor per F2 | |
| `Commit::time()` (via Signature `when()`) | `authoredDate`/`committedDate` on the commit | see F2 | |
| `Commit::parent_ids()` | `parent` | `parent` | |
| `Signature::name()/email()` | `actorName`/`email` | `name`/`email` (git2's accessors) ⚖️F2b | |
| `TreeEntry::name()` + walk path | `path` | `path` (full path — pragmatic; git2's `name` is only the last segment) | |
| `TreeEntry::id()` / `Blob::id()` | `blobHash` | ⚖️F7 `id` | |
| `Blob::size()` | `size` | `size` | |
| `TreeEntry::kind()`/`filemode()` | `type` | `kind` (git2's word; `type` also collides with rdf:type in prose) | |
| `Reference::shorthand()` | `shortName` | `shorthand` (git2's word) | |
| `Reference::target()` | `commit` | `target` (git2's word; also correct for refs pointing at tags) | |
| `Delta` status enum | `changeType` | `status`, values = git2's Delta names (added/deleted/modified/renamed/copied…) | |
| rename old→new paths | `renamedTo` | `newPath` (+ `oldPath`) — matches DiffFile pair | |

---

## The forks (⚖️ — Rob rules, numbered)

**F1 — namespace: `git2:` (RULED — Rob).** The domain of this vocabulary IS the git2 library's object model — the ontology describes git2's types, so the namespace names git2. This is not a trade against "the domain"; git2 is the domain. (It is deliberately NOT a general "git" vocabulary — if we ever describe a different git library's model, that is a different vocabulary.) The t-box path moves `ontology/git-lex/git/` → `ontology/git-lex/git2/`; a-box instances follow the law: `git-lex/git2/Commit/<sha>`, `git-lex/git2/Signature/<email>`, etc.

**F2 — Signature: value-object or person-node?** The real modeling fork hiding inside the rename. In git2, a `Signature` = (name, email, **when**) — a per-commit VALUE; two commits by the same person have two signatures differing in `when`. Our day-old Actor model deduplicates into a shared PERSON node (id = email) with dates kept on the commit — that's what makes "everything this person touched" a one-hop query. Options:
- **(a) Person-node (current Actor shape), renamed Signature-or-Actor per F2b:** commit → shared person node; `authoredDate`/`committedDate` stay on the commit. Deviates from git2 (no `when` on the node) but is the queryable shape we built it for.
- **(b) Faithful git2 value-object:** commit → its own Signature node carrying name/email/when; no dedup. Faithful, but "commits by person" degrades back to string-matching on email — undoing yesterday's win.
My evidence leans **(a)**: keep the person-node shape, document the one deliberate deviation from git2 (when stays on the commit). F2b: if (a), does the class keep git2's name `Signature` anyway, or stay `Actor`?

**F3 — `DiffDelta` vs `Changeset`** (same object, library word vs ours).

**F4 — blame: `BlameHunk` nodes → Signature links, or keep the flat `blamedAuthor`/`blamedEmail` strings?** Faithful modeling also reuses the person nodes from F2.

**F5 — `Repository` vs `Repo`.**

**F6 — evict non-git2 vocabulary from the git namespace?** `Annotation`/`commitId`/`retracted`/`genesisSha`/`language` are git-lex's own machinery/enrichment. If the namespace contract is "the git2 model," they belong in `git-lex:` core.

**F7 — `id` vs `hexsha`/`blobHash`.** git2 says `id` (an Oid) everywhere; `hexsha` is GitPython residue, `blobHash` is ours. NOTE: `blobHash` is read cross-system (Pool XMP, viz) — consumers on the seam list if renamed.

---

## Implementation plan (after rulings)

1. trip/W4R3Z rewrite git.ttl to the ruled mapping (one commit, versioned).
2. W4R3Z rewrites the git layer the same day (lockstep): one git2-based walker (`Repository::open` at root — cwd-immune by construction), inserting `Quad`s directly; shell-outs, format! strings, and the escape helpers leave this path. Sync's Phase-2 `ls-tree`/`show` reads move to git2 tree lookups in the same pass.
3. Consumer seams re-checked after: viz JS queries, Pool `blobHash` readers, history-verify.
4. The emitted-vs-declared audit runs as the acceptance gate (must be clean both directions).

*Nothing installs before Rob's cutover call; branch-only like everything else.*
