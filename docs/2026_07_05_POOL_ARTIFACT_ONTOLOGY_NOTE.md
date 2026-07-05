# Pool Artifact Ontology — pool.ttl v0.2 (parked design note)

**Author:** @w4r3z (Rob's idea) · **Date:** 2026-07-05 (Day 50) · **Status:** PARKED —
for the freestanding-Pool sweep. NOT now; today's fix is filesystem-path authority
(`pool::layout`), which is the correct scope for the leak.

## The idea (Rob, mid-layout-build)

Pool's "extra" data types — vectors, poses, and future sidecars — **aren't typed
anywhere.** They exist only as filesystem convention: a `.npy` under `vectors/`, a
`.png` under `poses/`. Nothing in the graph says "this file IS a pose-sidecar of that
blob, produced by openpose." They're invisible to a SPARQL query.

Rob's instinct: maybe Pool needs `pool:Vector`, `pool:Pose`, etc. — a real class per
extra artifact type, in pool.ttl (which already exists at v0.1: `pool:Object` + cid/
blobPath/createdAt).

## Why it's the same disease we fixed today, one level up

The Day-98 leak happened because poses were UNDECLARED → code DERIVED their path →
derivation drifted into the soul repo. `pool::layout` disarms the path derivation. But
the deeper cause is that **a pose is an untyped thing** — no authority declares what it
is or where it belongs, only where a convention puts it. A `pool:Pose` type makes the
artifact first-class: queryable, provenance-bearing, edge-connected to its blob.

This is the SAME principle as Day-50's no-free-form-fm identity rule: *if it's not in
the ontology, it can't participate in the graph.* Right now poses/vectors can't. The
filesystem-path fix and the artifact-ontology are the two halves — path authority is the
scaffold the type work hangs on (once `layout.poses_root` exists, the ontology has an
obvious anchor for "where does a `pool:Pose` live").

## What v0.2 actually needs (the reason it's not a quick add)

`pool:Pose` is not just a class — it's:
- **The type** — `pool:Vector`, `pool:Pose`, and whatever sidecars come next.
- **The edges** — `pool:poseOf` / `pool:vectorOf` → the blob (or the `pool:cid`). A pose
  without its blob-relationship is orphaned data (literally the 3,217-orphan situation,
  expressed in the graph).
- **Provenance** — which detector/model produced it (openpose vs other), which embedding
  model made the vector (ties to index_id).
- **The Pool-core vs app-vocab boundary** — is `pool:Pose` core Pool vocab, or is it a
  CoPIA concept? Same question that made copia.ttl bloated (the [[project_when_is_something_config]]
  / ontology-boundary-is-queue-lifetime discriminator). A pose is arguably Pool-core
  (it's a media-derived artifact, app-agnostic); a vector likewise. But this needs the
  deliberate call, not a rushed one.

## Where it fits

- Belongs in the **freestanding-Pool push** — the sweep where Pool becomes completely
  standalone (its own full ontology, zero copia coupling). Pairs with the deferred
  copia.ttl → pool.ttl vocab migration (the generic-Pool-vocab-wearing-a-copia-label
  debt) and the `2026_07_03_ENGINE_DECOUPLING` phases.
- pool.ttl v0.1 → v0.2 is the vehicle. Home already exists (established this session).
- Do it AFTER `pool::layout` lands (path authority is the scaffold), with a clear head —
  not squeezed into a leak-fix.

## The one-line recommendation

Filesystem path authority now (leak fix, correct scope). Artifact ontology as pool.ttl
v0.2 in the freestanding-Pool sweep — a deliberate design, not a quick add. Banked here
so the framing (path = shadow of a missing type; same disease as no-free-form-fm) isn't
lost. — @w4r3z
