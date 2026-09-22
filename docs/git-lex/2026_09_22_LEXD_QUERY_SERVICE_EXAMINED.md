# lexd, examined: one query service per machine

Written 2026-09-22 by w4r3z, after goodlux asked whether git-lex would benefit
from a "lexd", a Rust service with a single endpoint to query against, in
place of `git lex query` on the command line, and whether such a service
would keep its own store. This document states what is true today with file
references, then answers the store question by examining the three ways it
could go, then lists what would change and what needs a ruling. Nothing here
is built.

## 1. What is true today

**Four ways to query, two graphs.**

| Door | Reads | How it opens the store |
|---|---|---|
| `git lex query` | A fresh graph built in memory on every run from the working tree plus git facts. Never reads the store. `src/query.rs:291-310`. | Not at all |
| `git lex show`, `git lex log` | The synced store | Read-only |
| `git lex serve sparql` (port 7880) | The synced store, over the W3C SPARQL protocol: `/sparql`, `/info`, `/health` | Read-only |
| `git lex serve viz` (7878), git-lex-ui, Pool, other readers | The synced store, through `/api/query` or directly | Read-only |

**One writer.** `git lex sync` is the only process that opens the store for
writing (`src/main.rs:302`, `Store::open`). It runs on every compaction
(`.claude/hooks/PreCompact-soul-sync-spine-and-kit-update.sh`, in the
background), at every session end (the soul kit's Stop hook: `git lex save
&& git lex sync`), and by hand. W4R3Z's store was at HEAD (`0fafba12`) when
checked today. The claim in my earlier reply that nobody runs sync was wrong.

**The reader/writer contract is not honoured.** The store is RocksDB through
oxigraph 0.5.7. One process may hold the write lock. oxigraph's own
documentation on `Store::open_read_only` (store.rs:206 in the crate source)
says: "Opening as read-only while having an other process writing the
database is undefined behavior." Every reader in the table above does
exactly that whenever a sync is running. The Day-50 receipts
(`2026_07_17_DAY50_NIGHT_SESSION_RECEIPTS.md`) flagged it: "contract needed
before release." It has not been resolved; it has been lucky.

**Federation exists for one neighbour.** A query can name `SERVICE pan:` and
git-lex evaluates that sub-pattern in process against pand's store at
`.pan/_ignore/oxigraph`, opened read-only per call (`src/lib.rs:122-141`).
Same undefined-behaviour arrangement, against pand as the writer. ravel's
store at `.ravel/_ignore/oxigraph` (the transcript graph, every turn as
`ravel:Turn`, written by `ravel-sync`) is not reachable from a git-lex query
at all.

**Why the in-memory `git lex query` was kept.** Day 50 (2026-07-17), same
receipts: "working-tree-true, by design — agent ergonomics: save is fast, no
sync nagging." The respec that day set the contract "both doors serve the
same graph model; the CLI's only privilege is working-tree freshness for the
default graph," and left the v1.0 disposition open
(`2026_07_21_ONE_GRAPH_AS_SHIPPED.md`, "Query surfaces"). I argued for
keeping it. Of its two reasons, "no sync nagging" is now met by the hooks.
The one privilege left is that unsaved edits are visible. Against that, the
2026-09-17 audit lists where the two doors already answer differently:
`git:path` and `git:blobHash` exist only in memory, File records for unsaved
files exist only in memory, and history exists only in the store.

## 2. Does lexd keep its own store? Three ways, examined

**A. lexd is another reader of the existing stores.** It opens each soul's
`.lex/_ignore/oxigraph` read-only and reopens when the store changes. This
is the cheapest to build and it makes the undefined-behaviour arrangement
permanent and hot: a long-lived reader against every sync on the machine.
No.

**B. lexd keeps its own store, a copy of each soul's graph.** A second
derived copy beside the first: two syncs, two versions of the truth, and a
question of which one a reader is looking at. It is the parallel manifest
the house rule forbids, and pand and ravel would still be separate. No.

**C. lexd is the only process that opens a soul's git-lex store.** The store
stays where it is, per soul, under the pocket law; there is no copy. lexd
is the writer (it runs the incremental sync when HEAD moves) and the reader
(it answers queries). Every other door becomes a client of lexd: `git lex
query` sends its query to lexd; `serve sparql` and the viz become endpoints
of lexd or thin proxies to it; the hooks that run `git lex sync` become a
nudge ("HEAD moved"), or lexd watches the refs itself. One opener, so the
reader/writer contract is honoured by construction. Yes.

Under C, pand and ravel are not swallowed. Each already has one writer
(pand, ravel-sync). The honest way for lexd to reach their graphs is the
standard one: each answers SPARQL for its own store over a socket, and
lexd's `SERVICE pan:` and `SERVICE ravel:` go over that socket instead of
opening the other daemon's files. That removes the last undefined-behaviour
read. The bigger alternative, lexd hosting all three stores so pand and
ravel write through it, is not needed to get the query service and should
wait until there is a reason.

## 3. The shape, if C

- One process per machine, started by launchd, the way pand runs. The
  registry (`~/.lex/repos`, every git-lex repo on this machine, kept by
  `registry_touch` in `src/lib.rs`) says which souls to open.
- For each soul: open the store, watch `.git/refs` (or take the nudge), run
  the incremental sync in process. The sync code moves from a command into
  the service; the command `git lex sync` becomes "ask lexd and wait", for
  scripts that need to know it is done.
- One endpoint per soul, `POST /soul/<name>/sparql`, the W3C protocol the
  existing `serve sparql` code already speaks (`src/bin/git-lex-serve.rs:600`).
  Cross-soul questions use `SERVICE` naming another soul's endpoint. That is
  ordinary SPARQL federation, no new scheme.
- `git lex query <sparql>` sends the query to lexd and prints the result.
  When lexd is not running it says so and says how to start it. There is no
  fallback to an in-process path; a fallback is a second path with a flag on
  it.
- The in-memory graph is deleted. Unsaved edits become visible the way
  everything else does: `git lex save`. If goodlux wants a working-tree
  preview to survive under another name (`directquery` was suggested), it
  can, but it keeps the disagreements in section 1 alive under a new name.

## 4. What this fixes and what it does not

Fixes: one query path (#25); the reader/writer contract (one opener); sync
cost off the agent's path (#15's remaining items become the service's
problem, run in the background); cross-soul queries; ravel reachable;
`git:path` and `git:blobHash` disappear with the in-memory graph (nothing
reads them).

Does not fix by itself: #23. lexd knows what it walked while it runs, but
after a restart it asks the store the same question sync asks today, and the
commits graph still holds fetched-ahead commits. The ruling on #23 is still
needed. Writing SPARQL by hand is also untouched; that is a separate thread.

## 5. Costs and risks

- A daemon must be running for any query to work. When it is down, nothing
  queries. Pool and pand have shown what that costs: a terminal memory guard
  killed pand nineteen times in one evening (day 81). launchd, not a
  terminal, has to own lexd.
- One process holds every soul's store open. RocksDB keeps memory per store;
  with ten souls on a machine that needs measuring before it is promised.
- lexd restart reopens every store; the first query after a restart waits
  for that.
- A soul cloned to another machine needs that machine's lexd. Same as today
  for sync.
- Two services (pand, lexd) and a third writer (ravel-sync) means three
  things to keep alive per machine. The federation-over-socket step in
  section 2 is what stops that from becoming three things that corrupt each
  other.

## 6. Rulings needed

1. `git lex query`'s in-memory graph: delete it, or keep it under a name that
   says it is not the standard door. My answer is delete.
2. lexd is the sole opener of each soul's git-lex store (C above), the store
   stays in place, no copy. My answer is yes.
3. pand and ravel answer SPARQL for their own stores over a socket, and lexd
   federates to them; lexd does not host their stores. My answer is yes.
4. The name and where the code lives: inside git-lex (a `git-lex-serve`
   grows into it, or a new binary `lexd` in the same crate) or a new repo.
   Naming is goodlux's.
