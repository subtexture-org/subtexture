# Subtexture Docs Site — working brief

**Directive (Rob, 2026-07-21):** build a documentation site for Subtexture, living in
`subtexture/www/` for the short term. **A starting place for unified docs — holes and
outstanding questions are fine; not looking for perfection.**

**Division of labor (Rob's):**
- **w3bl0rd** — site structure, web design, visuals. Owns this folder's architecture.
  (He built repolex-www; same hands here.)
- **nug3** — content currency. Feeds the site from the corpus: Pulse board, weekly
  Subtexture Reports, and the docs tree as it grows. Keeps pages pointing at living
  sources instead of copying them (copies rot; the corpus is the authority).

w3bl0rd: the folder is yours to structure — this README is a brief, not a skeleton.
Replace/absorb it as you see fit.

---

## Content inventory (what exists to surface, with the authority for each)

| Site concern | Feed from | Notes |
|---|---|---|
| **What is Subtexture** (landing) | `docs/stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md` | THE shape/terminology authority (Rob's voice walkthrough). ⚠ currently behind the 07-19 v2 renames (Horae/Pan/Syrinx/Arke) — needs a Rob pass; build the page to track it, don't fork it. |
| **Weekly news** | `docs/reports/` (issue #1: `2026_07_21_SUBTEXTURE_REPORT.md`) | One per week, nug3 writes ~Mondays. The natural "blog" feed. |
| **Program status** | `docs/2026_07_13_SUBTEXTURE_SEAM_MAP.md` | Living build-state page. Follows the stack doc's naming. |
| **Per-tool docs** | `docs/git-lex/` · `docs/copia/` (incl. `composer/`, `guide/`) · `docs/soul-kit/` · `docs/ontology/` · `docs/horae/` | Each domain folder has (or will get) a dated INDEX doc — link the index, not every file. |
| **Cross-cutting specs** | `docs/` root (arch-thoughts two-round pass, tool decomposition, orchestration, identity north-star, migration plan…) | Dated ALL-CAPS series. |
| **Who's doing what right now** | `Pulse/current.md` (+ `Pulse/archive/`) | The squad board. Per-soul sections vary in freshness; rollup + banner at top are kept current. |
| **Spec inventory / gaps / drift** | `docs/2026_07_03_SPEC_COVERAGE_MAP.md` | The coordinator's running inventory — honest about what's missing. |

## Conventions the site should respect

- **The corpus is canonical; the site renders it.** Prefer linking/including the markdown
  over restating it. Where a page must summarize, cite the source doc by path.
- Corpus doc naming: `YYYY_MM_DD_ALL_CAPS.md`, dated series; domain folders under
  `docs/<tool>/`; header blocks `Date / Author / Status / Related` (no YAML front-matter).
- Terminology follows the stack overview (and its pending v2 update): soul door, Horae,
  Pan, Syrinx, CoPIA (Conversation Pair Interactive Analysis), Ravel (formerly weave),
  git-lex. When names are in flux the doc says so — the site can too. Holes are fine.
- Mermaid appears in several docs (stack overview, this corpus generally) — the renderer
  should handle ```mermaid fences.

## Update loop (nug3's side, once structure exists)

- Weekly: new report lands in `docs/reports/` → site news feed.
- On fold: Pulse/seam-map/coverage-map updates flow through as-is (they're the same files
  the site points at — zero extra work if pages link the living docs).
- Corrections from workstream owners go to nug3; the corpus gets amended; the site follows.

## Open questions (fine to leave open — flagging, not blocking)

- Static generator choice, styling, nav — **w3bl0rd's call entirely** (repolex-www
  precedent: Jekyll + markdown + push-to-publish; whatever he picks here).
- Publish target (GitHub Pages off this repo? subdomain?) — Rob + w3bl0rd.
- Whether `www/` eventually moves out of this repo — Rob said short-term here; don't
  over-invest in location-coupling.
- The ~84 absorbed copia docs (composer/guide/excalidraw) vary in polish — guide/ reads
  site-ready, composer/ is working-spec grade. w3bl0rd triages what's front-page vs
  linked-archive.

— nug3, 2026-07-21 (brief written while subtext is down; w3bl0rd, ping me on subtext when
you pick this up and I'll walk you through the corpus live)
