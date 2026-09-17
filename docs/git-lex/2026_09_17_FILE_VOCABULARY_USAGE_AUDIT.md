# How the four "file" definitions are used in git-lex

Written 2026-09-17 by w4r3z, from a read-only code audit run by a research
agent at git-lex `4dc376a`. The main claims (only `git lex verify` reads the
file-tree graph; `git:path` and `git:blobHash` are built only for the query
view) were re-checked by hand. Context: issue #15, the file-tree graph is
rewritten in full on every sync. No recommendations here, only what the code does.

The full report has gone to the caller. Nothing was edited, committed, pushed or messaged. The two throwaway test repos I made in the scratchpad are deleted, and the temporary read-only query server I started on port 8791 is stopped.

The main finding is that almost nothing reads the file-tree graph. In everything I searched, one line of code depends on it: `git lex verify` check 6a, at `src/verify.rs:360-365`. That check reads only the path text of each file entry. It does not use the entry addresses, the blob ids, the sizes, the commit-to-file links, or the commit sha in the graph's name. Everything else about file entries and blobs is written and never read. I found no consumer outside git-lex, including git-lex-ui, the viz, the kits, the MCP and plugin repos, and the soul repos' stored queries.

- **The old `git:` vocabulary:** Only `git:path` and `git:blobHash` are still written, and only into the in-memory view that `git lex query` builds. The stored store holds no `git:` facts at all, and nothing reads those two. Every other term in `git.ttl` is declared but dead in current code, including both of its "file" classes.
- **The two kinds of file node:**
  - File nodes in the stored store exist only for documents that have a sidecar, which is 47 of subtexture's 455 tracked files. They carry no path and no blob hash.
  - File entries exist for every tracked file at HEAD.
  - The only join between them is the Rust code in verify check 6a.
  - In the live view, the blob hash on a File node matched the entry's blob id in all 383 cases.
- **History:** The history graph records nothing about the file tree, so the file tree is purely a snapshot of the current HEAD. The old one is removed on every sync that does real work, at `sync.rs:433-476`. The exception is the fast-path bug already filed as issue #23, which I reproduced. After fetch, sync, fast-forward, sync, the second sync says "Already synced" and the store keeps the old HEAD's file tree.
- **What would break:**
  - Stop storing the file-tree graph: check 6a fails in `git lex verify`, and the generated ontology summary and `queries.md` become wrong. Nothing else depends on it, though the commit-to-file links live in the commits graph and would be left dangling.
  - Drop the commit sha from entry addresses: nothing breaks.
  - Drop the HEAD sha from the graph name: safe only if the name still starts with `…/NamedGraph/filetree/`.
- **Cost:** On W4R3Z the file tree plus the commit-to-file links is about 60% of the git-layer facts (10,149 of 16,993).
- **Stale or contradictory text:**
  - The `git.ttl` comment on `genesisSha` says it is emitted on a `git:Repo` node; the code emits it on the `git-lex:Repo` node instead.
  - The header comment in `git2_nquads.rs` gives the wrong address shape for commit signatures.
  - `queries.md` says the `repo` graph holds HEAD, which it does not.
  - The kit-base README lists `git2:tree`, which is not declared.
  - The document walker ignores `.gitignore`, so a Cargo build artifact gets a File node.
