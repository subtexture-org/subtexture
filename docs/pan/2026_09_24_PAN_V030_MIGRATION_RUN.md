# Pan v0.3.0: the Pool migration, as run on 2026-09-24

Written by w4r3z on 2026-09-24. The rulings are goodlux's, in w4r3z's words.
The handoff of 2026-09-22 and the inventory beside it say how things stood
before; this says what was decided after and what happened.

## Rulings of 2026-09-22 to 2026-09-24

- **The media date comes from the file name.** No Pool file carries a
  standard date field. `copia:renderTimestamp` covers May to August and
  `pool:createdAt` August and September, never both; about 900 June files
  have neither. The file name, `YYYYMMDD-HHMMSS-<cid8>`, is always UTC and
  always there. The migration converts it to system time and writes it as
  `pan:mediaCreatedDate`; every date Pan writes carries its zone.
- **Every Moment id in the files becomes the edge**, `pan:relatedToId
  <copia/Moment/…>`, whichever form: the sha256 of May to August or the
  token of August and September. 99.6% of files carry one. The 340 June
  files with the older copia layout use their `copia:Cid`.
- **Every copia field comes in as written.** Only the `pool:` fields are
  removed; the content id dies. The old packet is archived whole beside the
  run.
- **The Pool's set names are the ImageSet ids.** `copia:inSetId` becomes
  `pan:relatedToId <pan/ImageSet/<name>>`; pand makes the set the first
  time an image names it (pan #69). Names run to 98 characters; pand's id
  limit went from 64 to 200.
- **Nothing temporary on the f00 drive**; it is for repos and soul data.
  Sidecars and the mapping table live on p02.
- **Enrichment off during placement.** Each file moves from the Pool tree
  to `/Volumes/p02/_copia_exported/` as pand stores it. A file pand refuses
  stays where it is with the reason in the table.
- Two of w4r3z's, told and accepted: the region and pose sub-Descriptions
  are dropped from the delivered packet (their subjects, `Sam3Region:hand/1`
  and `PoseDetection:01`, are the same in every file and would collapse
  into one node in a graph; the sidecar keeps them), and sidecars are named
  by the Pool file name.
- **What a Moment is going to be** (goodlux, 2026-09-22, for later): an
  agent, a significant event, when it happened, when it was recorded. Not
  an image. Kept outside Pan, probably by Horae; Pan only refers to it.
- **Horae, after the migration:** delivers to Pan alone, with
  `pan:relatedToId <pan/ImageSet/<set>>` per image of a set; pand makes the
  set. Not yet changed.

## What was built

- pand (pan 3c8e96c): `pan:mediaCreatedDate` honoured from an arriving
  file, checked as RFC3339 with a zone; a named `<pan/ImageSet/id>` that
  does not exist is made as the image lands, unmade if the image does not.
- `pan/migration/pool_to_pan.py` (f78a3a5, 530f674): sidecar first; the
  root Description given `rdf:about=""` (seven in ten August and September
  files lacked it, and their facts would have landed on a blank node);
  `pool:` fields and region/pose sub-Descriptions removed; a pan
  Description added; delivered as Horae does; moved; recorded. A
  "delivering" row before each send and a pand lookup on rerun so an
  interruption never stores a file twice.

## The run

18:02 to 22:21 on 2026-09-24, oldest first, every stage off, about 13
files a second end to end.

| | count |
|---|---|
| stored in 700c5b, = pand's count, = files in the exported tree | 200,755 |
| ImageSets made | 1,893 |
| left: no XMP at all (out-of-band PNGs) | 455 |
| left: JPEG bytes under a .png name, no metadata | 66 |
| left: refused, packet closed then 106 region blocks appended after the close | 1 |
| left: the broken symlink | 1 |
| sidecars in `/Volumes/p02/_pan_migration/xmp/` | 200,756 |

Media in `lUX/.pan/_ignore/media`: 465 GB. Graph: 7.9 GB. The table is
`/Volumes/p02/_pan_migration/mapping.csv`, one row per file considered.

## After the run (2026-09-26 to 2026-09-28)

- Set files moved out of git into `.pan/_ignore/ImageSet/` (goodlux,
  2026-09-26: store data, not soul; sets are made and edited through Pan).
  Selkie committed the deletion of the 1,893 files her save had swept in.
- pand's idle cost fixed (pan #71): an in-memory work list replaces the
  per-pass graph queries; the ready mark runs only after a write; health
  answers from counts refreshed once a minute. Idle CPU two cores to zero,
  health 7 s to 0.01 s.
- Squad images in (2026-09-28): W4R3Z 1,928 into 495d8c, 4 left with no
  XMP; 3un0m14 282 into 91cd73. nug3 and spaceGOAT had none. Exported to
  `/Volumes/p02/_copia_exported/squad/<name>/`. 1,013 of W4R3Z's carry
  copia under the older `ontology/kit/copia/` namespace, loaded as written.

## The last of it (2026-10-02 and 2026-10-03)

Everything outside Pan went in or was set aside, each with goodlux's
ruling and a row in `mapping.csv`:

- `/Volumes/p02/_copia/_flights/studio_range_2`, 360 renders with no XMP:
  creation time as the media date, 48 sets named from the file names
  (`true9b-contrapposto-low-bare`, eight seeds each), into lUX.
- `/Volumes/p02/_copia_for_import/f4b1f02e/tmp/gallery`, 1,110 renders
  from 2026-07-31 with full copia XMP: creation time as the media date,
  33 sets named from the subject slug in each name (`tide-rising-steam`,
  about 40 renders each), into lUX. The page `GALLERY.html` moved with
  them.
- The 455 Pool stragglers with no XMP: creation time as the media date;
  the June 17 folder as the set `hy-motion-experiments` (421), the June 20
  folder as `random-generation-experiments-6-20` (15), the rest as
  `loose-ends` (19). W4R3Z's four the same way into its own store.
- 66 JPEGs under .png names, 28 distinct: decoded to PNG, dated from the
  original, set `loose-ends`, into lUX; the 38 repeats set aside.
- One file whose packet closed and then trailed region data: set aside
  unstored. One byte-identical duplicate and two broken symlinks: deleted.

The script gained `--date-from birthtime`, `--set-from-name`,
`--set-pattern`, `--set` and `--no-xmp-ok`, and reads an XMP packet from a
tEXt chunk as well as iTXt (one shared screenshot carried it there).

Then the data already in Pan:

- `pan:enrichmentCompleteDate` had been written on every image at arrival
  because no model pass was enabled and pand read "nothing required" as
  "complete". goodlux: the value should never have been set; delete it.
  pand now marks nothing when no pass is enabled (`WorkIndex::
  complete_candidates`), and the 204,922 dates were removed through the
  unset route (`migration/unset_everywhere.py`, about 14,000 a minute).
- 2,123 images carried copia under the older namespace
  `https://repolex.ai/ontology/kit/copia/`. goodlux: set them to the
  current one. pand gained `POST /stores/{id}/rename-namespace {from, to}`,
  which moves the facts in the graph and rewrites each image's XMP to
  match; 1,110 in lUX and 1,013 in W4R3Z's store moved, 60,585 facts.
- Render chunk: 41,365 lUX images have no PNG `parameters` text (the Pool
  stripped it in May, part of June, and late August to September). 30,765
  of them still hold the request as `copia:renderRequest`; 10,600 have it
  nowhere, 10,419 of those from June. Left as is.
- 859 lUX images and 3 of W4R3Z's have no copia facts: 17 from June 12
  and 13 whose files never had any, the rest the no-XMP arrivals above.
  Left as is.

Stores at the end: lUX 202,708 images and 2,041 sets; W4R3Z 1,932;
3un0m14 282. The Pool trees are empty of images.

## Still to do

- Enrichment back on: the five `enabled: false` lines in
  `~/.config/pan/config.yml`, then a pand restart, and the first live
  measurement of the in-memory pending path.
- Horae delivering to Pan alone, with `pan:relatedToId <pan/ImageSet/…>`
  per set.
- A way to look at the store. goodlux, 2026-10-03: it is too hard to
  understand what is in Pan without being able to see it.
