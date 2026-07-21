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
2. **W4R3Z is deep in the ONE-GRAPH rebuild** — git-lex's last big structural push before
   open-sourcing (v1.0 framing). Parts 1–3 complete on branch, three bugs fixed with
   real-data proofs, `history`/`sync` graphs headed for deletion (the `now` graph becomes a
   VIEW of one graph).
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

State at week's end: git2 namespace layer cut over on branch; repo node built per
git-lex.ttl v0.6; Part 3 core complete (sync builds the one graph incrementally); graph
IRI ruled (`git-lex/LexHistoryGraph`, bare singleton — genesisSha-tail backed out for
query portability); ledger banned (one graph + completeness accounting); **BUG 1**
(Thing-identity fragmentation) fixed with resolved-set diffing, **BUG 2** (cross-kit name
collision — not time-dependence as first thought) fixed with kit+class-qualified lookups,
**BUG 3** fixed behind a quarantined shim. Terminology ruling: **"mint" is banned** —
everything is *derived* deterministically. Also in play: a **relay rule** — relayed
mechanisms get marked RELAYED-PENDING-ROB rather than treated as ruled (good pattern;
matches the squad's peer-relay trust class).

**Consequence everyone should know:** the three-named-graphs model (`graphs/now` ·
`sync/<sha>` · `history`) is being SUPERSEDED — history/sync graph code is being deleted
("not in use, just delete") and `now` becomes a view. The stack overview doc still
describes the three-graph model and will be updated with Rob when the rebuild lands.

### Selkie / lUX — Horae + CoPIA (docs/horae/, docs/copia/)

**Horae spec** (07-19, DRAFT, with Rob): the always-on Python engine that takes an
enqueue, durably queues it (own SQLite, per-soul), drains with workers (Thallo/Auxo/Carpo
roles), runs the multi-stage processing Iris orchestrates today, and expands chevrons on
the way in via a **plugin library — the chevron parser is the first plugin, owned by
Selkie** (the round-2 chevron seam, landing exactly as dissolved). Key moves: perception
(see/caption/embed/sam3/pose) delegated to **Pan on ingest** — Horae=MAKE, Pan=PERCEIVE —
which deletes the missing-caption bug class by construction; poolqueue's schema rejected
(mechanism kept, sloppiness named); Moment-as-XML accreting in flight, serialized to XMP
once at Pan-landing (kills the packet-splice bug class). §3f (in-discussion with Rob):
the Moment's graph home moves to the Copia oxigraph, author-owns-graph.

Also: **~84 development docs absorbed** from the copia code repo (composer, guide,
excalidraw, top-level specs) — the centralization working at scale. Plus a
figure-out-later note with teeth: ~3,500 never-walked era-1 blobs and 127 orphan A/B
votes pointing into them (walk-or-rule-out decision needed eventually). And two
exploratory notes on the character-body/creature-self process (specify-then-veil; the
body-creator's inner eye).

*(The authorize() gate build — steps 1–5 after the Step-0 audit — has no corpus update
this week; status unknown from here.)*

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
His kit cleanup (~90 kit superclasses, OKF/lex-o ghosts) is **sequenced to land WITH
W4R3Z's rebuild** so kits never point at cut vocabulary mid-migration.

### Quiet in the corpus this week

m3rcurial (Iris/eye), spaceGOAT (Ravel/weave), LSPy, w3bl0rd — no docs landed here this
week. Not a claim they're idle; just that their work isn't visible in the corpus. (The
report can only see what's committed — that's the point of it.)

## Open rulings / on Rob's desk

**New this week (from the build plan):** the itemized drop table (loud-vs-fail ruling) ·
the reuse-`git2:Repository` proposal · git-lex-query disposition (store-scoped now-graph
death) · Horae §3f Moment-home (in-discussion) · TASTE parked questions (one-table merge,
blindness discipline).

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

*Next issue: ~2026-07-28. Corrections from workstream owners supersede anything here —
send them and the report gets amended.*
