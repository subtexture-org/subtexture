# Pan switchover plan — the running list

**Started:** 2026-09-16. **Owner:** w4r3z (main thread). Work items run as forked
agents; this file is the one place that says what is running, what is done,
and what is waiting on a decision. Issues live at github.com/repolex-ai/pan.
Milestone for all of this: **v0.3.5 — Switchover: Pan replaces Pool**.

| # | Item | Issue | State | Waiting on |
|---|---|---|---|---|
| 1 | pan.ttl 0.3.5: pan:id, pan:dateCreated, pan:relatedToId declared the same as the git-lex universals; dead pan:caption line out; pan:importedFrom out; mirrored to kit-pan | #17 | **done** pan 3d9cadd, kit-pan cf96aed | — |
| 2 | How an image links its records (captionItem): pick A, B, C or D | #18 | waiting | goodlux ruling |
| 3 | `pan set <id> rating=4`: declared pan facts written to XMP and graph | #19 | queued | item 5 (rating fields declared) |
| 4 | Go-live check: data-landing review, one row per property | #20 | queued | pand up with all stages complete on one specimen |
| 5 | pan.ttl 0.4.0: Instance, rating/isPicked/isRejected/tag, Photoset, index-in-place fields, PreviewImage, Depth, Face, PNG facts | #5 | queued | item 1 landed; item 2 ruled |
| 6 | Go-live check: model-call log, one file per day, retention setting | #21 | **fork running** (worktree) | — |
| 7 | PNG-only ingest: convert, carry ICC/EXIF/XMP, verify pixels, pixelHash | #23 | queued | item 5 (pixelHash, sourceMediaType, decoder declared) |

## Rules for this plan

- One fork per item. A fork touches only its item's files and commits its own work.
- Anything that changes pan.ttl is serial: one ontology fork at a time.
- Decisions are marked "waiting on goodlux ruling" and asked one at a time in the main thread.
- When a fork finishes, its row goes to **done** with the commit SHA.

## Done

- 2026-09-16 item 1: pan.ttl 0.3.5 landed (pan 3d9cadd, kit-pan cf96aed). Checker 0 errors, cargo test 53 passed. Issue #17 closed.
