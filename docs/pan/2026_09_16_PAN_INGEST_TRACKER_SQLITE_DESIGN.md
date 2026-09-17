# Pan ingest tracker: the SQLite file-state database

**Status:** design, waiting on rulings (listed at the end). No code exists.
**Issues:** repolex-ai/pan #2 (the crawler queue as Gemini scoped it) and #22
(index-in-place design). **Ruled so far (goodlux, 2026-09-16):** a separate
SQLite database is required to track file-system state; a checkpoint file is
not the answer; the design is done properly now even though index-in-place
itself lands after the switchover.

Written by w4r3z. Plain language throughout; every term is defined where it
first appears.

---

## 1. What the tracker is, and what it is not

Pan has two kinds of truth today:

- **The graph** (oxigraph, in `<store>/_ignore/`). It holds every fact Pan
  has about an image: its id, its path, its captions, its vectors, its
  regions, its rating. The graph is also the queue for model work: an image
  with no caption reference for the configured model is, by definition, one
  the caption stage still has to do. Nothing else says "pending".
- **The files** on disk: the source PNGs, the originals, the data files, the
  photoset XML files. The graph is rebuilt from these; they are the durable
  record.

Neither of those knows anything about **disk state over time**. Today a file
enters Pan only through `pan store` or the HTTP `/media` route, so pand never
has to look at a folder and work out what is new. Index-in-place changes
that: Pan will be pointed at a folder of 1.2 million photos it did not write,
on volumes that come and go, where files get moved, renamed, re-exported and
deleted by other programs. Somebody has to remember what was where at the
last look, so that the next look is a comparison rather than a full
re-reading of every byte.

That is the tracker's whole job: **remember what the file system looked like
the last time Pan walked it, so pand can notice new, moved, changed and
vanished files cheaply.** It serves both modes:

- **Managed store** (today): Pan wrote every file itself, so the tracker
  mostly confirms the disk matches the graph. It earns its place when a
  volume is restored from backup, when a store is copied to a new drive (as
  happened today, p02 → f00), or when a file goes missing.
- **Index-in-place** (Mode 2): the tracker is how Pan discovers files at all.

What it is **not**:

- **Not the graph.** No caption, no rating, no vector ever lives in it. A row
  in the tracker says "a file with these bytes was at this path when I
  looked". That is all.
- **Not a queue of model work.** Gemini's scope (#2) proposed a `stage`
  column walking `discovered → preview_extracted → xmp_harvested →
  graph_inserted → enrichment_queued → completed`. That is refused here.
  Every one of those stages is already a graph fact (an Image node exists or
  not; a `pan:captionData` reference exists or not), and the stage ladder
  already asks the graph. A second place that says what is pending is a
  second queue, and two queues drift. The tracker's output into the graph is
  exactly one thing: the Image node, with id, path and file facts. From
  there the existing ladder owns the work.
- **Not a source of truth.** Delete the file and Pan must rebuild it from
  disk plus graph with no loss. Section 4.4 says how.

## 2. Where the database lives

One SQLite file. Three candidate homes, all listed:

| Option | Path | For | Against |
|---|---|---|---|
| A. Beside the daemon config | `~/.config/pan/ingest.db`, one for every store pand serves | One file to look at; simple | Rows must carry the store id on every line; the store's own state does not travel with the store when it moves to another drive or machine |
| B. Inside each store | `<store>/.pan/_ignore/ingest.db`, beside that store's graph | Rows are relative to one media root; `_ignore/` already means "derived, rebuildable, not versioned"; a store copied to a portable SSD carries its own tracker | One file per store to look at (six today) |
| C. Under the instance root | `<pan:fsRoot>/ingest.db`, one per pand instance as pan.ttl 0.4.1 declares it | Matches the Instance node | pan:fsRoot is one root per daemon, but a daemon serves many stores whose media roots differ; the Store↔Instance link is itself still unruled |

**My answer is B.** Every path in the tracker is relative to one store's
media root, exactly as `pan:mediaPath` is, so the store is the natural unit.
The `_ignore/` pocket already holds the graph, which has the same
"derived, never committed" nature. And for index-in-place the whole point is
a store on a portable SSD that keeps working with the cold drive unplugged;
the tracker has to be on that SSD with the graph, not in a home directory on
one Mac.

## 3. Schema

Three tables. Types are SQLite's.

### 3.1 `volume` — the drives Pan has seen

| column | type | meaning |
|---|---|---|
| `volume_id` | TEXT PRIMARY KEY | a stable name for the drive that survives a re-mount at a different path. See open decision 6 for what string this is |
| `last_mount_path` | TEXT | where it was last mounted, e.g. `/Volumes/f00` |
| `last_seen_date` | TEXT | RFC3339 local time of the last walk that found it mounted |

A volume that is unplugged is simply absent from the current walk. Nothing on
it becomes "vanished" (section 3.4) while it is unplugged.

### 3.2 `walk` — one row per walk pand ran

| column | type | meaning |
|---|---|---|
| `walk_id` | INTEGER PRIMARY KEY | increases by one per walk |
| `root` | TEXT | the folder walked, relative to the media root (`""` = whole root) |
| `kind` | TEXT | `full` or `incremental` |
| `started_date` | TEXT | RFC3339 local |
| `finished_date` | TEXT | RFC3339 local; NULL while running or if it crashed |
| `files_seen` | INTEGER | count, for the status line |

An unfinished walk row is how a crash is detected on the next start
(section 4.3).

### 3.3 `file` — one row per file Pan knows about

| column | type | meaning |
|---|---|---|
| `volume_id` | TEXT NOT NULL | which drive |
| `rel_path` | TEXT NOT NULL | path relative to the media root, always with forward slashes |
| `size` | INTEGER NOT NULL | bytes |
| `mtime_ns` | INTEGER NOT NULL | modification time, nanoseconds since epoch, as `stat` returns it |
| `inode` | INTEGER | the file system's own number for the file; a hint for detecting moves on the same volume, never trusted alone |
| `content_hash` | TEXT | hash of the file bytes (open decision 3 picks the algorithm). NULL until hashed |
| `pan_id` | TEXT | the eight-character Pan id, read out of the file's XMP or its `.xmp` sidecar. NULL when the file carries none yet |
| `state` | TEXT NOT NULL | `seen`, `ingested`, or `vanished`; section 3.4 |
| `first_seen_walk` | INTEGER NOT NULL | the walk that first found this path |
| `last_seen_walk` | INTEGER NOT NULL | the most recent walk that found it |
| `error` | TEXT | the last thing that went wrong with this file (unreadable, undecodable, hash mismatch), or NULL |

Primary key: `(volume_id, rel_path)`. Indexes: on `pan_id` (a move lookup
asks "where else is this id?"), on `content_hash` (a copy lookup asks "have I
seen these bytes?"), on `(state, last_seen_walk)` (the vanished sweep).

### 3.4 What the three states mean

- **`seen`** — the walk found a file at this path and recorded its size and
  mtime. Pan has not yet put it in the graph. This is the only state a
  brand-new file can be in, and for a file Pan cannot ingest (wrong type,
  unreadable) it is the state it stays in, with `error` saying why.
- **`ingested`** — the graph has an Image node whose `pan:mediaPath` is this
  path and whose id is this row's `pan_id`. From this moment the stage
  ladder owns the file; the tracker's interest is only whether the bytes are
  still there and still the same.
- **`vanished`** — a full walk of a mounted volume finished, and this path
  was not on it. The row is kept, not deleted, because the next walk may find
  the same `pan_id` or `content_hash` at a new path, which turns a
  disappearance into a move (section 3.5). A row stays `vanished` until that
  happens or until the graph node is removed (open decision 4).

### 3.5 How a row's identity works, and how a move differs from a re-encode

The row is keyed by **where the file is** (`volume_id`, `rel_path`), because
that is the only thing a walk can observe directly. Identity of the *image*
is the Pan id, which is given once at index time and written into the file's
XMP or sidecar; it is never derived from the path, so it survives a move. The
content hash is a check on the bytes, never the identity (this follows the
rule that hashes are checks and ids are given; #22 point 2).

Three options were on the table for the row key, all listed:

| Option | Key | Why not |
|---|---|---|
| Path | `(volume_id, rel_path)` | — |
| Content hash | `content_hash` | two identical exports at two paths would be one row; a re-export of the same picture at a different quality would be two rows for one image |
| Pan id | `pan_id` | a new file has no id yet, so the first walk could not insert it |

**My answer is the path.** The other two are columns with indexes, so both
lookups are one query.

Telling the cases apart, on an incremental walk:

| What the walk sees | Meaning | What the tracker does |
|---|---|---|
| Path known, `size` and `mtime_ns` unchanged | nothing happened | stamp `last_seen_walk`; do not open the file |
| Path known, size or mtime changed, hash differs, XMP still carries the same `pan_id` | the image was **edited or re-encoded in place** | update size, mtime, hash; tell the graph (open decision 4 says what the graph does with a changed file) |
| Path known, size or mtime changed, hash unchanged | touched, not changed (a `touch`, a copy-back from backup) | update mtime only |
| Path new, XMP carries a `pan_id` that another row holds with state `vanished` | a **move or rename** | the old row is deleted, the new row takes its `pan_id` and goes straight to `ingested`; the graph's `pan:mediaPath` is updated |
| Path new, `content_hash` matches a `vanished` row that had no `pan_id` | a move of a file Pan had seen but never ingested | same as above without the graph write |
| Path new, XMP carries a `pan_id` that another row holds with state `ingested` | a **copy** | new row, state `seen`, `error` = "duplicate of <path>"; the graph is not touched. Duplicates are loud, never merged silently |
| Path new, no id, no matching hash | a **new file** | new row, state `seen` |
| Path in the table, not on disk, volume mounted, walk was full | **gone** | state `vanished` |

The inode column is only a shortcut: when a same-volume move is suspected
and the inode matches, the hash is skipped. It is never enough on its own,
because inodes are reused.

## 4. The walk

### 4.1 Full walk

Every directory under the media root (managed) or the indexed root
(index-in-place) is listed. For every file with a media extension Pan
handles, one `stat` call gives size and mtime. That is the whole cost of a
full walk over an unchanged tree: one directory listing and one `stat` per
file, no file is opened. On a fast SSD that is minutes for a million files,
not hours.

A file is opened only when the fast path says it must be: new path, or size
or mtime changed. Opening means: hash the bytes, read the XMP (or the
sidecar) for a Pan id, and for index-in-place read the dimensions and the
EXIF facts the image node needs.

Runs: on a store's first open; on `pan walk <store>` by hand; and whenever
the last walk row is unfinished (section 4.3).

### 4.2 Incremental walk

Same procedure, scoped to one folder (`walk.root`), run by pand on its
interval for the folders that change: for the managed store, today's date
shard under `img/source/`; for index-in-place, whichever folders the person
named as active shoots, and whichever the last full walk saw change most
recently. The `vanished` sweep is **never** run from an incremental walk,
because a folder outside its scope was not looked at.

Whether pand also listens to the operating system's file-change events
(FSEvents on macOS) to know which folder to walk next is open decision 5.
If it does, an event is a hint about where to walk, never a fact recorded
by itself.

### 4.3 Crash resumption

Every walk writes its own `walk` row first. Rows in `file` are stamped with
the `walk_id` as they are confirmed, one directory per transaction. If pand
dies at file 642,310:

- On the next start, the last `walk` row has no `finished_date`. That is the
  signal.
- The walk is started again with the same root and the same `walk_id`. Any
  file whose `last_seen_walk` already equals that id is skipped without a
  `stat`. Directory listing order is stable on APFS, so the re-listing costs
  a directory scan and nothing else up to the point of the crash; at most
  one directory's worth of files is stat-ed twice.

Nothing is lost, because nothing in the tracker is ever the only copy of a
fact: an interrupted walk's rows are the same rows a finished walk would
have written.

### 4.4 If the database is deleted

It is rebuilt. Two sources, joined:

1. A full walk of the disk produces every current path with size, mtime and,
   for changed or unknown files, hash and Pan id.
2. The graph produces every Image node with its `pan:mediaPath` and id.

Joined on path: an Image node whose path the walk found is `ingested`; a
walked file with no node is `seen`; a node whose path the walk did not find
on a mounted volume is `vanished`. This is also exactly the check that runs
when a store is copied to a new drive, which is why the tracker earns its
place in the managed store too and is not an index-in-place-only part.

## 5. Handing work to the graph without becoming a second queue

The boundary is one sentence: **the tracker decides that a file exists; the
graph decides what still needs doing to it.**

Concretely, the only write the tracker ever makes toward the graph is
creating (or re-pathing) an Image node. For a `seen` file that is a media
type Pan handles and that carries no id, pand:

1. mints a Pan id, exactly as `pan store` does today,
2. writes the id into the file's XMP (JPEG, PNG, DNG) or into a `.xmp`
   sidecar beside it (camera RAW), following the index-in-place rules on #22,
3. writes the Image node (id, mediaPath, mediaType, width, height,
   createdDate, and for index-in-place the location facts #22 declares), in
   one graph transaction,
4. moves the row to `ingested`.

From step 3 on, `pending_for` (the query the stage ladder already runs:
"images with no reference from this stage's model") sees the image and the
caption, embed, pose and segment stages take it in the order they already
use. The tracker never records that a caption is pending, never re-asks
whether one exists, and has no column for it. If someone asks "how many
files are waiting for a caption", the answer comes from the graph, as it
does today.

Priority (curated images first, as the scope doc wants) is likewise a graph
question: `pending_for` orders by date today; ordering by `pan:isPicked` or
`pan:rating` is a change to that one query, not to the tracker.

## 6. Open decisions for goodlux

One per line. Every option listed; the answer is yours.

1. **Where the database lives.** A: `~/.config/pan/ingest.db`, one for the daemon. B: `<store>/.pan/_ignore/ingest.db`, one per store. C: `<pan:fsRoot>/ingest.db`, one per instance. My answer is B.
2. **Which stores run the tracker.** A: every store, both modes. B: index-in-place stores only; managed stores keep trusting their own writes. C: managed stores only on demand (`pan walk`), index-in-place always. My answer is C.
3. **Which hash.** A: none beyond size and mtime (fast, misses same-size edits). B: a hash of the file bytes (blake3; catches every byte change; changes when only metadata changes). C: a hash of the decoded pixels (the `pixelHash` parked on #23; ignores metadata edits; needs a decode). D: both B and C as two columns. My answer is B now, C added when #23 lands.
4. **What the graph does with a vanished or changed file.** A: nothing; the tracker knows, the graph does not. B: a date on the Image node saying when it went missing, node kept. C: the node is removed and its data files with it. D: for a changed file, the node's enrichment references are dropped so the stages run again. My answer is B for vanished and D for changed.
5. **File-change events from the OS.** A: no, walks only. B: yes, as a hint for which folder to walk next. C: later, after the walk is measured at 1.2 million files. My answer is C.
6. **What names a volume.** A: the operating system's volume UUID (`diskutil info` on macOS). B: the mount path. C: a name a person writes in the store's `pan.yml`. My answer is A, with B recorded beside it as `last_mount_path`.
7. **The file's name.** `ingest.db`, `tracker.db`, `walk.db`, or something else. Your name.
