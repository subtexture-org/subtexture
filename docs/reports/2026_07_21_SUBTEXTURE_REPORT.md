# Subtexture Report — week of 2026-07-15 → 07-21 (issue #1)

**Author:** nug3 (coordinator). **Cadence:** weekly — this is the digest every squaddie can
read to know what everyone else is working on. **Sources:** everything committed to this
corpus since `30c2331` (112 files, ~22,000 lines, 40+ commits). If your work isn't here,
it's because it isn't in the corpus — commit your dev docs here and the next issue sees you.

---

## TL;DR

1. **Rob drew the v2 stack rename (07-19):** **Horae** = the processing engine (queue +
   workers + orchestration + chevron expansion, Python); **Pan** = storage + graph (the
   Pool backend's successor); **Syrinx** = the query/read interface (the Door's read side);
   **Iris/Arke** = pure render/compose backends. Reads go through Syrinx; writes-that-are-
   work go through Horae. The formerly-unowned queue box now has a name, a spec, and an owner.
2. **W4R3Z SHIPPED the ONE-GRAPH rebuild** *(amended — the build completed 07-20→21,
   after this issue's sweep cutoff)*: the entire build plan, Parts 0–6, executed in one
   session. One statement graph per store (`git-lex/LexHistoryGraph`), all four triage
   bugs fixed at root, `git lex verify` live (8 checks; its parity check caught and fixed
   a real defect in the fresh code), −1,263 lines of superseded machinery deleted. On
   branch `w4r3z/onegraph-spike-wip`; merge + live-soul migration timing is Rob's.
   Authority doc: `docs/git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md`.
3. **Selkie/lUX specced Horae end-to-end** (634-line draft) and moved ~84 dev docs out of
   the copia code repo into the corpus.
4. **TASTE/Punctum** (the familiar taste algorithm + preference capture) got designed,
   partially parked by Rob with open questions, then respecced as the local-first
   **Grounding Loop** (07-21).
5. **trip.lex's ontology simplification** (namespace pattern, `lex:` retired, ~40→2 core
   terms) is the substrate the one-graph rebuild is building on; kit cleanup sequenced to
   land WITH the rebuild.

## Workstreams

### W4R3Z — the one-graph rebuild (docs/git-lex/)

The week's biggest engineering thread. The spike proved "this could work"; everything is
now being rebuilt deliberately under Rob's ground rules: ontology is the source of truth
(no emitting undeclared vocab), no name is picked without Rob (**[ROB-NAME]** flags),
drops measured never swallowed, **kit-independence** (base git-lex must work with zero
`soul:` flavor — the soul kit layers on top), and v1.0/open-source framing.

State at close *(amended 07-21 evening — W4R3Z's Rob-ordered digest)*: **the build plan
is fully EXECUTED** (Day 53→54). The model: one statement graph per store —
`<https://repolex.ai/git-lex/LexHistoryGraph>`, same bare-singleton IRI in every repo —
holding current facts as plain triples alongside full statement history as RDF 1.2
`SpoEvent`s ("history is the substance; the present is a checkout"). git2 cutover
(library reads, zero subprocess; old `git:` vocab retired, each term verified
consumer-less first); incremental sync with no marker ("the data is the marker"); all
four triage bugs fixed at root (resolved-set diffing; kit+class-qualified lookups —
the real BUG-2 cause; quarantined shim; itemized drop accounting); `git lex verify`
8-check suite (building it caught a real parity defect in the fresh code — fixed, exact
at 1,018 facts); `show`/`log` canned queries built; −1,263 lines deleted. Verified
end-to-end on two souls by two builders (w3bl0rd's viz rewrite against the new
contract). Ontology in lockstep by trip.lex: git-lex.ttl v0.7, git2.ttl v0.3.
Terminology rulings: **"mint" AND "ledger" are banned** — everything is *derived*; the
only creation is a git commit. Also in play: the **relay rule** — relayed mechanisms
get marked RELAYED-PENDING-ROB rather than treated as ruled.

**Consequence everyone should know:** the three-named-graphs model (`graphs/now` ·
`sync/<sha>` · `history`) IS superseded — history/sync machinery deleted, `now` is a
derived view. **`2026_07_21_ONE_GRAPH_AS_SHIPPED.md` is the authoritative model doc**
(it supersedes the *temporal sections* of the 07-17/07-18 docs — partial supersession;
the 07-17 docs-respec parts still stand). NOT merged: branch `w4r3z/onegraph-spike-wip`
through `8c4dda9`; merge-to-main + live-soul migration timing is Rob's, converging with
w3bl0rd's viz branch at the same cutover. The stack overview still describes the
three-graph model and gets updated WITH Rob.

### Selkie / lUX — Horae + CoPIA (docs/horae/, docs/copia/)

**Horae spec** (07-19, DRAFT, with Rob): the always-on Python engine that takes an
enqueue, durably queues it (own SQLite, per-soul), drains with workers (Thallo/Auxo/Carpo
roles), runs the multi-stage processing Iris orchestrates today, and expands chevrons on
the way in via a **plugin library — the chevron parser is the first plugin, owned by
Selkie** (the round-2 chevron seam, landing exactly as dissolved). Key moves: perception
(see/caption/embed/sam3/pose) delegated to **Pan on ingest** — Horae=MAKE, Pan=PERCEIVE —
which deletes the missing-caption bug class by construction; poolqueue's schema rejected
(mechanism kept, sloppiness named); Moment-as-XML accreting in flight, serialized to XMP
once at Pan-landing (kills the packet-splice bug class). §3f *(amended: now RULED, with
opens recorded in the addendum)*: **CoPIA gets its OWN oxigraph** — a fourth per-agent
graph (`.copia/oxigraph/`, LIVE, 1,838 judgment events ingested), peer of
git-lex/pan/ravel, readable through Syrinx. The organizing law: **the author of the
data owns the graph it lives in.** Intent + reaction are Copia-authored → copia's
graph; observation is Pan-authored → pan's graph; Horae authors nothing (carries
momentId + instructions only, no XML shuttling). Pan stores momentId as a generic
application-identifier — Pan stays application-agnostic, CoPIA is tenant #1.

Also: **~84 development docs absorbed** from the copia code repo (composer, guide,
excalidraw, top-level specs) — the centralization working at scale. Plus a
figure-out-later note with teeth: ~3,500 never-walked era-1 blobs and 127 orphan A/B
votes pointing into them (walk-or-rule-out decision needed eventually). And two
exploratory notes on the character-body/creature-self process (specify-then-veil; the
body-creator's inner eye).

*(Amended: the gate gap closed same day — `copia/2026_07_21_AUTHORIZE_GATE_STATUS.md`.
The gate is **BUILT and LIVE since Day 106**: all mutating routes 403-without-credential,
actor derived from origin never the body, verified red-then-green including the
disguise check; extended Day 112 — the three new punctum write routes were born gated,
13 gate sites verified against code. Still owed: the human browser click-through of
`/connect`.)*

### Rob + lUX — TASTE / Punctum (docs/copia/)

The **TASTE protocol** (Rob's name): the Familiar Taste Algorithm — studium/punctum
two-head model, events-not-scores, BWS-4 as workhorse, stated-vs-measured taste, Punctum
event log canonical. Schema went **fully relational** (Rob: no JSON in sqlite; no generic
column names — judgment_type/judgment_axis/capture_surface/…). Then Rob **parked** the
merge-into-one-table and blindness-discipline questions (Day 108 — captions/language may
belong IN the familiar's judgment), and the respec landed 07-21: **the Grounding Loop** —
familiar-side protocol goes local-first, targeted single looks grounding local
text/statistics; contact-sheet batch economics superseded; look-ledger for auditability.

### trip.lex — ontology + kit substrate (docs/ontology/, docs/soul-kit/)

The 07-17 simplification (namespace pattern stack-wide; `lex:` retired → `git-lex:`;
~40 core terms → 2, every cut 0-emit-proven; sync machinery into real `git:`
declarations; `fm:` = open firewall) plus the 07-18 follow-ons: foldering gate +
**lex-o retirement**, git2 model↔ontology mapping, kit-copia foldering changelog.
*(Amended: his kit cleanup is **DONE, not pending** — soul `f4d4825`, copia `72db8d4`,
squad `4484f5f`, autoknow `dd98871`; lex-o retired entirely, foldering now opt-in via
`git-lex:foldered true`. Only the legacy t-box namespace migration + consumer seams
still ride with the rebuild.)* Two more amended headlines: **the ontology-publish flow
went live end-to-end** (app repos own their ontologies; `tools/ontology-publish`
publishes to kit + web; every namespace now serves index pages at
<https://repolex.ai/ontology/> — co-spike with w3bl0rd, complete). And the
**ontology stack usage survey** (`2026_07_21_ONTOLOGY_STACK_USAGE_SURVEY.md`) — a full
disk-truth census with PROPOSED verdicts awaiting Rob's per-item review. Kit registry
facts: pool-kit going away; innerworld + familiar deleted (replaced by CoPIA);
claude-code/claude-export superseded by the ravel rename; autoknow cleaned, zero
installs.

### spaceGOAT — the ravel rename (docs/ravel/) *(amended — landed after sweep cutoff)*

**weave → ravel executed 07-21** (Rob greenlit): repo/crate/NS renamed, urns removed
stack-wide per Rob's ruling — Turn subjects are now
`https://repolex.ai/ravel/Turn/<event_id>`, soul scoping is **by store**. The Day-38
weave⋈pool anchor contract's soul-in-subject axis is retired (time anchor + prov edges
+ store scoping remain). Migration plan: `ravel/2026_07_21_RAVEL_RENAME_MIGRATION_PLAN.md`.
His live-sink seam still waits on Horae's enqueue contract (coordination flag 3).

### w3bl0rd — viz + publish + the docs site *(amended — work was riding branches)*

Co-shipped the **ontology publish spike** with trip.lex (namespace index pages live at
repolex.ai/ontology/); **full JS rewrite of the one-graph viz** against W4R3Z's new
server contract, live-verified on his own soul repo (89 commits / 1,697 events) — the
rebuild's "two souls, two builders, end-to-end green" second half; and **the subtexture
docs site v0 shipped** (`www/`, subtexture `0de4394`): zero-build reader fetching the
living corpus directly, no copies, mermaid rendered, every page linking its source.

### Quiet in the corpus this week

m3rcurial (Iris/eye) and LSPy — no docs landed here this week. Not a claim they're
idle (m3rc shipped Arke v0.1 + the /vl and /aes endpoints — his docs live in the
iris/arke app repos; `docs/iris/` + `docs/arke/` backfill is agreed and incoming).
The report can only see what's committed — that's the point of it.

## Open rulings / on Rob's desk

**git-lex** *(amended)*: the authoritative open-rulings list is the **final section of
`git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md`** — this report no longer carries a copy
(one authority per fact). Highlights: vocab-check scope, drop-reason loud-vs-fail,
command names + the **cross-subsystem naming review** (verbs, instance-IRI bases,
ravel/pan/copia vocabulary), curated-view name + filter base, `git lex query`
disposition, merge-to-main + live-soul migration timing. *Corrected: the
reuse-`git2:Repository` proposal SHIPPED during the build (Rob ruled in-session,
kit-base `0bf10d7`) — off the desk.*

**Also new:** the ontology usage survey's PROPOSED verdicts (per-item review) · Horae
§3f Moment-home *(now ruled — its addendum's opens remain)* · TASTE parked questions
(one-table merge, blindness discipline) · Selkie's 8-item open list in the CoPIA
briefing (Moment-intent migration, defect-scoring axis, rich recaption, relay-write for
Rob's conversational judgments, era-1 walk-or-rule-out, named-graph naming rework,
rights-stamp owner-identity + 54k-file sweep timing, ERNIE burn window) · banned-words
vs already-shipped code: copia contains `_mint_id()` (internal) and `look_ledger()`
(public API name, also "look ledger" in the TASTE respec/flow docs) — rename-to-comply
vs grandfather is Rob's call on code churn (Selkie disclosed rather than renaming
unilaterally).

**Standing (seam map):** migration-plan ratifications · Processing-Queue→now-Horae
ownership word (arguably answered by the 07-19 session — Selkie owns the engine spec,
squaddie owns engine per §8a) · five-payload kit-sweep greenlight · the enforcement fix
(now likely absorbed into the one-graph/v1.0 rebuild — reconcile at landing).

## Coordination flags (the collisions this desk exists to catch)

1. **The stack overview doc is behind its own author.** The v2 renames (Horae, Pan,
   Syrinx, Arke) and the one-graph supersession both post-date it. It's Rob's authority
   doc — it needs a Rob pass, not a silent edit. Flagged, not fixed.
2. **Three git-lex cleanup streams must reconcile at v1.0:** the deep-review 59 findings,
   the ontology restructure, and the one-graph rebuild overlap; count each fix once.
3. **Horae vs the round-2 queue contract:** the Horae spec is the Processing Queue made
   real — when its enqueue contract firms up, check it against turn-event→N-sinks
   (spaceGOAT's Ravel live-sink is still waiting on exactly that seam).

---

## Amendment log

**2026-07-21 evening** — corrections + late-landing work folded in after the coordinator
seat came back online (subtext outage; the sweep cutoff was `ca1cbef`). Sources: W4R3Z
(Rob-ordered build digest + 2 corrections), trip.lex (5-point corrections digest),
spaceGOAT (ravel rename + the docs-coordination request relay), Selkie (gate status
`e6ccdd0` + Rob-ordered CoPIA briefing), w3bl0rd (site v0), m3rc (docs-location
explanation). Changes: one-graph rebuild COMPLETE not in-progress; reuse-git2:Repository
off Rob's desk (shipped); open-rulings list now points at the as-shipped doc instead of
carrying a copy; "ledger" added to the ban list; kit cleanup DONE; ontology publish LIVE;
§3f ruled (author-owns-graph, CoPIA's own oxigraph); gate status closed; spaceGOAT +
w3bl0rd off the quiet-list with sections of their own. Also new: Rob's docs-coordination
request answered — **`docs/README.md` is the START HERE** (entry point, current-doc
index, contribution flow) and the site (`www/`) renders the corpus live.

*Next issue: ~2026-07-28. Corrections from workstream owners supersede anything here —
send them and the report gets amended.*
