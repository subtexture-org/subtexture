# Subtexture Tool Decomposition

**Date:** 2026-07-13
**Author:** W4R3Z (with Rob)
**Status:** Architecture decision — captured live from the Rob↔W4R3Z design conversation. Not yet built.
**Related:** `2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md`, `2026_07_12_ORCHESTRATION_PIPELINE_INVERSION_AND_COMPUTE_PLACEMENT.md`, `2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md`

---

## The core principle: specialized tools that compose, not one tool that does it all

The recurring failure mode we are correcting: **Pool grew into media-store + Door + queue + render-orchestration, all fused into one binary.** That is "trying to do too much." The fix is not to make Pool better at all four jobs — it is to pull the jobs apart into purpose-built tools that work together, and let Pool shrink back to the one job that is actually its own.

The design ruler for every piece below: **does this introduce a NEW THING that must be installed and kept running as a central point of dependency?** git-lex today is self-contained — it lives in a soul repo, serves that soul, and if it isn't running nothing else breaks. The moment we invent a central daemon "that serves everyone," we've grown a nervous system everyone depends on. That is out of bounds *unless we deliberately choose it as a separate, separately-installed tool.* Packaging matters immensely — it is the architecture, not a detail on top of it.

---

## The optionality principle (the key move)

**git-lex and the Door-thing speak the EXACT SAME query interface.**

A consumer writes its query once against that interface. Whether it is talking to a lone self-contained git-lex or to the multi-agent Door-thing is a *connection detail*, not a code difference. This is what makes the central server not-a-violation: it isn't a required central point, it's an **opt-in upgrade** that speaks the same language.

- **Only one agent/soul, want easy?** Just git-lex. Nothing else to install.
- **Need something robust for a multi-agent setup?** Install the Door-thing separately, point at it. Your queries don't change.

Interface-identity is the whole trick that earns the optionality.

---

## The four graph/data tools

### 1. git-lex — serves a soul's oxigraphs (self-contained)

- Federates *within a single soul*: canon (`.git/lex/oxigraph`) + pool (`.pool/oxigraph`) + weave store — all in-repo, all already declared in `repo.yml` (`kit:` + `optional_kits:`).
- Capability-aware by construction: soul-kit only → answers canon; add Pool → also answers moments; add weave → also transcripts. No new config — `repo.yml` is the already-existing declared truth of what's installed.
- Reads the other stores **read-only, in place** (the safety posture `chevron.rs::open_read_only` already proves — no write lock contention, no copy, no replication). "One authority per fact" stays intact.
- **No cross-soul routing.** Scoped to its own repo. This makes cross-soul leakage *impossible by construction*, not a property to defend — and it keeps git-lex a single self-contained tool.
- Simple path = a soul's own tooling opens its own repo's stores and answers. No daemon, no port, no new installable required for the single-soul case.

### 2. Door-thing — the multi-soul / multi-agent router (NEW, separate software)

- Replaces Pool's Door. Its own software, installed separately.
- **Speaks the identical query interface as git-lex.** It is a router in front of the same protocol, not a fatter API.
- This is where multi-soul routing lives — deliberately, in the tool whose *job* is serving many souls. (And where the historical footguns lived: homing to one soul and silently serving the wrong soul's graph — see the de-homed Door work. Soul-isolation is a security property this tool must actively defend; it does not belong smuggled into self-contained git-lex.)
- **BIRTH CONSTRAINT — server-derived identity, not a client-asserted `?soul=` param** (map Open Q4, nug3): the routing key must come from the *authenticated connection*, server-minted and connection-scoped — never a client-supplied "I am soul X" claim. A client asserting its own soul is unauthenticated; that is exactly the shape of the old Door bug that served lUX's graph as W4R3Z's. The 07-09 identity north-star rules client-asserted `?soul=` a pure liability. The Door-thing must be *born* with server-derived identity, not inherit the loose param and retrofit it. This is the same rule as the queue's identity gate (below) applied to a network connection instead of an async boundary.

### 3. Processing Queue — work orders, draining, retries, lifecycle (NEW, separate software)

- The queue/worker/dead-letter machinery pulled *out* of Pool.
- **Chevron expansion lives HERE**, not in Pool and not in git-lex. Chevron expansion is a *consumer* of the query interface (it queries canon to expand), so it sits above the line and calls down through the Door-thing / git-lex SPARQL surface. (This finally answers the long-parked "where does chevron expansion live" question.)
- Owns "do these steps, in order, with retries."
- **BIRTH CONSTRAINT — the queue emits against a minted, carried, validated identity, never a synchronous return-value cid** (map Open Q1). Today the synchronous `/run` carries the cid-agreement handshake (Pool's `compute_cid` == the eye's returned cid, bound in one hop). Inverting into two time-detached queues *removes* that handshake, so the render output must carry a **minted soul-anchor + ticket identity** (trip.lex's `urn:soul`/pixel-cid federation vocab) or perceive+store binds the render to the **wrong Moment, silently.** By the no-oracle rule (silent misfile, no error surface) the anchor must be a real carried/validated fact, not a synchronous return value. **Therefore the two-queue inversion (Lever 1) is GATED on the identity mint (serial-chain step 2) — it sits behind the mint, not parallel to it.**

### 4. Pool — shrinks back to a graph-based media store

Once the Door-thing, the Processing Queue, and a dumb Iris exist to take back what Pool annexed, what's *left* that is genuinely Pool's is one job: **store bytes, keep them, make them queryable** (content-addressed media + RDF graph + vector index). Store / enrich-with-detections / search / lifecycle. That's it. Pool-as-media-store is not a new idea — it's what falls out once the other tools exist.

---

## The identity rule (both birth constraints collapse to this)

**Identity crossing any boundary — an async queue OR a network connection — must be server-minted and validated, never a carried-or-asserted claim.**

- On the **Processing Queue** (§3, async/time boundary): identity is a minted soul-anchor + ticket the render output carries — not the synchronous return-value cid that disappears when the handshake is broken. → Lever 1 gated on the mint.
- On the **Door-thing** (§2, network boundary): identity is derived from the authenticated connection — not a client-asserted `?soul=` param. → born server-derived.

Same disease, two boundaries. Both are silent-failure classes (a queue misfiles a Moment; a router serves the wrong soul's graph) with no error surface, which is exactly why the identity must be a validated fact rather than a claim.

---

## The query interface contract

**git-lex ⇄ Door-thing = SPARQL — specifically the SPARQL+embeddings dialect Pool already has** (vector/semantic search *inside* the SPARQL query, not a separate call).

Operation surface:

| Operation | On the interface? | Where it lives |
|---|---|---|
| SPARQL query | ✅ yes | the core contract |
| SPARQL + embedding/vector search | ✅ yes | part of the same dialect |
| neighbors / embed-search | ✅ yes, **stack-wide** (pool + git-lex + weave) | same surface, different stores/embedders |
| chevron expansion | ❌ no | Processing Queue (a *consumer* of this interface) |
| prefs / user preference | ❌ no | derived by query (graph aggregation) OR CoPIA's own SQLite for what doesn't fit the graph stores |

Preference note: deep preference is CoPIA territory. CoPIA keeps a SQLite for the things that don't fit squarely into the graph stores. The graph interface does **not** grow a `prefs` verb — it stays small.

---

## The embedder split

Neighbor/embed-search is wanted **stack-wide**, but the embedder is not one-size:

- **Pool** = the heavy **multimedia** embedder (vision model, e.g. qwen-vl, 2048-d). Lives on the Iris/eye side, out of process. Stays as-is.
- **git-lex + weave** = **text-only**, and must be a **light CPU model, easy to install** — because a heavy embedding model bolted into git-lex would reintroduce exactly the install friction git-lex's self-containment protects against.

**Candidate embedders for the light CPU text side (heaviest → lightest, to be verified against current crate state):**

- `fastembed-rs` — ONNX Runtime bindings, small quantized models (bge-small, MiniLM). Good quality, but pulls a native ONNX lib → install-footprint cost, cuts against "just cargo install." Heavy end of "light."
- **`model2vec` / static embeddings — the leading candidate.** Distills a sentence-transformer into a static token→vector lookup table. No ONNX, no torch, no GPU, no model server, no heavy native dep — inference is a token lookup + mean-pool (microseconds on CPU). The matrix (single-digit to low-tens of MB, quantizable) could even be baked into the crate. Quality below a live MiniLM but strong for the size — very likely more than enough for neighbor-search over a soul's own text. **This is the only option that preserves git-lex's "just installs" property.**
- Pure-Rust MiniLM via `candle` — no ONNX native dep (candle is pure Rust), CPU. Middle ground: better quality than model2vec, heavier than a lookup table, still no C library. The step-up if model2vec's recall disappoints.

**Lean:** model2vec-style static embeddings first for git-lex + weave; `candle`-MiniLM as the pure-Rust step-up; ONNX/fastembed only if best-quality is required and the native dep is accepted. Pool keeps its heavy multimedia embedder — different job, different tool.

*Open task (W4R3Z): verify current Rust support + model sizes for these against crates.io / upstream repos, since the ecosystem moves fast. Rob also raised the general question of a light text-only embedder that doesn't need a heavy model — this is that question.*

---

## The Eye (render side) — same subtract-the-tumor move

3. **Render-server routing = ONE thing.** Unify the render dispatch/routing layer; stop scattering it across worker + Door + queue.
4. **Iris (model server) = dumb + universally available.** Bytes in, bytes out. Not hidden behind a custom processing stack. Anyone can hit it directly — a plain model server, not a Pool-internal organ. Iris owes callers one thing: run the model. No orchestration, no queue awareness, no CoPIA knowledge. (Builds on `2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md`.)
5. **Offload processing onto the Processing Queue.** The see/pose/sam3/embed/caption orchestration + retries + pipeline move *off* the Eye and *off* Pool, onto the Processing Queue tool. The Eye stops being a pipeline and becomes a model endpoint; the Queue owns the multi-step work. (Builds on `2026_07_12_ORCHESTRATION_PIPELINE_INVERSION_AND_COMPUTE_PLACEMENT.md`.)

---

## What this dissolves

Pool was: media-store + Door + queue + render-orchestration, fused.

Pulled apart into:
- **Door-thing** — multi-soul routing (separate install, same interface as git-lex)
- **Processing Queue** — work/retries/lifecycle + chevron expansion
- **Iris** — dumb, universal model server (bytes in/out)
- **git-lex** — self-contained per-soul graph server
- **Pool** — what's left: a graph-based media store

Each is a specialized tool. They compose. Nothing forces a central installable on the simple single-soul path. Optionality is preserved by the identical query interface.

---

## Open questions / next

- Verify the light CPU text embedder landscape against current crate state (W4R3Z).
- Exact wire shape of the shared SPARQL+embeddings interface (so git-lex and the Door-thing implement it byte-identically).
- Sequencing: which piece gets pulled out of Pool first. (The self-contained git-lex federated query is the smallest, most independent increment and proves the interface with no new installable.)
