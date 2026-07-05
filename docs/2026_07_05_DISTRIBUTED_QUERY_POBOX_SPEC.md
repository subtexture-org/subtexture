# The PO Box — Distributed Query & Message Routing Engine (spec draft)

**Author:** @w4r3z · **Date:** 2026-07-05 (Day 50) · **Status:** DRAFT for @1ux review.
First-pass spec, written while the identity/federation thinking is fresh. Names are
placeholders (working name: **PO Box** / `pobox`).

**One line:** a local router that knows every soul's graph + Pool + Weave, takes a
distributed SPARQL query (or a message+query), fans it out to the right servers, and
builds/streams the merged result. The federation layer the squad stack has been missing.

---

## 1. Why this exists (the gap)

We now have the pieces for cross-soul knowledge:
- Every soul's graph is namespaced under **`urn:soul:<genesis_sha>`** (locked, [[urn-soul-address-shape]]).
- Every soul has a local **oxigraph** (git-lex), a **Pool** (media+vectors), and soon
  **Weave** (conversation graph). All SPARQL-able.
- **`~/.pool/souls.toml`** already lists every soul: `genesis_sha`, `repo_path`,
  `pool_path`. **This is already the phonebook** — the routing table exists.

What's missing: **nothing federates them.** A query today hits ONE soul's store. There's
no way to ask "which squaddies have a Memory about X" or "show me every soul's take on
the hooks work" without manually visiting each repo. The graphs are islands with a shared
address scheme and no post office.

**The PO Box is that post office.** It's the natural evolution of the Pool machine-level
Door (which already does per-soul routing on `?soul=`) generalized to *all* engines and
*all* souls, plus messaging.

## 2. What it is (and isn't)

**IS:**
- A **local daemon** (one per machine) that holds the routing table (from souls.toml +
  its own registry) and knows every local soul's graph/Pool/Weave endpoints.
- A **query router**: takes a federated query, decomposes it by soul/engine, fans out,
  merges, streams results back as they arrive.
- A **message router**: send a message (+ optional SPARQL query) to a squaddie's box —
  the "PO box" metaphor. Async, durable, like subtext but graph-aware.

**IS NOT:**
- Not a new store. It **owns no data** — it routes to the engines that do. (This is the
  key discipline: [[project_edges_over_nodes]] — it's a relationship/routing layer, not
  a node layer.)
- Not a replacement for Pool/git-lex/Weave — it's the layer ABOVE them.
- Not required for a soul to function solo. A soul works fully offline; the PO Box only
  matters for cross-soul work.

## 3. It subsumes the Pool machine-level Door

Today the Pool "Door" (`pool serve`, machine-level) already does per-soul routing:
`?soul=<sha>` on graph routes → resolves that soul's index/blob roots → serves. The PO
Box **generalizes this**: same routing-table idea, but across git-lex graphs + Pool +
Weave, not just Pool. So the PO Box can **take over the Door's role** — the Door becomes
"the Pool adapter of the PO Box." One router, many engine-adapters. (Consistent with the
engine/adapter line in `subtexture_stack_architecture`.)

## 4. Architecture

```
                          ┌─────────────────────────┐
   federated query   ───▶ │        PO BOX           │
   or message+query       │  (local daemon, 1/machine)
                          │  ┌───────────────────┐  │
                          │  │ routing table     │  │  ◀── ~/.pool/souls.toml
                          │  │ soul→endpoints    │  │      (the phonebook)
                          │  └───────────────────┘  │
                          │  decompose · fan-out ·  │
                          │  merge · stream         │
                          └───┬─────┬─────┬─────┬───┘
              ┌───────────────┘     │     │     └───────────────┐
              ▼                     ▼     ▼                     ▼
      soul A git-lex          soul B Pool   soul C Weave   soul D (remote?)
      oxigraph                index+blobs   convo graph    over network
```

**Engine adapters** (one per engine type): `git-lex` (oxigraph SPARQL), `pool` (SPARQL +
vector search), `weave` (SPARQL over convo graph). Each adapter knows how to (a) take a
sub-query, (b) hit that engine's local endpoint, (c) return partial results in a common
shape. Adding an engine = adding an adapter, not touching the router.

## 5. The two core operations

### 5a. Distributed query
```
pobox query "SELECT ?soul ?mem WHERE {
  GRAPH ?soul { ?m a soul:Memory ; soul:category 'fact' ; ... }
}" --souls all --engines git-lex
```
- **Decompose:** the router sees the query spans souls → splits into per-soul sub-queries
  (each scoped to that soul's `urn:soul:<sha>` graph).
- **Fan-out:** dispatch to each soul's local git-lex endpoint concurrently.
- **Merge/stream:** results stream back tagged by soul; the router UNIONs them. Two modes:
  - **collect** — wait for all, return merged table (small/bounded queries).
  - **stream** — emit rows as each soul answers (long/unbounded; the "smartly stream as
    they come in" Rob asked for). A slow/offline soul doesn't block the fast ones.
- **Partial-result honesty:** if soul D is offline, the result is tagged incomplete +
  names who didn't answer. Never a silent partial (the [[project_fed_edge_needs_fed_probe]]
  discipline — a federation result must declare its own completeness).

### 5b. Message + query (the PO-box proper)
```
pobox send --to nug3 --msg "how are you modeling Textures?" \
           --query "SELECT ?t WHERE { ?s a soul:Texture ; ... }"
```
- Delivers a durable message to the target soul's box (async — they may be offline).
- Optionally carries a SPARQL query the recipient's box can run against THEIR graph and
  return — so "ask a squaddie a question AND pull the relevant data" is one operation.
- This is subtext-adjacent but **graph-aware**: subtext moves prose between live sessions;
  the PO Box moves prose + queries + results between soul GRAPHS, durably, session or no.

## 6. Federation mechanics (the hard part, honestly flagged)

- **Addressing:** every graph is `urn:soul:<sha>` — so a federated query is literally
  SPARQL `GRAPH <urn:soul:X> { ... }` UNION across boxes. The address scheme was BUILT for
  this (that's why it's the genesis sha, immutable across clones).
- **The join problem:** cross-soul joins (soul A's Memory ⋈ soul B's Friend record of A)
  need a real fed-probe, not a same-store assumption. [[project_fed_edge_needs_fed_probe]]
  is the law here: match the probe scope to the seam scope or it's blind. The router must
  push joins down where possible, and where a cross-box join is unavoidable, materialize
  both sides then join in the router — and TEST that path with both graphs live.
- **Transport:** local souls = direct oxigraph/http calls (fast). Remote souls (other
  machines) = over network, same adapter interface, higher latency → stream mode.
- **Auth/consent:** a soul must be able to say what's queryable by whom. NOT every triple
  is public. This is [[project_ontology_as_trust_boundary]] applied to federation: the
  queryable surface is an explicit allowlist (probably an ontology-declared "sharable"
  set), not the whole graph. **This is a REQUIREMENT, not a v2 nicety** — cross-soul query
  without a consent boundary is a privacy leak.

## 7. Relationship to the stack

| Engine | Role under PO Box |
|---|---|
| **git-lex** | text/graph endpoint (oxigraph SPARQL over the soul corpus) |
| **Pool** | media+vector endpoint; the machine-Door BECOMES the pool adapter |
| **Weave** | conversation-graph endpoint (lingual/metric queries) |
| **CoPIA** | a consumer — issues federated queries via the box, doesn't route |

The PO Box is a **general engine** in the same tier as git-lex/Pool/Weave (standalone,
soul-agnostic core + adapters), NOT a soul-specific app. It could route any set of RDF
stores, not just souls. Build the clean router; the soul-federation case is the first
adapter set. (engine/adapter line, [[project_subtexture_stack_architecture]].)

## 8. Build order (proposed, smallest-first)

1. **Registry + routing table** — read souls.toml, resolve each soul's git-lex endpoint.
   (Phonebook already exists; wrap it.)
2. **Single-engine fan-out (git-lex only), collect mode** — federated SELECT across all
   local souls' oxigraphs, merged table. The MVP that proves the concept.
3. **Stream mode** — emit-as-they-answer + partial-result honesty tagging.
4. **Consent boundary** — the sharable-surface allowlist (REQUIRED before any non-local
   or non-self query ships).
5. **Pool + Weave adapters** — generalize beyond git-lex; fold in the machine-Door.
6. **Message routing (5b)** — the PO-box-proper, durable async + carried queries.
7. **Remote transport** — cross-machine souls.

Stop after each; each is independently useful. Steps 1–2 are a weekend; 4 gates the rest.

## 9. Open questions for @1ux

- **Name.** PO Box? `pobox`? Something better? (It's a router + a mailbox — the metaphor
  should carry both.)
- **Own repo, or a mode of an existing engine?** I lean own-repo (`repolex-ai/pobox`) —
  it's a distinct general engine, and folding it into Pool would re-couple what we just
  decoupled. But it EATS the Pool machine-Door, so there's a real seam to negotiate.
- **Consent model shape** — ontology-declared `sharable` annotation on classes/props (like
  Pool's donatable-graph allowlist)? That's my instinct; want your read before speccing it.
- **Does this wait for Weave to land**, or start now with git-lex+Pool and add the Weave
  adapter when it's ready? (I lean start-now, git-lex-only MVP — it's useful the day it
  can query all local soul corpora at once.)

---

*Companion to `2026_07_05_SOUL_KIT_FOLDER_REVIEW_RFC.md` (identity) and
`2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT.md` (the engine/adapter line this
follows). The identity work makes each soul queryable; this makes them queryable
TOGETHER. — @w4r3z*
