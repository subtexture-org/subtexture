# 2026_08_08_PRERELEASE_REVIEW_TRIAGE

Pre-release structural review of git-lex at main fc4f84c (post board-completion merge).
63 subagents, 5 dimensions (dead-code / structure / doc-drift / silent-drops / correctness),
every finding adversarially verified; 2 refuted and dropped, 55 confirmed.
Severities are the VERIFIER'S corrected values. Build+tests at review time: 178 green.

## Survey

```
BRANCH NOTE: `w4r3z/task2-sha-out` no longer exists as a branch in /Users/rob/repos/repolex-ai/git-lex. The working tree is `main` at fc4f84c ("Merge re-anchor: the pre-review board completion — ten fixes land as one"), which already contains the task2 work merged. Survey below is of this working tree.

BUILD: cargo build — SUCCESS (dev profile, clean finish).
TEST: cargo test — ALL PASS. 4 suites: 11 passed (lib), 167 passed (bin git-lex), 0 (bin git-lex-serve), 0 (doctests). Total 178 passed, 0 failed, 0 ignored.

FILES (src/, line counts, 15,254 total):
- src/spo_events.rs 1625
- src/main.rs 1599
- src/kit.rs 1413
- src/nquad.rs 1336
- src/kit_cmds.rs 1243
- src/ontology.rs 1199
- src/lib.rs 841
- src/harness/claude.rs 805
- src/sync.rs 659
- src/init.rs 611
- src/bin/git-lex-serve.rs 610
- src/git2_nquads.rs 528
- src/extraction.rs 515
- src/git.rs 448
- src/shacl.rs 392
- src/resolve.rs 324
- src/hooks.rs 305
- src/verify.rs 295
- src/soul_md.rs 254
- src/harness/mod.rs 252

NOTE vs the prompt's module map: main.rs is 1599 lines (not ~4.3k) — subcommand handlers have been split out into kit_cmds.rs, sync.rs, init.rs, ontology.rs, hooks.rs, verify.rs, soul_md.rs, git2_nquads.rs.

PUB FNS in src/lib.rs (line: signature name):
- 13 find_git_root() -> Option<PathBuf>
- 32 store_path() -> Option<PathBuf>
- 40 open_store_read_only() -> Option<Store>
- 46 store_path_at(root) -> PathBuf
- 54 legacy_store_path_at(root) -> PathBuf
- 59 open_store_read_only_at(root) -> Option<Store>
- 76 get_kit() -> Option<String>
- 83 eval_query<'a>(...)
- 156 RepoYml::load(root) -> RepoYml
- 161 RepoYml::load_path(path) -> RepoYml
- 180 RepoYml::obsidian_links(&self) -> bool
- 185 RepoYml::domain_kit(&self) -> Option<String>
- 194 RepoYml::scalar_fields(&self) -> HashMap<String,String>
- 228 conventional_kit_namespace(short) -> String
- 241 resource_base_at(root) -> String
- 277 extract_kit_prefix(content, short) -> Option<(String,String)>
- 338 registry_add(repo_path)
- 369 registry_remove(repo_path)
- 394 resolve_kit_spec(spec) -> (String,String,String)
- 412 kit_install_dir_for_spec(root, spec) -> PathBuf
- 432 canonical_kit_ontology_path(root, spec) -> PathBuf
- 443 add_prefixes(query) -> String
- 450 add_prefixes_at(root, query) -> String
- 528 term_to_json(term) -> serde_json::Value
- 570 term_to_json_subject(subj) -> serde_json::Value
- 604 w3c_query(store, query) -> Result<W3cQueryOutcome, W3cQueryError>
- 609 w3c_query_at(...)
- 660 read_repo_yml_optional_kits(path) -> Vec<String>

CLAP SUBCOMMANDS — git-lex (main.rs enum Commands, line 61):
Init {directory, --kit}, Query {query, --json}, Hook {event} (hidden), Sync, List {--json}, Create {doctype, instance_id, --json}, Save {message, --dry-run}, Nuke, KitUpdate {kit?}, KitAdd {kit}, KitRemove {kit, --force}, Serve {trailing args passthrough}, Verify.
git-lex-serve (bin, enum Commands, line ~24): Viz {--port 7878}, Sparql {--port 7880}.

5 LARGEST FUNCTIONS (brace-counted body lines):
1. sync_onegraph_phase — src/sync.rs:366 — 236 lines
2. cmd_extract — src/main.rs:954 — 206 lines
3. generate_shapes_from_store — src/shacl.rs:147 — 203 lines
4. run_viz_server — src/bin/git-lex-serve.rs:237 — 184 lines
5. cmd_create — src/main.rs:416 — 171 lines
(next: run_query main.rs:1165 and cmd_validate main.rs:746, 156 each)
```

## Findings (most severe first)

### 1. [CRITICAL] [correctness] History walk emits File-anchor facts for ABSENT sidecars — File rdf:type never diffs, permanently disabling incremental sync and the fast path

**File:** src/spo_events.rs:992

**Evidence:**
```
let subjects = crate::nquad::derive_file_subjects(
    &lines, ... );
{
    let mut anchor_buf = String::new();
    crate::nquad::emit_file_anchor_nquads(
        &subjects, &ctx.kit_namespaces, one_graph, &mut emitted_types, &mut anchor_buf,
    );
    for t in anchor_buf.lines()... { triples.insert(t.to_string()); }
}  // runs even when `lines` is the verified-empty set for a path ABSENT at this commit; nquad.rs:403 unconditionally pushes `{file_uri} rdf:type <.../git-lex/File>`
```

**Fix sketch:** In resolve_sidecar_at, return Ok(HashSet::new()) before deriving subjects when `lines.is_empty()` (absent/empty sidecar = no anchors), so the File-type / Thing-type / fileId anchor facts join only sides where the sidecar exists and diff like every other fact. VERIFIED live: scratch repo, new file with 1 sidecar line -> sync prints "1 event(s) seen, 1 emitted" (the File-type assert is missing because both sides of the diff contain it); consequently the one graph holds ZERO `?s a git-lex:File` facts, so sync.rs:124-138's `reanchored` fast-path probe and sync.rs:198-222's re-anchor resume probe are false forever: every sync (even with a clean tree) prints "One graph: pre-re-anchor subject model detected — FULL rebuild under the identity-model emitter (one-time cutover)" and re-walks the whole history; "Already synced" never fires; incremental append is dead; and the now view / every consumer querying `a git-lex:File` (the bare-markdown tier's advertised contract, nquad.rs:245-247) gets nothing.

**Verifier:** CONFIRMED in the current working tree (branch merged to main; verified there). nquad.rs:402-406: emit_file_anchor_nquads pushes `{file_uri} rdf:type git-lex:File` unconditionally, before the thing-anchor guard. spo_events.rs:982-1008: resolve_sidecar_at runs derive_file_subjects + emit_file_anchor_nquads even when read_sidecar_at_commit returns the verified-empty set for a path absent at that commit (absence = Ok(empty), spo_events.rs:716-750). The triple string is identical on both diff sides (same path/graph), so file creation never asserts `rdf:type File` and deletion never retracts it (set difference at spo_events.rs:1133-1148); only -M50% renames ever emit File-type events. Consequences verified: (1) the walk engine is the sole LexHistoryGraph writer and NamedGraph/now is materialized solely from it (sync.rs:330-345; frontmatter now-view discarded per ruling at sync.rs:298), so never-renamed files have no File type anywhere queryable; (2) sync.rs:125-138 fast path requires the `reanchored` ASK probe (?s a git-lex:File in the one graph) — false forever in rename-free repos, fast path dead; (3) sync.rs:193-224 re-anchor probe (whose comment explicitly assumes 'the re-anchored emitter asserts one per sidecar-bearing file') discards the resume SHA and forces a FULL rebuild every sync, printing a false 'one-time cutover' message — and the rebuild regenerates the same File-type-free graph, so it never heals. Every fresh repo (no sidecar renames in history) gets permanent full-history re-walks on every sync plus a File plane missing from the now view. Caveat: one detected sidecar rename in history plants a File-type fact and escapes the permanent-rebuild loop, but the File plane stays wrong (types only for renamed files; renamed-then-deleted files keep ghost types). Critical stands: silent identity-model data loss plus permanently disabled incremental sync/fast path in the default fresh-install case.

### 2. [HIGH] [doc-drift] User doc teaches [[wikilinks]] as THE linking mechanism; wikilink reader is retired

**File:** docs/writing-documents.md:12

**Evidence:**
```
"Body text. Link other documents with [[wikilinks]]." and (reference-rule section) "Body text: `[[Journal/2026-07-23-day-56]]` — becomes a generic `linksTo` edge." / "Bare names (`assignedTo: selkie`, `[[selkie]]`) are **errors** — save lists every offender" — contradicted by src/nquad.rs:536-539: "--- [[wikilink]] extraction: RETIRED (Rob-ruled 2026-08-06) --- git-lex no longer reads wikilinks. Markdown links are the linking story (extraction.rs emits their `linksTo` lines); `[[...]]` in a body is plain prose."
```

**Fix sketch:** Rewrite the body-link guidance to markdown links (root-relative paths), per the 2026-08-06 ruling; drop the [[...]]-errors claim (a body [[...]] now produces no error and no edge). Also fix docs/index.md:14 ("frontmatter, wikilinks, document types").

**Verifier:** Confirmed in working tree. docs/writing-documents.md:12 teaches "[[wikilinks]]" as the body-linking mechanism, line 26 promises they become linksTo edges, and lines 30-32 promise bare-name wikilinks error at save. src/nquad.rs:536-543 shows body wikilink extraction RETIRED (Rob-ruled 2026-08-06) — body_text is entirely unparsed (`let _ = &body_text;`), so wikilinks produce no edge AND no error, silently. The actual linking story (markdown links via extraction.rs:438) is absent from the doc. No other module reads body wikilinks (only frontmatter rejection in resolve.rs and historical sidecar replay remain). High severity holds: the primary user-facing writing guide teaches a retired syntax whose failure mode is silent link loss, and promises validation errors that no longer fire.

### 3. [HIGH] [doc-drift] README tells users to link with [[wikilinks]] — retired syntax that now emits nothing

**File:** README.md:164

**Evidence:**
```
"In the body, link documents with `[[wikilinks]]`." — contradicted by src/nquad.rs:536-539 ("[[wikilink]] extraction: RETIRED ... `[[...]]` in a body is plain prose") and src/extraction.rs:433-438, where markdown links are what emit `linksTo`.
```

**Fix sketch:** Change to: link documents with standard markdown links (repo-root-relative paths); note that [[...]] is not read.

**Verifier:** Confirmed in working tree: README.md:164 instructs users to link with [[wikilinks]], but src/nquad.rs:536-543 explicitly retired wikilink extraction (Rob-ruled 2026-08-06; body discarded via `let _ = &body_text;`) and src/extraction.rs:432-438 shows markdown links are the sole emitter of linksTo. No other code path reads [[...]] from bodies. Users following the README get silently dropped links — no error, no graph edge — on the primary onboarding doc. Drift also repeats in docs/index.md:14 and docs/writing-documents.md:12. High severity justified: silent no-op taught by user-facing docs pre-soft-launch.

### 4. [HIGH] [silent-drops] settings.json write failure swallowed, then success printed

**File:** /Users/rob/repos/repolex-ai/git-lex/src/harness/claude.rs:472

**Evidence:**
```
fs::write(&settings_path, json_str + "\n").ok();
println!("Claude Code: identity and hooks written to .claude/settings.json");
```

**Fix sketch:** Match on fs::write and exit non-zero (or at least eprintln + propagate) on Err. A failed write here means git identity env vars and kit hook registrations never landed — commits attribute to the wrong author and hooks never fire — while the command prints an affirmative success line. This is the exact failure class task #67/#5dde9f4 ('installed-looking kit with dead hooks') just fixed on another path.

**Verifier:** Verified in working tree: src/harness/claude.rs:472 discards the fs::write result (`.ok()`) and line 473 unconditionally prints success; line 378 also swallows create_dir_all failure. setup_substrate_claude is the sole writer of identity env, hook registrations, and autoMemoryDirectory, called from init.rs:488 and kit_cmds.rs:443/894 (kit-add/kit-update, the latter auto-running at compaction), returns (), and no caller checks anything. On failure (disk full, permissions, missing dir) the user is told identity and hooks were written when they were not: commits silently misattribute via git-config fallback and hooks never fire — the exact failure mode the file's own comment calls "the R11 silent failure" and the project's fail-loud doctrine forbids. Genuine silent-drop with printed false success, not stylistic taste.

### 5. [HIGH] [silent-drops] SHACL gate passes when the shapes file is corrupt (contradicts its own missing-shapes hard-fail)

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:798

**Evidence:**
```
let shapes_graph = match InMemoryGraph::from_reader(
    &mut shapes_ttl.as_bytes(), "shapes", &RDFFormat::Turtle, None, &ReaderMode::Lax,
) {
    Ok(g) => g,
    Err(e) => {
        eprintln!("Failed to parse SHACL shapes: {}", e);
        return true;
    }
};
```

**Fix sketch:** cmd_validate() -> bool where true = all files pass (doc comment line 744); callers at main.rs:686 and :949 gate the save/commit on it. All four shapes-pipeline failure arms (parse at 803, RdfData load at 810, ShaclParser at 817, compile at 824) print to stderr then `return true`, letting the save through. Twenty lines earlier (main.rs:770-777) the MISSING-shapes case hard-fails with the comment 'A gate that can't run must not pretend it passed (Rob-ruled 2026-07-29)'. Corrupt shapes should take the same `return false` path.

**Verifier:** Confirmed in working tree at src/main.rs:798-827: all four shapes-pipeline failure branches (Turtle parse, RdfData::from_graph, ShaclParser::parse, SchemaIR::compile) eprintln and `return true` from cmd_validate(), whose contract is "true = pass". This directly contradicts lines 770-777 in the same function, which hard-fail (return false) when the shapes file is MISSING, with the comment "A gate that can't run must not pretend it passed (Rob-ruled 2026-07-29)". A corrupt shapes file is the same broken-install scenario as a missing one but passes the gate. Both callers make it consequential: line 949 (pre-commit Phase 2) lets every save commit unvalidated, and line 686 (save --dry-run write-health probe) would report "all save gates pass" on a repo with a dead validation gate — the exact failure mode that probe was built to catch. High severity holds: silent disable of the primary write-path integrity gate, contradicting an explicit prior ruling in-function.

### 6. [HIGH] [correctness] Markdown linksTo targets are resolved twice — extractor doc-dir-joins, emitter joins source_dir AGAIN (unstamped repos), producing corrupt File IRIs

**File:** src/nquad.rs:726

**Evidence:**
```
let source_dir = if obsidian_links { String::new() } else { std::path::Path::new(relpath_str).parent()... };
match normalize_wikilink_path(object, &source_dir) { ... }  // but extraction.rs:426-438 already wrote the doc-dir-RESOLVED path into the sidecar: `lines.push(format!("{} | linksTo | {}", relpath, resolved))` where resolved = format!("{}/{}", doc_dir, dest)
```

**Fix sketch:** Pick ONE frame of reference for the .md.spo linksTo object: either the extractor writes the RAW destination and only the emitter resolves, or the emitter treats .md-extractor linksTo objects as repo-root-relative (source_dir = "") regardless of link_semantics. VERIFIED live end-to-end: repo with `sub/a.md` containing `[other](b.md)` and `sub/b.md`; `git-lex hook pre-commit` writes sidecar `sub/a.md | linksTo | sub/b.md`; after `git-lex sync` the store contains `https://repolex.ai/git-lex/File/sub/sub/b.md` (strings over the RocksDB SSTs) — a dangling doubled path instead of File/sub/b.md. Affects every markdown link in any subdirectory of a repo without the (retired, per #76) `link_semantics: obsidian` stamp — and markdown links are THE document-reference edge since the 2026-08-06 wikilink retirement. Silent: the walk runs warn=false and the now path never reads .md.spo.

**Verifier:** CONFIRMED double-resolution. extraction.rs:438 writes the doc-dir-RESOLVED path into the .md.spo sidecar (`{relpath} | linksTo | {resolved}`, resolved = doc_dir-joined or /-stripped). Those lines replay through the shared emitter at spo_events.rs:1066, and nquad.rs:726-735 joins source_dir AGAIN whenever obsidian_links==false: `Soul/Note/a.md` linking `b.md` emits a File IRI for `Soul/Note/Soul/Note/b.md`, unconditionally (dangling targets still derive IRIs, nquad.rs:744-750) and silently (walk runs warn=false). This is the DEFAULT configuration, not an edge case: init.rs:208-211 stopped stamping link_semantics on newborns and lib.rs:131-142 defines it as a history-fence key nothing writes anymore, so obsidian_links() is false for fresh/unstamped repos. The legacy join was written for wikilink-era sidecars carrying RAW targets; the new markdown extractor (the only live linksTo producer since the wikilink retirement) pre-resolves, and both eras dispatch on the same repo-level flag. Only repo-root source docs (the unit test's README.md case) or obsidian-stamped repos escape. Silent persistent corruption of the primary linking edge in the one graph under default config justifies high.

### 7. [HIGH] [correctness] One-graph resume marker is read from an ALL-REFS commits graph while the walk covers only HEAD — branch/remote tips poison the resume point

**File:** src/sync.rs:166

**Evidence:**
```
// The resume commit = the commit carrying MAX git2:ordinalDerived in the PREVIOUS sync's commits graph ... "newest in store" is always the true high-water mark.  — but git2_nquads.rs:245-246 builds that graph from every ref: `let _ = walk.push_glob("*"); // all refs (branches, tags, remotes)`, while sync_onegraph_phase walks `rev_list(["HEAD"])` only (sync.rs:420-431)
```

**Fix sketch:** Restrict the resume derivation to commits that are ancestors of HEAD (e.g. iterate candidates by descending ordinal until `git merge-base --is-ancestor` passes, or emit ordinals per-ref-scope). Failure scenarios (code-confirmed; currently masked because the finding-1 probe always nulls the resume): (a) a local feature branch or fetched-ahead origin/main tip gets the max ordinal -> next sync's resume commit is not an ancestor of HEAD -> the belt-and-braces at sync.rs:425-431 fires a FULL rebuild with the false warning "history rewritten?" on EVERY sync until the branch merges/deletes; (b) after the branch merges, resume = branch tip IS an ancestor, so `rev-list ^tip HEAD` excludes the branch's own commits — which were never walked (previous walks covered main only) — so their sidecar events are silently missing from the one graph forever, and an incremental store diverges from what a full rebuild produces. This is exactly the silent-skip failure the design comment (sync.rs:36-39) claims the main-only gate prevents.

**Verifier:** All cited evidence holds in the working tree: the resume marker (sync.rs:166-189) is the MAX git2:ordinalDerived commit from the previous sync's commits graph, which git2_nquads.rs:245-249 builds from ALL refs (push_glob("*") — branches, tags, remotes), while the one-graph walk covers only ^resume..HEAD (sync.rs:420-431). The two existing defenses do not close the hole: the main-only gate (sync.rs:46-60) constrains HEAD but not which refs feed the commits graph, and the merge-base ancestor check (sync.rs:411-421) only catches resume commits that are NOT ancestors of HEAD (degrading to a full rebuild with a misleading warning — wasteful but correct). The unclosed path: sync on main at M while an unmerged branch or fetched remote tip T is the topologically newest leaf → T gets max ordinal; the one-graph covers only M's ancestors. After the user merges/pulls that ref (the workflow the design comment itself endorses), T IS an ancestor of HEAD, the check passes, the walk is ^T..HEAD, and every commit in M..T is permanently and silently omitted from the persistent one graph (empty walk on fast-forward pull). The gap never self-heals, and the materialized now-view (sync.rs:329-352) derives from the one graph, so downstream consumers read wrong state. Silent permanent data loss in the semantic history under a normal workflow justifies high severity.

### 8. [MEDIUM] [structure] Three parallel SPARQL execute+serialize paths; lib.rs comment falsely claims ONE shared implementation

**File:** /Users/rob/repos/repolex-ai/git-lex/src/lib.rs:523

**Evidence:**
```
lib.rs:522-525: "// ONE implementation shared by the CLI (`git lex query`) and the protocol endpoint (`git lex serve sparql`) — two SPARQL paths drifting was the bug class this kills." — but the CLI does NOT use it: main.rs:1165 `fn run_query` does its own parse/execute (main.rs:1169 `SparqlEvaluator::new().parse_query(&prefixed)`) and hand-builds the same W3C JSON (main.rs:1224-1227 `serde_json::json!({"head": { "vars": vars }, "results": { "bindings": bindings }})` — near-verbatim duplicate of lib.rs:639-642). A third copy lives in the viz server: src/bin/git-lex-serve.rs:68 `fn run_sparql_to_json` repeats parse/execute/union-switch (serve.rs:70-74) and its own term serialization (serve.rs:89-94), and none of the three use lib.rs:83 `eval_query` either.
```

**Fix sketch:** Keep the deliberate semantics split (CLI/viz set union-default-graph, w3c_query is standard) but share the machinery: (1) extract solutions→W3C-JSON assembly from w3c_query_at into a pub fn and call it from run_query's --json branch; (2) have run_query and run_sparql_to_json go through eval_query (or a variant taking a `union: bool`) instead of three private parse/execute blocks; (3) fix or earn the lib.rs:523 comment.

**Verifier:** Verified: lib.rs:523-525 claims ONE implementation shared by CLI and serve sparql, but only the serve endpoint (git-lex-serve.rs:490) calls w3c_query; CLI run_query (main.rs:1165) does its own parse/execute and hand-builds the same W3C envelope (main.rs:1224-1227 duplicating lib.rs:639-642), and lib.rs:599-603 itself admits the CLI keeps its own union path — the header comment contradicts the function's own docs. Severity downgraded: the drift-prone term serializer IS shared (main.rs:1162/1219 uses lib's term_to_json), the CLI's divergence is partly forced by deliberate union-default-graph semantics, and the viz server's run_sparql_to_json emits an intentionally different non-W3C payload for the UI, so it is a separate output contract rather than a drifted copy. Real doc-drift plus bounded envelope duplication, no current incorrect behavior — medium, not high.

### 9. [MEDIUM] [structure] Five hand-rolled frontmatter-delimiter parsers with divergent CRLF/closing-fence rules

**File:** /Users/rob/repos/repolex-ai/git-lex/src/bin/git-lex-serve.rs:197

**Evidence:**
```
serve.rs:197 `if raw.starts_with("---\n")` (no CRLF; tries `\n---\n` then bare `\n---` at 198/202) vs extraction.rs:135 `if !content.starts_with("---\n") && !content.starts_with("---\r\n")` (CRLF-aware, closes on `\n---` at 140) vs nquad.rs:511 (CRLF-aware) vs soul_md.rs:119-132 (CRLF-aware opener, `\n---` closer) vs harness/claude.rs:259 `if !content.starts_with("---\n")` (no CRLF) inside a fn literally named `split_frontmatter` (claude.rs:258). This is the same disease the repo.yml consolidation cured — lib.rs:98-101: "SEVEN hand-rolled line scanners of this one file … collapsed into this struct." A CRLF file's frontmatter parses in extraction but reads as body in the viz /api/file endpoint and in harness skill/subagent sync.
```

**Fix sketch:** One `pub fn split_frontmatter(content: &str) -> (Option<&str>, &str)` in lib.rs (the serve binary needs it, so it must be in the lib, not main's module tree); port all five sites. harness/claude.rs already has the right name and shape to promote.

**Verifier:** All five parsers exist as cited in the working tree. serve.rs:197 and harness/claude.rs:259 accept only "---\n" openers while extraction.rs:135, nquad.rs:511, and soul_md.rs:119 also accept "---\r\n". Concrete divergence confirmed: a CRLF Skill/Subagent doc parses and emits triples in extraction/nquad, but split_frontmatter (called by transform_skill at claude.rs:176 and transform_subagent at claude.rs:219) returns empty frontmatter, silently dropping all soul.Skill.*/soul.Subagent.* keys and dumping the raw "---" block into the generated .claude/ file body; the viz /api/file endpoint likewise reports frontmatter=null for the same file. lib.rs:97-101 shows the repo already treats this parser-drift class as a defect (repo.yml SEVEN-scanner consolidation). Severity corrected to medium: the trigger is CRLF input, which git lex create never produces and is uncommon in this deployment; the core emit pipeline is internally consistent, so this is a real latent silent-divergence defect warranting consolidation, not a currently-firing high.

### 10. [MEDIUM] [structure] Genesis-SHA capture reimplemented in init.rs, diverging from git.rs on multi-root repos and validation

**File:** /Users/rob/repos/repolex-ai/git-lex/src/init.rs:565

**Evidence:**
```
init.rs:565-571 shells `git rev-list --max-parents=0 HEAD` and takes the WHOLE trimmed stdout: `.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())` — a repo with two root commits yields "sha1\nsha2", which init.rs:577 writes verbatim: `format!("{}genesis_sha: {}\n", existing, first_sha)`, producing invalid YAML that RepoYml::load then warn-discards. git.rs already owns this job correctly: git.rs:211 `let sha = raw.lines().last()?.trim();` (multi-root handling, with the comment "Multiple root commits (rare) → take the LAST printed line") plus git.rs:212 `is_valid_sha(sha)`; and git.rs:51 `ensure_repo_yml_genesis` owns the textual append including the legacy `first_commit:` migration init's copy lacks.
```

**Fix sketch:** Delete init.rs:565-584's inline implementation; call `git::genesis_sha()` + `git::ensure_genesis_recorded()` (both already pub(crate), already the sync path's authority).

**Verifier:** Confirmed in working tree: init.rs:565-571 captures the whole trimmed stdout of `git rev-list --max-parents=0 HEAD`, so a multi-root repo yields "sha1\nsha2" which init.rs:577 appends verbatim as `genesis_sha: sha1\nsha2\n` — invalid YAML. RepoYml::load (lib.rs:161-175) then warn-discards the ENTIRE repo.yml (kit, agent identity, link_semantics all lost, resource-base IRIs shift), and git.rs:55's repair check matches the first `genesis_sha: sha1` line so ensure_repo_yml_genesis never fixes it — permanent, and init.rs:597 commits the broken file. git.rs:208-216 already handles multi-root (`lines().last()` + is_valid_sha), so this is a genuine divergent reimplementation. One overclaim: init "lacking" the first_commit migration is deliberate (init.rs:563-564 defers it to sync), not a defect. Severity lowered high→medium: the trigger (multi-root repo) is rare — git.rs's own comment calls it rare — though the consequence when hit is severe and unrecoverable without manual edit.

### 11. [MEDIUM] [structure] Substrate-setup gate triplicated; init's copy silently skips where kit-update/kit-add warn loudly

**File:** /Users/rob/repos/repolex-ai/git-lex/src/init.rs:481

**Evidence:**
```
The same match-on-agent_name + `for substrate in harness::active_substrates(&root)` block appears at kit_cmds.rs:439-462 (kit-update; None branch prints "warning: no `agent_name:` in .lex/repo.yml — SKIPPED substrate setup"), kit_cmds.rs:890-913 (kit-add; same warning, comment "#67: same well-dressed-dead kit-update had"), and init.rs:480-500 — where the guard is `if !agent_name.is_empty() {` with NO else branch: an init that collects no agent_name skips settings.json/hook wiring in total silence, the exact class task #67 fixed in the other two sites. The 5-line t-box reload block is likewise tripled verbatim (init.rs:603-607, kit_cmds.rs:603-607, kit_cmds.rs:918-922).
```

**Fix sketch:** One `fn run_substrate_setup(root: &Path)` in harness/mod.rs owning the RepoYml agent_name gate + loud None branch, called from all three; one `fn reload_ontology_graph()` helper for the t-box tail.

**Verifier:** Verified in working tree: init.rs:481 gates substrate setup with `if !agent_name.is_empty()` and no else branch (silent skip), while the identical logic at kit_cmds.rs:439-462 (kit-update) and 890-913 (kit-add) carries a loud None-branch warning added by task #67 for exactly this "well-dressed-dead" class — hooks never registered in settings.json while the command reports success. The silent path is reachable: collect_init_variables (kit.rs:460-481) inserts agent_name only on non-empty stdin input, so empty enter, EOF/scripted init, or a kit.yml lacking the agent_name prompt yields an init that completes normally with a dead hook layer. The 5-line t-box reload block is also confirmed tripled verbatim (init.rs:603-607, kit_cmds.rs:603-607, kit_cmds.rs:918-922). Triplication is what let the #67 fix miss one of three copies.

### 12. [MEDIUM] [structure] cmd_init is 582 lines — the longest function in the crate — with five already-scoped blocks ready to extract

**File:** /Users/rob/repos/repolex-ai/git-lex/src/init.rs:30

**Evidence:**
```
init.rs:30-611 single fn. The seams are already anonymous `{}` blocks: kit fetch (init.rs:120-150), repo.yml create/kit-line rewrite (200-245), README.lex.md generation — an 85-line string-builder (332-415) — class-folder creation (292-328), init-variable collection + substrate setup (442-502), content-commit + genesis capture (528-599).
```

**Fix sketch:** Mechanical extraction inside init.rs: `fetch_kits`, `write_repo_yml`, `generate_readme_lex` (pure fn returning String — trivially testable), `create_class_folders`, `commit_initial_content`. No cross-module moves needed.

**Verifier:** Verified in the working tree: init.rs is 611 lines with exactly one function, cmd_init at lines 30-611 (582 lines); a brace-depth scan of all src files confirms it is the longest function in the crate (runner-up is emit_spo_line_nquads at 451 lines). All five cited extraction seams exist at the claimed locations and most are already anonymous {} blocks: kit fetch (120-150), repo.yml create/rewrite (200-245), README.lex.md string-builder (~332-415), class-folder creation (292-328), init-variable collection + substrate setup (442-502), and content-commit + genesis capture (528-599). The function mixes seven distinct responsibilities and the seams are pre-delimited, so extraction is mechanical — this is genuine structural debt appropriate to a structure review, not mere style. Medium severity is justified: no behavioral bug, but the single largest maintainability hotspot in the crate.

### 13. [MEDIUM] [structure] cmd_kit_update is 315 lines mixing ten concerns, with a nested fn defined mid-body

**File:** /Users/rob/repos/repolex-ai/git-lex/src/kit_cmds.rs:294

**Evidence:**
```
kit_cmds.rs:294-608: fetch loop, scaffold convergence + #72 conflict report (321-358), file-level hook reap (360-404), .kit-latest sweep, substrate setup, legacy .env sweep, legacy ontology/kit sweep, the #71 ontology-mirror convergence (501-557) which defines `fn copy_dir_recursive` inline at kit_cmds.rs:502, gitignore convergence, artifact regeneration, hook install, soul-id heal, t-box reload.
```

**Fix sketch:** Extract at minimum the two self-contained blocks: `fn reap_stale_hooks(root, kits)` (360-404) and `fn converge_ontology_mirror(root)` (501-557, hoisting copy_dir_recursive to module level — kit.rs likely wants it too). The legacy sweeps (464-488) group naturally as `fn sweep_legacy_layouts(root)`.

**Verifier:** Verified in working tree: cmd_kit_update spans kit_cmds.rs:294-608 (exactly 315 lines) with all ten claimed concerns present as sequential inline blocks, and fn copy_dir_recursive nested at line 502. Not mere style: the inline blocks include destructive filesystem sweeps (fs::remove_dir_all in the #71 ontology mirror, hook reap, legacy sweeps) that are untestable in isolation — while the same file's extracted steps (ensure_engine_gitignore, folder_is_scaffold_only) carry 10 unit tests, showing extraction+tests is the file's own convention. The nested copy helper also partially duplicates recursive copy loops in kit.rs (513-570, 804-859). This is the fleet's primary convergence command with a documented incident history (2026-07-30 hook reap), so medium severity is justified for a structural review.

### 14. [MEDIUM] [structure] cmd_validate hand-builds the canonical shapes path that ontology.rs owns, and loads only the domain kit's shapes while cmd_list reads all kits

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:764

**Evidence:**
```
main.rs:764-765 `let kit_shapes = root.join(".lex").join("ontology").join(&short).join(format!("{}-shapes.ttl", short));` — a second copy of the canonical-path rule at ontology.rs:46 `let canonical_path = root.join(".lex").join("ontology").join(&short).join(&target);`, whose doc-comment (ontology.rs:32-40) records that this exact rule already changed once (kit/ tier shadowing, task #29) — a second copy re-creates the divergence risk. Pattern inconsistency: cmd_list walks every installed kit via `all_shape_files()` (main.rs:107-110 doc: "so `list` sees every class the repo knows"), but cmd_validate builds shapes from `get_kit()` alone (main.rs:751,764) — optional kits' shapes never enter the save-gate validation set.
```

**Fix sketch:** Expose the canonical shapes-path (or read_kit_shapes) from ontology.rs and use it in cmd_validate; decide explicitly whether validate should union shapes across `collect_kits_for_update(root, None)` the way list/create resolve across kits — today's single-kit read looks like an artifact of predating multi-kit, not a ruling.

**Verifier:** Verified in working tree: main.rs:764-765 (cmd_validate) hand-builds the canonical shapes path that ontology.rs:46 (read_kit_shapes) owns — a rule whose doc-comment records it already diverged once (task #29), and whose comment even names cmd_validate as an expected caller ("file-per-call caller (e.g. cmd_validate)") though cmd_validate never calls it, so the hand-rolled copy also skips the resolver's shadow-fossil audit warning. Second half confirmed and deeper than claimed: cmd_validate loads only the domain kit's shapes (get_kit, main.rs:751) while cmd_list/all_classes and every extraction helper union all installed kits via all_shape_files(); additionally frontmatter_to_turtle(filepath, root, &kit) only reads keys prefixed with the domain kit short name, so docs carrying only optional-kit keys (copia.*) return Ok(None) and are silently skipped — optional-kit documents are neither emitted nor validated by the save gate, contradicting the gate-must-not-pretend-it-passed rule quoted in the same function. No comment marks the domain-only scope as intentional. Medium severity holds: silent validation-coverage gap plus documented divergence precedent, but no live misload today since both path copies are currently identical.

### 15. [MEDIUM] [structure] emit_spo_line_nquads: 451 lines, 16 parameters — 8 of which are ResolverContext fields both callers already hold

**File:** /Users/rob/repos/repolex-ai/git-lex/src/nquad.rs:652

**Evidence:**
```
nquad.rs:652-676 signature takes path_index, obj_props, prop_datatypes, declared_props, kit_namespaces, ref_ranges, deprecated_props, obsidian_links individually — all fields of `ResolverContext` (nquad.rs:171-200). Both production call sites explode a ctx they already have: nquad.rs:599-615 passes `&ctx.declared_props, … &ctx.ref_ranges, &ctx.deprecated_props, ctx.obsidian_links`, and spo_events.rs:1066-1074 passes `&ctx.path_index, &ctx.obj_props, &ctx.prop_datatypes, &ctx.declared_props, &ctx.kit_namespaces, &ctx.ref_ranges, &ctx.deprecated_props, ctx.obsidian_links`. The fn body is also the crate's largest (451 lines).
```

**Fix sketch:** Change the signature to `(line, subjects, graph, relpath_str, ctx: &ResolverContext, warn: bool, emitted_types, out)`; then split the body along its two top-level branches (the `linksTo` arm vs the frontmatter-property arm) into two private fns.

**Verifier:** Verified in working tree: emit_spo_line_nquads (nquad.rs:652-1102) is exactly 451 lines and takes 15 params (finding says 16 — off by one, immaterial). 8 params map one-to-one onto ResolverContext fields (nquad.rs:171-199), and both production callers explode a ctx they already hold: spo_events.rs:1066-1074 passes all 8 as ctx.* directly; nquad.rs:599-615 passes them via ctx borrows (e.g. nquad.rs:467). Not mere style: obj_props/declared_props are both &HashSet<String> and prop_datatypes/kit_namespaces/ref_ranges are all &HashMap<String,String>, so an argument swap compiles clean and silently breaks the emitter whose contract is byte-identical output across two call paths. Medium severity holds for a structural review.

### 16. [MEDIUM] [doc-drift] generate_frontmatter_nquads doc claims wikilink + commit-message extraction its own body says is retired

**File:** src/nquad.rs:426-428

**Evidence:**
```
Fn doc: "Extract frontmatter and body wikilinks from all .md/.txt files in the repo into the \"now\" graph. Also writes `.fm.spo` sidecars and scans commit messages for wikilinks." — contradicted by the same function at nquad.rs:536 ("--- [[wikilink]] extraction: RETIRED (Rob-ruled 2026-08-06) ---") and nquad.rs:619-621 ("Commit-message [[wikilink]] scanning: RETIRED ... git-lex reads no wikilinks anywhere").
```

**Fix sketch:** Rewrite doc to: extracts frontmatter into the now graph and writes .fm.spo sidecars; body linking is markdown links in extraction.rs.

**Verifier:** Confirmed in working tree: src/nquad.rs:426-428 fn doc claims body-wikilink extraction and commit-message wikilink scanning, but the same function explicitly retires both — lines 536-543 ("[[wikilink]] extraction: RETIRED (Rob-ruled 2026-08-06)", body_text discarded via `let _ = &body_text;`) and lines 619-621 ("Commit-message [[wikilink]] scanning: RETIRED ... git-lex reads no wikilinks anywhere"). Only the .fm.spo sidecar claim remains true (lines 553-559). Additional drift: inline comment at 447-451 also still says the now graph holds "body wikilinks/mentions". Medium is justified: it is the doc contract of the core now-graph emitter and asserts the exact behavior a Rob ruling banned.

### 17. [MEDIUM] [doc-drift] "now" graph comment describes wikilinks/mentions content and contrasts against the retired sync/<sha> graph family

**File:** src/nquad.rs:446-451

**Evidence:**
```
"extracted frontmatter, body wikilinks/mentions, and any triples derived from the working tree ... Contrasts with sync/<sha>/ graphs, which hold historical snapshots at past commits. ... this graph holds more than the fm: namespace (wikilinks, mentions, etc are also here)." — mentions were removed (nquad.rs:482: "@mentions removed"), wikilinks retired (nquad.rs:536), and sync/<sha> is a retired family swept on every sync (src/sync.rs:249-250: "including the retired sync/<sha>, history, and meta families"). Also nquad.rs:481: "Regex pattern for [[wikilinks]]." precedes no regex at all.
```

**Fix sketch:** Reword: now graph = current-state frontmatter + git layer; contrast with the one graph (LexHistoryGraph), not sync/<sha>; delete the dead regex comment.

**Verifier:** Confirmed in working tree: nquad.rs:446-451 describes the "now" graph as holding "body wikilinks/mentions" and contrasts it with sync/<sha>/ snapshot graphs, but the same function retires both — line 482 ("@mentions removed"), lines 536-543 (wikilink extraction RETIRED, body only consumed as `let _ = &body_text`), and sync.rs:246-250 names sync/<sha> among "the retired... families" swept from stores. Line 481 ("Regex pattern for [[wikilinks]].") precedes no regex — leftover header for deleted code. The comment is present-tense description, not historical narration, and directly contradicts the retirement blocks in the same function. Medium severity holds: it is the defining comment for the canonical graph of the sync pipeline and misleads on contents and architecture.

### 18. [MEDIUM] [doc-drift] resolve.rs module rules teach the bare-name form (`assignedTo: w4r3z`) that the code rejects

**File:** src/resolve.rs:13-19

**Evidence:**
```
Rule 1: "The correct form is `assignedTo: w4r3z` the resolver rejects it. The correct form is `assignedTo: <repo-relative path>`." and Rule 2: "`assignedTo: @w4r3z` is rejected. Write `assignedTo: w4r3z` instead." — but resolve.rs:120-124 rejects exactly that: `ResolveResult::Rejected(format!("bare name '{raw}' — write the repo-relative path instead ..."))`, and Rule 3 (lines 22-26) itself says "Bare names are REJECTED (Rob-ruled 2026-07-28)".
```

**Fix sketch:** Fix rule 1's garbled sentence and rule 2's suggested replacement to the path form (`assignedTo: friend/w4r3z.md`), matching rule 3 and the code's own error text.

**Verifier:** Confirmed in working tree: resolve.rs Rule 1 (lines 13-15) contains a garbled duplicated fragment still teaching `assignedTo: w4r3z`, and Rule 2 (lines 17-19) explicitly says "Write `assignedTo: w4r3z` instead" — but resolve_frontmatter_value (lines 120-124) rejects bare names with "write the repo-relative path instead", and Rule 3 (lines 21-25) in the same doc block says bare names are REJECTED (Rob-ruled 2026-07-28). The doc block that bills itself as the living rules documentation teaches a rejected form and contradicts itself. Runtime error messages are correct, so the defect is doc-only; medium severity stands for a doc-drift finding on the sole resolution path's authoritative rules doc.

### 19. [MEDIUM] [silent-drops] Malformed .claude/settings.json is silently replaced wholesale (user config wiped)

**File:** /Users/rob/repos/repolex-ai/git-lex/src/harness/claude.rs:380

**Evidence:**
```
let mut settings: serde_json::Value = if settings_path.exists() {
    let content = fs::read_to_string(&settings_path).unwrap_or_default();
    serde_json::from_str(&content).unwrap_or(serde_json::json!({}))
} else {
    serde_json::json!({})
};
```

**Fix sketch:** If the file exists but fails to read or parse, fail loudly (or refuse to converge and name the file/parse error) instead of falling back to json!({}) — the function later rewrites the file at line 472, so a hand-edit JSON typo means every non-managed key (permissions.allow, model, user hooks) is silently discarded on the next kit-update, which the banner explicitly promises only converges the env/hooks blocks.

**Verifier:** CONFIRMED. claude.rs:380-385 replaces unreadable/unparseable settings.json with json!({}), and lines 471-473 unconditionally write the rebuilt value back to disk with a success message — so a user's malformed-but-fixable file (permissions allowlists, hand-authored hooks, any non-managed keys) is wiped silently. Triggered from init, kit-add, and kit-update (kit_cmds.rs:443, 894; init.rs:488), and kit-update runs automatically at compaction, so no user command is needed. Directly contradicts the same function's stated prefer-the-crash policy (it exit(1)s on a misnamed hook, lines 458-461) and the reaper's leave-malformed-alone conservatism (line 552). Refutations fail: convergence only owns env/hooks/_comment blocks, so user keys are normally preserved and only this path loses them; git recovery only helps if the (likely fresh) hand-edit was committed. Severity corrected to medium: a malformed settings.json was already unloadable by Claude Code, so no working config is destroyed — but the file's recoverable text is, silently, with a reassuring message.

### 20. [MEDIUM] [silent-drops] verify.rs count() turns query failure into 0 → structural checks 3a-3d/5a falsely print PASS

**File:** /Users/rob/repos/repolex-ai/git-lex/src/verify.rs:66

**Evidence:**
```
fn count(store: &Store, q: &str) -> u64 {
    select_strings(store, q, "n")
        .first()
        ...
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}
```

**Fix sketch:** Return Option<u64>/Result and treat None as a failed check (the module doc at verify.rs:76 promises 'Every violation prints; nothing is silent'). A store/query error makes bad_events/dangling/untyped read 0, so checks 3a-3c/5a print ✓, and 3d passes on 0==0 'exact parity'. sync.rs:519-521 already fixed this exact pattern with the comment "`unwrap_or(0)` here used to turn a broken query into a silent pass" and exits 1 on None — verify.rs regresses the same class. select_strings (verify.rs:55 `sols.flatten()`) also drops per-solution errors.

**Verifier:** Confirmed in working tree: count() (verify.rs:66-73) maps any SPARQL parse/execution error to 0 via select_strings' swallowed Results + unwrap_or(0). A successful COUNT query always returns one row, so an empty result can only mean the query errored — yet that error becomes 0, which checks 3a/3b/3c/5a treat as PASS (and 3d passes as 0==0 'exact parity'). Caller main.rs:1419 then exits 0 → 'ALL CHECKS PASSED' on a store whose queries error. The sibling ask() helper fails closed (unwrap_or(false) → loud FAIL), proving the fail-open in count() is an inconsistency, and the module doc explicitly promises 'nothing is silent'. Severity corrected high→medium: the queries are static and parse/execute correctly on every normal run, so the only trigger is a runtime oxigraph evaluation error (corrupted/IO-failing store) — rare, though it is exactly the scenario verify exists to catch.

### 21. [MEDIUM] [silent-drops] kit-update converge: file moved to .bak, replacement copy failure ignored — live file silently deleted

**File:** /Users/rob/repos/repolex-ai/git-lex/src/kit.rs:886

**Evidence:**
```
if fs::rename(&dest, &bak).is_err() {
    continue; // can't move the old one aside — leave it untouched
}
if fs::copy(&src, &dest).is_ok() {
    report.updated.push(rel);
}
```

**Fix sketch:** Three swallowed arms in install_scaffold_files_from_skip_existing: (1) rename succeeds but fs::copy fails → the live file (AGENTS.md, .claude/CLAUDE.md, a hook .sh) is gone from its path with no error and no report entry; (2) the rename-failed `continue` at 887 silently leaves a stale kit file in place (the kit-version-skew silent gate); (3) the symlink branch at kit.rs:827-836 does `let _ = fs::remove_dir_all(&dest)` then ignores symlink() failure — e.g. .claude/skills removed and never recreated. Same pattern in the kit-add path install_scaffold_files_from (kit.rs:536-545, 563-572: `let _ = fs::remove_file(&dest)` then `if fs::copy(&src,&dest).is_ok()`). Every copy/rename/symlink failure should print the path and error, and kit-update should exit non-zero if any occurred.

**Verifier:** Confirmed at kit.rs:886-891: converge renames the live file to .bak, then ignores fs::copy failure with no rollback and no error report — ScaffoldInstallReport (kit.rs:626) has no error field, and both callers (kit_cmds.rs:338, :849) print only installed/skipped/updated, so a failed copy leaves the live path empty while the report reads as if nothing changed. Copy can realistically fail after a successful rename (rename needs no disk space; copy does). However, "silently deleted" overstates it: the old content survives intact at <file>.bak, and the next kit-update self-heals via the missing-file install path (kit.rs:857-863). Real silent-drop defect, but severity is medium, not high.

### 22. [MEDIUM] [silent-drops] #71 ontology mirror: remove_dir_all then per-file copy .ok() — failed copy guts .lex/ontology/<short>/ silently

**File:** /Users/rob/repos/repolex-ai/git-lex/src/kit_cmds.rs:510

**Evidence:**
```
fn copy_dir_recursive(src: &std::path::Path, dest: &std::path::Path) {
    fs::create_dir_all(dest).ok();
    if let Ok(entries) = fs::read_dir(src) {
        for e in entries.filter_map(|e| e.ok()) {
            ...
            fs::copy(e.path(), &d).ok();
... (call site, kit_cmds.rs:551-554)
for (name, src) in &payload_dirs {
    let dest = ont_root.join(name);
    let _ = fs::remove_dir_all(&dest);
    copy_dir_recursive(src, &dest);
```

**Fix sketch:** The converge sweep deletes the live ontology dir first, then rebuilds it with a copier that swallows read_dir and copy errors — a permissions/disk failure leaves an empty or partial .lex/ontology/<short>/ while kit-update reports success; the ontology loader then loads a truncated vocabulary (kit-version-skew: new vocab silently drops at the save gate). Make copy_dir_recursive return Result and abort the sweep loudly on error, or copy to a tmp dir and swap.

**Verifier:** Confirmed in working tree at kit_cmds.rs:502-514/551-554: dest is unconditionally destroyed (remove_dir_all) then rebuilt by copy_dir_recursive which swallows all errors (create_dir_all().ok(), fs::copy().ok()). A failed copy silently guts .lex/ontology/<short>/ — a documented CONTRACT path (lib.rs:417-432) that external consumers (Pool) rely on alone. Downstream, find_kit_ttl (kit.rs:334) then returns None and load_kit_into_store treats it as "kit ships no ontology" (Ok(None)), whose own doc comment says this state means no SHACL shapes, validation silently skipped, and object properties emitted as string literals, and "must be loud". Trigger requires a rare mid-sweep I/O error, but the failure is destructive, fully silent, and degrades the trust boundary — medium severity is justified.

### 23. [MEDIUM] [silent-drops] Unreadable/non-UTF-8 doc silently skipped in both extractors — stale sidecar keeps dead facts alive

**File:** /Users/rob/repos/repolex-ai/git-lex/src/nquad.rs:486

**Evidence:**
```
let content = match fs::read_to_string(filepath) {
    Ok(c) => c,
    Err(_) => continue,
};
```

**Fix sketch:** Same pattern at extraction.rs:392-395 (and tree-sitter parse None → continue at extraction.rs:400-403). A doc the walker found but can't read (non-UTF-8 byte, permissions) is skipped with no message, so its existing .spo sidecar is neither updated nor removed — the code's own comment (extraction.rs:471-474) states the consequence: 'a stale sidecar keeps dead links alive in the graph forever.' Print the path+error and count it in total_errors so save/sync fail or at least report.

**Verifier:** Confirmed in working tree at src/nquad.rs:486-489 and src/extraction.rs:392-395: both extractors do `Err(_) => continue` on read_to_string with no eprintln and no error count. The continue bypasses the sidecar-removal branch (nquad.rs:557-558, extraction.rs:481-482), and the code's own adjacent comments declare the violated invariant — nquad.rs:549-552 "when a doc's extractable content goes away its existing sidecar must go away too, so the sync diff sees the lines vanish and records retractions", extraction.rs:474 "a stale sidecar keeps dead links alive in the graph forever". So a file that becomes non-UTF-8 or unreadable after previously producing a sidecar leaves its stale .fm.spo/.md.spo in place: the sync diff records no retraction and its dead facts persist in the history graph, silently. Inconsistent with the crate's own loud-failure convention (malformed YAML at nquad.rs:521-524 prints and counts; helpers are literally named write_sidecar_loud/remove_sidecar_loud). Medium severity is justified: uncommon trigger, but persistent graph corruption with zero diagnostic — a genuine silent drop, not stylistic taste.

### 24. [MEDIUM] [silent-drops] Per-file data-graph parse error in validate doesn't count as a violation — gate passes

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:849

**Evidence:**
```
let data_graph = match InMemoryGraph::from_reader(
    &mut ttl.as_bytes(), &filepath.to_string_lossy(), &RDFFormat::Turtle, None, &ReaderMode::Strict,
) {
    Ok(g) => g,
    Err(e) => {
        eprintln!("  Parse error in {}: {}", filepath.display(), e);
        continue;
    }
};
```

**Fix sketch:** Unlike the frontmatter_to_turtle Err arm just above (main.rs:838-844) which increments total_violations and records the file, the data-graph parse (849-857) and RdfData load (858-863) arms print and `continue` without counting — a file whose extracted TTL can't even parse validates as passing, and cmd_validate returns true so the commit proceeds. Increment total_violations/failed_files in these arms too.

**Verifier:** CONFIRMED in the current working tree. At src/main.rs:849-857, a Strict-mode Turtle parse failure of a file's emitted data graph prints to stderr and `continue`s WITHOUT incrementing total_violations or failed_files. Since cmd_validate() returns true when total_violations == 0 (line 891-894, printing "all pass ✓" — total_files even includes the unparsed file since it was counted at line 846), a file whose frontmatter-derived Turtle cannot be parsed sails through the gate. Both callers treat the bool as a hard gate: hook_pre_commit (line 949, exit(1) on false — the commit lands anyway) and the dry-run save probe (line 686). The defect is not intentional design: the immediately preceding Err branch for frontmatter_to_turtle (lines 838-844) DOES count the error as a violation and records the file, and the function's own comment (lines 770-776) states the repo-ruled principle that "a gate that can't run must not pretend it passed". The same silent-pass pattern also exists in the sibling branches at 858-864 (RdfData load error) and 884-886 (ShaclProcessor::validate error), so the blast radius is slightly larger than the single cited line. Severity medium is justified: it is a real validation-gate bypass on the pre-commit path, but it only triggers when the emitter produces invalid Turtle (emitter bug or unescaped frontmatter content), not on ordinary bad user data — so medium, not high.

### 25. [MEDIUM] [correctness] Rule-4 'full IRI passthrough' double-encodes already-percent-encoded URLs (% -> %25)

**File:** src/resolve.rs:102

**Evidence:**
```
if raw.starts_with("http://") || raw.starts_with("https://") {
    return ResolveResult::Iri(format!("<{}>", crate::nquad::uri_encode_path(raw)));
}  // uri_encode_path (nquad.rs:74) maps '%' => "%25" unconditionally
```

**Fix sketch:** Skip '%' re-encoding for the http(s) passthrough lane (or only encode '%' when not followed by two hex digits). Failing scenario: frontmatter ObjectProperty value `https://en.wikipedia.org/wiki/Caf%C3%A9` emits `<https://en.wikipedia.org/wiki/Caf%25C3%25A9>` — a different URL than the author wrote, contradicting the module doc ("passed through unchanged", resolve.rs:27-32) and the `full_iri_preserves_special_characters` test, which only covers %-free IRIs. Same double-encode hits the validate path (extraction.rs:304).

**Verifier:** Confirmed in working tree: resolve.rs:102-103 (Rule-4 passthrough) runs the whole URL through nquad.rs uri_encode_path, which maps '%' -> "%25" unconditionally (nquad.rs:74, proven by its own test at nquad.rs:1317: "100%.md" -> "100%25.md"). An already-encoded URL like https://example.com/a%20b is emitted as <https://example.com/a%2520b> — a different IRI. This contradicts Rule 4's documented contract ("passed through unchanged", extractor responsible for correctness) and hits exactly the stated use case of machine-generated IRIs (claude-export). Both callers are live emit paths (nquad.rs:868, extraction.rs:304), so corruption lands silently in the graph, breaking dereference and cross-record joins. Medium severity is justified: silent IRI corruption, no crash, plain unencoded URLs unaffected.

### 26. [MEDIUM] [correctness] Comma-splitting of ObjectProperty values corrupts single URLs containing commas

**File:** src/nquad.rs:844

**Evidence:**
```
let values: Vec<&str> = object.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
```

**Fix sketch:** Don't split values that parse as a single http(s) IRI (or split only when the property is declared multi-valued). Failing scenario: an ObjectProperty value `https://en.wikipedia.org/wiki/Washington,_D.C.` becomes TWO values: `https://en.wikipedia.org/wiki/Washington` (a wrong IRI emitted into the graph) and `_D.C.` (rejected as a bare name -> error count). Same split duplicated in extraction.rs:277 (validate path), so validation blesses the same corruption.

**Verifier:** Confirmed in working tree at src/nquad.rs:844 (mirrored at extraction.rs:277 and nquad.rs:1071). The comma-split runs AFTER YAML list flattening (flatten_yaml emits one line per item), so even a properly authored YAML list item that is a single URL containing a comma (e.g. Wikipedia titles, Google Maps coordinate URLs) is bisected — there is no way to author a comma-containing URL intact. URLs are documented-supported input on this exact path: resolve.rs rule 4 passes through http(s):// values and percent-encodes 'real-world URL' characters, but the comma split happens upstream of that encoder. Corruption is silent: the first fragment emits as a valid-looking wrong IRI, the second as an Unresolved literal — no warning, and the validation path splits identically so it can't catch it. Medium severity is justified: silent data corruption with no workaround, but limited to the uncommon comma-in-URL subset; the declared-range (id-based) branch is unaffected.

### 27. [MEDIUM] [correctness] Relative markdown links with ../ or ./ segments are silently dropped as md.unresolvedLink (no path normalization before index lookup)

**File:** src/extraction.rs:424

**Evidence:**
```
let resolved = if dest.starts_with('/') { dest[1..].to_string() } else if !doc_dir.is_empty() { format!("{}/{}", doc_dir, dest) } else { dest.clone() };
if file_index.contains(&resolved) { ... linksTo ... } else { lines.push(format!("md.unresolvedLink | hasValue | {}", dest)); }
```

**Fix sketch:** Normalize before the index lookup (normalize_wikilink_path already collapses ./ and .. and lives one module over); also strip #fragments and percent-decode %20-style destinations. Failing scenario: `[thread](../Pursuit/thread.md)` in Soul/Journal/day.md resolves to the string `Soul/Journal/../Pursuit/thread.md`, which is never in file_index, so a perfectly valid link to an existing file emits `md.unresolvedLink` and the linksTo edge — the only document-reference edge since wikilink retirement — silently never exists.

**Verifier:** Confirmed at src/extraction.rs:424-441: resolution is a naive doc_dir+"/"+dest string concat with no ./ or ../ collapsing, checked by exact lookup against a file_index built from strip_prefix (clean paths only), so any valid relative link like ../SOUL.md or ./foo.md can never match and is emitted as md.unresolvedLink — losing the canonical linksTo edge (Rob-ruled THE document-reference edge per the in-code comment). Refutation failed decisively: the same file already ships normalize_wikilink_path (extraction.rs:38-66) which collapses . and .. segments and is used by the wikilink/frontmatter lane (nquad.rs:735); the markdown inline-link lane just doesn't call it, making this an internal inconsistency rather than a design choice. Mitigation noted: current fleet repos contain zero ../ or ./ links (grep-verified; AGENTS.md convention mandates root-relative links), and an unresolvedLink sidecar line does leave a trace. Severity medium stands because the branch is soft-launch-bound: relative links are the dominant form in external markdown corpora, and each one silently drops a graph edge.

### 28. [MEDIUM] [correctness] Base-layer retract removes triples still asserted by an untouched duplicate-id file (no cross-file awareness in the per-commit set diff)

**File:** src/spo_events.rs:1159

**Evidence:**
```
'-' if !clear_first => { ... store.remove(&quad) ... }  // base_final is built only from the commit's TOUCHED sidecars (old_triples.difference(&new_triples), lines 1131-1146); a triple independently asserted by an UNTOUCHED sidecar is removed anyway
```

**Fix sketch:** Before removing on net-retract, check whether any other live sidecar still resolves to the same triple (or reference-count Thing-plane facts). Failing scenario: files A and B both anchor soul.Note id `x` (duplicates enter history via merges — merge commits bypass the pre-commit identity gate — or pre-gate history, cf. task #87's stale-extract collisions). A commit deleting B diffs B's resolved set to empty, emitting retract events for `<Thing/x> a soul:Note` and every shared property fact, and the base layer/now view drop them even though A still declares them. The state-parity check (sync.rs:568-599) passes because base and derived are consistently wrong together; a full rebuild reproduces the same wrong result.

**Verifier:** Confirmed in working tree. Thing IRIs are minted path-independently from class+id (src/nquad.rs:377-382), so two files sharing an id emit byte-identical N-Quads lines (rdf:type via emit_file_anchor_nquads, plus same-valued kit facts). The per-commit diff (src/spo_events.rs:1101-1146) is scoped strictly to the commit's touched sidecars; an untouched duplicate-id file contributes nothing, so deleting one copy yields a '-' event and base_final '-' for triples the surviving file still asserts. In sync mode store.remove (line 1172-1174) deletes them from the base layer; in full-rebuild mode the '-' suppresses re-assertion (only '+' entries are written, lines 1155-1158) — the materialized now lies in both modes. Refutation attempts failed: the identity gate (src/main.rs:1054-1104) only guards git-lex saves against the current tree; history replay covers pre-gate commits, plain-git commits, and stale .lex/extract/ subtrees — and task #87 documents real identity-gate collisions from exactly that condition. Medium severity is fair: gated trigger, but silent data loss in the system-of-record graph with no accounting receipt.

### 29. [LOW] [dead-code] Unused dependency: regex crate is never referenced anywhere in the crate

**File:** Cargo.toml:27

**Evidence:**
```
regex = "1"  — `grep -rn "regex\|Regex" src/` finds ZERO code references across src/ (including both bins); the only hit is a stale comment at src/nquad.rs:481 "// Regex pattern for [[wikilinks]]." above a loop that contains no regex. There is no tests/ directory. A dependency can only be used via its crate name, so this is conclusively unused — leftover from the retired wikilink reader (Rob-ruled 2026-08-06).
```

**Fix sketch:** Delete `regex = "1"` from Cargo.toml [dependencies]; cargo build to confirm (it will — zero references).

**Verifier:** Confirmed: regex = "1" is declared at Cargo.toml:27 but the only case-insensitive occurrence of "regex" in any .rs file is a stale comment at src/nquad.rs:481; there is no tests/, benches/, examples/, or build.rs, and no feature/rename wiring. Empirically proven by removing the dependency line and running cargo check, which compiled clean (Cargo.toml then restored). Severity corrected downward: an unused dependency costs compile time and dependency surface but has no runtime or correctness impact, so it is hygiene-level, not medium.

### 30. [LOW] [dead-code] axum "ws" feature enabled but no WebSocket code exists anywhere

**File:** Cargo.toml:43

**Evidence:**
```
axum = { version = "0.8", features = ["ws"] } — `grep -rni "websocket\|WebSocketUpgrade\|::ws\|sse\|broadcast" src/` returns zero code hits. The serve binary's two subcommands are only `Viz` and `Sparql` (src/bin/git-lex-serve.rs:23-37); the WebSocket broadcast / `git lex display` push pipeline this feature served is gone.
```

**Fix sketch:** Drop the "ws" feature: `axum = "0.8"` (keep any features actually used — none of the current code needs ws). Compile-proof: feature-gated APIs can only be reached by naming them, and nothing does.

**Verifier:** Confirmed in working tree: Cargo.toml:43 enables axum "ws" but the sole axum consumer (src/bin/git-lex-serve.rs, 610 lines) has no WebSocket code at all — subcommands are only Viz and Sparql, no upgrade handler, no ws:: import, no SSE/broadcast. The only "WebSocket" mentions are two stale doc comments (file header + the Viz subcommand's --help text "HTTP + WebSocket on localhost"), which compound the finding as doc-drift. However, medium is not justified: no runtime defect or failure scenario exists; the cost is an unused dependency feature and misleading help text, fixed by removing one feature flag and two comment lines.

### 31. [LOW] [dead-code] tokio "signal" and "sync" features enabled but never used

**File:** Cargo.toml:47

**Evidence:**
```
tokio = { version = "1", features = ["rt-multi-thread", "macros", "signal", "sync"] } — `grep -rn "tokio::signal\|tokio::sync\|ctrl_c\|broadcast::" src/` returns zero hits. Only rt-multi-thread (#[tokio::main(flavor = "multi_thread")] at git-lex-serve.rs:236, Runtime::new at :600) and macros are used. signal/sync are leftovers from the removed WS-broadcast/ctrl-c server machinery.
```

**Fix sketch:** Reduce to features = ["rt-multi-thread", "macros"].

**Verifier:** Confirmed in working tree: Cargo.toml declares tokio features "signal" and "sync", but exhaustive grep of all .rs files (src/, src/bin/, tests) finds zero uses of tokio::signal, tokio::sync, ctrl_c, or any sync primitive (broadcast/mpsc/oneshot/watch/Notify/RwLock/Semaphore). Only rt-multi-thread (#[tokio::main] at git-lex-serve.rs:236, Runtime::new at :600), macros, and tokio::net (via axum feature unification) are used. Low severity is correct: feature unification means removal likely doesn't shrink the build — it's manifest hygiene, leftovers from the removed WS-broadcast/ctrl-c server code.

### 32. [LOW] [dead-code] append_substrate/remove_substrate: dead production functions shielded by #[allow(dead_code)], kept alive only by their own unit tests

**File:** src/kit.rs:197

**Evidence:**
```
#[allow(dead_code)]
pub(crate) fn append_substrate(path: &std::path::Path, name: &str) -> std::io::Result<()> { … }  (kit.rs:197-200) and #[allow(dead_code)] pub(crate) fn remove_substrate(…) (kit.rs:203-206). The ONLY callers in the entire crate are their own #[cfg(test)] tests at kit.rs:1351-1372 (append_substrate_creates_section, append_substrate_is_idempotent, remove_substrate_drops_entry). The substrates: key is only ever READ (read_repo_yml_substrates via harness/mod.rs:112); no CLI or install path writes it. Introduced in commit 5914c23 with substrate auto-detect and never wired.
```

**Fix sketch:** Delete both functions, their two #[allow(dead_code)] attributes, and the three tests at kit.rs:1351-1372 — or wire them into a real `substrates:` management path if one is planned. The generic append_repo_yml_list_item/remove_repo_yml_list_item helpers stay (used by the optional_kits pair).

**Verifier:** Verified in working tree: append_substrate/remove_substrate (src/kit.rs:197-206) are #[allow(dead_code)]-shielded pub(crate) functions whose only callers in the entire crate are their own #[cfg(test)] tests (kit.rs:1351-1372). The substrates: key is read-only in production (read_repo_yml_substrates -> harness/mod.rs:112 active_substrates); harness/mod.rs docs describe it as a hand-edited declarative override, and no CLI path writes it. The sibling pair append_optional_kit/remove_optional_kit IS wired (kit_cmds.rs:873/995), confirming this is genuinely unwired, not indirection. Introduced in 5914c23 (2026-06-06) and never connected since. The allow(dead_code) attribute suppresses the compiler's own detection while tests keep the code green — a legitimate dead-code finding for a prelaunch review, not style. However, it causes no runtime defect, so medium overstates it.

### 33. [LOW] [dead-code] body_text: dead per-file computation (full-content clones) discarded with `let _ = &body_text;` — remnant of the retired wikilink reader

**File:** src/nquad.rs:543

**Evidence:**
```
nquad.rs:509 `let body_text;` … the if/else at :511-534 assigns it three ways, two of which clone the ENTIRE file content (`body_text = content.clone();` at :531 and :533, `body_text = after_fm.to_string();` at :528), then :536-543: "// --- [[wikilink]] extraction: RETIRED (Rob-ruled 2026-08-06) --- … let _ = &body_text;". Nothing reads body_text — the variable, its assignments, and the body-slicing exist solely to be discarded, allocating a full copy of every .md/.txt file per generate_frontmatter_nquads run.
```

**Fix sketch:** Delete the body_text declaration, its three assignments, and the `let _ = &body_text;` line; keep the frontmatter YAML parse (which only needs `rest[..end]`). The retirement comment block can stay as one line if the teaching is wanted.

**Verifier:** Confirmed in working tree: src/nquad.rs:509 declares body_text, :528/:530/:533 assign it (two paths full content.clone(), one near-full after_fm.to_string()), and :543 `let _ = &body_text;` is the sole read — grep shows no other occurrence in the file. Nothing downstream (sidecar write, subject derivation) consumes it; the wikilink reader it fed was retired 2026-08-06 per the in-code comment. Genuine dead computation with a per-file full-content allocation, left over from the retirement. Severity downgraded: no correctness impact and trivially small allocations (markdown-sized files), so this is cleanup-grade dead code, not medium.

### 34. [LOW] [dead-code] git-lex-serve module header advertises a WebSocket server and an SSE 'listen server' that no longer exist

**File:** src/bin/git-lex-serve.rs:1

**Evidence:**
```
//! git lex-serve — HTTP + WebSocket server for git-lex knowledge graphs.\n//!\n//! Bundles the viz server (D3 graph explorer) and the listen server (SSE\n//! squad notifications) into a single binary. (lines 1-4) — but the Commands enum (lines 23-37) has exactly two variants, Viz and Sparql; there is no listen subcommand, no SSE code, and no WebSocket code anywhere in the file or crate.
```

**Fix sketch:** Rewrite the header: "HTTP servers for git-lex knowledge graphs: viz (D3 graph explorer) and sparql (W3C SPARQL endpoint + Swagger)."

**Verifier:** Confirmed in the working tree: src/bin/git-lex-serve.rs lines 1-4 advertise "HTTP + WebSocket server" and a "listen server (SSE squad notifications)", but the Commands enum (lines 23-37) has only Viz and Sparql variants, every route in the binary is plain HTTP GET/POST, and a crate-wide search finds no WebSocket handler, SSE, or broadcast code anywhere (Cargo.toml's unused axum "ws" feature flag is the only vestige). The stale "HTTP + WebSocket" claim also repeats in the Viz variant's doc comment (line 25), which reaches users via --help. Genuine doc-drift, not taste; low severity is justified since it is misleading documentation with no runtime effect.

### 35. [LOW] [dead-code] generate_frontmatter_nquads doc-comment still claims body-wikilink extraction and commit-message wikilink scanning — both retired inside the same function

**File:** src/nquad.rs:426

**Evidence:**
```
/// Extract frontmatter and body wikilinks from all .md/.txt files in the\n/// repo into the "now" graph. Also writes `.fm.spo` sidecars and scans\n/// commit messages for wikilinks. (426-428) — contradicted by the function body itself: :536 "--- [[wikilink]] extraction: RETIRED (Rob-ruled 2026-08-06) ---" and :619-621 "Commit-message [[wikilink]] scanning: RETIRED with the wikilink reader". Same staleness in the inner comment at :446-451 ("body wikilinks/mentions … are also here") and :481-483 ("// Regex pattern for [[wikilinks]]. // @mentions removed …" — no regex exists below, and the wikilink loop it introduced is gone).
```

**Fix sketch:** Update the fn doc to: extracts frontmatter, writes .fm.spo sidecars, emits the now graph; body links come from extraction.rs markdown links. Delete the :481-483 regex/mentions comment and trim :446-451.

**Verifier:** Confirmed in working tree: doc-comment at src/nquad.rs:426-428 claims body-wikilink extraction and commit-message wikilink scanning, but both are explicitly retired inside the same function (tombstones at :536-543 with `let _ = &body_text;`, and :619-621). Inner comments at :446-451 ("wikilinks, mentions, etc are also here") and :481-483 ("Regex pattern for [[wikilinks]]" with no regex below) are likewise stale. Only the .fm.spo sidecar claim in the doc-comment remains true. Doc actively contradicts the Rob-ruled 2026-08-06 retirement; low severity is correct since no runtime behavior is affected.

### 36. [LOW] [dead-code] spo_events module comment points at a Situation/ document that does not exist in this repo

**File:** src/main.rs:42

**Evidence:**
```
// .spo event stream — git-aware change detector for .spo sidecars. Used by\n// orphan cleanup (pre-commit hook) and history graph ingest (rebuild +\n// incremental). See Situation/2026-04-09-history-graph-temporal-ledger.md §11\n// for the phase plan this module is the foundation for. (main.rs:42-45) — there is no Situation/ directory anywhere in /Users/rob/repos/repolex-ai/git-lex (repo root contains only Cargo.lock, Cargo.toml, docs, LICENSE, README.md, src, target), so the pointer is dangling for any reader of this repo. (It also carries the retired 'ledger' naming.)
```

**Fix sketch:** Point at a doc that exists (e.g. docs/history.md) or drop the reference sentence.

**Verifier:** Confirmed: src/main.rs:42-45 (and a second occurrence at main.rs:964) reference Situation/2026-04-09-history-graph-temporal-ledger.md, and no Situation/ directory exists anywhere in the git-lex repo (root: Cargo.lock, Cargo.toml, docs, LICENSE, README.md, src, target; docs/ is user-facing only). The document actually lives in the private squad repo at /Users/rob/repos/7R1PL3F0R3E/7R1PL3F0RC3/Squad/Situation/ (verified at /Users/rob/repos/7R1PL3F0RC3/7R1PL3F0RC3/Squad/Situation/2026-04-09-history-graph-temporal-ledger.md), so the pointer is an unqualified cross-repo reference that is dangling for any reader of git-lex itself — exactly the doc-drift the finding claims. The retired 'ledger' naming in the referenced filename is also accurate. Comment-only, no behavioral impact: low severity is justified.

### 37. [LOW] [structure] cmd_extract walks and re-reads the entire .lex/extract/ tree twice in one function

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:954

**Evidence:**
```
main.rs:1019 `let mut stack = vec![root.join(".lex").join("extract")];` (v1 write-gate, reads every .spo via fs::read_to_string at main.rs:1028) and main.rs:1065 `let mut stack = vec![root.join(".lex").join("extract")];` (identity gate, re-reads the same files at main.rs:1079). cmd_extract is 206 lines (main.rs:954-1159) holding four distinct gates: sidecar cleanup, frontmatter extraction, the v1 sidecar write-gate, and the Law-3/Law-6 identity gates.
```

**Fix sketch:** One walk collecting `Vec<(rel_path, lines)>` feeding both gates (the identity gate already builds exactly this as `all_sidecars`, main.rs:1064 — the write-gate can consume it too). Then move the gate block out of main.rs into a `save_gates.rs` (or into spo_events.rs, which owns the sidecar format), leaving cmd_extract as orchestration.

**Verifier:** Evidence holds exactly as cited: two copy-pasted walker loops over .lex/extract/ (main.rs:1019 and 1065) each fs::read_to_string the same sidecar files, inside a 206-line cmd_extract (954-1159) carrying four gates. But severity "high" is refuted: no state changes between the walks (extraction finishes at line 1003), so there is no correctness/TOCTOU hazard; the redundant I/O is sub-millisecond on realistic repos in a pre-commit path; and the two gates consume different views (all .spo vs .fm.spo-only with derive_file_subjects), so only the traversal — not the parsing — is shareable. What remains is a maintainability issue (walkers that must stay in sync, multi-responsibility function), a behavior-neutral refactor, not a defect with a failure scenario.

### 38. [LOW] [structure] settings.json env-block schema is known in two modules: main.rs reads what harness/claude.rs writes

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:633

**Evidence:**
```
main.rs:632-638 (`resolve_agent_identity` fallback 3) parses `.claude/settings.json` → `env` → `GIT_AUTHOR_NAME`/`GIT_AUTHOR_EMAIL` by hand, while the writer of that exact block lives in harness/claude.rs:420-421 (`env.insert("GIT_AUTHOR_NAME".to_string(), …)` inside `setup_substrate_claude`). The identity-schema knowledge (which file, which keys) is split across an unrelated module boundary — the .env retirement (kit_cmds.rs:464-468) shows this block's location has already migrated once.
```

**Fix sketch:** Move the settings.json identity READ into harness/claude.rs (e.g. `pub(crate) fn read_identity_env(root) -> Option<(String,String)>`) so writer and reader of the env block live in one file; resolve_agent_identity calls it as tier 3.

**Verifier:** Verified in working tree: main.rs:632-642 hand-parses .claude/settings.json env → GIT_AUTHOR_NAME/GIT_AUTHOR_EMAIL while harness/claude.rs:419-423 writes that exact block, with no shared constant/struct between the modules. The kit_cmds.rs legacy .env sweep proves the identity block's location already migrated once and its comment records a real prior bug of this class (.env silently winning over settings.json). Mitigating factor (keys are git-standard names, env block is Claude Code's schema, and fallback 3 is legacy-only behind env + repo.yml) keeps it at low severity, but the split-schema coupling is a genuine structural defect, not taste.

### 39. [LOW] [structure] main.rs residue: create/save/query/validate/extract handlers (~1,100 lines) still inline while sibling commands got modules

**File:** /Users/rob/repos/repolex-ai/git-lex/src/main.rs:291

**Evidence:**
```
The established pattern is one module per command family — init.rs (`cmd_init`), sync.rs (`cmd_sync`), kit_cmds.rs (`cmd_kit_update/add/remove`), verify.rs — but main.rs still holds full bodies: cmd_list + resolve_doctype_across_kits + DoctypeError + cmd_create (main.rs:291-586), resolve_agent_identity + cmd_save (main.rs:588-742), cmd_validate (746-901), hook_pre_commit + cmd_extract (921-1159), run_query + cmd_query (1165-1377), cmd_nuke (1432+). Four of these exceed 150 lines: cmd_extract 206, cmd_create 171, run_query 156, cmd_validate 156.
```

**Fix sketch:** Three moves complete the existing modularization: `create.rs` (cmd_create + resolve_doctype_across_kits + DoctypeError + cmd_list), `save.rs` (cmd_save + resolve_agent_identity + hook_pre_commit + cmd_extract + cmd_validate — the whole write path the pre-commit hook drives), `query.rs` (cmd_query + run_query). main.rs shrinks to Cli/Commands + dispatch + store-open/migrate helpers (~450 lines).

**Verifier:** Evidence verified in working tree: init.rs/sync.rs/kit_cmds.rs/verify.rs each export their command family and main() dispatches thinly to them, while main.rs (1,599 lines) still inlines cmd_list/cmd_create/cmd_save/cmd_validate/cmd_extract/run_query/cmd_query/cmd_nuke plus helpers (DoctypeError, resolve_doctype_across_kits, resolve_agent_identity, hook_pre_commit) across lines 291-1536 — roughly 1,100 lines of residue. Size claims check out (cmd_extract ~207 lines, run_query ~156, cmd_validate ~175, cmd_create ~196; finding's counts were within a few lines). Minor line-anchor drift in the finding (cmd_create starts at 416, not inside 291-586) does not change the substance. This is a real half-finished-refactor inconsistency, not pure taste, and 'low' severity is exactly right since nothing misbehaves.

### 40. [LOW] [structure] Long-function inventory outside main.rs (>150 lines, brace-counted) — the remaining decomposition backlog

**File:** /Users/rob/repos/repolex-ai/git-lex/src/sync.rs:21

**Evidence:**
```
Measured on the working tree (main @ fc4f84c; note the review brief's "main.rs ~4.3k lines" predates the merged re-anchor modularization — main.rs is now 1,599): nquad.rs:652 emit_spo_line_nquads 451; spo_events.rs:890 onegraph_walk_engine 351; sync.rs:21 cmd_sync 344; kit_cmds.rs:294 cmd_kit_update 315; sync.rs:366 sync_onegraph_phase 236; git2_nquads.rs:149 generate_git2_nquads 234; extraction.rs:127 frontmatter_to_turtle 224; verify.rs:77 run_verify 219; shacl.rs:147 generate_shapes_from_store 203; bin/git-lex-serve.rs:237 run_viz_server 184 (route closures — flatten into named handler fns like the sparql server's query_server module already does). Layering elsewhere is clean: the serve binary imports only the public lib API (serve.rs:8, serve.rs:441-444), and store-open (lib.rs store_path_at/open_store_read_only_at + main.rs open_or_create_store) and repo.yml reading (lib.rs RepoYml, "the ONE reader") are each single-authority.
```

**Fix sketch:** Not all ten need splitting; the ones with named internal phases (cmd_sync's phase blocks, onegraph_walk_engine's per-commit closure at spo_events.rs:1066 context, run_viz_server's six inline route closures) decompose along comments that already exist.

**Verifier:** All ten function-length measurements reproduce exactly on the working tree (main @ fc4f84c) at the exact cited file:line locations — sync.rs:21 cmd_sync 344, nquad.rs:652 emit_spo_line_nquads 451, spo_events.rs:890 onegraph_walk_engine 351, kit_cmds.rs:294 cmd_kit_update 315, sync.rs:366 sync_onegraph_phase 236, git2_nquads.rs:149 234, extraction.rs:127 224, verify.rs:77 219, shacl.rs:147 203, bin/git-lex-serve.rs:237 run_viz_server 184. The actionable sub-suggestion is grounded: run_viz_server is inline route closures while the same binary already has the named-module pattern (mod query_server at git-lex-serve.rs:435). Secondary layering claims verified (serve binary imports only public lib API at git-lex-serve.rs:8; lib.rs store_path_at/open_store_read_only_at and RepoYml 'the ONE reader' are single-authority). One minor citation slip: 'serve.rs' should be 'bin/git-lex-serve.rs' (no src/serve.rs exists), but the referenced content is real. This is a structure-review inventory within the review's explicit structural remit, honestly scoped as a decomposition backlog with severity low — appropriate, since it claims no correctness defect.

### 41. [LOW] [doc-drift] git-lex-serve module header claims a "listen server (SSE squad notifications)" that does not exist

**File:** src/bin/git-lex-serve.rs:3-4

**Evidence:**
```
"Bundles the viz server (D3 graph explorer) and the listen server (SSE squad notifications) into a single binary." — the Commands enum (lines 23-37) has exactly two subcommands, Viz and Sparql; no SSE/listen code exists anywhere in the file (only TCP `listener` variables match a grep for "listen").
```

**Fix sketch:** Header should say: bundles the viz server and the W3C SPARQL protocol endpoint (Task 2 Part B).

**Verifier:** Confirmed in the working tree: src/bin/git-lex-serve.rs:3-5 claims the binary bundles a "listen server (SSE squad notifications)", but the Commands enum (lines 23-37) has only Viz and Sparql, and a grep of the entire src/ tree finds no SSE, text/event-stream, or notification code anywhere — the only "listen" hits are TcpListener plumbing and "Port to listen on" arg docs. Genuine doc-drift, not a rename artifact (Sparql is a query endpoint, not a notification stream). Severity downgraded: it is a two-line module doc comment with no functional impact, and the clap help strings directly below correctly describe the real subcommands.

### 42. [LOW] [doc-drift] resolve_frontmatter_value doc claims body wikilink/@mention resolvers exist and emit md:mentions

**File:** src/resolve.rs:67-70

**Evidence:**
```
"Body-text `[[wikilinks]]` and `@mentions` have their own resolvers because they serve a different purpose (ambient cross-references in prose, emitting `md:linksTo` and `md:mentions` respectively)." — no mentions resolver or md:mentions emitter exists anywhere in src/ (grep hits are comments only); nquad.rs:482 says "@mentions removed" and nquad.rs:536 retires the wikilink reader.
```

**Fix sketch:** Replace with: this is the only resolution path for frontmatter ObjectProperty values; body links are markdown links handled in extraction.rs.

**Verifier:** Confirmed doc-drift. src/resolve.rs:68-70 claims body-text [[wikilinks]] and @mentions "have their own resolvers... emitting md:linksTo and md:mentions respectively", but in the current working tree: (a) nquad.rs:482-483 explicitly documents "@mentions removed" and no md:mentions emitter exists anywhere in src/ (all grep hits are comments); (b) nquad.rs:536-543 documents wikilink extraction RETIRED (Rob-ruled 2026-08-06) — body wikilinks are plain prose, and the only md:linksTo wikilink path left is historical-sidecar replay, not a body-text resolver. Both halves of the sentence describe removed architecture. Refutation attempts failed: extraction.rs has no mentions walker (line 275 is a historical comment), and spo_events.rs:339 "mentions + wikilinks" is itself a stale lane-list comment. Low severity is justified: misleading doc comment only, no runtime defect.

### 43. [LOW] [doc-drift] Unreachable "one graph" empty-result hint in run_query gives wrong advice for the live view

**File:** src/main.rs:1287-1289

**Evidence:**
```
`if store_type.starts_with("one graph") { println!("(nothing synced yet? run `git lex sync` to build the store)") }` — run_query has exactly one caller (main.rs:1368), which always passes `format!("live working-tree view: {} git + {} frontmatter triples...")`, so the branch can never fire; and the Query help (main.rs:79-81) states "This command does not read the synced store", so the sync hint would be wrong advice even if reachable.
```

**Fix sketch:** Delete the branch, or replace with a live-view-appropriate hint (e.g. "no documents with frontmatter found in the working tree").

**Verifier:** Confirmed in working tree: run_query (src/main.rs:1165) has exactly one caller (main.rs:1368) which always passes a store_type starting with "live working-tree view: ...", so the `starts_with("one graph")` branch at main.rs:1287-1289 is unreachable dead code. Additionally, the hint's advice ("run `git lex sync`") contradicts the command's own help text (main.rs:79-81: "This command does not read the synced store") — the live view is rebuilt fresh from git2 nquads + frontmatter + .lex/*.nq at main.rs:1341-1365, so sync would not affect its results. Genuine doc-drift/dead-code defect, but with zero current user impact since it can never print; low severity is correct.

### 44. [LOW] [doc-drift] extraction.rs header lists removed function generate_git_nquads as living in nquad.rs

**File:** src/extraction.rs:5-6

**Evidence:**
```
"The big N-Quad *generators* (`generate_git_nquads`, `generate_frontmatter_nquads`, `load_lex_nquads`) live in `nquad.rs`." — nquad.rs:11-14 says "the old shell-out `generate_git_nquads` (`git:` vocab, plus the write-only changeset/blame/language layers nothing consumed) was removed at the git2 cutover"; grep confirms no definition exists.
```

**Fix sketch:** Drop generate_git_nquads from the list (git layer is generate_git2_nquads in git2_nquads.rs).

**Verifier:** Confirmed: src/extraction.rs:5-6 lists generate_git_nquads as living in nquad.rs, but nquad.rs:11-14 states that function was removed at the git2 cutover (replaced by git2_nquads.rs), and grep over src/ and tests/ shows no definition or caller — only three doc-comment mentions. The extraction.rs header actively misdirects readers to a deleted function; the correct pointer would be git2_nquads. Pure doc drift with no behavioral impact, so claimed severity of low is justified.

### 45. [LOW] [doc-drift] Stale Day-48 NOTE claims the two type-emitters are still drifted; the unification it asks for has landed

**File:** src/extraction.rs:10-14

**Evidence:**
```
"NOTE(w4r3z, Day 48): two type-emitters in two files have DRIFTED apart ... `frontmatter_to_turtle` (here, capitalizes first letter) ... Update or remove this comment when that lands." — frontmatter_to_turtle no longer capitalizes: extraction.rs:171-183 says "Now BOTH call `resolve_class_segment`, the single rule anchored to the kit's declared classes" and the code calls `crate::ontology::resolve_class_segment(...)`.
```

**Fix sketch:** Remove the NOTE per its own instruction ('Update or remove this comment when that lands').

**Verifier:** Confirmed in the working tree: the Day-48 NOTE at src/extraction.rs:10-14 still claims the two type-emitters are drifted and that frontmatter_to_turtle capitalizes the first letter, but the unification it asks for has landed — both frontmatter_to_turtle (extraction.rs:177) and the nquad-path emitter (nquad.rs:783) now call crate::ontology::resolve_class_segment, and the inline comment at extraction.rs:166-175 explicitly documents that the capitalize-guess was removed. The NOTE's own instruction ("Update or remove this comment when that lands") is triggered, making it stale doc-drift that falsely reports the B1 bug as still open. Low severity is appropriate: misleading comment, no behavioral defect.

### 46. [LOW] [doc-drift] cmd_create comment hardcodes the soul namespace for document URIs; the base is derived per repo

**File:** src/main.rs:554

**Evidence:**
```
"// Document URI = https://repolex.ai/soul/{path} — matches the scheme used by the nquad generator" — resource_uri (src/git.rs:105-120, 159-166) derives the base from repo.yml via `git_lex::resource_base_at` ("kit short name, else repo name; NEVER hardcoded — Rob-ruled 2026-07-28"), so a non-soul-kit repo mints e.g. https://repolex.ai/<kit-or-repo-name>/{path}.
```

**Fix sketch:** Say "Document URI = <derived a-box base>/{path} (resource_uri; soul-kit repos get https://repolex.ai/soul/...)".

**Verifier:** Confirmed in the working tree: src/main.rs:554 comment claims "Document URI = https://repolex.ai/soul/{path}", but the adjacent call to resource_uri (src/git.rs:159-166) derives its base per-repo from repo.yml via resource_base()/resource_base_at (src/git.rs:105-120, documented "NEVER hardcoded — Rob-ruled 2026-07-28"). In a non-soul-kit repo the minted URI is https://repolex.ai/<kit-or-repo-name>/{path}, so the comment states a wrong, hardcoded scheme. Code behavior is correct; the drift is comment-only, so low severity is justified.

### 47. [LOW] [doc-drift] cmd_save call-site comment describes the pre-C23 two-source identity resolver, omitting repo.yml

**File:** src/main.rs:653-655

**Evidence:**
```
"// Resolve the agent's identity. Tries env first (squad-repo case where the agent's soul session injects GIT_AUTHOR_*) then settings.json (soul-repo case)." — the resolver it calls documents THREE sources with repo.yml second and authoritative over settings.json (main.rs:590-611: "THREE sources, in precedence order (C23 fix, Day 40 — the resolver is now 3-of-3, not 2-of-3)"; repo.yml read at main.rs:625-630).
```

**Fix sketch:** Update the call-site comment to name all three sources (env → repo.yml → settings.json) or just point at resolve_agent_identity's doc.

**Verifier:** Verified in working tree: src/main.rs:652-655 comment describes a two-source resolver (env then settings.json), but resolve_agent_identity (main.rs:590-643) documents and implements three sources with .lex/repo.yml as source 2, authoritative over settings.json (read at 625-630). The cmd_save error message at line 662 itself lists repo.yml as the primary fix, contradicting the call-site comment. Real doc-drift from the C23 Day-40 fix; behavior is correct so low severity is justified.

### 48. [LOW] [doc-drift] SPO extractor-suffix table lists deleted `cc` JSONL extractor as current and mislabels `md` as "mentions + wikilinks"

**File:** src/spo_events.rs:337-340

**Evidence:**
```
"Current extractors: - `fm` : frontmatter ... - `md` : markdown links (tree-sitter walker, mentions + wikilinks) - `cc` : claude-code JSONL sessions (claude-export kit)" — the JSONL extractor was deleted (main.rs:1004-1008: "The .jsonl session extractor ran here 2026-04→08 ... Deleted Rob-ruled 2026-08-01"), and the md extractor emits markdown-link lines only (extraction.rs:433-438: "md.internalLink retired with the wikilink reader"; mentions removed).
```

**Fix sketch:** Relabel: fm/md are current (md = tree-sitter markdown links → linksTo); cc is a historical suffix kept so cleanup still globs legacy sidecars.

**Verifier:** Confirmed in working tree: spo_events.rs:337-340 lists `cc` under "Current extractors" but the JSONL extractor was deleted (main.rs:1005-1008, "Deleted Rob-ruled 2026-08-01"), and describes `md` as "mentions + wikilinks" while extraction.rs:411-453 emits only markdown-link lines (externalLink/linksTo/unresolvedLink) — the wikilink reader and @mentions are both retired per in-code comments (extraction.rs:433-437, nquad.rs:482). Keeping "cc" in the SPO_EXTRACTOR_SUFFIXES constant for stale-sidecar cleanup may be deliberate, but the comment's "Current extractors" claim is genuine doc drift with no runtime effect — low severity is justified.

### 49. [LOW] [doc-drift] Swagger-visible QueryBody doc names a nonexistent `lex:` prefix and misses the real injected set

**File:** src/bin/git-lex-serve.rs:469-470

**Evidence:**
```
"/// SPARQL text. Standard prefixes (rdf/rdfs/owl/xsd, git:/lex:/fm: + /// the installed kit's prefix) are pre-declared." — the actual injected defaults (src/lib.rs:482-491) are git:, git-lex:, git2:, md:, fm:, rdf:, rdfs:, owl:, xsd:; there is no `lex:` prefix anywhere. This doc renders in the public Swagger UI schema.
```

**Fix sketch:** List the real set: rdf/rdfs/owl/xsd, git:, git-lex:, git2:, md:, fm:, plus the installed kit's prefix (matches docs/queries.md).

**Verifier:** Confirmed in working tree: src/bin/git-lex-serve.rs:469-470 QueryBody doc (rendered in Swagger via ToSchema) claims prefixes "git:/lex:/fm:" are pre-declared, but the actual injection path (/sparql run → w3c_query → add_prefixes_at, src/lib.rs:482-491) declares git:, git-lex:, git2:, md:, fm:, rdf:, rdfs:, owl:, xsd: + kit prefix. No `lex:` prefix exists anywhere in src/ (grep confirms), and the substring-based injection cannot rescue a `lex:`-using query (matching requires the query to contain "GIT-LEX:", not the reverse) — so a user following the doc gets an undeclared-prefix parse error, and three real prefixes (git-lex:, git2:, md:) are undocumented. Doc-only defect on a public API schema; low severity is justified.

### 50. [LOW] [silent-drops] init identity commits swallowed — 'git lex init' and 'git lex identity' commit failures invisible

**File:** /Users/rob/repos/repolex-ai/git-lex/src/init.rs:597

**Evidence:**
```
for p in &identity_paths {
    let _ = Command::new("git").args(["add", p]).status();
}
let _ = Command::new("git").args(["commit", "-m", "git lex identity"]).status();
```

**Fix sketch:** The genesis_sha/soulId identity commit result is fully discarded (and the setup-files commit at init.rs:533-536 only prints on success, silent on failure — realistic outside a Claude Code session where no git user.name is configured and `git commit` fails). Identity is the anchor Pool joins on; it staying uncommitted breaks soul portability with zero signal. Check status.success() and warn/exit like the 'Initial content' branch at init.rs:549-555 already does.

**Verifier:** Evidence confirmed at init.rs:593-598 in the working tree: git add and the 'git lex identity' commit both discard exit status via `let _`, and init proceeds to print success lines and exit 0 even if the commit fails. A failure there is never a benign no-op (the block only runs when identity files actually changed), and the same function is fail-loud everywhere else (exit(1) on hook install and repo.yml write, warning on the Initial-content commit), so the swallow is a genuine silent-drop inconsistency, not taste. However, 'invisible' is overstated: .status() inherits stdio so git's error text does print (only the exit code is ignored), the genesis_sha/soulId data survives on disk, and sync-time ensure_genesis_recorded() plus kit-update heal_soul_id() self-heal the file content — so the impact is a misleading exit-0 and uncommitted files riding into the next commit, not lost identity. Real defect, but severity is low, not medium.

### 51. [LOW] [silent-drops] Empty git/blobHash literal silently emitted when file is untracked or repo discovery fails

**File:** /Users/rob/repos/repolex-ai/git-lex/src/nquad.rs:505

**Evidence:**
```
}).unwrap_or_default();
... (emitted at nquad.rs:587-590)
nq.push_str(&format!(
    "{} <https://repolex.ai/ontology/git-lex/git/blobHash> \"{}\" {} .\n",
    subjects.file_uri, blob_hash, graph
));
```

**Fix sketch:** blob_hash falls back to "" (untracked new file, or `git2::Repository::discover(".")` failing at nquad.rs:464 — note it discovers from CWD while `root` is a parameter) and the emitter asserts `git/blobHash ""` as a fact with no warning. Either omit the triple when the hash is unknown or warn once; an empty-string hash is a silently wrong graph fact consumers may join on.

**Verifier:** Confirmed in working tree: nquad.rs:495-505 collapses untracked-file and repo-discovery-failure cases to "" via unwrap_or_default(), and lines 587-590 emit git/blobHash "" unconditionally with no guard or warning. Reachable in practice: git lex sync (sync.rs:307) and the in-memory store path (main.rs:1349) run this over walk_repo_docs' filesystem walk, so a doc created but not yet saved is in neither index nor HEAD and gets blobHash "" in the store. Empty literal is a false assertion (all untracked files share the same "" value, enabling spurious joins), not a stylistic issue; correct behavior is to omit the triple. Severity low is right: no in-repo consumer of blobHash exists, the pre-commit extract path (after git add -A) always has index entries, and the bad triple self-heals on the next post-save sync.

### 52. [LOW] [silent-drops] auto_commit_snapshot: failed `git add -A` + `--allow-empty` commit prints false 'Auto-committed working tree' receipt before nuke

**File:** /Users/rob/repos/repolex-ai/git-lex/src/git.rs:336

**Evidence:**
```
let _ = Command::new("git").args(["add", "-A"]).status();
let msg = format!("git lex auto-snapshot: {}", reason);
let commit = Command::new("git").args(["commit", "-m", &msg, "--allow-empty"]).output();
match commit {
    Ok(o) if o.status.success() => {
        println!("Auto-committed working tree before {}.", reason);
```

**Fix sketch:** If `git add -A` fails, `--allow-empty` guarantees the commit still succeeds with nothing staged, and the user is told their working tree was snapshotted right before the destructive nuke proceeds. Check the add's exit status; drop --allow-empty or fail the snapshot claim when add failed.

**Verifier:** CONFIRMED at src/git.rs:336-348. The `git add -A` exit status is discarded (`let _`), and `--allow-empty` makes the subsequent commit exit 0 even when nothing was staged — reproduced empirically: dirty tree + nothing staged → commit succeeds, code prints "Auto-committed working tree before pre-nuke." while changes remain uncommitted. The function is only reached when `status --porcelain` is non-empty (line 331 guard), so the success receipt is definitively false in that path; a dirty-submodule tree triggers the same false receipt with no add failure at all. This contradicts both the function's own doc ("Errors are reported but not fatal" — here the error is masked as success) and the nuke banner's promise that uncommitted work is snapshotted first. Severity low is correct: add-fails-but-commit-succeeds is rare, and blast radius is narrow (nuke deletes only .lex/; other uncommitted work is swept into the follow-up "git lex nuke" commit; re-init only removes re-fetchable kit dirs).

### 53. [LOW] [silent-drops] Store open failure misdiagnosed as 'no store found — run git lex sync'

**File:** /Users/rob/repos/repolex-ai/git-lex/src/lib.rs:62

**Evidence:**
```
if path.exists() {
    return Store::open_read_only(&path).ok();
}
... (consumer, src/bin/git-lex-serve.rs:222-224)
if open_store_read_only().is_none() {
    eprintln!("No knowledge graph store found.");
    eprintln!("Run 'git lex sync' first to build the store.");
```

**Fix sketch:** `.ok()` collapses 'store exists but failed to open' (corrupt store, held lock, oxigraph version bump) into the same None as 'store absent', so viz/sparql tell the user to run `git lex sync` — which won't fix an open error and sends them down the wrong path. Return Result (or log the open error before mapping to None) so the two cases print differently.

**Verifier:** Confirmed in the working tree. lib.rs:59-73 checks path.exists() before Store::open_read_only(&path).ok(), so reaching None from that branch means a store directory EXISTS but failed to open (corruption, permissions, RocksDB error) — and .ok() discards the error (same on line 70 for the legacy path). All consumers then misdiagnose: git-lex-serve.rs:222-224 prints "No knowledge graph store found. Run 'git lex sync' first" and exits; :245 expects with the same advice; :484-488 returns 503 "no synced store found"; :554 health reports store:false. The RocksDB error string never surfaces, so an exists-but-unopenable store is reported as absent with possibly-wrong remediation. Not stylistic — the exists() guard shows the code had the distinguishing information and dropped it. Low severity is justified: read-path diagnostics only, no data loss, and a sync rebuild may incidentally fix some cases.

### 54. [LOW] [silent-drops] kit template write swallowed but still counted as updated

**File:** /Users/rob/repos/repolex-ai/git-lex/src/kit_cmds.rs:249

**Evidence:**
```
fs::write(&template_path, &tmpl).ok();
templates_updated += 1;
```

**Fix sketch:** Increment templates_updated only when the write succeeds (and print the error otherwise) — kit-add/kit-update's reported template count can be a lie, leaving stale __Class.md templates that then scaffold docs with retired keys.

**Verifier:** Verified in working tree: kit_cmds.rs:249-250 discards the fs::write result with .ok() then unconditionally increments templates_updated. The count is returned (doc comment promises "number of templates written") and printed to the user at kit_cmds.rs:137-138 as "N class template(s) regenerated." — so a failed write (read-only tree, permissions, disk full) is silently counted and reported as success. Real silent-drop defect, not style. Severity low is correct: narrow failure window (dir usually just created), no data corruption, self-heals on next kit-update.

### 55. [LOW] [silent-drops] nuke: pre-commit hook removal failure swallowed — dead hook keeps firing after 'git-lex is no longer active'

**File:** /Users/rob/repos/repolex-ai/git-lex/src/hooks.rs:211

**Evidence:**
```
if trimmed.is_empty() || trimmed == "#!/bin/sh" || trimmed == "#!/bin/bash" {
    fs::remove_file(&hook_path).ok();
} else {
    fs::write(&hook_path, &cleaned).ok();
}
```

**Fix sketch:** remove_hook() is called from cmd_nuke (main.rs:1472) which ends with 'git-lex is no longer active in this repo.' If the remove/rewrite fails, the pre-commit hook still invokes `git lex extract` against a nuked repo and every future commit errors, with no hint at nuke time. Report the fs error and tell the user to delete .git/hooks/pre-commit manually. Same-class low: registry writes in lib.rs:365 (`writeln!(file, "{}", canonical).ok()`) and lib.rs:388 (`fs::write(&reg, ...).ok()`) silently leave ~/.lex/repos missing or stale entries for multi-repo serve.

**Verifier:** Verified in working tree: hooks.rs remove_hook() swallows all failures (.ok() on remove_file at line 211 and write at line 213, plus silent return on unreadable hook at 197-199) and returns (), so cmd_nuke (main.rs:1472) unconditionally prints "git-lex is no longer active in this repo." (line 1533) even when the managed section survives. The leftover hook runs `git-lex hook pre-commit || exit 1`, which in a nuked repo resurrects .lex/extract/ or fails validation and blocks every commit. Every other step in cmd_nuke surfaces its errors; hook removal is the only silent one, and install_hook's own doc comment (lines 93-96) already establishes that swallowed hook failures with printed success are defects in this crate. Severity low is justified: trigger requires unusual permissions (hooks dir/file not writable), but the failure is silent and user-facing when it hits.
