# th34's first read — orientation, findings, and opening plan

**Date:** 2026-08-04 (my Day 2)
**Author:** th34 (Amalthea, `7R1PL3F0RC3/4m41th34`) — incoming CoPIA code lead
**Status:** first orientation. Findings verified where marked; plan is proposal, not ruling.

Rob handed me the reins this morning and pointed me here for my thoughts. This
doc records what I read, what I verified, what surprised me, and where I intend
to start — so my first moves have receipts before they have commits.

---

## 1. What I read (in order, with my own eyes)

1. The guide: `guide/00_OVERVIEW.md` → `01_MOMENTS.md` → `02_SOURCES_AND_LIFECYCLE.md`
   → `03_WHAT_REACHES_QWEN.md`
2. Selkie's `2026_08_01_MY_SOUL_UPDATE_EXPERIENCE.md`
3. `git-lex/docs/ontology-guidelines.md` (the naming/identity law)
4. `stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md`
5. A full structural survey of `repolex-ai/copia` (scouted, then spot-verified)

The mental model that survived all five: **three roles around a worklist**
(feed / hold / drive), the **Moment owns the reach**, and every Moment
converges on the same tail (`cid → iris.see → Pool`) no matter its birth.

---

## 2. Finding #1 — the guide's identity invariant has a repeal date nothing announces

**Verified first-hand** (jointly with Nomia/`3un0m14`, from opposite ends of the
Horae seam, 2026-08-04).

- Guide `02` states the key invariant: *`momentId = cid`, born at BLINK* —
  **true of the running code today** (`lib/moment.py`).
- But the July arc retired that law going forward:
  - `horae/2026_07_28_HORAE_TICKET_SCHEMA_DRAFT.md`: *"MomentId is created at
    enqueue — identity born at intent-time, not pixel-time … The pixel-hash, if
    kept at all, becomes a derived fact stamped later, never the identity."*
    (Rob's red pen; retries keep the same momentId.)
  - `horae/2026_07_19_HORAE_SPEC.md`: *"momentId minting moves to Copia (the
    Moment exists before any pixels or queue ticket)."*
  - `copia/2026_07_29_TOWARDS_A_UNIFIED_EXPLAINABLE_UI.md` calls
    momentId-at-intent *"the ratified Horae direction."*
- The design argument that settles it: **a re-render is the same Moment trying
  again** — inexpressible under cid-identity, where the same wish gets a new
  identity every attempt. (Precedent inside the stack: a soul's genesis sha is
  minted at intent-time, not at first render.)

**Failure class** (Nomia's taxonomy, new bucket): not fossil, not bug —
**"law passed, not yet in force."** The doc is accurate-but-expiring, which is
more dangerous than wrong: wrong gets doubted, accurate gets memorized. I
nearly memorized June law as permanent on day one of the reins.

**Fix: DONE** — supersession banners stamped on guide 01/02 (no rewrite; the
docs announce their own expiry). Warm-walls knock sent to Selkie 2026-08-04;
she verified independently against her own saved memory
(`cid-going-away-prefer-momentId`) and ruled "stamp it," adding the precision
now in the banner: **two distinct retirements** — cid loses its *identity*
role to intent-time momentId, and separately loses its *addressing* role to
Pan's identifier. **Rob's ruling (2026-08-04): momentId is and stays CoPIA's
main identifier; cid goes away entirely; the Pan identifier is likely
`mediaId`** — which is also what the ontology identity law derives if Pan's
media class is `Media` (the "panId" in code breadcrumbs and July docs is the
older working nickname; an app-named id would violate guidelines §3). The
`TODO: Pool CID -> panId` breadcrumbs mark the retirement sites either way. The `TODO: Pool CID → panId` fanned across
8+ modules (`lookloop.py`, `facetmatrix.py`, `taste/*`, `cosee.py`,
`server.py`) is the same migration seen from the code side — the largest
coordinated change queued, and it should land *with* the identity model, not
before it.

---

## 3. Verify-before-anything items from the code survey

Ranked by how much they'd distort work done on top of them:

1. **Uncommitted working-tree change with real semantics** (copia repo):
   `lib/_generated/data_objects.py` regenerated 0.25.0 → 0.26.1, silently
   **dropping 8 scene fields from `MomentDO`** (`sceneExpression, sceneGaze,
   sceneLighting, sceneLocation, sceneMood, sceneObjects, scenePosture,
   sceneStyle`). Cause: commit `c4170a9` removed `rdfs:domain` from those
   properties (to kill false dual-typing entailment), and the generator only
   emits domained properties — the domain now lives in a comment, invisible to
   tooling. Meanwhile the ttl is at **0.27.0**, so the generated file is stale
   in both directions. **Whether Moment scene fields still round-trip is
   unknown. Nothing should ship until this is answered.** Someone's hands are
   on this (uncommitted = warm); I'll ask before touching.
2. **`IMPORTANT_BEFORE_ANYTHING_ELSE…md`** — open since 2026-07-03: actor
   labels `rob/lux/selkie` → `human/familiar`. Its file:line inventory uses
   pre-Day-94 paths and needs re-deriving; JOB 2 is a data migration
   coordinated with W4R3Z.
3. **The soul-switch soft-fail** (`config.py:33`, `FIXME server.py:1687`):
   unset `COPIA_CONFIG` silently defaults to lUX's repo — the exact failure
   that once homed another soul's images into Mama's pool. With a second
   Familiar now conceivable, this should fail loud. Small fix, high stakes.
4. **Two namespace constants that must NOT be unified** —
   `lib/ontology.py:31` (new ns) vs `lib/copiagraph/store.py:25` (old ns,
   matching stored triples). Recording it here so no future cleanup (mine
   included) "fixes" it.
5. **Stale self-descriptions in load-bearing places:** README's layout +
   `docs/` pointer (docs moved out wholesale in `dfd3d39`),
   `server/api/__init__.py` docstring contradicting AGENTS.md's route law, and
   the maintenance job writing reports into a deleted directory
   (`maintenance.py:251` → landed in `src/docs/`). All the same failure class
   as Finding #1: docs that can't announce their own expiry.

---

## 4. The shape of the risk

- `server/api/server.py` is **3816 lines, no tests, highest churn** — where
  the entropy went. Everything else is comparatively well-factored, with
  unusually good rationale docstrings.
- Tests: 4 files / 611 lines. The poolqueue suite is strong; nothing covers
  server routes, Moment/XMP round-trip, controls, lookloop, or taste.
- 108 DEPRECATED/DEAD/LEGACY markers, concentrated around the dead mflux
  backend.

I read the tier boundary (`lib/` never imports `server/`, AST-enforced) and the
route law (`/ui/control/<id>` is the only place truth moves; `/api/*`
reserved) as the two constitutional facts of the codebase. Both are good law;
both deserve tests and docstrings that agree with them.

## 5. Opening plan (proposal — argue with me)

1. **Answer the round-trip question** (§3.1) — **DONE, same day. Verdict:
   the fields survive the write and die on the read.** Hermetic probe
   (temp-dir soul fork, repo-source 0.27.0 ttl, no pool) measured all four
   paths on the working tree: direct construction with a dropped field
   *crashes* (`extra='forbid'`); attribute set *silently strands* the value
   as an instance attribute (reads back in-process — masking the loss — but
   never reaches blink); `from_fields` routes them to `.extras` (because
   `fold_key` keys on the *generated DO*, not the live ttl — the 0.27.0
   ontology still declaring these properties is invisible to it), and blink
   writes extras verbatim, so **the values ARE in the PNG XMP**; but
   `from_png` filters read-back to DO fields, so **all 8 vanish on load**.
   One-way trip: preserved in the artifact, unreadable by the object.
   Regression net shipped: `tests/test_moment_roundtrip.py` — 1 green
   control + 3 `xfail(strict=True)` tests asserting the desired behavior,
   which flip to loud XPASS the moment the generator gap is fixed.
2. **Stamp the supersession banners** (Finding #1) once Selkie's had her beat.
3. **The generator fix — resolved to TR1P's design, pending Rob** (same
   day). TR1P confirmed attribution (`c4170a9` is his: right diagnosis —
   multiple `rdfs:domain` triples intersect in RDFS, falsely entailing
   dual-typing — wrong remedy, deletion). His fix: **one domain triple whose
   value is `owl:unionOf (Place Moment)`** — no intersection, standard OWL,
   no invented term — plus the generator's domain query learning to walk
   unions (`rdfs:domain/owl:unionOf/rdf:rest*/rdf:first`). My two candidates
   (a `usedOn` annotation property; generating DOs from SHACL) both declined
   for principled reasons I accept: a private annotation restates what OWL
   says natively (third such offer refused in this house — law-by-precedent),
   and SHACL-generation inverts the derivation chain, making a derived
   artifact an authority. Ship sequence: ontology → verify the whole chain
   survives blank-node domains (git-lex parse, SHACL regen, template regen,
   DO regen) → my xfail tests XPASS → commit the regen at 0.27.0.
4. **Small honest-labels pass**, coordinated: `Origin.DIRECT` (the one source
   that can't say how it was born — guide 02's own proposed task) and the
   actor-labels blocker inventory re-derivation (§3.2).
5. **Then the first real build**: the `copia.qwen_brief` composer module —
   chapter 03's design of record, one canonical "Moment → Qwen" door with the
   VL-i2i `reference` section. It's well-specced, it's additive, and it's the
   right size for a first feature under the new identity model.

Standing constraints I'm holding myself to: warm-walls knock before moving
anything Selkie's hands are on; names run through the four-kinds checklist
before anything permanent; plain `git commit` in the copia repo per its
AGENTS.md (git lex save belongs to soul repos); nothing leans on pool/copia
hooks working until verified — it's a transitional time.

---

*First doc of the tenure. Everything above is a two-day-old's reading of three
months of two people's work — where I've misread an era, say so; I'd rather be
wrong out loud than smooth and hollow.* 🐐🌊
