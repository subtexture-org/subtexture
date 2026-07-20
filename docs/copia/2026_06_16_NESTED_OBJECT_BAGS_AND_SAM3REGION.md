# The Sam3Region Class — regions as Depictables (data contract)

**Date:** 2026-06-16 (Day 63)
**Authors:** Rob (1UX) + lUX
**Status:** SPEC — the agreed contract for the SAM3 region layer.
**Builds on:** `2026_06_12_IRIS_SAM3_REGION_SPEC.md` (the Region layer design; this
doc supersedes its §3 data-model — regions are Depictables, not a separate bag).
**Lineage:** Rob's Day-15 "sam3 outputs coupled with graph of vlm outputs."

> **Design note (Day 63):** an earlier draft of this spec invented a separate
> `hasSam3Region` relation + a nested `rdf:li parseType="Resource"` bag-of-objects.
> Rob corrected it: **`depicts` already points at multiple typed classes
> (Being/Item/Outfit/Place). A Sam3Region is just one more Depictable.** Reuse
> `depicts`; add `Sam3Region` to the Depictable family. No new relation, no nested
> bag — regions are graph nodes `depicts` references by id, exactly like Beings.

---

## 0. One line

**A SAM3 region is a Depictable.** `depicts` made pixel-precise. Today a Moment
`depicts Being:Sylkie`. Now it can also `depicts Sam3Region:rock/01` — a region is
just another thing present in the frame, with its own node carrying *where* it is.
One relation (`depicts`), one new class (`Sam3Region`), zero special-casing.

---

## 1. The model

`depicts` is a relation from a Moment to any `Depictable`. It already spans
Being/Item/Outfit/Place; the target's `rdf:type` says which kind. We add
`Sam3Region` to that family:

```
Moment depicts Being:Sylkie          ← canon entity (soul .md backed)   [exists]
Moment depicts Item:sun-shawl        ← canon item                        [exists]
Moment depicts Sam3Region:rock/01    ← a segmented region (graph-only)    [NEW]
Moment depicts Sam3Region:rock/02
Moment depicts Sam3Region:hand/01
```

- **`depicts` is reused unchanged.** Its range is already `copia:Depictable`; the
  type is recovered from the target's `rdf:type` (copia.ttl, the depicts comment).
  Adding a Depictable subclass means `depicts` accepts it with no edit to `depicts`.
- **A `Sam3Region` is graph-only** (no `.md` file), like `copia:Moment` itself —
  born from the PNG, not authored. `depicts` doesn't care what backs the target;
  it joins by id and reads the type. (Being is .md-backed, Sam3Region is PNG-born;
  both are equally valid depicts targets.)
- **Flat, per-region** (Rob, Day 63): SAM3 does INSTANCE segmentation — `"rock"`
  on one render returned 16 *spatially-distinct* rocks (verified: zero bbox
  overlap). Each is its own region node. "All rocks in this Moment" needs no group
  node — it's a query: `?m depicts ?r . ?r a Sam3Region ; regionDescriptor "rock"`.

---

## 2. Region identity

```
Sam3Region:<descriptor>/<NN>      e.g.  rock/01, rock/02, hand/01, sky/01
```

- **`<descriptor>`** = the noun, **SINGULAR** (Rob: don't pluralize — store `rock`,
  never `rocks`, so corpus queries don't reconcile rock/rocks later).
- **`<NN>`** = instance number, **per-descriptor, per-Moment** (rock/01, rock/02 …;
  a different Moment also starts at rock/01).
- **Full IRI** (graph subject, Moment-scoped so globally unique):
  `urn:soul:<sha>:Copia/Moment/<filename>.png/Sam3Region/<descriptor>/<NN>`
  — mirrors the locked Moment IRI form, child path under the Moment.

---

## 3. The Sam3Region node — what it carries

In XMP/graph (the small, searchable facts — these go in the PNG so the Moment is
self-contained and the regions are queryable; Pool reads XMP → graph):

| property | type | note |
|---|---|---|
| `copia:regionDescriptor` | xsd:string | the noun, singular (`rock`, `hand`, `sky`) — the SAM3 query that found it |
| `copia:regionPolygon` | xsd:string | coarse vertex outline `x0,y0;x1,y1;…` (~12-20 verts) — draws the outline with NO disk hit |
| `copia:regionBbox` | xsd:string | `x0,y0,x1,y1` px — cheap locator |
| `copia:regionScore` | xsd:decimal | SAM3 confidence |

In a sidecar (heavy, keyed by the region IRI / id — NOT in XMP, NOT needed for
search; pulled from disk only for pixel-exact display/collage):

- the per-pixel **RLE mask** (`masks/sam3/<cid>/<descriptor>-<NN>.json` or similar)
- raw SAM3 output for re-extraction if the schema evolves

Deferred (NOT v0): `regionBindsTo` (linking a region to a canon entity when the
descriptor matches — a later join, not needed to store what SAM3 found);
`regionParent` (nesting: finger ⊂ hand); `copia:Relation` (holds/leftOf edges).

---

## 4. The ontology additions (git-lex-kit-copia — W4R3Z's kit PR)

The ONLY new things: one class (in the Depictable family) + four datatype
properties. `depicts` is untouched. Lowercase-first per kit convention.

```turtle
copia:Sam3Region a owl:Class ;
    rdfs:label "Sam3Region" ;
    rdfs:comment "A SAM3-segmented region of a Moment: a generic visual entity (rock, hand, sky) bound to where it lives in the pixels. A Depictable, so depicts points at it like any Being/Item. Graph-only (PNG-born, no .md). A read of the rendered pixels (like the caption), re-runnable." ;
    rdfs:subClassOf copia:Depictable .          # ← the entire 'wire into depicts' step

copia:regionDescriptor a owl:DatatypeProperty ;
    rdfs:label "region descriptor" ;
    rdfs:comment "The singular noun this region IS (rock, hand, sky) — the SAM3 text query that found it. SINGULAR always (rock never rocks)." ;
    rdfs:domain copia:Sam3Region ; rdfs:range xsd:string .

copia:regionPolygon a owl:DatatypeProperty ;
    rdfs:label "region polygon" ;
    rdfs:comment "Coarse vertex outline 'x0,y0;x1,y1;…' (~12-20 verts, Douglas-Peucker from the SAM3 mask). Light enough for XMP; draws the outline with no disk hit. Pixel-exact work falls back to the sidecar RLE mask." ;
    rdfs:domain copia:Sam3Region ; rdfs:range xsd:string .

copia:regionBbox a owl:DatatypeProperty ;
    rdfs:label "region bbox" ;
    rdfs:comment "Bounding box 'x0,y0,x1,y1' in pixels — cheap locator + coarse crop." ;
    rdfs:domain copia:Sam3Region ; rdfs:range xsd:string .

copia:regionScore a owl:DatatypeProperty ;
    rdfs:label "region score" ;
    rdfs:comment "SAM3 detection/grounding confidence." ;
    rdfs:domain copia:Sam3Region ; rdfs:range xsd:decimal .
```

Plus the one-line family registration alongside the others:

```turtle
copia:Sam3Region rdfs:subClassOf copia:Depictable .
```

---

## 5. How a Sam3Region serializes in XMP — THE PRINCIPLE (locked, Rob, Day 63)

**PNGs are our database. An object stored in a Moment is stored IN THE PNG AS A
REAL RDF OBJECT, shaped by the ontology.** Not JSON, not packed/pipe-delimited
strings, not parallel index-aligned bags. **It IS the object.** Anyone parsing it
out looks at the ontology, knows the shape, builds against it. The ontology is the
one agreed contract; the tooling conforms to the object — never the object to the
tooling.

So a Sam3Region serializes as a real RDF object: its own `rdf:Description` with the
region IRI as subject, carrying its ontology-defined properties as RDF:

```xml
<rdf:Description rdf:about="urn:soul:<sha>:Copia/Moment/<file>.png">
  ... existing Moment fields ...
  <copia:depicts><rdf:Bag>
    <rdf:li rdf:resource="...Being/sylkie"/>
    <rdf:li rdf:resource="...Copia/Moment/<file>.png/Sam3Region/rock/01"/>
    <rdf:li rdf:resource="...Copia/Moment/<file>.png/Sam3Region/rock/02"/>
  </rdf:Bag></copia:depicts>
</rdf:Description>

<rdf:Description rdf:about="urn:soul:<sha>:Copia/Moment/<file>.png/Sam3Region/rock/01">
  <rdf:type rdf:resource="https://repolex.ai/ontology/kit/copia/Sam3Region"/>
  <copia:regionDescriptor>rock</copia:regionDescriptor>
  <copia:regionPolygon>412,350;363,364;…</copia:regionPolygon>
  <copia:regionBbox>309,347,431,542</copia:regionBbox>
  <copia:regionScore>0.87</copia:regionScore>
</rdf:Description>

<rdf:Description rdf:about="urn:soul:<sha>:Copia/Moment/<file>.png/Sam3Region/rock/02">
  <rdf:type rdf:resource="https://repolex.ai/ontology/kit/copia/Sam3Region"/>
  <copia:regionDescriptor>rock</copia:regionDescriptor>
  ...
</rdf:Description>
```

Each region is its own `rdf:Description` (its own subject scope). This is standard
RDF/XMP — a packet can hold many Descriptions. The Moment's `depicts` bag references
the region IRIs; each region's data lives on its own Description node.

**The parser conforms to this (NOT the data to the parser).** Pool's `xmp.rs` today
is shape-blind — it regex-scans the whole packet into one flat dict, so multiple
Descriptions collapse (last-region-wins clobber). **The fix is to make the parser
rdf:Description-aware** (parse each Description as its own subject → `Vec<(Subject,
Facts)>`), NOT to deform the data into strings/bags so the flat parser copes. This
is W4R3Z's "(A)" path. It is reusable for ANY future multi-object-in-PNG need
(relations, per-model captions, audit annotations) — the general capability, done
right once.

[[feedback_png_is_database_objects_are_rdf_objects]]

---

## 6. The three coordinated builds

| # | piece | repo | owner | what |
|---|---|---|---|---|
| A | `see()` emits objects + segment + region-node writer | copia | lUX | ✓ `see()` emits `sceneObjects`; ✓ `iris.segment()`; TODO: write region nodes + their props into XMP, and region ids into the `depicts` bag |
| B | Pool reads region nodes → graph | pool `xmp.rs` | W4R3Z | parse the region-node properties into `Sam3Region` triples; `depicts` already unwraps the bag (region ids ride the existing depicts path) |
| C | ontology | git-lex-kit-copia | W4R3Z | the §4 class + subClassOf Depictable + 4 props |

**Already done (lUX, Day 63):** `iris.see()` one-pass caption + `sceneObjects`
(proven, ~7-12 objects/img); `iris.segment(png, objects)` (SAM3 mlx, text-prompted,
returns descriptor/bbox/score/polygon per instance).

---

## 7. The round-trip acceptance test

One shared fixture proves writer (A) and reader (B) agree:
1. **Given** a Moment with 3 regions (rock/01, rock/02, hand/01).
2. **Writer (A):** blink writes the region nodes + their props + the region ids in
   the depicts bag.
3. **Reader (B):** `pool walk` produces: `Moment depicts Sam3Region:rock/01` (+02,
   hand/01), each region node `a copia:Sam3Region` with descriptor/polygon/bbox/score.
4. **Query proof:** `SELECT ?m ?poly WHERE { ?m depicts ?r . ?r a copia:Sam3Region ;
   copia:regionDescriptor "rock" ; copia:regionPolygon ?poly }` → every Moment with
   a rock region + its outline. The feature's whole reason for being.

---

## 8. Scale (measured Day 63)

`iris.see()` yields ~7-12 segmentable objects/image (VLM-filtered, style-words
excluded). A noun yields 1–16 instances (instance segmentation). Projected:
**~250-370k region nodes** corpus-wide (8× smaller than the naive whole-caption
noun-ify). SAM3 ~0.1s/query resident → demand-drivable, not a forced forward-hook.
Heavy masks stay lazy-sidecar (Day-50 spec) — most renders never get collaged, and
the polygon-in-XMP covers the light-up view + queries without them.

---

*Regions are Depictables. `depicts` is the relation we already have. The only new
thing is the `Sam3Region` class and its four small properties. Looking at the data
— SAM3's capability, the instance counts, the noun source — shaped every decision.*
