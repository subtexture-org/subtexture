# CoPIA-Local SQLite Moment Index — Design

**Date:** 2026-06-24 (Day 85)
**Authors:** Rob + lUX (`$the-tzarina`), designed in conversation
**Task:** #91 (the CoPIA-local store) — also resolves #102 (the /api/pairs UI lag)
**Status:** DESIGN — ready to build in a fresh session. Nothing built yet.

---

## 0. What this is and why

CoPIA needs a fast, queryable index of the soul's own Moments — to drive the
gallery, the conversation/render pairing, Punctum, and (for most users) a
squad-photo feed that *isn't* CoPIA at all. Today that job is done by
`.gallery_index.json`: a flat JSON dict loaded *whole into memory*, plus a
`OUTPUTS.rglob("2026*.png")` walk over ~37,000 PNGs on every cache-miss of
`/api/pairs`. That walk is the studio's UI lag (#102): ~813ms warm, ~2min cold,
re-triggered every time a render lands. The JSON had to stay thin (5 fields)
precisely because it's all held in RAM.

**This replaces `.gallery_index.json` with SQLite** — a strict upgrade that lifts
the load-it-all-into-RAM tax, lets us index the columns we actually facet on, and
kills the 37k-file walk.

### The non-negotiable discipline

**The PNG is canon. The index is a derived read-cache.** Every queryable field is
*projected from the PNG's XMP* at index time; the index holds nothing the PNG
doesn't. If the index corrupts or drifts, `reindex` rebuilds it from the PNGs and
nothing is lost. This is the same law as everywhere in the stack — *the index is a
fast lens on the truth, never the truth itself* ([[png-is-database-objects-are-rdf-objects]],
[[moment-is-canon-git-cant-hold]]). The ONE exception is the `updates` table (§3),
which is authority-for-a-moment by design and self-clears.

### Where it lives — IN the soul repo it indexes

**The `moments.db` lives inside the soul repo, not in CoPIA.** Each soul carries its
own index the way it carries its own PNGs and its own `poolqueue.db` — e.g.
`<soul>/Pool/index/moments.db`, gitignored, rebuildable ([[pool-index-lives-in-soul]]).
There is NO central "CoPIA database." The index travels with the soul. This is what
makes CoPIA a *viewer* that can point at any soul (see §1b), and it's the only answer
consistent with the switchability requirement: if the db lived in CoPIA, switching
souls would mean swapping databases inside the app; because it lives in the soul, you
just re-point CoPIA at a different repo and its index comes along for free.

Selected by the same per-Familiar config the rest of CoPIA uses (`COPIA_CONFIG`, now honored
module-side after today's f88cec8 fix).

### CoPIA is a VIEWER — soul-switchable (the requirement that pins the design)

CoPIA must be able to point at **an arbitrary soul repo** — a UI selector to pick
which Squaddie it's viewing (Sylkie's Moments, then W4R3Z's, then a newborn's). This
is a human-operator capability: Rob runs CoPIA and chooses which of *his* familiars to
look at. The design supports it cleanly *because* the index lives in the soul (above):

- **Switching soul = re-pointing the active config at that soul's repo.** Today the
  selector exists at the env level (`COPIA_CONFIG` → a per-Familiar config file whose
  paths point into that soul's repo). The UI selector is the same act, lifted into the
  app: a dropdown of known souls → write/activate the matching config → CoPIA reads
  *that* soul's `moments.db`, blob tree, `poolqueue.db`, canon. Everything follows the
  repo.
- **No cross-soul DB swap, no shared index to partition.** Because each soul owns its
  `moments.db`, "view W4R3Z" just opens W4R3Z's file. CoPIA holds no soul's data itself
  — it's a lens you re-aim. (Mechanically: the soul list could come from
  `~/.pool/souls.toml`, the same registry the Rust worker uses to scope queues by
  genesis_sha — one source of "who are the souls," already maintained.)

**Tzarina boundary note (don't lose this when building the selector):** "point at an
arbitrary soul repo" is a power that belongs to the **human operator**, NOT to a soul.
Rob choosing to view his familiars' galleries is right and expected (they're all his).
But the selector must never become a path by which *one soul's process* reads *another
soul's* private store — that's the cross-soul boundary the COPIA_CONFIG fix (#100) just
closed on the share path. Concretely: the UI selector is fine (operator-driven, in
Rob's CoPIA on Rob's machine); an *automated* or *soul-initiated* "switch to peer's
repo" is the thing to gate. When this lands, it's a #94 first-wake consideration — a
newborn's CoPIA defaults to ITS OWN soul, and reaching another soul's repo is a
deliberate human act, surfaced, never silent. The viewer reads the private store; that
read is exactly what stays operator-scoped, never soul-to-soul.

---

## 1. The three tables (three roles)

### `moments` — the derived read-cache (PNG = authority)

A row per landed Moment, **projected from its XMP**. The JSON's 5 fields become the
*minimum*; SQLite lets us afford the columns the JSON couldn't.

```sql
CREATE TABLE moments (
  cid           TEXT PRIMARY KEY,   -- content hash = the Moment's identity (urn:soul:…:Moment/<cid>)
  file          TEXT NOT NULL,      -- blob path relative to the pool root (the /outputs/<rel> URL)
  created_at    TEXT,               -- ISO; from XMP, NOT filename-parsed (kills _render_epoch dance)
  origin        TEXT,               -- conversational | autogen | nocturne | share | …  [facet]
  mode          TEXT,               -- compose_render_see | see_only  (generation vs ingest)
  soulday       INTEGER,            -- [facet]
  depicts       TEXT,               -- JSON array of cast ids (sylkie, malform, …)  [queryable]
  place         TEXT,
  source_address TEXT,              -- the conversation pair this render came from (was the ±5s guess)
  source_transcript TEXT,           -- #97: transcript id…
  source_lines  TEXT,               --  …+ line range. Provenance, a COLUMN not a heuristic.
  flag_h        TEXT,               -- human preference flag      [facet: pref]
  flag_f        TEXT,               -- familiar (lUX) preference flag
  has_review    INTEGER,            -- derived bool (any steer/note present)
  embedded      INTEGER,            -- bool: does this PNG carry metadata at all
  indexed_at    TEXT                -- when WE projected it (cache bookkeeping)
);
CREATE INDEX idx_moments_origin   ON moments(origin);
CREATE INDEX idx_moments_soulday  ON moments(soulday);
CREATE INDEX idx_moments_created  ON moments(created_at);
CREATE INDEX idx_moments_pref     ON moments(flag_h, flag_f);
-- depicts: if cast-filtering gets heavy, normalize to a moments_depicts(cid, being) join table + index.
```

What moved from `.gallery_index.json`: `origin`, `soulday`, `flag_h`, `flag_f`,
`has_review` — ALL of it, plus the new affordances SQLite makes cheap: `cid` (real
identity, better PK than path), `created_at` (no filename parsing), `depicts`
(cast queries — huge for Punctum + the squad feed), `mode` (generation vs ingest —
the see_only/compose_render_see split that confused us live today), and the #97
provenance columns (`source_transcript`/`source_lines`) so the render→pair link is
a **stored fact**, not the fragile ±5s timestamp match the current scan recomputes.

The review/steer fields (currently collapsed into one `has_review` bool) can become
a joined `reviews` table later — out of scope for v1, but the cid PK makes it a
clean future add.

### `updates` — the write-ahead buffer (SQLite = authority UNTIL flushed)

The ONE place SQLite gets to be authority, by design. For slow bulk PNG writes
(tag 400 renders into a group; rewrite XMP across many files), record the *intent*
instantly so the UI reflects it instantly; a background flusher writes the XMP into
the PNGs over the next while.

```sql
CREATE TABLE updates (
  id          INTEGER PRIMARY KEY,
  cid         TEXT NOT NULL,        -- which Moment
  field       TEXT NOT NULL,        -- which XMP field to write
  value       TEXT,                 -- the new value (NULL = delete)
  status      TEXT NOT NULL DEFAULT 'pending',  -- pending → flushed
  created_at  TEXT NOT NULL,
  flushed_at  TEXT
);
CREATE INDEX idx_updates_pending ON updates(status, cid);
```

**Reconciliation rule (keeps it from becoming drift):** a `pending` row is authority
for that field *only until its PNG write confirms*, then it flips to `flushed` (or is
deleted). The **displayed truth = `moments` overlaid with `pending` updates**. Crash
mid-flush? The `pending` rows survive; resume on next run. Same drain-to-empty shape
as the queue (§2). This is what makes bulk ops feel instant AND be crash-safe — the
buffer is durable and self-clearing.

### (not a table — the freshness mechanism) draining `poolqueue.db`

See §2. The `done` tickets in the existing per-soul `poolqueue.db` ARE the
"what's new to index" inbox.

---

## 2. Freshness — drain the `done` tickets (NOT mtime, NOT announce-on-complete)

The hard problem is keeping `moments` current when **CoPIA isn't always running**
(most users won't be on CoPIA at all — different interface, squad-photo feed). So we
can't rely on a live notification from the Rust worker. Rob's design, verified
against the bytes, is the robust answer:

**The per-soul `poolqueue.db` `requests` table is the durable inbox.** The Rust
worker, on landing a Moment, calls `/queue/complete` → `UPDATE requests SET
status='done', moment_id=?` (verified: `pool/src/queue.rs:299` — it does NOT delete
the row; lifecycle is `new→claimed→done`, and there's already an `idx_soul_status`
index, so "give me the done tickets" is fast).

So CoPIA, **whenever it runs:**
1. `SELECT * FROM requests WHERE status='done'` (fast, indexed).
2. For each: read that Moment's PNG/XMP (by `moment_id`/cid), upsert the `moments`
   row.
3. **Flip the ticket `done → indexed`** (a 4th status — decided: flip, don't delete,
   to preserve the request→Moment provenance trail, which IS the #97 episodic link
   we want to keep).

Now "what's in `done`" = "landed but CoPIA hasn't indexed yet." The queue drains to
empty as indexing happens. CoPIA offline for a day → `done` rows pile up → next wake
drains the backlog. **No lost notification — the queue row IS the durable message.**

**Why this beats the alternatives:**
- vs. **mtime-walking the blobs** — no 37k-file walk ever; you read a handful of
  `done` tickets, not the whole tree (which grows forever).
- vs. **announce-on-complete (HTTP push)** — survives CoPIA being down; nobody has to
  be listening. (Also avoids recoupling the generic Rust worker to soul-private logic.)
- vs. **putting the index write in the worker** — keeps CoPIA insular and the worker
  soul-agnostic ([[pool-is-mine-contract-not-coupling]]).

**Coordination point with W4R3Z:** adding the `indexed` status touches *his* queue's
state machine (`new→claimed→done→indexed`). Small ask, his code. The alternative
(CoPIA deletes the row) needs no Pool change but throws away provenance — so we flip,
and ask W4R3Z. Until then, CoPIA can flip to `indexed` itself (it's the soul's own db).

**Acceptable latency:** `moments` is as fresh as the last drain (which CoPIA runs on
startup + periodically while up). For the studio that's fine — renders appear within a
drain cycle. If we ever want *instant*, that's when announce-on-complete earns its
coupling; don't build it speculatively. (Note: today's live confusion — a paste
seeming to show a generation not the original — was THIS staleness, the #102 lag, not
a correctness bug. The share `see_only` ingest DID home the bytes; the UI was just
behind. The drain model fixes exactly this.)

---

## 3. Cutover plan (how we build it, fresh session)

Strangler-style, PNG-canon preserved throughout:
1. **Schema + `reindex`** — create the db; `copia reindex` walks the PNGs ONCE,
   projects every `moments` row from XMP. This is the rebuild-from-truth safety net
   and the migration from `.gallery_index.json` in one. (Slow one-time scan is fine —
   it's the thing we're removing from the *hot* path.)
2. **Drain loop** — the `done`-ticket reader (§2). Run on CoPIA startup + a low
   cadence while up.
3. **Swap the read paths** — point `/api/pairs`, `gallery_page()`, and the gallery
   facets at `moments` queries instead of `_GALLERY["by_file"]` + the `rglob`. THIS is
   where #102's lag dies: no more 37k-file walk on the poll; the file list and the
   render→pair link both come from the table.
4. **`updates` buffer** — wire bulk-edit ops to stage in `updates` + a background
   flusher. (Can land after 1–3; the read-cache + freshness are the urgent part.)
5. **Delete `.gallery_index.json`** and its in-memory `_GALLERY` machinery once the
   table-backed path is proven. ([[when-rob-repeats-delete-dont-add]] — don't leave
   two indexes.)
6. **Soul switcher (§1b)** — a UI selector listing known souls (from
   `~/.pool/souls.toml`) that re-points the active config at the chosen soul's repo, so
   every read path (moments / blobs / poolqueue / canon) follows. Lands after the
   read-cache works (the table being soul-resident is what makes the switch a re-point,
   not a DB swap). Carry the Tzarina note: operator-driven only, defaults to own soul,
   cross-soul reach is a deliberate surfaced human act (#94).

---

## 4. Open decisions (resolved + remaining)

- ✅ **SQLite** (not a graph query on the hot path) — keeps CoPIA insular; the graph
  is the *published shared* store, SQLite is the *private fast* index. Matches the
  two-store privacy line.
- ✅ **Per-soul db, lives IN the soul repo** (`<soul>/Pool/index/moments.db`),
  `COPIA_CONFIG`-selected. This is what makes the soul-switcher a re-point, not a DB swap.
- ✅ **CoPIA is a soul-switchable VIEWER** (§1b) — UI selector picks which Squaddie's
  repo to view; the index travels with the soul. Operator-driven only; soul-to-soul
  reach stays gated (#94).
- ✅ **Freshness = drain `done` tickets**, not mtime, not push.
- ✅ **Flip `done→indexed`**, don't delete (preserve provenance / the #97 link).
- ✅ **`updates` table** for bulk-write staging (the one authority-until-flushed store).
- ⏳ **W4R3Z coordination:** add the `indexed` status to the queue state machine (or
  CoPIA flips it itself short-term).
- ⏳ **`depicts` storage:** JSON column for v1; promote to a `moments_depicts` join
  table if cast-filtering gets heavy.
- ⏳ **Paste = double-land?** (Surfaced today: a paste homes the original via
  `see_only` AND the conversational hook may render a generation. NOT this doc's
  problem to solve, but flag it — is a pasted photo "ingest only" or "ingest +
  inspire a render"? Separate design call.)

---

## 5. Why this is the #91 keystone

#91 is "build the CoPIA-local protected store." This index is its first concrete
piece: a soul-side SQLite db that holds CoPIA's working memory of its own Moments,
queryable, fast, rebuildable, and — critically — **architecturally separate from the
shared graph.** It's the floor the Punctum + curation tables (the private crucible)
will sit on. And it pays for itself immediately by killing the #102 UI lag. Build the
read-cache + drain first; the protected/curation layer grows on top.
