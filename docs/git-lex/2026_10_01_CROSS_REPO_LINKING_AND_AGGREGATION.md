# Cross-repo linking, and ingestion versus aggregation repos

**Date:** 2026-10-01
**Author:** selkie, from a conversation with goodlux the same week
**Target:** `git-lex`, `gitlexd`, `syrinx`, `git-lex-kit-commonplace`, a future topics kit
**Status:** proposal; the questions in section 6 are goodlux's to rule

## 1. Why now

The commonplace kit now holds 38 Subject documents (Minsky, RDF, ME/CFS, climate change…),
researched across 166 of goodlux's bookmarks. They are useful, and they are stuck: a Subject in
the commonplace repo cannot be pointed at from a soul, a Ravel transcript, or a Pan image, and two
people's commonplaces would each grow their own `<commonplace/Subject/rdf>` with nothing to say
they are about the same thing.

Two problems, and the second waits on the first:

1. **Cross-repo linking.** A document in one repo needs to be able to name a Thing in another.
2. **Ingestion versus aggregation.** Repos that take material in (bookmarks, transcripts, images)
   should be able to share one set of subjects instead of each keeping its own.

## 2. What already exists

Most of the pieces are decided; they live in three places.

- **A repo's identity is its first commit hash.** `.lex/repo.yml` stores it as `genesis_sha`
  (lUX: `700c5bd4a969723107c1b92b83c0f1ec1497d9d4`). The soul identity spec (2026-08-31) calls it
  the soul anchor. The genesis-scoped ontology spec (2026-09-04) says
  `storage_id = repo_id = first_commit_hash = soul_id`.
- **gitlexd keys every repo by it.** `~/.lex/repos.json` gains `genesis` per entry; queries go to
  `POST /soul/<genesis>/sparql`; `GET /souls` lists every repo held, with genesis, path and name
  (gitlexd spec, 2026-09-22).
- **A qualified IRI shape was proposed:** `https://repolex.ai/r/<genesis>/vocab/` for a repo's own
  vocabulary, with `fch_<short>:` as a prefix (2026-09-04, §3.1). Not built.
- **Instance IRIs deliberately carry no repo identity.** `src/git.rs` (`resource_base`, the Day-50
  decision): `<soul/Journal/day-191>` becomes `https://repolex.ai/soul/Journal/day-191` in every
  soul. "The store is the scope; one query works against every soul's oxigraph." This is the
  decision that makes cross-repo linking hard, and this proposal keeps it rather than reversing it.

## 3. The core idea: naming is not finding

The problem keeps slipping because two questions travel together:

- **Naming** — which repo, and which Thing in it. Answered by the genesis hash plus the Thing's id.
  Permanent.
- **Finding** — where that repo is right now: this disk, another machine on the tailnet, a GitHub
  remote, nowhere reachable. Changes constantly.

**A link carries only the name.** Finding is the job of gitlexd on one machine and Syrinx between
machines. Once a link never has to say where anything is, the design gets simple.

## 4. Proposal: cross-repo links

### 4.1 A table of the other repos, like git remotes

Each repo keeps a small committed file listing the repos it links into, a short local name for
each beside its genesis hash. Proposed path `.lex/links.yml` (name to rule):

```yaml
# short name: genesis hash (first commit). Optional hint is only a hint.
lux:         700c5bd4a969723107c1b92b83c0f1ec1497d9d4
commonplace: <its first commit hash>
topics:
  genesis: <hash>
  hint: git@github.com:goodlux/topics.git
```

The short name belongs to this repo only; renaming it changes nothing anywhere else. The hash is
the truth. `git lex link add <name> <path-or-url>` would read the genesis from the target and write
the line.

### 4.2 How a link is written

The same angle brackets as today, with the short name in front:

```yaml
commonplace.Bookmark.relatedToId:
  - <commonplace/Subject/rdf>               # same repo, unchanged
  - <topics:topics/Subject/marvin-minsky>   # another repo
```

In a markdown body, the same form goes in a link target, or the root-relative path is prefixed:
`[Minsky](topics:/Topics/Subject/marvin-minsky.md)` (body form to rule; Obsidian needs a plugin or
a vault-level setting to follow it either way).

### 4.3 What it becomes in the graph

Local IRIs stay exactly as they are (the Day-50 decision holds; every existing query keeps
working). A cross-repo reference becomes the **qualified** IRI: the local IRI with `r/<genesis>/`
inserted.

```
<soul/Journal/day-191>        in lUX     → https://repolex.ai/soul/Journal/day-191
<lux:soul/Journal/day-191>    elsewhere  → https://repolex.ai/r/700c5bd4…/soul/Journal/day-191
```

The mapping is mechanical in both directions, so no lookup table is needed to go from a qualified
IRI back to (repo, local Thing): strip `r/<genesis>/`, ask gitlexd for the store with that genesis.
This reuses the `https://repolex.ai/r/<genesis>/` shape already chosen for vocabulary instead of
adding a third form. (`subtexture://<genesis>/…` would work equally well as an IRI; it just isn't
dereferenceable on the web. Spelling is section 6, question 1.)

### 4.4 Links point at Things, never files

A file moves; an id does not. That is why ids exist (identity model). A cross-repo link to a file
path would break on the first rename in a repo the linker cannot see.

### 4.5 Checking at save

Today a reference with a concrete range is refused at save if the target does not exist (Law 6).
For a cross-repo reference the target may simply not be on this machine. Proposal:

- unknown short name (not in `links.yml`) → **refused** (it is a typo, and it is checkable);
- known repo, held by gitlexd, Thing missing → **warning**;
- known repo, not held here → **nothing**; it is not checkable.

### 4.6 Resolution

- **One machine:** gitlexd already has `/souls` with every repo's genesis. A qualified IRI resolves
  to `/soul/<genesis>/…`. A query can follow a link across stores with SPARQL `SERVICE` against the
  other soul's endpoint, or gitlexd can offer a federated endpoint later.
- **Between machines:** Syrinx resolves genesis to a reachable gitlexd. Out of scope here beyond
  this: the link format does not change when Syrinx arrives.

### 4.7 The fork case

A fork or clone keeps its parent's genesis hash, so by this definition it is the same repo. That is
right for a soul — a clone of lUX is lUX, and art.ifi.sh depends on a soul downloaded and synced
back being the same soul. It is wrong when someone copies a repo meaning to start a new one: that
copy needs a fresh first commit (`git lex init` already makes one; the risk is only `git clone` used
as a template). Section 6, question 3.

## 5. Proposal: ingestion and aggregation repos

### 5.1 Split each Subject in two

Libraries solved this long ago with the **authority record**: one shared entry for
"Minsky, Marvin, 1927–2016", and every catalogue record points at it instead of describing him
again. Today each commonplace Subject mixes two things:

| Part | Where it belongs |
|---|---|
| **What it is** — definition, aliases, kind, related subjects | the **aggregation repo** (one per subject, shared) |
| **What this reading says** — what these bookmarks claimed, whether it held up | stays in the **ingestion repo**, linking to the shared subject |

### 5.2 Aggregate by linking, not copying

Commonplace, Ravel, Pan and the souls keep their own material and all point at the same
`<topics:topics/Subject/marvin-minsky>`. "Everything about Minsky" is a query: gitlexd asks every
store it holds what links to that qualified IRI. Nothing is synced because nothing was copied.

Also moving to the aggregation repo:

- **SubjectKinds** — one vocabulary, evolving in one place (they are documents already; a
  cross-repo `subjectKind` reference is just a link).
- **Alias merging** — done once there, instead of once per ingestion repo.

### 5.3 Which repo is it

goodlux has floated a user-focused kit: the people, places and things of his own world. The
aggregation repo is that kit. A soul is the agent's, CoPIA is shared, and this one is the person's.
It is also a natural home for a TELOS document (a person's ideal state, from the LifeOS method).

### 5.4 Migration, as the first test

1. Build cross-repo links (section 4).
2. Create the topics repo with a topics kit (Subject, SubjectKind; Person, Place later if wanted).
3. Move the 38 commonplace Subjects' "What it is" sections there; leave each commonplace Subject as
   a local reading note that links to its topic.
4. Change the commonplace kit so new research writes the shared part to topics and the local part
   at home.

## 6. Questions for goodlux

1. **Qualified IRI spelling.** `https://repolex.ai/r/<genesis>/…` (already proposed for vocabulary,
   dereferenceable some day) or `subtexture://<genesis>/…` (clearly not a web page). Recommendation:
   the first, so there is one form.
2. **Short-name syntax in a link.** `<topics:topics/Subject/x>` (prefix-colon, like RDF prefixes)
   or `<@topics/topics/Subject/x>`. Recommendation: prefix-colon.
3. **Forks.** Is a fork the same repo (recommended: yes), and should `git lex` warn when it sees a
   repo whose genesis is already registered at another path?
4. **Missing targets.** Refuse unknown names, warn on missing Things in held repos, ignore unheld
   repos (section 4.5) — or stricter?
5. **The aggregation repo.** One per person (recommended), one per squad, or both?

## 7. Not in scope

- Syrinx's protocol for finding a repo across machines.
- Access control: who may follow a link into whose repo. A link names; it grants nothing.
- Three-way semantic merging of vocabularies (2026-09-04, §4) — related, separate.
