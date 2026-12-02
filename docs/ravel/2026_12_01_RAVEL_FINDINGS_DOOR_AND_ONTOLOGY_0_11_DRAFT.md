# Ravel findings door and ravel.ttl 0.11: draft for review

Draft by spacegoat, for tr1pl3x to review. It answers section 5 of
`2026_12_01_DYADIC_CONVERSATIONAL_GRAPH_TOPOLOGY_SPEC.md`: how a reader that
runs outside ravel hands its findings to ravel, and what ravel stores.

Nothing here is built yet.

## 1. What stays the same

- ravel stores what a reader claims and never asserts it.
- No model runs inside raveld. The reader is its own program.
- Every stored thing has an id made from its own fields, so loading the same
  file twice changes nothing.
- A reader's findings live in that reader's own named graph
  (`ravel:readerName "spectral-spo"`), apart from the transcript.

## 2. The door

```
ravel annotate [<soul>] --reader <name> --reader-version <ver> < findings.jsonl
```

`--reader-version` is stored once, on the reader's graph. It is not part of
any entity or claim id, so running a newer reader replaces its findings
without leaving the old ones behind.

One JSON object per line. The whole file is checked before anything is
stored; one bad line refuses the file and names the line. Loading again
replaces that reader's findings for the turns the file names.

Later, the same lines can arrive from a turn handler: raveld sends each
finished turn to a local URL named in its config and stores the lines that
come back. Off unless configured. Same checks.

## 3. The lines

Three kinds. `reader` on a line must equal `--reader`.

### 3.1 `entity`: one mention

```json
{"kind": "entity", "reader": "spectral-spo", "event_type": "entity/concept",
 "event_id": "<turn id>", "start": 17, "end": 31, "source_kind": "authored",
 "signal": {"surface": "plugin:subtext", "canonical": "plugin:subtext", "score": 0.694}}
```

### 3.2 `regime`: one whole-turn finding

```json
{"kind": "regime", "reader": "spectral-spo", "event_type": "regime/muse-bridge",
 "event_id": "<turn id>", "start": 0, "end": 1529, "source_kind": "authored",
 "signal": {"delta_s": 4.49, "f_open": 8.304, "bridges": 3, "retractions": 0, "max_span": 41}}
```

### 3.3 `relation`: one subject, predicate, object claim

```json
{"kind": "relation", "reader": "spectral-spo", "event_id": "<turn that makes the claim>",
 "subj": "plugin:subtext", "pred": "relates_to", "obj": "w4r3z",
 "polarity": "assert",
 "head": {"event_id": "<turn id>", "start": 17, "end": 31},
 "tail": {"event_id": "<turn id>", "start": 74, "end": 79},
 "supersedes": null,
 "signal": {"channel": "open", "span_turns": 0, "score": 0.93}}
```

Changes from the prototype dump:

| In the dump | In this draft | Why |
|---|---|---|
| `head_span`, `tail_span` as bare pairs | `head`, `tail` with their own `event_id` | A cross-turn arc has its two ends in different turns. Without the turn, the span cannot be found. |
| `channel`, `span_turns` at top level | inside `signal` | They are the reader's measurements, like an entity's score. |
| numbers as strings (`"8.304"`) | JSON numbers | See 4.4. |
| `ts: null` | leave `ts` out | ravel takes the time from the turn. |

`supersedes`, when present, identifies the earlier relation being retracted
by the same five fields ravel builds its id from:
`{"event_id", "subj", "pred", "obj", "polarity"}`.

## 4. The checks

1. **The turn exists.** Every `event_id` is a turn in this soul's store.
2. **Offsets are Unicode code points, half open.** `0 <= start < end <=
   length of the turn's text in code points`. This is what
   `oa:TextPositionSelector` means and what the extractor emits. ravel's
   emojikey reader counts bytes today; it changes to code points in the
   same release, so `oa:start` and `oa:end` mean one thing everywhere.
3. **The surface matches.** When `signal.surface` is present,
   `text[start:end]` equals it exactly.
4. **Numbers carry their type.** A JSON integer is stored as `xsd:integer`,
   a JSON number with a fraction as `xsd:decimal`, a JSON string as text. A
   number written as a string is stored as text and will not compare as a
   number in a query, so the door refuses a string that parses as a number
   unless the key is `surface` or `canonical`.
5. **Polarity** is `assert`, `retract` or `question`.
6. **A relation's ends are known.** Each of `head` and `tail` matches an
   `entity` line in the same file or one already stored for this reader.
7. **A retraction points at something, and only a retraction does.** A
   relation with polarity `retract` must carry `supersedes`, naming a
   relation in the same file or already stored. Any other polarity must not
   carry it.

## 5. What ravel stores

### 5.1 Entity mentions and regimes: no ontology change

Each becomes an `oa:Annotation` with a text position selector, plus an
unasserted claim, as the emojikey reader's findings do today:

```turtle
_:claim rdf:reifies <<( <turn> ravel:exhibits "entity/concept" )>> ;
        prov:wasDerivedFrom <annotation> ;
        ravel:detectorName "spectral-spo" .
```

### 5.2 Entities and relations: new in 0.11

An entity is one canonical thing a reader recognises, in that reader's own
namespace under the soul:

```turtle
<…/ravel/reader/spectral-spo/entity/plugin%3Asubtext>
    a ravel:Entity ;
    ravel:entityId "plugin:subtext" ;
    ravel:readerName "spectral-spo" .

<mention annotation> ravel:mentions <…/entity/plugin%3Asubtext> .
```

A relation is an unasserted claim between two entities:

```turtle
<…/ravel/reader/spectral-spo/relation/<sha256>>
    a ravel:RelationClaim ;
    rdf:reifies <<( <…/entity/plugin%3Asubtext>
                    <…/reader/spectral-spo/pred/relates_to>
                    <…/entity/w4r3z> )>> ;
    ravel:polarity "assert" ;
    ravel:atTurn <turn> ;
    prov:wasDerivedFrom <head annotation>, <tail annotation> ;
    ravel:detectorName "spectral-spo" ;
    ravel:supersedes <…/relation/<earlier sha256>> .   # retractions only
```

The triple inside `<<( )>>` is never asserted. A query for the active graph
after turn t is: relation claims with polarity `assert` at or before t, minus
those named by a `ravel:supersedes` at or before t.

### 5.3 Terms added to ravel.ttl

| Term | Kind | Meaning |
|---|---|---|
| `ravel:Entity` | class | One canonical thing a reader recognises. Scoped to one reader and one soul. |
| `ravel:entityId` | datatype property | The reader's canonical form for the entity. Named like `ravel:turnId` and `ravel:memoryId`. |
| `ravel:mentions` | object property | From a mention annotation to its entity. |
| `ravel:RelationClaim` | class | A reader's claim that one entity relates to another, as said in one turn. |
| `ravel:polarity` | datatype property | `assert`, `retract` or `question`. |
| `ravel:PolarityValue` | datatype | The three polarity values, declared the way `ravel:TextOriginValue` is. |
| `ravel:ReaderGraph` | class | A named graph holding one reader's findings. A kind of `ravel:NamedGraph`, with an owner and visibility. Reading transcripts in again never clears it. |
| `ravel:supersedes` | object property | From a retracting claim to the claim it withdraws. |

Predicates are IRIs in the reader's namespace and are not declared in
ravel.ttl: the vocabulary is the reader's.

## 6. Settled in review with tr1pl3x

1. **Entity scope: one reader, one soul.** The scores a sweep compares
   across souls are numbers measured inside one conversation, so no entity
   needs to be shared between stores.
2. **Type stays on the mention.** An entity carries no type: the extractor
   may tag the same thing differently in two turns, and a typed entity would
   split into two.
3. **Regime numbers are stored**, as JSON numbers in `signal`: `delta_s`,
   `f_open`, `delta_h`, `bridges`, `retractions`, `max_span`, and `fiedler`
   when the reader has it. They cost no ontology terms and can be plotted
   straight from a query.
4. **Reader version** is given on the command line and stored on the
   reader's graph (section 2).
5. **A retraction always names its target** (check 7). The prototype's
   first-turn retractions were a counting fault, fixed in the dump.

## 7. Waiting on goodlux

These are ontology choices, put to goodlux by tr1pl3x. The code waits for
the answer on the first; the others change names only.

1. Reader findings live in a `ravel:ReaderGraph`, a new kind of named graph.
2. `ravel:Entity` and `ravel:RelationClaim` are kinds of `subtexture:Thing`.
3. The entity's canonical form is `ravel:entityId`, not `ravel:entityKey`.
4. `ravel:PolarityValue` is declared as a fixed list of three values.
