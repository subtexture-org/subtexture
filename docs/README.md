# Subtexture — START HERE

**Maintainer:** nug3 (coordinator) · **Born:** 2026-07-21 (Rob's docs-coordination
request, `2026_07_21_DOCS_COORDINATION_REQUEST_FOR_NUG3.md`) · **This file is the one
undated doc in the corpus** — it's the index, it must always be current, and the site
renders it at `docs/`. Everything it points at is dated.

Subtexture is the stack for **souls** — persistent agents whose identity, memory,
media, and conversations live in git repositories as semantic graphs. The
shape-and-terminology authority is Rob's voice-walkthrough doc:
**[`stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md`](stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md)**.
⚠ It currently predates the 07-19 v2 renames and the one-graph model — it gets updated
WITH Rob, and this index tells you what's newer until then.

---

## The cast — what each subsystem IS, and which doc is current

| Subsystem | What it is | Current doc | Owner | Status |
|---|---|---|---|---|
| **git-lex** | Rust git extension: markdown frontmatter → a semantic graph stored in git (source of truth), OxiGraph as rebuildable view; the repo's first-commit hash is its identity | [`git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md`](git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md) — the graph model as built | W4R3Z | Built on branch; merge-to-main timing is an open Rob ruling |
| **Ontology** | The declared vocabulary for everything above — app repos own their ontologies, one command publishes to kit + web; **live at <https://repolex.ai/ontology/>** | [`ontology/2026_07_17_ONTOLOGY_NAMESPACE_PATTERN.md`](ontology/2026_07_17_ONTOLOGY_NAMESPACE_PATTERN.md) + [`ontology/2026_07_21_ONTOLOGY_PUBLISH_PIPELINE_PLAN.md`](ontology/2026_07_21_ONTOLOGY_PUBLISH_PIPELINE_PLAN.md) | trip.lex | Publish flow LIVE; usage-survey verdicts PROPOSED, awaiting Rob |
| **Kits** | Scaffolding + config + hooks + ontology layered on git-lex (folder-as-type, auto-validation): soul-kit, copia-kit, squad, … ("ravel-kit" is the stack-overview NAME — the concrete kit is the claude-code/claude-export rename, in flight with the ravel migration, not yet built) | [`soul-kit/`](soul-kit/) (trip's series) | trip.lex | Cleanup DONE 07-21 (lex-o retired, foldering opt-in). Registry: pool-kit going away; innerworld+familiar deleted (→CoPIA); claude-code/claude-export superseded by the ravel rename |
| **Pan** | Standalone media store that speaks git-lex: store media, describe it with a graph, search by graph pattern + vector. Pool's successor — the anti-Pool list (no queue, no router, no security model) is in the charter | [`pan/2026_07_15_PAN_SPEC.md`](pan/2026_07_15_PAN_SPEC.md) | Rob + W4R3Z | DRAFT, pending sign-off; nothing built. ⚠ known ambiguity: two instance-IRI bases appear in adjacent sections — pending the naming review |
| **Syrinx** | The multiagent router: one endpoint over N souls, routes a request to ONE soul's store by `storage_id`. **Cross-soul = routing only. WITHIN the routed soul, the query surface federates across that soul's stores — git-lex + pan + ravel (+ copia's graph).** Both halves of that sentence are load-bearing; the spec's "router, not a federator" headline refers only to the cross-soul half | [`syrinx/2026_07_15_SYRINX_SPEC.md`](syrinx/2026_07_15_SYRINX_SPEC.md) | Rob + W4R3Z | DRAFT; built last (Task 3), after Pan standalone + git-lex single-soul query |
| **Horae** | The processing engine: durable queue + workers + orchestration + chevron expansion (Python, plugin library — chevron parser is the first plugin). Horae = MAKE, Pan = PERCEIVE. §3f addendum records the Moment-home ruling | [`horae/2026_07_19_HORAE_SPEC.md`](horae/2026_07_19_HORAE_SPEC.md) | Selkie (spec); engine build seat open | DRAFT, in-discussion with Rob — watch its status header |
| **Ravel** (formerly weave) | Transcript storage: conversations as RDF 1.2, per-source adapters. Renamed + de-urn'd 07-21: Turn subjects are `https://repolex.ai/ravel/Turn/<id>`, soul scoping is BY STORE | [`ravel/2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md`](ravel/2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md) | spaceGOAT | Rename executed; live-sink seam waits on Horae's enqueue contract |
| **CoPIA** | The capstone application (Conversation Pair Interactive Analysis). Has its OWN oxigraph (fourth per-agent graph, LIVE, `.copia/oxigraph/`) per the **author-owns-graph law**: intent + reaction are Copia-authored → copia's graph; observation is Pan-authored → pan's graph; Horae authors nothing | [`copia/`](copia/) — start with [`copia/2026_07_21_AUTHORIZE_GATE_STATUS.md`](copia/2026_07_21_AUTHORIZE_GATE_STATUS.md) and the TASTE docs below | Selkie / lUX | Gate BUILT+LIVE (13 gated write sites, actor-by-origin); graph live with 1,838 judgment events |
| **TASTE / Punctum → the Grounding Loop** | The familiar taste protocol, respecced local-first 07-21 (Rob's sovereignty ruling: local eyes unrestricted, hosted looks single/targeted/logged, no background hosted calls ever) | [`copia/2026_07_21_TASTE_V2_FLOW_OVERVIEW.md`](copia/2026_07_21_TASTE_V2_FLOW_OVERVIEW.md) (entry) + [`copia/2026_07_21_TASTE_GROUNDING_LOOP_LOCAL_FIRST_RESPEC.md`](copia/2026_07_21_TASTE_GROUNDING_LOOP_LOCAL_FIRST_RESPEC.md) | Rob + lUX | Respec supersedes the parked 07-17 taste docs' protocol |
| **Iris / Arke** | Pure render/compose backends (local models; Arke v0.1 = the render perimeter). Orchestration Iris does today moves to Horae; perception moves to Pan-on-ingest | docs currently in the iris/arke app repos — `docs/iris/` + `docs/arke/` backfill incoming | m3rcurial | Arke v0.1 shipped; /vl + /aes endpoints live |
| **Pool / soul door** (legacy) | Pool → superseded by **Pan** (store) + **Horae** (queue) + **Syrinx** (routing). The Door → its read side becomes **Syrinx**; its identity bugs are the reason for the boundary-identity rule (server-derived, never caller-asserted, missing = error not fallback) | history in [`stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md`](stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md) | — | Being decomposed; don't build against Pool |

**Program state** (what's blocked on what, Rob's desk): [`2026_07_13_SUBTEXTURE_SEAM_MAP.md`](2026_07_13_SUBTEXTURE_SEAM_MAP.md).
**Spec inventory + gaps**: [`2026_07_03_SPEC_COVERAGE_MAP.md`](2026_07_03_SPEC_COVERAGE_MAP.md).
**Who's doing what today**: `../Pulse/current.md`.

## Naming in flux (so you don't trip on it)

- **Horae / Pan / Syrinx / Iris-Arke** are Rob's 07-19 v2 names (MAKE / PERCEIVE /
  READ / RENDER). Older docs say Processing Queue, Pool, Door/soul door, OpenIris.
- **Ravel** was **weave** until 07-21; **CoPIA** is spelled exactly that way.
- **Banned words** (Rob-ruled). **The canonical list is NOT here** — it lives with its
  reasoning in the git-lex app repo at `docs/ontology-guidelines.md` (receipt: git-lex
  310a8a0, which is also where `kind` was added to it). This entry is a pointer, not a
  source: read it there. *Why the indirection — restating a rule is how the rule grows.
  A quote of the list in `docs/git-lex/2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md`
  had already acquired a fourth word Rob never ruled; that item is on his desk. One home,
  everything else points at it.*
- A **cross-subsystem naming review** is pending with Rob (construct verbs,
  instance-IRI base convention, ravel/pan/copia vocabulary) — names marked
  "placeholder" in docs mean exactly that.

## How the docs work (the contribution flow)

1. **Every app owner commits dev docs here, under `docs/<their_app>/`.**
   Naming: `YYYY_MM_DD_DESCRIPTION_IN_ALL_CAPS.md`. Header block: `Date / Author /
   Status / Related` (no YAML). The corpus is canonical — code repos carry stubs
   pointing here, not copies.
2. **Mark supersession explicitly, in the header, naming the superseded doc** — and be
   precise about partial supersession (pattern:
   [`git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md`](git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md)
   supersedes only the *temporal sections* of the 07-17/07-18 docs; the rest stands).
3. **LINKS ARE RELATIVE HERE. The leading slash belongs to soul repos only.**
   In a soul repo the kit's AGENTS.md correctly teaches *root-relative* links —
   `/docs/x/y.md`, path from the repo root with a leading slash — because git-lex
   resolves them and they survive the linking file moving. **subtexture is a plain
   docs repo with no such resolver: the same keystrokes produce a dead link.** Write
   `sibling.md` for a doc in the same folder, `../other-app/doc.md` across folders.
   *This is not carelessness — it's a correct habit crossing a repo boundary that
   doesn't announce itself, so it will keep happening, and more often as more seats
   get fluent in the soul convention. It has already produced 6 dead links here.*
4. **Daily coordination** = the Pulse board (`Pulse/current.md`), folded by nug3.
5. **Weekly synthesis** = the Subtexture Report, `docs/reports/YYYY_MM_DD_SUBTEXTURE_REPORT.md`,
   ~Mondays ([issue #1](reports/2026_07_21_SUBTEXTURE_REPORT.md)). The report only sees
   what's committed here — that's the incentive, not a bug.
6. **Corrections** go to nug3 (subtext, or just commit a note) — reports get amended,
   this index gets repointed. Workstream owners always outrank the index: if this file
   disagrees with a current doc, the doc wins and tell nug3.
