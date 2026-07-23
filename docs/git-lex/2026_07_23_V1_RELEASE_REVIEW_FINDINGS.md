# git-lex v1 release review — consolidated findings

**Date:** 2026-07-23
**Branch reviewed:** `w4r3z/onegraph-spike-wip` (46 commits ahead of main, 0 behind; net −2,600 lines)
**Method:** four independent fresh-context reviewers (core pipeline / command surface / serve+viz / docs), findings verified with file:line citations. Build: green, 142 tests pass, 0 fail. 11 compiler warnings.
**Status:** FINDINGS ONLY — nothing fixed yet, all sequencing and rulings are Rob's.

---

## 0. The shape of it

The one-graph core is in good condition: the diff-parsing and identity layers are
clean and well-tested, ONE_GRAPH_AS_SHIPPED was spot-verified accurate against the
code, and the viz History replay + render-ready endpoints are genuinely good. The
release blockers cluster in four places:

1. **Silent-failure paths feeding the persistent one graph** (the append-only
   system of record can be silently wrong).
2. **The new-user front door is broken** — CLI help text misattributed, README
   documents deleted commands, generated README.lex.md advertises commands that
   don't exist.
3. **The viz has two sources of truth** — the copy in the git-lex repo is a stale
   orphan; the real UI lives in kit-base/www.
4. **The only accurate doc lives in the wrong repo** — a git-lex user at v1 finds
   five "ready for implementation" design docs describing deleted machinery.

---

## A. Correctness — silent failures into the persistent graph (merge-gating)

| # | Finding | Where |
|---|---------|-------|
| A1 | `read_sidecar_at_commit` conflates git failure with "file absent": any `git show` failure returns `Vec::new()`, and the resolved-set diff then **fabricates assert/retract events** into the append-only graph | `spo_events.rs:844-853`, diff at `:1161-1189` |
| A2 | Walk-engine store ops swallow errors: final `load_from_reader` failure eprintlns but returns normal counts (sync prints success over a graph that got no events); `let _ = store.clear_graph(...)` on full rebuild; `.flatten()` skips malformed base-layer retract lines | `spo_events.rs:1246-1249`, `:1239-1243`, `:1207` |
| A3 | Stale `.md.spo`/`.cc.spo` sidecars never deleted when content empties — the `.fm.spo` path honors the remove-so-retractions-fire contract (`nquad.rs:241-248`); the md-links and jsonl extractors have no remove branch. Dead links live forever, no retract event ever exists | `extraction.rs:618-625`, `:486-488` |
| A4 | Unknown-suffix sidecars vanish from the walk with **zero drop accounting** — contradicts the BUG-4 "nothing vanishes silently" contract written 15 lines above. Ship a new extractor (gliner/haiku are already named in `SPO_EXTRACTOR_SUFFIXES`) and its history contributes nothing, silently | `spo_events.rs:1094-1096` vs `:1075-1080` |
| A5 | Two contradictory value-resolution policies live at once: sync's graph path **rejects** `@mentions` (resolve.rs), but `cmd_validate`'s SHACL path still strips `@`, slugifies, and mints `entity/<slug>` IRIs — validate passes what sync then errors on | `extraction.rs:229-243`, `:27-34` vs `nquad.rs:498` |
| A6 | Cleanup conflates "git failed" with "nothing staged" (silently skips orphan cleanup — the ghost-triple scenario Phase 3 exists to prevent); `.jsonl` deletions orphan `.cc.spo` sidecars forever (cleanup watches only `*.md`) | `spo_events.rs:285-291`, `:475-486`, `:281` |
| A7 | `sync`'s integrity check prints "graph is NOT trustworthy" then **exits 0** — scripts/hooks can't detect it | `main.rs:2204-2208` |
| A8 | Sidecar/meta writes are `.ok()` throughout — a failed write is a silent permanent history gap (committed sidecar diffs are the one graph's only event source) | `nquad.rs:245,247`, `extraction.rs:488,492,623` |
| A9 | Walk-side emitter errors discarded (`let _errs = ...`) — partial-error lines lose their error count; the now path counts the same errors | `spo_events.rs:1121` |

## B. New-user front door (release-gating)

| # | Finding | Where |
|---|---------|-------|
| B1 | **CLI help misattributed for 4 of 19 visible commands** (doc-comment blocks run into the next enum variant): `show --help` opens with query's text, `query` has an EMPTY description, `verify` is listed as "[SPIKE] experimental one graph…", `spike-onegraph` has an empty description. Confirmed in the built binary | `main.rs:79-93`, `:231-260` |
| B2 | Help's own example query **fails**: `git2:` is never prefix-injected (`add_prefixes` injects retired `git:` instead — dead vocabulary is the only git prefix injected) | `main.rs:87`, `lib.rs:327-337` |
| B3 | README documents `history-verify` (doesn't exist), omits `show`/`log`/`verify` entirely, describes sync as the deleted commit-tagged-snapshot model, claims `@mentions` work (removed/rejected), and its release-binary install path breaks `git lex serve` (only installs one binary) | `README.md:148,134-150,141,162,77-85` |
| B4 | Generated `README.lex.md` (written into **every fresh repo** by init) advertises `git lex llm list` / `llm extract` — no such subcommand — plus wrong prefix list and a lowercase-class example the extractor itself warns about | `main.rs:600-601,647,607-609` |
| B5 | Panic + backtrace (not clean error) when run outside a git repo: `show`, `sync`, `nuke`, `kit-update`, `kit-add`, `kit-remove`, `spike-onegraph` (`save`/`create`/`join` do it right) | `main.rs:902-905,1844,3013,3307,3620,3741,2212` |
| B6 | `query` vs `show`/`log` silently answer from **different stores** (fresh in-memory working-tree vs persistent store). Pre-first-sync, `show`/`log` print "(No results found)" with zero pointer to run `sync` | `main.rs:2583-2638` vs `:2381,2400` |
| B7 | `save` identity-missing error omits the actual documented fix (`agent_name:`/`agent_email:` in `.lex/repo.yml`) and assumes Claude Code | `main.rs:1281-1290` vs `:1219-1223` |
| B8 | Two live identity stores: init says repo.yml "replaces identity.yml", sync still writes identity.yml every run, README documents identity.yml as *the* identity — declare-once violation | `main.rs:857-859`, `git.rs:17`, `README.md:169` |
| B9 | `nuke` commits AND pushes to the remote without saying so in its confirmation box | `main.rs:3021-3038` vs `:3089-3105` |
| B10 | Debug/experimental commands visible on main help: `dump`, `parse`, `spike-onegraph` (while extract/validate/hook are correctly hidden, with rationale) | `main.rs:131,168,263` |
| B11 | `setup_substrate_claude`: `fs::write(...).ok()` then unconditional "written to .claude/settings.json" — false success on failed write | `main.rs:2898-2900` |
| B12 | Jargon in user-facing output: verify opens with "Part-4.5 suite", speaks SpoEvent/materialized-now with no what-to-do on most failures (check 0 is the good counter-example) | `verify.rs:75,188,240` |

## C. Stale in-code documentation (the "load-bearing lies")

| # | Finding | Where |
|---|---------|-------|
| C1 | The "STATUS: SPIKE … nothing here runs during normal save/sync" banner sits over the engine that now runs on **every sync**; runtime error still says "one-graph (SPIKE): load failed"; header calls predicates PLACEHOLDER while constants 50 lines down declare them shipped in git-lex.ttl | `spo_events.rs:877-913,1248` vs `:926-927` |
| C2 | `onegraph_event` outer doc describes emitting a standalone base fact — the implementation emits none (base layer moved to walk engine; inline comment calls the old behavior "the defect") | `spo_events.rs:933-953` vs `:999-1008` |
| C3 | `spike-onegraph` help + banner say it writes `<NamedGraph/one>` and is EXPERIMENTAL; it writes `LexHistoryGraph` and is the sanctioned full-rebuild tool | `main.rs:239,2226` vs `:2214` |
| C4 | sync comment "History and meta graphs are persistent — managed by Phase 4" sits directly above the code that deletes those graphs | `main.rs:1983-1994` |
| C5 | `onegraph_walk_engine` header says full-rebuild-only/no-incremental — contradicted by `clear_first` and the incremental contract in the same function; references two retired function names | `spo_events.rs:1028-1033,969` |
| C6 | git2_nquads module comment says `Signature/<sha>/author` (slash); shipped form is hyphen | `git2_nquads.rs:30` vs `:115` |
| C7 | `cmd_display` comment claims "RocksDB exclusive-locked by the server" — serve opens read-only everywhere now | `main.rs:1739-1742` |

## D. Viz + serve

| # | Finding | Where |
|---|---------|-------|
| D1 | **`git-lex/viz/` is a stale orphan** — server serves `.lex/www/` installed from **kit-base**'s `www/`; the two have diverged by ~984 JS diff-lines + a whole History tab. The repo copy still speaks retired `git:` vocabulary end-to-end and nothing references it. Two sources of truth; the repo copy is the dead one | `git-lex-serve.rs:59-63`, `kit.rs:679-683` |
| D2 | **Sync button 404s** — visible button POSTs `/api/sync` which doesn't exist; AND the viz server opens the store once at startup as a read-only snapshot (sparql server reopens per request; viz got neither reopen nor `/api/reload`). Only refresh path = kill + restart | kit-base `index.html:18`, `main.js:2535`; `git-lex-serve.rs:254-256` |
| D3 | On-screen instruction in the Interactive tab is wrong: says `git lex viz display "<sparql>"` — actual command is `git lex display`. `cmd_display`'s failure hint uses a third spelling (`git lex-serve viz`) | kit-base `index.html:46`, `main.js`; `main.rs:1759` |
| D4 | "Data provides the structure" migration half done: literals flattened to bare strings (JS re-derives booleans/ints in ~10 places), node labels ignore `fm:title` (percent-encoded IRI tails as labels), canonical-type picking + graph-IRI constants live client-side, History/Activity hand-roll SPARQL incl. the `rdf:reifies` join and IRI→path logic duplicating the server's | `git-lex-serve.rs:98-104,318-323`; kit-base `main.js:329-331,566-583,699-748` |
| D5 | Dead endpoints: `/api/scene` (zero callers), `/api/push` (no known caller — display uses `/api/run-and-push`). Dead JS: ~110-line `loadClassCounts` chain + `stripExt` + `focusClassInGraph`, in both copies | `git-lex-serve.rs:379-396,433-442`; both `main.js` |
| D6 | `/api/query` with missing query field silently runs a hardcoded default SELECT instead of 400 (silent-substitute); SPARQL errors return 200-with-`{"error"}` on viz routes (W3C endpoint does 400/500 right); cross-repo detection regex-matches server error **prose** | `git-lex-serve.rs:302-304,81,87,187`; kit-base `main.js:1423` |
| D7 | `viz/README.md` wrong on almost every load-bearing claim (include_str! embedding, routes in main.rs, `/ws` "echoes", nonexistent assets/ dir, never-implemented `viz:shape`/layouts) | `viz/README.md:30-71` |
| D8 | Timeline tick click = self-admitted stub (console.log + hint text); timeline strings still say "file change count"/"N files" for what is now SpoEvent counts; snapshot pill half-repurposed | kit-base `main.js:527,487,514`; `index.html:20-23` |
| D9 | Solid parts, verified: Activity page, Repo Graph (force layout, class toggles, detail cards, markdown viewer), **History replay off SpoEvents works and is impressive**; localhost security posture sound (read-only store, path-traversal handled, no CORS exposure); startup story is genuinely one command | — |

## E. Docs corpus

| # | Finding |
|---|---------|
| E1 | The only accurate reference (`2026_07_21_ONE_GRAPH_AS_SHIPPED.md`, verified) lives in **subtexture** — a git-lex user never sees it. Sole error found: `/api/store-info` is on the viz server (7878), not the sparql endpoint |
| E2 | **Five actively-misleading docs ship in git-lex/docs/** with "ready for implementation"-style statuses describing deleted machinery or the contradicted IRI scheme: `SYNC_GRAPH_AND_SQUAD_KIT_DESIGN` (worst), `DATA_ARCHITECTURE_SPEC`, `RESOLVE_STEP_DESIGN`, `MARKDOWN_TO_RDF_IDENTITY_SPEC`, `CHANNEL_AND_SERVE_DESIGN`. Second tier: June A2A/OKF specs say "spec-approved" while July docs say PAUSED/PROPOSAL — reader can't tell which governs |
| E3 | Missing docs for onboarding: (a) user-facing one-graph reference IN the git-lex repo; (b) **SPARQL 1.2 query cookbook** — the `?e rdf:reifies <<( ?s ?p ?o )>>` idioms, latest-event-wins, one-graph↔commits join (the only worked examples are inside `cmd_log`'s source); (c) verify doc (what each check means, what to do); (d) serve/viz API doc; (e) git2 vocabulary reference for query authors |
| E4 | Questions a squaddie hits that nothing answers: which door answers which question (query vs show/log — see B6); first sync of a pre-cutover store (fossil sweep documented only in a code comment); is spike-onegraph safe (banner says EXPERIMENTAL, reality: sanctioned rebuild tool); are show/log/verify final names (placeholders — only insider docs say so) |
| E5 | Trap doc: `2026_07_17_GRAPH_MODEL_AND_DOCS_RESPEC` mixes still-live rulings with build-overtaken ones (old graph-name shapes, `git:` slug, config-gated history, `lex:linksTo`) with no markers for which is which |

## F. Hygiene (non-gating)

- **11 build warnings**: one oxigraph API migration (`Query::parse`/`store.query` → `SparqlEvaluator`) across lib.rs/main.rs/shacl.rs/serve + one `unused_mut` (`spo_events.rs:1093`).
- **Dead code**: `SpikeCommit.short_sha/author/date/subject` never read in production — and their `git show` subprocess runs **once per commit per sync** for nothing (`spo_events.rs:104-114`); `SpikeEvent.op/.line` + `Rename.similarity` test-only; `encode_path` do-nothing alias; duplicated `find_git_root` (its own comment says promote-if-graduates — it graduated).
- **Duplication**: extractor-suffix knowledge hard-coded 3× with disagreeing fallback behavior; walk_md walker duplicated inline in sync_onegraph_phase (3rd copy); repo.yml `kit:` hand-parse duplicated (open FIXME); three different template-file (`__Class.md`) policies.
- **Old FIXMEs still open**: naive substring prefix injection (`lib.rs:342` — `contains("o:")` matches inside IRIs); shacl dual-parser smell (`shacl.rs:25`).
- **Test gaps (biggest first)**: `emit_spo_line_nquads` — the single shared emitter — zero tests; `onegraph_event` + `take_term` zero tests; `onegraph_walk_engine`'s ruled semantics (rename→zero events, set-dedup, base-layer materialization, incremental vs clear) zero tests; extraction.rs zero tests in file; no `tests/` integration suite exercising init→create→save→sync→query end-to-end. Hardcoded `/Users/rob/...` paths in ontology.rs tests silently self-skip elsewhere.
- Misc: `git2:` has no auto-prefix while retired `git:` is injected AND still emitted for `git/path`+`git/blobHash` (two git namespaces, unreconciled); jsonl "incremental" parsing is non-functional scaffolding; `.meta` `last_sync` written never read; mojibake bytes in a lib.rs comment header.

---

## G. Rob-decision items surfaced by the review (no recommendations attached)

1. Final names for `show` / `log` / `verify` / `spike-onegraph` (all currently placeholder-status per insider docs; naming is Rob's).
2. Disposition of the five misleading git-lex/docs/ files + June A2A/OKF "spec-approved" specs (archive/delete/mark-superseded).
3. Viz single-source direction: delete `git-lex/viz/` with kit-base/www as authority, or re-derive one from the other.
4. README "Pairs with Pool" section vs the Pan pivot.
5. Whether v1 wants a `tests/` integration suite before the squad rollout.
6. `@mention` policy end-state (A5): retire the entity-minting path from validate, or something else.
7. Sync-button fate (D2): build `/api/sync` + store reopen, or remove the button.
