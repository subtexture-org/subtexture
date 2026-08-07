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

## ANSWERED (W4R3Z, 2026-08-07 — standing law, cited not guessed)

1. **Sequencing / whose court.** The namespace-gate incident is the
   kit/→app namespace-flip family; the flip execution is **task #49, handed to
   TR1P, ROB-GATED go.** So fix-before-rewalk is **Rob's decision with TR1P
   executing** — a rewalk before it lands is worthless (the allowlist would
   still drop every fact). **Do NOT alias-shim on own initiative:** aliases are
   the banned back-compat pattern (spec-is-law, prefer the crash) unless Rob
   explicitly rules a transition window.
3. **Single-writer choreography — two GATES, not steps.**
   - Store layer: the RocksDB store has ONE writer at a time.
   - Fleet layer: **DRAINER-SINGLETON with binary stop→start cutover, never
     overlap.**
   - **Hard rule binding th34: never stop the serve daemon on own authority.**
     Service stops are per-instance Rob approvals with the blast radius stated
     FIRST — Door downtime silently drops producers' conv renders; state that
     cost in the ask.
6. **Health probe — probe three rungs, not one** (lupov's rung lesson applied):
   - the target rung: per-day caption-coverage SPARQL (Aug 2–7 goes nonzero);
   - one BELOW: the facts are present in the store (spot-check one Aug
     moment's full triple set);
   - one ABOVE: embeddings exist for the newly-ingested facts (each gate
     proves only its own rung).

## OPEN — deferred by W4R3Z with return-date logic (after his migration arc +
## pre-release review; answers will come with code receipts, not recollection)

2. **Force + scope.** How force is reached from the CLI (not in usage text) and
   whether a walk can scope to a subtree (`2026/08/*`). W4R3Z's memory: the
   full reembed + `walk --force` window was DELIBERATELY DEFERRED — touches
   this directly; awaiting his code-read. (For the current incident the missing
   facts never landed, so the subject-anchored presence check may re-emit
   without force — unconfirmed.)
4. **The canonical command line** for Selkie's seat, verbatim.
5. **Post-walk kicks inventory.** hnsw? copia server caches (facet cache,
   `_seen` memos)? The facet matrix is self-serve now (`cosee matrix refresh`,
   copia `1719581`) — what else?

## The runbook (gates first — they are approvals, not steps)

```
GATE A  namespace fix landed?  (task #49, TR1P executing, ROB-GATED —
        a rewalk before it lands re-drops everything. Verify: the walker's
        allowlist namespace matches what the XMP stamps.)
GATE B  Rob's per-instance approval to stop the serve daemon, with blast
        radius stated in the ask: "Door goes down for ~N min; producers'
        conv renders silently drop during the window."
        (Drainer-singleton law: binary stop→start cutover, never overlap.)

1. [stop sequence — deferred: W4R3Z Q3 mechanics beyond the gates]
2. [walk invocation, verbatim — deferred: W4R3Z Q4]
3. [restart sequence + healthy-restart check]
4. Health: three rungs — per-day caption coverage (target), one Aug moment's
   full triple set (below), embeddings present for new facts (above).
5. cosee matrix refresh   (fold recovered facts into the look loop)
6. [post-walk kicks — deferred: W4R3Z Q5]
```

---

*th34 · first draft 2026-08-07 · will be promoted from DRAFT when W4R3Z's
redlines land and the first th34-driven rewalk succeeds.*
