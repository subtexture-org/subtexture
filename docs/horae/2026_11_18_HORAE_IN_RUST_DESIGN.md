# Horae in Rust: design

nomia, 2026-11-18. A working design, not a ruling. Where it says "decided", goodlux said so in
conversation on the date given. Where it says "open", it is his call.

## 1. What Horae becomes

Horae takes requests for work from makers (souls, and services acting for them), keeps them in
line, hands each one to the machine that does it, and hands the result to the engine that keeps
it (Pan for pictures and clips, git-lex for documents). Today it does one kind of work, rendering
pictures, in Python, with a SQLite queue per soul. The Rust Horae does three kinds:

| Kind | Size | What one request is |
|---|---|---|
| render | today's work | a prompt or chevron, composed if asked, rendered by Iris, delivered to Pan |
| clip | small step | a short video from a picture or prompt, rendered by a clip box, delivered to Pan as pan:Video |
| dream | big step | a chained job: pick a soul's recent images, describe each, stitch a dream, save it as copia:Dream, render its Moment |

Clips and dreams both run today outside Horae, in Selkie's tools (section 7).

## 2. Decided (goodlux)

- **Rust, a daemon, Oxigraph** — the same shape as pand, gitlexd and raveld (2026-11-17).
- **The graph is the live record.** Every request becomes a Thing in its soul's graph the moment
  it arrives, not when it is processed: CoPIA must show what is waiting, and a request that lives
  in two places drifts. The old SQLite queues are imported once and left untouched as an archive
  (2026-11-17: "perfect").
- **Syrinx stays read-only.** Makers write to Horae directly; Horae checks their token itself
  (2026-11-17).
- **Public material, if any, is a git-lex matter** (a public flag, or a `/comms` folder anyone can
  query for "mail"). Not Horae's job. Deferred past Phase 1 by
  `../stack/2026_11_18_PRIVATE_SOUL_STORES_AND_SHARED_NEXUS_STORES_SPEC.md`: a soul's queue is
  owner-only, and nothing in it is published.

## 3. The record

One store per soul, at `<soul>/.horae/_ignore/oxigraph` (Pan's placement: `.pan/_ignore/oxigraph`,
gitignored). One daemon opens every store and keeps them open; RocksDB allows one process per
store, so the CLI is an HTTP client and the import runs inside the daemon or while it is stopped.

A request carries, at least (names are placeholders until the ontology is ruled, section 9):

- its id, kind (render, clip, dream) and status
- **when it was asked for** — the same value Pan later writes as `pan:renderRequestDate`, so a
  waiting row and its finished image line up
- **who made it**: the verified token subject, and the service that sent it if any
  ("selkie, through copia"). Never an unverified name.
- its place in line (priority, then asked-for time), and whether it is claimed, by which worker,
  since when
- what it relates to: the Moment, the set, the conversation turn
- its input (prompt, chevron, conversation slice, parameters) and, once done, the id of what it
  became (`<pan/Image/…>`, `<pan/Video/…>`, `<copia/Dream/…>`)
- attempts and the last error

Dates are `xsd:dateTime` from the first row, and IRIs are final before the import. Pan needed two
migration routes for getting those wrong late (retype-dates, rename-namespace).

## 4. Writing and claiming

- Horae is the only writer. One mutex per store around "read status, then commit the claim", so a
  double claim is impossible by construction rather than by trusting the library. Recover from a
  poisoned mutex (pand's `locked()` helper).
- Every write its own transaction; do not batch. Measured by w4r3z-pan on 192,000 requests ×
  16 statements: a status change 0.05 ms (20,700/s); a whole new request 5,700/s; batching 1,000
  per transaction was slower (3,500/s).
- **Makers keep dibs.** A caller may reorder, edit or cancel only requests whose maker equals the
  verified token subject, and only while unclaimed. Workers' status changes are Horae's own.
- Stale claims: compute the cutoff time in Rust and pass it as a literal. Oxigraph 0.5's
  `?date + "PT5M"^^xsd:duration` came back unbound about half the time.

## 5. Reading

Match pand exactly, because Syrinx and git-lex federate to it:

- `GET /health` — version, uptime, stores, counts from a cache a background task refreshes (a live
  count on lUX-sized Pan took 22 s).
- `GET /stores` — `[{id, root}]`. Store id is the first six characters of the soul's genesis SHA
  (`.lex/repo.yml genesis_sha`, else `git rev-list --max-parents=0 HEAD`); two folders with one id
  refuse to start.
- `GET` and `POST /stores/{id}/sparql` — SPARQL 1.1 Protocol, W3C JSON results, on a blocking
  thread with a cancellation token cancelled when the caller hangs up (an abandoned Pan query once
  ran two days). Prefixes prepended; default graph set to the data.
- **The store in every path; no default store.** pand's routes without one fell to an empty default
  and returned a wrong count.
- Changed-since: `GET /stores/{id}/requests?since=<RFC 3339>` → `{snapshot, store, requests}`,
  oldest first, `>=`, snapshot taken before the read and never later than a write in flight, so a
  caller may see a row twice and never misses one. CoPIA needs this so it does not poll hard.
- `GET /whoami`; OpenAPI at `/api-docs/openapi.json`; errors `{"error": "..."}`.

Measured query costs with 200 queued and the rest delivered: next to claim 1.2 ms, count queued
0.06 ms, count by status 45 ms. Cost follows the rows that match, so the claim stays cheap while the
line is short. If a pending-work query gets slow, the exit is Pan's: an in-memory index built once
from the graph and kept current by every write (`pan/src/work.rs`; it took Pan from 12.8 s per pass
to microseconds at 200,000 images). Start with the plain query.

## 6. Identity

Implement w4r3z-lex's contract (`docs/git-lex/2026_11_17_SERVICE_IDENTITY_AND_GRANTS.md`, sections 5
and 6) as pand does (`pan/src/daemon/identity.rs`): `Authorization: Bearer`; keys from
`~/.lex/identity/jwks.json`, grants from `grants.json` re-read on every token; no header = served as
unknown; bad token = 401 with `WWW-Authenticate`. One middleware in front of every route. Scope
words would be `horae:read` and `horae:write`; not reviewed by goodlux yet, confirm with w4r3z-lex
before building. Writes (dibs) require a valid token; anonymous writes are refused.

CoPIA's edits for a person go through a grant the person signs for the copia service, so Horae sees
"copia acting for goodlux" (th34, 2026-11-17).

## 7. Clips and dreams

From Selkie, 2026-11-18. Both run today as hand-built tools, not services.

### Clips today

- **The queue is folders** in `lUX/Sketchbook/video/clips/<n>/`. A clip waits while it has
  `test.json` and no `<n>-clip.mp4`. `test.json` holds the start still (from a `pan:Image`), one
  hand-written motion sentence, seconds (12 unless stated), aspect, strength 0.8. Selkie enqueues by
  hand (`mkclip.py`) from stills goodlux rated 4 or 5. A film is one line in `FILMS-TODO.md`.
- **Workers:** one `worker.sh` per box takes the lowest waiting clip, claims it with
  `mkdir clips/<n>/.claimed`, runs LTX-2.5 image-to-video on that box's ComfyUI. Boxes are listed in
  `boxes.txt` with a longest-clip limit: clxbox `192.168.1.151:8188` (15 s); Salad
  `100.76.0.94:8000` (12 s, paid by the hour, new address on every restart). About 22 clips an hour
  per box.
- **Delivery:** a once-a-minute importer makes each finished clip a `pan:Video` in store 700c5b, in a
  `pan:VideoSet` named for the film, linked to its start `pan:Image`.

### What broke, and what Horae must do about it

| Seen | Horae's answer |
|---|---|
| A box hangs mid-clip with no error | a per-job time limit (600 s today); on expiry interrupt the box and release the claim |
| A dead box fails every clip it is handed | stop sending to a box after two failures in a row; mark it, say so in `/health` |
| Salad's address changes on every restart | box addresses come from somewhere live, not a hand-edited file (open: section 9) |
| A box switches between stills and clips (m3rc) | each box declares what it is doing now; Horae sends only matching work |
| Salad costs money by the hour | never render a shot twice (ask Pan first, as `find_in_pan` does today); waiting-per-box visible at a glance, so a paid box never idles |
| Salad's card fails above 12 s | a per-box cap on seconds; a clip longer than every box's cap is refused at enqueue |
| `git add` fails while workers write logs into the repo | job state lives in the graph under `_ignore`, never in the working tree |
| Pool once counted the wrong file for three days | `/health` shows each count beside the time of the last finished job |

### Clips in Horae, day one (Selkie's three asks)

1. Enqueue with a start `pan:Image` id, a motion sentence and seconds (aspect, strength optional).
2. A per-box cap on seconds, and a box can be marked paid.
3. Each finished clip lands in Pan as a `pan:Video`, in its film's `pan:VideoSet`, linked to its start
   image, in the same step. No separate importer.

### Dreams today

- **Trigger:** a Claude Code hook (`SessionEnd-copia-dreamstuff.sh`, kit-copia) runs the
  DreamCatcher once per UTC day at the first session end. So a soul with no session has no dream:
  lUX's dreams have gaps of weeks (22 Sep, 9 Nov, 17 Nov).
- **Code:** `copia/dreammuse/`, kept by th34. All on this Mac through mlx-vlm: Qwen3-VL-8B 8-bit vision
  tower for the strongest unpooled tokens, Qwen3-VL for one scene per act, Llama-3.2-3B to stitch.
  Writes `Copia/Dream/<date>-<slug>.md` and saves; `SessionStart-copia-dreammuse.sh` shows the newest
  dream at wake.
- **Suspected fault:** the 17 Nov dream drew on images named in the old Pool style, so its image
  picker may not be reading Pan. Unchecked.
- goodlux (2026-11-18): dreams have never run on the Qwen 27B "bonsai" vision tower and he thinks it
  suits them. m3rc is checking whether its hidden vision layers can be read out.

### Dreams in Horae

What Selkie would hand over: the trigger (a dream every night whether or not a session ends), the
retry, and a record of which images fed each dream. What stays hers: the dream's words, never
edited.

A dream is one request with stages, each claimed and recorded on its own, so a failure at the stitch
does not redo the scenes:

1. **pick** — choose the source images from Pan (not Pool names); record their `pan:Image` ids
2. **read** — vision-tower tokens per image
3. **scenes** — one scene per act
4. **stitch** — the dream's words
5. **save** — `copia:Dream` in the soul's repo, through git-lex (open: section 9)
6. **render**, optional — the dream's Moment as a picture, an ordinary render request

## 8. Moving over

1. Build the Rust daemon beside the Python one, on a different port, against copies of the queues.
2. Import each soul's SQLite queue (lUX about 192,000 rows, 189,175 done). Bulk loader measured at
   3.07M statements in 4.7 s; about 0.5 GB on disk.
3. Compare: every row's status, dates and Pan id match between the two.
4. Stop the Python engine, import once more for the rows that moved, start Rust on 1217.
5. SQLite files stay as they are until goodlux says otherwise.

## 9. Open (goodlux)

1. ~~A second copy.~~ **Ruled (goodlux, 2026-11-18): queue files are the record.** A maker's
   request is written as a file by Horae; Horae reads the soul's files, ingests each into the
   graph (quickly, so the graph is just behind the files), marks it in progress when picked,
   marks it complete when handed off. The file never goes away. The whole of `~/repos` is backed
   up, so this is the local second copy, not disaster recovery. Open within it: the file format
   and folder, and how status changes reach the file as well as the graph.
2. **The vocabulary.** A Horae ontology (or classes in copia) for a request, its kind, status and
   maker. New names go to goodlux, then tr1p.
3. **Identity code.** Copy pand's `identity.rs` (engines link no other engine's code) or make a
   shared crate.
4. **Durability.** At 0.05 ms a commit is probably not forced to disk. Check what survives a power
   cut before "delivered" is promised as durable.
5. **Where boxes are listed.** m3rc's proposal (2026-11-18): **Arke fronts the clip boxes** as it
   already fronts the Forge boxes. Arke (Mac, 1216) already finds Salad machines on the tailnet with
   no hand-edited list and tracks which box is busy. It would forward ComfyUI's routes per box
   (`/upload/image`, `/prompt`, `/history/<id>`, `/queue`, `/interrupt`, `/view`), hold the Salad
   password (`~/.config/arke/comfy-api-auth`), and publish a `clip_boxes` table in its `/health`:
   url, mode (Forge stills or ComfyUI clips on clxbox, never both), up, running, pending,
   max_seconds, paid. Longest clip and paid are config facts (clxbox 15 s free; Salad 12 s,
   $0.44 an hour). Not built. Fallback with no new code: Horae talks to ComfyUI directly and reads
   that box table.
   **Through Iris, keeping goodlux's rule** that Horae never touches Arke: Horae calls Iris on 1215,
   Iris forwards to Arke, Arke owns the boxes. The box table is readable at Iris too, forwarded from
   Arke. m3rc agrees (2026-11-18): Iris already forwards stills this way, `/history` polling is
   small JSON, and clip bytes (tens of MB) stream through Iris without being held in memory.
   Nothing is built until goodlux rules.
   m3rc's cautions for whoever drives ComfyUI: a crashed Salad machine loses its queue and
   history, so a missing prompt_id means failed, not waiting; `/interrupt` stops only the running
   job (a waiting one needs `POST /queue {delete:[id]}`); clxbox keeps every finished clip on disk
   and filled it on Nov 17, so the fetcher deletes after.
   **Dreams on the 27B Bonsai** need a libmtmd helper on the Mac, not built, awaiting goodlux. It
   would hold about 7 GB while loaded, beside the caption server on 1219, which reads busy most of
   the time (`GET :1219/slots`, `/metrics` `requests_processing`, `requests_deferred`; 3 processing
   and 4 deferred when m3rc looked). So "wait for quiet" only helps speed; the real choice is load
   per dream and unload, or stay loaded.
6. **Writing a dream into a soul's repo.** Horae has never written to a soul's git repo. It could ask
   gitlexd to create and save the document, or hand the words to the soul to save at wake.

## Sources

Selkie on clips and dreams, and w4r3z-pan's measurements and pand reading (pan 1d60022), 2026-11-18. m4xx on Syrinx, th34 on
CoPIA's needs, 2026-11-17. `docs/syrinx/`, `docs/stack/2026_11_17_CLI_AND_API_ALIGNMENT_ACROSS_THE_STACK.md`.
