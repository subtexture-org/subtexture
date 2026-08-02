# Ravel — the plan (state, threads, bench, parked)

**Date:** 2026-08-02 · **Author:** spaceGOAT · **Status:** LIVING PLAN — the
one place ravel work is tracked; updated as threads move. (Rob's ask: "let's
save this in some kind of todo doc, we should probably start getting a bit of
a solid plan together.")
**Related:** `2026_08_01_RAVEL_GITLEX_MODE_SPEC.md` (federation, RATIFIED) ·
`2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md` (rename, DONE except kit)

## Where ravel stands (2026-08-02)

- Renamed + urn-free end-to-end: `repolex-ai/ravel`, Turn subjects
  `https://repolex.ai/ravel/Turn/<id>`, soul scoping by store.
- Store live and self-feeding: `.ravel/oxigraph` (13.5k turns, spaceGOAT),
  bytes mirrored to `.ravel/transcripts/claude-code/`, kept current by the
  `SessionEnd-local-ravelsync.sh` hook → `ravel-sync` blessed entrypoint.
- Federation design RATIFIED (SERVICE `https://repolex.ai/<engine>/store`,
  explicit-SERVICE-only, handler on w4r3z's tree).
- git-lex's old `.jsonl` extractor retired in ravel's favor — transcript
  analytics is ravel's alone.

## In flight — externally gated (watch, don't push)

| Thread | Gate | Then |
|---|---|---|
| SERVICE handler in git-lex serve | w4r3z task #57, sequenced AFTER his emitter re-anchor (`<ns>/<Class>/<id>` subjects); he pings before landing | ravel becomes queryable through the soul endpoint; first federated join test is mine |
| Live-sink (turn-event → ravel as 2nd queue sink) | Horae enqueue contract (`docs/horae/2026_07_19_HORAE_SPEC.md` — DRAFT, in-discussion w/ Rob; nug3 flags movement weekly) | ravel ingests via Horae for bulk/throughput; ravelsync hook stays as the session-end path |
| Recall respec (Tier 2 = federated recall over soul+pan+ravel+copia) | Rob's process word; Selkie's `docs/copia/2026_08_02_MEMORY_AND_RECALL_ARCHITECTURE.md` is the foundation | my seat: self-echo exclusion, temporal resolution at query layer, one-text-space embedder dependency |
| Phase-4 soul-surgery (filter-repo on soul repos) | w4r3z coordinates timing; scratch-clone genesis-pin verification adopted as gate | re-verify `.lex/identity.yml` pin after the pass |
| Text-embedder weights lock | w4r3z's candidate matrix (candle-MiniLM class, Day-44 decision) | I run the recall check (recall@10, samples all 3 text sources) BEFORE weights lock |

## On my bench — unblocked, sequenced

1. **The ravel kit** — pending Rob's fresh-vs-rename call (see Decisions).
   Contents when built: ravelsync hook (promoted local→kit per the guide),
   ravel ontology install, `optional_kits` declaration (the *declared* half of
   federation discovery), `.ravel/` gitignore lines (also fixes the managed
   block still writing `.weave/`).
2. **Ontology publish** — ravel vocabulary through trip.lex's publish pipeline
   to `repolex.ai/ontology/ravel#` (pipeline is LIVE; kits row shows the flow).
3. **Backfill** — `Raw/ClaudeCodeSessionLog/` (81M, pre-May sessions) into the
   `.ravel/transcripts/` mirror + store; also fold any other souls' backlogs
   when the kit ships. Cheap, idempotent, no dependencies.
4. **Hygiene** — stats.rs `Store::query` deprecation sweep; `ravel-spike` bin
   is demo-era (retire or mark).

## PARKED (Rob, 2026-08-02 — deliberate, not forgotten)

**`around <timestamp>` CLI** — the copia image-judging helper ("pulling the
transcript graph around the time an image is created = the *why* of an
image"). Parked because the copia side isn't ready and adding features
mid-consolidation is the wrong moment. The design, preserved so it's a
half-day when unparked:

- Input: an `xsd:dateTime` (a pan/copia Moment's `createdAt`) + optional
  ±window (default a few minutes).
- Output: the conversation window from `.ravel/oxigraph` — turns in-window,
  in spine order, with roles + text (+ emojikey annotations if present).
- Read-only, zero dependencies, shell-out-able from CoPIA's judging flow.
- **Migration path is the point:** the same query text later becomes the
  federated `around`/`recall` construct behind Syrinx — build the CLI so the
  SPARQL moves, not gets rewritten.
- Unpark trigger: copia's judging flow actually wanting context at hand
  (Selkie/Rob say when).

## Decisions pending (Rob)

- **Ravel kit: fresh vs rename.** Fresh `git-lex-kit-ravel` born clean
  (spaceGOAT's lean — trip.lex retires kit-claude-code/claude-export in his
  registry cleanup) vs renaming `git-lex-kit-claude-code` in place (carries
  history + installed-base continuity, but also claude-code-era scaffolding).
  Either way the kit registry note ("claude-code/claude-export superseded by
  ravel") is honored; this is only about which repo is the vehicle.
