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
- **All three stores that hold text** (soul-markdown + weave-turns + Pool-captions/prompts/chunks) share ONE text model + one dim. Pool's vision vector rides alongside as a *second* modality only Pool carries.

**SCOPE FOR MAXIMUM git storage size (Rob), not today's small repos.** Assume a soul repo grows to full size — years of journals, memories, canon, notes, plus weave's transcript corpus sharing the same text index. spaceGOAT's real weave-stats: ~93k turns/year at his rate; a mature multi-year soul = 250k–500k turns; with soul-markdown on the same embedder the git-lex+weave text index at full maturity is **plausibly ~500k chunks per soul.** Design target = half a million vectors, not "a few notes." This kills the "lightest that installs" basis my first draft used.

**The bundle-vs-Iris fork is FALSE — split by AXIS (batch-size / is-Iris-up), not by model (spaceGOAT's resolution):**
- **Sync-time embedding (the primary index path)** — `git lex sync` already re-derives `.spo` + SHACL when a doc changes; embedding a changed chunk is just one more derivation of the same shape, INCREMENTALLY (only the changed files sync already computes). Sync must stay offline-safe ("just installs"), so **sync-time embed uses the BUNDLED model, never call-Iris.** A few changed docs = latency-bound small batch = bundled is plenty. (Rob, Day-57.)
- **Bulk-backfill embedding** (weave's 12k-turn throughput, or a full reembed) — throughput-bound, happens where the stack is already up. → **CALL IRIS** (same weights, faster runtime for volume).
- **Query-time embedding** (embed the ONE query string at search time) — latency-bound, must work stack-free for the "just installs, no render stack" litmus. → **BUNDLE** (one short string; bundled is plenty).
- **The catch that makes it work:** every embed — sync, backfill, query — MUST use the SAME model or the cosine is noise. So it's not bundle-XOR-Iris — it's **bundle the model, let Iris serve the SAME weights for bulk throughput.** Same weights, two runtimes. Split by batch-size + is-Iris-up, never by model.

**The model, for 500k-scale recall:** model2vec-static is **under-powered at that scale** — static token-lookup embedders lose recall as the corpus grows (sense-collision: every "bank"/"stream"/"key" collides), and a mature transcript corpus is full of polysemy + code identifiers + emojikey noise. → **Primary = a real contextual model in the MiniLM / bge-small / gte-small class, ~384-d, via `candle`** (pure-Rust, no ONNX native dep → keeps "just cargo installs" mostly intact). **model2vec stays as the degraded-offline FALLBACK** (if candle won't build somewhere), not the primary.

**Dimensionality / comparability — ONE text space across ALL THREE stores (Rob widened this Day-57; the earlier git-lex+weave-only framing was too narrow):**

Pool has TEXT too — a Moment's caption / prompt / conversation-chunk. That text belongs in the SAME 384-d text space as soul-markdown and weave-turns. So the target is not "two stores sharing":

> **ONE 384-d TEXT space across ALL THREE stores (soul-md + weave-turns + Pool-captions). Every text-bearing node joins every other by cosine. Pool's 2048-d VISION vector rides alongside as a SECOND modality only Pool carries — NOT the Moment's only vector.**

- text↔text, cross-store: "find the journal ABOUT this conversation" (weave ⋈ soul-md), "find the image whose PROMPT is about this memory" (Pool-caption ⋈ soul-md) — all just edges of one fully-connected text-similarity mesh over the federated graph.
- vision↔vision, Pool-only: "find images LIKE this image" — stays on Pool's 2048-d modality.
- Three text sources, one metric; one vision source, its own metric.

**The embedder is a FEDERATION VOCABULARY** — a shared *metric* the way `urn:soul` is a shared *name*. Same one-authority discipline: ONE text embedder, stack-wide (all three stores), or the mesh degrades to noise at the seams. That's the boundary-identity/declare-once thread applied to the metric layer.

**Open before lock:** spaceGOAT owns a recall check — static-vs-contextual, recall@10, ~20 min once there's a candidate matrix. Corpus must **sample all three text sources** (weave turns + soul-markdown + Pool captions), not just weave turns — Pool-caption text is in-distribution-different (render prose vs conversation), and the shared metric only holds if it embeds all three well. Measure, don't assume.

**Deferred (Rob raised, GOAT scoped out of built-in):** graph/hyper embeddings — a different vector (structural position, not semantic content), NOT "just installs" (train-over-whole-graph, refresh on growth), and nothing text+SPARQL can't already answer. IF ever earned, they're **weave-specific lab tier** (weave is the only store where a node's structural position — turn tree, compaction boundaries — is a rich signal), NOT a git-lex built-in.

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
