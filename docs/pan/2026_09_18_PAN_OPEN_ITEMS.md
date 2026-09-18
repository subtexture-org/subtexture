# Pan: open items as of 2026-09-18

Everything raised in the 2026-09-17 and 2026-09-18 sessions that is not finished.
One entry per item: what it is, what was decided, what is still open. Written
by w4r3z; decisions are goodlux's.

## 1. File layout rework (being built now)

Decided 2026-09-18:

- `image/data/` becomes `image/enrichment/`.
- Stage folders: `caption`, `segment` (was `sam3`), `pose`, `depth`, `embed`
  (was `vectors/<model>/`, no date; now dated like the rest).
- Every enrichment file is named
  `<source file name>.<stage>.<model name>.<ext>`, for example
  `image/enrichment/caption/2026/09/17/20260917-042527-hembnsjs.caption.qwen3-8-27b.nq`.
- Record files are N-Quads, extension `.nq`. They were RDF/XML `.xml`.
- The model name in file names comes from a new `name:` line in each
  `models:` block of `~/.config/pan/config.yml`, lowercase, dashes only.
  `model:` stays the string the Iris route and the Salad node expect.
  Names: caption `qwen3-8-27b`, segment `sam3`, pose `rtmw-x-l`,
  depth `depth-anything-v2-base`, embed `qwen3-vl-embedding-2b`.
- The config block `sam3:` is renamed `segment:`.
- pan.ttl goes to 0.4.9; design prose leaves the .ttl header for
  `2026_09_18_PAN_DESIGN_RULES.md` in this folder.

Open:

- The last segment of the graph name. One fixed named graph holds every fact
  in every store; the build uses `https://repolex.ai/pan/graph/pan` as a
  single constant until goodlux names it.

## 2. Store id is six characters (LANDED 2026-09-18, pan main 050f509)

Decided 2026-09-18: the store id is the first six characters of the soul's
genesis hash, e.g. `700c5b`, everywhere: the health route, the
`/stores/<id>/…` routes, `<pan/Store/<id>>`, the Instance node, log lines, the
media folder. pand had been using the full 40-character hash in the routes and
IRIs; that was never brought to goodlux and is the same mistake that Pool made.

Built and installed, separately from the layout rework:

- The id is cut once, where a store is resolved, so nothing downstream can
  lengthen it. `STORE_ID_LEN` is the only place the length is written down.
- The media folder is the id itself. The function that used to cut a long id
  to six for the folder alone is why the disk looked right while the graph did
  not.
- Opening a store removes any `<pan/Store/…>` node that is not the current one,
  so the four facts each store carries under its long id go away at open.
- A caller naming a store by the whole genesis hash is cut the same way and
  lands in the same store, so Horae keeps delivering. Pan answers to the long
  form and never writes it.
- The ontology sentence that gave the long hash its authority is corrected
  (pan.ttl 0.4.9, comment only), and the daemon config and `~/.pan/pan.yml` say
  six characters.

Not decided, and left alone: which characters a store id may contain, and what
happens to an id that is not a genesis hash. A bare directory's `storage_id` is
simply cut to its first six characters.

Open: pand is still running the previous binary, so the long ids stay in the
graph until it is restarted.

## 3. Quads, not triples (being built now)

Decided 2026-09-18: Pan standardises on quads like every other oxigraph in
the stack. Every fact pand writes goes into one named graph, the same IRI in
every store. Record files carry that graph name in the fourth column.

Open: the graph name's last segment (item 1).

## 4. Wipe after the layout lands

When the layout build is installed, the six test stores on
`/Volumes/f00/_pan` and their graphs are wiped, as on 2026-09-17, because
every file and graph is in the old shape. goodlux was told and has not said
no. This also removes the ten images from the 2026-09-17 wipe-to-install gap
that carried the old `git-lex:` spelling (pan issue #33), so #33 closes with
the wipe.

## 5. The raw server reply files

pand saves each model server's whole JSON reply next to the record
(`….caption.qwen3-8-27b.json`, `….segment.sam3.json`,
`….depth.depth-anything-v2-base.json`, `….embed.….json`). goodlux said on
2026-09-18 that he did not ask for these files. No field in the graph names
them (pan issue #30).

Open, one decision: keep the files and add one field on the record holding
the path, or stop writing the files. The layout build keeps writing them
under the new names until ruled.

## 6. Caption image size on the Salad caption node (parked by goodlux)

m3rc measured on 2026-09-18: the Salad caption node's window is 2048 tokens
for image, prompt and answer together. pand sends the full 1536 px source PNG,
about 1000 tokens, plus a 450-token prompt, leaving about 500 for the answer;
about one caption in fifteen is cut off mid-JSON and fails to parse. pand now
logs `finish_reason`, `prompt_tokens` and `completion_tokens` on every caption
call. Options recorded: send the 512 px thumbnail always; send the full image
and retry with the thumbnail when cut off; m3rc widens the node's window at
the cost of half its throughput. goodlux parked this; it stays parked until
he raises it.

## 7. pand's lifetime

pand is terminal-owned: it runs as a background command in w4r3z's session.
On 2026-09-18 the harness stopped it under machine-wide memory pressure and it
was down for up to fifteen hours; Horae deliveries in that window failed at
the door. goodlux said this is fine because nothing relies on pand yet. The
ruling that pand is terminal-owned stands.

## 8. ImageSet never exercised

The Photoset to ImageSet rename (pan.ttl 0.4.7, `pan imageset …`,
`/imagesets` routes) landed on 2026-09-17 with tests, but no set has been
created against a live store. The set files move to `.nq` with the layout
build.

## 9. JPEG metadata carry-over (parked by goodlux, pan issue #23)

When a JPEG arrives, pand converts it to PNG and keeps the original. Not
done: copying the JPEG's colour profile, EXIF and XMP into the PNG, and a
pixel hash. Parked on 2026-09-16 because the kept original holds its own
metadata.

## 10. Ingest tracker: seven decisions

For the mode where Pan indexes photos where they already live instead of
copying them in, pand needs a small database of files it has seen. The design
doc `2026_09_16_PAN_INGEST_TRACKER_SQLITE_DESIGN.md` ends with seven questions
for goodlux: where the database file lives; one per store or one for all;
what identifies a file (byte hash, or path plus size plus date); what to do
when a file vanishes or changes; operating-system file events or periodic
re-scan; how to name a volume that mounts at different paths; the file's name.
None answered.

## 11. Ontology proposals not yet ruled

`2026_09_16_PAN_ONTOLOGY_PROPOSALS_DEPTH_FACE_INDEX_PREVIEW.md` still has
three unruled sections: face (how to record faces found in an image so one
person can be found across images), index-in-place (how to record where a
file lives outside the store), and preview image (the small JPEG embedded in
large camera files, for fast display). Depth was ruled and built.

## 12. CI: whether formatting and clippy should block

The pan CI runs `cargo fmt --check` and clippy as advisories. Both are clean
on main now. Open: whether they become blocking gates.

## 13. Where rulings are recorded

goodlux ruled on 2026-09-18 that w4r3z's harness memory is not the place for
Pan rulings and that nothing goes there without asking. Rulings and their
reasons belong in this folder. The two memory files written that hour were
deleted. This document is the first written under that rule.

## Landed this week, for the record

pan: spelling in the graph (0.4.6); MediaSet, ImageSet, VideoSet and
AudioSet stubs (0.4.7); shortCaption and longCaption (0.4.8); depth stage;
sam3 once per image (#29); embedding record file (#31); thumbnail date in the
XMP (#27); Instance node named by its storage root (#28); poisoned-lock
recovery; ExifTool config derived from the ontology (#32); caption call
diagnostics; GitHub Actions CI; repolex parse-on-push; go-live review passed
on the switchover binary (#20).
