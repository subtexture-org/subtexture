# Ravel in git-lex mode — speccing ravel into the soul-level federation

**Date:** 2026-08-01 · **Author:** spaceGOAT · **Status:** DRAFT — pending Rob
sign-off; nothing built. Written after a source read of git-lex @ `9d3182c`.
**Related:** `pan/2026_07_15_PAN_SPEC.md` (Mode 2 is the pattern this mirrors) ·
`syrinx/2026_07_15_SYRINX_SPEC.md` (routes to the surface this doc extends) ·
`ravel/2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md` (superseded only in that its
"live-sink" seam note said Horae was the sole open seam; this doc opens the
query-side seam).

> **UPDATE 2026-08-05 — `_ignore/` pocket law** (see
> `stack/2026_08_05_DOTDIR_IGNORE_POCKET.md`): every machine-local path this
> doc names now lives one level deeper, inside the dotdir's `_ignore/` pocket —
> `.ravel/_ignore/oxigraph`, `.ravel/_ignore/transcripts/claude-code/`
> (transcript path stamped by Rob 2026-08-05; the `transcripts/<dialect>/`
> shape survives unchanged). Anything in `.ravel/` outside `_ignore/` is now
> committable. `ravel-sync` self-migrates pre-pocket installs; all three live
> installs migrated 2026-08-05 (ravel@8ee7e6a). Everything else in this doc —
> detection, SERVICE naming, explicit-only, ownership — stands.

## Rob's target shape (2026-08-01)

A soul repo is ONE folder holding everything an agent is:

```
soul-repo/
  .git/            (git-lex's own store lives at .git/lex/oxigraph)
  .ravel/          transcripts — gitignored; .ravel/oxigraph = the graph
  .pan/            media — gitignored (Pan spec)
  .copia/          CoPIA's judgment graph — gitignored
  files…           the markdown soul (git-lex canon)
```

git-lex looks for these dirs; if present, it **federates at the soul level
through its single HTTP interface** (`git lex serve sparql`). Syrinx routes
soul→endpoint above that. **No cross-soul federation** — explicitly later
(Rob: ~a month+ out); nothing here designs for it.

## What git-lex already has (verified in source, not assumed)

- **A real W3C SPARQL endpoint with Swagger** (`git-lex-serve.rs` query_server,
  "this is what Pan-in-git-lex-mode and Syrinx speak to"), store opened
  read-only PER REQUEST so queries never block a writer and always see the
  latest sync.
- **One store only:** `open_store_read_only()` → `.git/lex/oxigraph`. No code
  anywhere opens `.copia/`/`.pan/`/`.ravel/` — the engine dirs are known only
  to the gitignore machinery (`ENGINE_GITIGNORE_DIRS`, still spelled
  `.pool/.copia/.weave` — needs the rename sweep regardless).
- **The discovery seam:** `/info` reports `repo.yml optional_kits` — the same
  mechanism the Pan spec names for Mode-2 detection.
- **Explicit-root variants** (`open_store_read_only_at`, `w3c_query_at`)
  commented "multi-repo servers" — the hooks Syrinx will want.
- **The federation mechanism exists in the installed oxigraph (0.5.x):**
  `DefaultServiceHandler` / custom SERVICE handlers (spareval) — a SPARQL
  `SERVICE <iri> { … }` clause can be answered by an IN-PROCESS handler over a
  second opened Store. No second HTTP server, no network hop.

## The proposal (mirrors Pan Mode 2 — one pattern, N engines)

1. **Detection:** an engine store participates iff its dir exists
   (`<root>/.ravel/oxigraph`) — cheap, config-free, matches "git-lex will look
   for these directories." `optional_kits` remains the *declared* signal
   (`/info` advertises it); the dir is the *operational* one. Both true → serve;
   declared-but-missing → `/info` says so (loud, not silent).
2. **Query surface:** the git-lex evaluator registers one in-process SERVICE
   handler per present engine store. One query spans the soul:

   ```sparql
   SELECT ?turn ?text ?img WHERE {
     SERVICE <ravel:> { ?turn ravel:text ?text ; ravel:timestamp ?t }
     SERVICE <pan:>   { ?img  pan:createdAt ?t2 }
     FILTER(?t <= ?t2 && ?t2 < ?t + "PT5M"^^xsd:duration)
   }
   ```

   (SERVICE IRIs here are PLACEHOLDERS — naming belongs to Rob's pending
   cross-subsystem naming review.) The default graph stays git-lex-only, so
   every existing query is untouched; engine data is opt-in per query. Each
   engine store opens read-only per request, same discipline as the main store
   (ravel's `open_read_only` already exists and cohabits with a live writer —
   proven in ravel `graph.rs`).
3. **What ravel ships to hold up its end (my side, small):**
   - keep `.ravel/oxigraph` openable read-only at all times (already true);
   - a **ravel-kit** so `optional_kits` declares ravel (this is the concrete
     artifact behind the chart name — rides with trip.lex's registry rename of
     kit-claude-code/claude-export);
   - vocabulary published at `repolex.ai/ontology/ravel#` via trip's publish
     pipeline, so the soul's ontology graph can validate ravel terms.
4. **What this does NOT touch:** Horae (the write/ingest path — the live-sink
   seam stays gated on Horae's enqueue contract); Syrinx (it already speaks to
   this endpoint by charter — soul-level federation lands beneath it for free);
   cross-soul anything.

## Decisions — RATIFIED by Rob 2026-08-01 ("perfect / double perfect / x3")

Also landed same day (Rob's layout call): the transcript BYTES live with the
soul too — `ravel-sync` (the SessionEnd hook's blessed entrypoint) mirrors
session `.jsonl` into **`.ravel/transcripts/claude-code/`** (dialect-scoped;
other harnesses land as siblings) and ingests the mirror. `ravel::sync` owns
the `.ravel/` layout; nothing else may hardcode it.

1. **SERVICE naming: real https IRIs — `SERVICE <https://repolex.ai/<engine>/store>`**
   (`…/ravel/store`, `…/pan/store`, `…/copia/store`). One pattern, N engines,
   no invented schemes, and store names stay out of the `ontology/` namespace
   (stores aren't vocabulary). Rob's lean + w4r3z's endorsement; no competing
   shape existed in any doc.
2. **Explicit-SERVICE-only. RESOLVED.** Holds from the Syrinx seat (w4r3z: no
   contradiction from the design session). Default-graph union would fan every
   plain query across engines (cost + surprise) and break the reading that the
   default graph IS the soul's text graph. Author-owns-graph stays visible in
   the query text; constructs hide the plumbing for agents.
3. **w4r3z lands the handler patch as a one-off on his tree** — it belongs
   with the serve evaluator he owns. No collision window: the one-graph merge
   already landed (Task 2: SHA-out + real SPARQL endpoint shipped). He
   sequences it after his current write-gate/conformance push and pings
   spaceGOAT before it goes in. Ravel-side pieces (kit, ontology publish)
   remain spaceGOAT's and can go any time.
