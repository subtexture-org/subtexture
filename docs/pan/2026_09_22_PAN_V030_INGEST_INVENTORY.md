# Pan v0.3.0: every image that has to come into Pan, and where it is

Written 2026-09-22 by w4r3z, measured on the volumes that morning. This is the
list goodlux asked for before any migration design: the paths, the counts, and
which Pan store each set belongs to. Nothing here is a decision.

Selkie's Pool is the prime concern. The other squaddies' Pool images live in
the `.pool/` directory of their own soul repo. A second, never-ingested set of
Selkie images was also asked about.

---

## 1. Sources to bring in

| # | path | images | size | Pan store | what it is |
|---|---|---|---|---|---|
| 1 | `/Volumes/p02/_copia/pool/blob/image/2026` | 201,277 | 458 GB | lUX 700c5b | Selkie's Pool, 2026-05-24 to today. lUX's `.pool/pool.yml` points its storage root here, so lUX's Pool and Selkie's Pool are one store. Horae still writes here as well as to Pan. |
| 2 | `/Users/rob/repos/7R1PL3F0RC3/W4R3Z/.pool/pool/blob/image` | 1,932 | 3.6 GB | W4R3Z 495d8c | 92 June, 699 July, 607 August, 534 September. |
| 3 | `/Users/rob/repos/7R1PL3F0RC3/3un0m14/.pool/pool/blob/image` | 282 | 646 MB | 3un0m14 91cd73 | 181 August, 101 September. |
| 4 | `/Volumes/p02/_copia_for_import/f4b1f02e/tmp/gallery` | 1,110 | 2.1 GB | lUX 700c5b, as one ImageSet, done last | A gallery from one session on 2026-07-31, never imported: names like `024033_r1-tide-adult-recipe.png`, each carrying a copia block (genModel, seed, steps) and the generator's parameters chunk. Eight more PNGs sit beside it in `tmp/`. The most likely candidate for the never-ingested Selkie set. |
| 5 | `/Volumes/p02/_copia/_flights/studio_range_2` | 360 | 830 MB | lUX 700c5b | A render flight, names like `base9b__back_arch_over_shoulder__bare__s3100.png`. No metadata at all. An experiment; goodlux 2026-09-22: bring it in. |

Counts are PNG source files only. Pose overlays and thumbnails beside them
are not counted; Pan regenerates those.

Month counts for source 1:

| month | images |
|---|---|
| 2026/05 | 1,923 |
| 2026/06 | 42,613 |
| 2026/07 | 10,862 |
| 2026/08 | 50,207 |
| 2026/09 | 95,673 |

One entry in the Pool tree is a broken symlink, not a file:
`2026/06/12/20260612-101528-2f137eb0.png` points at a name that no longer
exists. Any walker has to expect it.

## 2. Looked at and ruled out

| path | images | why not a source |
|---|---|---|
| `/Volumes/p02/_copia/tmp_backup/image_premigration_20260616` | 30,617 | A snapshot of the Pool from 2026-06-16. 30,616 of the 30,617 file names exist in the Pool today. The one that does not, `20260531-234021-d9d8bb00.png`, sits at the snapshot's top level. |
| `/Volumes/p02/_copia/outputs_backup_20260603` | 4,971 | The raw mflux outputs as of 2026-06-03. Matched to the Pool by mflux seed and prompt: 4,912 of 4,930 are in the Pool's May and June folders. The 18 that are not are smoke tests and benchmarks. |
| `/Volumes/p02/_copia/outputs` | 52 | The PNGs were moved out on 2026-06-12; what is left is thumbnails, sidecars and 52 test PNGs. |
| `/Volumes/p02/_copia/.trash-selkie-day60` | 0 | Thumbnails and summaries only. |
| `/Volumes/p02/_copia/pool/upscaled` | 58 | Upscales of Pool images, 356 MB. Derived, not source. |
| `/Volumes/p02/_copia/pool/blob/image/observer` | 0 | 17,760 conversation summaries in markdown. Not media. |
| `/Users/rob/repos/7R1PL3F0RC3/lUX/.pool` | 0 | No media in the repo; storage root is source 1. |
| `/Users/rob/repos/7R1PL3F0RC3/kira/.pool` | 0 | A graph and an index, no images. |
| `/Volumes/p02/iprompt` | 5,728 | Renders saved straight from the generator's interface. goodlux 2026-09-22: not Pan's. |
| `/Volumes/p02/2026`, `/Volumes/p02/tiff`, `/Volumes/p02/temp_sd_backups` | | Photo archives and generator backups, not Pool. Out of scope for this milestone. |

No other soul repo under `/Users/rob/repos/7R1PL3F0RC3` has a `.pool/`.

## 3. What is in Pan already

Only the lUX store has media: 1,082 images in `/Volumes/f00/_pan/700c5b`,
all arrived from Horae since the stores were wiped on 2026-09-21. Every one
of them also exists in source 1, because Horae writes to both. The migration
has to recognise those rather than store them twice.

---

## 4. Rulings of 2026-09-22 that shape the migration

Recorded in w4r3z's words.

- **Dates.** `pan:createdDate` is when the Pan record is created and nothing
  else. The media's own date is a new property, `pan:mediaCreatedDate` on
  pan:Media (pan.ttl 0.4.19), read from the file's own metadata. For Pool
  files that is `copia:renderTimestamp`, or `pool:createdAt`, or the older
  `copia:Timestamp`, or, for the June files with no date in their XMP, the
  digits of the file name. A value with no zone marker is taken as UTC, which
  is what copia's own spec says the file names are; every value is stored in
  system local time as every Pan date is.
- **The Pool content id dies.** No property carries `pool:cid` onto a Pan
  record. The file names Pool derived from it die with it.
- **One mapping table for the whole migration**, not one per store: where
  each file came from and where it landed. It is the way back for anything
  still holding a Pool id, copia included.
- **The old metadata is archived whole**, one sidecar per image, extracted
  from the Pool file before anything is done to it. A temporary archive for
  this one migration, in case something was missed.
