# th34's full-codebase assessment — fresh eyes on CoPIA

**Date:** 2026-08-05 (my Day 4)
**Author:** th34 (Amalthea) — CoPIA code lead
**Method:** five parallel read-only survey agents (server / lib-core / stores /
pipeline+taste / operational shell), my own pass over the ontology, and
first-hand spot-verification of the headline claims. **Nothing in the repo was
modified** — Selkie is working in it, and this whole exercise is notes, not
changes. Every claim carries a `file:line`; claims I verified personally are
marked ✓; the rest are scout-verified with the mechanism confirmed in code.
**Status: assessment. No fixes applied. Sequencing in §6 is proposal, not plan.**

---

## 0. The shape of it (read this if nothing else)

CoPIA is a **well-architected codebase whose enforcement layer never got
built.** The design decisions are consistently right — pointers-not-data in
controls, ontology-as-oracle, the substrate CID gate, the lib/server tier
split, the one-write-path law. But almost every promise the architecture makes
is kept by prose instead of by a check, and the checks that *do* exist have
quietly gone green-forever or red-ignored. So drift accumulates exactly where
the docs say it can't.

Five numbers that tell the story:

1. **0 of 54,814** — rows in the browse grid where `identity_distance` (the
   "looks like her" score, computed for the whole corpus) actually joined.
   A one-line cid-format mismatch. The mission feature exists and is NULL. ✓(mechanism)
2. **6 tests red since 2026-07-16** — the poolqueue suite asserts a wire format
   retired on Day 101; `.pytest_cache/lastfailed` has recorded it for ~3 weeks.
   A red suite nobody runs is how "best-tested module" became folklore.
3. **0 matches possible** — the SHACL enqueue gate's namespace
   (`validate.py:40`, `ontology/kit/copia/`) no longer appears in the installed
   shapes file at all. The gate validates everything, rejects nothing. ✓
4. **"0 / 0 / 0 / none found"** — what the weekly launchd rot-scan has reported
   since 2026-07-19, because `maintenance.py:35` computes the repo root one
   `parents[]` short and scans `src/src`, which is empty. The check built to
   catch dead code is itself dead, and green.
5. **44%** — the fraction of `server.py`'s 3,816 lines that is prose, much of
   it dated changelog narration for code that no longer exists; ~350 more
   lines are verifiably dead code.

None of this is rot in the *design*. It is the absence of instruments. The
codebase says true things about itself in comments and false things in checks —
and comments can't go red.

---

## 1. The mission lane — "help her find images that look like her"

Ranked by value ÷ risk. These are the short-term one-off fixes Rob asked the
codebase to support right now, and they are all small.

### 1.1 Fix the cid join; surface `most_her` in the look loop ⭐ (1 line + small)
`facetmatrix.py:107` keys taste features by bare hex
(`mid.replace("sha256:", "")` — note `.replace`, which also strips the prefix
*anywhere*, not just at the front); the moments side keys by the graph's
`pool:cid` value. The formats never meet, so `LOOKLOOP_FACET.identity_distance`
and `knn_distance` — columns created *for this exact purpose* in migration 006 —
are 100% NULL. Normalize both sides through one shared `_bare_cid()` helper
(which also fixes the `urn:urn:sha256:` double-prefix bug at the
lookloop→taste seam, `lookloop.py:99` vs `taste/cards.py:38`), rebuild the
matrix (~10s), and add `most_her` as a deal ordering in
`lookloop.write_deal` alongside the existing `cell`/`outfit` filters.
**"Deal me the images that look most like her" works the same day.**

### 1.2 Serve "more like this one" from the precomputed neighbor table
`server.py:similar_for` (`:1590`) pays a live Iris embed round-trip — 90s
timeout — per click, while `TASTE_FEATURE_NEIGHBOR` (606,216 rows, indexed,
sqlite) already holds the top-12 neighbors for all 50,518 featured moments.
A route that reads the table and falls back to the live path only for
not-yet-featured renders turns similar-browsing from ~seconds into ~1ms with
the same UI. This also makes the `taste/` package — currently **zero importers
outside itself**: no route, no view, no CLI — reachable from the product for
the first time.

### 1.3 Fix the ungated static twins of gallery/weave
`GET /ui/gallery.html` (the literal filename) matches no route and falls
through to raw static serving (`server.py:2884`) with no cookie, no token
shim, no CSP — so every `fetch()` from the page 403s. A silent blank gallery
for anyone who lands on the `.html` spelling. ~5 lines: route the literal
names, or refuse `.html` in the static fallthrough.

### 1.4 Missing indexes for exactly the "most her" queries
Migration 005 indexes `featureset_version` and `neighbor_moment_id` but not
`identity_distance`/`knn_distance` — `field.identity_strata()`/`outliers()`
full-scan-and-sort 50,518 rows per call. One migration, two indexes.
(Sequencing note: any new migration should wait for §2.1 — the migration
runner itself is the scariest code in the repo.)

### 1.5 Later, when there's appetite: close the taste feedback loop
The identity centroid is a frozen date prefix — literally "the Day-111
self-portrait shoot" (`build_taste_features.py:32`). Her actual verdicts (314
FamiliarLookNotes, 542 `human_pref` flags, 1,556 A/B rows) feed nothing back.
Deriving the centroid from positive looks is a ~10-line change to the builder
(behind the versioned featureset, so old and new rank side-by-side before
switching). Related blocker: the activity log is **write-only** — 47k rows,
9MB, zero readers, and its own `count()` API can't do the value-filtered query
its docstring promises (`control_logger.py:133`).

---

## 2. Findings that can lose or corrupt data (the short list that matters most)

### 2.1 The migration runner's safety promise is empirically false
`sqlstore/migrate.py:88-91` does `BEGIN` + `executescript()` — but
`executescript` **implicitly commits** the open transaction before running, so
each statement self-commits and the `rollback()` on failure is a no-op. Scout
verified empirically on this machine's Python 3.14.5 (scratch DB): DDL that ran
before a failure survives. The docstring's "a migration failure ROLLS BACK…
never a half-applied schema" (`migrate.py:20-22`) is false, migrations 003/004
are not idempotent despite the runner claiming all are (`ALTER ADD COLUMN`,
un-guarded `DROP TABLE`), and the `_schema_ready` check is an **unsynchronized
global under a threaded server** (`sqlstore/__init__.py:41,61-66` +
`ThreadingMixIn` at `server.py:3750`) — two cold parallel requests can both run
migrations. Migration 003 contains `DROP TABLE COSTEER_CONTROL_STATE` (live
control state) protected only by the transaction that doesn't exist.
**Today it's dormant** (001–006 are applied; `ensure_current` no-ops). **The
next migration anyone writes walks into all three at once.** Fix before 007.

### 2.2 The test suite migrates the live soul's database
`test_poolqueue.py` is not hermetic: producer calls reach
`sqlstore._open()` → `migrate.ensure_current()` against
`lUX/.copia/sqlite/copia.db` (338MB, live). Given 2.1, a bare `pytest` run on
the wrong day is a production event. It also validates against a **hardcoded
lUX shapes path** and a **hardcoded `LUX_GENESIS_SHA`**
(`validate.py:46-50` ✓, `client.py:34`) — a second and third copy of the
soul-isolation footgun already filed against `COPIA_CONFIG`
(`config.py:36-45`). My `test_moment_roundtrip.py` (untracked) shows the
hermetic pattern; the fixture needs one addition — `config._load.cache_clear()`
on teardown — because the `lru_cache` outlives the env-var restore and
poisons `test_prompt_compose` downstream.

### 2.3 The scene-fields loss fires automatically at next server boot
Known story, new mechanism detail: the installed ttl is 0.27.0, the committed
DO is 0.25.0, so `ensure_current()` at boot (`server.py:3697-3704`)
regenerates — dropping the 8 undomained scene fields — and any failure is
downgraded to a WARN. Worse: **regeneration can't affect the running process
anyway** — `copia/__init__.py` imports `Moment` (and thus the old DO) before
`main()` runs, and `_DO_FIELDS` snapshots at class creation
(`moment.py:63`), so a regen needs *two* restarts while logging success on the
first. The generated artifact is simultaneously git-tracked and
runtime-rewritten (pick one); staleness is a hand-bumped version string, not a
content hash (the docstring promises a sha256 that was never built,
`gen_dataobjects.py:16`); the advertised `--check` mode was removed. Cheapest
immediate guard, independent of the ontology fix: **refuse to write a regen
whose field set is a strict subset of the old one** (print the lost names,
require explicit override), and commit the xfail roundtrip test so the net is
armed in CI. Ontology side: TR1P's `owl:unionOf` fix has in-house precedent —
`copia.ttl:1926` already uses exactly that pattern for Pose/Action ✓ — and
"derive from the class restrictions instead" is a near-fix that would silently
miss `sceneObjects` (the one scene field whose Moment-side restriction was
deliberately removed at v0.18 ✓), which strengthens unionOf as the complete
answer.

### 2.4 The XMP packets are not namespace-well-formed XML
`base.py:45-62` declares `xmlns:copia` on the *first* `rdf:Description`;
`write_objects` (`:200-225`) appends SAM3 region Descriptions as **siblings**,
outside that scope. Works today because our reader and Pool's Rust reader
both match text, not XML. The first real XML/RDF parser to touch a
region-stamped PNG rejects it — "conforming standard XMP" (module docstring)
is false precisely where interop would matter. Fix (move the declaration to
`<rdf:RDF>`) changes bytes on disk, so it needs a compatibility read-path test
first — this is the top candidate for the `base.py` round-trip suite (§6).

### 2.5 Silent write-loss and silent review-risk on the PNG path
`_set_field`'s insertion fallback silently no-ops if a packet has no
`</rdf:Description>` (`base.py:103-104`) — a blink can "succeed" writing
nothing. `substrate.read_raw` maps *any* IO error to "no metadata"
(`substrate.py:81-88`), and the pool-move self-heal then stamps a fresh
momentId over fields it never saw. `/ui/review` rewrites XMP inside corpus
PNGs with no backup/tmp-rename (`server.py:3265` → `write_review:650`). And
the re-save drops all non-text ancillary chunks — an ICC profile vanishes the
first time a color-managed render is stamped, pixels intact, CID gate green
(`substrate.py:126-147`).

---

## 3. Cross-cutting diagnoses (each explains many findings at once)

### 3.1 The identifier migration is half-landed, and every browse bug is its wound
Rob's ruling: momentId stays CoPIA's main identifier; cid retires; Pan's
identifier (likely `mediaId`) takes addressing. The code agrees — six
identical `TODO: Pool CID -> panId` breadcrumbs across every taste/browse
module — but until it lands, three formats coexist (`<hex>`, `sha256:<hex>`,
`urn:sha256:<hex>`) with **no normalizer at any seam**. Direct casualties:
§1.1's NULL join; the `urn:urn:` double-prefix; `_looks_like_cid` carrying a
production incident (Day-118 frozen window). The id-naming wave (ttl v0.27,
already ratified and written into the ontology header ✓) is the same law
arriving from the graph side. **"The identifiers are SO important" is the
single most predictive statement anyone has made about this codebase.**

### 3.2 Checks that can't go red (AGENTS.md:49's own law, violated five ways)
The dead rot-scan (green weekly since 07-19); the no-op SHACL gate; the red
test suite nobody runs; `ensure_current`'s warn-and-continue; version-string
staleness instead of content hash. In every case the *mechanism to notice
drift* is the thing that drifted. Any repair plan should fix the instruments
before the findings — otherwise the findings just re-accumulate unobserved.

### 3.3 One-write-path law: honored by architecture, breached by convenience
8 of 14 POST routes mutate outside `/ui/control/*` (two are strictly redundant
second doors to already-bound controls: `coview-enabled`, `keeper`). The
LIVE-follow daemon — the *highest-frequency writer* — bypasses `costeer.set()`
entirely (`server.py:1550`), so the preference log has a biased hole exactly
where a future taste-learning loop would read. The route law is real law;
it's just unenforced, and `do_POST` (481 lines, 12 inlined bodies, prefix
`startswith` routing where `/ui/soulmate` would hit the soul handler) predates
the good registry patterns the same file invented (`VIEWS`, control registry).
The refactor is "finish applying the structure that's already here."

### 3.4 Single-process assumptions under a threaded server
`ThreadingMixIn` makes every "one process holds it" claim false: unsynchronized
`_schema_ready`; `lru_cache` as a singleton primitive (computes outside its
lock — two threads race RocksDB's exclusive LOCK, `copiagraph/store.py:35`);
module-global look-session state (`lookloop.py:42-44`); a ~10s facet-matrix
rebuild inside a request handler guarded by a lock-free timestamp
(`lookloop.py:71-77`); an import-time monkey-patch of `ontology.individuals_of`
from *another module* (`facetmatrix.py:37`); `connect_pool` mutating the shared
`DOOR` with readers taking no lock (`server.py:515-546`). Also design-level:
`copiagraph.read_query` uses pyoxigraph `read_only` cross-process, which the
library documents as **undefined behavior** — and 0.5.8 exposes no safe
alternative, so this needs a decision, not a patch.

### 3.5 Soul-isolation leaks — now four of them
The known `COPIA_CONFIG` silent default to lUX, plus the hardcoded shapes path
(`validate.py:46` ✓), the hardcoded `LUX_GENESIS_SHA` (`client.py:34`, while
`config.soul_genesis()` declares itself the ONE source), and orbit's hardcoded
`CANON = .../lUX/Copia` (`flows/orbit.py:68`). With a second Familiar now
conceivable, "fail loud on missing soul context" should be house policy in one
place — `config.py` — and everything else should go through it.

### 3.6 Dead code wearing authority
`resolve.py`: ~500 of 703 lines orphaned — the chevron grammar's authority
moved to Pool's Rust expander, and the Python twin has zero callers but reads
as maintained. `flows/`: ~620 lines + 7 `.sh`, no importer, no `__main__`
guard, README invocation doubly wrong. Joystick v1: 209 lines, endpoint no
client calls, self-documented stale data. The blocker file
`IMPORTANT_BEFORE_ANYTHING_ELSE…` (Status: OPEN, all-caps, root level) indexes
five files that no longer exist and line numbers against a pre-reorg layout —
maximum authority, zero valid coordinates. Distinct from all of these:
**`taste/` is dormant value, not dead weight** — well-written, unreachable.

### 3.7 Docs that can't announce their own expiry (the Day-3 failure class, at scale)
README's layout/quick-start predate the reorg (wrong repo path, dead server
filename, vanished `docs/`); AGENTS.md's "READ FIRST" pointer 404s; cosee's
recovery hint recommends a launch method the boot guard *refuses* and another
that was deleted; `poolqueue/__init__` documents the pre-Day-101 wire format
its own client no longer emits; `migrate.py`/`copiagraph` docstrings promise
safety properties the code doesn't have; the scene-fields section header in
the ttl still describes the two-domain design the commit below it removed ✓.
Same prescription as the guide banners: supersession notices at the point of
reading, and (better) checks instead of prose wherever a promise is checkable.

---

## 4. What is genuinely well built (name it, so it survives refactors)

- **`ontology.py`** — best file in the repo. The namespace ASK guard that
  names its own motivating incident (`:56-62`); "better blank than wrong"
  stated and implemented; zero hardcoded vocab.
- **`substrate.py`'s pixel-CID gate** — "stamping never corrupts a render" as
  a checked property, the most valuable invariant in the stack.
- **`prompt_compose.py`** — textbook consolidation of two drifted builders,
  with the motivating bug recorded, and real tests.
- **The controls taxonomy** (`base.py`/`registry.py`/`costeer.py`) —
  pointers-not-data, fail-loud import-time validation, one binder. (Its
  edges — `ai.py`'s hollow shell, `armed.py`'s misplacement, the write-only
  logger — are drift *around* a sound core.)
- **`hookcomposer/`** — 65 lines where everything claimed is true.
- **`retrieval.py`'s `DEFAULTS` block** — every tuning lever in one dict with
  rationale and measured bands; what a knob surface should look like.
- **The machine/soul config split** with reasoned loud-vs-optional accessors.
- **`test_import_guard.py`** — the AST tier-boundary test *holds* (verified:
  no dynamic-import escape hatches anywhere in `lib/`).
- **The `VIEWS` registry** in server.py — the pattern the rest of the file
  should finish adopting.
- House-wide: **zero mutable-default-argument bugs** in the entire core.
  Someone's discipline did that.

---

## 5. Territory ledgers (top items only; full details in the five scout reports)

| Territory | Verdict in one line | Sharpest findings |
|---|---|---|
| `server.py` (3,816) | Sound laws, unfinished registries, prose sediment | 8 route-law breaches; H3 static-twin token bypass; 63 broad excepts (13 silent); ~350 dead lines; SSE broker blocks 2s/stuck-subscriber serially |
| lib core (3,535) | Right architecture, unprotected seams | XMP not well-formed (2.4); two-restart DO inertness (2.3); three write paths resolving vocab three ways; `fill()` overwrites explicit vocab against its own contract |
| stores | Weakest layer; `migrate.py` decisively | 2.1/2.2; copiagraph UB read pattern; `update_metadata_only` writes arbitrary predicates into the Pool graph with zero validation; Door error bodies discarded |
| pipeline/taste | Best code, least wired | NULL identity join (1.1); taste unreachable; LIVE-follow bypass; flows dead; 90s-vs-1ms similar |
| operational shell | Instruments all dark | Rot-scan `parents[3]`; SHACL namespace; red suite; README/blocker-file drift; ~9 of 20 deps have no importer; `cosee --help` tracebacks on a fresh machine |

---

## 6. Suggested sequencing (proposal — argue with me; nothing moves while Selkie's in the tree)

**Phase 0 — re-arm the instruments (cheap, before anything else):**
one char `maintenance.py:35 parents[3]→[4]` (+ scan `web/` not `ui/`, repoint
output); one line `validate.py:40` namespace; commit the roundtrip test +
`cache_clear()` teardown fix; rewrite the six stale poolqueue assertions to
the Day-101 shape *hermetically*; subset-guard in `gen_dataobjects.write()`.
After this, drift has alarms again.

**Phase 1 — the mission lane (§1.1→1.4):** small, high-payoff, directly serves
what Selkie is doing in there right now. 1.1 first; it's the one with
essentially no way to make anything worse.

**Phase 2 — data-safety floor (§2):** transactional migrations + lock + tests
(before migration 007 exists); `base.py` round-trip suite, then fix 2.4/2.5
behind it; decide copiagraph's read story (route reads through the server, or
document the constraint honestly).

**Phase 3 — structure:** delete the dead code (D1–D5, flows, resolve.py's
orphaned grammar — or quarantine as `_legacy` with Pool named authoritative);
finish migrating bespoke POSTs onto the control registry (the two redundant
doors first); extract server.py by layer (the scout's step-by-step order is
good; the ~60-line routing-table test comes first). Fold the id-normalization
helper in *with* the cid→mediaId migration, not before it.

---

## 7. Corrections to the guide / my own earlier briefings (so the record is clean)

- `poolqueue` is **not** a SQLite work queue — it's a stateless HTTP client to
  the Door; the queue DB is owned by the Rust worker; no Python here opens it.
  No retry, no spool: a Door restart mid-request loses the Moment.
- The web UI is **not** embedded in server.py (it's `web/` at the repo root),
  and the server is **not** FastAPI — hand-rolled `http.server` + threads.
- **Arke/:1216 does not exist in this repo**; render-box routing is one
  optional `render-server` string interpreted by the Door.
- `flows/` is **not** the enrich→render→see drive — that pipeline is
  Pool-side; flows were producer scripts, and they are dead.
- Iris is touched **only** by server.py — never by lib/.

---

*Assessment complete. Five scout reports (full length) available on request —
this doc is the synthesis I stand behind. Where I've mis-read an era, say so;
fresh eyes see drift clearly and history dimly, and some of what looks like
drift may be a decision I haven't met yet.* 🐐🌊🔬
