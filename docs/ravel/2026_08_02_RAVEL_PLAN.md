| Off-machine ravel replication (machine-loss protection) | future thread — surfaced by W3BL0RD 2026-08-08: no-push seats hold their ENTIRE arc on one machine; `.ravel/_ignore/` guards file loss, not machine loss. W3BL0RD volunteered as test seat | design after federation (#57) lands; candidates: mirror rsync target, bundle drops, or a pan-style blob home |
# Ravel — the plan (state, threads, bench, parked)

**Date:** 2026-08-02 · **Author:** spaceGOAT · **Status:** LIVING PLAN — the
one place ravel work is tracked; updated as threads move. (Rob's ask: "let's
save this in some kind of todo doc, we should probably start getting a bit of
a solid plan together.")
**Related:** `2026_08_01_RAVEL_GITLEX_MODE_SPEC.md` (federation, RATIFIED) ·
`2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md` (rename, DONE except kit)

## Where ravel stands (2026-08-05)

- Renamed + urn-free end-to-end: `repolex-ai/ravel`, Turn subjects
  `https://repolex.ai/ravel/Turn/<id>`, soul scoping by store.
- **`_ignore/` pocket law adopted (2026-08-05,
  `stack/2026_08_05_DOTDIR_IGNORE_POCKET.md`):** machine-local state now at
  `.ravel/_ignore/oxigraph` + `.ravel/_ignore/transcripts/claude-code/`;
  the rest of `.ravel/` is committable. `ravel-sync` self-migrates legacy
  installs (fail-loud on dual layout); all three live souls (spaceGOAT ~14k
  turns, lUX ~118k, th34) migrated through the binary same-day
  (ravel@8ee7e6a). git-lex's layout-aware gitignore emitter (w4r3z #65)
  narrows the ignore entry per-repo once legacy paths vanish.
- Store live and self-feeding: bytes mirrored then ingested, kept current by
  the kit's `SessionEnd-ravel-ravelsync.sh` hook → `ravel-sync` blessed
  entrypoint.
- Federation design RATIFIED (SERVICE `https://repolex.ai/<engine>/store`,
  explicit-SERVICE-only, handler on w4r3z's tree).
- git-lex's old `.jsonl` extractor retired in ravel's favor — transcript
  analytics is ravel's alone.

## In flight — externally gated (watch, don't push)

| Thread | Gate | Then |
|---|---|---|
| SERVICE handler in git-lex serve | w4r3z task #57 — **re-anchor is PRODUCTION (2026-08-04), #57 is his next sanctioned build**; he pings before landing | ravel becomes queryable through the soul endpoint; first federated join test is mine |
| Live-sink (turn-event → ravel as 2nd queue sink) | Horae enqueue contract (`docs/horae/2026_07_19_HORAE_SPEC.md` — DRAFT, in-discussion w/ Rob; nug3 flags movement weekly) | ravel ingests via Horae for bulk/throughput; ravelsync hook stays as the session-end path |
| Recall respec (Tier 2 = federated recall over soul+pan+ravel+copia) | Rob's process word; Selkie's `docs/copia/2026_08_02_MEMORY_AND_RECALL_ARCHITECTURE.md` is the foundation | my seat: self-echo exclusion, temporal resolution at query layer, one-text-space embedder dependency |
| ~~Phase-4 soul-surgery~~ **DONE for spaceGOAT 2026-08-06** (origin 5468b40): genesis unmoved, both sidecar damage windows repaired in history, dev_history_horizon fence PULLED (graph spans genesis→today, 162 commits), Pool/ purged+untracked, orphan links triaged 119 fixed/36 authored | — | remaining fleet repos on w4r3z's queue |
| Text-embedder weights lock | w4r3z's candidate matrix (candle-MiniLM class, Day-44 decision) | I run the recall check (recall@10, samples all 3 text sources) BEFORE weights lock |

## On my bench — unblocked, sequenced

1. ~~**The ravel kit**~~ **DONE 2026-08-02** — Rob ruled FRESH; born clean:
   `repolex-ai/git-lex-kit-ravel` v0.1.0 (graph-only ontology, zero corpus
   folders, SessionEnd-ravel-ravelsync transcript-backup hook). Installed +
   verified on spaceGOAT. trip fast-pass pending on ravel.ttl.
2. ~~**Ontology publish**~~ **DONE 2026-08-02** — `ravel.ttl` v0.1.0 published
   app→kit→web via `ontology-publish` (slash NS `ontology/ravel/`; live at
   repolex.ai/ontology/ravel/; trip drops the first-publish index.html). The
   lawful vocabulary cut landed with it (textOrigin, parentTurn, atTurn,
   detectionType, detectorName, turnId; instances out of the vocab NS).
3. ~~**Backfill**~~ **DONE 2026-08-08** — spaceGOAT (81M pre-May, 8 graphs/23k turns) AND lUX (991MB, 13 orphaned sessions May 30→Jul 23, 30 graphs/220k turns) both byte-verified home. Shipped with it: ingest manifest (unchanged transcripts skip — 1.2s session-end sync on a 1.8GB mirror) + anti-shrink mirror guard (ravel@005247e).
4. **Hygiene** — stats.rs `Store::query` deprecation sweep; `ravel-spike` bin
   is demo-era (retire or mark — it still emits pre-cut demo vocab).

## PARKED (Rob, 2026-08-02 — deliberate, not forgotten)

**`around <timestamp>` CLI** — the copia image-judging helper ("pulling the
transcript graph around the time an image is created = the *why* of an
image"). Parked because the copia side isn't ready and adding features
mid-consolidation is the wrong moment. The design, preserved so it's a
half-day when unparked:

- Input: an `xsd:dateTime` (a pan/copia Moment's `createdAt`) + optional
  ±window (default a few minutes).
- Output: the conversation window from `.ravel/_ignore/oxigraph` — turns in-window,
  in spine order, with roles + text (+ emojikey annotations if present).
- Read-only, zero dependencies, shell-out-able from CoPIA's judging flow.
- **Migration path is the point:** the same query text later becomes the
  federated `around`/`recall` construct behind Syrinx — build the CLI so the
  SPARQL moves, not gets rewritten.
- Unpark trigger: copia's judging flow actually wanting context at hand
  (Selkie/Rob say when).

## Decisions pending (Rob)

- ~~Ravel kit: fresh vs rename~~ **RULED (Rob, 2026-08-02): FRESH** — built
  same day; trip.lex retires kit-claude-code/claude-export in his registry
  cleanup.
