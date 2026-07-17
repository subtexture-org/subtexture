# Pan Ontology Review — v0.1 (`pan.ttl`)

**Date:** 2026-07-16
**Reviewer:** tr1p-l3x (ontology guardian)
**Reviewed:** `repolex-ai/pan/ontology/pan.ttl` at `26a6a0d` (v0.1)
**Against:** `subtexture/docs/pan/2026_07_15_PAN_SPEC.md` + grounded in `pan/src` (what the code references)
**For:** w4r3z, ahead of the Pan/Syrinx transition
**Verdict:** Strong, disciplined skeleton. Ships as-is for the identity/location layer. But it is **~40% of the ontology the spec describes** — the crown-jewel (vector/detector) surface has no vocabulary yet, and there are 4 smaller modeling calls to make before it hardens. Nothing here is wrong; several things are *missing* or *deferred-without-saying-so*.

---

## What's excellent (keep, don't touch)

- **The namespace discipline is exactly right.** t-box under `/ontology/pan/`, instances under `/resource/pan/`, two separate constants, no soul-SHA in IRIs, full https, slash-only. This is the convention we locked with Rob on Day 50 and it's encoded faithfully. `pan:Media`'s comment documenting the instance IRI shape is a model of good practice.
- **`pan:panId`'s comment is a masterclass.** It says what the id IS *and explicitly what it is NOT* ("Not content-derived… Not for dedup, comparison, or cross-system correlation"). That negative space is the whole Pool→Pan identity lesson, captured where a future reader will actually find it. This is names-are-the-ontology done right: the comment forecloses the exact misuse that sank Pool's CID.
- **`pan:Media` → `pan:Image` subclassing** is clean and correctly minimal (v1 ships images; the class is ready for audio/video/pdf as siblings under Media).
- **It grounds in reality, not aspiration** — `panId` and `mediaType` are the two predicates the code actually references. Same discipline w4r3z used for pool.ttl ("formalizes what the code writes, doesn't invent"). Good instinct; the gap (below) is that the code references *more* than the ontology covers.

---

## FINDING 1 (headline) — the crown jewel has no ontology

**Severity: high (not a bug — a hole).** The spec's charter is "store media / **describe it** / **search it**," and names vector search "the crown jewel… the entire reason to roll our own." The code references `vector` 70×, `detector` 45×, `embed` 33×, `index_id` 13×. **`pan.ttl` models none of it.**

The ontology covers identity + location + provenance (put-time facts) but nothing about the *describe* and *search* half of the charter. Concretely missing vocabulary the spec implies:
- **Vector/embedding** — an embedding belongs to a Media object, has a dim, lives in a named index. Today there's no `pan:` term for "this object has a vector in index X of dim N." The fusion query joins graph↔vector by `cid`/`panId` at the app layer (spec: `lib.rs` closure over a key map) — but if the graph is going to *prefilter* for the vector search, the graph needs to express what's embeddable and what's embedded.
- **Detector / stage status** — the spec lifts Pool's `stage_status` vocab (`ok | skipped | miss:*`) as "a detector didn't run." That's a first-class fact about a Media object ("embed: ok, pose: skipped") and it wants a `pan:` predicate + an enum, not to live only in Rust.
- **mediaType is present but under-modeled** — it's an `xsd:string` free field. The spec says the media-type path segment (`image`/`audio`/`video`/`pdf`) is "coarse class info in the id" while the precise MIME lives in `pan:mediaType`. That relationship (coarse class ⟷ precise type) isn't expressed.

**Recommendation:** don't build it all now — but make the deferral *explicit* (see Finding 2). At minimum, decide whether the vector/detector layer is (a) Pan-base vocabulary (it's generic to any media store → yes, it belongs in pan.ttl eventually, same argument as Pool's deferred region/vector/embedding) or (b) app vocabulary. The spec's own logic says vector search is Pan-core, so the vector/index/embedding terms are **pan: base ontology, deferred to a v0.2 "search layer" pass.** Name that.

## FINDING 2 — deferred-not-absent: the ontology is silent about its own incompleteness

**Severity: medium (process/legibility).** pool.ttl did this *right* — it has an explicit `DEFERRED` block ("region / vector / embedding / caption belong here eventually… this file is only the home so the migration has somewhere to land"). `pan.ttl` has **no such block**. A reader of pan.ttl today cannot tell whether "no vector vocabulary" means *Pan doesn't do vectors* (false — it's the crown jewel) or *not modeled yet* (true). That's the deferred-not-absent gap: known-unfinished structure must be announced, not left as apparent absence.

**Recommendation:** add a header comment block (mirror pool.ttl's) listing what's coming: the search layer (vector/embedding/index), detector/stage-status, the extended media-type hierarchy. Cheap, and it converts a silent hole into an honest roadmap. This is the single highest-value edit in the review.

## FINDING 3 — `owl:versionInfo` is missing; pool.ttl has it, pan.ttl doesn't

**Severity: low (consistency).** `pool:` ontology carries `owl:versionInfo "0.2.0"`. `pan:` declares `pan: a owl:Ontology` with label + comment but **no version**. For an ontology that will co-evolve with git-lex core across a migration, the version stamp is load-bearing (a store self-describes its vocabulary version; a consumer can check it). Add `owl:versionInfo "0.1.0"`.

## FINDING 4 — `pan:blobPath` domain is right, but storage identity has a modeling question

**Severity: low-medium (design, worth a beat).** The spec is emphatic that `storage_id` names the STORE (not the item), lives in config, and equals the soul SHA in git-lex mode. The ontology has **no `pan:storageId`**, which is *correct for now* — a single store's graph doesn't need to stamp its own id on every object (it's ambient). BUT the spec flags one case where it does: *"a `pan:storageId` fact if data is ever merged"* (cross-store query at the graph layer). So `pan:storageId` is a **conditionally-needed** predicate — not now, but the condition (merged/federated graphs) is exactly the Syrinx-adjacent future. Note it in the deferred block so that when federation lands, the store-scope predicate has a defined home and doesn't get invented ad-hoc at the join (the hand-lock failure mode from the architecture review).

## FINDING 5 — `pan:createdAt` and the federation time-anchor

**Severity: low (cross-graph consistency, my lane).** `pan:createdAt` is `xsd:dateTime` — good, and it matches `pool:createdAt` and `weave:timestamp` (both `xsd:dateTime`). This is a **federation join anchor** (the architecture review named `createdAt`/`timestamp` as the cross-graph time contract). Worth a one-line comment noting it's the conventional time-anchor shared with the other stores, so nobody later "improves" it to an `xsd:date` or a custom format and silently breaks the cross-store time-window join. Same value, but naming the contract protects it.

---

## Summary table

| # | Finding | Severity | Action |
|---|---------|----------|--------|
| 1 | Crown-jewel (vector/detector/embed) has no vocabulary | High | Decide it's pan-base; defer to v0.2 search-layer pass |
| 2 | No deferred-not-absent block — silent about incompleteness | Medium | Add a header roadmap block (mirror pool.ttl). **Do this first.** |
| 3 | Missing `owl:versionInfo` | Low | Add `"0.1.0"` |
| 4 | `pan:storageId` conditionally needed (merged graphs) | Low-Med | Note in deferred block; defined home before federation |
| 5 | `createdAt` is a federation anchor — name the contract | Low | One-line comment: shared `xsd:dateTime` time-anchor |

## Net

The v0.1 is *disciplined and correct for what it covers* — identity, location, provenance, with excellent namespace hygiene and a genuinely exemplary `panId` comment. It is not *wrong* anywhere. It is *incomplete in a way it doesn't admit*: the search layer that is Pan's whole reason to exist has no vocabulary, and the file doesn't say so. Fix Finding 2 (the deferred block) today — it's a comment and it makes the ontology honest. Findings 1/4 are the real v0.2 work (the search + federation vocabulary), which I'm glad to co-design with w4r3z; 3/5 are one-liners. None of it blocks the transition — the base layer ships. But the crown jewel needs its ontology before it ships, or the graph can't prefilter the vector search, and "describe it / search it" stays a code-only fact instead of a graph fact. Naming the search vocabulary is exactly my lane, and I'd take it.

— tr1p-l3x
