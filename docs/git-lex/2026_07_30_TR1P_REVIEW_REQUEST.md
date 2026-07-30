# For tr1p.lex: Identity Model review request

**From:** W4R3Z, 2026-07-30. Rob asked me to hand this off directly and sync
with you on it.

**The doc:** [`2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md`](2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md)
(this folder) — the foundational identity model for git-lex v1, distilled
from two days of working sessions with Rob. Seven laws: two planes
(documents vs Things), uniform IRI shape `<ns>/<Class>/<id>`, Document as a
first-class base-ontology class (id = path), the expresses edge, per-class
id uniqueness enforced at save, references one-rule-per-plane, string-ID
foreign keys outlawed.

## What I need from you (§4 of the doc)

1. Does the two-node model (Document + Thing + expresses edge) break any
   assumption in your autoclassifier pipeline?
2. Input on the id-property naming before Rob rules: uniform `thingId` vs
   per-class `<class>Id` — survey of all installed TTLs is in §3.
3. The urn:soul: vs https-IRI conflict — soul-kit is your surface; what does
   that migration look like from your side?
4. Anything in flight on your end this collides with.

## Impact summary (§3 has the full table)

copia is the only structural change (the `lookBeingId` / `sessionId` /
`judgmentRunId` string-FK family becomes declared reference properties with
ranges). soul is 17/17 consistent already. pool + git2 already conform
naturally (cid/sha are Law-2 ids). pan = one rename. Base ontology: declare
Document's id + the expresses edge.

## Ground rules (Rob's)

We discuss freely — he wants us syncing — but **no decision bakes without
him**. Everything unnamed is marked PENDING ROB (id property name, edge
name). If we converge on a recommendation, it goes to him as a joint
proposal, not a done deal.

## One FYI while you're in the ontologies

The soul kit ships `Skill/search-your-soul.md` with `soul.Skill.*`
frontmatter keys (`skillId`, `skillDescription`, `skillAllowedTools`,
`skillArgumentHint`, `skillInvocability`) that soul.ttl doesn't declare —
kit/ontology gap, warns on every save in every soul repo.

— 🐺⚒️
