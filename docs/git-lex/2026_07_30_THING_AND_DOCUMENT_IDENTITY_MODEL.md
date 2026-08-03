# The Thing & File Identity Model

**Status: PROPOSAL — for tr1p.lex review. No ontology edits should happen from this doc alone.**

**2026-07-30 rulings folded in (Rob, direct):** the document-plane class is
**File** (not Document — "a Document reads as a structured thing; File is
that-thing-at-the-end-of-the-path"); id properties are **per-class**
(`journalId`, `beingId`… — `thingId` was only ever a generic stand-in in
discussion, never a literal name); the Thing→File connection is the
**`fileId` property** (derived at save from being-in-the-repo, never authored
in frontmatter, changes when the file moves); and **urns are dead** — https
IRIs everywhere, no exceptions.

**Authors:** W4R3Z (drafting), from working sessions with Rob (lux), 2026-07-29/30.
**Audience:** tr1p.lex first (ontology impact + review), then the squad.
**Companion docs:** `2026_07_21_ONE_GRAPH_AS_SHIPPED.md`, `2026_07_21_IRI_REVIEW_CHECKLIST.md`, lUX migration post-mortem (`docs/copia/2026_07_29_GIT_LEX_SYNC_POSTMORTEM.md`).

---

## 0. Why this document exists

Three months of building produced a working temporal semantic graph — and a
recurring class of confusion that kept resurfacing wearing different masks:
`@`-subjects, bare-name wikilinks, the slug index (deleted), string-ID
foreign keys in copia, "should identifiers be IRIs," the SOUL.md
lives-in-the-root exception, the urn:soul: vs https IRI split. Every one of
these was the same unanswered question underneath:

> **What is a Thing, what is a document, and which one does a reference
> point at?**

We kept building around the question. This doc answers it, states WHY each
answer is correct (with the scars that prove it), and assesses what has to
change in the existing ontologies to conform.

---

## 1. The model

### Law 1 — Two planes: files and Things

Everything in a git-lex repo is a **file** (at a path, with a temporal
history). Some files additionally **express a Thing** — an ontology-defined
entity with its own identity.

- A file is *always* a File. It *may* express a Thing.
- The two natures never share an identity. They are connected by the
  derived `fileId` property (Law 5).

**Why:** every identity bug we've had came from letting one nature borrow
the other's identity. Path-as-Thing-identity broke on SOUL.md (a Soul that
lives in the root) and breaks on every move/rename. Thing-identity-for-
plain-files can't exist (arbitrary markdown repos have no frontmatter).
Separate planes, each with the strongest identity it can actually have.

### Law 2 — The uniform IRI shape

Every node's IRI is:

```
<namespace>/<Class>/<id>
```

No exceptions. What varies is only what the id IS per class:

| Node kind            | Class          | id                          | IRI stable across file moves? |
|----------------------|----------------|-----------------------------|-------------------------------|
| Domain Thing         | soul:Journal…  | its per-class id (Law 3)    | **yes**                       |
| File                 | git-lex:File   | its repo-relative path      | no — and that is correct (Law 4) |
| git machinery        | git2:Commit    | its sha                     | yes (immutable)               |
| Pool blob            | pool:Image…    | its cid                     | yes (content-addressed)       |

**Why:** IRI ≠ path. The IRI is the *ontology-defined* address. It happens
to coincide with the path for foldered Things (`Copia/Place/the-wayside.md`
reads as class+id) — that coincidence is a pleasant convention and MUST NOT
be confused for the identity mechanism. SOUL.md is the standing proof: a
soul:Soul living at the repo root, same Thing, same IRI, wherever the file
goes. Note that git2 (sha) and Pool (cid) already obey this law naturally —
the model unifies what the healthy parts of the system already do.

### Law 3 — Thing identity: the id property

Every ontology class declares an id property. Uniqueness is **enforced
per class at save time** (two Journals with the same id would be one IRI —
a collision, rejected loudly). Global uniqueness across the repo is then
automatic at the IRI level: class+id.

- ids are human-readable, agent-authored, class-free strings. The class is
  NOT baked into the id — a Thing that gets reclassified (Note → Memory;
  it happens, see the lUX migration) must keep a workable identity story.
- The id property's name is **per-class** (`journalId`, `beingId`…) —
  **Rob-ruled 2026-07-30**. (`thingId` in earlier drafts was a generic
  stand-in for "the class's id property," never a literal name.)
- **CONVENTION-AS-LAW — Rob-ruled 2026-08-02**: the id property IS
  `lowerFirst(ClassName) + "Id"`, by definition. No annotation, no per-class
  declaration mechanism — the class name determines it (an earlier draft's
  declaration annotation restated what the name already determines; deleted).
  "Declared in the ontology" means exactly: the class ships a property of
  that name. A file-expressed class with no `<class>Id` property is a KIT
  BUG — its files anchor nothing and the emitter says so loudly. soul
  conforms 17/17; copia conforms; `File`→`fileId` conforms. The
  pattern-breakers (pool's `cid`, git2's sha) are machine-derived classes
  that never pass through frontmatter — documented non-cases, ruled
  non-blockers (Pool is being replaced by Pan). Any id-valued property that
  is NOT the class's own `<class>Id` must be a declared reference property
  with a range (Law 6).

**Why per-class uniqueness is the minimum:** it is structural, not policy —
the IRI shape requires it. Rob has ruled this one: "you can't have two
things and reliably tell them apart without an id — enforced, must-have."

### Law 4 — File identity: the path, temporally understood

The class is **File** — Rob-ruled 2026-07-30: "a Document is more of a
structured thing; what we want here is that-thing-at-the-end-of-the-path."

A File's id is its repo-relative path. A File node is therefore **an
address, not a lifetime**: the node `git-lex/File/README.md` is "whatever
lives at README.md," through time. Content changes, deletions, and a later
unrelated file at the same path are all states of that address, recorded
in history with commit timestamps.

**Why:** git itself has no concept of "the same file" — file-lineage across
renames is a similarity heuristic, not a fact. Rob's ruling: "a file is
BY DEFINITION at-this-commit — a temporary state of being; the identifier
is the path, not the path-at-commit." The history graph carries the
temporal truth; the File node carries the address.

### Law 5 — The fileId property

Every Thing carries a **`fileId`** — the path of the file it lives in
(Rob-ruled 2026-07-30). It is **derived at save from being-in-the-repo**,
never authored in frontmatter, and it changes when the file moves. Since a
File's identity IS its path, "fileId = path" and "points at the File node"
are the same statement:

```
<ns>/<Class>/<id>  --[fileId]-->  git-lex/File/<path>
```

Consequences, all free:
- **Move history:** a moved file = old fileId fact retracted, new one
  asserted, both timestamped. "Where has this Thing lived" is an ordinary
  temporal query. No special rename machinery.
- **The bare-markdown tier:** a repo with no kits still yields a full
  graph of File nodes + linksTo edges — a queryable temporal link-graph
  of any markdown repo, day zero, no frontmatter needed.
- **Facts land on the right plane by nature:** prose links and file
  metadata on the File node; ontology properties on the Thing node.

### Law 6 — References, one rule per plane

- **Prose (wikilinks) follow documents.** `[[...]]` holds a repo-relative
  path (the path law, ruled 2026-07-28). Temporal: the link means "at this
  commit, this text pointed at that address." If the target moves and the
  prose isn't updated, the link dangles — and the dangle is TRUE data
  about the text, not damage. Editors may offer fixes; the graph never
  silently re-points prose.
- **Frontmatter reference properties follow Things.** A reference field
  holds the target's id; the ontology declares the property's range; the
  emitter converts to the target's IRI. Resolution is declared, never
  guessed: id → one class's id-space → one Thing. Dangling references
  REJECT at save (same posture as the path law).
- **String-ID foreign keys are outlawed.** A string field named `xxxId`
  holding a reference the ontology doesn't declare as an object property
  (copia's `lookBeingId` family) is the relational pattern smuggled into a
  graph — invisible to link-following and validation. These become
  declared reference properties.
- Wikilink-to-Thing resolution needs NO infrastructure: link (path, commit)
  joins to the Thing whose fileId was that path at that commit — at query
  time, from two facts already in the graph. This is what finally replaces
  the deleted resolver index with nothing at all.

**Why:** every reference bug of the last three months was a reference that
didn't know which plane it lived on (`@SOUL.md | mentions | 1ux` was
simultaneously a path-ish subject, a name-ish object, and neither).

### Law 7 — Lexicon

Banned words, because each one imports a broken model: **slug** (blog-era
derived-name + resolver infrastructure; say *id* or *path*), **mint**
(nothing is minted; everything derives), **ledger** (say one graph /
SpoEvents / history).

---

## 2. What this changes in git-lex (the emitter — W4R3Z's side)

The **sidecar format does not change** — sidecars store keys, paths, and
values, never IRIs. All changes are in derivation:

1. Subject re-anchoring: Thing facts emit under `<ns>/<Class>/<id>`
   IRIs instead of path-derived resource IRIs. File facts emit under
   `git-lex/File/<path>`.
2. Emit the derived fileId fact per classed file.
3. Save-time enforcement: per-class id uniqueness (hard reject), reference
   resolution (dangling reference = hard reject), id character grammar
   (PENDING definition in the format spec).
4. All stores are derived → conformance = rebuild. Pre-launch this is an
   emitter change + resync, not a data migration.

## 3. Ontology impact assessment (tr1p's review requested)

From the 2026-07-30 survey of all installed TTLs:

| Ontology | Classes | Current id state | Required changes |
|----------|---------|------------------|------------------|
| soul     | 17      | `<class>Id` on all 17, consistent | Naming already conforms (per-class ruled 2026-07-30). `soulId` — **RULED (tr1p + Rob, 2026-08-01): the BARE first-commit hash** (no urn:, no https stored). This is Law 2/3 applied exactly: store the id, DERIVE the IRI (`<ns>/Soul/<sha>`) at emit. Matches `.lex/identity.yml` `genesis_sha` byte-for-byte, so git-lex needs zero code change. Existing souls: one-line SOUL.md edit (strip the `urn:soul:` prefix). Kit template: tr1p's pass. |
| copia    | 28      | per-class ids + **string FKs**: `lookBeingId`, `lookImageId`, `lookMomentId`, `lookerModelId`, `judgmentRunId`, `sessionId` | **Biggest change, Rob-confirmed 2026-07-30 ("yeah that's wrong — flag/fix").** FK fields become declared reference properties with ranges (Law 6). Also still carries retired `lex-o:` annotations — cleanup opportunity in the same pass. |
| pool     | 3 (Blob abstract, Image, Document) | cid-identified (conforms to Law 2 naturally) | Declare the id property explicitly (`cid` as the id). Retired `lex-o:` annotations here too. (The old `pool:Document` vs base-Document name-collision concern dissolves — the base class is now `File`.) |
| git-lex  | 5 (Document, NamedGraph, LexHistoryGraph, Repo, SpoEvent) | `Document` class exists, no id declared; Repo uses `genesisSha` | Rename `Document` → **`File`** (Rob-ruled 2026-07-30). Declare File's id = path (Law 4). Add the `fileId` property (Law 5). Decide whether `genesisSha` stays named as-is or aligns with the id pattern. |
| git2     | (commits, signatures, refs) | sha-identified | Already conforms. No change expected. |
| pan      | 2 (Media +1) | `panId` on Media (kit-named, not class-named) | Rename to per-class (`mediaId`) per the 2026-07-30 ruling. |

**Estimated blast radius:** copia is the only structurally significant
change (FK → reference properties, ~6 properties + their instance data).
Everything else is renames, declarations, and comments. Instance-data
migration for the FK fields is scriptable (id values stay; the properties
they ride change).

## 4. Open questions for tr1p

1. Subjects re-anchor: Thing facts move from path-derived IRIs to
   `<ns>/<Class>/<id>`, File facts to `git-lex/File/<path>`. Does anything
   you maintain (kit tooling, autoknow, queries, docs) read or assume the
   OLD subject shape? ("autoclassifier" in an earlier draft of this
   question was W4R3Z's made-up word for autoknow-style class assignment —
   ignore it, this is the real question.)
2. ~~The id-property naming decision~~ — RULED 2026-07-30: per-class
   `<class>Id`. (soul already conforms; pan renames.)
3. urn:soul: → https migration — RULED 2026-07-30: urns are dead. soul-kit
   is your surface; what does the migration look like from your side
   (soulId values, any downstream reader of the urn form)?
4. Anything in this doc that conflicts with ontology work in flight.

## 5. What is deliberately NOT in this doc

- The sidecar format spec (separate page, in progress — one-triple-per-
  line grammar, closed operator vocabulary, enforcement map).
- Cluster-2 property philosophy (properties are functional / prose belongs
  in the body) — separate ruling set.
- Any implementation timeline. Review first, rulings second, code third.
