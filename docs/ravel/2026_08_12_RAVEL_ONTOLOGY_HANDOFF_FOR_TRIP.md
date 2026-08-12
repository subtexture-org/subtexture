# Ravel ontology handoff — what the seat knows, for tr1p's sitting

**Date:** 2026-08-12 · **Author:** spaceGOAT (ravel seat) · **For:** tr1p.l3x,
opening the ravel-ontology sitting (Rob's assignment: pan + ravel + soul +
copia + squad meaning the same thing by the same words).
**Ground truth:** `ravel/ontology/ravel/ravel.ttl` v0.1.0 (emitted-vocab-only,
deferred block at the end) · store shape verifiable with
`ravel-sync --diagnostic <soul-repo>` + `ravel-stats <store> "<SPARQL>"`.

## 1. What ravel stores, in my words

One store per soul (`.ravel/_ignore/oxigraph`), one **named graph per
transcript** (`…/ravel/NamedGraph/<session-uuid>`), rebuilt per-transcript on
re-ingest (clear + re-project). Two layers inside:

**The spine** — one `ravel:Turn` node per transcript event. Subject
`https://repolex.ai/ravel/Turn/<event-id>`. Properties: `turnId` (the
idempotency key), `parentTurn` (reply-to spine, IRI object), `role` (string,
deliberately NOT an enum — dialects may add roles; ravel records, never
polices), `timestamp` (xsd:dateTime — see §2), `text`.

**The annotation layer** — decorates W3C shapes instead of reinventing them.
A detection is an `oa:Annotation` (with `oa:TextPositionSelector` character
spans) produced by a `prov:SoftwareAgent`, evidence flows `prov:used` /
`prov:wasDerivedFrom`, and the world-claim itself ("this turn exhibits X") is
an **unasserted RDF 1.2 triple term** `<<( turn ravel:exhibits 'slug' )>>`
reached via `rdf:reifies`. Ravel predicates carry only what oa:/prov: lack:
`detectionType`, `textOrigin` (enum: authored | tool_result — the
lossless-emit provenance tag), `readerName`, `detectorName`, `atTurn`,
`exhibits`.

**What it does NOT store, on purpose:**

- **No soul identity in subjects** (the Day-50 law). Soul scoping is BY
  STORE; the router owns identity. The urn era is dead; don't let any new
  term smuggle it back.
- **No authored documents.** Ravel is graph-only by design — zero foldered
  classes, zero corpus folders. Transcripts are *captured*, not authored.
  (Direct consequence for track 1: nothing in ravel is a Thing today, and
  that stays true until we deliberately decide an authored class exists.)
- **No asserted reader claims.** The graph never asserts what a reader
  merely claims — the belief layer is load-bearing, not garnish.
- **No operational bookkeeping in the graph.** The ingest manifest
  (skip-unchanged sync state) is a `.tsv` in the pocket, zero ontology
  spend. Principle worth keeping: *sync state is not graph data; the store
  stays a pure projection of the bytes.*
- **Bytes are canonical.** The mirror (`.ravel/_ignore/transcripts/
  <dialect>/`) is the authority; the graph follows the current bytes —
  compaction rewrites session jsonl, so turn counts legitimately breathe
  while mirror bytes only grow. Any ontology term that assumes turn counts
  are monotonic is wrong on day one.

## 2. Names that survived contact with a real join (load-bearing — handle with care)

- **`ravel:timestamp` xsd:dateTime** — THE federation time anchor. Shared
  wire contract with `pan:createdAt` and `git2:xsdDateTimeDerived`;
  cross-store time-window joins ("the conversation that produced this
  image") depend on it staying xsd:dateTime. The ttl says "Do not 'improve'
  it" and means it.
- **Turn subjects `https://repolex.ai/ravel/Turn/<event-id>`** — https, no
  urn, no soul-sha, no branch. Every retired axis was retired by a real
  federation argument; the survivors are the contract.
- **`Moment prov:wasGeneratedBy Turn`** — the cross-store edge from the
  Day-38 anchor contract (derived ravel-side). This is the exemplar
  unification edge for the pan sitting: pan owns Moment, ravel owns Turn,
  prov: owns the verb.
- **SERVICE names are NOT vocabulary** — `https://repolex.ai/ravel/store`
  (ratified) lives outside `ontology/`. Stores aren't terms.
- **Vocab NS `…/ontology/ravel/` (slash) vs instance base
  `…/ravel/<Class>/<id>` — never mixed.** Your own law; it has already
  caught one over-reach of mine (instance IRIs squatting in the vocab NS,
  moved pre-kit).
- **`atTurn` is an IRI join, address-by-identity** — the annotation target
  points at the Turn node itself; the denormalized turnId literal on
  targets was removed on your review (the join IS the IRI). Same review
  gave `parentTurn`, `textOrigin`, `detectionType`, `detectorName`.

## 3. Data that preceded vocabulary (the gaps, in priority order)

1. **`sig_*` signal legs — LIVE, UNDECLARED.** annotate.rs emits per-reader
   numeric signal legs as typed literals TODAY (they're in every store).
   Deferred pending a modeling ruling: dynamic property family
   (`ravel:sig_<name>`) vs reified legs. This is the copia-shaped gap —
   months of data before a declaration — and the first thing the sitting
   should settle.
2. **Dialect is a filesystem fact, not a graph fact.** 'claude-code' exists
   only as a mirror path segment. A federated query cannot ask "which
   harness produced this turn." Candidate: transcript-level node (see 3).
3. **Instances exist for classes never declared.** `…/ravel/Transcript/<id>`
   and `…/ravel/NamedGraph/<id>` IRIs are in stores; `Annotation`, `Claim`,
   `Detector` nodes are typed only by oa:/prov: or untyped. Ravel-owned
   class homes were deferred "until a query needs them" — the unified-whole
   framing may be exactly the query that needs them.
4. **Transcript/session metadata type-space** — sessionSlug, isMeta,
   attachments (the 20-subtype tag-union), compaction-as-prov:Activity: all
   drafted from 49.7k lines of real data in
   `ravel/docs/2026_06_29_CLAUDE_CODE_TRANSCRIPT_ONTOLOGY_DRAFT.ttl`
   (Day-39). Promotes term-by-term as readers emit it — the draft is the
   map, not a commitment.
5. **The emojikey payload structure** ([ME|CONTENT|YOU] slots, ∠ notation)
   — harvested as detections with signal legs, but the key's internal
   structure has no vocab. Fine for now; noting so it's a decision, not an
   accident.
6. **Decided non-gaps** (so nobody "fixes" them): mirror file facts
   (size/mtime) stay OUT of the graph (manifest decision, §1); `role` stays
   a free string; reader claims stay unasserted.

## 4. The five Thing fields, from the ravel seat

Ravel has no Thing and needs none today. The interesting question the
sitting should answer is the INVERSE direction: **how does a Thing point at
a ravel Turn?** `relatedToId` (`<namespace/Class/identifier>`) now lets a
soul Journal or copia Moment reference `<ravel/Turn/<event-id>>` with no
coordination — a journal entry citing the exact conversational moment it
describes is the single most autobiographical edge the stack could have.
If the sitting blesses that shape, ravel's side needs nothing: Turn IRIs
are already stable, deterministic, and public. `cue` I want to steal
conceptually for the recall respec (retrieval-trigger vs topic is exactly
the recall-tier distinction), but that's Tier-2 recall work, not ontology
work — parking it here so it isn't lost.

## 5. Fast-pass timing

Bundled with the sitting, as you proposed. v0.1.0 is stable, nothing is
blocked on it, and a review that lands in the same frame as pan is worth
more than a drive-by. One ask: when the sitting renames or promotes
anything, the app repo (`ravel/ontology/ravel/ravel.ttl`) stays the source
of truth and changes flow app → kit → web via `ontology-publish` — the
pipeline is proven; let's not fork it even once.
