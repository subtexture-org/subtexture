# git-lex lifecycle: current behavior matrix (empirical, 2026-08-13)

Observations only. Measured against the installed `git-lex 0.1.0` binary in a
disposable clone of the W4R3Z soul repo (baseline commit `035dbc4e`, "Day 60").
The clone has been deleted; every path below refers to the scratch clone root.

## Surfaces

Every claim is tagged with the surface it was measured on:

- **[STORE]** — the synced persistent store (`.lex/_ignore/oxigraph`), queried
  through `git-lex serve sparql --port 7899` via
  `curl -X POST http://127.0.0.1:7899/sparql` with `Content-Type:
  application/sparql-query`. Graphs seen there:
  `NamedGraph/now` (current state), `LexHistoryGraph` (SpoEvents reified with
  RDF 1.2 triple terms via `rdf:reifies`, direction via
  `git-lex:assertedIn` / `git-lex:retractedIn`), plus `NamedGraph/commits`,
  `NamedGraph/filetree/<HEAD-sha>`, `NamedGraph/repo-ontology`, `repo`, `refs`.
- **[WT]** — the live working-tree view: `git lex query "<SPARQL>"`, which
  re-extracts from the working tree on every invocation (it does not read the
  `.lex/extract/` sidecars for its frontmatter facts — proven in M3, where the
  sidecar existed but the deleted file's Thing did not appear).
- **[FS]** — direct filesystem/git inspection: `ls .lex/extract/...`,
  `git status --short`, `git show --name-status HEAD`, `git ls-files`.
- **[VERIFY]** — `git lex verify` exit status and check list.
- **[SYNC-LOG]** — the one-graph accounting lines printed by `git lex sync`.

## Fixtures

- Target document: `Soul/Note/sp2-git-lex-issue-board.md`, frontmatter
  `soul.Note.noteId: "sp2-git-lex-issue-board"`.
- Thing IRI (baseline): `https://repolex.ai/soul/Note/sp2-git-lex-issue-board`
- File IRI (baseline): `https://repolex.ai/git-lex/File/Soul/Note/sp2-git-lex-issue-board.md`
- Baseline Thing facts [STORE, now graph]: `rdf:type soul:Note`,
  `git-lex:fileId → File/Soul/Note/sp2-git-lex-issue-board.md`,
  `soul:noteId "sp2-git-lex-issue-board"`, `soul:topic "SP#2 Day 20 — …"`.
  All four assertedIn commit `b8f902fe`, zero retractedIn. (Query: SpoEvents
  matching `?e rdf:reifies <<( <Thing> ?p ?o )>>` in `LexHistoryGraph`.)
- Inbound markdown link (baseline): `Soul/Note/density-routing-as-substrate-overlay.md`
  contains `[sp2-git-lex-issue-board](/Soul/Note/sp2-git-lex-issue-board.md)` →
  [STORE]+[WT] `File/…/density-routing… md:linksTo File/…/sp2-git-lex-issue-board.md`.
  (A backtick-code mention of the same path in `Soul/Journal/day-20.md` produced
  no link fact on either surface.)
- Baseline sidecar [FS]: `.lex/extract/Soul/Note/sp2-git-lex-issue-board.md.fm.spo`
  (git-tracked; 308 sidecars are tracked in total). The note has no `.md.spo`.
- Inbound frontmatter reference (F-cases setup, own commits): fresh
  `Soul/Note/lifecycle-probe.md` with
  `soul.Note.relatedToId: "Note/sp2-git-lex-issue-board"` and a markdown link
  to the target.
- Baseline [VERIFY]: ALL CHECKS PASSED, "base layer == derived now (2224
  facts, exact parity)".
- Isolation: before each case the clone was `git reset --hard <baseline>`,
  `git clean -fd`, store directory deleted, `git lex sync` full rebuild
  (~25 s, "244 commit(s), 7186 event(s)"), serve restarted. (Observed while
  probing: after a plain `git reset --hard` WITHOUT store deletion, `git lex
  sync` reports "Already synced at <old-HEAD>" and keeps the rewound-away
  commit and its filetree graph in the store — sync does not roll back on
  history rewind. [SYNC-LOG]+[STORE])

## Cross-cutting mechanics observed (they shape every case)

1. **`git lex save` commits only content files; sidecar reconciliation trails
   by one full save+sync cycle.** In every case the save commit contained only
   the `.md` change (`git show --name-status HEAD` [FS]). Immediately after
   `save`, `git status` was clean; after the following `sync`, a NEW-path
   sidecar existed but was **untracked** (`?? .lex/extract/...` [FS]). Only the
   NEXT `git lex save` commits it (seen as `A .lex/extract/...` in the
   follow-up commit), and only the sync after THAT emits history events.
   Despite save printing "Extracts reconciled automatically (adds, edits, and
   deletions)", the reconciled files land uncommitted.
2. **History events derive from committed `.fm.spo` sidecar diffs, not from
   `.md` diffs.** Every commit that touched only `.md` files produced
   "0 event(s) seen, 0 emitted" [SYNC-LOG]; events appeared exactly when a
   sidecar diff was committed.
3. **The old-path sidecar is never deleted on rename or delete** (the known
   bug, confirmed in M1, M2, M3, F1, F3, F4): it stays on disk and stays
   git-tracked, so its facts keep replaying into the now graph.
4. **`git lex verify` passed (exit 0, ALL CHECKS PASSED) after every single
   case**, including ghost Things, double fileId edges, and coexisting
   old+new Things. Its parity check compares the store to itself (base layer
   vs derived now), not to the working tree.
5. **`.md.spo` link sidecars were never generated for the newly created probe
   file** across four save+sync cycles [FS], so its markdown link never
   reached the store; the link existed on [WT] only. Pre-existing `.md.spo`
   files (e.g. density-routing's) work normally.
6. **`relatedToId` resolution**: the ontology comment documents the value form
   `<namespace/Class/identifier>`. Writing
   `soul.Note.relatedToId: "soul/Note/sp2-git-lex-issue-board"` resolved to
   `https://repolex.ai/soul/soul/Note/sp2-git-lex-issue-board` — a doubled
   `/soul/soul/` segment, on BOTH surfaces [STORE]+[WT]. The form that hits the
   real Thing IRI is `"Note/sp2-git-lex-issue-board"` (Class/id, no
   namespace). No warning was raised for either form at save or sync.

---

## M1 — Move to a different directory, same filename, id unchanged

Op: `git mv Soul/Note/sp2-git-lex-issue-board.md Archive/sp2-git-lex-issue-board.md`,
then `git lex save "M1 …"`, `git lex sync`.

- Save commit: only `R100 Soul/Note/… → Archive/…` [FS]. Sync: "appended 1
  commit(s), 0 event(s) seen, 0 emitted" [SYNC-LOG].
- (a) Thing IRI: unchanged on both surfaces.
  [WT] `git lex query` on the Thing: `fileId → File/Archive/sp2-git-lex-issue-board.md`
  (re-bound immediately). [STORE] `fileId` still → OLD
  `File/Soul/Note/…` — store unchanged, no re-bind.
- Class resolution: NO warning at save or sync about leaving the `Soul/Note/`
  class folder. The Archive-path extraction still emits `soul.Note.*` keys and
  the [WT] Thing stays `rdf:type soul:Note` — class comes from the frontmatter
  keys, not the folder. [FS: cat .lex/extract/Archive/….fm.spo]+[WT]
- (b) Inbound markdown link: [WT] density-routing's link flipped
  `md:linksTo` → `md:unresolvedLink "/Soul/Note/sp2-git-lex-issue-board.md"`
  (dead old path as literal; not re-pointed). [STORE] still the old
  `linksTo` edge to the old File node.
- (c) Inbound frontmatter refs: none existed in this case (baseline has zero).
- (d) Sidecars [FS]: NEW `.lex/extract/Archive/sp2-git-lex-issue-board.md.fm.spo`
  written by sync, left **untracked**; OLD
  `.lex/extract/Soul/Note/sp2-git-lex-issue-board.md.fm.spo` survives, tracked.
- (e) [VERIFY] ALL CHECKS PASSED (2224 facts parity — the store never saw the
  move).
- (f) History: zero new SpoEvents; the 4 baseline asserts remain, zero
  retractions. [STORE]

## M2 — Rename filename in place (same dir), id unchanged

Op: `git mv Soul/Note/sp2-git-lex-issue-board.md Soul/Note/sp2-issue-board-renamed.md`,
save, sync.

- Save commit: only `R100` of the `.md`; `git status` clean immediately after
  save; the new sidecar `sp2-issue-board-renamed.md.fm.spo` appeared only after
  sync, untracked [FS]. Sync: 0 events [SYNC-LOG].
- (a) [WT] Thing keeps IRI, `fileId → File/Soul/Note/sp2-issue-board-renamed.md`.
  [STORE] Thing keeps IRI, `fileId` still → OLD path; `git ls-files` shows only
  the old sidecar tracked.
- (b) [WT] inbound link flipped to
  `unresolvedLink "/Soul/Note/sp2-git-lex-issue-board.md"`. [STORE] old
  `linksTo` edge persists.
- (c) n/a (no fm refs in this case).
- (d) [FS] both sidecars on disk; old tracked, new untracked.
- (e) [VERIFY] ALL CHECKS PASSED.
- (f) Zero events, zero retractions. [SYNC-LOG]+[STORE]

## M3 — Delete a linked .md entirely

Op: `git rm Soul/Note/sp2-git-lex-issue-board.md`, save, sync.

- Save commit: only `D Soul/Note/sp2-git-lex-issue-board.md`; the tracked
  sidecar was NOT deleted from git or disk [FS]. Sync: "0 event(s) seen, 0
  emitted" [SYNC-LOG]. `git status` clean after both save and sync — nothing
  pending that a later save could pick up.
- (a) [STORE] the Thing remains fully intact in the now graph (all 4 facts,
  `fileId` → the now-nonexistent File path) — a **ghost**. [WT] the Thing is
  gone (0 rows) — which also proves [WT] re-extracts from `.md` files rather
  than reading the surviving sidecar.
- (b) [WT] inbound link → `unresolvedLink "/Soul/Note/sp2-git-lex-issue-board.md"`.
  [STORE] old `linksTo` edge persists, pointing at the dead File node.
- (c) n/a in this case (see F4 for the fm-ref variant).
- (d) [FS] orphan sidecar `.lex/extract/Soul/Note/sp2-git-lex-issue-board.md.fm.spo`
  survives on disk AND stays git-tracked.
- (e) [VERIFY] ALL CHECKS PASSED (now graph size still 2224).
- (f) Zero retraction events; the 4 baseline asserts stand un-retracted
  forever (no pending change exists that would ever emit them). [STORE]+[FS]

## F1 — Rename filename, id unchanged (Thing continuity + follow-up save)

Op: `git mv … sp2-issue-board-f1.md`, save, sync (identical result to M2),
then a SECOND `git lex save` + `git lex sync` to test the trailing cycle.

- First save+sync: same as M2 (0 events, store untouched, new sidecar
  untracked).
- Follow-up save: commits `A .lex/extract/Soul/Note/sp2-issue-board-f1.md.fm.spo`
  [FS]. Follow-up sync: "5 event(s) seen, 5 emitted" [SYNC-LOG].
- (a) Thing continuity [STORE, after settle]: the Thing keeps its IRI but now
  carries **TWO fileId edges** — old path AND new path — because the new
  sidecar's facts were asserted while the orphaned old sidecar's facts were
  never retracted. `type`, `noteId`, `topic` each now have DUPLICATE SpoEvents
  (same fact assertedIn two commits, `b8f902fe` and the settle commit
  `3fd49dd1`), zero retractions.
- (e) [VERIFY] ALL CHECKS PASSED, including with the double-fileId state.
- (f) 5 events, all asserts (4 Thing facts + 1 File-node fact); zero
  retractions. The `rdf:reifies` predicate carries event→triple-term. [STORE]

## F2 — Change the id FIELD only (noteId value), filename unchanged

Setup (own commits): `Soul/Note/lifecycle-probe.md` with
`soul.Note.relatedToId: "Note/sp2-git-lex-issue-board"` resolving to the
target Thing IRI [STORE]. Setup itself needed the settle save+sync before the
probe existed in the store at all (mechanics #1/#2). Setup also produced the
retract/assert pair when the relatedToId value was corrected — value edits on
a surviving file DO retract cleanly (old object `…/soul/soul/Note/…`
retractedIn, new object assertedIn, same settle commit) [STORE].

Op: `sed` noteId `"sp2-git-lex-issue-board"` → `"sp2-issue-board-v2"` in place,
save, sync (0 events), settle save (commits `M ….fm.spo`), sync
("8 event(s) seen, 8 emitted" [SYNC-LOG]).

- (a) [STORE] OLD Thing `…/Note/sp2-git-lex-issue-board`: **0 rows** in now —
  it disappeared. NEW Thing `…/Note/sp2-issue-board-v2` minted with all 4
  facts, `fileId` → the SAME (unchanged) File node. [WT] identical picture.
  This is the only case where the old Thing was cleanly removed — because the
  sidecar was **modified in place** (same path), so its diff produced
  retractions.
- (b) Inbound markdown link: unaffected on both surfaces (filename unchanged;
  `density-routing… linksTo File/…/sp2-git-lex-issue-board.md` persists).
  Markdown links bind to the File, not the Thing.
- (c) Inbound fm ref: [STORE]+[WT] probe's `relatedToId` still points at the
  OLD Thing IRI, which now has no facts — a **dangling reference**. No warning
  was emitted at save or sync.
- (d) [FS] sidecar rewritten in place; no orphan (filename unchanged).
- (e) [VERIFY] ALL CHECKS PASSED (dangling object IRIs are not checked).
- (f) [STORE] 8 events: the old Thing's 4 facts each gained `retractedIn
  <settle-commit 1b1519e9>`; 4 new asserts for the new Thing in the same
  commit. History reads as die-and-be-reborn, not rename.

## F3 — Change BOTH filename and id together ("true rename")

Op (from the probe-settled baseline): `git mv … sp2-issue-board-v3.md` +
`sed` noteId → `"sp2-issue-board-v3"`, save (commit shows `R099` only), sync
(0 events), settle save (commits `A ….fm.spo` for the new path), sync
("5 event(s) seen, 5 emitted").

- (a) [STORE] **both Things coexist in the now graph**: the OLD Thing keeps
  all 4 facts (fileId → dead old File path) because its sidecar was orphaned,
  AND the NEW Thing `…/Note/sp2-issue-board-v3` has all 4 facts (fileId → new
  File path). Zero retractions on the old Thing. [WT] only the new Thing
  exists; old Thing 0 rows.
- (b) [STORE] density's `linksTo` old File persists. [WT] BOTH inbound linkers
  (density-routing and the probe) show
  `unresolvedLink "/Soul/Note/sp2-git-lex-issue-board.md"`.
- (c) [STORE] probe's `relatedToId` points at the OLD Thing — which still has
  full facts in the store, so the reference LOOKS healthy there while
  actually pointing at an orphan; [WT] the same reference dangles (old Thing
  absent).
- (d) [FS] old-path sidecar survives tracked; new-path sidecar added by the
  settle cycle.
- (e) [VERIFY] ALL CHECKS PASSED with the duplicate-Thing state.
- (f) 5 assert events for the new Thing/File in the settle commit; zero
  retract events for the old. [STORE]

## F4 — Delete the file (with inbound md link AND inbound fm reference)

Op (from the probe-settled baseline): `git rm Soul/Note/sp2-git-lex-issue-board.md`,
save (commit: `D` of the `.md` only), sync ("0 event(s) seen, 0 emitted").
Follow-up `git lex save` reports **"Nothing to save (no changes)"** — the
orphan sidecar is invisible to save, so no later cycle will ever emit
retractions.

- (a) [STORE] ghost Thing: all 4 facts persist in now, `fileId` → dead File
  path. [WT] Thing gone (0 rows).
- (b) [STORE] `density-routing… linksTo` the dead File node persists. [WT]
  both inbound linkers show `unresolvedLink "/Soul/Note/sp2-git-lex-issue-board.md"`.
- (c) [STORE] probe `relatedToId` → ghost Thing: the reference still resolves
  to a fully-populated node in the store (indistinguishable from a live one).
  [WT] probe `relatedToId` → IRI with no facts (dangling). No warning on
  either surface.
- (d) [FS] orphan sidecar survives on disk and in git
  (`git ls-files` still lists it).
- (e) [VERIFY] ALL CHECKS PASSED.
- (f) Zero retraction events (query for any `retractedIn` on the Thing's
  triple terms: no rows). The history says the Thing is alive. [STORE]

---

## Case-completion notes

- All seven cases completed. F1 shares its first half with M2 by design; the
  observations above are from F1's own isolated run.
- One sub-observation could not be produced at all: a store-side
  `md:linksTo` / `md:unresolvedLink` transition. The store's link edges never
  changed in ANY case (mechanics #2/#5 — `.md.spo` sidecars were neither
  regenerated for changed files nor generated for new ones during these
  cycles), so all link-flip observations are [WT]-only.
