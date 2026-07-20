# Headless Moments — the SPIKE (directions for the fresh session)

> A throwaway spike to prove the **SQLite request layer** end-to-end: hooks dump requests →
> SQLite → run through OpenIris → land in the existing Pool. Goal is NOT a clean build — it's
> "yeah, THIS is what we need in SQLite," then hand to W4R3Z to make it real in Pool. Dirty,
> hardcoded, no configs. Conversational AND share, one table, from row one.

## Why
Get conversational + share Moments **out of CoPIA's way** so we can point CoPIA at remote and
keep worldbuilding — conversational/shares "just happen" underneath. Spike de-risks W4R3Z's
schema by handing him a working reference instead of a guess.

## The loop
```
EXISTING hook (conversational turn-end / share)
   │  dump request  (one INSERT — fire-and-forget, NO server call)
   ▼
SQLite  (throwaway, lives in copia/ for now; NOT hooked to existing code except the hooks)
   │  worker claims a row, branches on mode
   ├─ conversational →  OpenIris.compose()  →  render (NeoForge)  →  SEE  →  Pool
   └─ share/import   →  (bytes exist)        →  SEE              →  Pool
   ▼
lands in the SAME Pool as today, SAME pathway (/Volumes/p02 media pool, pointed at as now)
```

## Scope (locked with Rob)
- **Both paths now.** One request table holds conversational + share; they differ only in
  WHICH stages the worker runs (compose+render vs SEE-only). Building both forces the table
  right — don't bake in "every request renders."
- **Hooks already exist** — we only change them to **dump a row** instead of running the
  pipeline. Don't build hooks.
- **`OpenIris.compose()`** — NEW. A server function (endpoint `/compose`) on OpenIris (separate
  repo: `~/repos/shoresinger/openiris`, FastAPI over the `Eye` engine; siblings: `/see`,
  `/embed`, `/move`, `/generate_text`). Takes a request → returns the render request
  `{prompt, loras, dims}` per `SPEC.md`. Called by Pool later; called directly by the spike
  worker now.
- **Dirty is fine.** Hardcode paths, the soul, the cast defaults. No config layer. It WILL be
  rewritten by W4R3Z — this is conceptual validation of the SQLite shape + persistence/queue.

## The throwaway SQLite (first cut — the thing we're validating)
One table, kernel borrowed from the locked queue policy (§12a of the FORK doc):
```
requests(
  id            INTEGER PRIMARY KEY,
  soul_id       TEXT NOT NULL,          -- bare genesis-sha; hardcode lUX's for spike
  source        TEXT NOT NULL,          -- 'conversational' | 'share'
  mode          TEXT NOT NULL,          -- 'compose_render_see' | 'see_only'
  brief_blob    TEXT,                   -- structured JSON: the Composer input (conv) OR null (share)
  image_path    TEXT,                   -- share/import: the existing bytes to SEE; null for conv
  status        TEXT NOT NULL,          -- new|claimed|done|dead  (narrow lifecycle for spike)
  attempts      INTEGER NOT NULL DEFAULT 0,
  last_error    TEXT,
  claimed_by    TEXT,
  claimed_at    TEXT,
  created_at    TEXT,
  updated_at    TEXT
)
```
- Atomic claim: `UPDATE ... WHERE id=(SELECT id FROM requests WHERE status='new' ORDER BY id
  LIMIT 1) RETURNING *`. MAX_ATTEMPTS=3 → dead. (Same kernel as #128 — proven.)
- `brief_blob` = structured JSON (NOT a pre-rendered prompt) so the worker renders the final
  prompt at claim-time. This is the shape W4R3Z is waiting on.

## The worker (standalone loop)
- claim → branch on `mode`:
  - **compose_render_see:** `OpenIris.compose(brief_blob)` → `{prompt,loras,dims}` → render via
    the existing NeoForge render path → `Eye.see()` the result → land in Pool.
  - **see_only:** `Eye.see(image_path)` → land/stamp in Pool.
- Mark done. On failure: `fail()` → retry or dead.

## OpenIris.compose() (first cut)
- Input: the structured brief (block-spec `SPEC.md`: MUST-HAVE, DESCRIPTIONS-as-reference,
  GRAPH-OTHER, CURRENT-MOMENT, SOFT-PRIORS).
- Output: `{prompt, loras, dims}`.
- **Model experiment lives here** (pluggable compose model — same brief in, compare out):
  - **Qwen3.5-4B (native multimodal)** vs **Qwen3-VL-8B** — *the real question:* can the new
    multimodal model beat the bigger vision-only one, and what's the time delta? (8B is the
    quality bar Rob likes.)
  - then **Qwen3-VL-4B** vs 8B (likely worse, worth a try).
  - Judge by IMAGES + PROMPTS, side by side, same brief (render-tells-the-truth — don't
    theorize). A small fast local eye is what makes headless "always-on" feel instant.

## Success test
A real conversation turn ends with **NO CoPIA UI running**, AND a shared image dropped — and
**both land in the Pool** with graph data. That's the win → hand to W4R3Z: "this is what we
store; make it Pool."

## Step zero
Bring up **OpenIris + local NeoForge** so the worker has something real to hit (don't test
against a dead backend — the Day-77 lesson). Share is testable with just OpenIris (SEE-only
needs no forge).

## Explicitly NOT in the spike
- No config layer, no soul-isolation polish (hardcode lUX), no backend selection (hardcode
  local), no "in Pool before SEEN" resolution (land like today). No CoPIA integration beyond
  the hooks. Production lives in W4R3Z's Pool rewrite.
```
