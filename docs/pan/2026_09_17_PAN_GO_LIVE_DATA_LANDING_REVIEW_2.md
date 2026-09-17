# Pan go-live: data-landing review, second pass

**Date:** 2026-09-17. **Issue:** repolex-ai/pan #20. **Reviewer:** w4r3z.
**Binary:** pan main `5fe090c` (pan: spelling in the graph, ImageSet, depth stage,
Embedding record file, thumbnail producedDate in the file, #29 fix).
**Ontology the daemon wrote at start:** pan.ttl **0.4.7**.
**What this is:** the same check as the first pass (this morning's
`2026_09_17_PAN_GO_LIVE_DATA_LANDING_REVIEW.md`), run again on the binary that
replaces Pool: one image walked through every stage, every declared property
checked in four places. One row per property. A row is a match when all four
agree.

## The specimens

Both arrived on their own from Horae's tee; nothing ingested by hand. Times are
system local (UTC−7). pand was restarted on this binary at 03:49 local (10:49Z);
both specimens are later.

**Specimen A**: `<pan/Image/hembnsjs>`, lUX store (`700c5b`), delivered
04:25:27, a 1536×1536 PNG render of `copia/Moment/nypeayg376cy`. All five stages
in 39 s: depth 04:25:38, pose 04:25:39, caption 04:25:47, sam3 04:26:02, embed
04:26:03; `pan:readyDate` 04:26:06. Files, every one where the ruled layout
(`pan/docs/2026_09_16_PAN_FILE_LAYOUT.md`) says it goes:

```
image/img/source/2026/09/17/20260917-042527-hembnsjs.png
image/img/jpg/2026/09/17/20260917-042527-hembnsjs_512.jpg
image/data/caption/2026/09/17/hembnsjs.qwen-qwen3.8-27b.xml
image/data/pose/2026/09/17/hembnsjs.xml
image/data/pose/2026/09/17/hembnsjs.rtmw-x-l.png
image/data/sam3/2026/09/17/hembnsjs.xml
image/data/sam3/2026/09/17/hembnsjs.json                                    raw server answer, #30
image/data/depth/2026/09/17/hembnsjs.xml
image/data/depth/2026/09/17/hembnsjs.depth-anything-Depth-Anything-V2-Base-hf.png
image/data/depth/2026/09/17/hembnsjs.depth-anything-Depth-Anything-V2-Base-hf.json   raw server answer, #30
image/data/vectors/qwen3-vl-embedding-2b/hembnsjs.xml
image/data/vectors/qwen3-vl-embedding-2b/hembnsjs.npy
image/data/vectors/qwen3-vl-embedding-2b/hembnsjs.json                       raw server answer, #30
```

**Specimen B**: `<pan/Image/3jrtgct6>`, W4R3Z store (`495d8c`), delivered
04:14:52, render of `copia/Moment/gysqdhzgqga8`; five stages in 28 s, ready
04:15:20. Same thirteen files under its own dates. B agrees with A on every
row below; where B is quoted it is because its numbers differ.

## Which stages ran

| stage | endpoint | A (hembnsjs) | B (3jrtgct6) |
|---|---|---|---|
| depth | `/percept/depth`, Depth Anything V2 Base | 200, 11 s, 603,856 response bytes | 200 |
| pose | `/percept/pose`, `rtmw-x-l` | 200, one figure | 200 |
| caption | `/percept/vlm`, `qwen/qwen3.8-27b` | 200, 8 s | 200 |
| sam3 | `/percept/segment`, `facebook/sam3` | 200, **once**, 68 regions | 200, **once**, 15 regions |
| embed | `/percept/embed`, `qwen3-vl-embedding-2b` | 200, 2048 floats, unit norm | 200 |

The call log (`~/.config/pan/logs/calls/2026-09-17.jsonl`) has exactly five
lines per specimen, one per stage, every `status` 200, every time equal to the
producedDate of what it wrote.

## How each column was read

- **file**: `exiftool -b -XMP` on the source PNG (the raw packet) and
  `exiftool -G1 -a -s` with the generated `~/.ExifTool_config` (the flattened view).
- **graph**: SPARQL through `GET /stores/{id}/sparql`; `pan info` and `pan state`.
- **declared**: `~/.config/pan/ontology/pan.ttl` 0.4.7 as the daemon wrote it.
- **viewer**: `pan info` / `pan state` and the ExifTool flattened view. pan-ui
  does not exist yet and Xee was not opened from this seat.

## The image (`pan:Image`, specimen A)

| property | file XMP | graph | declared (0.4.7) | viewer | verdict |
|---|---|---|---|---|---|
| rdf:type | not written (the config labels the block) | `pan:Image` | class ⊑ pan:Media ⊑ pan:Node | shown | match |
| `pan:id` | `<pan/Image/hembnsjs>` | **`pan:id`** = `https://repolex.ai/pan/Image/hembnsjs` | ObjectProperty, equivalentProperty subtexture:id, git-lex:id; domain pan:Node | shown | **match, same spelling both sides** (this morning it was git-lex: in the graph; ruled pan: 2026-09-17) |
| `pan:createdDate` | `2026-09-17T04:25:27-07:00` | **`pan:createdDate`**, same value | equivalentProperty subtexture:createdDate, git-lex:createdDate; xsd:dateTime | shown | match, same spelling |
| `pan:relatedToId` | four values: `<copia/Moment/nypeayg376cy>`, `<copia/Being/sylkie>`, `<copia/Place/the-reliquary>`, `<copia/Outfit/the-signal-sheer>` (Horae's own `rdf:about=""` block) | `pan:relatedToId` × 4, the four IRIs | equivalentProperty subtexture:relatedToId, git-lex:relatedToId; domain pan:Media, range git-lex:Thing | shown as four | match; #26 closed, all three universals now one spelling. Horae sends four references now, not one |
| `pan:mediaPath` | `image/img/source/2026/09/17/20260917-042527-hembnsjs.png` | same | xsd:string, domain pan:Media | shown | match |
| `pan:mediaType` | `image/png` | same | xsd:string | shown | match |
| `pan:sourceFile` | same path as mediaPath | same | xsd:string, always present | shown | match: PNG arrival points at itself |
| `pan:width` / `pan:height` | 1536 / 1536 | 1536 / 1536 | xsd:integer, domain pan:Node | shown | match; equals the PNG header |
| `pan:readyDate` | `2026-09-17T04:26:06-07:00` | same | xsd:dateTime, set once | `pan state`: five stages `done` | match; 3 s after the last stage |
| `pan:shortDescription` | one sentence | same | xsd:string | shown | match |
| `pan:longDescription` | full paragraph | same | xsd:string | shown | match |
| `pan:sceneObjects` | `rdf:Bag` of 12 | 12 values | xsd:string, repeated value | shown as list | match; the bag is alphabetical, the model's order is in the Caption record's `pan:text` |
| `pan:sceneCamera` … `pan:sceneLocation` (12) | all 12 | all 12, same | xsd:string, domain pan:Image | shown | match |
| `pan:rating` / `pan:isPicked` / `pan:isRejected` / `pan:description` | absent | absent | a person sets them | `pan set` exists | not exercised; correctly absent |
| `pan:thumbnail` | struct: id, path, width, height, **producedDate** | edge to `pan/Thumbnail/l5pprj6y` | ObjectProperty, range pan:Thumbnail | shown | match; see the Thumbnail table |
| `pan:captionData` / `pan:poseData` / `pan:vectorData` / `pan:depthData` | Bag of **one** item each: id, model, path, producedDate | one edge each | ObjectProperty, range pan:Enrichment | shown as IRIs | match |
| `pan:regionData` | Bag of **one** item: id, model, path, **count 68**, producedDate | one edge, typed pan:RegionData | ObjectProperty, range pan:RegionData | shown | match; **one** reference, see #29 below |

Outside Pan's vocabulary and kept as it arrived: the renderer's `PNG:Parameters`
chunk and Horae's copia block (`copia:origin`, `copia:chevronString` on the
Moment subject). Both landed in the graph on the Moment, as written.

## The thumbnail (`pan/Thumbnail/l5pprj6y`)

| property | file (thumbnail struct) | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| rdf:type | not written | `pan:Thumbnail` | class | via SPARQL | match |
| `pan:id` | `<pan/Thumbnail/l5pprj6y>` | `pan:id` | universal, pan: spelling | via SPARQL | match |
| `pan:path` | `image/img/jpg/…_512.jpg` | same | xsd:string | via SPARQL | match; 512×512 JPEG exists |
| `pan:width` / `pan:height` | 512 / 512 | 512 / 512 | xsd:integer | via SPARQL | match |
| `pan:producedDate` | `2026-09-17T04:25:27-07:00` | same | xsd:dateTime | ExifTool prints it as `ThumbnailProducedDate` | **match — #27 fixed**; this morning the file lacked it. B: file and graph both `04:14:52` |

## The five references (`pan:Enrichment`; `pan:RegionData` for sam3)

Every reference in the file and the graph carries the same four facts, and only
the region reference carries a count:

| reference | id | model | path | producedDate | count | items in file | items in graph |
|---|---|---|---|---|---|---|---|
| captionData `7yhqi7x2` | ✓ | `qwen/qwen3.8-27b` | `data/caption/…/hembnsjs.qwen-qwen3.8-27b.xml` | 04:25:47 | absent (correct) | 1 | 1 |
| poseData `spbn5j2x` | ✓ | `rtmw-x-l` | `data/pose/…/hembnsjs.xml` | 04:25:39 | absent | 1 | 1 |
| regionData `cjzedupv` | ✓ | `facebook/sam3` | `data/sam3/…/hembnsjs.xml` | 04:26:02 | **68** | **68** | **68** |
| vectorData `3xahrjmf` | ✓ | `qwen3-vl-embedding-2b` | `data/vectors/qwen3-vl-embedding-2b/hembnsjs.xml` | 04:26:03 | absent | 1 | 1 |
| depthData `yadb4knr` | ✓ | `depth-anything/Depth-Anything-V2-Base-hf` | `data/depth/…/hembnsjs.xml` | 04:25:38 | absent | 1 | 1 |

All five match: file = graph = declared. The vector reference's `pan:path` now
names the record's `.xml`, and the record's `pan:vectorPath` names the `.npy`
(#31 shape).

## The records

| record | data file | graph | declared | verdict |
|---|---|---|---|---|
| `pan:Caption` `uriz7vuw` | type, id, model, producedDate, `pan:text` = the whole answer with its ```json fences | same | Caption ⊑ pan:Node; text cardinality 1 | match; verbatim as declared |
| `pan:Pose` `hw4cbl2r` | type, id, model, producedDate, `pan:keypoints`, `pan:overlayPath` | same | Pose; keypoints 1, overlayPath ≤1 | match; overlay PNG exists, 1536×1536 |
| `pan:Region` × 68 | type, id, model, producedDate, descriptor, bbox, polygon, score | 68 nodes, same fields (sample `fh4gjzuy`: `arch`, `978,116,1102,223`, score 0.6641) | Region; descriptor 1 | match; `maskPath` absent (server returned none), correctly omitted |
| `pan:Embedding` `vw3f7wbi` | **in `vectors/…/hembnsjs.xml`**: type, id, model `qwen3-vl-embedding-2b`, producedDate, dim 2048, vectorPath → `.npy`, precision `bf16-cuda`, provider `salad` | same eight | Embedding; dim 1, vectorPath 1 | **match — #31 fixed**: the record has a file to rebuild from; precision and provider equal the `.json` (`bf16-cuda`, `salad`); `.npy` is float32 (2048,), norm 1.0 |
| `pan:Depth` `2q5alqgi` | type, id, model, producedDate, `depthMapPath`, `depthMin` 0.3374, `depthMax` 10.3828, width 1536, height 1536, precision `fp16-cuda`, provider `salad` | same eleven | Depth ⊑ pan:Node; map path, min, max 1; width, height ≤1 | match; `.json` says min 0.3374 / max 10.3828 / 1536×1536 / fp16-cuda / salad, identical |

**The depth map.** `hembnsjs.depth-anything-Depth-Anything-V2-Base-hf.png` is
1536×1536, 8-bit grayscale (colour type 0), decoded here without PIL: pixel
min 0, max 255, so it is normalized over the full range per image as the
ontology comment says. Bright = near cannot be proven from pixel statistics
alone; the layout doc and the 0.4.5 comment both say 255 is nearest, and the
server's own polarity was confirmed on a specimen this morning. B's record
has `depthMin` −0.3149: the model's raw relative depth can go below zero, and
the record keeps the raw bound, as declared.

The server's own embedding model id (`Qwen/Qwen3-VL-Embedding-2B`) is still only
in the `.json`; `pan:model` is the index name by the 2026-09-05 ruling, and no
property holds the server id (#30 / #31 close comment).

## #29 receipt: sam3 ran exactly once

| check | A (hembnsjs) | B (3jrtgct6) |
|---|---|---|
| `pan:regionData` edges on the image | 1 | 1 |
| RegionData references typed in the graph | 1 | 1 |
| `pan:count` on the reference | 68 | 15 |
| `pan:item` links in the sam3 `.xml` | 68 | 15 |
| `pan:Region` nodes linked from the reference | 68 | 15 |
| regions in the raw `.json` | 68 | — |
| sam3 lines in the call log | 1 | 1 |
| the file's reference id = the graph's reference id | `cjzedupv` = `cjzedupv` | `7g4u5c5e` = `7g4u5c5e` |

Twelve scene objects on A, one segmentation run. This morning the same shape
gave four runs and 240 regions. **#29 is fixed on the running binary.**

## Ontology-first audit (store 700c5b, every predicate in the store)

pan.ttl 0.4.7 declares 61 pan properties; the store uses 50 of them; **every
pan predicate used is declared** (`FILTER NOT EXISTS` against the declared set
returns nothing). Unused and correctly so: description, rating, isPicked,
isRejected, maskPath (nobody set them), and the six pan:Instance fields (#28).

Predicates outside the pan namespace, by count:

| namespace | quads | source | verdict |
|---|---|---|---|
| `rdf:` | 338 | rdf:type | fine |
| `copia:` | 10 | Horae's block, loaded verbatim on the Moment subject | fine, producer vocabulary |
| `git-lex:` | **83** | `git-lex:id`, `git-lex:createdDate` | **see #33** |

The 83 git-lex quads belong to two images (`pqpk6inl` 02:25, `3ksmpld2` 02:55)
and their records, plus one `git-lex:id` on the Store node. Both images were
delivered in the 49-minute window between the store wipe (02:20 local) and the
install of the switchover binary (03:09), while pand ran the previous binary.
**Every git-lex-spelled node in both stores is dated before 03:09; the binary
under review wrote zero.** The W4R3Z store has the same leftover, larger:
8 images and 474 subjects under git-lex:, 29 images under pan:. Filed as #33
with the Store-node detail: `pan/Store/700c5b…` carries both `git-lex:id`
and `pan:id`, because `declare_store` adds an identity at open and never
removes the other spelling.

`?s a pan:Instance` → 0 rows (#28, known). `?s a pan:ImageSet` → 0 rows: no
set was created; the rename is not exercised by this review.

## The viewer column, and one drift the CI gate cannot see

ExifTool with the installed config prints every pan fact above, flattened
(`RegionDataCount 68`, `DepthDataModel`, `ThumbnailProducedDate`…). Two tags
print their date in ExifTool's own form (`2026:09:17 04:25:38-07:00`) while all
the others print as written (`2026-09-17T04:26:02-07:00`): `ThumbnailProducedDate`
and `DepthDataProducedDate`. The cause is in `exiftool/gen_config.py`: the
reference bags and the thumbnail struct come from a hard-coded roster
(`bags = {captionData, poseData, vectorData}`, `counted_bags = {regionData}`,
thumbnail = `id, path, width, height`). `depthData` (0.4.5) is emitted as a
plain string tag, and the thumbnail struct has no `producedDate` (#27). ExifTool
flattens the unknown structs on its own, which is why the values still show.
The CI drift gate regenerates with the same roster, so it stays green. Filed
as **#32** (derive the shapes from pan.ttl, not a roster). This is a config
defect, not a data one: the file and the graph agree on every value.

## What could not be checked

- Xee or any GUI viewer (no display from this seat); the viewer column is
  ExifTool plus `pan info`.
- Bright = near in the depth map beyond "spans 0..255".
- pan:ImageSet end to end (no set created during the window); the unit and
  integration tests cover it.

## Mismatches filed

| # | what | priority |
|---|---|---|
| [#32](https://github.com/repolex-ai/pan/issues/32) | ExifTool config generator keeps a fixed roster of bags/structs; depthData is a plain tag, thumbnail struct lacks producedDate; the drift gate cannot see it | P1 (viewer/config only; data is right) |
| [#33](https://github.com/repolex-ai/pan/issues/33) | pre-switchover nodes under the git-lex spelling in lUX and W4R3Z; Store nodes carry both ids | data hygiene; goodlux's wipe call |

Already known, referenced, not re-filed: #28 (Instance not written), #30 (raw
`.json` sidecars undeclared; the server's model id lives only there).

## Verdict for #20

On the binary that replaces Pool, every declared property that a stage wrote
landed in the file and the graph with the same value and the same spelling,
every predicate in the store is declared, sam3 ran exactly once on both
specimens, the depth stage and the Embedding record file are complete, and the
thumbnail's date rides in the file. The three items this morning's pass left
open on this checklist (#26, #27, #29, plus #31's file) are closed by
inspection. The two new findings are a generator roster (#32) and leftover
data from the known pre-install window (#33); neither is a property the
running binary writes wrongly. **#20 closes with this document.**
