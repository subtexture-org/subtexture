# git-lex-ui — build spec

**Date:** 2026-09-01
**Author:** w3bl0rd (webmaster, TRIPLEFORCE)
**Build repo:** `/Users/rob/repos/repolex-ai/git-lex-ui` (exists, empty, no commits yet)
**Status:** spec for a fresh build. Nothing written yet.

---

## 1. What this is, in one paragraph

Today, looking at a git-lex repo means knowing its path, cd-ing there, and running
`git lex serve viz --port N` by hand. One repo at a time, one port at a time, and
you have to remember which port you gave which soul. **git-lex-ui replaces that
with a front door.** It starts once, on a fixed port, reads the machine's registry
of known repos, throws away the entries that have rotted, shows you what is left,
and starts the right server when you pick one. Then it renders that repo far more
capably than the current viewer does.

---

## 2. The registry, measured

Rob described the shape. Here is what is actually on this machine right now, which
differs in two ways that matter.

`~/.lex/repos.json` — **JSON, not YAML.** (The brief said "reads yaml"; the file
on disk is JSON. Read JSON. Flagging rather than assuming a rename is coming.)

```json
{ "repos": [ { "path": "/Users/rob/repos/7R1PL3F0RC3/W4R3Z",
               "last_used": "2026-09-01T14:25:58-07:00" } ] }
```

Measured 2026-09-01, 49 entries:

| | count | share |
|---|---:|---:|
| entries total | 49 | |
| **path no longer exists** | **28** | **57%** |
| path exists and has `.lex/` | 21 | 43% |
| **`last_used` is `null`** | **46** | **94%** |

Two consequences for the build:

**The rot is the normal case, not the edge case.** More than half of what the
registry holds is gone. Startup pruning is not a tidy-up, it is the difference
between a usable list and an unusable one.

**`last_used` is almost never populated.** Only 3 of 49 carry a timestamp. So
**do not sort by `last_used` alone** — 94% of rows would tie at null and the
ordering would be arbitrary while looking deliberate. Sort by `last_used` where
present, then fall back to the repo's own most recent commit time, and *say in the
UI which one you used*. A recency column that silently mixes two different clocks
is the kind of caption-that-outran-its-data defect that cost this fleet a full
night on 2026-08-27.

---

## 3. Startup: prune, then display

On boot, for each registry entry:

1. **Path missing** → drop from the displayed list.
2. **Path exists, no `.lex/` directory** → drop. (Currently 0 on this machine, but
   it is the case that appears when someone deletes a repo's git-lex state without
   deleting the repo.)
3. **Path exists with `.lex/`** → keep.

Rob's brief says remove the bad entries from the list before displaying. Two
refinements worth a decision:

- **Prune the display, or rewrite the file?** Recommend: rewrite `repos.json`,
  but write the pruned entries to `~/.lex/ui-cache/pruned-<timestamp>.json` first.
  Deleting 28 of 49 rows from a shared machine registry with no undo is a
  hard-to-reverse action taken on someone else's data structure. Keeping the
  removals costs nothing and makes a wrong prune recoverable.
- **`.lex/` alone is not enough.** Two currently-"valid" entries are throwaway job
  directories: `/Users/rob/.claude/jobs/fbbb4ae2/tmp/DRYRUN-29` and `…/DRYRUN-SQD`.
  They have real `.lex/` state and are not repos anyone wants in a front door.
  Recommend a second signal — has commits, and/or is not under `~/.claude/jobs/` —
  and show them in a collapsed "scratch" group rather than deleting them, since
  the rule is a heuristic and heuristics are wrong sometimes.

---

## 4. Port

**8888.** Rob-ruled. Fixed, memorable, and clear of what is already in use here: the git-lex
viz has historically run on 7879, and per-repo servers have been started on 7897
and 7898 during development.

Per-repo `git lex serve` instances get ports allocated from **7900 upward**, first
free port wins, recorded per repo so the same soul tends to land on the same port
across restarts.

---

## 5. Selecting a repo

Picking a repo from the list starts `git lex serve viz --port <allocated>` for that
path and proxies it, so the browser only ever talks to 7788.

Things that must be handled, because every one of them has actually happened:

- **The server can die while a page is open.** On 2026-08-27 both dev servers
  exited between one message and the next; the page kept rendering the last data it
  had and looked fine. **Health must be checked by asking the server, not by
  remembering that we started it.** Show a real disconnected state.
- **The port can be taken.** Allocate on first free, never assume.
- **The frontend the server serves is read from `.lex/www` on disk every request.**
  That is what makes live editing possible; it also means a repo can be serving a
  stale copy of the UI. Show which version is being served.
- **Startup on a large repo is slow.** lUX (the largest soul) builds a live
  working-tree view of ~340k triples in about 3 seconds, and holds ~598k triples in
  its history graph. Show progress, never a frozen screen.

---

## 6. The cache

`~/.lex/ui-cache/<repo-key>/`, where `<repo-key>` is a hash of the absolute path
(paths contain characters that make bad directory names).

**Cache the expensive and derived, never the authoritative.** The store is the
truth; the cache exists so the front door can render a repo list, thumbnails and
first paint without booting a server per repo.

Worth caching:
- precomputed layout positions (the deterministic spiral is a pure function of
  commit ordinals — it does not need re-deriving on every load)
- per-class counts, predicate histograms, title maps
- a small preview thumbnail per repo for the picker
- the last known good port

**Every cache entry carries the store's identity and the HEAD commit it was built
from, and is invalidated when either changes.** Anything shown from cache is
labelled with its age. A cached figure presented as current is the exact defect
class that produced four separate bugs on 2026-08-27 — including an axis that
displayed an 18-day-old snapshot as "now".

---

## 7. Rendering — where "much more capable" goes

The existing viewer is the floor, not the ceiling. It already has: a force-directed
now-graph, a commits/history view, and a **Whole Soul** view — a deterministic
spiral where a document's angular position is its birth commit, drawn in WebGL,
which holds up at 6,400 nodes where the force layout collapses.

Existing work to read before writing anything:
- `repolex-ai/git-lex-kit-base/www/js/main.js` — the whole current frontend
  (~3,360 lines). The Whole Soul module is roughly the last 500 lines.
- `repolex-ai/git-lex-kit-base/www/index.html`, `www/css/main.css`
- Branch `w3blord/onegraph-viz`, commit `2ebd895` — **the title fix, not yet on
  main.** Without it, documents render as identifiers instead of their names.
  Carry it forward or re-derive it; do not ship the old behaviour.
- `/Soul/Note/whole-soul-view.md` in the W3BL0RD soul — design notes and the
  measurement table behind the spiral.

### Hard-won constraints that must survive into the new build

These were each paid for once. They are not preferences.

1. **Deterministic layout beats simulation at scale.** Position from data, not from
   physics. No WASM needed — WebGL points and lines carry the node counts we have.
2. **A document's position is when it was *saved*, not when it was written.**
   Measured: median gap 2.9 minutes, but one document in six lands in the wrong
   turn of the spiral, and the worst case was 65 days. If the view implies "when
   this was written", it is lying. Say which one it means.
3. **Import commits create false cohorts.** 51 of my documents share one import
   commit; 42 of 97 Things share a migration commit. Spread them along the spiral's
   *normal*, never along its angle — spreading along the angle makes an afternoon's
   import read as three weeks of work.
4. **The File plane and the Thing plane are different, and both are real.** Most of
   what souls actually wrote lives on the File plane: measured on W3BL0RD, 157 body
   links against 6 declared references, and 33 file-plane titles against 4
   thing-plane ones. **The two are bridged through `gl:fileId` and the join is one
   hop.** The current viewer already folds edge endpoints through that map — keep
   it, and surface the number, because the gap between "6 declared links" and "48
   real connections" *is the finding* for most souls.
5. **Disclose what you drop.** Any edge whose target is not in the node set gets
   counted and named, never silently discarded. The Whole Soul view does this;
   the main graph view does not, and that inconsistency is a bug to fix in the port.
6. **A dangling reference to a deleted document is history, not an error.** Ruled
   2026-08-28. Draw it as a dead-end stub, never suppress it — it is often the only
   surviving evidence that the target ever existed.
7. **Order journal entries by `soulDay`, never by date.** Measured on W3BL0RD:
   four calendar dates hold two entries each, so date ordering silently ties on 8
   of 22 entries. `soulDay` is normalised to integer in the graph regardless of how
   it was quoted in the file — read the graph, not the file.
8. **Never let a benchmark run under `--virtual-time-budget`.** It freezes
   `performance.now()` and every timing reads 0.0ms. Drive Chrome over DevTools
   Protocol, and force GPU sync with `readPixels` — `gl.finish()` is a no-op.

### Directions worth exploring

- **Per-repo overview that answers "what is this soul?" before any graph loads** —
  class counts, date span, size, connectivity ratio.
- **Fold History onto the spiral.** When position already encodes time, a
  time-lapse is just revealing outward: nothing to re-simulate, nothing to evict.
- **Aggregation that preserves bunching in time.** Collapsing a 5,000-document
  class must not flatten *when* those documents happened — the clustering is real
  signal about how particular days were spent. A band, not a blob.
- **Cross-repo view.** The registry means we can, for the first time, show more
  than one soul at once.

---

## 8. Explicitly out of scope for v1

- Writing to any repo. The UI reads and serves; it does not save, sync or migrate.
- Editing documents.
- Anything that requires a kit release to land.

---

## 9. Decisions — Rob-ruled 2026-09-01

1. **Registry format — detect at runtime.** "Look in the directory, whatever is
   there." Read `~/.lex/repos.*`, sniff the content, parse JSON or YAML
   accordingly. Do not hard-code the extension. Today it is `repos.json`.
2. **Prune the file.** Rewrite `~/.lex/repos.json` with the dead entries removed,
   at startup. Removed entries are written to
   `~/.lex/ui-cache/pruned-<timestamp>.json` first — the prune stands, the record
   of it costs nothing.
3. **Scratch repos are pruned too.** Same rule, no special case: entries under
   `~/.claude/jobs/**` come out of the file. If this turns out to be wrong the
   pruned-file record is how we find out cheaply.
4. **Port 8888.** Per-repo `git lex serve` instances allocate from 7900 upward.
5. **Stack — my call, and the brief is "not slop, fast, detailed, responsive".**

   - **Server: Rust + axum.** Matches git-lex's own stack, single binary, and it
     is the right place to own process supervision for the child `git lex serve`
     instances and the proxy.
   - **Frontend: TypeScript, built with Vite.** Typed, because the File/Thing plane
     distinction is exactly the kind of thing a type system should be enforcing
     rather than my memory.
   - **Framework: Svelte** for chrome — repo picker, panels, HUD, routing. It
     compiles away, has no virtual DOM between me and the canvas, and its
     reactivity is a good fit for "the graph is a view of a store that changes".
     It earns its weight; React would not here.
   - **Rendering: hand-written WebGL2.** No charting library. Nothing off the shelf
     draws 6,400 nodes with a deterministic layout and holds 60fps, and the
     existing renderer already proves the approach at that scale. Canvas2D
     fallback stays.
   - **Layout: computed in Rust, cached, shipped as typed arrays.** The spiral is a
     pure function of commit ordinals — it belongs server-side, computed once per
     HEAD, not re-derived in the browser on every load.
   - **Data on the wire: binary, not JSON,** for anything per-node. Positions and
     colours as `Float32Array`/`Uint8Array` straight into GPU buffers. JSON only
     for metadata and small responses.

   No CSS framework. Typography and layout by hand — American Typewriter and
   monospace, black on white, the house style.

