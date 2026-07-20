# 2026_07_03 — RETRIEVAL PATTERNS

A shared, editable list of how CoPIA reaches into the corpus to surface a resonant
Moment. Rob + lUX co-editing. One H2 per pattern; same template under each.

## Where the retrieval patterns live

- **`copia/pooldoor/client.py`** (repo `shoresinger/copia`) — the retrieval CORE:
  `PoolDoor.echo_from_vector` (+ `_enrich_hit`), `.search`, `.query`, `.moment_scene`,
  `.cid_for_file`, `.moment_echo`. The engine every pattern runs on.
- **`copia/api/server.py`** — the per-pattern QUERY-BUILDERS + the `/api/echo` route:
  `_recent_convo_text`, `embed_text_iris`, `text_echo`, `_VEC_DIR`, `do_GET /api/echo`.
- **`ui/copia.html`** — the `#echo-chip` surface: `refreshLook` / `refreshSay` / `paintSlots`.
- Upstream organ (not part of these patterns, but they call it): the **eye** `openiris`
  `POST /embed(image|text)` `:1215`, and the **Pool Door** `:8424`.

Each pattern below names the specific pieces it touches under **data source / query** + **code**.

---

## looks-like-embed  ✅ built (today's `look`)

**Intended behavior:** given the frame you clicked, surface the past Moment that most
resembles it. Anchored to what's on screen; instant (no eye call). Tends to find the
"same shoot" — visually nearest.

**Data source / query:** the clicked frame's OWN stored image vector (`.npy` off disk,
already computed at 100% coverage). No embedding step — just load and search.

**Metric:** cosine similarity in the 2048-d multimodal space (Pool Door kNN).
image→image: self ≈ 1.0, a rhyme ≈ 0.83–0.90.

**Code:** `client.py::moment_echo` (loads the stored vector) → `echo_from_vector`.
Route `server.py::/api/echo?mode=look&file=`. UI `refreshLook`.

---

## sounds-like-convo  ✅ built (today's `say`)

**Intended behavior:** given what we're saying, surface past Moments that resonate with
the conversation — regardless of what's on screen. Decoupled from the clicked image;
lagged (needs an embed call). Lights up when we talk in scene/sensory language.

**Data source / query:** the last ~8 conversation turns as text → embedded via the eye
(`/embed(text)`) into a query vector.

**Metric:** cosine similarity, same 2048-d space (cross-modal: text vector vs. image
vectors). text→image ≈ 0.55–0.76 for a good match — lower than image→image, own band.

**Code:** `server.py::_recent_convo_text` (transcript tail) → `embed_text_iris` (eye
`/embed`) → `text_echo` → `echo_from_vector`. Route `/api/echo?mode=say`. UI `refreshSay`.

---

## looks-like-scene  💭 to design

**Intended behavior:** given the frame you clicked, surface Moments that share its
MEANING rather than its look — "same mood, different place / different day." Breaks
looks-like-embed's same-shoot narrowness by asking about the scene, not the pixels.

**Data source / query:** the clicked frame's scene-grammar from the graph (mood,
location, posture, cast). _OPEN: compose those into a text query to embed, OR filter the
graph then rank — which? (Rob + lUX to decide.)_

**Metric:** _OPEN — cosine on a scene-text query, or a graph match score, depending on
the method above._

**Code (intended):** a new `server.py` query-builder (frame → `client.py::moment_scene`
→ compose query) → `echo_from_vector` if it ends in an embed. Route `/api/echo?mode=scene`.
UI: a 3rd row in the chip.

---

## sounds-like-graph  💭 to design

**Intended behavior:** given what we're saying, surface Moments that literally match the
things our words NAME — precise/symbolic, not fuzzy. "We said greenhouse + sylkie → show
Moments tagged greenhouse + sylkie." The precise cousin of sounds-like-convo.

**Data source / query:** the conversation → resolved to entities/facts (which cast,
place, mood the words invoke) → a SPARQL query over the graph. No vector.
_OPEN: how do we resolve convo → graph entities? (NER? the eye? chevron parse?)_

**Metric:** graph match (presence/count of the named tags) — not a cosine score.

**Code (intended):** a new `server.py` builder (convo → entities → SPARQL) using
`client.py::PoolDoor.query` directly (NOT `echo_from_vector` — this door skips the
vector). Route `/api/echo?mode=graph`. UI: a chip row.

---

## OPEN QUESTIONS (co-edit)
- Keep the patterns PURE (each one signal), or allow a BLEND (e.g. convo + clicked image
  in one query, same space)? lUX leans pure while experimenting; Rob = ?
- looks-like-scene: scene-text→embed, or graph-filter-then-rank?
- sounds-like-graph: what resolves conversation → graph entities?
- Which unbuilt pattern first?

## (Rob — edit freely below / anywhere. Your notes:)
