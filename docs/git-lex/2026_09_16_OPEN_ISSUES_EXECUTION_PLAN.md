# git-lex open issues: execution plan

Written 2026-09-16 by w4r3z, from the issue review with goodlux the same day.
The plan is written to survive a context compaction: anyone picking it up
should be able to start from here without the conversation.

## Status as of 2026-09-17 (read this first)

- **#3 CI:** done and closed. macOS and Linux, build, test, clippy, locked install.
- **#8 and #14:** built as one thing. `git lex --skill` prints an agent manual
  plus a compact ontology; the same text is generated to
  `.lex/COMPACT-ONTOLOGY.md`. A fresh agent given only that file answered 5 of
  5 test queries first try. Name and location are provisional: issue #19. The
  wake line that loads it is a kit change and still goes through tr1p.
- **#15 sync speed:** three rounds merged. One-file sync went from 163s to 24s
  at lUX's size and from 392s to 54s at twice that. What remains grows with
  the whole repo and each item reverses a past ruling, so it waits on goodlux:
  the filetree graph rebuilt per commit, the whole-graph proof on every sync,
  the full spine export on every sync, whole-repo gates on save, add/delete
  re-extracting every document, the walk hashing every file, the rewind probe.
  A correctness bug is still to file: after `git fetch`, sync can answer
  "Already synced" and skip commits.
- **#17:** closed. `.lex/repo.yml` is the only source of the installed-kit
  list; a leftover ontology folder has no effect.
- **New issues:** #18 BM25 keyword search (small embedder later), #19 home for
  the compact ontology file.
- **#13 Hermes:** research corrected. A memory-provider plugin covers the
  adapter, including a hook before compaction. See W4R3Z
  `Soul/Exploration/hermes-harness-integration.md`.
- **Later on 2026-09-17:** the 20x measurement landed (one-file sync 912s at
  260,000 documents; #15 stays open). #24 (horizon date moved with the time of
  day) fixed in `4dc376a`. Filed #23 (sync can skip commits after a fetch) and
  #25 to #29 from a vocabulary audit:
  `2026_09_17_FILE_VOCABULARY_USAGE_AUDIT.md`. goodlux ruled that file-tree
  queries must keep working; the rest of the file-tree decision is open, and
  he wants one query path instead of two (#25). Full state: W4R3Z
  `Soul/Exploration/file-tree-and-the-four-file-definitions.md`.
- **Evening of 2026-09-17, the no-ruling sweep:** git-lex main is `a193006`,
  pushed, installed, CI green. Landed: the startup-context wording fixes
  (`d6226dc`); #29's comments and docs plus two real bugs it uncovered (the viz
  file lookup refused every File address; verify called a file missing when
  its name held a quote or backslash); #32 (panics on a wrong-shaped
  `.claude/settings.json`), closed. Filed #31 (the viz markdown viewer cannot
  open any document; three options) and, from m4rq's code-graph audit after
  re-checking every number, #33 exit calls, #34 git2 versus the git program,
  #35 the `date` calls, #36 `.lex` paths, #37 six oversized functions. All of
  #31 and #33 to #37 need goodlux. Two audit claims did not hold: the unwrap
  count was mostly test code, and nothing embeds the library today except
  syrinx, which calls one function.
- **Rebuild memory (#15, item 8):** branch `w4r3z/rebuild-batched-history`
  (`8333102`), NOT merged, waiting on goodlux. Output byte-identical at 1x and
  2x. Full rebuild at 20x: 36.5 GB peak to 6.6 GB, 1,427s to 1,124s. It
  changes three behaviours: a failed rebuild leaves a partial store (the next
  sync rebuilds), "already synced" reads HEAD's commit ordinal and the
  ordinals are written last, and the now view is written before the proof on
  a rebuild. The same ordinal change on ordinary syncs would fix #23, which
  now has a second reproduction (a sync killed or failing between the git
  layer load and the history walk).
- **Still unruled:** the kit-update/save churn guard, the SOUL.md overwrite on
  init, the Gemini prune safety, #4, the simplification list.

## Already done on 2026-09-16

- The branch holding the replay fix (git-lex no longer needs deprecated
  classes to replay history) and the session-log model reader is merged into
  main and pushed. The installed binary is built from main.
- A test that read the live copia kit file broke when copia deleted a class.
  It now uses its own inline fixture. Main is green: 276 tests passing.
- Issue #5 is closed. The function it described no longer exists; entity
  addresses come from the kit namespace, not the git remote.

## Standing rule going forward

Work that gets installed gets merged to main and pushed in the same sitting.
A branch that only exists on one machine is a loose end, even when the
binary on that machine works.

## Work order

Main thread: #8, then #3, then #14, then #15. Background (forked agents):
#13 now, and the profiling half of #15 when that starts.

---

## #8 — Compact ontology summary for agents at startup

**Goal for this round: make it work, not make it perfect.** Produce a compact
description of the installed kits' shape, put the plumbing in place, and
decide when it regenerates. Format and loading strategy get tuned afterward,
by trying them on real agents.

**What goes in it.** For each class in each installed kit: the class name,
and for each of its properties the name, the value type, the range class if
it is a reference, and whether it is required. Only kits installed in this
repo. It is derived from the SHACL shape files, which are already what
validation uses, so it cannot drift from the rules that are enforced.

**Format.** The request is to stay standards-based where possible. The
first candidate to try is SHACL Compact Syntax (SHACLC), a published W3C
community-group syntax for writing SHACL shapes in a short, readable form.
It is a real standard, it is the same information as the shape files, and
tools exist that read it. If it turns out too verbose for a context window,
fall back to a one-line-per-property text form and keep SHACLC as an export.
Either way the generator is written so the output format is one function
that can be swapped.

**When it regenerates.** The summary is a function of the shape files only.
Shape files change in exactly one place: when a kit is added, removed or
updated. So it regenerates at the end of `kit-add`, `kit-remove` and
`kit-update`. It is also regenerated after `sync`, next to the spine, as a
safety net, and it is written only if the bytes changed, so that costs
nothing. Not on `save`: a save cannot change the shapes.

**Where it lives.** `.lex/_ignore/`, next to the spine, same discipline:
generated, byte-for-byte identical for identical shape files.

**How an agent reaches it.** A `git lex` subcommand prints it (name to be
decided by goodlux). The kit's wake instructions get one line telling the
agent to read it before its first query. That kit line goes through tr1p.

**Done when:** the output is byte-identical across two runs on the same
shapes (a test proves it); every installed kit appears and an uninstalled
one does not; it regenerates after kit-update; and one real agent has woken
with it loaded and run a first query without guessing namespaces.

**Prior work.** tr1p attempted this and it did not work. Start from the
shape files directly rather than from that attempt.

---

## #3 — Continuous integration

**What CI needs to catch, in order of value:**

1. The build breaks.
2. A test fails. This would have caught today's red push.
3. Clippy lints, as warnings first, promoted to errors once the codebase is
   clean.
4. The `--locked` install path works, since that is how every machine
   deploys.

**Shape.** One GitHub Actions workflow on every push and pull request to
main, running build, test and clippy on macOS (where the fleet runs) and
Linux (where it will be used publicly).

**Known snag to fix first.** Several tests read files at absolute paths on
this machine (`/Users/rob/repos/...`). They skip silently when the file is
missing, so on CI they would pass without testing anything. Each gets an
inline fixture instead, the same fix applied today to the copia label test.
That is also the right fix on its own merits: those tests break every time a
kit releases.

**Later, not now:** building release binaries on tags.

---

## #14 — A skill baked into the binary

**The model is herdr.** `herdr --skill` prints a complete guide to using
herdr, written for an agent, from inside the binary. Nothing to install,
nothing to go stale separately from the tool.

**For git-lex:** `git lex --skill` prints a guide to using git-lex, compiled
into the binary so it always matches the version installed. It covers
creating, saving, querying, the graph's shape, and where to look next.

**Kits.** Each kit ships its own skill text in the kit repo, and
`git lex --skill <kit>` prints it for an installed kit. The kit text is
kit territory, so writing it goes through tr1p and the documentation work;
the git-lex side is only the mechanism that finds and prints it.

**Order.** Mechanism and the git-lex guide first. The ontology summary from
#8 is a natural section of it, so #14 lands after #8.

---

## #15 — Sync too slow on large repos (target: 20 times selkie's size)

**Start with measurement, not guesses.** Build a test repo at roughly 20
times selkie's corpus, and time sync at two sizes ten times apart, so it is
clear which costs grow with the whole repo and which grow with the change.

**Known costs, found in the September 7 code review, to confirm first:**

- Sync builds the full text of the whole graph just to print a count, and
  reads every cached file from disk to do it. A five-line change.
- `git lex query` loads the entire graph twice, because it also reads the
  cache directory. A one-line change.
- Nine separate functions each re-read and re-parse the installed ontology
  files. On one rebuild that is several megabytes of repeated parsing. One
  shared pass fixes it.
- Cleaning up data files after a rename starts one git process per file per
  extractor. One listing up front replaces them.

**Also in scope because it affects correctness at scale:** the extraction
cache does not notice when the git-lex binary changes, so after an upgrade
it keeps serving old results and skips rewriting data files that history is
built from. It needs the binary's identity included in its cache key.

**Profiling can run as a background agent** once the test repo exists.

---

## Needs discussion before any work

**#4 — The viz server's query endpoint as a stable contract.** The issue was
filed in June, asking that the viz server's internal query endpoint be
documented and promised to outside programs. Since then, `git lex serve
sparql` was built: a standard SPARQL endpoint at `/sparql`, with `/info`,
`/health` and a Swagger page, following the W3C protocol. That already
answers most of the issue. The open question is only this: should outside
programs be told to use `serve sparql`, with the viz endpoint staying
private to the viz page? If yes, the work is a short document and closing
the issue.

## In progress elsewhere

- **#13 Hermes integration:** a background research agent is mapping what
  the Claude and Gemini adapters do onto what Hermes offers. Findings land
  in W4R3Z `Soul/Exploration/hermes-harness-integration.md`.
- **#10, #11, #12 kit READMEs, and the docs side of #14:** nug3, on Gemini.
- **#7 dead kit repos:** moves to tr1p's ontology repo when it exists.

## Still queued from the September 7 review, not yet ruled

These are defects, not issues on the board:

- `git lex init` on an existing soul replaces its `SOUL.md` with the kit
  template. The fix is deleting the older of two scaffold installers.
- `git lex save` writes dates into kit-shipped files that the next
  kit-update removes again, forever. A four-line guard ends it.
- The Gemini adapter deletes skill folders without the safety check the
  Claude adapter has.
- Roughly 1,500 lines of simplification, most of it removing duplicate
  copies of the same logic where a fix landed in only one copy.
