# Pool rewalk runbook — th34's reminder sheet

**Status: DRAFT — awaiting W4R3Z's redlines** (he's deep in git-lex pre-release;
this draft is built from code-reading so his answer can be corrections, not a
lecture). Owner going forward: th34 — Rob's call 2026-08-07: "you'll probably
have to do this pretty frequently as you develop."

**What a rewalk is:** `pool walk` re-ingests every blob+vector pair under the
pool-root into the moments graph — the recovery move whenever XMP facts exist
on disk but the graph is missing them (stale walker vocabulary, gate changes,
interrupted watch daemon).

**Why it's needed right now (2026-08-07):** the namespace-gate incident. Since
the Aug-1 service restart, the walker's predicate allowlist (built from the
installed `copia.ttl`, now new-namespace `…/ontology/copia/`) mismatches the
XMP packets (stamped old-namespace `…/ontology/kit/copia/`), so EVERY
XMP-derived fact is silently gate-dropped — ~460 moments and counting carry
only the three gate-exempt `pool:*` triples. Diagnosis:
[the assessment session, 2026-08-06]; the eye/XMP side is healthy, only the
graph carry broke.

---

## Verified from code (pool @ HEAD, 2026-08-07)

- CLI shape: `pool walk <pool-root> [<index-id>] [--pool-index-root <dir>]
  [--soul-repo <path>]` (`src/bin/pool.rs`). Default index root =
  `<pool-root>/.pool/`.
- Selkie's seat (from the Door's `/api/pool/location`):
  - storage root: `/Volumes/p02/_copia/pool` (blob/vectors/poses on the volume)
  - index root: `/Users/rob/repos/7R1PL3F0RC3/lUX/.pool` (oxigraph + hnsw, local)
  - index id: `qwen-vl-2b-2048`
  - soul repo: `/Users/rob/repos/7R1PL3F0RC3/lUX`
- The walker's **mtime gate** lives in the local `.pool` (dot_pool), so a plain
  re-walk skips files whose source mtime hasn't advanced (`walker.rs`). A
  `force` flag exists in the walker lib to bypass it (re-emit unchanged files).
- The **gate principle**: only predicates in the allowlist (owl property IRIs
  parsed from the installed ontology, `src/ontology.rs:load_predicate_allowlist`)
  reach the graph; everything else drops SILENTLY. `pool:cid/blobPath/createdAt`
  are gate-exempt (added by `Pool::put` directly).
- Walker skip of already-indexed moments is subject-anchored presence check;
  re-walk of a changed file re-emits facts (see
  `docs/2026_06_19_REINGEST_ON_CHANGED_XMP_CONTRACT_GAP.md` for the contract).
- `pool service` (launchd) supervises registry + watchers + workers;
  stop-means-STOP semantics since `1af2ef9` (2026-08-03).

## OPEN — the questions this draft needs W4R3Z for

1. **Sequencing with the namespace fix.** Rewalking before the gate and the XMP
   agree on a namespace re-drops everything. Which fix is intended — alias the
   old-ns twin into the allowlist at load, re-point the walker at an old-ns ttl,
   or flip the XMP stamper (worst option: strands the 50k old files)? Whose
   court is that fix in, and should the rewalk wait for it?
2. **Force + scope.** How is force invoked from the CLI (no `--force` in the
   usage text — env var? not yet plumbed?) — and can a walk be scoped to a
   subtree (e.g. `2026/08/*`) or is it whole-corpus every time? For the current
   incident, only Aug-1→now files need re-ingest (their facts never landed, so
   the presence-check may re-emit them without force — confirm).
3. **Single-writer choreography.** Must `pool service stop` precede a manual
   walk (RocksDB single-writer vs the serve daemon's watcher + Door), or does a
   manual walk route through the running service? Exact stop/start sequence,
   and what confirms healthy restart.
4. **The canonical command line** he actually runs for Selkie's seat, verbatim
   (pool-root vs index-root vs soul-repo flags are easy to cross).
5. **Post-walk kicks.** What downstream needs refreshing after a rewalk —
   hnsw? copia server caches (facet cache, `_seen` memos)? The facet matrix is
   now self-serve (`cosee matrix refresh`, copia `1719581`) — anything else?
6. **Health check.** His preferred "did it work" probe — I'd run the per-day
   caption-coverage SPARQL (assessment session) and expect Aug 2–7 to go
   nonzero; is there a walker-side count worth reading too?

## The runbook (to be filled from the answers)

```
0. [preconditions — namespace fix landed? service state?]
1. [stop sequence]
2. [walk invocation, verbatim]
3. [restart sequence]
4. [health checks: caption coverage by day; spot-check one Aug moment's triples]
5. cosee matrix refresh   (fold recovered facts into the look loop)
6. [anything else]
```

---

*th34 · first draft 2026-08-07 · will be promoted from DRAFT when W4R3Z's
redlines land and the first th34-driven rewalk succeeds.*
