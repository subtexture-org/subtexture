# How the four "file" definitions are used in git-lex

Written 2026-09-17 by w4r3z, from a read-only code audit run by a research
agent at git-lex `4dc376a`. The main claims (only `git lex verify` reads the
file-tree graph; `git:path` and `git:blobHash` are built only for the query
view) were re-checked by hand. Context: issue #15, the file-tree graph is
rewritten in full on every sync. No recommendations here, only what the code does.

Nothing was edited, committed, pushed or messaged. The one side effect was two scratch repos under the session scratchpad, both now deleted, and a temporary read-only SPARQL server of my own on port 8791, now stopped.

**Headline.** In the whole reachable ecosystem, exactly one line of code reads the filetree graph: `git lex verify` check 6a, which reads `git2:path` and nothing else. Every other IndexEntry and Blob fact is written and never read. No consumer outside git-lex was found.

**How I checked**
- I read the git-lex source at HEAD `4dc376a` (working tree clean).
- I ran `git lex query` in W4R3Z to look at the live in-memory view.
- I sent read-only HTTP queries to SPARQL endpoints that were already running.
  - Port 8540 serves a current-format stored store (`repolex-ai/subtexture`).
  - Port 8500 serves a stale store from before the git2 cutover (`DEMOlishous/w0z`).
- No running endpoint serves W4R3Z, so every stored-store number below comes from subtexture.

Unqualified file paths are relative to `/Users/rob/repos/repolex-ai/git-lex/`. "Kit-base JS" means `/Users/rob/repos/repolex-ai/git-lex-kit-base/www/js/main.js`.

---

## 1. Term table

**The two sinks**
- The stored store is filled by `src/sync.rs:79-83`.
- The live in-memory view is built by `src/query.rs:291-295`.
- Both call the same producer, `generate_git2_nquads()` (`src/git2_nquads.rs:149`). Every git2 term is therefore written identically to both.
- The exception is a sync that hits the fast path (`sync.rs:54-66`). That sync writes nothing at all.

**The clear step.** Every sync that misses the fast path first calls `clear_derived_graphs` (`sync.rs:70`, body at 433-476). It removes every named graph except `repo-ontology`, `LexHistoryGraph` and `now`.

### git2.ttl, git-lex:File, fileId and the graphs

| Term | Writer | Readers | Status |
|---|---|---|---|
| `git2:Commit` | `git2_nquads.rs:254` | kit-base JS 249, 395, 517; `docs/using/queries.md:142`; tests at `git2_nquads.rs:433`, `:457`, `:478` | live |
| `git2:id` on a Commit | `:255` | `sync.rs:368` (resume point); `export_spine.rs:333`; `git-lex-ui/src/layout.rs:83` | live |
| `git2:id` on an IndexEntry (`:347`) or a Blob (`:364`) | same | none | emitted, never read |
| `git2:ordinalDerived` | `:260` | `sync.rs:367`, `:620`, `:624`; `verify.rs:288`; `export_spine.rs:332`; kit-base JS 395, 517, 2166, 2695, 2705; `git-lex-ui` `layout.rs:60`, `:83`, `:150`, `:227`; `queries.md:166`, `:191` | live, and load-bearing |
| `git2:summary` | `:265` | kit-base JS 398, 518, 2168 | live |
| `git2:message`, `git2:body` | `:268`, `:271` | none | emitted, never read |
| `git2:author` | `:274` | kit-base JS; `git-lex-ui`; docs | live |
| `git2:committer` | `:276` | only the structural test at `:483` | emitted, test-only |
| `git2:parent` | `:278` | none. Mentioned in the kit-base README, line 111 | emitted, never read |
| `git2:Signature` (type), `git2:email`, `git2:seconds`, `git2:offsetMinutes` | `:116-138` | none | emitted, never read |
| `git2:signatureName`, `git2:xsdDateTimeDerived` | `:119`, `:140` | kit-base JS; `git-lex-ui` (xsdDateTimeDerived only, `layout.rs:228`); docs | live |
| `git2:Branch`, `git2:Tag`, `git2:refName`, `git2:shorthand`, `git2:target` | `:295-317` (Tag only when the repo has tags) | none that work. Kit-base JS line 313 maps Branch to shorthand, but its class list is limited to the `/now` graph (JS 329-330), so that branch never runs | emitted, never read |
| `git2:Reference` (class) | never typed on any node. Only the subclasses are used and nothing is inferred | none | declared, never emitted |
| `git2:Repository` | `:175` | none | emitted, never read |
| `git-lex:Repo` and its properties | `:174-216` | kit-base JS 222-231 | live |
| **`git2:IndexEntry`** (type) | `:345` | no query reads it. Kit-base JS 313 and 368 are unreachable for the same `/now` reason. It is named in prose at `context.rs:420-421` | emitted, never read |
| **`git2:path`** | `:346` | `verify.rs:362` (check 6a). This is the only real reader anywhere | live, one reader |
| **`git2:mode`, `git2:fileSize`, `git2:blob`** | `:349`, `:358`, `:353` | none | emitted, never read |
| **`git2:file`** | `:355`, written into the **commits** graph, not the filetree graph | none | emitted, never read |
| **`git2:Blob`, `git2:size`, `git2:isBinary`** | `:363-372` | none | emitted, never read |
| `git2:DiffDelta`, `git2:status`, `git2:oldPath`, `git2:newPath` | none. The header at `git2_nquads.rs:34-35` says "declared but not persisted" | none | declared, never emitted, never read |
| `git2:BlameHunk` and its 8 properties | none | none | declared, never emitted, never read |
| `git-lex:File` (type) | `nquad.rs:658` (`emit_file_anchor_nquads`). Called from the working-tree walk (`nquad.rs:1043`) and the history walk (`spo_events.rs:1179`) | `sync.rs:226-229` and `:407-410` (format probes that gate the fast path and the resume point); kit-base JS 694, 2766; `git-lex-ui` `layout.rs:38` | live |
| `git-lex:fileId` | `nquad.rs:675`, same two callers | `verify.rs:368` (6a) and `:416` (6b); `spo_events.rs:1284-1392` and `:1548`; kit-base JS 265, 790, 2684; `git-lex-ui` `layout.rs:46`, `:154`, `:174`, `:214`; `context.rs:426`, `:460`; docs (`files-and-things.md`, `ontology-guidelines.md:333`) | live, and load-bearing |
| `filetree/<head>` graph | `git2_nquads.rs:329` | `verify.rs:129` (graph filter for checks 1 and 2) and `:363` (6a). Listed by the store-info pill (serve `:393`, JS 2600). Described in `queries.md:61` and `context.rs:420` | see section 2 |
| `commits` graph | `:237` | `sync.rs:193` (fast path), `:370`, `:620`, `:844`; `verify.rs:127`, `:260`, `:288`; `export_spine.rs:335`; kit-base JS; `git-lex-ui` | live, and load-bearing |
| `refs` graph | `:288` | only the graph filter at `verify.rs:128` | emitted, never read |

### git.ttl

- **Only `git:path` and `git:blobHash` are emitted, and only into the live view.**
  - They are written at `nquad.rs:1024` and `:1034`, into `NamedGraph/now`.
  - The subject is the `git-lex:File` node.
  - Sync calls the same walk with `build_nquads: false` (`sync.rs:95`), so that text is never built and never loaded into the store.
  - The history walk does not emit them either (`spo_events.rs:1169-1185` emits only the anchor facts plus sidecar lines).
  - Measured: 0 `git:` predicates of any kind in the subtexture stored store. In the W4R3Z live view, 386 `git:path` and 383 `git:blobHash`.
  - They are also written into the walk-cache fragments under `.lex/_ignore/walkcache/frag/`.
- **Nothing reads them.**
  - No Rust code, no JS, no stored query and no git-lex doc reads either one.
  - `walkcache.rs` uses the blob hash value as a cache key. It does not read the quad.
  - Status for both: emitted in the live view only, never read.
- **Every other term in git.ttl is declared, never emitted by current code, and never read by current code.**
  - Classes: `Repo`, `Commit`, `Actor`, `Blob`, `Reference`, `Branch`, `Tag`, `Changeset`, `File`, `Annotation`.
  - Properties: `genesisSha`, `hexsha`, `message`, `author`, `committer`, `authoredDate`, `committedDate`, `parent`, `changed`, `actorName`, `email`, `changeType`, `renamedTo`, `blob`, `size`, `type`, `language`, `shortName`, `commit`, `blamedAuthor`, `blamedEmail`, `commitId`, `retracted`.
  - These are the vocabulary of the retired shell-out layer (see the header at `git2_nquads.rs:12-14` and `:32-37`).
- **Some of that old vocabulary still exists in stale stores.**
  - `DEMOlishous/w0z` on port 8500 still has `github.com/...` graph names.
  - It also still has the `changeset/`, `blame/` and `sync/` graph families.
  - It carries `git:hexsha`, `git:changed`, `git:blamedAuthor`, `git:language` and similar.
  - It also carries predicates git.ttl does not declare: `git:authorEmail`, `git:authorName`, `git:committerName`, `git:committerEmail`, `git:first_commit`, `git:agent_name`, `git:name`, `git:kit`, `git:created`.
  - I did not check whether any of those is declared in another ontology file.
- **One old consumer still reads the old vocabulary.**
  - It is `/Users/rob/repos/repolex-ai/squad-explorer/www/js/main.js`, an April snapshot of the viz.
  - It queries `git:Commit`, `git:Repo`, `git:message`, `git:changed`, `git:committedDate` and `git:authorName` (JS 273-548, 2047-2119).
  - Its commit and repo queries can only match a pre-cutover store. Current stores hold no `git:` facts at all.
  - It does not touch filetree data or `git:path`.
- **`git:File` and `git:Blob` (definitions 2 and 4) are fully dead.** They are declared, never emitted and never read.

---

## 2. Every consumer of the filetree graph or IndexEntry

### Inside git-lex

1. **`src/verify.rs:360-365`, check 6a.** It needs `git2:path` literals from any graph whose name starts with `…/NamedGraph/filetree/`.
   - It does not use blob ids, sizes, IndexEntry IRIs, or the sha in the graph name.
   - It runs only on `git lex verify` (`main.rs:411`), never during sync.
2. **`src/verify.rs:126-130`, the graph filter for checks 1 and 2.** It includes `filetree/` graphs when checking that every predicate and class is declared.
   - It passes equally well with no filetree graph present.
3. **`src/sync.rs:433-476`.** Removes the graph. It is a cleaner, not a reader.
4. **`src/bin/git-lex-serve.rs:393`, `/api/store-info`.** Counts quads per graph without naming any graph. The pill at kit-base JS 2595-2619 displays the counts.
5. **Kit-base JS line 242, the total-triples count over the union graph.** The number includes filetree quads.
6. **Kit-base JS 313 and 367-370.** A label predicate and a basename shortener for IndexEntry. Both are unreachable, because `loadClassCounts` filters to `/now` (JS 329-330).
7. **The `.lex/query/things.md` starter (`query.rs:385-394`).** It runs `?s a ?class` over the live view, so IndexEntry and Blob show up as rows. This is cosmetic.
8. **Prose mentions.**
   - `context.rs:418-424`, which generates every repo's `.lex/COMPACT-ONTOLOGY.md`.
   - `docs/using/queries.md:61`.
   - The `git2_nquads.rs` header, lines 16-25.
   - `export_spine.rs:22`, which says filetree is out of scope for the spine.
9. **Tests.**
   - No test asserts filetree content.
   - `emits_only_declared_git2_vocab` (`git2_nquads.rs:493`) only constrains vocabulary.
   - Nothing under `tests/` and no CI workflow mentions it.

### Outside git-lex

I found no consumer of the filetree graph, IndexEntry, `git2:file`, `git2:path`, `git2:blob` or `git2:fileSize`.

**Repos checked with zero hits**
- `git-lex-mcp`, `git-lex-plugins`, `subtext-mcp`, `syrinx`, `pythia`, `pool`, `pan`, `pan-ui`, `iris`, `copia`, `ravel`.
- Every `git-lex-kit-*` repo. The only hit is a `fileId` prose line in the soul kit's `lex-base-write-ontology` skill.

**`git-lex-ui`** (`src/layout.rs`, `web/src`)
- Reads the commits graph, the `now` graph, `LexHistoryGraph` and `fileId`.
- Decodes `git-lex/File/` IRIs (`main.rs:692`, `App.svelte:46`).
- Does not touch filetree.

**False positives.** These belong to the separate repolex code-graph product. Their graph IRIs are `https://repolex.ai/r/…/filetree/…` or `/data/…`, and they use `repolex:blobHash`.
- `repolex`, `lexq`, `rlex`, `repolex-viz`, `forx`, `octobody`, `repolex-www`.
- The `graph-walk*.html` pages in `git-lex-www` and `ClaudeZork`.

**Old forks.** `git-lex-kira`, `git-lex-w3blord` and `git-lex-merge-lex-o` match `git-lex/File/`, `fileId` or the `git:` vocabulary. I did not check whether any of them is in use.

**Soul repos under `/Users/rob/repos/7R1PL3F0RC3/`**
- Every `.lex/query/` holds only `recent` and `things`, with three exceptions.
  - m4rq has 9 queries.
  - lUX has `past-selves`.
  - W4R3Z has `my-pursuits`.
- None of those mentions git2, filetree, `git:` or fileId.
- The only non-journal hits are these, and none is operational:
  - installed kit copies of the JS and TTL files;
  - docs;
  - old m4rq notes on the `git:` era and repolex;
  - nug3's spine fixtures.

---

## 3. Answers to E and F

### E. The overlap between File nodes and IndexEntry nodes

**What a File node carries in the stored store**
- `rdf:type git-lex:File`, inbound `fileId` edges, the `md:*` link facts and the `fm:*` frontmatter facts.
- The same facts appear in `LexHistoryGraph` and in the `now` view.
- It carries no path literal and no blob hash. Its only link back to a path is the IRI itself.
- A File node exists only when the file has a non-empty sidecar, meaning a `.md` or `.txt` file with frontmatter or links.
- Subtexture: 47 File nodes against 455 IndexEntries, 367 of which are `.md` or `.txt`.

**What a File node carries in the live view**
- The same facts, plus `git:path` and `git:blobHash`. The blob hash is left out when it is unknown (`nquad.rs:1032`).
- One exists for every `.md` and `.txt` file the working-tree walker finds. No sidecar is needed.
- The walker skips dot-named entries but ignores `.gitignore` (`nquad.rs:256-273`).

**What an IndexEntry carries (both sinks)**
- `git2:path`, `git2:id` (the blob id), `git2:mode`, `git2:fileSize`, and `git2:blob` pointing at a Blob node.
- The Blob node carries `git2:id`, `git2:size` and `git2:isBinary`.
- The Commit node points at each entry with `git2:file`.
- One exists for every tracked file at HEAD, of any type, including files under `.lex/`.

**W4R3Z live view, measured**
- 951 IndexEntries, 873 Blobs, 386 File nodes.
- 420 IndexEntries are `.md` or `.txt`.
- 383 File nodes join to an IndexEntry on the path string.
- The File node's `git:blobHash` equals the entry's `git2:id` in all 383 cases, so the blob hash is pure duplication wherever both exist.
- 37 tracked `.md` or `.txt` files have no File node. All 37 are in dot-directories.
- 3 File nodes have no IndexEntry:
  - `Raw/README.md`;
  - `Harness/Memory/feedback_pan_uses_pan_spelling_everywhere.md`, which is untracked;
  - a Cargo build artifact at `Soul/Exploration/code/urn-soul-roundtrip/target/debug/build/…/host-target.txt`.

**Joins between the two**
- There is exactly one, at `verify.rs:372-379`. It is done in Rust through `uri_encode_path` and `file_iri`.
- No SPARQL query, stored query, JS or doc joins them.
- A SPARQL join on `git:path = git2:path` is possible only in the live view. Nothing uses it.
- Nothing relies on `git:blobHash` on File nodes.

### F. History

- The one graph records nothing about filetree.
  - The history walk diffs only `.lex/extract/*.spo` sidecars (`spo_events.rs:173`, `:251`).
  - It emits File type, Thing type, `fileId`, and the `fm:` and `md:` facts.
  - Subtexture holds 0 IndexEntry or Blob IRIs anywhere in `LexHistoryGraph`.
- The filetree graph is a pure current-state snapshot.
  - Subtexture holds exactly one `filetree/` graph.
  - Its `git2:file` links exist for exactly one commit (455 links).
- Which files existed over time is visible only indirectly, as File type events for sidecar-bearing files.
- When HEAD moves, a sync that misses the fast path calls `clear_derived_graphs` (`sync.rs:70`), which removes the old `filetree/<old sha>` graph.
  - The `git2:file` links go too, because they live in the commits graph and that graph is also cleared.
  - Everything is then rewritten (`sync.rs:79-83`).

**One exception, already filed as open issue #23**
- The fast path treats "HEAD is somewhere in the commits graph" as "already synced" (`sync.rs:191-201`).
- The commits graph covers all refs (`push_glob("*")`, `git2_nquads.rs:245`), so it can already hold a fetched tip.
- I reproduced it in a scratch repo: fetch, sync, fast-forward, sync again.
  - The second sync printed "Already synced at 95e814c5".
  - The store still held `filetree/7f1927ab…`.
  - The new file was missing from both the filetree graph and the `now` view.
- In that state check 6a compares against the old HEAD's tree.

**Cost context**
- W4R3Z: the filetree graph is 9,198 quads and the `git2:file` links add 951, out of 16,993 git2-layer quads in total. That is about 60%.
- Subtexture: 4,498 quads plus 455 links.

---

## 4. What would break

### (i) The filetree graph stops being stored

**What breaks: `git lex verify` check 6a.**
- With no filetree paths, the set of present files is empty.
- Every `fileId` target is then reported as dangling.
- The command exits 1 on any repo that has Things.

**What keeps working or is only cosmetic**
- Checks 1 and 2 still pass.
- The store-info pill count and the total-triples number drop.
- `context.rs:418-424` (and so every COMPACT-ONTOLOGY.md) and `queries.md:61` become wrong for the serve door.
- The "one producer, two sinks, byte-same" contract in the `git2_nquads.rs` header no longer holds. No test enforces it.
- If `git2:file` kept being written to the commits graph, those links would dangle.
- Sync itself, the spine export, the viz, `git-lex-ui` and every outside repo are unaffected.
- The live view is unaffected as long as `query.rs` still calls the producer.

### (ii) IndexEntry IRIs stop containing the commit sha

- Nothing breaks.
- No code, query or UI parses or builds an IndexEntry IRI. Check 6a reads the path literal.
- Only prose changes:
  - the git2.ttl comment "A single file at a commit";
  - the `git2_nquads.rs` header.

### (iii) The filetree graph name stops containing the HEAD sha

- The only dependency is the prefix match `STRSTARTS(…, "…/NamedGraph/filetree/")` at `verify.rs:129` and `:363`.
- A name that keeps the `filetree/` prefix breaks nothing.
- A bare `…/NamedGraph/filetree` with no trailing slash:
  - makes check 6a find zero paths and fail;
  - drops the graph from the governed-vocabulary checks without any message.
- Nothing extracts the sha from the graph name. The synced commit is derived from the commits graph (`sync.rs:193`, `:365-371`; `export_spine.rs:329-336`).
- `clear_derived_graphs` works from a keep-list, so it clears any name.
- Docs to update: `queries.md:61`, `context.rs:420`, and the subtexture docs `2026_07_21_ONE_GRAPH_AS_SHIPPED.md:34` and `2026_08_13_LINK_LIFECYCLE…:18`.

---

## 5. Surprises

1. **`git:path` and `git:blobHash` differ between the two doors.**
   - They are in the live view and absent from the stored store.
   - `context.rs:419` and `queries.md` do not mention this.
   - The comment at `nquad.rs:1011` calls `git:path` the file-location fact, yet the stored store has no path literal on File nodes at all.
2. **`git2:file` is written into the commits graph (`git2_nquads.rs:330`, `:355`), not the filetree graph.**
   - Dropping only the `filetree/` graph would leave those links pointing at nothing.
3. **The git.ttl comment on `genesisSha` says it is "Emitted on the git:Repo node every sync."**
   - The code emits `git-lex:genesisSha` on a `git-lex:Repo` plus `git2:Repository` node (`git2_nquads.rs:174-176`).
   - `git.rs:397` repeats the wrong name.
   - The git.ttl header still describes the sync-diff Annotation machinery, which is retired (`sync.rs:112-117`).
4. **Stale comments in the code.**
   - `git2_nquads.rs:29-30` gives the Signature IRI as `Signature/<sha>/author`. The code builds `Signature/<sha>-<role>` (`:115`).
   - `sync.rs:434-437` says sync graphs are persistent. That graph family is retired.
   - `query.rs:286` calls the stored store a "sync/<sha> graphs" artifact.
5. **Stale docs.**
   - `queries.md:60` says the `repo` graph holds HEAD. No HEAD fact is emitted.
   - `queries.md:61` marks filetree as "HEAD only" for the query door and plain "yes" for the serve door. The stored store also holds only one filetree, for the last synced HEAD.
   - The kit-base `README.md:112` lists `git2:tree`, which git2.ttl does not declare.
6. **The working-tree walker does not respect `.gitignore`.** A Cargo `target/…/host-target.txt` file gets a `git-lex:File` node in the live view.
7. **`/api/file` may be stale against the current identity model.**
   - `git-lex-serve.rs:157-161` accepts only IRIs under the repo's kit base.
   - File nodes now live under `https://repolex.ai/git-lex/File/`.
   - I did not run it.
8. **Only `LexHistoryGraph` is typed as a `git-lex:NamedGraph` in the default graph (`sync.rs:763-767`).**
   - The filetree, commits and refs graphs are not.
   - The `git-lex:NamedGraph` comment in git-lex.ttl says instances are typed for discovery.
9. **`verify.rs:71` trims quote and angle-bracket characters off both ends of each result.** A path containing a quote character would therefore not match its File IRI. I did not check further.
