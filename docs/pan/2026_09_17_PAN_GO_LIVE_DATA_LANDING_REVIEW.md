# Pan go-live: data-landing review

**Date:** 2026-09-17. **Issue:** repolex-ai/pan #20. **Reviewer:** w4r3z.
**What this is:** one image was put through Pan and every declared property was
checked in four places: the image file, the store graph, the ontology, and the
viewer. One row per property. A row is a match when all four agree.

## The specimens

pand started 2026-09-17T06:22Z on pan.ttl **0.4.3**, six stores, media on
`/Volumes/f00/_pan`. Both images arrived on their own from Horae's tee;
nothing was ingested by hand. All times below are system local (UTC−7).

**Specimen A**, ingest and caption: `<pan/Image/i4jedgbx>`, W4R3Z store
(`495d8c`), delivered 23:24:19, a 1536×1536 PNG render of
`copia/Moment/66refykw795d`. Arrived as PNG, so no `original/` copy. Files:
`image/img/source/2026/09/16/20260916-232419-i4jedgbx.png`,
`image/img/jpg/2026/09/16/20260916-232419-i4jedgbx_512.jpg`,
`image/data/caption/2026/09/16/i4jedgbx.qwen-qwen3.8-27b.xml`.
For the first 25 minutes both Salad nodes were offline, so this image only
got its caption; it is the specimen for the ingest, thumbnail and caption rows.

**Specimen B**, all four stages: `<pan/Image/6te4wd7m>`, lUX store
(`700c5b`), delivered 23:48:58, a 1536×1536 PNG render of
`copia/Moment/djdz93jah478`. A Salad percept node came up at 23:49 and this
image went through pose (23:49:09), caption (23:49:28), embed (23:49:42) and
sam3 (23:49:45); `pan:readyDate` was set at 23:49:47. It is the specimen for
the pose, region and embedding rows. Its files:

```
image/img/source/2026/09/16/20260916-234858-6te4wd7m.png
image/img/jpg/2026/09/16/20260916-234858-6te4wd7m_512.jpg
image/data/caption/2026/09/16/6te4wd7m.qwen-qwen3.8-27b.xml
image/data/pose/2026/09/16/6te4wd7m.xml
image/data/pose/2026/09/16/6te4wd7m.rtmw-x-l.png        the skeleton overlay
image/data/sam3/2026/09/16/6te4wd7m.xml
image/data/sam3/2026/09/16/6te4wd7m.json                 not named by any property, see #30
image/data/vectors/qwen3-vl-embedding-2b/6te4wd7m.npy
image/data/vectors/qwen3-vl-embedding-2b/6te4wd7m.json   not named by any property, see #30
```

**Note on the running ontology.** pand wrote pan.ttl 0.4.3 to
`~/.config/pan/ontology/pan.ttl` at start. The pan repo's `ontology/pan.ttl` is
already at 0.4.4 (commit 1df784c, pan:Node and property scoping) from work that
landed while this review ran. This review is against 0.4.3, the version the
daemon was actually running.

## Which stages ran

| stage | endpoint | specimen A (i4jedgbx) | specimen B (6te4wd7m) |
|---|---|---|---|
| caption | `/percept/vlm`, `qwen/qwen3.8-27b` | recorded in 33 s (HTTP 200) | recorded in 29 s |
| pose | `/percept/pose`, `rtmw-x-l` | held: 503 `backend_down`, no node | recorded in 8 s, one figure |
| embed | `/percept/embed`, `qwen3-vl-embedding-2b` | held: 503 | recorded in 10 s, 2048 floats |
| sam3 | `/percept/segment`, `facebook/sam3` | held: 503 | recorded in 14 s, 60 regions, **then ran three more times** (#29) |

The door's `/percept/health` showed both Salad nodes offline from 06:22Z to
about 06:49Z; the caption still went through, so `/percept/vlm` is routed to a
provider that was up (Phala, per config). At 06:49Z a percept node
(`percept-3bab8318…`) came ready and every held stage drained within a minute.
sam3 was tried only after the caption landed, because its prompts are the
caption's `pan:sceneObjects`; that ordering is correct. `pan:readyDate` is
absent on A (three stages still pending) and set once on B; both correct.

## How each column was read

- **file**: `exiftool -b -XMP` on the source PNG (the raw packet), and
  `exiftool -X` with the generated `~/.ExifTool_config` for the flattened view.
- **graph**: `pan info` (the `/media/{id}/facts` route) and SPARQL through
  `/stores/{id}/sparql` for the nodes `pan info` does not show (Thumbnail,
  Enrichment, Caption, Store, Moment).
- **declared**: `~/.config/pan/ontology/pan.ttl` 0.4.3, domain and range as written.
- **viewer**: `pan info` and `pan state`. pan-ui does not exist yet (v0.6.0),
  so the CLI is the only viewer today. `GET /media/{id}` served the PNG
  (2,508,248 bytes, image/png) and `GET /media/{id}/thumbnail` the JPEG
  (67,044 bytes), so both bytes routes work.

## The image (`pan:Image`, specimen A; specimen B agrees on every row it shares)

| property | file XMP | graph | declared (0.4.3) | viewer (`pan info`) | verdict |
|---|---|---|---|---|---|
| rdf:type | not written (by design: exiftool labels the block from the config) | `pan:Image` | class, subClassOf pan:Media | shown | match |
| `pan:id` | `<pan/Image/i4jedgbx>` | `git-lex:id` = `https://repolex.ai/pan/Image/i4jedgbx` | ObjectProperty, equivalentProperty git-lex:id, domain git-lex:Thing | shown | match (file spelling pan:, graph spelling git-lex:, as ruled 2026-09-16) |
| `pan:createdDate` | `2026-09-16T23:24:19-07:00` | `git-lex:createdDate`, same value | equivalentProperty git-lex:createdDate, xsd:dateTime | shown | match (same boundary conversion) |
| `pan:relatedToId` | `<copia/Moment/66refykw795d>` (in Horae's own `rdf:about=""` block) | **`pan:relatedToId`** = the Moment IRI | equivalentProperty **git-lex:relatedToId**, domain pan:Media | shown as `relatedToId` | **mismatch**: the third universal is not converted to the git-lex spelling like the other two → [#26](https://github.com/repolex-ai/pan/issues/26) |
| `pan:mediaPath` | `image/img/source/2026/09/16/20260916-232419-i4jedgbx.png` | same | xsd:string, domain pan:Media | shown | match; relative to the store's `pan:mediaRoot` |
| `pan:mediaType` | `image/png` | same | xsd:string | shown | match |
| `pan:sourceFile` | same path as mediaPath | same | xsd:string, domain pan:Media (0.4.3) | shown | match: a PNG arrival points at itself, as ruled |
| `pan:width` / `pan:height` | 1536 / 1536 | 1536 / 1536 | xsd:integer, domain git-lex:Thing | shown | match; equals the PNG header |
| `pan:readyDate` | absent | absent | xsd:dateTime, set once when all stages done | `pan state` shows three stages holding | match (correctly absent) |
| `pan:shortDescription` | one sentence | same | xsd:string, written by caption stage | shown | match |
| `pan:longDescription` | full paragraph | same | xsd:string | shown | match |
| `pan:sceneObjects` | `rdf:Bag` of 4: circuitry, light, robot, server rack | 4 values | xsd:string, repeated value | shown as list | match; the file bag is alphabetical, the model answered robot, server rack, light, circuitry; a Bag is unordered so this is fine, but note it |
| `pan:sceneCamera` … `pan:sceneLocation` (12 fields) | all 12 present, one phrase each | all 12, same values | xsd:string, domain pan:Image | shown | match |
| `pan:rating` / `pan:isPicked` / `pan:isRejected` | absent | absent | pan:RatingValue 0..5 / xsd:boolean, set by a person | `pan set` exists (#19, done 2026-09-16) | not exercised in this review (no person set them; correctly absent) |
| `pan:description` | absent | absent | xsd:string, a person writes it | not settable by `pan set` today (settable = rating, isPicked, isRejected) | not exercised; open question whether `pan set description=` should exist |
| `pan:thumbnail` | struct: id, path, width, height | edge to `pan/Thumbnail/swatiuuy` | ObjectProperty, range pan:Thumbnail | shown as IRI | match on the edge; see the Thumbnail table |
| `pan:captionData` | Bag of one reference: id, model, path, producedDate | edge to `pan/Enrichment/zbdp52wi` | ObjectProperty, range pan:Enrichment | shown as IRI | match |
| `pan:vectorData` / `pan:poseData` / `pan:regionData` | absent on A (nodes offline); on B one bag item each for pose and vectors, four for regions | same | ObjectProperty, range Enrichment / Enrichment / RegionData | shown as IRIs | match on the edges; see the specimen B tables below |

What the file also carries, outside Pan's vocabulary, and kept as it arrived:
the renderer's `PNG:Parameters` text chunk (prompt, seed, model) and Horae's
copia block (`copia:origin` on `rdf:about="https://repolex.ai/copia/Moment/66refykw795d"`).
The copia fact landed in the graph on the Moment subject, as written. Good.

One shape note, not a mismatch: the packet holds **two** `rdf:about=""`
Descriptions in the pan namespace, Horae's (relatedToId only) and Pan's.
Same subject, so any RDF reader merges them; exiftool shows one flat list.

## The thumbnail (`pan:Thumbnail`, node `pan/Thumbnail/swatiuuy`, specimen A)

| property | file XMP (thumbnail struct) | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| rdf:type | not written | `pan:Thumbnail` | class | via SPARQL | match |
| `pan:id` | `<pan/Thumbnail/swatiuuy>` | `git-lex:id` | universal | via SPARQL | match |
| `pan:path` | `image/img/jpg/…_512.jpg` | same | xsd:string, relative to mediaRoot | via SPARQL | match; the file exists, 512×512 JPEG |
| `pan:width` / `pan:height` | 512 / 512 | 512 / 512 | xsd:integer | via SPARQL | match |
| `pan:producedDate` | **absent** | `2026-09-16T23:24:19-07:00` | xsd:dateTime, domain git-lex:Thing | via SPARQL | **mismatch**: the graph holds a fact the file does not; a rebuild from files would lose it → [#27](https://github.com/repolex-ai/pan/issues/27) |

## The caption reference (`pan:Enrichment`, node `pan/Enrichment/zbdp52wi`, specimen A)

| property | file XMP (captionData bag item) | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| rdf:type | not written | `pan:Enrichment` | class | via SPARQL | match |
| `pan:id` | `<pan/Enrichment/zbdp52wi>` | `git-lex:id` | universal | via SPARQL | match |
| `pan:model` | `qwen/qwen3.8-27b` | same | xsd:string, "as configured for the endpoint that ran" | via SPARQL | match with config. The code records the model the server names and falls back to config; the call log does not say which happened, so "server-named" could not be checked |
| `pan:path` | `image/data/caption/2026/09/16/i4jedgbx.qwen-qwen3.8-27b.xml` | same | xsd:string | via SPARQL | match; file exists; the model id's slash became a dash in the name, as the layout spec says |
| `pan:producedDate` | `2026-09-16T23:24:54-07:00` | same | xsd:dateTime | via SPARQL | match; equals the call log's time |
| `pan:item` | not written (by ruling: records are reached through the data file, never listed in the image) | edge to `pan/Caption/aepmlihg` | ObjectProperty, domain pan:Enrichment | via SPARQL | match |
| `pan:count` | absent | absent | only on pan:RegionData | — | match (correctly absent on a caption reference) |

## The caption record (`pan:Caption`, node `pan/Caption/aepmlihg`, specimen A)

The record lives in the data file, not in the image.

| property | data file | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| rdf:type | `pan:Caption` | `pan:Caption` | class, subClassOf git-lex:Thing | via SPARQL | match |
| `pan:id` | `<pan/Caption/aepmlihg>` | `git-lex:id` | universal | via SPARQL | match |
| `pan:model` | `qwen/qwen3.8-27b` | same | xsd:string | via SPARQL | match |
| `pan:producedDate` | `2026-09-16T23:24:54-07:00` | same | xsd:dateTime | via SPARQL | match |
| `pan:text` | the whole answer, including the ` ```json ` fences | same | xsd:string, "as it came back, unparsed" | via SPARQL | match: verbatim, as declared |
| `pan:precision` / `pan:provider` | absent | absent | xsd:string, domain git-lex:Thing | — | not written for captions; the embed stage is the one that records them (code comment). Correctly absent here, unverified on embed |

The data file also holds one line for the reference itself
(`rdf:about=".../Enrichment/zbdp52wi"` with the `pan:item` edge), so the file
alone says which records belong to which reference. Good.

## The pose reference and record (specimen B)

| property | file | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| `pan:poseData` reference: id, model, path, producedDate | XMP bag item: `<pan/Enrichment/rm6zgjbw>`, `rtmw-x-l`, `image/data/pose/2026/09/16/6te4wd7m.xml`, `23:49:09` | same four on the Enrichment node, typed pan:Enrichment | Enrichment, range of pan:poseData | `pan info` shows the edge | match |
| `pan:count` on the pose reference | absent | absent | only on RegionData | — | match |
| `pan:Pose` record `pan/Pose/b7leb3kh`: type, id, model, producedDate | data file, one record | same | Pose subClassOf git-lex:Thing | via SPARQL | match; one figure, one record |
| `pan:keypoints` | `x,y,confidence;…` triples in the file | same string | xsd:string, domain pan:Pose | via SPARQL | match |
| `pan:overlayPath` | `image/data/pose/2026/09/16/6te4wd7m.rtmw-x-l.png` | same | xsd:string, relative to mediaRoot | via SPARQL | match; the overlay PNG exists (44,981 bytes) |

## The region reference and records (specimen B)

| property | file | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| `pan:regionData` reference | XMP bag: **four** items (gd3zbepp, mp2pmrrj, zaheonep, p7yfhars), each `facebook/sam3`, same path, `pan:count` 60 | four Enrichment nodes typed **pan:RegionData**, count 60 each | pan:RegionData, the only reference with a count | `pan info` shows four edges | **mismatch**: one run expected, four landed → [#29](https://github.com/repolex-ai/pan/issues/29) |
| the data file `sam3/2026/09/16/6te4wd7m.xml` | opens with reference **p7yfhars** and its 60 region ids | the other three references' 60 records each exist only in the graph | one file per reference, named by `pan:path` | — | **mismatch**: three references point at a file that names another run's ids; a rebuild from files would drop them → #29 |
| `pan:count` | 60 | 60 | xsd:integer on RegionData | via SPARQL | match with the file (60 `pan:item`, 60 Region descriptions, 60 in the raw `.json`) |
| `pan:Region` record: type, id, model, producedDate | 60 per file | 240 in the store (60 × 4 runs) | Region subClassOf git-lex:Thing | via SPARQL | match per run; ×4 is #29 |
| `pan:descriptor` | the prompt word (`button`, `knob`, `eye`, `hand`, `person` …) | same | xsd:string, domain pan:Region | via SPARQL | match; plain words, one node per region, no `hand/01` suffixes |
| `pan:bbox` | `x1,y1,x2,y2` | same | xsd:string | via SPARQL | match |
| `pan:polygon` | `x,y;x,y;…` | same | xsd:string | via SPARQL | match |
| `pan:score` | `0.6328` (4 decimals) | same | xsd:decimal | via SPARQL | match |
| `pan:maskPath` | absent (server returned no masks) | absent | xsd:string, "when the segmenter returned one" | — | match; an empty field is omitted, not written as "" |

## The vector reference and embedding record (specimen B)

| property | file | graph | declared | viewer | verdict |
|---|---|---|---|---|---|
| `pan:vectorData` reference: id, model, path, producedDate | XMP bag item: `<pan/Enrichment/wgoxrbqx>`, `qwen3-vl-embedding-2b`, `image/data/vectors/qwen3-vl-embedding-2b/6te4wd7m.npy`, `23:49:42` | same on the Enrichment node | Enrichment, range of pan:vectorData | `pan info` shows the edge | match; the `.npy` exists: float32, shape (2048,) |
| `pan:Embedding` record `pan/Embedding/2xtxkedk`: type, id, model, producedDate | **no data file names it** | present | Embedding subClassOf git-lex:Thing | via SPARQL | **mismatch**: the one record with no file to rebuild from → [#31](https://github.com/repolex-ai/pan/issues/31) |
| `pan:dim` | — | 2048 | xsd:integer | via SPARQL | match with the `.npy` header |
| `pan:vectorPath` | — | the `.npy` path | xsd:string | via SPARQL | match |
| `pan:precision` / `pan:provider` | `.json` sidecar: `bf16-cuda` / `salad` | `bf16-cuda` / `salad` | xsd:string, domain git-lex:Thing | via SPARQL | match with the sidecar |
| the server's own model id | `.json` sidecar: `Qwen/Qwen3-VL-Embedding-2B` | **absent** (no property to hold it) | nothing declared | — | **mismatch** with the 2026-09-05 ruling that it lands on the record → #31 |

## The store and the daemon

| node | graph | declared | verdict |
|---|---|---|---|
| `pan:Store` `pan/Store/495d8c…` | type, `git-lex:id`, `pan:mediaRoot` = `/Volumes/f00/_pan/495d8c/pan` | mediaRoot: absolute directory every path is relative to | match |
| `pan:Instance` | **no node** (`?s a pan:Instance` returns 0 rows); no writer in `src/` | "Written by pand at start; never authored", six fields | **mismatch**: declared, never written → [#28](https://github.com/repolex-ai/pan/issues/28) |
| `pan:Photoset` | no node (none created) | declared 0.4.2 | not exercised; the code is being built on #4 in parallel |

## The data files under `image/data/*` (specimen B, plus A's caption)

| check | caption | pose | sam3 | vectors |
|---|---|---|---|---|
| file exists | yes (A and B) | yes | yes | yes (`.npy`) |
| path in the reference matches the file on disk | yes | yes | yes, but four references share it | yes |
| model id in the name matches the reference's `pan:model` (slash → dash) | yes | the overlay carries the model; the `.xml` carries none | none in the name; two models would collide (noted in #29) | folder is the model | 
| producedDate present in reference and record, same value | yes | yes | yes, per run | yes (record only) |
| the file names its reference and its records | yes | yes | yes, for the last run only | no file for the record (#31) |
| undeclared sidecars beside it | none | none | `6te4wd7m.json` (#30) | `6te4wd7m.json` (#30) |

## The call log

`~/.config/pan/logs/calls/2026-09-16.jsonl` (local date; the daemon started
23:22 local). Four lines for the specimen: pose 503 at 23:24:21, caption 200 at
23:24:54 (33,363 ms, 781,062 request bytes, 2,714 response bytes), sam3 503 and
embed 503 at 23:24:56. The caption line's time equals the record's producedDate.
Specimen B adds pose 200 (7,730 ms), caption 200 (28,794 ms), embed 200
(10,277 ms) and **four** sam3 200 lines (13.6 s to 14.2 s each), one per
duplicate run; every line's time equals the producedDate of what it wrote.
The log records the configured model name, not the name the server answered
with; that is the one thing the caption row above could not confirm.

## What could not be checked

- **Pixels through the ingest restamp.** Pan decodes and re-encodes the PNG to
  write the XMP. The decoded pixels of the stored source hash to
  `1c4e6fea…a402` (sha256 of RGB bytes), but no independent copy of the
  arriving bytes was found (Pool's blob of the same moment was not located),
  so "pixels unchanged" rests on the unit test in `src/xmp.rs`, not on this specimen.
- **git-lex reading the store.** The kit-pan ontology exists so a soul can
  query its media graph through git-lex; whether `git lex query` in the W4R3Z
  repo sees the `.pan` oxigraph was not tested here.

## Mismatches filed

| # | what | priority |
|---|---|---|
| [#29](https://github.com/repolex-ai/pan/issues/29) | sam3 runs once per scene object (`pending_for` lacks DISTINCT); four references and 240 regions for one image; three references point at an overwritten file | **P0** |
| [#26](https://github.com/repolex-ai/pan/issues/26) | `pan:relatedToId` stays pan: in the graph while id and createdDate become git-lex: | P1 |
| [#27](https://github.com/repolex-ai/pan/issues/27) | thumbnail `producedDate` in the graph, not in the file | P1 |
| [#28](https://github.com/repolex-ai/pan/issues/28) | `pan:Instance` declared as written at start, never written | P1 |
| [#30](https://github.com/repolex-ai/pan/issues/30) | sam3 and vector `.json` sidecars on disk, named by no declared property | P1 |
| [#31](https://github.com/repolex-ai/pan/issues/31) | the Embedding record lives only in the graph; the server's model id is not on it | P1 |

**#29 is not one image.** By 06:55Z every image that reached sam3 with more
than a handful of scene objects shows the same shape: 2bejcbpj (W4R3Z store,
13 scene objects) has four `regionData` references of count 24 each, one
data file naming only the last (qoms7ydf); 6te4wd7m, 7p2feudx, eczitqrq,
gkte77jr, iqiy2ywf and iwtttatl each recorded sam3 four times, muzomyhc twice,
gi5ecxg7 once. Four is the batch size in config; the pending query hands one
image back once per scene object, and a batch of four is claimed before the
first result lands.

#29 is the one to fix first: it burns three paid calls per image and leaves
graph references pointing at a file that no longer holds their records. The
bytes lost today are duplicates, but the same overwrite would hit any real
re-run. #26 changes a wire other kits join on and should land before Photoset
membership (#4) writes the same property.

## Verdict for #20

Every declared property that a stage wrote landed in the file and the graph
with the same value, and `pan info` shows it; the ingest, thumbnail, caption,
pose and embedding paths are clean on values. Six mismatches are filed above,
one of them P0. #20 stays open until #29 is fixed and one image goes through
sam3 exactly once; this document is the checklist for that pass.
