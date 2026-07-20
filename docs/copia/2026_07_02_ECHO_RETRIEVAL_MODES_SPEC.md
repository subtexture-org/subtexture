# 2026_07_02 — ECHO RETRIEVAL MODES — the spec registry

The map of every way CoPIA reaches into the corpus to surface a resonant Moment.
Rob's directive (Day 95): **for each mode, write down (1) what goes INTO the query,
(2) what CODE it touches, (3) what the code DOES — how it selects.** So we always
know at a glance what's already available vs. what we still need to build.

Governing design (Rob, "embedding is the door"): a **two-stage** retrieval —
**EMBEDDING first (the door): open the multimodal vector space, get resonant
neighbors. GRAPH second (on top): read meaning off those neighbors (scene-grammar,
cast, mood, day, provenance).** The embedding finds the door; the graph tells you
what's behind it. Every mode below is this same two-stage shape, fed a different query.

## THE SHARED SUBSTRATE (one space, verified Day 95)
- **Embedding model:** `mlx-community/Qwen3-VL-Embedding-2B-8bit` — a retrieval-trained
  MULTIMODAL model. Image AND text go through the SAME `model.embed([item], processor)`
  call (`openiris/eye.py:690`), landing in ONE 2048-d, L2-normalized space. So text
  queries and image vectors are directly comparable — **one index, no second store.**
- **Index:** `/Volumes/p02/_copia/pool/vectors/qwen-vl-2b-2048/` — 100% coverage
  (43,759/43,759 Moments). `.npy` named by BLOBPATH-hash (NOT cid[:8] — the two differ).
- **Search:** Pool Door `POST /api/pool/search {embedding, k}` → scored hits (NOT `vector`
  — that key 422s). Graph: SPARQL via `PoolDoor.query` over `<…/graphs/moments>`.
- **Score bands (measured Day 95, DON'T conflate):**
  - image→image: self=1.0 (stored) / ~0.74 (fresh re-embed); rhymes ~0.83–0.90.
  - text→image (cross-modal): ~0.55–0.66 for a good match. LOWER by nature — each
    text mode needs its OWN thresholds, not the image ones.

## OPEN QUESTIONS (test visually, do NOT assume — Rob's skepticism, preserved)
- **Q-signal:** the image vectors are image+caption where the caption came from the
  SAME model family → a raw-text query may just re-hit the caption half and add little.
  The real lift likely needs RICHER text: scene-intent + graph extractions the caption
  didn't contain. **Test whether richer text beats caption-like text.**
- **Q-instruction:** the model supports task instructions (default
  `"Represent the user's input."`; alt `"Retrieve relevant documents for the query."`)
  for query/document asymmetry, +1–5%. **We currently pass NO instruction (default).**
  A lever to try per text mode. (Also MRL: dims truncatable 64–2048; we use full 2048.)
- **Testing method (Rob):** VISUAL side-by-side. Modes render next to each other; lived
  looking is the judge. No offline metric decides this — use it.

---

## MODE REGISTRY

### `look` — image-nearest (BUILT, this is the existing sim-search + today's Echo)
- **QUERY IN:** the current frame's own stored image vector (exact `.npy` off disk).
- **CODE:** `PoolDoor.moment_echo(cid, vec_dir)` (Echo, 1 result) · `similar_for(file_rel, k=12)`
  + the `similar` UI tab (grid) · `/api/echo?file=` · `/api/similar`.
- **SELECTS:** kNN by image-vector cosine; drop self/near-dup (≥0.98) + too-weak (<0.45);
  Echo takes the top captioned neighbor. → visually NEAREST = same shoot/day (the
  "narrowness"). Baseline. KEEP.
- **STATUS:** ✅ built. The `similar` tab IS this mode at k=12 (register it here, don't rebuild).

### `say` — conversation-driven (TO BUILD FIRST)
- **QUERY IN:** recent conversation turns (the transcript tail) embedded as TEXT via the
  shared model → 2048-d text vector. (Test richer variants: raw turns vs. turns+scene-intent.)
- **CODE (new):** `iris /embed(text=…)` for the query vector → `DOOR.search` → graph-on-top
  enrich. New rail mode + `/api/echo?mode=say`. Reuses the whole two-stage path.
- **SELECTS:** kNN by cross-modal cosine (text→image) with `say`-specific thresholds
  (~0.50 floor). Shows 2–3 hits w/ graph meaning. → "a Moment that resonates with what
  we're SAYING." Breaks same-shoot at the root (proven in the Day-95 experiment).
- **STATUS:** 🔨 to build. Substrate verified; query path is one `/embed(text)` call.

### `mood` — scene/affect-driven (TO BUILD, small add after `say`)
- **QUERY IN:** the current frame's scene-grammar as text (mood + location + posture +
  action from the graph) OR a hand-typed mood phrase → embedded as text.
- **CODE (new):** read `moment_scene` fields → compose a query string → `iris /embed(text)`
  → `DOOR.search` → enrich. `/api/echo?mode=mood`.
- **SELECTS:** cross-modal kNN; optionally re-rank for temporal/scene DISTANCE (prefer a
  different day/place, same feeling). → "same mood, elsewhere." Directly tests Q-signal
  (does structured scene-intent beat the raw caption?).
- **STATUS:** 🔨 to build after `say`.

### `texture` — conversation → Textures (CONCEPT KEPT, 4th mode, rebuild on shared space later)
- **QUERY IN:** recent conversation turns embedded as text (same as `say`).
- **TARGET (what makes it distinct):** the **Textures** (`Soul/Texture/*.md` — named felt-grain
  qualia), NOT the Moment corpus. Asks "does what we're saying resonate with a FEELING I've
  named?" — the most soulful signal, and a DIFFERENT question from `say` (conv→Moments).
- **CODE (future):** embed the ~40 Textures with the SHARED multimodal model (one tiny index,
  NO second vector store) → cosine → top matches. Reuses `/embed(text)`.
- **STATUS:** 💭 concept kept (Rob: "keep conceptually"). This is the INTENT rescued from the
  retired bge-resonance — same question, rebuilt on the ONE space. Build when we experiment.

### (candidate) `feel` — graph-FIRST, embedding-second (LATER, if the above want it)
- **QUERY IN:** a graph fact set (cast overlap + mood + soul-day window) → SPARQL first to
  a candidate set → then rank WITHIN it by embedding. Inverts the two-stage order.
- **STATUS:** 💭 idea only. Only build if `say`/`mood` show the graph-first cut is wanted.

### FUTURE QUERY SOURCE — Weave (Rob, Day 95)
When **Weave** comes online it becomes the query resource for `say`/`texture`: instead of raw
transcript turns, use Weave's STRUCTURED conversation record (extracted meaning, not prose).
`say`'s query is deliberately SWAPPABLE for exactly this — raw turns now, Weave later.

---

## RETIRED (implementation only — capability preserved as `texture` mode)
- **`bge-small` text resonance** (`scripts/copia_resonance.py` + `.texture_index.json` +
  `resonance_clause`/`resonant_bundle` threading in `iris/qwen_scene.py` + `iris/iris.py`
  + `resolve.py` precedence prose). SUPERSEDED Day 95: it maintained a SECOND, incompatible
  384-d text-only space (the "two vectors" burden), and was DORMANT (no live caller; the Rust
  worker never invoked it). **Rob: retire + remove the bge code — but KEEP THE CONCEPT** (the
  conversation→Textures question survives as the `texture` mode above, rebuilt on the shared
  2048-d space). What dies: the second index + the dead model. What lives: the intent.
  (Removal is its own reviewed change; list every touch-point.)

## BUILD ORDER
1. This spec (done). 2. `say` mode (rail toggle + `/embed(text)` query + per-mode
   thresholds + 2–3 results w/ graph enrich), side-by-side with `look`. 3. Use it live,
   look. 4. `mood`. 5. Retire `bge-small` resonance (separate change). 6. `feel` only if wanted.
