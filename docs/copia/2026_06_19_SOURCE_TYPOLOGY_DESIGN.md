# Source Typology — design note (parked)

*Day 72 (2026-06-19). Rob, thinking out loud: the flat `copia:source` edge wants to
grow a typology so the lineage graph carries WHAT KIND of source, not just "a prior
Moment." Captured here so we build it deliberately, not by accident.*

## What exists now (the foundation)
`copia:source` — a multi-valued ObjectProperty on Moment, `rdfs:range copia:Moment`.
A Moment links to the prior Moment(s) it descends from; pixels are lazy-loaded from
the Pool, never inlined. Auto-linked per origin (conversational chain / keeper anchor).
**This is the trunk.** Everything below is refinement, not replacement — a typed
source is still "a Moment links to a prior thing."

## The idea (Rob)
Different KINDS of source, so the graph can express *how* a Moment was derived:

- **`SourceMoment`** — a Moment derived from another Moment (the current default).
  Could be its own subclass of Moment, or a typed link.
- **`PixelSourceMoment`** — an **i2i** source: this Moment was painted FROM the
  source's pixels (denoise/img2img), not just inspired by it. The distinction matters:
  i2i = "use these actual pixels as the latent seed"; plain source = "I came after
  this in the chain." A renderer needs to know which.
- **`SourceText`** — a source that is NOT a Moment at all: points at an `.md` input
  (a canon Being/Place/Outfit file, a prompt fragment, a transcript). Lets the graph
  say "this render's text came from THESE documents."
- **Blend** — multiple `PixelSourceMoment`s with weights (blend two keepers). Rob's
  open question: *is blend a graph concern or an API concern?* (see below).

## Two ways to type it (the real fork — decide before building)

**A. Typed TARGET classes** (subclasses): `source` keeps one predicate, but its
targets get `rdf:type` (Moment, plus a marker like PixelSource). Pro: one predicate,
clean SPARQL by type. Con: a Moment that's used as i2i for one child and plain-lineage
for another would need the type on the EDGE, not the node — which this can't express.

**B. Typed PREDICATES** (sub-properties of `copia:source`): `copia:pixelSource`,
`copia:textSource`, `copia:blendSource` each `rdfs:subPropertyOf copia:source`. Pro:
the KIND lives on the edge (correct — derivation is a property of the relationship,
not the source node); a SPARQL query on `copia:source` still sees ALL of them (sub-
property entailment); blend weights can hang off a reified edge. Con: more predicates.

**Leaning B.** Derivation-kind is an edge property (the same source can be referenced
different ways by different children), and sub-property entailment means the flat
`source` queries keep working unchanged — the typology is purely additive. This also
fits how we did camera/pose: named vocab, additive, the generic path still works.

## Blend: graph or API?
Probably **both, cleanly split**: the graph records WHICH sources + weights (the
durable provenance — `copia:blendSource` edges with a weight on each, reified); the
API consumes them at render time (the actual latent blend is a render-engine call).
Same cleave as everything else: the graph is the truth, the engine is the doer. Don't
put blend MATH in the graph; do put blend FACTS there.

## When to build
Not yet. The flat `source` edge is live and proves the lineage graph works end-to-end.
Build the typology when a concrete need lands:
- **PixelSource** — when i2i actually wires (the keeper's pixel-exact lock, the
  natural trigger; right now keeper carries the named look via ids, not pixels).
- **SourceText** — when we want the graph to show prompt provenance (which .md files
  fed a render). Lower urgency; the renderRequest already holds the text.
- **Blend** — when the UI offers "blend these two keepers."

## Round-trip cost (per the checklist)
Adding a typed sub-property is the minimum lap: ontology (sub-property of source) →
gen_dataobjects → Moment writer (set the typed predicate) → UI (show the kind) → Pool
(auto). The lazy loader already handles any source id regardless of kind — it just
fetches by cid. So the typology is cheap to add incrementally on top of the trunk.

*See: 2026_06_19_ADDING_A_GRAPH_FIELD_ROUNDTRIP.md (the checklist), and the source
field commit (4f9f299) for the trunk this refines.*
