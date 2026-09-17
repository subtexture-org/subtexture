# Pan ontology proposals: depth, face identity, index-in-place, preview image

**Status:** proposal. Nothing here is in `pan.ttl`. Each section is one
decision, written so it can be ruled on its own; the four do not depend on
each other. Written by w4r3z, 2026-09-16, against `pan.ttl` 0.4.4.

Each section gives: what the issue asked for, the conventions the current
ontology already fixes, every option with its Turtle, a sample of what the
chosen shape looks like inside an image's XMP, and my answer. Every option's
Turtle was appended to a scratch copy of `pan.ttl` and run through the kit
checker (`check-kit-ontology.py`); the result is noted per section. The
scratch copies are not committed.

Terms used throughout:

- **Reference**: the small node an image carries in its XMP for one stage's
  output file. It has `pan:id`, `pan:model`, `pan:producedDate` and
  `pan:path`. The image's `pan:captionData`, `pan:poseData`,
  `pan:regionData` and `pan:vectorData` are references. A reference is a
  `pan:Enrichment`.
- **Record**: one node inside a stage's data file, reached from the
  reference by `pan:item`. A `pan:Region`, a `pan:Pose`, a `pan:Caption`,
  a `pan:Embedding` are records. Records never hang off the image directly
  (option B, ruled 2026-09-16, issue #18).
- **Data file**: the XML file under `image/data/<stage>/YYYY/MM/DD/` that
  holds one reference and its records.

Conventions every option below follows, because `pan.ttl` 0.4.4 fixes them:

- every node carries `pan:id` (cardinality 1 on `git-lex:id`);
- every date is `<what>Date`;
- the image carries references only; records come through `pan:item`;
- `pan:count` exists on `pan:RegionData` only;
- the model is data (`pan:model`), never part of a name;
- no new universals; the git-lex universals are reached through the
  `owl:equivalentProperty` bridge already declared;
- every path is declared, relative to `pan:mediaRoot`; nothing is found by
  filesystem convention.

---

## A. Depth (issue #24)

### What the issue asks for

A depth stage. For every image, Depth Anything V2 Base returns a depth map:
a grayscale picture the same shape as the image where brightness means
distance from the camera. The issue also lists five facts read from the
map: depth of field (shallow, medium, deep), the depth of the main
subject's plane, how well the subject separates from the background,
whether the subject touches the ground plane, and a "floating subject"
flag.

The issue wrote the map under `image/depth/`. Since then the layout split
into `img/` (pictures) and `data/` (what models said about pictures). A
depth map is model output about the picture, like the pose overlay PNG
that already sits in `data/pose/`, so this proposal puts it in
`image/data/depth/YYYY/MM/DD/`, a 16-bit grayscale PNG, beside the stage's
XML data file.

One thing to know before choosing: Depth Anything V2 returns only the
map. The five facts are not model output. Each needs a rule someone
writes: which pixels are "the subject" (from the pose skeleton or the
regions), what "the ground plane" is, what counts as shallow. No such rule
exists in Pan or on the Salad runner today.

### What every option shares

The reference on the image, `pan:depthData`, has the same shape as
`pan:poseData`. The record class is written `pan:Depth` below, matching
the short-noun pattern of the other records (Region, Pose, Caption,
Embedding); the issue spelled it `pan:DepthEstimation`. The name is a
ruling, not mine.

```turtle
pan:Depth a owl:Class ;
    rdfs:subClassOf pan:Node ;
    rdfs:label "Depth" ;
    rdfs:comment "One monocular depth estimate of an image: which model, and where its depth map is. The map is a file, never a graph literal." .

pan:depthData a owl:ObjectProperty ;
    rdfs:label "depth data" ;
    rdfs:comment "Reference to a depth-estimation output file for this image. One per model." ;
    rdfs:domain pan:Image ; rdfs:range pan:Enrichment .

pan:depthMapPath a owl:DatatypeProperty ;
    rdfs:label "depth map path" ;
    rdfs:comment "Path to the 16-bit grayscale depth map PNG, relative to pan:mediaRoot. Brighter is nearer. Declared, never inferred from the record's id." ;
    rdfs:domain pan:Depth ; rdfs:range xsd:string .

pan:Depth rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty git-lex:id ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:model ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:producedDate ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:depthMapPath ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:width ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:height ; owl:maxCardinality 1 ] .
```

`pan:width` and `pan:height` are already declared with domain `pan:Node`,
so the record can say the map's pixel size without a new property (the
model works at its own resolution, usually smaller than the image). The
name `depthMapPath` follows `pan:maskPath` and `pan:overlayPath`; the issue
spelled it `depthMap`.

### Option A0: no depth stage

Today's state. Nothing declared, nothing written.

### Option A1: the map only

The block above and nothing more. The record says which model, when, and
where the map is. Anything a reader wants from the map (depth of field,
subject plane) it computes when it needs it, from the map and the pose or
region data that already exist. Declares only what the model actually
returns.

Checker on the scratch copy: 0 errors, 0 advisories.

### Option A2: the map plus the five facts, on the record

The block above, plus five properties on `pan:Depth`:

```turtle
pan:DepthOfFieldValue a rdfs:Datatype ;
    owl:onDatatype xsd:string ;
    owl:oneOf ( "shallow" "medium" "deep" ) .

pan:depthOfField a owl:DatatypeProperty ;
    rdfs:label "depth of field" ;
    rdfs:comment "shallow, medium or deep, read from the depth map. One of the three words, nothing else." ;
    rdfs:domain pan:Depth ; rdfs:range pan:DepthOfFieldValue .

pan:focalPlaneDepth a owl:DatatypeProperty ;
    rdfs:label "focal plane depth" ;
    rdfs:comment "Depth of the main subject's plane, 0.0 nearest to 1.0 farthest, relative to this image only. Never a distance in metres." ;
    rdfs:domain pan:Depth ; rdfs:range xsd:decimal .

pan:layerSeparationScore a owl:DatatypeProperty ;
    rdfs:label "layer separation score" ;
    rdfs:comment "How far the subject's depth sits from the background's, 0.0 to 1.0. Higher is more separated." ;
    rdfs:domain pan:Depth ; rdfs:range xsd:decimal .

pan:groundPlaneContact a owl:DatatypeProperty ;
    rdfs:label "ground plane contact" ;
    rdfs:comment "true when the subject's lowest points sit on the estimated ground plane. Set true or false; omit when no subject was found." ;
    rdfs:domain pan:Depth ; rdfs:range xsd:boolean .

pan:floatingSubjectAnomaly a owl:DatatypeProperty ;
    rdfs:label "floating subject anomaly" ;
    rdfs:comment "true when the subject has no ground plane contact where one is expected. Omit when no subject was found." ;
    rdfs:domain pan:Depth ; rdfs:range xsd:boolean .

pan:Depth rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:depthOfField ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:focalPlaneDepth ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:layerSeparationScore ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:groundPlaneContact ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:floatingSubjectAnomaly ; owl:maxCardinality 1 ] .
```

The facts sit inside the depth data file. Finding "every shallow depth of
field image" is two hops: `?img pan:depthData ?d . ?d pan:item ?r .
?r pan:depthOfField "shallow"`.

Checker: 0 errors. (The `owl:oneOf` datatype is the same construction as
`pan:RatingValue`, which the checker already accepts.)

### Option A3: the map on the record, the five facts on the image

Same record as A1, and the five properties from A2 with
`rdfs:domain pan:Image` instead of `pan:Depth`, restricted `maxCardinality
1` in the `pan:Media` block. This is what the scene fields do: the caption
stage writes `pan:sceneMood` onto the image itself, so a graph pattern on
the object finds it in one hop (test (d) in the ontology header: anything
that must be searchable by pattern on the object). Same trade the scene
fields made: the image's XMP grows by five lines, and a re-run of the
depth stage overwrites them.

Checker: 0 errors.

### Sample XMP, option A1

Inside the image's `<rdf:Description>`:

```xml
<pan:depthData>
 <rdf:Bag>
  <rdf:li rdf:parseType="Resource">
   <pan:id>&lt;pan/Enrichment/q8x2mk4p&gt;</pan:id>
   <pan:model>Depth-Anything-V2-Base-hf</pan:model>
   <pan:path>image/data/depth/2026/09/20/abcd1234.xml</pan:path>
   <pan:producedDate>2026-09-20T14:02:11-07:00</pan:producedDate>
  </rdf:li>
 </rdf:Bag>
</pan:depthData>
```

The data file `image/data/depth/2026/09/20/abcd1234.xml`:

```xml
<rdf:Description rdf:about="https://repolex.ai/pan/Enrichment/q8x2mk4p">
  <pan:item rdf:resource="https://repolex.ai/pan/Depth/v3nq7c2w"/>
</rdf:Description>
<rdf:Description rdf:about="https://repolex.ai/pan/Depth/v3nq7c2w">
  <rdf:type rdf:resource="https://repolex.ai/ontology/pan/Depth"/>
  <pan:id>&lt;pan/Depth/v3nq7c2w&gt;</pan:id>
  <pan:model>Depth-Anything-V2-Base-hf</pan:model>
  <pan:precision>fp16-cuda</pan:precision>
  <pan:provider>salad</pan:provider>
  <pan:producedDate>2026-09-20T14:02:11-07:00</pan:producedDate>
  <pan:depthMapPath>image/data/depth/2026/09/20/abcd1234.depth-anything-v2-base-hf.png</pan:depthMapPath>
  <pan:width>518</pan:width>
  <pan:height>777</pan:height>
</rdf:Description>
```

### Options and my answer

Options: A0 no depth stage; A1 the map only; A2 the map plus five facts on
the record; A3 the map on the record, five facts on the image.

My answer is A1. The model returns a map; declaring the map is declaring
what exists. The five facts have no producer yet: each is a rule nobody
has written, and a declared property with no writer is the thing the
ontology gate refuses. When a rule exists and something reads its output,
A2 or A3 is one more bump, and by then it will be known whether the facts
are searched on the image (A3) or read from the record (A2).

---

## B. Face identity (issue #10)

### What the issue asks for

Two things. First, a face stage: detect faces, and for each face a
bounding box and a 512-number identity vector from InsightFace (ArcFace),
so "every shot of this person across ten years" is a vector search.
Second, a 64-bit dHash on every image (a tiny fingerprint of the picture's
brightness gradients) so near-identical frames can be found by counting
differing bits.

This section is about the ontology for both. The Iris route, the runner
and the index are code and stay on #10.

### What is already settled that shapes this

- A face run yields one record per face found, in one file, like a
  segmentation run yields one Region per thing found. `pan:count` was
  ruled for regions only (0.3.7); a face file is counted by reading it,
  like a pose file. No count on the face reference.
- `pan:bbox` and `pan:score` have domain `pan:Region`; `pan:vectorPath`
  and `pan:dim` have domain `pan:Embedding`. A Face record that carries a
  box and a vector needs those domains widened, or needs to be one of
  those classes.
- Machine tags were ruled out of pan (0.3.8): loose labels belong to
  git-lex or subtexture. A person's identity is the same kind of thing: a
  fact about the world, not about the media store.

### Part 1: the Face record

Every option shares the reference, `pan:faceData`, with the shape of
`pan:poseData`:

```turtle
pan:faceData a owl:ObjectProperty ;
    rdfs:label "face data" ;
    rdfs:comment "Reference to a face-detection output file holding this image's faces. One per model. No count: read the file." ;
    rdfs:domain pan:Image ; rdfs:range pan:Enrichment .
```

#### Option B0: no face stage

Today's state.

#### Option B1: `pan:Face` under `pan:Node`, widen bbox/score/vectorPath/dim to `pan:Node`

```turtle
pan:Face a owl:Class ;
    rdfs:subClassOf pan:Node ;
    rdfs:label "Face" ;
    rdfs:comment "One detected face: its box in the image and where its identity vector file is. Not a person; a person is a Thing elsewhere this record may relate to." .

# pan:bbox, pan:score: rdfs:domain pan:Region  →  rdfs:domain pan:Node
# pan:vectorPath, pan:dim: rdfs:domain pan:Embedding  →  rdfs:domain pan:Node

pan:Face rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty git-lex:id ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:model ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:producedDate ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:bbox ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:score ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:vectorPath ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:dim ; owl:cardinality 1 ] .
```

Four domains widen the way `pan:width` and `pan:height` were widened to
`pan:Node` in 0.4.4. The vector goes in
`image/data/vectors/insightface-512/<id>-<n>.npy`, one per face, beside
the image's own vector files; `<n>` is the face's position in the file.

Checker: 0 errors.

#### Option B2: `pan:Face` under `pan:Region`, widen only vectorPath/dim

A face is an outlined thing with the model's own word for it: exactly a
Region. Face inherits `pan:bbox`, `pan:score`, `pan:descriptor`
(always `"face"`), `pan:polygon` and `pan:maskPath`, and adds the vector.

```turtle
pan:Face a owl:Class ;
    rdfs:subClassOf pan:Region ;
    rdfs:label "Face" ;
    rdfs:comment "A Region that is a face, with the path to its identity vector file. Not a person." .

# pan:vectorPath, pan:dim: rdfs:domain pan:Embedding  →  rdfs:domain pan:Node

pan:Face rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:vectorPath ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:dim ; owl:cardinality 1 ] .
```

Two domains widen instead of four, and a face answers every query written
for regions (`?r a pan:Region` finds faces too). The cost is that `pan:Region`
requires `pan:descriptor`, so every face carries the constant `"face"`,
and a face file from InsightFace has no polygon or mask, which Region
allows (both `maxCardinality 1`).

Checker: 0 errors.

#### Option B3: two records per face, a Region and an Embedding

The face file holds a `pan:Region` (descriptor `"face"`, bbox, score) and
a `pan:Embedding` (vectorPath, dim) per face, and a new property joins
them:

```turtle
pan:embedding a owl:ObjectProperty ;
    rdfs:label "embedding" ;
    rdfs:comment "The identity Embedding record made from this Region's pixels. Only on a face region today." ;
    rdfs:domain pan:Region ; rdfs:range pan:Embedding .
```

No class named Face at all, no domain changes. Two nodes per face and one
join in every query. Note that a property named `pan:embedding` was
deleted in 0.3.8 as a direct image-to-record link; this would be a
different property with the same name, which the changelog would have to
say out loud.

Checker: 0 errors.

### Part 2: where a person lives

The Face record is a fact about pixels. "This face is Sarah" is a fact
about a person. Every option in Part 1 leaves the person out of the
record; this part is where the link goes.

#### Option I0: nowhere yet

The vectors are indexed. "All shots of this face" is a vector search from
one chosen face; clustering happens at search time. No node says who the
person is. Nothing to declare.

#### Option I1: the Face relates to a Thing in another namespace

`pan:relatedToId` widens from `pan:Media` to `pan:Node`, so a Face record
can carry `<copia/Being/sarah>` or `<subtexture/Person/…>` or whatever
Thing the person is, in whichever kit owns people. Pan says nothing about
what a person is; it only points. A person naming a face cluster writes
one `pan:relatedToId` per face record (through a `pan set` for records,
which does not exist yet; `pan set` writes only image fields today).

```turtle
# pan:relatedToId: rdfs:domain pan:Media  →  rdfs:domain pan:Node
```

Checker: 0 errors.

#### Option I2: a `pan:Person` class in pan

Pan declares people. Against it: the tag ruling. A person is not a media
store fact, and two kits declaring people (copia already has Beings) is
two truths for one thing.

```turtle
pan:Person a owl:Class ;
    rdfs:subClassOf pan:Node ;
    rdfs:label "Person" ;
    rdfs:comment "A person a face was recognised as." .
```

Checker: 0 errors (the checker cannot see the duplication argument).

#### Option I3: a person class in the subtexture base ontology

The same as I1 for pan (widen `pan:relatedToId` to `pan:Node`), with the
person class declared in `subtexture.ttl` by tr1p, so every kit shares
one notion of a person. Nothing in pan beyond I1; the request goes to
tr1p through goodlux.

### Part 3: the dHash

A 16-character hex string on the image, one per image, computed at ingest
from the 512 px rendition.

#### Option H0: not now

Parked beside `pan:pixelHash`, which was parked today (2026-09-16) for the
same reason: nothing reads it yet. When pan-ui's duplicate view exists it
is one property.

#### Option H1: `pan:dHash` on `pan:Media` now

```turtle
pan:dHash a owl:DatatypeProperty ;
    rdfs:label "difference hash" ;
    rdfs:comment "64-bit difference hash of the picture as 16 hex characters, computed by pand at ingest. A near-duplicate check, never an identity." ;
    rdfs:domain pan:Media ; rdfs:range xsd:string .

pan:Media rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:dHash ; owl:maxCardinality 1 ] .
```

Written at ingest, it costs one line in every image's XMP and a
backfill for images stored before it.

Checker: 0 errors.

### Sample XMP, option B1 + I1

On the image:

```xml
<pan:faceData>
 <rdf:Bag>
  <rdf:li rdf:parseType="Resource">
   <pan:id>&lt;pan/Enrichment/h2k9tp4m&gt;</pan:id>
   <pan:model>insightface/buffalo_l</pan:model>
   <pan:path>image/data/face/2026/09/20/abcd1234.xml</pan:path>
   <pan:producedDate>2026-09-20T14:03:40-07:00</pan:producedDate>
  </rdf:li>
 </rdf:Bag>
</pan:faceData>
```

In `image/data/face/2026/09/20/abcd1234.xml`, one record per face:

```xml
<rdf:Description rdf:about="https://repolex.ai/pan/Face/m4x8qn2v">
  <rdf:type rdf:resource="https://repolex.ai/ontology/pan/Face"/>
  <pan:id>&lt;pan/Face/m4x8qn2v&gt;</pan:id>
  <pan:model>insightface/buffalo_l</pan:model>
  <pan:producedDate>2026-09-20T14:03:40-07:00</pan:producedDate>
  <pan:bbox>412,88,606,331</pan:bbox>
  <pan:score>0.97</pan:score>
  <pan:vectorPath>image/data/vectors/insightface-512/abcd1234-1.npy</pan:vectorPath>
  <pan:dim>512</pan:dim>
  <pan:relatedToId>&lt;copia/Being/sarah&gt;</pan:relatedToId>
</rdf:Description>
```

The last line is present only once a person has named the face.

### Options and my answer

Part 1 options: B0 no face stage; B1 Face under Node, four domains widen;
B2 Face under Region, two domains widen; B3 a Region plus an Embedding per
face.
Part 2 options: I0 nowhere yet; I1 Face relates to a Thing elsewhere;
I2 pan:Person; I3 a person class in subtexture, linked as I1.
Part 3 options: H0 not now; H1 pan:dHash on Media now.

My answer is B2 for the record, I1 for the person, H0 for the hash.
B2 because a face is a region and every region query then finds faces for
free; the constant descriptor is one word. I1 because Pan should point at
a person, never define one, and widening `pan:relatedToId` to every node
is the same move already made for `pan:id` and `pan:createdDate`; whether
the person class ends up in copia or subtexture is not Pan's decision,
so I3 is I1 plus a request to tr1p, made when a person class is actually
needed. H0 because it is exactly `pan:pixelHash`'s situation and that was
parked today.

---

## C. Index-in-place fields (issue #22)

### What the issue asks for

The design of the referenced mode: a store that points at photos where
they already are, copies nothing, writes XMP into the files it can and a
`.xmp` sidecar beside the ones it cannot (camera RAW), and keeps its own
graph, index and derived pictures on a drive that travels. The issue lists
seven points; this section covers the ones that are ontology, one at a
time, and leaves the walk and the queue to the tracker design being
written today at
`subtexture/docs/pan/2026_09_16_PAN_INGEST_TRACKER_SQLITE_DESIGN.md`.

### What is already declared

- `pan:Store` with `pan:mediaRoot`: every path in the graph is relative to
  it.
- `pan:Media` with `pan:mediaPath`, `pan:mediaType`, `pan:sourceFile`
  (cardinality 1 each), `git-lex:createdDate`, and the curation fields.
- `pan:Instance` with `pan:instanceMode` ("managed" or "referenced"),
  `pan:fsRoot`, `pan:sourceFormat`.
- The layout: `img/original/`, `img/source/`, `img/jpg/`, `img/upscale/`
  and `data/…` under the media root.

### C.1 Location: what `pan:mediaPath` and `pan:mediaRoot` mean in place

In the managed store the media root is Pan's folder and every file under
it is Pan's. In place, the photos are not Pan's and are not under Pan's
folder.

#### Option L1: the store's `pan:mediaRoot` is the photo root; Pan's own files live in a second root

`pan:mediaPath` stays relative to `pan:mediaRoot`, unchanged. The store
gains one more root for what Pan makes (derived sizes, data files):

```turtle
pan:derivedRoot a owl:DatatypeProperty ;
    rdfs:label "derived root" ;
    rdfs:comment "Absolute directory every pan:path and derived-size path in a referenced store is relative to. Absent in a managed store, where pan:mediaRoot holds everything." ;
    rdfs:domain pan:Store ; rdfs:range xsd:string .

pan:Store rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:derivedRoot ; owl:maxCardinality 1 ] .
```

One rule for readers: media paths join `mediaRoot`, every other path joins
`derivedRoot` when present, else `mediaRoot`. `pan:Instance.fsRoot`
already says "the derived root when referenced", so this is the same fact
at store level, where a daemon serving many stores needs it.

Checker: 0 errors.

#### Option L2: `pan:mediaPath` becomes absolute in a referenced store

No new property. `pan:mediaPath` holds `/Volumes/Photos/2019/…/IMG_0042.CR2`
and `pan:mediaRoot` is Pan's own folder. Breaks the one rule the ontology
has kept since 0.3.0 (every path relative to the root) and breaks on a
re-mount at a different path.

#### Option L3: a second location property, `pan:sourceUri`

The scope doc's shape: `pan:sourceUri "file:///Volumes/Photos/…"` beside
`pan:mediaPath`. Two properties for one fact, one of them absolute. Same
re-mount problem as L2.

### C.2 The volume

A re-mount at a different path must still resolve. macOS gives every
volume a UUID (`diskutil info -plist <mount>`, key `VolumeUUID`).

#### Option V1: `pan:volumeId` on the Store

```turtle
pan:volumeId a owl:DatatypeProperty ;
    rdfs:label "volume id" ;
    rdfs:comment "UUID of the volume pan:mediaRoot sits on, as the operating system reports it. Lets a store find its photos after a re-mount at a new path. Never a mount path." ;
    rdfs:domain pan:Store ; rdfs:range xsd:string .

pan:Store rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:volumeId ; owl:maxCardinality 1 ] .
```

One fact per store. pand resolves `mediaRoot` at open: if the recorded
path is not mounted, look the UUID up and rewrite the root.

Checker: 0 errors.

#### Option V2: the volume on every image

Redundant a million times over; nothing per image differs.

#### Option V3: no volume fact; the path is the path

Works until the drive mounts as `/Volumes/Photos 1`.

### C.3 `pan:sourceFile` when nothing was copied

`pan:sourceFile` is cardinality 1 on Media and means "the file this
source was made from; itself when it arrived as PNG."

#### Option S1: itself, the same rule as a PNG arrival

`pan:sourceFile` equals `pan:mediaPath`. The rule already reads "its own
path when nothing was made from anything"; an indexed file is that case.
No ontology change; one sentence added to the comment.

#### Option S2: absent in a referenced store

Cardinality 1 becomes `maxCardinality 1`. Every reader gains an "is it
there" branch.

#### Option S3: the extracted preview is the source and `sourceFile` names the RAW

For RAW, the stages read a JPEG Pan extracted (section D), so "the file
Pan works from" is the preview and "the file it was made from" is the
RAW. This reads `sourceFile` exactly as the managed store does (original
→ source), with the preview in the source's place. For a JPEG or PNG in
place there is no extraction, and S1 applies.

### C.4 Which file the stages read, in place

In the managed store every stage reads `img/source/…png`. In place there
is no source PNG.

#### Option R1: the stages read the media file itself when it is PNG/JPEG/WebP, and the extracted preview when it is RAW/DNG

No new ontology; the preview's path is declared through section D.

#### Option R2: Pan makes a source PNG for every indexed file under `derivedRoot`

The managed rule holds everywhere (source is always PNG) at the cost of a
PNG per indexed file, roughly 3 to 5 times the JPEG's size. At 1.2M files
that is the archive again.

### C.5 The folder

The archive is organised by shoot folder and pan-ui will browse by it.

#### Option F1: `pan:folderPath` on Media

```turtle
pan:folderPath a owl:DatatypeProperty ;
    rdfs:label "folder path" ;
    rdfs:comment "The folder the media file sits in, relative to pan:mediaRoot, as it is on disk. Written by pand at index; the browse key for a shoot. Absent in a managed store." ;
    rdfs:domain pan:Media ; rdfs:range xsd:string .

pan:Media rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:folderPath ; owl:maxCardinality 1 ] .
```

Derivable from `pan:mediaPath` and stored anyway, because a graph pattern
on it (`?img pan:folderPath "2019/2019_06_14_Studio_Dance"`) is an index
lookup and a string operation on a million paths is not.

Checker: 0 errors.

#### Option F2: derive it from `pan:mediaPath` at query time

Nothing declared. Every browse is `STRBEFORE(?path, …)` over the whole
store.

#### Option F3: a folder is a set

Each folder becomes a `subtexture:Set` node (a `pan:Folder` under
`subtexture:Set`, beside `pan:Photoset`), and the image carries
`pan:relatedToId <pan/Folder/…>` the way it carries its Photoset. Browsing
folders and browsing sets are then the same query. The cost: a folder node
per folder to keep in step with the disk when files move, and a
`relatedToId` value the image cannot carry in its own XMP when the file is
read-only RAW (it goes in the sidecar).

```turtle
pan:Folder a owl:Class ;
    rdfs:subClassOf subtexture:Set , pan:Node ;
    rdfs:label "Folder" ;
    rdfs:comment "One folder of an indexed archive as a set of its media. Made by pand from the disk at index; never curated by hand." .
```

Checker: 0 errors.

### C.6 Facts about the file itself

The walk needs size and modification time to know a file changed. Those
belong to the tracker (SQLite) by the ruling of 2026-09-16. Whether the
graph also carries them is a separate question: the graph needs them only
if browsing without the drive needs them.

#### Option T1: none in the graph

The tracker holds size and mtime; the graph holds what the graph is for.

#### Option T2: `pan:fileSize` and `pan:modifiedDate` on Media

```turtle
pan:fileSize a owl:DatatypeProperty ;
    rdfs:label "file size" ;
    rdfs:comment "Size of the media file in bytes as last indexed. A check for change, never an identity." ;
    rdfs:domain pan:Media ; rdfs:range xsd:integer .

pan:modifiedDate a owl:DatatypeProperty ;
    rdfs:label "modified date" ;
    rdfs:comment "The file's modification time as last indexed, RFC3339 local time. Not when the picture was taken; that is EXIF." ;
    rdfs:domain pan:Media ; rdfs:range xsd:dateTime .
```

Checker: 0 errors.

### C.7 The sidecar

For a RAW file Pan's XMP goes in `IMG_0042.xmp` beside it. The rule
"nothing is found by filesystem convention" says the graph should name
that file.

#### Option X1: `pan:sidecarPath` on Media

```turtle
pan:sidecarPath a owl:DatatypeProperty ;
    rdfs:label "sidecar path" ;
    rdfs:comment "Path of the .xmp sidecar that carries this media's XMP, relative to pan:mediaRoot, when the XMP is not inside the file. Absent when it is." ;
    rdfs:domain pan:Media ; rdfs:range xsd:string .

pan:Media rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:sidecarPath ; owl:maxCardinality 1 ] .
```

Checker: 0 errors.

#### Option X2: the convention, same stem plus `.xmp`

It is the Adobe convention every other tool follows, so a reader that
knows it needs no fact. It is still a convention.

### C.8 Where the mode lives

`pan:instanceMode` is on the Instance (0.4.1, named as the scope doc names
it). A daemon serves several stores, and the config already lists stores
one by one; a Mac could serve the managed soul stores and one referenced
archive at once.

#### Option M1: leave it on the Instance

As declared. One daemon, one mode; a referenced archive needs its own
daemon or its own machine.

#### Option M2: the mode on the Store as well

```turtle
pan:storeMode a owl:DatatypeProperty ;
    rdfs:label "store mode" ;
    rdfs:comment "managed (media copied in, PNG only) or referenced (media indexed where it lives). One of the two words. Set in the store's pan.yml; read by pand at open." ;
    rdfs:domain pan:Store ; rdfs:range xsd:string .

pan:Store rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:storeMode ; owl:cardinality 1 ] .
```

`pan:instanceMode` stays and means "the mode this daemon defaults to";
the store's own value decides.

Checker: 0 errors.

#### Option M3: move the mode to the Store, delete it from the Instance

One place. Reopens a declaration ruled seven days ago; recorded as an
option because index-in-place is the first thing that reads it.

### Sample XMP, options L1 + V1 + S1 + F1 + X1 (the sidecar for a RAW)

`IMG_0042.xmp` beside `IMG_0042.CR2`:

```xml
<rdf:Description rdf:about="" xmlns:pan="https://repolex.ai/ontology/pan/">
  <pan:id>&lt;pan/Image/k7m2p9x4&gt;</pan:id>
  <pan:createdDate>2026-10-02T09:15:00-07:00</pan:createdDate>
  <pan:mediaPath>2019/2019_06_14_Studio_Dance/IMG_0042.CR2</pan:mediaPath>
  <pan:mediaType>image/x-canon-cr2</pan:mediaType>
  <pan:sourceFile>2019/2019_06_14_Studio_Dance/IMG_0042.CR2</pan:sourceFile>
  <pan:folderPath>2019/2019_06_14_Studio_Dance</pan:folderPath>
  <pan:sidecarPath>2019/2019_06_14_Studio_Dance/IMG_0042.xmp</pan:sidecarPath>
  <pan:rating>4</pan:rating>
</rdf:Description>
```

And the store node in the graph:

```turtle
<https://repolex.ai/pan/Store/archive-2019> a pan:Store ;
    git-lex:id <https://repolex.ai/pan/Store/archive-2019> ;
    pan:mediaRoot "/Volumes/Photos" ;
    pan:derivedRoot "/Volumes/f00/_pan/archive-2019/pan" ;
    pan:volumeId "8F3A2C1E-5D4B-4E6F-9A7B-1C2D3E4F5A6B" .
```

### Options and my answer

C.1 location: L1 media root is the photo root plus a derived root; L2
absolute media paths; L3 a second `sourceUri`.
C.2 volume: V1 `volumeId` on the Store; V2 on every image; V3 none.
C.3 sourceFile: S1 itself; S2 absent; S3 preview is the source, RAW is the
sourceFile.
C.4 what stages read: R1 the file or its extracted preview; R2 a source
PNG per indexed file.
C.5 folder: F1 `folderPath` on Media; F2 derive at query time; F3 a folder
is a set.
C.6 file facts: T1 tracker only; T2 `fileSize` and `modifiedDate` in the
graph too.
C.7 sidecar: X1 `sidecarPath` declared; X2 the Adobe convention.
C.8 mode: M1 Instance only; M2 Store as well; M3 move to Store.

My answer is L1, V1, S1, R1, F1, T1, X1, M2. L1 keeps the one path rule
and adds one root. V1 is one fact where it belongs. S1 needs no change and
holds the rule "made from itself when nothing was made"; S3 is the better
reading only if the extracted preview is treated as the source, and
section D's answer does not treat it as one. R1 because R2 is the archive
twice. F1 because the folder is the browse key and a million-row string
operation is not a browse; F3 is elegant and I would take it over F1 if
folders will be curated like sets, which the issue does not say. T1 by
the tracker ruling. X1 by the no-convention rule. M2 because the config
already has per-store entries and one Mac will serve both kinds.

---

## D. PreviewImage (issue #1)

### What the issue asks for

For camera RAW and DNG files, take the JPEG the camera embedded inside
the RAW instead of decoding the sensor data (which takes seconds per
frame), clamp it to a 3840 px long edge, fix its orientation flag, and
keep it in Pan's own folder as the picture pan-ui shows full screen. The
issue also asks for a 512 px square-padded thumbnail. The scope doc
declares a `pan:PreviewImage` class with `previewWidth`, `previewHeight`,
`targetMaxEdge` and `isDownsampled`.

### What changed since the issue was written

The layout ruling of 2026-09-16: derived sizes are files in `img/jpg/`
named by their long edge (`<stem>_512.jpg`, `<stem>_3840.jpg`), sizes are
suffixes and never folders, and there are no role names ("large",
"preview"). A square crop is `_512_sq`. A 3840 px JPEG is one more
derived size. The `pan:Thumbnail` class exists and reads "a reduced-size
rendition Pan generated from the media", with `pan:path`, `pan:width`,
`pan:height` and its own `pan:id`, linked from the image by
`pan:thumbnail` (at most one).

Two things remain true from the issue regardless of what is declared: the
extraction code (slice the embedded JPEG, clamp, normalise orientation)
is needed for RAW in the referenced mode, and it is code, not vocabulary.

### Option D1: `pan:PreviewImage` as the scope doc wrote it

```turtle
pan:PreviewImage a owl:Class ;
    rdfs:subClassOf pan:Node ;
    rdfs:label "Preview image" ;
    rdfs:comment "A display-sized JPEG Pan extracted or made from the media, for full-screen viewing. One per media." .

pan:previewImage a owl:ObjectProperty ;
    rdfs:label "preview image" ;
    rdfs:comment "The PreviewImage Pan made of this media." ;
    rdfs:domain pan:Media ; rdfs:range pan:PreviewImage .

pan:targetMaxEdge a owl:DatatypeProperty ;
    rdfs:label "target max edge" ;
    rdfs:comment "The long edge the preview was clamped to, in pixels. 3840 today." ;
    rdfs:domain pan:PreviewImage ; rdfs:range xsd:integer .

pan:isDownsampled a owl:DatatypeProperty ;
    rdfs:label "is downsampled" ;
    rdfs:comment "true when the embedded preview was larger than the target edge and was reduced. Omit when it was not." ;
    rdfs:domain pan:PreviewImage ; rdfs:range xsd:boolean .

pan:PreviewImage rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty git-lex:id ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:path ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:width ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:height ; owl:cardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:targetMaxEdge ; owl:maxCardinality 1 ] ,
    [ a owl:Restriction ; owl:onProperty pan:isDownsampled ; owl:maxCardinality 1 ] .

pan:Media rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:previewImage ; owl:maxCardinality 1 ] .
```

`previewWidth` and `previewHeight` are dropped in favour of the existing
`pan:width` and `pan:height` (domain `pan:Node`). This is a second class
for a second size, and a third size would want a third class. It names a
role ("preview"), which the layout ruling refused for files.

Checker: 0 errors.

### Option D2: one class for every rendition, one bag on the image

`pan:Thumbnail` is generalised to every derived size, and the image
carries a bag of them instead of one struct. The class keeps its name
here only so the option is readable; the name is a ruling (the comment
already says "rendition"). Either the class is renamed, or `Thumbnail` is
kept as the name for any reduced-size rendition.

```turtle
# pan:Thumbnail: rdfs:comment "A reduced-size rendition Pan generated from
#   the media, of any size; its long edge is in its file name."   (edit)

pan:rendition a owl:ObjectProperty ;
    rdfs:label "rendition" ;
    rdfs:comment "One derived size Pan made of this media, one value per size. Replaces pan:thumbnail; the 512 px one is just the smallest." ;
    rdfs:domain pan:Media ; rdfs:range pan:Thumbnail .

# pan:thumbnail DELETED; the pan:Media restriction on it removed.
```

The image's XMP gains a `pan:rendition` bag with one struct per size,
each with `pan:id`, `pan:path`, `pan:width`, `pan:height`. A reader that
wants the full-screen picture takes the largest; the grid takes the
smallest. `targetMaxEdge` is not needed: the long edge is
`max(width, height)`. `isDownsampled` is not needed: the source's
`pan:width`/`pan:height` against the rendition's says so. The orientation
fix and the RAW extraction are code.

Checker: 0 errors.

### Option D3: keep `pan:thumbnail` for the 512, add one more struct for the 3840

```turtle
pan:preview a owl:ObjectProperty ;
    rdfs:label "preview" ;
    rdfs:comment "The display-size Thumbnail Pan made of this media." ;
    rdfs:domain pan:Media ; rdfs:range pan:Thumbnail .

pan:Media rdfs:subClassOf
    [ a owl:Restriction ; owl:onProperty pan:preview ; owl:maxCardinality 1 ] .
```

Smallest change, and a role name on a property, which is the thing the
layout ruling refused for files ("large is a bad move").

Checker: 0 errors.

### Option D4: drop the issue as ontology; no graph fact for sizes beyond the thumbnail

The 3840 file exists on disk at `<stem>_3840.jpg` and readers find it by
the suffix rule. Nothing declared. Breaks "nothing is found by filesystem
convention".

### Sample XMP, option D2

```xml
<pan:rendition>
 <rdf:Bag>
  <rdf:li rdf:parseType="Resource">
   <pan:id>&lt;pan/Thumbnail/t5r2wq8n&gt;</pan:id>
   <pan:path>image/img/jpg/2026/09/16/20260916-101500-abcd1234_512.jpg</pan:path>
   <pan:width>512</pan:width>
   <pan:height>341</pan:height>
  </rdf:li>
  <rdf:li rdf:parseType="Resource">
   <pan:id>&lt;pan/Thumbnail/p9c4xk1m&gt;</pan:id>
   <pan:path>image/img/jpg/2026/09/16/20260916-101500-abcd1234_3840.jpg</pan:path>
   <pan:width>3840</pan:width>
   <pan:height>2560</pan:height>
  </rdf:li>
 </rdf:Bag>
</pan:rendition>
```

### Options and my answer

Options: D1 a `pan:PreviewImage` class as the scope doc wrote it; D2 one
rendition class, a bag of sizes on the image, `pan:thumbnail` replaced;
D3 keep `pan:thumbnail`, add `pan:preview`; D4 no graph fact, the suffix
rule.

My answer is D2. It is the layout ruling carried into the graph: a size
is a size, a role is not a name. One class, one bag, and a fourth size
someday is one more struct. The code in issue #1 (extract the embedded
JPEG, clamp, normalise orientation) stays needed for the referenced mode
and is unaffected by which option is chosen. The class name in D2 is not
mine to pick.

---

## Checker runs

Nineteen scratch copies of `pan.ttl` 0.4.4 were made, one per option
that adds or edits a statement (A1, A2, A3, B1, B2, B3, I1, I2, H1, L1,
V1, F1, F3, T2, X1, M2, D1, D2, D3), each with that option's Turtle
appended and, where the option says so, the existing domain or property
lines edited in the copy. The kit checker (`check-kit-ontology.py`, base
kit reference) ran on every copy and on the unmodified 0.4.4. All twenty
runs: parses OK, 0 errors, 0 advisories. The scratch copies were deleted.

Out of scope, seen while reading: `pan.ttl` 0.4.4 landed today with a
`pan:Node` root and domain moves; its changelog names a person by first
name, which the code-repo attribution rule does not allow. Not touched
here.
