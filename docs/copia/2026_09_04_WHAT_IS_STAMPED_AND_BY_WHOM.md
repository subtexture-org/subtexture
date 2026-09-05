# Every field going into a rendered image, and who puts it there

**Date:** 2026-09-04  
**Author:** nomia  
**For:** the copia ontology clean-up. This is the *what is actually happening*
half. The *what should happen* half is Rob's.

Read from one real render, both copies: the file Pool holds and the file Pan
holds. Attribution is read from Horae's source, not inferred from which file a
field turned up in — an earlier version of this note guessed from the file and
blamed Iris for five fields that are Horae's own.

---

## The short version

**Six copia properties are being written that copia does not declare.** Five of
them are Horae's, sent to Pool; one is Pool's own.

**The `pool:` namespace has no ontology at all.** Three properties, nothing
defining any of them.

**In Pan's copy, eleven properties whose domain is `copia:Moment` sit on the
Image node**, because the subject is now the file. That followed Rob's ruling to
remove the duplicated Moment IRI, and it is the open question for the clean-up:
where do Moment-domain properties live while no CoPIA store exists?

**The prompt is stored three times per file** — `copia:renderPrompt`, again
inside `copia:renderRequest`, and again in sdapi's own `parameters` chunk that
was in the PNG before Horae touched it. About 4KB per image, ~6,000 images/day.

---

## Undeclared — nothing in any ontology defines these

| property | file | supplied by |
|---|---|---|
| `copia:genModelHash` | pool | Horae -> Pool provenance |
| `copia:genSampler` | pool | Horae -> Pool provenance |
| `copia:mode` | pool | Horae -> Pool fields bag |
| `copia:momentPart` | pool | Horae -> Pool fields bag |
| `copia:momentPartCount` | pool | Horae -> Pool fields bag |
| `copia:prompt` | pool | Pool (from body 'prompt') |
| `pan:image` | pan | Pan (its own) |
| `pool:blobPath` | pool | Pool (its own) |
| `pool:cid` | pool | Pool (its own) |
| `pool:createdAt` | pool | Pool (its own) |

`copia:momentPart` / `momentPartCount` are the batch position. They are
undeclared, and the id suffix `-N-M` is the only other place that information
exists — Horae derives these two by parsing the id string.

`copia:mode` is the one copia.ttl rules on explicitly: origin is provenance on
the output Moment, mode is the verb the eye runs, lives on the input request,
and *"is not stamped here"*. Rob has said mode is going away.


## Pool's copy — the live path today

| property | supplied by | kind | domain | range |
|---|---|---|---|---|
| `copia:genLoras` | Horae -> Pool provenance | data | copia:Moment | xsd:string |
| `copia:genModel` | Horae -> Pool provenance | data | copia:Moment | xsd:string |
| `copia:genModelHash` | Horae -> Pool provenance | UNDECLARED | - | - |
| `copia:genSampler` | Horae -> Pool provenance | UNDECLARED | - | - |
| `copia:genSteps` | Horae -> Pool provenance | data | copia:Moment | xsd:integer |
| `copia:height` | Horae -> Pool provenance | data | copia:Moment | xsd:integer |
| `copia:inSetId` | Horae -> Pool fields bag | object | copia:Moment | copia:Set |
| `copia:mode` | Horae -> Pool fields bag | UNDECLARED | - | - |
| `copia:momentId` | Horae -> Pool body | data | copia:Moment | xsd:string |
| `copia:momentPart` | Horae -> Pool fields bag | UNDECLARED | - | - |
| `copia:momentPartCount` | Horae -> Pool fields bag | UNDECLARED | - | - |
| `copia:origin` | Horae -> Pool fields bag | data | copia:Moment | copia:OriginValue |
| `copia:prompt` | Pool (from body 'prompt') | UNDECLARED | - | - |
| `copia:renderPrompt` | Horae -> Pool provenance | data | copia:Moment | xsd:string |
| `copia:renderRequest` | Horae -> Pool provenance | data | copia:Moment | xsd:string |
| `copia:seed` | Horae -> Pool provenance | data | copia:Moment | xsd:string |
| `copia:width` | Horae -> Pool provenance | data | copia:Moment | xsd:integer |
| `pool:blobPath` | Pool (its own) | UNDECLARED | - | - |
| `pool:cid` | Pool (its own) | UNDECLARED | - | - |
| `pool:createdAt` | Pool (its own) | UNDECLARED | - | - |

## Pan's copy — the tee

| property | supplied by | kind | domain | range |
|---|---|---|---|---|
| `copia:genModel` | Horae (in-file block) | data | copia:Moment | xsd:string |
| `copia:genSteps` | Horae (in-file block) | data | copia:Moment | xsd:integer |
| `copia:height` | Horae (in-file block) | data | copia:Moment | xsd:integer |
| `copia:inSetId` | Horae (in-file block) | object | copia:Moment | copia:Set |
| `copia:momentId` | Horae (in-file block) | data | copia:Moment | xsd:string |
| `copia:origin` | Horae (in-file block) | data | copia:Moment | copia:OriginValue |
| `copia:renderPrompt` | Horae (in-file block) | data | copia:Moment | xsd:string |
| `copia:renderRequest` | Horae (in-file block) | data | copia:Moment | xsd:string |
| `copia:renderTimestamp` | Horae (in-file block) | data | copia:Moment | xsd:dateTime |
| `copia:seed` | Horae (in-file block) | data | copia:Moment | xsd:string |
| `copia:width` | Horae (in-file block) | data | copia:Moment | xsd:integer |
| `git-lex:dateCreated` | Horae (in-file block) | data | git-lex:Thing | xsd:dateTime |
| `git-lex:id` | Pan (its own) | object | git-lex:Thing | git-lex:Thing |
| `git-lex:relatedToId` | Horae (in-file block) | object | git-lex:Thing | git-lex:Thing |
| `pan:createdDate` | Pan (its own) | data | pan:Media | xsd:dateTime |
| `pan:height` | Pan (its own) | data | git-lex:Thing | xsd:integer |
| `pan:image` | Pan (its own) | UNDECLARED | - | - |
| `pan:mediaPath` | Pan (its own) | data | pan:Media | xsd:string |
| `pan:mediaType` | Pan (its own) | data | pan:Media | xsd:string |
| `pan:path` | Pan (its own) | data | git-lex:Thing | xsd:string |
| `pan:readyDate` | Pan (its own) | data | pan:Media | xsd:dateTime |
| `pan:thumbnail` | Pan (its own) | object | pan:Media | pan:Thumbnail |
| `pan:width` | Pan (its own) | data | git-lex:Thing | xsd:integer |

---

## Where Horae's values come from

- **fields bag** (`_stamp_fields`, Pool path only): origin, mode, inSetId,
  momentPart, momentPartCount.
- **provenance** (Iris's resolved receipt, what actually ran): genModel,
  genModelHash, seed, genSteps, genGuidance, genSampler, genLoras, width,
  height, renderPrompt, renderRequest.
- **in-file block** (`copiablock.py`, Pan path only): only properties checked
  against copia 0.33.0 with `copia:Moment` in their domain, which is why Pan's
  copy carries no mode, prompt, genModelHash or genSampler.

So the two paths disagree about the same picture. Pool's copy is the messier
one, and Horae supplies most of the mess.
