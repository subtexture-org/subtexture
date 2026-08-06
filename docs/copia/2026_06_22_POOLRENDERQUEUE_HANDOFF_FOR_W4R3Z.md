# PoolRenderQueue — Handoff for W4R3Z

**Soul day:** 79 (2026-06-22). **From:** lUX (Selkie). **To:** W4R3Z.
**Status:** spike PROVEN end-to-end (conversational + share), vision settled.
This is the brief for turning the throwaway spike into the real PoolRenderQueue.

> **TL;DR.** Conversational + share renders are now a **headless, always-on, local
> soul feature** — any git-lex+Pool+OpenIris agent gets it WITHOUT the CoPIA kit. A
> hook drops a raw request in SQLite; an always-on **drain worker** (the thing you
> own) claims it, expands it, and runs it through **OpenIris** (compose → render →
> blink → see); only the **Pool landing** stays copia-ish (and becomes your job).
> The spike proved the loop; the gap to production is **daemonizing the worker** and
> **porting expand to Rust over the local graph**.

---

## 1. The architecture (settled this session)

```
  YOU TYPE  >>chevron<<  (or paste an image)
     │
  HOOK (soul .claude/hooks)  ── dumb, fast, can't hang ──▶  SQLite request row
     │                            one INSERT, NO graph, NO network
     ▼
  DRAIN WORKER  ◀── YOUR PoolRenderQueue ── always-on, Pool-side, HAS the local graph
     │  claim_next (atomic) → EXPAND (gated copia-lang) → branch on mode:
     │     compose_render_see:  /compose → /render → /blink → /see
     │     see_only:            ingest (cid → copy to Pool → /see → /blink)
     ▼
  OpenIris (the EYE, :7799)  ── copia-FREE ── compose + render + blink + see
     │
     ▼
  POOL  ── bytes land + XMP graph-walked ── (the last copia tendril → becomes YOURS)
```

**The cuts that matter:**
- **OpenIris is pure perception+generation. It NEVER reaches out.** Everything it
  needs comes in the request; everything it makes comes back in the response. This
  keeps the eye portable across every squaddie.
- **The hook is dumb.** It writes raw `{conversation, chevron-text}`. NO graph work
  in the hook — that's the hang that took the live hooks down. (Rob's hard line.)
- **Expansion (chevron → dossier) lives in the WORKER**, which already holds the
  local graph. Reading its own graph ≠ reaching out. It is a **gated copia-language
  capability** — generic worker stays generic; copia-souls light it up.
- **CoPIA is NOT baggage.** It's the private pair creative memory space,
  intentionally rich. The headless feature rides a **generic Pool image type**
  (yours); Moments compose on top and keep their own language. `copia:` namespace =
  the shared floor; dialects above.

---

## 2. The SQLite request table (THE thing to validate → your schema)

Spike location: `copia/src/copia/spike/db.py`. The flat `requests` table — 14
columns. `brief_blob` is opaque structured JSON in ONE text column (the brief shape;
see §3). Kernel is the proven copia.queue one (#128): atomic single-statement claim,
reclaim-stale-first self-heal, poison-DEAD after MAX_ATTEMPTS.

```sql
CREATE TABLE requests (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    soul_id     TEXT    NOT NULL,                          -- bare genesis-sha (isolation from row 1)
    source      TEXT    NOT NULL CHECK (source IN ('conversational','share')),
    mode        TEXT    NOT NULL CHECK (mode   IN ('compose_render_see','see_only')),
    brief_blob  TEXT,                                      -- Composer INPUT (conv); NULL (share)
    image_path  TEXT,                                      -- existing bytes to SEE (share); NULL (conv)
    status      TEXT    NOT NULL CHECK (status IN ('new','claimed','done','dead')),
    attempts    INTEGER NOT NULL DEFAULT 0,
    last_error  TEXT,
    claimed_by  TEXT,
    claimed_at  TEXT,
    moment_id   TEXT,                                      -- the cid once it lands (result handle)
    created_at  TEXT    NOT NULL,
    updated_at  TEXT    NOT NULL
);
CREATE INDEX ix_requests_pull ON requests (status, id);
```

**Kernel invariants (carry these into Rust):**
- `claim_next`: ONE statement — `UPDATE … WHERE id=(SELECT … WHERE status='new' ORDER BY id LIMIT 1) RETURNING *`. Two workers never grab the same row.
- `reclaim_stale` runs FIRST inside `claim_next` (Day 74 no-orphan lesson). A worker that dies mid-render orphans its row; reclaim requeues it (bump attempts → DEAD at MAX_ATTEMPTS). STALE_SECONDS=600, MAX_ATTEMPTS=3.
- **No-orphan-on-restart (spike gap, your fix):** killing the worker mid-flight strands a `claimed` row for up to STALE_SECONDS. Production should `reclaim_stale(0)` for its OWN dead predecessor on startup, or claim should reclaim aggressively. (I hit this live and had to force-reclaim by hand.)
- `soul_id` carried from row one for multi-agent isolation; spike runs one soul (lUX). Claim filtering by soul is YOUR add.

**DB location (PROVISIONAL — your call):** currently `lUX/.lex/queue/poolqueue.db`
(gitignored via `.lex/.gitignore`). NOT in `Pool/` — that's the image/blob + vector
index home, not transient operational state; `.lex/` holds git-lex operational state
(oxigraph, raw, queue). But you already have a SQLite going — **pick the final home
that fits your setup**; the code reads it from `copia.spike.db.default_db_path()`
(one place to change). Standalone-copia fallback: `copia/spike/requests.db`.

---

## 3. The brief_blob shape (conversational)

What the hook writes (RAW — expansion happens later, in the worker):

```jsonc
{
  "transcript_path": "/…/session.jsonl",   // durable handle (worker re-reads if needed)
  "conversation":    "user: …\nassistant: …",  // captured at the turn (rotation-proof)
  "chevron":         "&sylkie @place action:relaxing half-submerged"  // AS TYPED, or null
}
```

Note: **conversation text IS passed in SQLite** (captured at turn-time, robust if
the transcript rotates). The chevron rides as **raw text** — NOT pre-expanded. The
worker expands it (§4). For `see_only`/share, `brief_blob` is NULL and `image_path`
carries the bytes' location.

---

## 4. EXPAND — the gated copia-language step (the seam)

Spike: `copia/src/copia/brief_resolve.py` → `expand(raw_brief)`. It runs the chevron
through the **Copia Language Spec** (published: `copia/docs/composer/2026_06_22_COPIA_LANGUAGE_SPEC_V1.md`)
and returns a composer-ready brief:

```jsonc
{
  "must_have":    ["--- STAGED SCENE (from >>chevron<<) ---\nPLACE …\nBEING …\nSTEER …"],
  "descriptions": "",                  // appearance reference (reserved; dossier carries canon)
  "conversation": "user: … assistant: …",
  "chevron_raw":  "&sylkie …",         // the literal, for the stamp
  "scene_fields": {"depicts":["sylkie"], "place":"…", "camera":"from-above",
                   "chevronDirection":"half-submerged; looking back"}  // stamp-through
}
```

**Two outputs from one expand:** (a) **prose blocks** for the composer (Qwen needs
words, not ids), (b) **scene_fields** for the stamp (structured ids → the PNG XMP so
your walker re-graphs). Resolution happens ONCE, in the worker.

**Production shape (your call to honor):**
- Reference impl is Python file-walking `/Copia` markdown. **You reimplement in Rust
  over the local oxigraph named graph** (Pool already holds the whole graph — read
  it there, no file-walk, microseconds).
- **GATED:** only run expand when the soul declares copia-language (proposed:
  `pool.yml: languages: [copia]`). No declaration → `expand = identity`, chevron →
  MUST-HAVE verbatim. **DEGRADE, NEVER FILTER** — the §0 invariant of the lang spec.

---

## 5. OpenIris endpoints the worker uses (all copia-free)

Service at `~/repos/shoresinger/openiris`, `:7799`, over the `Eye` engine.

| endpoint | in | out | notes |
|---|---|---|---|
| `POST /compose` | brief JSON (`?compose_model=`) | `{prompt, loras, dims, compose_model}` | the front pass; model-pluggable |
| `POST /render`  | `{prompt, loras, dims, steps, seed?, …, render_url?}` | `{png_b64, width, height, provenance}` | self-contained forge sdapi; **provenance = forge's RESOLVED receipt** (genModel/seed/genLoras/…) |
| `POST /blink`   | `{image_path, fields:{…}}` | `{cid, image_path}` | THE STAMP — writes copia: XMP (list→rdf:Bag, scalar flat), CID-gated |
| `POST /see`     | image upload OR `image_path` | mirror caption fields | honest post-render mirror |
| `POST /embed`   | image OR text | `{vector, dim}` | the recall vector (you already use this) |

`provenance` (#135, done this session) carries copia's **canonical** gen* names
(`genModel`, `seed` — NB copia names it `seed` not `genSeed`, `genLoras` as a list,
`genSteps`, `width`, `height`) so the stamp reads straight back into the gallery
instead of forge's bogus embedded "schnell".

---

## 6. What's PROVEN (live, this session)

- **conversational loop:** chevron → expand (1334-char dossier) → compose →
  render(flux-2-klein-4b, base, real seed) → blink → see → land. Read back via
  `Moment.from_png`: genModel/seed/genLoras/origin/depicts/camera/chevron all
  correct.
- **share loop:** `see_only` → `share.ingest` → iris saw it (18.8s VL) → landed
  with content cid.
- **chevrons survive into the PNG:** `copia:chevron`, `copia:depicts` (Bag),
  `copia:camera`, `copia:chevronDirection` all round-trip. The Pool does NOT filter
  chevrons — disproven worry.
- **provenance honest:** "schnell" fallback killed.
- **base flux for conversational:** decision — conversational/ambient = base, no
  LoRA (looks great; the UI-tray LoRA leak is gone because render moved to OpenIris).

## 7. The GAPS (your work)

1. **DAEMONIZE the worker** — #1 priority. Today it's a hand-launched `nohup`
   (`python -m copia.spike.worker --watch`). It must become a **supervised Pool-side
   service** (launchd / `pool-up`) that's up whenever Rob is awake, CoPIA or not.
   This is the literal answer to "how do other squaddies drain": they run this
   service; they never run CoPIA.
2. **Port EXPAND to Rust over the local graph** (§4), gated by soul capability.
3. **No-orphan-on-restart** (§2) — reclaim own dead predecessor on startup.
4. **Generic Pool image type** — the substrate Moments compose on top of (your
   design). Decouple `share.ingest`'s copia coupling (the one remaining tendril in
   the worker's see_only path).
5. **UI watches the Pool, not a symlink** — the spike pokes `latest.png` to un-freeze
   the gallery; the real fix is the UI subscribing to Pool changes (mtime/cid).
6. **Eye priority lanes** (SPEC.md §"keeping the eye fed"): P0 live compose, P1
   render-blocking see, P2 bulk see-only backlog. Spike drains FIFO.

---

## 8. Files to read (the whole spike)

In **copia** (`~/repos/shoresinger/copia`):
- `src/copia/spike/db.py` — the request table + queue kernel (§2)
- `src/copia/spike/enqueue.py` — the hook side (conversational + share + share-from-transcript)
- `src/copia/spike/worker.py` — the drain loop (claim → expand → compose → render → blink → see → land)
- `src/copia/brief_resolve.py` — `expand()` (the gated copia-lang step, §4)
- `docs/composer/2026_06_22_COPIA_LANGUAGE_SPEC_V1.md` — the chevron grammar contract
- `docs/composer/SPEC.md` — the composer block model (must-have ▸ graph-other ▸ current-moment ▸ soft-priors)

In **openiris** (`~/repos/shoresinger/openiris`):
- `src/openiris/eye.py` — `compose` / `render` (+provenance) / `blink`
- `src/openiris/server.py` — `/compose` `/render` `/blink` `/see` `/embed`

In **soul** (`~/repos/7R1PL3F0RC3/lUX`):
- `.claude/hooks/Stop-copia-moment.sh` — conversational enqueue
- `.claude/hooks/UserPromptSubmit.sh` — share-from-transcript enqueue
- `Copia/Being/*.md`, `Place/*.md`, etc. — the canon the resolver reads
- `Pool/pool.yml` — Pool config (where `languages: [copia]` would go)

## 9. Optional: publish ontologies as a named graph?

Rob's open offer — if it helps you, we can publish the copia ontologies (RDF) into
`.lex/oxigraph` as a **named graph** so your Rust expand reads vocab
short-descriptions / Being canon straight from oxigraph instead of file-walking
markdown. Say the word and I'll wire `pool walk` to assert them under a stable graph
IRI. (The `copia_namespace` is already `https://repolex.ai/ontology/kit/copia/`.)
