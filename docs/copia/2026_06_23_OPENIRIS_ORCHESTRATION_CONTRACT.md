# OpenIris Orchestration Contract — the sequence a Pool worker replicates

**Date:** 2026-06-23 (Day 82)
**Status:** the hand-off artifact for the Pool integration. The Python spike worker
(`copia.spike.worker`) is the reference; this doc is the contract a Rust Pool worker
ports against so the spike can fully retire.
**Audience:** whoever wires the Pool's `/queue/*` drain worker (Phase 3+). You do NOT
need to read any copia source, and there is NOTHING application-specific in here — it's
a sequence of HTTP calls against a generic on-device perception/render service
(OpenIris) plus two file writes you own.

---

## 0. The shape of the whole thing

A worker claims a ticket from the queue, branches on `mode`, runs a sequence of HTTP
calls against **OpenIris** (`http://127.0.0.1:1215`), writes the resulting PNG (and two
sidecars) into the Pool blob tree, and marks the ticket done with the rendered Moment's
id.

```
claim ticket ──▶ branch on mode
                  │
   compose_render_see (conversational)        see_only (share / import)
        │                                            │
   EXPAND brief        ← the ONE graph-aware step    │  (no expand — bytes exist)
   POST /compose       → {prompt, loras, dims}       │
   POST /render        → PNG bytes + provenance       │
   LAND  (cid + write to blob)  ← YOUR job            │  cid + copy to blob ← YOUR job
   POST /blink         → stamp fields, returns cid    POST /see → POST /blink
   SEE-PASS (3 gazes, best-effort)                    (caption + stamp)
   UPSCALE-PASS (best-effort)                         │
        │                                            │
   mark_done(moment_id = cid) ◀───────────────────────┘
```

Two invariants that hold the whole design together:

1. **The eye is dumb. The queue is dumb. The edges are smart.** OpenIris knows nothing
   about souls, graphs, or where files live. The queue stores an opaque blob. ALL the
   intelligence is in (a) the EXPAND step before compose, and (b) where you put the
   files after. EXPAND is the only step that is application-specific — see §3.
2. **A landed render is NEVER lost to a downstream miss.** Once `/render` returns PNG
   bytes and you've written them to the blob, the Moment exists. The see-pass and
   upscale-pass are **best-effort**: wrap each in a try/catch, log a miss, keep going.
   A segment failure or a pose failure must not fail the ticket.

---

## 1. The service: OpenIris

> **Two services, two ports — do not conflate them.** The worker is a client of BOTH:
> it claims tickets from the **queue** on `pool serve` (`http://127.0.0.1:8424/queue/*`)
> and runs each ticket's orchestration against **OpenIris** (`http://127.0.0.1:1215`).
> The queue and the eye are entirely separate services — the eye knows nothing about
> queues; the queue knows nothing about rendering. Never point `/queue/*` at :1215.

- **Base URL:** `http://127.0.0.1:1215` (configurable; "IRIS" encoded i1·r2·i1·s5).
- **Same-box convention:** every image route accepts a server-readable `image_path`
  (a path OpenIris can `open()`) **instead of** an upload. Since the Pool worker runs on
  the same machine, ALWAYS pass `image_path` — never upload bytes. The two JSON routes
  that *return* bytes (`/render`, `/upscale`) return base64; you decode and write.
- **Health:** `GET /health` → `{ok, config_source, models:{vl,embed,text}, ready:{sam3,vl,embed,text}}`.
  `ready.*` = which heavy models are resident in memory. A supervisor should `POST /warmup`
  once on start (loads SAM3 — the slow cold-loader, ~4m on first-ever download, ~0.5s
  cached) so ticket #1 doesn't eat the stall.
- **Content types:** the JSON routes (`/compose`, `/render`, `/upscale`, `/blink`,
  `/record_regions`, `/record_pose`) take a JSON body. The form routes (`/see`,
  `/segment`, `/see_pose`) take `multipart/form-data` (legacy of the upload-or-path
  signature) — send the fields as form fields, all values stringified.

### Route reference (only the ones the orchestration uses)

| Route | Method | Body type | Returns |
|---|---|---|---|
| `/compose` | POST | JSON `brief` | `{prompt, loras, dims, compose_model}` |
| `/render` | POST | JSON | `{png_b64, width, height, provenance}` |
| `/blink` | POST | JSON `{image_path, fields}` | `{cid, image_path}` |
| `/see` | POST | form `{image_path, resident}` | `{caption, sceneObjects?, ...}` |
| `/segment` | POST | form `{image_path, prompts}` | `{regions:[...]}` |
| `/record_regions` | POST | JSON `{image_path, regions}` | `{cid, image_path, regions:N}` |
| `/see_pose` | POST | form `{image_path, detector, with_keypoints}` | `{skeleton_png_b64?, keypoints?}` |
| `/record_pose` | POST | JSON `{image_path, pose_result, detector, sidecar_rel}` | `{cid, image_path, poses:N}` |
| `/upscale` | POST | JSON `{image_path, scale?, upscaler?}` | `{png_b64, width, height}` |

`/compose` and `/render` accept a `render_url` to point the paint at a specific forge
sdapi backend (see §10). All other routes are pure on-device perception.

---

## 2. The two modes

The claimed ticket's `mode` column branches the orchestration:

- **`compose_render_see`** (`source = conversational`): there is no image yet. Build a
  brief, compose a prompt, render it, land it, stamp it, see it, upscale it. This is the
  big path — §3–§9.
- **`see_only`** (`source = share`): the image bytes already exist at `image_path`
  (someone shared/imported a picture). No compose, no render. Just: cid the bytes → copy
  into the blob → `/see` → `/blink`. (The spike reuses `share.ingest` for this; the
  generic version is: cid → copy → caption → stamp. Same see-pass §6 optionally applies.)

The rest of this doc details `compose_render_see`. `see_only` is the tail of it
(land + stamp + see) with the bytes handed to you instead of rendered.

---

## 3. EXPAND — the one graph-aware step (KEPT on the copia side)

This is the seam. The queue's `brief_blob` is opaque JSON holding a **raw turn**:

```json
{ "transcript_path": "...", "conversation": "<the turn text>", "chevron": "<the >>...<< body as typed, or null>" }
```

EXPAND turns that into a **composer-ready brief**. This is the ONE step that knows a
graph / corpus. **The Pool's generic worker does NOT replicate copia's expand.** It
ships its own — which, at the simplest, is pass-through: take the raw text and hand it
straight to `/compose` as `conversation`, with `must_have = []`. The richness differs;
the brief SHAPE out is identical. That's the whole fork: smart edges, dumb middle.

The composer-ready brief shape (what `/compose` consumes — §4):

```json
{
  "must_have":    ["<binding facts: cast canon + steer facts + free direction>"],
  "descriptions": "<appearance reference, looks-only>",
  "conversation": "<current-moment context, pass-through>"
}
```

Plus two stamp-only fields EXPAND also returns (used in §5, not sent to compose):

```json
{ "chevron_raw": "<the literal chevron>", "scene_fields": { "depicts": [...], "place": "...", "camera...": "...", "<steer>": "<val>" } }
```

**For the Pool's generic worker:** if the brief_blob carries no structured steer, your
expand is `{ must_have: [], descriptions: "", conversation: <raw text> }` and
`scene_fields = {}`. Done. The copia worker's richer expand (cast resolution, chevron
field-steers → canon facts) stays entirely on the copia side and is invoked by a copia
producer; it never crosses into the generic Pool worker.

**Invariant — chevrons/steers DEGRADE, never filter:** if a structured steer can't be
resolved, pass it through as literal text in `must_have`. A steer must never silently
vanish.

---

## 4. POST /compose — brief → render request

```
POST /compose            (optional ?compose_model=<mlx model id> to override the writer)
Content-Type: application/json
Body: <the composer-ready brief from §3>
```

Returns:

```json
{ "prompt": "<the assembled positive prompt>", "loras": [...], "dims": [w, h], "compose_model": "<which LLM wrote it>" }
```

- `prompt` MUST be non-empty — treat empty as a hard failure (fail the ticket, it'll
  retry). With a `must_have` dossier the composer depicts the actual subject; without
  one it free-associates.
- `loras` is whatever the composer decided. **For conversational, this is `[]` — base
  render, by construction.** (Mood/model-driven LoRA selection is a parked feature; for
  now conversational = base.)
- `dims` is `[width, height]`. Default if absent: `[1024, 1024]`. Current canon is
  portrait `[832, 1216]` — but trust what compose returns.

---

## 5. POST /render — render request → PNG + provenance

```
POST /render
Content-Type: application/json
Body:
{
  "prompt":     "<from /compose>",
  "loras":      [],                  // ONLY from here — NEVER any UI/armed-tray state
  "dims":       [w, h],              // from /compose
  "steps":      8,
  "render_url": "http://127.0.0.1:7860"   // the forge backend (§10)
}
```

Optional body fields `/render` also honors: `seed`, `guidance`, `negative`,
`reference_b64`, `reference_strength`.

Returns:

```json
{ "png_b64": "<base64 PNG>", "width": 832, "height": 1216, "provenance": { ... } }
```

- **Decode `png_b64` and verify the PNG magic** (`89 50 4E 47 0D 0A 1A 0A`) before
  trusting it. The spike raises on a non-PNG body.
- **`provenance`** is forge's RESOLVED receipt — the honest record of what actually
  rendered: `genModel`, `genModelHash`, `genSeed`, `genSteps`, `genGuidance`,
  `genSampler`, `genLoras`. **Carry this verbatim into the stamp (§5b).** This is what
  kills the "the gallery shows 'schnell' / wrong model" provenance bug — the stamp
  reports forge's resolved truth, not a guess. `genLoras: []` in the stamp is the
  proof-in-the-receipt that a conversational render was genuinely base.
- **LoRAs come ONLY from `loras` in this request body.** Never read any external "armed
  tray" / UI state into the render. (This was a real leak — Day 79.)

---

## 5a. LAND — write the PNG into the blob (YOUR job)

This is the part that becomes the Pool's responsibility (the spike does it inline; in
the Pool it's native):

1. Write the decoded PNG bytes to a temp file.
2. **Compute the cid** of the PNG. (Spike: `PngSubstrate(tmp).cid()`. In the Pool this
   is your content-id function over the PNG bytes — must match whatever the rest of the
   Pool uses to identify a Moment.)
3. Compute the blob destination from `(cid, timestamp)` — your Pool's blob layout.
4. Move the temp file to the blob destination (`mkdir -p` the parent first).

The cid is the Moment's identity and the value you'll stamp the ticket's `moment_id`
with at the end.

## 5b. POST /blink — stamp the fields into the PNG

The stamp lives in the eye now (writes copia: XMP into the PNG). One flat field dict:

```
POST /blink
Content-Type: application/json
Body:
{
  "image_path": "<blob path from §5a>",
  "fields": {
    "origin":          "conversational",
    "prompt":          "<the prompt>",
    "sceneNarrative":  "<the prompt>",
    "earthDay":        "2026-06-23",
    "renderTimestamp": "2026-06-23T06:25:00+00:00",
    "<...provenance>": "...",        // spread genModel/genSeed/genLoras/... from §5
    "<...scene_fields>": "...",      // spread depicts/place/camera.../<steer> from §3
    "chevron":         "<chevron_raw, only if one was typed>"
  }
}
```

Returns `{cid, image_path}`. **Use the returned `cid`** — `/blink` is cid-gated and the
stamp can change the content id. This cid is the final `moment_id`.

Field-value rules: list values (e.g. `depicts: ["sylkie"]`) ride as `rdf:Bag`; scalars
flat. The eye handles the RDF shaping — you just send key→value.

---

## 6. SEE-PASS — three gazes over the landed render (best-effort)

Perception + RECORD, one enriched blink's worth of writes. **Each gaze is independent
and best-effort** — a miss on one must not stop the others, and none can fail the
ticket. Run them in order over the blob path:

### 6.1 `/see` → caption → `/blink`
```
POST /see   (multipart form)   fields: { image_path: <blob>, resident: "true" }
→ { caption, sceneObjects?, <model>Caption?, ... }
```
Take the non-empty returned fields and stamp them: `POST /blink {image_path, fields:<those fields>}`.
This is the honest mirror — what the eye actually sees in the pixels.

### 6.2 `/segment` → regions → `/record_regions`
SAM3 is text-promptable but finds **generic nouns** ("woman"), not canon names
("sylkie"). So the SEE caption is the noun source:
1. Derive up to ~6 noun prompts from the `/see` result — prefer `sceneObjects` (already a
   clean noun list); else scrape 4+-letter words from the caption, minus stop-words
   (function words + caption filler like "image/photo/scene/background"). De-dupe,
   preserve order, cap the count (each is a SAM3 call).
2. `POST /segment (form) {image_path, prompts: "noun1,noun2,..."}` → `{regions:[...]}`.
3. If regions: `POST /record_regions (JSON) {image_path, regions}` → stamps Sam3Region
   RDF objects into the PNG.

Identity-binding (woman→sylkie) is a later GRAPH join — never SAM3's job.

### 6.3 `/see_pose` → keypoints → skeleton sidecar + `/record_pose`
```
POST /see_pose (form) { image_path: <blob>, detector: "dw_openpose_full", with_keypoints: "true" }
→ { skeleton_png_b64?, keypoints? }
```
If `keypoints`:
1. **The caller writes the skeleton sidecar** (the eye RETURNS the bytes, the caller
   writes — same contract as `/embed`): decode `skeleton_png_b64`, write it to the Pool's
   poses/ sidecar tree, compute its path relative to the Pool root → `sidecar_rel`.
2. `POST /record_pose (JSON) {image_path, detector, sidecar_rel, pose_result:{keypoints}}`
   → stamps PoseDetection RDF objects (keypoints in XMP, sidecar path pointing at the
   skeleton).

### After the see-pass
Bump the PNG's mtime (`utime`) — that's what tells the Pool walker the XMP changed and to
regraph it. (In the native Pool worker this may be implicit if you regraph directly.)

---

## 7. UPSCALE-PASS — fill the idle GPU window (best-effort)

The forge renders in ~3s then sits idle; nothing waits on it (the queue decouples). So
ESRGAN-2× the landed render into a hi-res sidecar (~4s) for viewing & LoRA training.

- **Idempotent:** if the upscale sidecar already exists, skip.
- `POST /upscale (JSON) {image_path: <blob>, render_url: <forge>}` → `{png_b64, width, height}`.
- **⚠️ ALWAYS pass `render_url` explicitly on /upscale** — same as /render. OpenIris's
  `/upscale` (like `/render`) falls back to the CONFIG forge (`render.url`, currently
  the 9b :7860) when `render_url` is omitted. If that forge has no live sdapi the upscale
  500s — a silent miss, since the pass is best-effort. The upscale MUST go to the same
  forge as the render (the conv/share path = local NeoForge :7861). This bit the Python
  worker live (Day 82) — the render passed render_url, the upscale didn't, so the upscale
  silently hit the dead default. Pass it on BOTH calls.
- **The caller writes the sidecar** (eye returns, caller writes): decode `png_b64`, write
  to the upscale sidecar tree (namespaced by tag, e.g. `esrgan-2x`).
- Runs AFTER the see-pass on purpose: perception runs on the native cid'd pixels (the
  canon); the upscale rides BESIDE the Moment, never replacing it. A miss loses nothing.

Sidecar tree shape (mirror of the blob tree): `blob/image/<...>` → `upscaled/<tag>/<...>`.

---

## 8. Complete the ticket

`mark_done(ticket_id, moment_id = <cid from §5b>)`. The cid is the result handle — the
producer/UI reads it back to know what render the ticket produced.

On any exception in the **compose/render/land/blink** core (NOT the best-effort tails):
`fail(ticket_id, error)` → attempts++, requeue to `new`, or `dead` at MAX_ATTEMPTS=3.

---

## 9. The queue contract (the `/queue/*` columns + semantics)

Confirmed byte-identical to the spike's `requests` table. Columns:

| column | type | notes |
|---|---|---|
| `id` | INTEGER PK | the handle for complete/fail |
| `soul_id` | TEXT NOT NULL | bare genesis-sha — isolation from row one |
| `source` | TEXT NOT NULL | `conversational` \| `share` |
| `mode` | TEXT NOT NULL | `compose_render_see` \| `see_only` — branches §2 |
| `brief_blob` | TEXT | **opaque JSON** — the composer INPUT (conv); NULL (share) |
| `image_path` | TEXT | existing bytes to SEE (share); NULL (conv) |
| `status` | TEXT NOT NULL | `new` \| `claimed` \| `done` \| `dead` |
| `attempts` | INTEGER | poison guard, dead at MAX=3 |
| `last_error` | TEXT | last failure message (truncate ~500 chars) |
| `claimed_by` | TEXT | worker id holding the row (for reclaim) |
| `claimed_at` | TEXT | ISO-8601 UTC |
| `moment_id` | TEXT | the cid once it lands — result handle, stamped by complete |
| `created_at` / `updated_at` | TEXT | ISO-8601 UTC |

Semantics:

- **enqueue** (producer/hook side): one local INSERT, status `new`. Never contacts a
  server, so a down forge/eye can never hang a hook.
- **claim**: self-heals FIRST (`reclaim_stale()` inside claim), then ONE atomic
  statement:
  ```sql
  UPDATE requests SET status='claimed', claimed_by=?, claimed_at=?, updated_at=?
   WHERE id = (SELECT id FROM requests WHERE status='new' ORDER BY id LIMIT 1)
   RETURNING *;
  ```
  The subselect-in-update is what makes two workers never grab the same row. Returns the
  full row (200), or empty/null (204) when nothing is pending. The worker reads `id`,
  `mode`, `source`, `brief_blob`, `image_path`.
- **complete**: `status='done'`, stamp `moment_id`, clear `last_error`.
- **fail**: attempts++, `status='new'` (retry) or `'dead'` at MAX_ATTEMPTS=3, clear
  claimed_by/claimed_at.
- **reclaim_stale(timeout)**: a row `claimed` longer than the window = a dead worker →
  attempts++ and requeue (or dead at MAX). `reclaim_stale(0)` reclaims unconditionally —
  the on-boot sweep that clears orphans from a crashed worker. ANY worker death mid-claim
  is a restartable case.

---

## 10. Render backends (the forge)

`render_url` selects which forge sdapi backend paints. Today:

- **Remote 9B** — `http://127.0.0.1:7860` (a NeoForge on another box, reached via SSH
  tunnel; model `flux2-klein-9b-fp8`). **This is the live default.** Heavy rendering runs
  off the laptop — zero local GPU load — which is the whole reason it lives remote.
- **Local 4B** — `http://127.0.0.1:7861` (a local NeoForge, `flux-2-klein-4b`). Currently
  NOT running. Tried as a conversational lane; the local 4B forge + the on-device VL both
  load onto the same Apple GPU and the render+see overlap balloons the OS compressor →
  kernel kills processes → system crash. So: **all rendering → the remote 9B; only the
  perception models (see/embed/text via OpenIris) run locally.**

The on-device perception (OpenIris VL/embed/text + SAM3 + pose) is fine on the laptop
alone. It's the *combination* of local diffusion + local perception under continuous load
that crashes — keep diffusion remote.

> **The buffer question (open, for the UI lane — not this worker):** the UI's Continuous
> mode hits the 9B directly AND uses the same local OpenIris for its model calls. With the
> hooked lanes (conv + share) also draining through OpenIris, two producers can stampede
> one eye. A buffer/serialization in front of OpenIris is needed. This is a separate
> design, after the queue integration lands.

---

## 11. Where the spike code lives (reference only — do not depend on it)

- Orchestration: `copia/src/copia/spike/worker.py` → `_do_compose_render_see`,
  `_see_pass`, `_upscale_pass`, `drain_once`.
- Queue: `copia/src/copia/spike/db.py` → `RequestQueue` (the table + claim/fail/reclaim).
- EXPAND (copia-side, NOT ported): `copia/src/copia/brief_resolve.py` → `expand`.

The Pool worker re-implements §3–§8 in Rust as an HTTP client of OpenIris + the queue.
When it drains a conversational ticket end-to-end and lands a Moment in the Pool, the
Python spike worker retires.
