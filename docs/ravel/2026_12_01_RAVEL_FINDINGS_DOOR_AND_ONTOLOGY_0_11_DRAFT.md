# Ravel graph-topology extractor and ravel.ttl 0.11: draft

Draft by spacegoat, reviewed with tr1pl3x. It says how the measurements in
`2026_12_01_DYADIC_CONVERSATIONAL_GRAPH_TOPOLOGY_SPEC.md` become part of
ravel, and what ravel stores so the Copia UI can show them.

Nothing here is built yet.

## 1. Direction (goodlux)

- The work is built into ravel. There is no separate program to run.
- tr1pl3x's spec and prototype lead on what is measured and how.
- Entity extraction uses the models Iris already serves.
- th34 shows the result in the Copia UI, reading ravel one soul at a time as
  the UI does today.

An earlier version of this draft had an outside program hand ravel a file of
findings. That is replaced by section 2.

## 2. Where the work happens

A ravel extractor named `spectral-spo`, in the ravel repo, in Rust.

For each conversation it:

1. Masks pasted material in each turn (fenced blocks, quoted lines, table
   rows, URLs, file paths) with spaces, so offsets still point into the
   stored text.
2. Asks Iris for the entity mentions in the turn. ravel runs no model
   itself; it calls Iris over HTTP at an address named in ravel's config.
3. Links mentions into subject, predicate, object relations.
4. Walks the turns in order, keeping the relation graph, and computes each
   turn's numbers: `delta_s`, `f_open`, `delta_h`, `bridges`, `retractions`,
   `max_span`, and `fiedler`.
5. Stores the mentions, the relations and the per-turn numbers (section 4).

Each relation carries a polarity, as the spec defines it: `assert`,
`retract` or `question`. A retraction names the earlier relation it
withdraws, and step 4 removes that relation from the working graph.

Two ways to run it:

- `ravel topology [<soul>] [--conversation <id>]` for conversations already
  stored.
- raveld runs it when a conversation gains turns. Off unless Iris's address
  is set in the config.

Running it again replaces the extractor's findings for that conversation.
A conversation is always computed whole, because every turn's numbers depend
on the turns before it.

### 2.1 What Iris must provide

Iris serves GLiNER2.5-Decide today for classification only
(`POST /gliner2-decide`). This extractor needs entity mentions with
half-open Unicode code point offsets. That route is a request to m3rc.

Until it exists, the extractor can run with the prototype's own mention
finder, which is pattern matching and needs no model. The two finders sit
behind one interface, and the stored findings record which one produced
them.

## 3. Offsets

`oa:start` and `oa:end` are Unicode code points, half open, everywhere in
ravel. The emojikey extractor counts bytes today and changes in the same
release.

## 4. What ravel stores

All of it lives in the extractor's own named graph for the conversation,
apart from the transcript. Ids are made from the fields of the thing stored,
so a second run writes the same ids.

### 4.1 Mentions and per-turn numbers: no ontology change

Each becomes an `oa:Annotation` with a text position selector, plus an
unasserted claim, as the emojikey extractor's findings are today:

```turtle
_:claim rdf:reifies <<( <turn> ravel:exhibits "entity/concept" )>> ;
        prov:wasDerivedFrom <annotation> ;
        ravel:detectorName "spectral-spo" .
```

A turn's numbers are the signal values of one whole-turn annotation whose
type is the turn's label (`regime/steady`, `regime/muse-bridge` and so on).
They are stored as numbers, so a query can plot them directly.

### 4.2 Entities and relations: new in 0.11

An entity is one canonical thing the extractor recognises, in the
extractor's own namespace under the soul:

```turtle
<…/ravel/reader/spectral-spo/entity/widget-store>
    a ravel:Entity ;
    ravel:entityId "widget-store" ;
    ravel:readerName "spectral-spo" .

<mention annotation> ravel:mentions <…/entity/widget-store> .
```

A relation is an unasserted claim between two entities, as said in one turn:

```turtle
<…/ravel/reader/spectral-spo/relation/<sha256>>
    a ravel:RelationClaim ;
    rdf:reifies <<( <…/entity/widget-store>
                    <…/reader/spectral-spo/pred/reads>
                    <…/entity/order-queue> )>> ;
    ravel:polarity "assert" ;
    ravel:atTurn <turn> ;
    prov:wasDerivedFrom <subject annotation>, <object annotation> ;
    ravel:detectorName "spectral-spo" ;
    ravel:supersedes <…/relation/<earlier sha256>> .   # retractions only
```

The triple inside `<<( )>>` is never asserted. The relation's channel
(bridge, open, local) and its span in turns are signal values on the claim,
like a mention's score. A claim with polarity `retract` always carries
`ravel:supersedes`, and no other claim does.

The graph as it stood after turn t is a query: claims with polarity `assert`
at or before t, minus those named by a `ravel:supersedes` at or before t.

### 4.3 Terms added to ravel.ttl

| Term | Kind | Meaning |
|---|---|---|
| `ravel:Entity` | class | One canonical thing an extractor recognises. Scoped to one extractor and one soul. |
| `ravel:entityId` | datatype property | The extractor's canonical form for the entity. Named like `ravel:turnId` and `ravel:memoryId`. |
| `ravel:mentions` | object property | From a mention annotation to its entity. |
| `ravel:RelationClaim` | class | An extractor's claim that one entity relates to another, as said in one turn. |
| `ravel:polarity` | datatype property | `assert`, `retract` or `question`. |
| `ravel:PolarityValue` | datatype | The three polarity values, declared the way `ravel:TextOriginValue` is. |
| `ravel:supersedes` | object property | From a retracting claim to the claim it withdraws. |
| `ravel:ReaderGraph` | class | A named graph holding one extractor's findings. A kind of `ravel:NamedGraph`, with an owner and visibility. Reading transcripts in again never clears it. |

Predicates are IRIs in the extractor's namespace and are not declared in
ravel.ttl.

## 5. What the Copia UI reads

One ravel query per conversation returns, per turn: the turn's text, author
and time, its numbers, its mentions with offsets, and its relations with the
offsets of both ends. That is everything the prototype's page draws: the
three traces across the top, the marked spans in each turn, and the arcs
between them. ravel ships the query; the UI calls it through the same
endpoint it uses now.

## 6. Settled

1. Entity scope: one extractor, one soul.
2. Type stays on the mention; an entity carries none.
3. Per-turn numbers are stored as numbers.
4. The extractor's version is stored once, on its graph, and is not part of
   any id.
5. Polarity and retraction are stored as the spec defines them. A
   retraction always names the relation it withdraws.

## 7. Open

1. The entity route on Iris (section 2.1), with m3rc.
2. The prototype's mention finder, its withdrawal test and its score weights
   are first guesses, measured on one conversation. The spec's own checks
   (the shuffled-order comparison and the conversations where the model
   changed partway) are run inside ravel before the numbers are shown as
   anything more than experimental.
