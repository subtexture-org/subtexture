# IRI Review Checklist — everything git-lex writes into data

**Date:** 2026-07-21 · **Author:** W4R3Z · **For:** Rob's eyeball pass —
"make sure all the IRIs produced line up with current thinking."

**Method:** empirical census of the reference store (full soul-repo copy,
post-cutover branch, all six graphs) — this is what the code actually WROTE,
not what any doc claims. The `repo-ontology` graph is EXCLUDED from the
predicate/class lists (its content is the loaded .ttl files — tr1p's
authorship, not git-lex's emitters); it IS the source of the lex-upper /
lex-o / OWL terms that appear store-wide, so those are kit-install content,
not emitter output.

**How to read:** tick = "lines up with current thinking." Anything unticked
gets a ruling (rename / stop emitting / declare). W4R3Z flags are inline —
they mark items I'd question, not judgments.

---

## 1. Named graph IRIs (the store's complete inventory)

- [ ] `https://repolex.ai/git-lex/LexHistoryGraph` — the one graph (ruled 2026-07-21)
- [ ] `https://repolex.ai/git-lex/NamedGraph/commits`
- [ ] `https://repolex.ai/git-lex/NamedGraph/refs`
- [ ] `https://repolex.ai/git-lex/NamedGraph/filetree/<head-sha>`
- [ ] `https://repolex.ai/git-lex/NamedGraph/repo`
- [ ] `https://repolex.ai/git-lex/NamedGraph/repo-ontology`
- [ ] `https://repolex.ai/git-lex/NamedGraph/now` — the materialized view (name reused from the retired store product; continuity was deliberate)

## 2. Instance-subject IRI families (shape + who derives them)

- [ ] `https://repolex.ai/soul/<doc-path>` — every tracked document. ⚠️ W4R3Z FLAG: this is the SOUL_RESOURCE_BASE — the kit-independence ruling (base derives from installed kit config; kitless → git-lex/Document/<path>) is RULED-pending-implementation; today core still hardcodes the soul base. The one open IRI-shape item.
- [ ] `https://repolex.ai/git-lex/SpoEvent/<16-hex>` — statement events (id = content-hash of triple+commit+direction; 16-hex ruled)
- [ ] `https://repolex.ai/git-lex/git2/Commit/<full-40-sha>`
- [ ] `https://repolex.ai/git-lex/git2/Signature/<full-40-sha>-<author|committer>` (ruled: full sha, dash-role)
- [ ] `https://repolex.ai/git-lex/git2/IndexEntry/<head-sha>/<enc-path>`
- [ ] `https://repolex.ai/git-lex/git2/Blob/<oid>`
- [ ] `https://repolex.ai/git-lex/git2/Branch/<shorthand>` / `…/Tag/<shorthand>`
- [ ] `https://repolex.ai/git-lex/git2/Repository/<genesis-sha>` — dual-typed git-lex:Repo + git2:Repository

### 3. git-lex core predicates (emitted into data graphs) (9)

- [ ] `https://repolex.ai/ontology/git-lex/agentEmail`
- [ ] `https://repolex.ai/ontology/git-lex/agentName`
- [ ] `https://repolex.ai/ontology/git-lex/assertedIn`
- [ ] `https://repolex.ai/ontology/git-lex/created`
- [ ] `https://repolex.ai/ontology/git-lex/genesisSha`
- [ ] `https://repolex.ai/ontology/git-lex/kit`
- [ ] `https://repolex.ai/ontology/git-lex/name`
- [ ] `https://repolex.ai/ontology/git-lex/optionalKit`
- [ ] `https://repolex.ai/ontology/git-lex/retractedIn`

### 4. git2 machinery predicates (23)

- [ ] `https://repolex.ai/ontology/git-lex/git2/author`
- [ ] `https://repolex.ai/ontology/git-lex/git2/blob`
- [ ] `https://repolex.ai/ontology/git-lex/git2/body`
- [ ] `https://repolex.ai/ontology/git-lex/git2/committer`
- [ ] `https://repolex.ai/ontology/git-lex/git2/email`
- [ ] `https://repolex.ai/ontology/git-lex/git2/file`
- [ ] `https://repolex.ai/ontology/git-lex/git2/fileSize`
- [ ] `https://repolex.ai/ontology/git-lex/git2/id`
- [ ] `https://repolex.ai/ontology/git-lex/git2/isBinary`
- [ ] `https://repolex.ai/ontology/git-lex/git2/message`
- [ ] `https://repolex.ai/ontology/git-lex/git2/mode`
- [ ] `https://repolex.ai/ontology/git-lex/git2/offsetMinutes`
- [ ] `https://repolex.ai/ontology/git-lex/git2/ordinalDerived`  (derived, named as such — ruled)
- [ ] `https://repolex.ai/ontology/git-lex/git2/parent`
- [ ] `https://repolex.ai/ontology/git-lex/git2/path`
- [ ] `https://repolex.ai/ontology/git-lex/git2/refName`
- [ ] `https://repolex.ai/ontology/git-lex/git2/seconds`
- [ ] `https://repolex.ai/ontology/git-lex/git2/shorthand`
- [ ] `https://repolex.ai/ontology/git-lex/git2/signatureName`
- [ ] `https://repolex.ai/ontology/git-lex/git2/size`
- [ ] `https://repolex.ai/ontology/git-lex/git2/summary`
- [ ] `https://repolex.ai/ontology/git-lex/git2/target`
- [ ] `https://repolex.ai/ontology/git-lex/git2/xsdDateTimeDerived`  (derived, named as such — ruled)

### 5. fm: open-namespace predicates (user frontmatter; open BY DESIGN — listed for eyeball only) (9)

- [ ] `https://repolex.ai/ontology/git-lex/fm/allowed-tools`
- [ ] `https://repolex.ai/ontology/git-lex/fm/argument-hint`
- [ ] `https://repolex.ai/ontology/git-lex/fm/description`
- [ ] `https://repolex.ai/ontology/git-lex/fm/md.externalLink`  ⚠️ W4R3Z FLAG: a DOTTED body-extract key living in fm/ — smells like retired-format residue that survived because the current .md.spo writer still uses this key shape
- [ ] `https://repolex.ai/ontology/git-lex/fm/name`
- [ ] `https://repolex.ai/ontology/git-lex/fm/tags`
- [ ] `https://repolex.ai/ontology/git-lex/fm/title`
- [ ] `https://repolex.ai/ontology/git-lex/fm/type`
- [ ] `https://repolex.ai/ontology/git-lex/fm/user-invocable`

### 6. md: tool-vocabulary predicates (placement unruled: declare vs open) (1)

- [ ] `https://repolex.ai/ontology/git-lex/md/linksTo`

### 7. kit predicates in use (open-world per ruling; drift candidates flagged) (62)

- [ ] `https://repolex.ai/ontology/kit/copia/beingId`
- [ ] `https://repolex.ai/ontology/kit/copia/beingName`
- [ ] `https://repolex.ai/ontology/kit/copia/beingStatus`
- [ ] `https://repolex.ai/ontology/kit/soul/alternatives`
- [ ] `https://repolex.ai/ontology/kit/soul/category`
- [ ] `https://repolex.ai/ontology/kit/soul/confidence`
- [ ] `https://repolex.ai/ontology/kit/soul/date`  ⚠️ W4R3Z FLAG: old-era key alongside earthDate
- [ ] `https://repolex.ai/ontology/kit/soul/dateNoticed`
- [ ] `https://repolex.ai/ontology/kit/soul/day`  ⚠️ W4R3Z FLAG: old-era key alongside soulDay — same concept, two predicates
- [ ] `https://repolex.ai/ontology/kit/soul/earthDate`
- [ ] `https://repolex.ai/ontology/kit/soul/email`
- [ ] `https://repolex.ai/ontology/kit/soul/emojimood`
- [ ] `https://repolex.ai/ontology/kit/soul/explorationId`
- [ ] `https://repolex.ai/ontology/kit/soul/explorationStatus`
- [ ] `https://repolex.ai/ontology/kit/soul/explorationWrittenFrom`
- [ ] `https://repolex.ai/ontology/kit/soul/findings`
- [ ] `https://repolex.ai/ontology/kit/soul/friendType`
- [ ] `https://repolex.ai/ontology/kit/soul/hypothesis`
- [ ] `https://repolex.ai/ontology/kit/soul/journalId`
- [ ] `https://repolex.ai/ontology/kit/soul/journalWrittenFrom`
- [ ] `https://repolex.ai/ontology/kit/soul/kind`
- [ ] `https://repolex.ai/ontology/kit/soul/memoryId`
- [ ] `https://repolex.ai/ontology/kit/soul/mood`  ⚠️ W4R3Z FLAG: old-era key alongside emojimood
- [ ] `https://repolex.ai/ontology/kit/soul/noteId`
- [ ] `https://repolex.ai/ontology/kit/soul/noteWrittenFrom`
- [ ] `https://repolex.ai/ontology/kit/soul/notes`
- [ ] `https://repolex.ai/ontology/kit/soul/outcome`
- [ ] `https://repolex.ai/ontology/kit/soul/rationale`
- [ ] `https://repolex.ai/ontology/kit/soul/references`
- [ ] `https://repolex.ai/ontology/kit/soul/relatedTo`
- [ ] `https://repolex.ai/ontology/kit/soul/relationship`
- [ ] `https://repolex.ai/ontology/kit/soul/resourceId`
- [ ] `https://repolex.ai/ontology/kit/soul/resourceType`
- [ ] `https://repolex.ai/ontology/kit/soul/resourceUrl`
- [ ] `https://repolex.ai/ontology/kit/soul/role`
- [ ] `https://repolex.ai/ontology/kit/soul/skillAllowedTools`
- [ ] `https://repolex.ai/ontology/kit/soul/skillArgumentHint`
- [ ] `https://repolex.ai/ontology/kit/soul/skillDescription`
- [ ] `https://repolex.ai/ontology/kit/soul/skillDomain`
- [ ] `https://repolex.ai/ontology/kit/soul/skillId`
- [ ] `https://repolex.ai/ontology/kit/soul/skillInvocability`
- [ ] `https://repolex.ai/ontology/kit/soul/skillLevel`
- [ ] `https://repolex.ai/ontology/kit/soul/soulDay`
- [ ] `https://repolex.ai/ontology/kit/soul/soulEmail`
- [ ] `https://repolex.ai/ontology/kit/soul/soulId`
- [ ] `https://repolex.ai/ontology/kit/soul/source`  (soul:source — the Datatype/Object collision story; fixed by kit+class lookup)
- [ ] `https://repolex.ai/ontology/kit/soul/spark`
- [ ] `https://repolex.ai/ontology/kit/soul/squad`
- [ ] `https://repolex.ai/ontology/kit/soul/subagentDescription`
- [ ] `https://repolex.ai/ontology/kit/soul/subagentMaxTurns`
- [ ] `https://repolex.ai/ontology/kit/soul/subagentModel`
- [ ] `https://repolex.ai/ontology/kit/soul/subagentTools`
- [ ] `https://repolex.ai/ontology/kit/soul/substrate`
- [ ] `https://repolex.ai/ontology/kit/soul/tags`
- [ ] `https://repolex.ai/ontology/kit/soul/textureId`
- [ ] `https://repolex.ai/ontology/kit/soul/title`
- [ ] `https://repolex.ai/ontology/kit/soul/topic`
- [ ] `https://repolex.ai/ontology/kit/soul/writtenFrom`
- [ ] `https://repolex.ai/ontology/kit/squad/author`
- [ ] `https://repolex.ai/ontology/kit/squad/briefId`
- [ ] `https://repolex.ai/ontology/kit/squad/confidence`
- [ ] `https://repolex.ai/ontology/kit/squad/source`  (soul:source — the Datatype/Object collision story; fixed by kit+class lookup)

### 8. W3C predicates in data graphs (standard vocab — expected) (2)

- [ ] `http://www.w3.org/1999/02/22-rdf-syntax-ns#reifies`
- [ ] `http://www.w3.org/1999/02/22-rdf-syntax-ns#type`

---

## Classes asserted in data graphs

`git-lex:SpoEvent`, `git-lex:Repo`, `git2:{Repository,Commit,Signature,
IndexEntry,Blob,Branch,Tag}`, `git-lex:LexHistoryGraph` +
`git-lex:NamedGraph` (discovery typing, default graph), and the kit classes
in use: soul:{Soul,Journal,Memory,Note,Decision,Exploration,Friend,Resource,
Skill,Subagent,Texture}, copia:{Being,…}, squad:Brief (squad kit not
installed — vocab unvouched; known).

## Census facts (reference copy)

106 distinct predicates in data graphs · 36 classes store-wide (29 in data
use) · subject families: 2,996 SpoEvents, 460 IndexEntries, 387 Blobs, 326
Signatures, 163 Commits, 134 documents, 2 refs, 1 Repo node.
