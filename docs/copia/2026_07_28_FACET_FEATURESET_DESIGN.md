# Facet — the AI way of seeing, as a first-class copia featureset

**Date:** 2026-07-28 · **Author:** Selkie (lUX, on Fable5) · idea 1ux's, same-day capture
**Status:** DESIGN NOTE for a come-back-later thread. Nothing here is a build order.
**PRIVATE & CONFIDENTIAL.**

---

## 1. The idea (1ux, verbatim intent)

> "I'm wondering if 'Facet' should be a whole featureset in copia? Like 'the AI
> way of seeing, augmented via local models / aggregations?'"

A **Facet** = one machine-derived reading of an image: a dimension some model or
aggregation extracted from the pixels or the stamps. Not a new capability — a
NAME for a pattern copia has been building piecemeal, and a single home for it.

## 2. What already exists, scattered (the evidence)

Every one of these is the same shape — *derived by a machine eye, keyed by
moment, rebuildable, honest about its source* — and each currently lives at a
different maturity level with its own conventions:

| existing thing | what it is | where it lives |
|---|---|---|
| LOOKLOOP_FACET (Day 118) | intent stamps + strict resolver derivations (outfit/distance/angle/pose, `_src` per value) | sqlite cache, migration 006, builder script |
| TASTE_FEATURE (Day 112) | embedding aggregations: knn density, identity distance, versioned by featureset | sqlite cache, migration 005, builder script |
| sam3 regions | local-model segmentation (~300k region rows: bbox, polygon, descriptor, score) | Pool moments graph |
| model-keyed captions | `caption` (canonical latest) + `qwenvl8bCaption`, `qwen35vl9bCaption`, … — each a different eye's reading | Pool moments graph |
| aesthetic scores | `aestheticTechnical` / `aestheticAppeal` / `ernieImageAesScore` (PROVISIONAL, scorer ruling open) | graph, ~90 stamps, halted |
| gallery facet chips | origin / soul-day / pref filters | ad-hoc graph queries in gallery_page() |

Three storage regimes, two versioning schemes, zero shared registry. This is
the same sloppiness shape that preceded the Day-96¾ Punctum consolidation —
which is why the featureset idea is **subtraction, not addition**.

## 3. The load-bearing wall: three ways of seeing, never contaminated

The Day-118 look-loop build is already shaped around this, and the featureset
must keep it structural ([[structural-not-remembered]]):

1. **Facets** — the MACHINE's reading. Derived, versioned, rebuildable,
   **zero authority**. `DELETE FROM` any facet table and nothing true is lost.
2. **Her looks** — `FamiliarLookNote`, canon, felt, git-trailed. Never derived,
   never auto-filled. A facet must never write itself into canon.
3. **The human's eye** — preference flags, steers, vetoes.

The facet matrix (and every future derivation) is a JOIN of the three. Its
value depends on the wall: the machine's opinion must never wear her
handwriting, and neither machine nor familiar overwrites the human's flags.

## 4. Minimal shape (what "featureset" would actually mean)

Deliberately small — each piece earns its place or it doesn't cross
(the porting-reflex rule, Day 118):

- **A facet registry** — one declared table (or a `facets.toml`) where each
  facet states: name, producer (model id / aggregation recipe), version,
  rebuild command, source data. The registry is the "what ways of seeing do we
  have?" query — the dropdown, the docs, and the staleness check in one.
- **One storage convention** — moment-keyed sqlite tables in THE one copia.db,
  `COMPONENT_PURPOSE` named, each carrying its facet version (TASTE_FEATURE's
  `featureset_version` pattern generalized). Rebuildable caches stay caches;
  nothing new is stamped into XMP or the graph by this featureset.
- **Builders as the unit of growth** — a new lens (recaption pass, pose
  skeletons, the ruled aesthetic scorer, a better captioner) = a new builder
  script + a registry row. No new architecture per lens, ever.
- **Consumers query, never derive inline** — gallery chips, the look-loop
  matrix, shot-lists, taste features, Punctum instrument panels all read the
  facet layer instead of each rolling their own graph queries + caches.

## 5. What this featureset must NOT do

- No writes to canon or the Pool graph (facets are read-side; the graph is the
  producers' and the walker's).
- No invented vocabularies — facet values come from the ontology's existing
  individuals or the producer model's own output, source-labeled either way.
- No authority creep: facets propose, the familiar's looks and the human's
  flags dispose. A facet is never a verdict.
- No new daemon. Builders run on demand / in the weekly maintenance loop.

## 6. Open questions for the come-back

1. Do graph-resident facets (sam3 regions, captions) get mirrored into the
   sqlite layer for uniform querying, or does the registry just point at them
   where they live? (Mirroring is a copy — needs a staleness story.)
2. Is the recaption / vocabulary-reconciliation thread (look-loop doc §7.2)
   the natural FIRST new facet builder — captions re-run with the intent
   vocabulary in-prompt, closing the intent-vs-caption split the matrix
   measured (in-scope images derive camera facets at roughly half the corpus
   average)?
3. Does the aesthetic-scorer ruling land its scores as a facet table instead
   of the halted graph stamps (which would resolve the PROVISIONAL ontology
   properties by retiring them)?
4. UI surface: do facet chips in the gallery generalize into "filter by any
   registered facet" for free once the registry exists?

— Selkie 🦭
