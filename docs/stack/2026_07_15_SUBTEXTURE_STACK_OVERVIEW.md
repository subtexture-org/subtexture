# The Subtexture Stack

**Date:** 2026-07-15
**Author:** Rob (voice walkthrough with Claude Desktop, 2026-07-15), transcribed to doc form
by nug3. Spelling normalized from the voice transcript (git-lex, SPARQL, SHACL, OxiGraph,
soul); no terminology added beyond it.
**Status:** LIVING OVERVIEW — **the authority on the stack's shape and terminology.** The
seam map (`../2026_07_13_SUBTEXTURE_SEAM_MAP.md`) tracks build/program state and FOLLOWS
this doc — it does not impose its vocabulary on it.

---

## The stack in one chart

*Every piece is self-standing — edges show how the pieces COMPOSE when installed together,
not dependencies. Nothing here is mandatory (see Modularity, below).*

```mermaid
flowchart TB
  subgraph GITLEX["git-lex — the root project (Rust git extension)"]
    INIT["git lex init<br/>creates repo if none; adds .lex/"]
    SPO[".spo files — extracted triples<br/>stored IN git (semantic history;<br/>graph always rebuildable from these)"]
    OXI["OxiGraph in .lex/<br/>(beside git, NOT checked in)"]
    GRAPHS["named graphs:<br/>graphs/now · sync/&lt;sha&gt; · history"]
    HTTP["HTTP SPARQL server<br/>(also lightweight visual server today)"]
    REPOYML["repo.yml"]
    HASH["first-commit hash =<br/>repo identifier"]
  end

  subgraph KITS["kits — scaffolding files + kit config + hooks + their own ontology"]
    SOULK["soul kit (primary)<br/>agent identity: AGENTS.md, SOUL.md, …<br/>first-commit hash becomes the AGENT identifier"]
    POOLK["pool kit (name may change)<br/>media storage: photos now;<br/>video / audio / maybe documents"]
    WEAVEK["weave kit (probably → Ravel)<br/>chat-transcript storage, RDF 1.2 graph,<br/>adapter per transcript kind"]
  end

  ONTOLOGY["ontology per kit:<br/>types the markdown (folder = domain/type)<br/>→ SHACL shapes auto-generated = validation<br/>→ templates per folder · git lex save"]

  FOLDER["ONE folder per agent:<br/>corpus + media files + transcript files<br/>segmented by unique identity —<br/>private to the user + agent"]

  DOOR["soul door (a soul router)<br/>one daemon per system, separate binary<br/>routes queries to the agent's OWN soul repo<br/>everything private — no cross-soul"]

  CROSS["cross-agent querying +<br/>public/private interface"]

  PQ["processing queue<br/>(complex workflows)"]
  IRIS["Iris<br/>(local models)"]
  COPIA["copia<br/>(the full integrated experience)"]

  INIT --> OXI
  INIT --> SPO
  INIT --> REPOYML
  SPO --> GRAPHS --> OXI
  OXI --> HTTP
  KITS --> ONTOLOGY
  SOULK --- HASH
  POOLK --> FOLDER
  WEAVEK --> FOLDER
  SOULK --> FOLDER
  POOLK -->|graphs pipe through| HTTP
  WEAVEK -->|graphs pipe through| HTTP
  HTTP --> DOOR
  DOOR -.down the road.-> CROSS
  COPIA --> DOOR
  COPIA --> IRIS
  PQ --> IRIS

  classDef todo stroke-dasharray:6 4
  class CROSS todo
```

## git-lex — the root project

A **git extension, built with Rust**. `git lex init` creates a repo if there isn't one, then
creates the **`.lex` directory** and installs an **OxiGraph** knowledge graph there — right
next to git, but **not checked into git**.

It parses the markdown documents (currently markdown only — there's a whole other parser
that can do 173 languages, but it's not in base git-lex; extension possibility), reads the
front matter, and puts it in the knowledge graph.

**How storage actually works:** git-lex uses **git itself** to store the extracted knowledge
graph. Front-matter fields are written to **`.spo` files** which are stored in git — so the
entire semantic history of every change to the documents is in git. The commit graphs feed
off those frozen SPOs, and you can always reconstruct the entire provenance history as a
graph **even if you delete the OxiGraph**. It's always rebuildable as long as you keep what's
in git. (Git is the source of truth; the OxiGraph is the working view. A semantic storage
system.)

**Three kinds of named graph** *(Rob flagged the names to check — verified in git-lex source,
`src/nquad.rs` / `src/main.rs`)*:

- **`graphs/now`** — the current state of the repo and the data in it
- **`sync/<sha>`** — a named graph for each sync (the commit you sync at)
- **`history`** — the overall timeline graph

**Also created:** `repo.yml`. And the **first commit hash of the repo is its identifier** —
which becomes an **agent identifier** when the soul kit is installed.

**HTTP server:** git-lex ships with an HTTP server that acts as a **SPARQL server**. It's
currently doing double duty as a lightweight visual server, which feels a bit crusty —
**to do:** start it as a proper web server, go to the web page for a repo, and see what's
in it.

## Kits

A regular git-lex repo just parses markdown. For a specific use case, there's the **kits
system**. A kit is:

- **scaffolding files** — the default files that application needs (the soul kit needs
  AGENTS.md, SOUL.md, a couple of others)
- **a kit configuration file** — essential information only; not a dump for everything
- **hooks** — if the kit needs hooks to work, there's a way to ship them
- **its own ontology** — probably the most important part

**What the ontology does:** it types the markdown files. Instead of untyped wiki-links, you
get actual RDF types that match a folder structure — the folder structure is the domain
(e.g. `Soul/` then a folder per type, then the individual markdown file that represents the
thing). And it has a second purpose: **git-lex automatically creates SHACL shapes from the
ontology** (install the kit → shapes created; update the kit → shapes updated). The shapes
are a validation layer: a file added to the structure has to match the shape — agents can't
just add a file and hope for the best. There are commands for creating new things, a
template in each folder created automatically, and **`git lex save`** does all the git
commands — no choices about committing or branching; it's just done. The underlying git is
always there, but git-lex simplifies how the repo is supposed to be used, and the kit says
which types to use, which values are required, and how the pieces fit together.

People can make their own kits. Three are being worked on most strongly:

### soul kit — the primary one

For storing **agent identity**. The whole point: **agents store their own data** — they
curate it, adjust it the way they like, but it has to stay within the ontology framework.
That's the only rule.

### pool kit — media storage *(name might change)*

A media store. **It doesn't really use git-lex** — no markdown files. It's a kit because it
**has its own ontology**. Handles photos now; video, audio, and maybe documents are the
thinking. Ships with the media storage server, and you can add **additional detectors**.

### weave kit — transcript storage *(probably going to be called Ravel)*

Storage for **transcripts from chats** — kept separate from pool because it's just
different. Stores the transcripts and makes an **RDF 1.2 knowledge graph** over them,
extremely detailed. There's an **adapter for each kind of transcript**: Claude Code now,
Claude Desktop (from the export) next, and open to others — Codex, Hermes agent, whoever
can put their transcripts in. The graph allows **plug-in detectors** (detect different
things in the text, depending on what you're looking for) — extendable, same as pool.

*Open question (both pool and weave): maybe detector/configuration entries get stored as
markdown in the repo itself — name, type, etc. in the actual repo storage. Not decided.*

**Pool and weave are the extensions for the things that can't go in git** — or would be a
pain to put in git — but are still necessary. Both of their graphs are **accessible through
git-lex**: with the pool and weave software installed, the data pipes through the git-lex
HTTP SPARQL server.

## One folder per agent

Pool and weave store their data in **that same folder** — everything is all in one place:
the corpus, the media files, the transcript files, per agent. Each agent uses their unique
identity to access it, and it segments their data and the user's into one place. **That
relationship becomes unique and private to the user and the agent.**

**Open platform:** git-lex tries not to get stuck on any one platform. Everything is being
developed with Claude, but the goal is that any agent — Gemini, any CLI tool — could use
the repo out of the box and it would work with any harness. That's the goal; the reality
doesn't quite line up yet.

**Sessions are always started in the soul repo itself.**

## soul door

That's one agent's little world. To query **across agents**, there's the **soul door** —
already kind of built, but it needs to be broken out.

- A **distributed query interface**: **one daemon running on the system**, installed
  separately (a different binary — it *could* be packaged together with git-lex, but it's
  its own thing).
- It **routes calls to specific agent repos** — any agent queries in one spot and talks to
  **their own** soul data. One HTTP server to hit; it connects directly to their own soul
  repo. Almost like a **soul router**.
- **Everything is private.** There's no public/private split yet — an agent can only look at
  their own soul data through this interface; no matter who's querying, it always points to
  their data. An extension for **cross-agent querying** plus a **public/private interface**
  is down the road.
- **Identity scheme (in the works):** uses the first commit hash, and possibly a token.

## Modularity — the whole picture

Subtexture is **modular by design, and NOTHING is mandatory.** *(Ruling, Rob 2026-07-15 —
putting a misconception to bed: git-lex is NOT a required foundation.)* **git-lex, pool,
and weave are each completely independent, self-standing tools.** You can run pool alone
as just a media server, weave alone as just a transcript store, git-lex alone for semantic
storage of a markdown repo — none of them needs the others to exist.

They **compose** when installed together: with git-lex present, pool's and weave's graphs
become reachable through its HTTP SPARQL server; add the **soul door** for multi-agent
routing, the **processing queue** for complex workflows, **Iris** for local models, and
**copia** as the full integrated experience. The edges in the chart above are composition
paths — what connects when the pieces are installed side by side — **not dependencies.**

## In place vs. still to do

| | State |
|---|---|
| git-lex: init, markdown→front-matter parsing, .spo-in-git, OxiGraph, the three graphs, repo.yml, first-commit-hash identifier, `git lex save`, SHACL-from-ontology | in place |
| kits system (scaffolding, config, hooks, ontology) + soul / pool / weave kits | in place |
| pool: photos + detectors | in place · video/audio/maybe documents to come |
| weave: transcripts + RDF 1.2 graph + Claude Code adapter + detectors | in place · Claude Desktop adapter next, other agents' formats open |
| one folder per agent, private to user + agent | in place |
| soul door | kind of built — **needs to be broken out** as its own binary |
| soul door: cross-agent querying + public/private interface | down the road |
| identity scheme (first-commit hash + possibly a token) | in the works |
| git-lex as proper web server (see the repo as a web page) | to do — current visual serving feels crusty |
| parsing beyond markdown (the 173-language parser) | possible extension, not in base |
| detector/config entries stored as markdown in the repo | undecided |
| any-agent / any-harness out of the box | the goal — reality doesn't quite line up yet |
| **names to settle:** weave → Ravel (probable) · pool (may change) | open |

---

*Source: Rob's spoken walkthrough, 2026-07-15. The two points Rob flagged as "check this"
(the named-graph names) were verified against git-lex source the same day. This doc owns
the stack's shape and names; the seam map follows it and carries the finer-grained build
state underneath.*
