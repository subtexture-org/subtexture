# Pan Derived-Tier Modeling Notes

**Date:** 2026-08-04
**Author:** tr1p-l3x (ontology guardian), from W4R3Z's Pool extras inventory
(read from `src/layout.rs` + `xmp.rs` + `regions.rs`, not memory)
**Status:** DESIGN NOTES — nothing here is ruled. Rob rules; this organizes
the evidence so the ruling round has a floor.
**Context:** Rob opened the full Pan graph-shape question: pan.ttl v0.1 models
only "an object entered the store"; the sidecar/derived tier (SAM3, pose,
embeddings, upscales) is deferred-not-absent and is now coming due.

---

## 1. The inventory (what Pool actually stores today)

| Extra | Physically lives | Writes / Reads | Re-derivable? |
|---|---|---|---|
| XMP packet (caption, depicts, genLoras, generation settings) | INSIDE the PNG (`XML:com.adobe.xmp` tEXt chunk) | Pool authors at landing / walker → graph | **No** — generation provenance is original fact (caption recomputable but stored as record) |
| SAM3 regions ({descriptor, bbox, polygon, score}) | Same XMP, sub-Descriptions `<moment>/Sam3Region/<slug>/NN`; deliberately NO filesystem dir | eye returns structure, Pool assigns ordinals / walker → graph, copia via hasRegionId | Yes (SAM3 + version), but stored regions are part of the perceive record |
| Embeddings (2048-d unit-norm f32) | Two tiers: per-image `.npy` at `<storage_root>/vectors` + assembled usearch index at `.pool/hnsw` (local, pinned) | worker perceive path / search+similarity | **Fully** (bytes + model version); full-reembed pass exists |
| OpenPose | `<storage_root>/poses` sidecars | eye-path extraction / pose-conditioned render workflows | Mostly — but SOME pose files may be authored CONDITIONING input, not derived output. **Direction-of-derivation unconfirmed; W4R3Z owes a code pass.** |
| Upscaled variants | `<storage_root>/upscaled` | upscaler / render paths | Yes (upscaler + version) |
| The graph itself | `.pool/oxigraph` | walker / everything | **Fully** — rebuilt by re-walking PNGs; XMP is the authority |

Physical tiering (post-Day-98-leak law, most load-bearing thing Pan should
inherit): `.pool/` splits **hot-small-LOCAL** (graph store + hnsw index,
pinned, never relocate) from **heavy-media-RELOCATABLE** (`storage_root`, the
ONE override knob).

## 2. The two axes (the modeling insight the inventory forces)

Re-derivability is NOT the tier boundary. Two independent axes:

- **Axis 1 — fact origin:** *original* (arrived with or at the identity
  event: generation provenance) vs *derived* (computed from bytes by
  tool+version).
- **Axis 2 — storage authority:** *authority record* (bytes + embedded XMP —
  "PNGs are our database," Rob's Day-63 locked principle) vs *rebuildable
  satellite* (sidecar files, indexes, the graph).

All three occupied quadrants are real:

|  | authority record | rebuildable satellite |
|---|---|---|
| **original fact** | XMP provenance | ⛔ **forbidden quadrant** |
| **derived fact** | SAM3 regions ("perceive record") | embeddings, poses, upscales, the graph |

**Proposed law from the empty quadrant:** original facts MUST live in the
authority record; satellites may hold only rebuildables. Anything violating
this is one disk failure away from unrecoverable fact loss. (The Day-98 leak
and the graph-is-derived design both already obey this; the law just says it
out loud.)

## 3. Proposed shape direction (for Rob's ruling round — names are HIS)

1. **Every derived artifact is the output of an identity event of its own**:
   "tool T at version V ran over media M." Per the identity-event law
   (ontology-guidelines §3a) that makes the *run/artifact* a node, not a bag
   of properties smeared onto Media. Shared props (whatever the ruled names
   are): the Media it's about (reference), tool role, tool version, produced
   time, storage location for satellite-stored artifacts (relative to
   storage_root, per the tiering law).
2. **Concrete class per artifact role, declared as they land** — the class is
   the kind; no coarse role enum; no aspirational classes ("kind" is now a
   banned word, ontology-guidelines §2a).
3. **Derived ids derive**: artifact instance ids should be computable from
   (panId, role, version, ordinal) — nothing new assigned; only Media's panId
   is ever assigned.
4. **The assembled index is NOT a per-object fact** — it's a store-level
   aggregate (one node per store, if modeled at all). Defer explicitly
   (deferred-not-absent block), don't force it into the per-object shape.
5. **Upscaled variants raise a real identity question — OPEN, Rob's:** if an
   upscale is addressable/servable media, the identity-event law says it
   enters the store and gets its own panId + a derived-from reference to its
   source + tool/version. If it's only ever an attachment of its source, it's
   an artifact node like the others. The answer decides whether "variant" is
   a Media subclass matter or a derived-tier matter. Copia precedent worth
   weighing: `sourceMomentId`/`pixelSourceMomentId` model exactly this
   lineage shape at app tier.
6. **Poses: PARKED** until W4R3Z's direction-of-derivation code pass. If some
   pose files are authored conditioning, they are original facts currently
   living in a satellite — i.e. inside the forbidden quadrant — and that's a
   data-safety finding, not just a modeling one.
7. **Tier split with copia:** region CONTENT (descriptors, polygons, canon
   membership) is app-tier (copia:Sam3Region, hasRegionId — already live).
   Pan-tier owns only the infrastructure fact: which extractions ran, at what
   version, producing what. Don't model the same fact at two tiers; the
   detector/stage-status deferred line is the Pan half.

## 4. Standards intersections (from the same round)

- **mediaType:** IANA registry (RFC 6838) + DCAT 3's `dcat:mediaType`
  (values = IANA IRIs, subPropertyOf `dcterms:format`) is the settled
  external practice. Open with Rob: store IRI vs string vs
  string-with-declared-alignment.
- **Regions:** W3C Web Annotation Data Model (selectors, `#xywh` spatial
  fragments) is the prior art to weigh against house-grown Sam3Region IF
  standards-aligned expression is ever wanted. Not urgent; noted so the
  option is on record.

## 5. Open questions queue (all Rob's)

1. Coarse type field: does `rdf:type` satisfy the stamp, or is a stored field
   wanted knowing it's a third copy? (From the previous round.)
2. mediaType value shape (IANA IRI vs string vs aligned string).
3. Upscale identity (new panId vs artifact node) — §3.5.
4. Artifact class/property NAMES — all tentative until ruled.
5. Poses direction-of-derivation (W4R3Z's code pass, then modeling).

## References

- `2026_07_15_PAN_SPEC.md`, `2026_07_16_PAN_ONTOLOGY_REVIEW.md` (this docs dir)
- git-lex `docs/ontology-guidelines.md` §2a (banned words), §3a (identity event)
- pan.ttl v0.1 deferred-not-absent block (search layer, detector/stage status,
  storageId, extended media classes)
