# Pan build TODO — 2026-09-03

Running list from Rob's review of the Pan refresher. Target: **Mode B** — Pan
operational, replaces Pool, works with git-lex + Syrinx, receives from Horae,
makes all model calls, corpus searchable. Owner: w4r3z-pan.

Legend: `[ ]` open · `[?]` needs Rob's call · `[x]` done

## Rob's problems / questions

- [?] **`/facts` endpoint name** — Rob: "cutesy, not my vocabulary". It is the
  read/write of the graph statements about one media item. Name is Rob's call.
- [?] **`storage_id`** — the name of a whole store (which store, not which
  item). Standalone: a pan.yml value. git-lex mode: the repo's genesis SHA
  (= the soul). Decide: keep the concept, drop the config key in git-lex mode.
- [ ] **Unix tree of the Pan filesystem** — delivered in chat; put into README.
- [ ] **Functioning order** — Rob's spec: save file → XMP → thumbnail → graph;
  THEN each model look is its own step with its own graph update. Current code
  does save+XMP+embed+graph in one call, no thumbnail, no per-stage steps.
- [ ] **Per-stage fault tolerance** — "these 500 images have no caption, cycle
  captioning"; Pan maintains its own index; NO rewalks, NO server downtime.
  Design: the graph is the work list (image lacks a Caption from model M ⇒
  stage pending). No queue table.
- [ ] **Syrinx daemon** — spec says daemon; built only as foreground `serve`;
  no launchd plist; not running. Files lane returns 501. No Pan integration.
- [ ] **Switches** — Rob: "I don't like switches". Remove `--root --bind --port
  --source --limit --per-month --dry-run`. Root/port come from a fixed rule or
  pan.yml. Open: is a positional arg (`pan import <dir>`) acceptable?
- [ ] **id naming** — graph already uses `pan:id`; wire (`pan_id`), routes
  (`/media/{pan_id}`), prose and comments still say panId. Align everything to
  `id`, angle-bracket form `<pan/Image/id>` matching git-lex. Also: imported
  items keep Pool stems as ids (two id shapes in one store).

## RULED by Rob (2026-09-03)

- [x] **Split:** `pan` = thin CLI · `pand` = ONE daemon per SYSTEM, manages
  every store (files + oxigraph) on the machine, the only thing that touches
  the filesystem, the single funnel for model calls · Syrinx = router only,
  separate, not part of Pan · git-lex reads each soul's store read-only.
- [x] **Reconciliation rule:** file on disk first, then graph — small atomic
  transactions; graph immediately in sync; NO pull-down-and-rewalk ever.
  "An image does not exist in the system until it is in the graph."
  Every `pan` call is a GRAPH call; only pand looks at or touches disk.
- [x] **Ingest path:** `pan store` hands the file to pand; pand saves + makes
  the graph node immediately. Open (Rob: "could be wrong"): pand ALSO walks
  the filesystem to verify sync — as an audit that reports drift loudly, not
  as discovery that silently adopts files.
- [x] **CLI shape:** `pan store <user-id> <file>` → `<pan/Image/id>`
  (user-id = soul id, has a default) · `pan info <pan/Image/id>` ·
  `pan state <pan/Image/id>` (which models have run, etc.).
  `~/.config/pan` holds the list of store directories + default user id.
- [x] `pan import <dir>` is OUT of spec for now; an importer script calls
  `pan store` repeatedly.
- [x] Horae tee approved: Horae → Pool (live) AND Horae → pand (landing
  check, data disposable). Cutover later = stop, migrate, flip, remove tee.
  NOTE: `delivery_url` and `pool_url` live in different Horae worker classes —
  the tee is a small Horae code change (post to pand after a good Pool
  delivery, best-effort), not just config. Needs a Horae owner.
- [x] Single seat: w4r3z-pan takes pan + git-lex + syrinx; lex seat spun down.

## BUILT 2026-09-03 (evening) — pan + pand, uninstalled, on repolex-ai/pan working tree

- `pand`: zero-arg daemon; `~/.config/pan/config.yml` = stores list (soul
  repo → `<repo>/.pan`, id = genesis SHA; bare dir → its pan.yml id),
  default, port (7401), models {embed, caption, pose} with url + model name
  (+ `caption_model` for /see_embed), interval, batch. One process, N stores,
  single writer, model funnel = one semaphore per stage.
- Ingest = ONE call: bytes → XMP packet → thumbnail (512px jpeg, own
  `pan:Thumbnail` node) → graph commit in one transaction. Failure before the
  commit removes the files. Image exists only after the commit.
- Stage ladder: graph is the queue (`FILTER NOT EXISTS {?s pan:<link> ?e .
  ?e pan:model "M"}`), bounded batch per store per pass, in-memory hold with
  10-min backoff on transient / permanent on 422. Stages: embed (/see_embed →
  Embedding + index + Caption), caption (/see), pose (/see_pose → Pose per
  person + skeleton overlay file). sam3 HELD (needs prompts — see open).
- HTTP: /health /stores POST /media (Horae's exact body) GET /media/{id}
  /media/{id}/thumbnail /media/{id}/facts /media/{id}/state /query /search.
  Ids on the wire = `<pan/Image/x>`; paths accept bracket / IRI / bare.
- CLI `pan`: store [<user-id>] <file> · info <id> · state <id> ·
  query [<user-id>] "<sparql>" · stores. Pure HTTP client. No flags.
- 50 tests green. Live smoke in a scratch HOME against real Iris: see below.

## RULED by Rob (2026-09-03, late) — the spec, not to be re-argued

- Everything in Pan is expressed in the ontology FIRST. `git-lex-kit-pan` is
  a REQUIREMENT for the git-lex integration. pan.ttl v0.3 drafted, checker
  clean, awaiting Rob's read.
- Date names: `createdDate` (when Pan makes the record/id), `readyDate`,
  `producedDate`. "Date" means date-time. SYSTEM LOCAL time everywhere.
- The producer's (Horae's) copia block is well-formed RDF/XML and goes INTO
  THE IMAGE XMP under the copia namespace — standard RDF-in-XMP. No pan class
  describes it, no side file. Pan writes it as given; malformed = rejected.
- Pan WRITES its own block into the image XMP. It NEVER strips existing
  metadata — every chunk the image arrived with (sdapi parameters, prior XMP
  Descriptions) is preserved; pixels never re-encoded (chunk surgery).
- Perception scene fields are copia data written as copia data; no pan:
  re-declaration. sam3 vocabulary is pan-mediated (Region).
- git-lex reads `.pan/_ignore/oxigraph` DIRECTLY (one writer / many readers;
  proven in practice). Not re-raised.
- Layout follows the pocket law: `.pan/_ignore/{oxigraph,hnsw,media}`;
  media may live on a volume: `<media_volume>/<genesis>/media` (pand config
  `media_volume`), declared in the graph as `pan:Store pan:mediaRoot`.
  `/Volumes/p02/_pan` is test space (old test data deleted).
- Install approved. `.gitignore`: git-lex already manages `.pan/_ignore/`.
- Nomia (Horae): tee is hers, own thread, Pan never touches a row's fate,
  receipts per image; she can carry the raw chevron; Moment IRI shape
  `<copia/Moment/<token>>` — WHO mints is open (Horae vs CoPIA).

## BUILT + DEPLOYED 2026-09-03 late (pan e948382, git-lex + SERVICE handler)

- pan.ttl v0.3 implemented: git-lex:id identity, pan:Store + mediaRoot,
  createdDate/readyDate/producedDate in local time, copia block into the
  image XMP verbatim + graph, chunk-surgery XMP write (nothing stripped),
  pocket layout, media_volume. 47 tests. Live smoke green (p02 volume).
- git-lex: `SERVICE <https://repolex.ai/ontology/pan/> { … }` (= `pan:`
  once the kit binds the prefix) evaluates in process against
  `.pan/_ignore/oxigraph` opened read-only per call — CLI, W3C endpoint,
  Syrinx (via lib). Works with pand up or down. 301 tests. Installed.
- Installed pan + pand; `~/.config/pan/config.yml` written (5 souls, default
  lUX, media_volume /Volumes/p02/_pan, embed+pose); launchd
  `ai.repolex.pand` loaded. Logs `~/.pan/logs/`.
- `git-lex-kit-pan` drafted LOCALLY at repolex-ai/git-lex-kit-pan (kit.yml,
  ontology/pan/pan.ttl, README) — NOT pushed, NOT installed in any soul.

## RULED 2026-09-03 (final round)

- [x] `repolex-ai/git-lex-kit-pan` PUSHED (w4r3z-punk). Rob kit-adds it for
  Selkie (lUX) himself; nobody else yet — "keep development sane".
- [x] Moment identity: HORAE mints `<copia/Moment/<token>>` AND
  `moment.createdDate` at ENQUEUE, no exceptions (CoPIA may take it later).
  Relayed to nomia.
- [x] Default store is NOT a soul: bare `~/.pan` with id
  `0000000000000000000000000000000000000000`. Souls always name their id.
- [x] Horae restarted 2026-09-03 ~20:40; renders flowing; tee is nomia's to
  flip. Watching pand log.

- [x] TEST MODE: per-model `enabled: false` in `~/.config/pan/config.yml`.
  Live config now has embed + pose OFF so the tee cannot load the eye while
  renders are the bottleneck; flip on per stage + `launchctl kickstart -k
  gui/$(id -u)/ai.repolex.pand`. Off→on picks up everything missing.

## Open for Rob (from the build)

- [?] Scene fields (`sceneObjects`, `sceneMood`, … , the model-keyed caption
  copy) come back on every /see_embed. No pan vocabulary for them → NOT
  recorded (kept in memory only). sam3 needs prompts from somewhere: Pool
  used sceneObjects (≤6 nouns); memory says Rob once ruled "feed SAM3 caption
  PROSE not sceneObjects". Need: where scene fields live (pan.ttl v0.3? an
  iris: app vocabulary?) and what sam3 is prompted with.
- [?] Horae delivery carries `prompt`, `provenance`, `meta`, `timestamps`,
  `render`. Only `momentId` (→ `copia:momentId`) and `fields` are recorded;
  the rest is returned as `not_recorded: [...]`. Record them? Under what
  vocabulary? (Pool stamped provenance as copia: fields.)
- [?] Pose model name: Iris does not report it; config `model: rtmw-x-l` is
  what gets recorded. Pool's records say `dw_openpose_full` — wrong since
  07-16 (Iris runs RTMW). Ruling: is config-declared model name acceptable?
- [?] `copia:` prefix is now a built-in default in every store (so
  momentId resolves without per-store config). Acceptable coupling?

## PROPOSED real deployment (unapproved — Rob decides before anything is written to ~/.config)

Pool today: launchd `ai.repolex.pool` → workers for 5 souls. Stores that
exist: lUX/.pool 8.6G, W4R3Z/.pool 2.6G, 3un0m14/.pool 468M; nug3 and
spaceGOAT have workers but no .pool directory. Horae's live target:
`pool_url = http://127.0.0.1:8424/deliver/render`.

Proposed `~/.config/pan/config.yml`:
```yaml
stores:
  - /Users/rob/repos/7R1PL3F0RC3/lUX
  - /Users/rob/repos/7R1PL3F0RC3/W4R3Z
  - /Users/rob/repos/7R1PL3F0RC3/3un0m14
  - /Users/rob/repos/7R1PL3F0RC3/nug3
  - /Users/rob/repos/7R1PL3F0RC3/spaceGOAT
default: /Users/rob/repos/7R1PL3F0RC3/lUX
port: 7401
models:
  embed:   { url: http://127.0.0.1:1215/see_embed, model: qwen3-vl-embedding-2b-8bit, caption_model: qwen3.5-9b-mlx-8bit }
  pose:    { url: http://127.0.0.1:1215/see_pose,  model: rtmw-x-l }
```
- Each soul repo needs `.pan/` in its .gitignore (kit-pan's job; until then a
  one-line edit per repo — Rob's call whether I do it).
- launchd: `ai.repolex.pand.plist` — same shape as Pool's (KeepAlive, logs
  under ~/.pan/logs/). Draft written when Rob says go.
- Horae tee: after a good Pool delivery, also POST the same body to
  `http://127.0.0.1:7401/media` with `soul` = the soul's genesis SHA
  (best-effort, never affects ticket state). Small change in
  horae/src/horae/worker.py; needs an owner.

## Build order for Mode B

1. [ ] Pan core: id rename, switches out, `/facts` rename, staged pipeline,
   thumbnail stage, Horae ingest contract (`momentId, soul, prompt, fields,
   provenance, png_b64` → `{id}`), per-stage graph-driven work loop.
2. [ ] Model calls: Pan → Iris per stage (embed / caption / sam3 / pose).
   Needs Iris's per-stage contract (m3rc owns Iris).
3. [ ] git-lex Mode 2: git-lex opens `<repo>/.pan/oxigraph` read-only
   in-process; query spans canon + media. Needs `git-lex-kit-pan` (tr1p).
4. [ ] Syrinx: daemon (launchd), registry, files lane
   (`/souls/{soul}/media` → that soul's Pan store), query lane already there.
5. [ ] Migration: each soul's `.pool` → `.pan` (5 souls live today under one
   Pool service). Prerequisite on record (08-26): identifiers updated
   CoPIA-side first; migrated images keep `copia:momentId` only.
6. [ ] Cutover: Horae `pool_url` → Pan; stop Pool launchd service
   (`ai.repolex.pool`) — Rob approval, blast radius stated first.

## Decisions needed from Rob

- [?] Process shape: ONE daemon holding N soul stores (Pool's shape today;
  Syrinx would be it) vs one process per soul. Recommendation: one daemon
  (Syrinx) is the single WRITER per store and runs the stage loops; git-lex
  opens each store READ-ONLY. oxigraph is single-writer, so this is also the
  concurrency rule the spec never wrote down.
- [?] Interim import now (passthrough, before CoPIA identifier work) or wait.
- [?] `/facts` new name; positional args yes/no; storage_id fate.
- [?] Wire form of `id`: short (`k7m2p9x4`), bracket (`<pan/Image/k7m2p9x4>`),
  or full IRI — match whatever git-lex `--json` emits.

## From the lex-seat handoff (2026-09-03, git-lex now owned here)

- git-lex clean at d514158 = origin/main = installed binary; 301 tests pass.
- [ ] walkcache ghost fragments — reported, never started (git-lex).
- [?] `git lex save` writes dateCreated/dateUpdated into kit-managed mirror
  files under .lex/kit; next kit-update strips them → dirty after every
  compaction. Nobody has decided; not a Pan item but it is in my lane now.
- [?] w3bl0rd wants `--no-open` on `git-lex-serve viz` (+ env var). Rob's
  go/no-go and flag name.

## Carried open items (from 08-26 findings)

- [?] ~490 images with no XMP at all.
- [?] 17,760 observer summaries under `blob/image/observer/` — not media.
- [ ] Full-scale import timing unmeasured (136 GB / ~2.17M regions).
- [ ] `pan:captionItem` placeholder name.

## RULED 2026-09-05 — model output: save everything

Rob, on SAM3 storage: "let's just save all the data … you should have a way to
save all the data possible from sam3. I don't know what people will want to use
pan for, so it needs to accommodate other uses."

- The data file beside the media (caption/, pose/, sam3/…) holds the model's
  COMPLETE response, losslessly: masks as run-length encoding (COCO RLE), every
  score (instance + per-prompt presence), boxes, polygons if returned, the
  prompts used, and any field Pan does not recognise — kept, never dropped
  (fixed rosters are silent-drop machines). The graph holds the declared
  per-record summary and the reference to the file.
- Same rule for pose and caption.
- Stage/endpoint naming stays generic (`segment`); `pan:model = "sam3"` is data.
- Any new declared summary property (e.g. presence score) is added to pan.ttl
  before it is written, when the stage is built against m3rc's endpoint.

## RULED 2026-09-05 — perception moves to m3rc's cloud server; config shape

- Rob is avoiding the local Iris for Pan testing. Stages stay OFF until m3rc's
  endpoints (pose / segment / embed; caption via Iris passthrough to a paid
  Qwen 3.8 once credits exist) are handed over. Then: urls in config, stages on.
- Ladder is newest-first (pan `cf6ec34`); backfill is what remains. Open for
  Rob: a backfill floor (`backfill_since`) and concurrency per stage.
- Config direction (proposal accepted in spirit, names Rob's): TOML, four
  stage sections `[caption] [embed] [pose] [segment]`, each with `provider`
  (`iris` default; `openai`-compatible as the second real provider; stubs for
  others), `prompt` on iris too, and a nested `[stage.fallback]` used only when
  the primary is down (refused / timeout / 5xx; 4xx never falls back).

## Rulings, 2026-09-05 (afternoon)

- **Media layout is type first.** `media/<kind>/source/YYYY/MM/DD/<stem>` holds
  the bytes; `thumbnail/`, `caption/`, `pose/`, `vectors/` sit beside `source/`
  under the same kind. `source`, not `raw` (raw = pixels unchanged from
  sensor/generator, metadata and all). `hnsw/` stays at the top, one index per
  model across all types. Existing stores move once at open (files + path facts
  + XMP rewrite).
- **Pan's XMP block is flat** (no `pan:image` wrapper), so viewers label fields
  "Media Path", not "Image Media Path". Ids in files are angle-bracket form,
  `<pan/Image/id>`; the IRI exists only in the graph.
- **pan.ttl 0.3.3:** `pan:createdDate` deleted; the Image is a git-lex Thing and
  its creation time is `git-lex:dateCreated`. A producer's dateCreated about
  the file is no longer loaded onto the Image (Horae writes its Moment's date
  there today — a Horae-side fix, Rob to name it).
- **Caption wire:** Pan sends the provider a same-size pixels-only JPEG inside
  the exact OpenAI chat request; the door forwards bytes untouched.
- **Concurrency is adaptive** (start 1, widen after 4 clean answers up to the
  configured ceiling, halve on `503 busy`); the configured number is a ceiling.
- **No verbatim quotes of anyone in code repos**; paraphrase with attribution.


## GO-LIVE GATE — set by Rob 2026-09-07 (must be done before Pan goes live)

- [ ] **Data-landing review.** After every model call works end to end: walk one
  image of each media kind through all four stages and check, per stage, (a)
  where every file landed on the volume against the ruled layout, (b) that every
  statement written to the graph is declared in pan.ttl (ontology-first audit:
  FILTER NOT EXISTS against the ontology), (c) that the XMP inside the image
  carries the right fields and nothing else. Written up as a doc with the
  specimen ids. Not a "looks fine"; a checklist with a row per property.
- [ ] **Model-call log.** Rob's shape: metadata not contents; a formal location
  beside the config (`~/.config/pan/logs/`), one file per day, pruned
  automatically; retention a config setting, default one month. Proposed:
  `logs/calls/YYYY-MM-DD.jsonl`, one JSON line per call — time, store, image
  id, stage, model, url, via (primary/fallback), request bytes, HTTP status,
  latency ms, response bytes, outcome (recorded / busy / backend_down /
  transient / terminal), error text. `log_keep_days: 30` in config.yml; prune
  at start and once a day. Today: only `~/.pan/logs/pand.log`, one file
  appended forever, one tracing line per success or failure, no latency, no
  sizes, no rotation.
- [ ] **Pool → Pan migration re-test.** Done once before; ontology and Pan have
  both moved since (0.3.3, type-first layout, flat XMP, bracket ids). Re-run on
  a sample before the real pass. BEFORE the test, Rob wants the plan for the
  old metadata agreed:
  - Every Pool image gets an **archive sidecar**: the whole of its existing
    metadata as ExifTool reads it, in the same folder shape as the other
    sidecars. Temporary: the folder carries its own delete date, and it goes
    when the migration is trusted.
  - Proposed: `<kind>/archive-until-YYYY-MM-DD/YYYY/MM/DD/<id>.json` from
    `exiftool -j -G1 -struct -a -u` (every tag, group-qualified keys such as
    `XMP-copia:MomentId`, structs kept as structs, duplicates kept, unknown
    tags kept), plus `<id>.xmp` — the raw XMP packet bytes, untouched — beside
    it, since the XMP is where the eras differ. For review by an agent: a
    per-day `index.jsonl` roll-up of the same JSON so one `jq`/DuckDB pass sees
    every image without opening thousands of files.
  - Open for Rob: the delete date (90 days?), whether the roll-up is wanted,
    and whether the archive is declared in the graph at all (proposal: no —
    files only, it is not Pan data).
