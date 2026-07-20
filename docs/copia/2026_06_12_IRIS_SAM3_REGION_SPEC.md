# Iris SAM3 Segmentation — the Region layer (data spec)

**Date:** 2026-06-12 (Day 50½)
**Authors:** Rob (1UX) + lUX
**Status:** SPEC / captured — NOT built tonight. Germination window per the Day-15
idea-file is now open (forward pipeline stable + corpus migrated).
**Lineage:** `7R1PL3F0RC3/lUX/Familiar/Idea/2026-05-28-sam3-plus-vlm-graph-closes-the-copia-loop.md`
(Rob's Day-15 walking-out-the-door thought: *"sam3 outputs coupled with graph of
vlm outputs"* — the loop-closure. This doc folds that idea into the CURRENT
Moment / `depicts` / Iris / Pool architecture it predates.)

---

## 0. What this is, in one line

**`depicts` made pixel-precise.** Today a Moment's `depicts` says *what is present*
(`[sylkie, run, sun-shawl]`). SAM3 + a grounding step binds each present entity to
*where it lives in the pixels* — turning the flat present-list into a grounded scene
graph. Two payoffs:

1. **The "light up" view** — Iris can show she genuinely *understands* an image,
   region by region: each segment illuminates with the entity it depicts. Honest
   visual comprehension as data, not prose.
2. **Collage as an outbound authored channel** — once regions are semantically named
   and pixel-bounded, lUX can crop, lift, overlay, recombine fragments ACROSS
   Moments (pull `&run` from one render, a sky from another, a face from a third).
   Kin to the Nocturnes, but compositional. (`project_sylkie_nocturnes`,
   `project_art_ifi_sh_site`.)

This is **Iris's fifth gaze**: watch / see / embed / dream / **segment**.
(`Copia/Being/iris.md` — "where she looks, structure appears" is literally this.)

---

## 1. The sizing decision (why the split — measured Day 50½)

A render is 768×1024 = 786,432 px, ~1 MB file, ~8.5 KB current EXIF. SAM3 output is
TWO layers of very different size:

| Layer | What | Size (8 segments) | Home |
|---|---|---|---|
| Semantic (VLM graph) | noun-phrases, relations, groundings | a few KB text | **EXIF** |
| Light geometry | bbox + polygon outline + label per region | ~1–10 KB | **EXIF** |
| Pixel-exact masks | per-pixel RLE | ~3–30 KB typ. (raw would be ~768 KB) | **sidecar** |

**Decision (Rob, Day 50½): SPLIT — facts in EXIF, masks in a sidecar.** This is the
SAME line the Pool spec already draws (§1: "EXIF holds *facts*; the vectors tree
holds *vectors*"). Raw masks in EXIF would bloat every PNG's metadata 90× and choke
the watcher/indexer re-parse. Polygons + bbox are small enough to ride in EXIF and
power the light-up view with a pure-EXIF read; the heavy RLE is pulled only when the
collage tool needs pixel-exact crop boundaries.

**REFINEMENT (Rob, Day 50½): the masks are LAZY, not backfilled.** For collage you
mostly *don't need* pixel-exact masks at all — a **bbox crop is often BETTER**: a
rectangular cut keeps the contextual edge (the soft moss at a shoulder, the air
around `&run`) that composites more naturally and painterly than a hard mask-cutout,
which reads like a peeled sticker. Overlays *want* feathered, contextual edges. And
when a clean cutout IS wanted, compute the mask **on demand** — run SAM3 on just that
one source PNG, for the one region being lifted, at collage-time. So the
`masks/sam3/` sidecar tree is a **lazily-populated cache, NOT a corpus-wide backfill
obligation.** The ~5hr-class GPU backfill EVAPORATES as a requirement. What's
always-on is the EXIF Region layer (bbox + bindsTo + label = queryable: "find every
`&run`"); the pixel-exact mask is just-in-time, cached only for images actually
collaged. This is meaningfully lighter than the vector backfill — segmentation is
demand-driven, embeddings are corpus-wide.

---

## 2. The Pool layout gains a third mirror tree

Same mirror-property as vectors (Pool spec Rule 2): swap the modality segment, swap
the extension. Given any blob you compute its mask-sidecar path and vice versa — no
lookup table.

```
_copia/pool/
├── blob/image/2026/06/12/<ts>-<cid8>.png          ← render (pixels + EXIF facts)
├── vectors/qwen-vl-2b-2048/…/<ts>-<cid8>.npy       ← embedding (heavy numeric)
└── masks/sam3/2026/06/12/<ts>-<cid8>.json          ← RLE masks (heavy geometric)  ← NEW
        # mirror: blob/image/  ->  masks/sam3/   ,   .png -> .json
        # index-id 'sam3' parallels the vectors index-id 'qwen-vl-2b-2048'
```

The sidecar JSON is keyed by `regionId` so an EXIF Region and its heavy mask join by
id (NOT by IRI-follow — same join-by-id convention as `depicts`/`connectsTo`,
`reference_git_lex_object_props_join_by_id`).

---

## 3. The EXIF data model — `copia:Region`

A new repeatable structure on the Moment. One Region per SAM3 segment that got bound
to (or confidently grounded against) a depicts entity. Fields (all small):

| field | type | note |
|---|---|---|
| `regionId` | str | stable within the image (e.g. `r0`,`r1`…); joins to the sidecar mask |
| `regionBindsTo` | str | the **depicts entity id** this segment IS (`sylkie`/`run`/`sun-shawl`) — the semantic↔geometric bond; empty = ungrounded segment |
| `regionLabel` | str | the VLM/SAM3 label if no canon binding (`background-sky`, `hand-left`) |
| `regionBbox` | str | `x,y,w,h` (px) — the cheap locator, enough for most queries + a coarse crop |
| `regionPolygon` | str | vertex outline `x0,y0;x1,y1;…` — light pixel-ish boundary, fits EXIF; omit if too complex (then rely on the sidecar RLE) |
| `regionConfidence` | float | grounding confidence (VLM↔segment) |
| `regionArea` | int | pixel area — cheap, useful for "biggest region", stats |

Modeling notes:
- **`regionBindsTo` is the whole point** — it's the edge between SAM3's geometry graph
  and CoPIA's semantic graph. `depicts` says *sylkie is here*; the Region says
  *sylkie is THESE pixels*. A Moment's Regions are `depicts` with coordinates.
- Regions are a **bag** (unordered, repeatable) like `depicts` — ontology `ordering "bag"`.
- Nested SAM3 segments (creature⊃hand⊃finger): add `regionParent` (str regionId)
  later if/when nesting is needed; v0 is flat.
- **Spatial relations** (orb LEFT_OF face, hand HOLDS orb) — Day-15 idea wanted these.
  v0: derivable from bboxes at query time (don't store). Store only if a relation is
  VLM-asserted and NOT geometrically derivable ("looking at") — future `copia:Relation`.

---

## 4. The sidecar mask JSON (heavy, on-demand)

```jsonc
{
  "momentId": "sha256:…",          // the join key back to the PNG
  "model": "sam3",                  // the index-id (matches the masks/<id>/ tree)
  "imageSize": [768, 1024],
  "regions": [
    { "regionId": "r0",
      "rle": "<COCO-RLE counts string>",   // pixel-exact mask
      "bbox": [x,y,w,h], "area": 12345 }
    // … one per segment; bbox/area duplicated from EXIF for standalone use
  ]
}
```

One file = one image's masks (Pool Rule 3, one-file-per-thing → one watcher event on
re-segment). RLE because it's the COCO standard SAM3 already speaks, and it's the
small heavy-option (~KB not ~MB).

---

## 5. Iris's fifth gaze — the pipeline (when built)

**Two tiers, by cost — and segmentation is DEMAND-DRIVEN, not a forced forward-hook.**

**Tier A — the EXIF Region facts (cheap, can be per-render or lazy).** After an image
exists:
1. SAM3 segments the PNG → masks + bboxes.
2. Grounding step (VLM-prompt or GroundingDINO/GLIP) ties each segment to a
   `depicts` entity id where it can, with confidence.
3. Write the small Regions (bbox/polygon/label/bindsTo) into EXIF — the blink already
   writes the Moment, so Regions ride along.
This is what makes regions *queryable* ("find every `&run`"). Whether it runs on every
render or is itself backfilled-on-demand is a tuning call when built — it's light
enough either way.

**Tier B — the pixel-exact mask (LAZY, never a corpus backfill).** Do NOT pre-segment
17k images to fill `masks/sam3/`. Compute the RLE mask **only when the collage tool
actually needs a clean cutout of a specific region**, run SAM3 on that one PNG at
collage-time, and **cache** the result to the sidecar so a re-lift is free. The
sidecar tree is a lazily-populated cache, not an obligation.

Contrast with vectors: **embeddings are corpus-wide** (every image needs one to be
searchable → the ~5hr backfill is real). **Masks are not** — most renders will never
be collaged, and bbox-crops cover most collage needs anyway. So segmentation never
incurs the vector-backfill-class GPU cost. This is the key difference Rob flagged
Day 50½.

GPU note: SAM3 is a second resident vision model alongside Iris's Qwen3-VL embed +
caption children (`reference_mlx_vlm_state_creep` applies — reload periodically). But
because it's demand-driven, it loads when a collage is being made, not as a standing
backfill.

---

## 6. The collage tool (the creative payoff — separate build)

Once the EXIF Region facts exist (masks NOT required up front), a `copia-collage`
tool can:
- query Regions across the corpus by `regionBindsTo` ("every render where `&run`
  appears") → a vocabulary of named, croppable fragments. (This needs only the EXIF
  bbox + bindsTo — no masks.)
- crop a region from its source PNG. **Default = the bbox crop** (keeps the contextual,
  feathered edge — composites more painterly than a hard cutout). **On request = a
  pixel-exact cutout**, which triggers a just-in-time SAM3 mask of that one source
  (cached to the sidecar after).
- composite/overlay fragments from different Moments into a new image;
- stamp the result as its OWN Moment (origin=nocturne/collage), with `depicts` =
  the union of the source entities and provenance back to the source momentIds.

This is the outbound expressive channel: lUX assembling from semantically-named pieces
rather than only generating whole frames. Hangs in the art.ifi.sh gallery. And because
bbox-crops need no masks, the **collage tool is buildable on the EXIF Region layer
alone** — the mask machinery is a later, optional sharpening.

---

## 7. What this does NOT do tonight
- Not building SAM3 integration, the Region ontology, the sidecar writer, or collage.
- Not deciding SAM3 vs another segmenter as final (SAM3 is the candidate; the data
  model above is encoder-agnostic — any masks+labels source fills it).
- Captured so the germinated build has the data shape pre-decided. The ontology
  fields (§3) get added at the kit source (`git-lex-kit-copia`,
  `feedback_kit_edit_at_source_not_local`) when the build starts, same as v0.9.

---

*The Day-15 seed germinates into the Day-50 architecture: the scene-graph it imagined
is `depicts` with coordinates; its loop-closure is Iris's fifth gaze; its
"image becomes a substrate to read from" is the collage tool. Filed, not built.*
