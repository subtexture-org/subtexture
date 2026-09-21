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

## 6. Caption image size on the Salad caption node (OPEN — never parked)

m3rc measured on 2026-09-18: the Salad caption node's window is 2048 tokens
for image, prompt and answer together. pand sends the full 1536 px source PNG,
about 1000 tokens, plus a 450-token prompt, leaving about 500 for the answer;
about one caption in fifteen is cut off mid-JSON and fails to parse. pand now
logs `finish_reason`, `prompt_tokens` and `completion_tokens` on every caption
call. Options recorded: send the 512 px thumbnail always; send the full image
and retry with the thumbnail when cut off; m3rc widens the node's window at
the cost of half its throughput. This was recorded on 2026-09-18 as "parked by goodlux". That is wrong and
w4r3z wrote it: what goodlux actually said was that we were not talking about
it at that moment. He has never ruled on it. It is open.

Evidence since, from Pan's own call log: 2026-09-18, 221 captions recorded and
14 unusable, the two that carry diagnostics both cut off with the window
exhausted; 2026-09-19, 440 recorded and 1 unusable, cut off mid-object. Adding
the four image judgement fields on 2026-09-19 makes the answer longer.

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


## 14. Landed 2026-09-19 and 2026-09-20

All on pan main, installed, pand restarted on each.

- Store id is the first six characters of the genesis hash, everywhere
  (0.4.9). The forty-character form is gone from the routes, the store node,
  the daemon's endpoint fact and the logs. pand still answers to the long form
  so Horae keeps delivering.
- One name per model in the config: `model:` is the name, lowercase letters,
  digits and single dashes, refused at start otherwise. An endpoint-string
  field was added and then removed: nothing between pand and the node reads
  it.
- Pan checked against Iris's five published routes with a probe image; a
  client method calling a route that no longer exists was deleted.
- Prompts: one flat folder, `~/.config/pan/prompts/`. A name ending
  `.default.md` is Pan's and is rewritten when the text pand ships changes;
  every other name is a person's. The config names the file in full and pand
  refuses to start without it. `config.example.yml` ships beside the code.
- 0.4.10: pan:sceneSubjectOrientation; pan:modelPromptPath on the object and
  the Caption record; pan:modelReplyPath on the reference. The caption prompt
  asks for coded gaze values.
- Segmentation: `always: person, face` is asked for on every image on top of
  the caption's nouns; `min_confidence` and `polygon_verts` are config and are
  sent rather than left to the node; the request is recorded on the reference
  (pan:requestNouns, pan:requestMinConfidence, pan:requestPolygonVerts).
- 0.4.13: pan:renderRequestInformation on the media object holds the PNG
  render chunk as one string. Versions 0.4.11 and 0.4.12 had built a class per
  setting and then a name/value class for the open key set; both tied Pan's
  ontology to one image generator's format and were deleted the same day.
- 0.4.14: pan:readyDate renamed pan:enrichmentCompleteDate.
- 0.4.15: pan:imageTechnicalScore, pan:imageAestheticScore (0 to 100, the
  bounded datatype pan:ScoreValue) and pan:imageTechnicalCritique,
  pan:imageAestheticCritique. Specced by kira 2026-09-13, names by goodlux.
- The embedding text is now the two captions, the scene objects, the scene
  fields, the scores with their critiques and the render information. It was
  the whole XMP packet as raw markup.
- A caption reply pand cannot read, and an empty reply, leave the image
  pending instead of marking it failed for good. That marking was w4r3z's,
  from 2026-09-08, and nobody asked for it.

- 0.4.16 (2026-09-20): pan:imageAnatomyScore and pan:imageAnatomyCritique,
  the same 0 to 100 bounded datatype and the same direction as the other two
  scores — high is good, 100 is a body with nothing wrong with it. A score
  rather than a true/false, because generators fail anatomy by degree. The
  shipped prompt asks the model to count fingers, hands, arms, legs, feet,
  eyes and heads, to judge animals the same way, and to omit both keys when
  no body is in the frame. Names ruled by goodlux 2026-09-20.

## 15. Open, and waiting on goodlux

- Whether a key the ontology does not declare should fail the whole caption.
  It currently does not: the key is stored under its own name. This conflicts
  with the rule that everything Pan writes is declared first.
- Two permanent failures remain in the caption stage (no prompt configured, a
  request that cannot be built) and several in the other stages.
- The caption window (item 6).
- The layout rework, the six-character folder names on disk and quads: item 1
  and item 3 are still unbuilt.

## 16. Everything in this document is now a GitHub issue (2026-09-20)

goodlux asked for the open items to live on GitHub rather than only here. They
do now. This document stays as the narrative record; GitHub is where the work
is tracked. Pan issues are on `repolex-ai/pan`, user-interface issues on
`repolex-ai/pan-ui`, and both repositories feed the `Subtexture` project.

Closed as done, with the resolution written on the issue:

- #7, single-pass caption. One call returns the captions, the object list,
  thirteen scene fields and six judgement values. The spec asked for four.
- #33, the old `git-lex:` spelling and the doubled store nodes. Verified zero
  in all four stores holding images.

Reopened in plainer words: #30, the raw model reply files. About 7,000 of them
sit in the lUX store with nothing in the graph naming them — 5,701 from depth,
886 from embedding, and 422 written by segmentation before it was fixed on
2026-09-19. Either the remaining stages record `pan:modelReplyPath` the way
segmentation now does, or they stop writing the files.

Marked partly done, with what remains spelled out: #23 (PNG conversion landed,
the colour profile and EXIF carry-over and the pixel hash did not).

Closed and split: #5, the ontology roadmap. It bundled four unrelated changes
behind a version number that no longer means anything, and each part now lives
where it can be worked. `pan:Instance` was already done and closed as #28. The
depth vocabulary was already done under the names that were ruled on
2026-09-16 — `pan:Depth`, `pan:depthMapPath`, `pan:depthMin`, `pan:depthMax`,
reached by `pan:depthData` — and closed as #24. The five facts that would be
read out of a depth map are #46, deferred because nothing produces them. The
preview-image question is #45, a real decision with four options that blocks
the graph side of #1. The two Lightroom sidecar properties moved to #3, where
they are the only thing that needs them, alongside a competing generic
spelling proposed in #22.

New issues, from the items above:

| issue | item |
|---|---|
| pan #34 | the enrichment file layout rework, N-Quads records, one named graph per store |
| pan #35 | image set files serialized as N-Quads rather than RDF/XML |
| pan #36 | the caption node's 2048-token window |
| pan #37 | what pand does with an undeclared caption key |
| pan #38 | review every permanent failure marking |
| pan #39 | `pan:ImageSet` never exercised against a live store |
| pan #40 | pand stopped by the terminal's memory guard, unnoticed |
| pan #41 | whether format and clippy become blocking CI gates |
| pan #42 | per-object, pose and depth vector indexes |
| pan #43 | search by the difference between two images |
| pan #44 | duplicate detection by perceptual hash |
| pan #45 | how the graph describes more than one reduced-size copy of an image |
| pan #46 | the five facts read out of a depth map, deferred for want of a producer |
| pan-ui #6 | pan-ui runs on invented data and has never talked to pand |

Five user-interface issues moved from `pan` to `pan-ui`, where they belong:
the ring buffer and wide gamut display, the omnibox, burst stacking, the
hero-and-outtake split view, and the training-set curation view.

Two existing issues had their scope narrowed rather than split badly: #10 is
face identity only, with duplicate detection moved to #44; #12 keeps graph
traversal and multi-channel ranking together, because they share a query
planner and splitting them would split one piece of work in half.

## 17. Ruled and closed without code: one model's view per image

goodlux ruled on 2026-09-20 that the image object holds the latest caption
only. When an image is captioned again, the new values replace the old ones on
the object, which is what pand already does.

The per-run history is not lost. Every caption run writes its own record file
naming the model and the date, and the reference to it stays in the graph. That
is sufficient, and no work follows from it.

This closes the model-pluralism decision from the 2026-09-13 spec, section 2.2,
which had asked that an assertion never overwrite a prior model's assertion.
