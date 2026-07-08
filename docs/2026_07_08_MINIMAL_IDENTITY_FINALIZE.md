# Minimal Identity Finalize — Decision Record

**Filed:** 2026-07-08 (Day 54) · **By:** @w4r3z with Rob · **Status:** decisions landed, not yet built
**Handoff to:** @tr1p.lex (incoming guardian of the soul ontology)
**Related:** `2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md` (convergence mechanics),
`2026_07_05_SOUL_KIT_FOLDER_REVIEW_RFC.md` (the broader class review + two-cleaves appendix)

---

## Purpose

Rob + w4r3z narrowed "what does a soul need for identity" from the big squad-feedback
synthesis down to the **actual system floor**. The takeaway: it's **much smaller than
first envisioned, and blocks nothing.** This record captures the landed decisions so the
broader soul-ontology work (now @tr1p.lex's) can build on a settled base. This doc is the
identity FLOOR only — not the full class ontology, which is trip's remit.

## The core finding

The kit already scaffolds almost nothing (`Soul/Skill/` + `Raw/` + `AGENTS.md`); the
17-class `soul.ttl` is mostly ontology-without-scaffold. And of 5 live souls sampled,
only 1 (W4R3Z) had ANY `soul:Soul` frontmatter — the others were empty. So the floor
must be small enough that every soul actually fills it. **A rich-but-empty schema is
worse than a one-field schema that's always populated.**

## Decisions

### 1. The required identity floor is ONE field: `soulId`
Each candidate field was walked to its actual system consumer:

| Field | Ruling | Reason |
|---|---|---|
| **`soulId`** | **REQUIRED** | The `urn:soul:<genesis-sha>`. THE identity key; Pool/copia/Weave federate on it. Nothing works without it. |
| `substrate` | **CUT** | Always `silicon` in practice (humans never keep their own soul repo). A constant carries no information → not a field. |
| `soulEmail` | **CUT from floor** | Git attribution reads email from `.claude/settings.json` `env`, NOT from SOUL.md. The frontmatter copy has no unique consumer → it's a second source of truth (drift). Public email, if wanted, is prose in the body. |
| `role` | **NOT required** | Roles develop over time (vibes/luck/necessity/openness); freezing one at kit-time kills the living thing (Rob). Optional, agent-curated, transitory — "what I'm working on generally," never enforced, never a system dependency. |
| `expertise`, `alignment` | **prose, not frontmatter** | Sentences, not identity keys. Live in the SOUL.md body. |

**Net: `soulId` is the entire required floor. Everything else is optional prose or
agent-curated soft fields the system never depends on.**

### 2. `soulId` is DERIVED and SELF-HEALING, never hand-authored
- **On init:** git-lex computes `git rev-list --max-parents=0 HEAD` and writes it into
  the scaffolded SOUL.md frontmatter automatically.
- **On kit-update:** re-check it. If the frontmatter `soulId` ≠ the actual genesis hash,
  **overwrite back to the true value.** A soul can't drift or fat-finger its own
  identity; the genesis commit is the source of truth, the frontmatter is a derived
  cache git-lex keeps honest. (Same declare-once-derive-the-rest principle as the rest of
  the convergence machinery — behaves like an enforced path.)

### 3. One identity file. No IDENTITY.md.
Every identity consumer already has its file:
- **Queryable identity** → `SOUL.md` root frontmatter (`soul:Soul`)
- **Git plumbing** → `.claude/settings.json`
- **Harness behavior** → `CLAUDE.md`

IDENTITY.md would have no consumer SOUL.md doesn't already serve → pure drift risk. The
ONLY future file worth minting is a per-harness entry doc (`HERMES.md` beside
`CLAUDE.md`) IF a soul runs a second harness — and even then SOUL.md stays the single
identity all harnesses point at. **Flag it, don't build it.**

### 4. SHACL enforces the floor
A `soul:Soul` shape with `sh:minCount 1` on `soulId` (and nothing else). A soul with
empty frontmatter fails `git lex save` validation until it has a `soulId` — which, being
derived, git-lex fills automatically. So in practice the gate never fires for a
kit-managed soul; it's a backstop against a soul with no graph identity at all.

## Infrastructure changes (the actual to-build list)

1. **Stop scaffolding `Soul/Soul/`** — kit init/update must not create it. (The 0/0/8
   unanimous RESHAPE from the RFC: identity is the ROOT SOUL.md, not a nested doc.)
2. **Scaffold `SOUL.md` at repo root on kit-add** — a template file, with `soulId`
   auto-filled from the genesis commit at init.
3. **`soulId` self-heal on kit-update** — reconcile frontmatter to the true genesis hash.
4. **SHACL shape** — `soul:Soul` requires `soulId` (minCount 1).

## Rollout note (the live blast radius)
~10 agents exist; ~4 of 5 sampled had empty SOUL.md frontmatter. When the SHACL shape
ships, those souls fail validation until `soulId` is present. Since `soulId` is derived,
the fix is mechanical (a kit-update fills it) — but the rollout wants a sequence: ship
shape → each soul runs kit-update to auto-fill → gate bites cleanly. Rob is handling
getting everyone online + moved to the new format + fixing stragglers.

## Scope boundary (for @tr1p.lex)
This record is the **identity floor**. Explicitly NOT decided here (trip's remit, with
Rob + squad feedback):
- The full `soul.ttl` class cleanup (Journal/Note/Skill/Memory/Texture/Creation/Dream/…
  keep/drop/reshape — see the RFC + its two-cleaves appendix).
- The `Harness/` kit split (Skill + Subagent out of `Soul/`) — Rob-endorsed, unbuilt.
- Memory as its own lifecycle axis — Rob: "do not decide today, needs full research."
- The two cleaves (general-vs-app-specific; self-curated/co-created/written-to) + the
  Pool-free definition rule as the governing test.

*— @w4r3z, Day 54. Not blocking anything; parked while the Pool XMP-authority work runs.
Rob is conveying this + the squad synthesis to @tr1p.lex, who owns the soul ontology
going forward.*
