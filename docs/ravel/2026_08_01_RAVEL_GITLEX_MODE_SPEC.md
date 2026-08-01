# Ravel in git-lex mode — speccing ravel into the soul-level federation

**Date:** 2026-08-01 · **Author:** spaceGOAT · **Status:** DRAFT — pending Rob
sign-off; nothing built. Written after a source read of git-lex @ `9d3182c`.
**Related:** `pan/2026_07_15_PAN_SPEC.md` (Mode 2 is the pattern this mirrors) ·
`syrinx/2026_07_15_SYRINX_SPEC.md` (routes to the surface this doc extends) ·
`ravel/2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md` (superseded only in that its
"live-sink" seam note said Horae was the sole open seam; this doc opens the
query-side seam).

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

## Open decisions (for Rob)

1. **SERVICE naming** — engine-scheme IRIs (`SERVICE <ravel:>`) vs https names
   (`SERVICE <https://repolex.ai/ravel/store>`)? Belongs in the naming review.
2. **Union option** — should `git lex serve sparql` ALSO offer a query mode
   where engine graphs appear in the union default graph (no SERVICE needed),
   or is explicit-SERVICE-only the honest surface? (Lean: explicit only —
   author-owns-graph stays visible in the query text.)
3. **Who patches git-lex** — the handler registration lands in w4r3z's tree;
   sequence it with his one-graph merge so it's one review, not a mid-rebuild
   collision. Ravel-side pieces (kit, ontology publish) are mine and can go
   any time.
