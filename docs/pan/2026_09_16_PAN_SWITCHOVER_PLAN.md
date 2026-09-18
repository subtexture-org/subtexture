# Pan switchover plan — the running list

**Started:** 2026-09-16. **Owner:** w4r3z (main thread). Work items run as forked
agents; this file is the one place that says what is running, what is done,
and what is waiting on a decision. Issues live at github.com/repolex-ai/pan.
Milestone for all of this: **v0.3.5 — Switchover: Pan replaces Pool**.

| # | Item | Issue | State | Waiting on |
|---|---|---|---|---|
| 1 | pan.ttl 0.3.5: pan:id, pan:dateCreated, pan:relatedToId declared the same as the git-lex universals; dead pan:caption line out; pan:importedFrom out; mirrored to kit-pan | #17 | **done** pan 3d9cadd, kit-pan cf96aed | — |
| 2 | How an image links its records (captionItem): pick A, B, C or D | #18 | **done** option B, pan 8e31593 | — |
| 3 | `pan set <id> rating=4`: declared pan facts written to XMP and graph | #19 | **done** pan 89f012f, installed | — |
| 4 | Go-live check: data-landing review, one row per property | #20 | queued | pand up with all stages complete on one specimen |
| 5 | pan.ttl 0.4.0: Instance, rating/isPicked/isRejected/tag, Photoset, index-in-place fields, PreviewImage, Depth, Face, PNG facts | #5 | Photoset 0.4.0→0.4.2 (under subtexture:Set; id/description/createdDate; membership by relatedToId), Instance 0.4.1, sourceFile 0.4.3 in flight; depth, face, index-in-place, PreviewImage, PNG facts still to declare | one at a time with goodlux |
| 6 | Go-live check: model-call log, one file per day, retention setting | #21 | **done** pan 9e57ac9, merged 616c7d3, installed | — |
| 8 | pan.ttl written to `~/.config/pan/ontology/pan.ttl` at every pand start; store copy removed | — | **done** pan b6f42d3, 73b5914, installed | — |
| 7 | PNG-only ingest: JPEG/WebP → PNG with original kept (landed, pan 38ed165). pixelHash/sourceMediaType/decoder and ICC/EXIF/XMP carry-over PARKED (goodlux 2026-09-16: not needed yet, the kept original holds its own metadata; low priority) | #23 | parked | — |
| 11 | Media layout img/ (original, source, jpg/_<edge>) and data/ (caption, pose, sam3, vectors); model ids flattened in file names; spec in pan/docs | — | **done** pan 38ed165 | — |
| 12 | Six test stores wiped so disk is one shape | — | **done** 2026-09-16 | — |
| 13 | Move to /Volumes/f00: media_volume now /Volumes/f00/_pan with the six store folders (2026-09-16); repos stay put until goodlux moves them | — | **done** (media) | repo move |
| 14 | Base kit 0.18.1: git-lex:Set and git-lex:member removed (unused) | — | **done** kit-base 7b25e4c, tr1p told | — |
| 15 | image/img/upscale/ folder in spec + layout.rs | — | **done** pan f3dae4a | — |
| 16 | Photoset code: photosets/<id>.xml, `pan photoset` commands, HTTP routes, rebuild on start | #4 | **done** pan 1b80546, installed (pand still on the older binary until restart) | — |
| 20 | pan.ttl 0.4.4: pan:Node base class, pan-scoped property domains (committed by lux 2026-09-16 20:29, mirrored to kit-pan, ExifTool config unchanged) | — | **done** pan 1df784c | — |
| 17 | SQLite ingest tracker design doc: 2026_09_16_PAN_INGEST_TRACKER_SQLITE_DESIGN.md | #2 #22 | **done** subtexture c6f3eba | seven decisions listed at the end of the doc |
| 18 | Ontology proposals doc: 2026_09_16_PAN_ONTOLOGY_PROPOSALS_DEPTH_FACE_INDEX_PREVIEW.md (every option checker-proven) | #24 #10 #22 #1 | **done** subtexture 219d8e1 | goodlux, one section at a time |
| 19 | Go-live data-landing review: 2026_09_17_PAN_GO_LIVE_DATA_LANDING_REVIEW.md; six issues filed #26–#31 | #20 | **done** subtexture 1039463; #20 stays open until #29 is fixed | #29 |
| 21 | #29 P0: sam3 (and embed) work list returned an image once per scene object; now FILTER EXISTS + DISTINCT | #29 | **done** merged in pan main 5c24734 (was branch bd95fc9) | — |
| 22 | Depth: pan.ttl 0.4.5 kept (goodlux 2026-09-17), polarity comment fixed (1ee68f5). Stage landed in pan main 5c24734 (depth-stage 89a7251); depth: block in config; ExifTool config regenerated | #24 | **done** | — |
| 23 | pand restarted on the switchover binary (pan main 5c24734: pan: spelling, ImageSet, depth, #29) on six empty stores, 2026-09-17 | — | **done** | — |
| 24 | GitHub Actions CI for pan (fmt, clippy, test, kit checker, ExifTool drift, kit-pan mirror) | — | **done** pan d742381; run 35208697104 on 5c24734: all four jobs green; fmt/clippy advisories being cleaned by a fork | goodlux: whether fmt/clippy should gate |
| 25 | kira adding repolex parsing on pushes (goodlux, 2026-09-17) | — | kira | — |
| 26 | Id spelling, ruled by goodlux 2026-09-17: Pan writes pan:id / pan:createdDate / pan:description in the graph, same as the file (never git-lex:, never subtexture:). MERGED in pan main 5c24734; pan.ttl 0.4.6 f425bb0 / kit-pan 156024e. Code was branch pan-id-spelling d0bb1d9 (68 lib + 20 integration green, new tests/id_spelling.rs); pan.ttl 0.4.6 ask sent to tr1p (15 restriction lines to pan:); git-lex shape generator follows owl:equivalentProperty: MERGED + installed (git-lex main 4cab89d, 328 tests green; pan-shapes now emit sh:alternativePath (pan:id git-lex:id subtexture:id)). no rebuild path exists, so goodlux ruled wipe: 2026-09-17 the six stores' graphs + vector indexes and the media on /Volumes/f00/_pan were deleted, the old /Volumes/p02/_pan folder too; pand restarted empty on the installed (#29) binary until the branches merge | #26 | **done** | — |
| 27 | Photoset -> ImageSet under a new parent MediaSet, plus VideoSet and AudioSet as STUBS (label + comment only, no properties, marked not yet implemented) (goodlux 2026-09-17: each media kind gets its own set class, UI handlers differ; renamed while stores are test data because the class name rides in every member's XMP). pan.ttl 0.4.7 22dc559 / kit-pan 3af666e (cardinality block on MediaSet, ImageSet inherits); MERGED in pan main 5c24734; code was branch imageset-rename f7fdf8b (stacked on pan-id-spelling): IRI <pan/ImageSet/id>, imagesets/<id>.xml, `pan imageset`, /imagesets routes, add refuses non-images (tested); 67+20 green, 1 red until 0.4.7 lands (ontology test expects MediaSet+ImageSet). Merge order: pan-id-spelling -> imageset-rename -> depth | #4 | **done** | — |

## Rules for this plan

- One fork per item. A fork touches only its item's files and commits its own work.
- Anything that changes pan.ttl is serial: one ontology fork at a time.
- Decisions are marked "waiting on goodlux ruling" and asked one at a time in the main thread.
- When a fork finishes, its row goes to **done** with the commit SHA.

| 9 | pan.ttl 0.3.6–0.3.9: id on every node, count on RegionData only, thumbnail id, createdDate naming | #17 | **done** pan e3dd6ec, 296a2e3, 8e31593, 565f8d7 | — |
| 10 | Base kit 0.18.0: createdDate/updatedDate, git-lex:Set; git-lex c9992ab; kit-autoknow 0.3.2, kit-squad 0.2.1 | — | **done**, tr1p told | — |

## Done

- 2026-09-16 item 1: pan.ttl 0.3.5 landed (pan 3d9cadd, kit-pan cf96aed). Checker 0 errors, cargo test 53 passed. Issue #17 closed.
- 2026-09-16 item 6: model-call log merged and installed (pan 616c7d3). One JSON line per model call in `~/.config/pan/logs/calls/YYYY-MM-DD.jsonl`, `log_keep_days` default 30.
- 2026-09-16 item 8: pand no longer writes pan.ttl into stores; it writes `~/.config/pan/ontology/pan.ttl` at start (pan 73b5914).
- 2026-09-16 items 2, 9, 10: option B record links (#18 closed); every node carries pan:id; count only on RegionData; all dates `<what>Date` in pan, the base kit, autoknow and squad; git-lex writes the new keys and warns on old ones. tr1p and nomia informed.
- 2026-09-16 item 3: `pan set` / `pan unset` landed and installed (pan 89f012f); settable = rating, isPicked, isRejected, derived from the ontology. #19 closed.
- 2026-09-16 item 5 (part): Photoset declared, pan.ttl 0.4.0 (pan df289c3, kit-pan 2334b3b). Code for the set file and commands stays on #4.
| 28 | #27 thumbnail producedDate in the XMP struct, read back from the graph — DONE pan main 66778f7, #27 closed; #31 Embedding record now in vectors/<index>/<id>.xml beside the .npy, precision+provider from the server — DONE pan main fd18054, #31 closed (the server's own model id has no declared property; stays in the verbatim .json, see #30); fmt + clippy cleanup DONE pan main c9279fe (fmt 21c93de; never-loops was a first-match read, not a bug; CI 35210016639 all green incl. fmt + clippy); installed and pand restarted on c9279fe | #27 #31 #30 | **done** | goodlux later: a property for the server's model id (with #30) |
| 29 | m4rq's rlex graph audit of pan (graph at d92f3db, Sep 3 — two weeks stale, hence undercounts): poisoned-lock unwraps (17, not 6) → one pan::locked helper recovering + warning, path unwraps → errors; pan main 6f33088, 100 tests, CI green; installed + pand restarted. kira's parse-on-push workflow committed 5fe090c; first parse landed: pan @ 5fe090c, 548,307 quads (was 422,733 at d92f3db), notification received over herdr; m4rq's delta on the fresh graph: lock().unwrap() 10 sites at d92f3db → 0 at 5fe090c, all 17 call pan::locked, path panics 0 (receipt: m4rq pan_closed_loop_verification_receipt.md) | — | **done** | — |
| 30 | #20 go-live review RE-RUN on the switchover binary: 2026_09_17_PAN_GO_LIVE_DATA_LANDING_REVIEW_2.md (687142f), specimens hembnsjs (lUX) + 3jrtgct6 (W4R3Z), every row file = graph = declared = viewer, pan: spelling both sides, sam3 exactly once (68 and 15 regions, one call each) — #29 receipt. #20 CLOSED. Filed #32 (gen_config hard-coded roster: depthData/thumbnail producedDate wrong in ExifTool only) and #33 (10 images from the 49-min gap between wipe and install carry git-lex: spelling; Store node double id) | #20 #32 #33 | **done** | goodlux: #33 wipe the ten gap images or leave them |
| 31 | #28 Instance node, one per store at open (goodlux 2026-09-17, option 1) — DONE pan main fa85e72, #28 closed; id = the filepath to the instance, the daemon's storage root (goodlux 2026-09-17; the fork's hostname guess was wrong, fix in flight); fields fsRoot, instanceMode=managed, sourceFormat=image/png, listenPort, primaryGraph=<base>/stores/<id>/sparql; install + restart after #32 lands. #32 DONE: gen_config.py derives bags/structs from pan.ttl (no roster; loud exit on an unknown reference property), config regenerated + installed, depthData and thumbnail producedDate now print as written; Store node keeps exactly one identity (declare_store strips stale spellings) — pan main afff582, 104 tests, CI green; #32 closed. Instance id = percent-encoded storage root <pan/Instance/%2FVolumes%2Ff00%2F_pan>, fsRoot /Volumes/f00/_pan in all six stores, gethostname dropped — pan main 79d0c16; ExifTool config regenerated for copia 0.41.0 (d05b12a); installed, pand restarted | #28 #32 #33 | **done** | — |
| 32 | shortDescription/longDescription RENAMED shortCaption/longCaption (goodlux 2026-09-18): pan.ttl 0.4.8, code, caption prompt keys, ExifTool config, kit-pan e37c560 — pan main 6c1b8f9, 106 tests, CI green, installed, pand restarted. Old triples not migrated. Ontology now maintained by w4r3z directly (goodlux 2026-09-18) | — | **done** | — |
| 33 | File layout redo (goodlux 2026-09-18): image/data -> image/enrichment; every enrichment file named <source file name>.<stage>.<model name>.<ext>; model names standardized in config (name: per model block, dashes only, no periods); no model name from the server id in paths. Layout + names still being settled with goodlux | — | in discussion | goodlux: final path pattern, the five standard names, .xml vs .xmp |
