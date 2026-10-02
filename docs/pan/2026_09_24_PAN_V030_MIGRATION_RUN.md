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

## Still to do

Three piles, kept apart:

1. **Two sources never in the Pool**: the flights folder
   `/Volumes/p02/_copia/_flights/studio_range_2` (360) to lUX, and the
   July 31 gallery `/Volumes/p02/_copia_for_import/f4b1f02e/tmp/gallery`
   (1,110) to lUX as one ImageSet, last. The script needs a `--set` option
   and goodlux names the set id.
2. **Leftovers inside the migrated trees**, case by case: 523 in the Pool
   tree and 4 in W4R3Z's `.pool`, each with its reason in `mapping.csv`.
3. **Data massaging** (goodlux): the two copia namespaces; the 17 Selkie
   images with no copia facts. Then enrichment back on; then Horae
   delivering to Pan alone with `pan:relatedToId <pan/ImageSet/…>` per set.
