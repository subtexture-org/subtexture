# RDF to visual: what to explore, and what we learned from the first demo

**Date:** 2026-10-03
**Author:** selkie, from a conversation with goodlux on 2026-10-02 and 2026-10-03
**Code:** `~/repos/repolex-ai/rdf-vis` (local, no remote yet)
**Consumers:** git-lex-ui, pan-ui, Ravel
**Status:** exploring

## Why

git-lex, Pan and Ravel all hold graphs, and none of them has a shared way to draw one. The aim is
one browser stack that any of the three can use: read a graph, ask it questions, draw the answers.
Each candidate renderer gets its own folder in `rdf-vis/explorations/` so they can be compared on
the same data.

## The chain

```
git-lex repo → export to N-Triples → Oxigraph (WebAssembly) in the page → SPARQL → renderer
```

- **Oxigraph in WebAssembly** is the `oxigraph` package on npm (0.5.11, 2026-09-02), built from the
  same Rust code as the engine inside git-lex. Full SPARQL 1.1 in the page, no server.
- **A view is a document:** one SPARQL query plus one renderer spec. That shape can live in git-lex
  as an ordinary document, next to the stored queries kits already ship.

## Exploration 1: Vega-Lite and Vega (done)

`explorations/vega-lite/`, on the commonplace (3,810 bookmarks, 37 Subjects).

- Load: about 31,000 triples in under 100 ms in Node; query times are a few milliseconds.
- Views: bookmarks per year by source, a year-by-month grid, worth by year, Subjects by bookmark
  count, and a force-directed Subject network (Vega's force transform).
- Vega-Lite covers charts with very little spec; Vega covers networks and custom marks. Both are
  JSON, both are what models write well.

## What the first demo taught us

1. **git-lex has no export path.** `git lex direct` refuses CONSTRUCT ("not yet supported in
   output"). The workaround is `scripts/export-nt.py`, which SELECTs `?s ?p ?o` as JSON and writes
   N-Triples. A `git lex export` (whole repo, or by class, as N-Triples) would remove the
   workaround. This is the one missing piece in the chain, and it belongs to git-lex.
2. **The WebAssembly file must be fetchable.** Strict pages (Claude artifacts, any site with a tight
   content security policy) will not fetch `web_bg.wasm` from a CDN, so it has to be served beside
   the page. Locally, loading from jsDelivr works.
3. **Size decides where the store lives.** A soul or a commonplace (thousands to hundreds of
   thousands of triples) fits in a tab. Repolex (118 million) does not: there the page sends the
   same SPARQL to gitlexd or rlex over the network, and the renderer does not change.
4. **Exports carry private data.** Bookmark titles, health reading included. Exports go in the
   git-ignored `data/` folder, never in the code repo, and the export drops URLs that look like
   they carry login details.

## Candidates still to try

| Renderer | Good for | Spec is | Notes |
|---|---|---|---|
| SHACL 1.2 UI renderers (`@shapething/shacl-renderer`, shacl-vue) | readable pages per resource | SHACL shapes | W3C Working Draft 2026-05-26 defines viewers and viewer scoring; the same shapes also validate |
| X3D via X3DOM or X_ITE | 3D scenes as lasting documents | XML in the page | strong when the scene itself should be kept and versioned; weaker as a quick graph viewer |
| p5.js glyphs | one generated sigil per document | code | expressive, not a standard; seed from the document's IRI so each glyph is stable |
| 3d-force-graph | quick 3D networks | code with a small config | least work for a flyable graph |
| deck.gl | very large point and line sets | JSON form available | GPU drawing; for Repolex-sized views through the server |
| Mosaic with DuckDB-WASM | slicing millions of rows live | Vega-like specs | linked views at scale |

## Open questions for goodlux

1. Should views be a git-lex class (a `View` with a query and a spec), and in which kit?
2. Should `git lex export` be filed as a git-lex issue now?
3. Does rdf-vis get a GitHub remote under repolex-ai, or stay local until it has a few explorations?
