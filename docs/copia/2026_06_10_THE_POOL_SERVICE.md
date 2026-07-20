# The Pool — a private content-addressed media + memory backend

**Status:** SPEC (Day 48, 2026-06-10). Not built. This doc + `project_pool_service`
memory capture the design so it survives compaction. Build decision deferred.

**One line:** Pool is a **separate service** — the persistent *memory* organ
south of vision — that holds {media files + graph + vectors + index} behind one
clean API and answers the hybrid query `search(where=facts, like=resemblance) →
media`. **Generalized as a backend**, NOT CoPIA-specific. CoPIA (Iris/observer/
art.ifi.sh) is its first consumer, not its owner.

---

## Why a separate service (Rob's call, Day 48)

The architecture already draws the line: **Iris = vision (compute, transient,
reloads models, dies between ticks); the Pool = memory (state, persistent, always
the source of truth).** The Pool owns durable state that outlives any session,
answers ONE question many consumers need, and is modality- and consumer-agnostic.
That is a service with an API boundary, not a folder of scripts. It also unlocks the
parked **Kalliste-2 Mac-control / Linux-compute split** (day-7) — the Pool can run
as a daemon on the box with the disk; Iris/observer talk to it over an API.

**Name:** just **"Pool."** Clean, distinct from CoPIA. (Not a product-category term
in the wild → no collision; the category is called "graph-vector / hybrid retrieval".)

**Build posture:** draw the API seam NOW; cross it later. Start as a package with a
HARD API (`pool.write/search/get`) → graduate to a standalone daemon (HTTP/gRPC)
when the Mac→Linux split or 1M scale demands it. Same "thin façade, swap the backend"
discipline that keeps us off Perkeep.

---

## The API surface (the reason the Pool exists)

```python
pool.write(media_path, facts: dict)        # blob (CID) + graph triples + embed + index
pool.get(cid) -> media + facts             # content-addressed fetch
pool.search(
    where = "sceneMood ~ 'melancholy' AND sceneCharacters = 'Sylkie'",  # GRAPH gate (SPARQL/cypher)
    like  = "a lone figure by dark water, quiet sorrow",                # VECTOR rank
    k     = 10,
    modality = "image" | "audio" | "video" | None,
) -> [ {cid, score, facts}, ... ]          # fuzzy clustered retrieval inside a fact-bounded set
```

**Hybrid query — PROVEN LIVE Day 48** (not aspirational): against the real
11,624-vector store + oxigraph, both directions ran:
- **graph → vectors:** gated 274 renders by `sceneMood ~ melancholy`, then cosine-
  ranked ONLY that subset (top 0.705). The vector search never touched the other
  ~11k. *Fuzzy clustered retrieval inside a fact-bounded subset* — Rob's exact ask.
- **vectors → graph:** vector-seeded "comic glitch spinning", then walked the graph
  from the seed to pull co-occurring facts (sceneEnergy/Lighting/Action…).
This is the thing a vector-DB-alone CANNOT do (Kalliste-2 day-10 note). It's only
clean if ONE component owns graph + index + join → that component is the Pool.

---

## The layered design

1. **Blobs (files):** content-addressed by **CID = sha256 of decoded pixels**
   (already in copia_meta). Sharded `ab/cd/<cid>.ext` (git-objects trick) to dodge
   flat-dir death at scale. Object-store (SeaweedFS) only when multi-TB/multi-machine.
2. **Graph + Vectors + Index:** an **embedded graph-vector engine** — DON'T hand-roll
   it; the 2026 field has good options (see below).
3. **Embedder registry:** `pool.embed(media)` routes by modality. Images → iris.embed
   (Qwen3-VL-Embedding-2B, 2048d, on-device, LIVE). Audio/video later → on-device
   unified model. **On-device ONLY for intimate data** (rules out cloud-API embedders).
4. **Encrypted cloud sync:** a layer ON the local Pool, not the Pool itself.

---

## Build-time decision #1 — pick the embedded engine (DON'T build our own)

Reality-check (Day 48): **we are NOT first.** "Graph + vector in one store, hybrid
filter-then-search" is a crowded 2026 category. Evaluate, pick, wrap:

- **CozoDB** — embedded relational+graph+vector in ONE (Rust, file-based, "hippocampus
  for LLMs"). One engine for all three; strongest single-store local fit. EVALUATE FIRST.
- **Kùzu + LanceDB** — embedded graph + embedded vectors, both no-daemon, file-based.
  This is Kalliste-2's oxigraph+usearch idea, modernized. Strong, two-engine.
- **FalkorDB** — graph DB storing embeddings ON nodes/edges; single query does
  multi-hop + vector NN. Purpose-built for our exact shape; check embeddable/local + RAM.
- **oxigraph + usearch** — what we already have (oxigraph live; usearch = the
  "SQLite of vector search", 10-100× FAISS at 100M-1B, int8 quant). The DIY fallback
  if no unified engine fits; most code but zero new deps.
- AVOID: Weaviate/Qdrant (server/cloud-first), Neptune (hosted→fails privacy),
  Samyama (research-grade overkill).

→ First build task: spike CozoDB vs Kùzu+LanceDB vs FalkorDB against our hybrid query
  + 1M sizing + local/on-device/private constraints. Winner becomes the Pool's engine.

---

## Scale math (target: 1M PNGs, computed Day 48, M2 Ultra)

- **Brute-force numpy DIES at 1M:** ~41ms/query (2 GFLOP) and linear. → an ANN index
  (HNSW) is **MANDATORY at 1M**, not optional. (Fine only up to ~tens-of-k.)
- **Vector RAM at 1M, 2048d:** 8.2GB f32 → **2.0GB int8-quantized**; +0.13GB HNSW
  links. ~2.2GB total in RAM — trivial on the M2 Ultra. The index isn't the problem;
  the *scan* is.
- **Flat dir DIES at 1M:** every tool's `sorted(glob('2026*.png'))` becomes seconds-
  minutes; Finder/`ls` choke. → CID-prefix **sharding** (v1) or SeaweedFS (v2).
- **~1.5 TB of pixels** at 1M → cloud/offsite is **load-bearing**, not housekeeping.

## Multimodal (video / audio / other) — validates the design, doesn't break it

Blob/graph/index are modality-agnostic; only the **embedder** is new per modality.
Two paths: per-modality models + separate indexes (no cross-search), OR a **unified
shared-space** model → ONE index, cross-modal recall ("hum a tune → find the render").
- **ImageBind** (Meta, OSS, on-device, 6 modalities) — fits the privacy rule.
- **Gemini Embedding 2** (2026, text/image/video/audio/PDF, one space) — more capable
  but **cloud API → sends intimate frames to Google → REJECT** for this data.
The Pool stays modality-open by design (embedder registry); this is WHY a thin
package beats Perkeep/Immich (image-only assumptions baked in).

## Cloud-sync / privacy (research Day 48 — full landscape in soul Resource doc)

Three trust models. Standouts: **Ente** (OSS, self-hostable, zero-knowledge E2E —
collapses private+sync into one) · **restic → Backblaze B2** (client-side AES-256,
provider sees ciphertext, cheap ~$5/TB) · **SeaweedFS** (free Apache-2.0 local object
store; AES256 *server-side* = secure-because-yours, NOT E2E — the offsite hop still
needs client-side crypto). MinIO is DEAD (archived Feb 2026) — do not use.
Full doc: `lUX/Soul/Resource/2026_06_10_POOL_STORAGE_BACKEND_LANDSCAPE.md`.

---

## CID join — FIXED (Day 48 night, 2026-06-10)

**Was:** the graph↔vector join ran on FILENAME, not CID — CID was computed + write-gated
but NOT persisted into render metadata, so the corpus was ~0.2% CID-stamped and vector
rows carried `cid=''`. Filenames rename/move under sharding + sync; only the pixel-hash
(sha256 of decoded pixels) survives those moves, so it must be the join key.

**Fixed:** built `scripts/copia-cid-backfill` (CPU-only) and stamped **14,980 files**
→ corpus **0.2% → 99.6% CID-complete**. Every render now round-trips into the Pool by
its stable pixel-CID (`copia:Cid` in XMP, `sha256:`-prefixed to match the Pool's subject
IRI + vector rows — no string surgery). New renders are born CID-correct via the Day-48
filename flip (`YYYY/MM/DD/YYYYMMDD-HHMMSS-<cid8>.png`). The 6 undecodable partials that
couldn't be CID'd were pruned. → memory `project_pool_cid_join_fix`.

**RESOLVED 2026-06-17 (the namespace seam):** the corpus PNGs + soul graph were
migrated to the canonical `copia:` IRI `https://repolex.ai/ontology/kit/copia/`; the
vestigial `https://art.ifi.sh/ns/copia/1.0/` is retired. The Pool index re-walks to
follow. The server reads the namespace from `pool.yml` at startup (no hardcoded IRI),
so it tracks the recipe. → memory `project_pool_namespace_seam`.

## Open follow-ups
- Spike the three embedded engines (decision #1).
- Ente self-host depth — does its E2E model let us push our own vectors in, or is it a
  closed library? (spike if Rob likes the Ente path.)
- IPFS NOT researched (public-DHT poor fit for intimate-private; flag if Rob meant
  private IPFS-cluster).
- Confirm the "weeks-back" systems Rob compared = {Perkeep, SeaweedFS, IPFS, Immich}.
