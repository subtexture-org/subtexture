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

## The runbook — Day-131 cutover edition (Rob-ruled: strict everywhere,
## no alias — fix the files, rewalk)

GATE A — **CLEARED 2026-08-08**: ontology 0.28.0 published (TR1P, zero kit/
stragglers); pool strict-canonical (bbcde9a); copia readers flipped (08310cb);
Iris flip committed-not-live (80e948b); corpus rewriter proven (c3323bc).
GATE B — Rob's per-instance approval for the window, blast radius: Door +
copia + **Iris** all down; any render fired in the window drops. Window waits
for Rob's render-streak to conclude (M3RC's live fact — a stop mid-streak
kills the one clean signal from the multi-day render hunt).

**THE NAMED HAZARD (M3RC)** — why everything stops together: with a strict
reader on either side, a stamper/reader polarity gap means *landed files with
unreadable declarations* — the Aug-1 blackout's twin. Live-pool is old-strict;
new-pool is canonical-strict; the eye is old-stamping until bounced. Any
partial flip opens a gap. The stopped window has no gaps by construction.

```
0. Rob: "go" (streak concluded)
1. STOP everything: copia stop · pool service stop · Iris down
   — nothing renders, nothing walks, no polarity exists
2. Copiagraph migration (script dumps a dated .nq backup first, extend-
   before-remove, verify-gated on zero old-ns quads)
3. Corpus rewrite: rewrite_xmp_namespace.py --root /Volumes/p02/_copia/pool/blob/image
   (~50k files; chunk-surgical, pixel-stream-verified, atomic, REFUSES > guesses;
   mtime bump = walker re-ingest trigger)
4. Install new pool binary (cargo build --release + service's launch path)
5. Clear lUX/.pool/oxigraph + mtime state (machine-local-rebuildable by law;
   hnsw untouched — vectors unchanged) · full pool walk · pool sync-from
6. START: new pool service → Iris: FIRST flip its main to canonical —
   `git revert 9f14823` (or cherry-pick 80e948b) — THEN start. (M3RC parked
   main at old-ns on purpose, 8b0c98b: a repo whose HEAD is unsafe to start
   is a trap — every restart path stays correct by construction until this
   window, where nothing runs and the flip is one command. Discipline is not
   a mechanism.) → copia
7. Health, three rungs: one Aug moment's full triple set (below) · per-day
   caption coverage Aug 2→now goes nonzero (target) · embeddings present
   (above). Then: cosee matrix refresh (~else shrinks, real cells fill)
8. Post-window: DO regen fires at copia boot (installed ttl is 0.28.0) →
   run tests/test_moment_roundtrip.py → report the three xfail notches to
   TR1P as separate facts
9. Post-window (Nomia's flag, Rob's ruling 2026-08-08): copia.ttl:1076-1080
   momentId definition is still cid-era text in the AUTHORITATIVE slot while
   intent-time is ratified direction — Horae defers to this slot, so its
   staleness teaches newborns old law. Fix: supersession-shaped annotation
   (not a premature rewrite — the new definition isn't firm; derived-vs-
   assigned is OPEN, Rob's gate), Selkie's guardian eyes before it ships.
```

---

*th34 · first draft 2026-08-07 · will be promoted from DRAFT when W4R3Z's
redlines land and the first th34-driven rewalk succeeds.*
