# What Selkie's Pool Store Actually Contains

**Date:** 2026-08-26
**Author:** w4r3z
**Status:** FINDINGS — measured, not recalled. Keep this for the real
migration; it is the list of what will not come across cleanly and why.

Rob's framing when we stopped: *"We'll wait until Pan is really 100% ready to
do the switchover, and get the data really clean-as-possible for going forward.
I think we can learn a lot even from the bad data, about what we really need
going forward."* This document is that learning, written down while it is
fresh.

Two runs produced everything below:
- a working migration of 100 images (25 from each month) into a real Pan store
  at `/Volumes/p02/pan/`, and
- a read-only survey of **10,090 images** (a 1-in-8 sample of the whole
  corpus), `scratchpad/corpus_scan.py`, output in `corpus_scan.json`.

The source is `/Volumes/p02/_copia/pool`: **80,257 images / 136 GB**, 80,243
vector files, 10,492 pose files, spanning 2026-05-24 → 2026-08-26.

---

## 1. The finding that matters most: half the corpus is malformed XML

**Every image that carries regions or poses has invalid XMP.** Not "unusual" —
invalid.

Pool declares the `copia:` namespace prefix on the root `<rdf:Description>`
element, and then uses that prefix inside SIBLING `<rdf:Description>` elements
— the ones holding `Sam3Region:…` and `PoseDetection:…`. XML scopes a namespace
declaration to the element it appears on and that element's descendants.
Siblings are not descendants. So the prefix is undeclared where it is used.

```xml
<rdf:Description rdf:about="" xmlns:copia="https://repolex.ai/ontology/copia/">
  <copia:caption>…</copia:caption>          <!-- fine: inside the declaration -->
</rdf:Description>
<rdf:Description rdf:about="Sam3Region:woman/01">   <!-- SIBLING, no declaration -->
  <copia:regionDescriptor>woman</copia:regionDescriptor>   <!-- undeclared prefix -->
</rdf:Description>
```

Measured incidence, 1-in-8 sample:

| | count | share of sample |
|---|---|---|
| images sampled | 10,090 | |
| have sibling Descriptions (regions/poses) | 4,898 | 48.5% |
| **of those, malformed** | **4,898** | **100%** |
| no XMP packet at all | 61 | 0.6% |

Extrapolated to the full corpus: **roughly 39,000 images** carry XMP that a
strict parser refuses outright.

**Why nobody noticed for months:** exiftool is lenient and repairs this
silently, and Pool read its own XMP with regular expressions, which never cared
about namespace scope. The defect only becomes visible the moment a real RDF
parser is pointed at the data — which is exactly what Pan does. This is the
technical root of the SAM3 structural mess that never came out clean.

**What it would have cost:** in the first migration run, 52 of 100 images
imported with *no metadata whatsoever* — bytes landed, everything else silently
gone, one warning line each. At full scale that is ~39,000 images arriving
empty.

**The repair now in Pan** (`xmp::hoist_namespaces`): collect every namespace
declaration the document makes anywhere, and re-declare them all on the root
`<rdf:RDF>` element before parsing. It invents nothing — it only widens the
scope of the document's own declarations. A prefix bound to two different
namespaces in one packet is genuinely ambiguous, so it is left untouched and
the parser's error stands. Two regression tests pin both halves.

**For the real migration:** this is fixed on the read side, so no source
repair is needed. But if anything else ever ingests this corpus, it will hit
the same wall, and should borrow the same repair.

---

## 2. Seven caption fields where three were expected

The corpus contains these per-model caption predicates:

| field | occurrences in sample |
|---|---|
| `copia:caption` (current best, not a model record) | 9,450 |
| `copia:qwenvl8bCaption` | 4,558 |
| `copia:qwen35vl9bCaption` | 528 |
| `copia:qwen354bmlx8bitCaption` | 501 |
| `copia:qwen359bmlx8bitCaption` | 313 |
| `copia:qwen3vl4binstruct8bitCaption` | 2 |
| `copia:qwen3vl8binstruct8bitCaption` | 1 |

This is the disease Pan's design exists to cure, quantified: **every time the
captioning model changed, the field name changed with it.** Seven names for one
concept, so any query for "the captions" had to know the entire model roster,
and the roster was never written down anywhere.

I originally coded a fixed list of three. That would have silently dropped four
models' work — including the two fields with a single occurrence each, which
are precisely the ones nobody would ever notice missing.

**Fixed:** caption discovery is now DERIVED, not rostered. Any `copia:` field
whose name ends in `Caption` is one model's caption; known names get a tidy
model label, unknown ones keep the source's own token. Nothing is dropped for
being unrecognised. Test: `an_unknown_captioner_is_kept_not_dropped`.

**Lesson for the ontology, generally:** a fixed list of accepted names is a
silent-drop machine whenever the source's vocabulary is the thing that drifts.
Match the PATTERN, keep the unknown, report it.

---

## 3. Scale of the region data

| | sample (1-in-8) | extrapolated corpus |
|---|---|---|
| images with regions | 4,781 | ~38,000 |
| total regions | 270,878 | **~2.17 million** |
| most regions in ONE image | 480 | |

Two consequences:

**480 regions in a single image** is roughly 100KB of polygon text. Inline in
the packet, that alone would exceed JPEG's 64KB XMP segment limit outright, and
it is the strongest evidence for the data-file design: the migrated packet for
a 67-region image is 10KB where the source's was 48KB.

**~2.17 million region records** is the real load for the full migration. The
graph will hold on the order of 15–20 million triples. Worth a timing test
before committing to a single unbroken run.

---

## 4. The four eras, precisely

| era | images (sample) | shape |
|---|---|---|
| **2026/05** | 241 | mflux era. Carries `mflux:`, `dc:`, `photoshop:`, `xmp:` blocks. Inconsistent capitalisation: `copia:GenEngine`, `copia:GenGuidance`, `copia:ElapsedS` alongside `copia:genModel`. No regions, no poses. |
| **2026/06** | 5,326 | Minimal. Identity, caption, aesthetic scores. Mostly no scene fields; only 378 of 5,326 carry regions. |
| **2026/07** | 1,358 | Full modern shape appears: regions, poses, chevrons, `depictsId`, `sceneNarrative`. Nearly all malformed (1,356 / 1,358). |
| **2026/08** | 3,165 | Modern minus chevrons. Effectively all malformed (3,164 / 3,165). |

Other per-era variations found the hard way:

- **Pose overlay paths** are recorded on the POSE record (not the root), and
  are written as an **absolute path in some eras and a relative one in others**.
  Pan's importer now resolves absolute, root-relative, and parent-relative
  forms, and warns when a named file genuinely is not there.
- **Vector files** live under two layouts: dated shards
  (`vectors/<index>/YYYY/MM/DD/<stem>.npy`) and an older flat directory
  (`vectors/<index>/<stem>.npy`). Both are handled.
- **`blob/image/observer/`** holds 17,760 `.summary.md` conversation summaries,
  not media. Out of scope for an image migration; they are CoPIA documents and
  need their own decision.

---

## 5. What the migration proved works

On the 100-image sample, spanning all four eras:

- 2,901 regions, 74 poses, 44 captions, 100 vectors indexed, 18 pose overlays.
- **Captions queryable by model in one query**, with no knowledge of field
  names — 35 from `qwen-vl-8b`, 9 from `qwen3.5-vl-9b`. The thing the source
  could not do.
- **Fusion search green on migrated data**: a graph pattern (`images where
  SAM3 found a flower`) combined with vector similarity, in one query. This is
  the whole reason Pan exists and it runs on migrated content.
- **Re-running the import is safe**: second run reported 100 scanned, 0
  imported, 100 already present (`pan:importedFrom` guard). An interrupted
  migration resumes rather than duplicating.
- Packet size 48KB → 10KB with nothing lost; the image still names every data
  file that belongs to it.

---

## 6. The plan Rob set for the real migration

Recorded so the next session inherits it (Rob, 2026-08-26):

> "When we get to actual migration, we'll strip out the old data, and replace
> it with new data. We'll store the old data in a file … the most important
> thing is to update identifiers before starting, so we can match back. So
> don't worry too much about the old copia fields — they won't live in there
> after the change (just `copia:momentId`)."

So the target end state is **not** what this trial run produced:

- migrated images carry pan vocabulary plus **`copia:momentId` only** — not
  the whole copia block that the trial passed through;
- the old metadata is preserved **in a file**, not in the image;
- **identifiers get updated BEFORE the migration starts**, so old and new can
  be matched back to each other afterwards. This is the prerequisite, and it
  belongs to the CoPIA side, which still has work to do.

The trial's passthrough behaviour is therefore temporary, and deliberately so:
it kept every field visible while we learned what the corpus contains. The
`passthrough_fields` report in `pan import` is the inventory of what is
currently riding along and will need re-homing or archiving.

**Status of the switchover: not scheduled.** Pool has workarounds in place, so
Pan is no longer blocking anything. The switch happens when Pan is fully ready
and the data is as clean as it can be made.

---

## 7. Open items this trial surfaced

1. **`pan:captionItem`** is a placeholder name — `pan:caption` holds the
   current caption text on the image, so the link to per-model records needed a
   different word. One-line change.
2. **`copia:hasRegionId` is dropped** by the trial importer, because its
   referents (the source's own region descriptions) become pan Regions. Under
   the new plan the whole copia block goes anyway, so this resolves itself.
3. **61 images have no XMP at all** (0.6% of sample, ~490 corpus-wide). They
   import as bytes with only derived identity and timing. Worth deciding
   whether that is acceptable or whether they need investigating.
4. **Timing at full scale is unmeasured.** 100 images took 8 seconds, but that
   is 197 MB; the full corpus is 136 GB with ~2.17M region records. Measure
   before committing to an unbroken run.
5. **The observer summaries** (17,760 markdown files) have no home in this
   migration and need their own call.
