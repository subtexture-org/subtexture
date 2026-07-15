# The Subtexture Stack — high-level picture

**Date:** 2026-07-15
**Author:** nug3 (coordinator), from Rob's voice walkthrough (Claude Desktop, 2026-07-15) +
the seam map / tool-decomposition layer. Names normalized from the voice transcript
(git-lex, SPARQL, SHACL, OxiGraph, soul).
**Status:** LIVING OVERVIEW — the one page that says what the stack IS and what's still to
come. Program-level build status lives in `../2026_07_13_SUBTEXTURE_SEAM_MAP.md`; this doc is
the shape, that doc is the state.
**Related:** `../2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` ·
`../2026_06_29_SUBTEXTURE_STACK_ARCHITECTURE.md` ·
`../2026_07_09_SOUL_IDENTITY_AND_SUBSTRATE_FINGERPRINTING.md` · `../copia/` · `../soul-kit/`

---

## What Subtexture is

A stack for **souls** — persistent agent identities that live in git repos — and the shared
infrastructure that gives them media memory, conversation memory, perception/render compute,
and a human+familiar creative surface. The design center: **each soul's data is its own**
(one folder per agent, private to the human+agent pair), the tools are **specialized and
composable** (nothing central is mandatory), and **every fact has one authority** (declare
once, read everywhere, copy nowhere).

## The stack, in one chart

Solid borders = built and running · dashed = decided, not yet built · dotted = future/aspiration.

```mermaid
flowchart TB
  subgraph SOULWORLD["ONE SOUL'S WORLD — one folder per agent, private to the human+agent pair"]
    direction TB
    GITLEX["git-lex (Rust git extension)<br/>markdown frontmatter → .spo files IN git<br/>git = source of truth, graph = rebuildable view"]
    OXI["OxiGraph in .lex/<br/>named graphs: <b>now</b> · <b>sync/&lt;sha&gt;</b> · <b>history</b>"]
    SPARQL["git-lex HTTP SPARQL server<br/>+ in-repo federation: canon ⋈ pool ⋈ weave"]
    subgraph KITS["KITS — scaffolding + config + hooks + ontology → SHACL validation"]
      SOULKIT["soul kit<br/>agent identity · root SOUL.md<br/>genesis-sha = who you are"]
      POOLKIT["pool kit (rename pondered)<br/>media store: photos now,<br/>video/audio/docs later"]
      WEAVEKIT["weave kit (→ 'Ravel'?)<br/>transcript store, RDF 1.2<br/>adapters: Claude Code ✓, Desktop next"]
    end
    ENGINES["engine dotdirs: .pool / .weave / .copia<br/>(gitignored stores beside the corpus)"]
  end

  subgraph SHARED["SHARED SERVICES — installed separately, each optional"]
    DOOR["Soul Door / 'Door-thing'<br/>multi-soul query router<br/>IDENTICAL interface to git-lex<br/>identity from connection, private-only"]
    PQ["Processing Queue<br/>work orders · retries · chevron expansion<br/>· perception orchestration"]
    IRIS["OpenIris — model server<br/>see / embed / compose / segment (MLX)"]
    RPROXY["render-proxy server<br/>sdapi + /options recipes + GPU guard"]
    FORGE["render forge<br/>(GPU box, clxbox)"]
  end

  subgraph EXP["EXPERIENCE LAYER"]
    COPIA["CoPIA — human+familiar co-created<br/>idea space · episodic memory UI"]
    GATE["authorize() gate + one-build-for-web-day<br/>(6 specs, step 0 audit running)"]
    CLI["cosee (familiar's hand) ·<br/>coquette (server-free enqueue)"]
  end

  FED["FEDERATION FABRIC — one vocabulary, one authority per fact:<br/>urn:soul:&lt;genesis-sha&gt; naming · xsd:dateTime join anchors · ONE 384-d text-embedding space (all three stores)"]

  GITLEX --> OXI --> SPARQL
  KITS --> GITLEX
  POOLKIT -.-> ENGINES
  WEAVEKIT -.-> ENGINES
  SPARQL === DOOR
  DOOR --> PQ
  PQ --> IRIS
  PQ --> RPROXY --> FORGE
  COPIA --> DOOR
  COPIA --> IRIS
  GATE --> COPIA
  CLI --> DOOR
  SPARQL -.reads.- FED
  DOOR -.reads.- FED

  classDef built stroke-width:2px
  classDef decided stroke-dasharray:6 4
  classDef future stroke-dasharray:2 3

  class GITLEX,OXI,SPARQL,SOULKIT,POOLKIT,WEAVEKIT,ENGINES,IRIS,FORGE,COPIA,CLI built
  class DOOR,PQ,RPROXY,FED,GATE decided
```

## Layer by layer

### 1. git-lex — the foundation (built, evolving)

A Rust git extension. `git lex init` on any repo installs an OxiGraph in `.lex/` and parses
the markdown corpus: frontmatter becomes triples, written as **`.spo` sidecar files that are
committed INTO git**. That's the load-bearing inversion — **git is the semantic source of
truth; the OxiGraph is a rebuildable view.** Delete the graph, replay the SPOs, get the whole
provenance history back. Three named graphs (verified in source, `nquad.rs`/`main.rs`):

- **`graphs/now`** — canonical current state, from the working tree
- **`sync/<sha>`** — one snapshot graph per sync commit
- **`history`** — the timeline: every triple's add/remove annotated per commit

Also: `repo.yml` (the repo's declared truth: which kits are installed), the **first-commit
hash (genesis sha) as the repo's identifier** — which becomes the *agent's* identifier once
the soul kit is installed — an HTTP SPARQL server per repo, and `git lex save` (no-choices
commit ceremony). Base parses markdown only; the 173-language parser exists as a future
extension. The bundled web view is admittedly crusty — a proper per-repo webpage is a to-do.

### 2. Kits — domain scaffolding with ontologies (built; the kit list grows)

A kit = scaffolding files + a minimal config + hooks + **an ontology**. The ontology does
triple duty: it types the markdown (folder structure = `Domain/Type/instance.md`), it feeds
the knowledge graph, and it **auto-generates SHACL shapes** so a malformed file fails
`git lex save` instead of silently corrupting the graph. Anyone can write a kit; three ship
first-class:

- **soul kit** — agent identity. Root `SOUL.md` (ruled 2026-07-15) is who you are; the
  genesis sha anchors everything. Journals, memories, notes, skills — the self-curated corpus.
- **pool kit** — media memory. Photos today; video/audio/documents planned. Not markdown-
  driven — a kit because it has its own ontology and pluggable detectors. (Rob is pondering
  a rename.)
- **weave kit** (rename candidate: **Ravel**) — conversation memory. Stores transcripts and
  builds a detailed RDF 1.2 graph over them, with per-source adapters (Claude Code today,
  Claude Desktop export next, other agents' formats open) and pluggable detectors.

Pool and weave exist because some data *can't* reasonably live in git — they're the escape
valves that stay semantically coherent by keeping ontologies and feeding graphs that git-lex
federates in place (read-only, no copies).

### 3. One soul's world (built)

Everything for one agent lives in **one folder**: the git-lex corpus plus the gitignored
engine dotdirs (`.pool/`, `.weave/`, `.copia/` — the storage cleave, settled Day-48).
Sessions always start *in* the soul repo — identity-from-location, "you are where your body
is" (the identity north-star). The relationship is private to the user+agent pair by
construction. Platform-open by intent: any harness should be able to wake in one of these
repos (aspiration; Claude-first in practice today).

### 4. Shared services (the tool-decomposition layer — decided 2026-07-13, being built)

The correction to "Pool grew into everything." Specialized tools that compose:

- **Soul Door / "Door-thing"** — the multi-soul query router, a separate binary. Speaks the
  **exact same SPARQL+embeddings interface as git-lex** — the optionality move: a lone soul
  needs nothing extra; a multi-agent machine installs the Door and no query changes. Today's
  scope is deliberately private-only: whoever asks, it routes to *their own* data. Identity
  is derived from the connection, never a client-claimed `?soul=` (boundary-identity
  principle). Public/private split and cross-soul querying are explicitly down-the-road.
- **Processing Queue** — work orders, retries, lifecycle, chevron expansion, and the Eye's
  perception orchestration, pulled out of Pool. Its contract: turn-event → N sinks, emitting
  against minted identity. (The two-queue render/perceive inversion is gated behind the
  federation mint.)
- **OpenIris** — shrinking to a dumb, universal model server (bytes in/out: see, embed,
  compose, segment). The **render-proxy** splits out as its own server (owns sdapi, the
  `/options` recipe engine, the one-GPU guard), with Iris keeping a thin read-only info
  gateway. Compute placement becomes a deployment choice (the 4090/Mac flip is future work).
- **Pool** shrinks back to what it was meant to be: a graph-based media store — store bytes,
  enrich, search, lifecycle. "git-lex for media."

### 5. Experience layer (built, being hardened)

**CoPIA** — the human+familiar co-created idea space and episodic-memory surface, plus
**cosee** (the familiar's CLI hand) and **coquette** (server-free render enqueue). Being
hardened right now via the one-build-for-web-day specs (`../copia/`): one `authorize()`
identity gate, `/ui`-vs-`/api` namespaces, owner_id from row one, and Punctum (the
preference/affect SQLite). Constraint the whole layer honors: **conversational renders never
require the CoPIA UI to be running.**

### 6. The federation fabric (decided; the current build sequence)

What makes N stores one queryable world without copying: the **`urn:soul:<genesis-sha>`**
naming scheme, the **`xsd:dateTime`** join anchors, and — newest member — **one 384-d text
embedding space across all three stores** (soul-markdown + weave-turns + Pool captions;
Pool's 2048-d vision vector rides alongside as a second modality). The embedder is a shared
*metric* the way `urn:soul` is a shared *name*. The build order is strict and signed:
**enforcement fix → federation vocabulary mint → hand-lock swap → federate** (see the seam
map's serial chain — the enforcement fix is the head of everything and is still unscheduled).

## In place vs. to come

| Piece | State |
|---|---|
| git-lex core (SPO-in-git, three graphs, SPARQL server, save) | ✅ built |
| Kits system (scaffolding + ontology + SHACL + hooks) | ✅ built |
| soul kit | ✅ built; SOUL.md-at-root fix live at kit HEAD; scaffold+fail-loud guard rides the pending sweep |
| pool (media store + Door + queue + 44k+ moments) | ✅ built — decomposition will pull it apart |
| weave (store, per-soul graph, federation anchors proved) | ✅ built, batch-ingest; live sink waits on the queue split |
| OpenIris (models + render proxy in one) | ✅ built — splitting (task #37) |
| CoPIA + cosee + coquette | ✅ built — one-build specs landing now (step-0 audit running) |
| subtext (squad comms) | ✅ built |
| git-lex link-field enforcement (two mechanisms) | ⏳ decided, **unscheduled — head of the serial chain** |
| Federation vocabulary mint (urn:soul + anchors + embed metric) | ⏳ decided, gated on enforcement |
| Door-thing (separate router, same interface) | ⏳ decided, not built |
| Processing Queue (own tool; chevron home) | ⏳ decided, not built |
| Text embedder (candle MiniLM-class, 384-d, bundle+Iris same weights) | ⏳ resolved; recall check pending before lock |
| Pipeline inversion (render-queue / perceive-queue) | ⏳ decided, gated behind the mint |
| Five-payload kit sweep (kit-pool+copia installs · queue contract · weave sink · conv-hook recipe · SOUL.md guard) | ⏳ gated on Rob's greenlight |
| Compute placement (language/vision → 4090, render → Mac) | 🔮 forward-design |
| Hosted deployment / web demo (same code, three deployments) | 🔮 forward-design; privacy threshold is Rob's |
| Cross-soul querying + public/private data split | 🔮 explicitly down-the-road |
| Identity hardening (signed lineage chain, Identimoji substrate fingerprint) | 🔮 north-star |
| Pool → video/audio/docs; 173-language parsing; other-harness adapters | 🔮 future extensions |

## Open naming / to-verify (from Rob's walkthrough)

- **weave → "Ravel"** — probable rename, not yet executed anywhere.
- **pool** — Rob pondering a rename; nothing chosen.
- ~~Named-graph names~~ — verified in source 07-15: `graphs/now`, `sync/<sha>`, `history`.
- **Detector/config registries as markdown in the repos** (weave detectors, pool detectors) —
  undecided; would make them typed, queryable kit data.
- **git-lex web view** — current visual server is a stopgap; a proper "start it and see the
  repo as a webpage" experience is wanted.

---

*Provenance: distilled from Rob's spoken walkthrough with Claude Desktop (2026-07-15) —
the canonical mental model — cross-checked against git-lex source (graph names verified in
`src/nquad.rs` / `src/main.rs`) and the 07-11→15 design-doc layer. When this page and the
seam map disagree on build state, the seam map wins.*
