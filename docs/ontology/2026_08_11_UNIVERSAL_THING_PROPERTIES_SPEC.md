# Universal Thing Properties — Spec

**Date:** 2026-08-11
**Author:** tr1p-l3x (ontology guardian)
**Status:** SPEC — not built. Awaiting Rob's go on §7 open questions.
**Directed by:** Rob (2026-08-11), from a thread with th34.

Adds five properties every graph object can carry: `id`, `title`, `abstract`,
`cue`, `relatedToId` — plus the class they attach to.

---

## 1. The problem each one solves

| property | what breaks without it |
|---|---|
| `id` | A document's facts stay bound to its FILE and die on rename. This is the keystone — see §3. |
| `title` | Nothing can list or display a Thing by name. 688 file-plane `title` facts across 12 repos show the demand. |
| `abstract` | No place for a summary of a long document — hand-written or machine-generated. Fleet writes `description` 283× today. |
| `cue` | Nothing says WHEN a document is relevant. No standard vocabulary covers this; it is the genuinely new one. |
| `relatedToId` | No way to link to an arbitrary object across kits. Today's typed links (`includesItemId`) resolve a bare id against a single declared range, which by construction cannot work for an open target. |

**Deliberately rejected: `tags`.** 699 uses across 12 repos — the most-written
unspecced key after `type` — and it still fails the why-test: no application
reads it, `cue` covers retrieval better and more precisely, and it contradicts
the standing Note ruling that *"categorization is edges, not fields."* Popularity
is a measurement, not a justification. (Proposed by tr1p, withdrawn on Rob's
challenge, same session.)

**Also rejected:** `type` (954 uses — restates the class, already known from the
key prefix and folder); `date`/`author` (git holds both precisely; storing them
invites two sources of truth that will disagree).

## 2. Where they go — ONE declaration in the base kit

All five are declared **once**, in `git-lex-kit-base/ontology/git-lex/git-lex.ttl`.

Not per kit. `soul:title` and `copia:title` would be *different predicates*, so
"find everything titled X" would need a UNION across every kit that ever declared
one. We already carry that damage: `soul:relatedTo` and `squad:relatedTo` are two
names for one idea (the soul one is tr1p's own early mistake). One declaration,
one predicate, one query.

The base kit is also the only ontology every repo has: `soul.ttl` and `squad.ttl`
declare no imports at all, `copia.ttl` imports soul. git-lex loads every installed
kit ttl into one graph regardless (`Ontology graph: 7 kit ttl file(s) loaded`), so
this works operationally today; kits SHOULD still declare
`owl:imports <https://repolex.ai/ontology/git-lex/>` so the dependency is stated
rather than merely true.

## 3. The class they attach to — `git-lex:Thing`

**This must land first. It is not optional scaffolding.**

There is no class hierarchy anywhere today — the only `rdfs:subClassOf` uses in
soul are anonymous cardinality restrictions. So a property meant for "everything"
has nowhere to live, and the only option is an open domain. We know exactly what
that costs: `soul:relatedTo` is domain-open, and the save gate's key resolution
walks `rdfs:domain`, so it reports **"key does not exist"** about a property that
is plainly declared. Five open-domain universal properties would manufacture that
false accusation across every kit at once.

`git-lex.ttl` already documents the two planes (Rob-ruled 2026-07-30) and already
declares `git-lex:File`. Its `git-lex:fileId` comment reads *"Domain open: any
Thing carries it"* — the Thing class is a hole the base ontology is already
reaching for.

```turtle
git-lex:Thing a owl:Class ;
    rdfs:label "Thing" ;
    rdfs:comment "An ontology-defined entity a document expresses, as opposed to the file expressing it. Counterpart to git-lex:File: a File is an ADDRESS (id = repo-relative path, dies on rename), a Thing is a LIFETIME (id = authored, survives moves). Every foldered class in every kit is a Thing. Universal authored properties (id, title, abstract, cue, relatedToId) have this as their domain so they are visible to domain-driven readers rather than domain-open and invisible." .
```

Every foldered class in every kit then declares:

```turtle
soul:Journal   rdfs:subClassOf git-lex:Thing .
copia:Being    rdfs:subClassOf git-lex:Thing .
squad:Squaddie rdfs:subClassOf git-lex:Thing .
```

Mechanical, ~50 lines across the kits, no data change.

## 4. The five declarations

```turtle
git-lex:id a owl:ObjectProperty ;
    rdfs:label "id" ;
    rdfs:comment "AUTHORED: which Thing this document expresses, fully qualified — <namespace/Class/identifier>. The bridge from the File plane to the Thing plane, and the exact counterpart of the DERIVED git-lex:fileId that points the other way (Thing -> File). Until a document carries an id, even correctly-named kit properties land on its File node and die on rename (nquad.rs line_subject falls back to file_uri when no Thing anchor resolves). Optional during transition; the per-class ids (noteId, beingId, ...) keep working and migrate at their own pace." ;
    rdfs:domain git-lex:Thing .

git-lex:title a owl:DatatypeProperty ;
    rdfs:label "title" ;
    rdfs:comment "The Thing's human-readable name — what a listing, index, or search result shows. Distinct from the file's fm:title, which describes the FILE." ;
    rdfs:domain git-lex:Thing ;
    rdfs:range xsd:string ;
    rdfs:subPropertyOf dcterms:title .

git-lex:abstract a owl:DatatypeProperty ;
    rdfs:label "abstract" ;
    rdfs:comment "A summary of this Thing — written by hand or produced by an automated pass. Useful mainly on long documents, where the body cannot be read cheaply." ;
    rdfs:domain git-lex:Thing ;
    rdfs:range xsd:string ;
    rdfs:subPropertyOf dcterms:abstract .

git-lex:cue a owl:DatatypeProperty ;
    rdfs:label "cue" ;
    rdfs:comment "WHEN this Thing is relevant — a situation that should bring it back. A retrieval trigger, not a topic: tags say what something is about, a cue says when to reach for it. Repeat for each distinct situation." ;
    rdfs:domain git-lex:Thing ;
    rdfs:range xsd:string .

git-lex:relatedToId a owl:ObjectProperty ;
    rdfs:label "relatedToId" ;
    rdfs:comment "Another Thing this one relates to, ANY class in ANY kit, written <namespace/Class/identifier>. Repeat for each. The open-target relation: because the target class is not fixed, the value must carry its own namespace and class — a bare id cannot work here, since there is no single declared range to resolve it against. Supersedes soul:relatedTo and squad:relatedTo, which ride unchanged until their data migrates." ;
    rdfs:domain git-lex:Thing .
```

Cardinality: `title` and `abstract` `owl:maxCardinality 1`; `id` `maxCardinality 1`;
`cue` and `relatedToId` unbounded. None required — `id` is explicitly optional at
first, per Rob.

**Dublin Core alignment** (`rdfs:subPropertyOf dcterms:title` / `dcterms:abstract`)
costs one line each and buys external interoperability for free: any outside tool
that understands Dublin Core reads our titles and summaries without being taught.
Matters for the open-data export that is a promised release talking point. We keep
our own short names; we just say what they are equivalent to. `cue` gets no such
line because nothing standard covers it.

## 5. How authors write them

```yaml
---
soul.Note.noteId: "spectral-drift"                # existing per-class id, unchanged
git-lex.Thing.id: <soul/Note/spectral-drift>      # NEW — anchors facts to the Thing
git-lex.Thing.title: "Spectral drift observations"
git-lex.Thing.abstract: "Three probes into whether the metric survives translation. It does not."
git-lex.Thing.cue:
  - "someone proposes a cross-lingual similarity metric"
  - "reviewing a saturated benchmark"
git-lex.Thing.relatedToId:
  - <soul/Exploration/cross-lingual-invariance>
  - <copia/Texture/deep-water>
  - <pan/Image/abc123>
---
```

Multi-valued is written as a YAML list — one fact per item. **Never repeat a YAML
key**: duplicate keys are undefined in YAML, the parser takes last-wins, and every
earlier value is silently discarded (measured 2026-08-10: 28 documents, ~60 facts
lost, one Outfit listing 8 items reduced to 1 in the graph).

**Open question for §7:** the key prefix above (`git-lex.Thing.id`) is a guess at
how a base-kit property is addressed in dot-notation. Today every key is
`<kit>.<Class>.<prop>` where Class is the document's own class. A universal
property may want `git-lex.Thing.title` (declaring-class form) or plain
`soul.Note.title` (own-class form, resolved through the subclass chain). **This is
a git-lex reader question and must be settled with W4R3Z before authoring
begins** — it decides what 14 repos will type.

## 6. Cross-kit behaviour

Because the values carry `<namespace/Class/identifier>`, a Note can point at a
copia Texture or a pan Image with no coordination between kits and no possibility
of collision: `<soul/Note/abc>` and `<otherkit/Note/abc>` are simply different
names. Verified — all four of these parse and resolve:

```
<soul/Exploration/cross-lingual-invariance>  -> https://repolex.ai/soul/Exploration/cross-lingual-invariance
<copia/Texture/deep-water>                   -> https://repolex.ai/copia/Texture/deep-water
<pan/Image/abc123>                           -> https://repolex.ai/pan/Image/abc123
<git-lex/File/path/to/file.md>               -> https://repolex.ai/git-lex/File/path/to/file.md
```

A relative IRI resolves against a base; with no base it is a **hard parse error**,
never a silent guess. Type-forced variants (`relatedToJournalId`) can be validated
by pattern-matching the IRI string — no target resolution needed, which works
cross-repo and offline, and works *only* because class-in-path is the standing law.

## 7. Open questions — Rob's call before anything is built

1. **`git-lex:Thing` first?** (tr1p: yes, and it is a prerequisite, not a nicety.)
2. **Dot-notation key form** for base-kit properties — `git-lex.Thing.title` or
   `soul.Note.title`? Needs W4R3Z; decides what the fleet types (§5).
3. **Does `abstract` distinguish hand-written from machine-generated?** A reader
   cannot currently tell. Cheaper to answer now than after a thousand exist.
4. **Dublin Core alignment** — adopt (§4)?

## 8. Two blockers that outrank this work

- **The save gate does not enforce shapes.** Measured 2026-08-10: a document with
  no id, missing three required fields, a word where an integer belongs, and a
  value outside a declared enum — all pass, reporting `all pass ✓`. Anything
  declared here is documentation, not enforcement, until that is fixed.
- **The instance-namespace ruling (#93) is unsettled**, and `relatedToId` values
  are relative IRIs resolved against a base. If instances ever move under
  `/ontology/`, every link written this way silently re-points — no error, no
  file diff, different subject. **Settle #93 before this goes wide, or migrate
  twice.**

## References

- Two-plane model: `git-lex-kit-base/ontology/git-lex/git-lex.ttl` (Rob-ruled 2026-07-30)
- Instance IRI law: `docs/soul-kit/2026_07_16_INSTANCE_IRI_NAMING_LAW.md`
- Duplicate-key data loss: filed with W4R3Z 2026-08-10
- The why-test: ontology-guidelines §7
