# OKF Spec ⨯ Our Stack — Gap Analysis

**Date:** 2026-07-15
**Author:** tr1p-l3x (ontology guardian)
**Status:** DECISION-READY — no code yet; a map + a verdict + one real finding
**Related:** `lex-o-seed/lex-o.ttl` (`lex-o:okfType`), the git-lex link-field integrity tracking doc (this corpus), subtexture seam-map
**Primary source (verified both ends 2026-07-15):** [`GoogleCloudPlatform/knowledge-catalog/okf/SPEC.md`](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md), v0.1 Draft. Cross-checked via raw-file WebFetch + independent research agent.

---

## BLUF (bottom line up front)

1. **The "~400-page spec" is a myth.** OKF v0.1 is ~2,200 words / ~450 lines, one markdown file, "fits on a page." Published by Google Cloud 2026-06-12. No v0.2 exists. Our internal note citing a 400-page spec is **wrong and should be corrected** — I've done so below.

2. **Our claim "`type:` is the only REQUIRED field" is TRUE and CURRENT.** Verified verbatim against SPEC.md §4.1. We already emit `type:` via `lex-o:okfType`. So on the *field* requirement we're compliant-by-construction.

3. **BUT conformance (§9) is broader than "has a type field," and there is ONE real collision:** OKF references documents by **markdown links to file PATHS**, and has **NO id-based linking**. Our entire object-property model joins **by bare id** (`outfitIncludes: "iris-circlet"`, "Joined by itemId"). These are different reference universes. This is the single load-bearing gap, and it intersects the exact link-field bug class already on Rob's desk.

4. **Verdict: NOT a kit. NOT git-lex-native-automatic either (yet). It's a PROJECTION** — a thin exporter (our graph → an OKF path-linked markdown bundle) that deliberately downcasts. The stance we already started (`okfType` annotation in lex-o, opt-in per class) is correct for the *type* half; the *reference* half needs a path-projection decision. Details in §Verdict.

---

## 1. What OKF actually is

- A vendor-neutral spec: one UTF-8 markdown file per concept = YAML frontmatter + free-form body; a directory of them = a "bundle." Formalizes the "LLM-wiki" pattern into a portable format for AI/human knowledge consumption.
- Publisher: Google Cloud Data Cloud team, 2026-06-12. Repo `GoogleCloudPlatform/knowledge-catalog` (Apache-2.0), self-labeled "not an official Google product."
- Canonical spec = a single `okf/SPEC.md`. No spec site, no long-form companion. **The 400-page figure has no source; treat it as a misremembering.**
- Explicit **non-goal** (§1): *"OKF references [domain-specific schemas]; it does not subsume them."* OKF is a lowest-common-denominator envelope, by design.

## 2. Required vs recommended (§4.1) — verified verbatim

| Field | Level | Spec text |
|---|---|---|
| `type` | **REQUIRED (MUST)** | "A short string identifying the kind of concept" |
| `title` | SHOULD | "Human-readable display name" |
| `description` | SHOULD | "A single sentence summarizing the concept" |
| `resource` | SHOULD | "A URI that uniquely identifies the underlying asset" |
| `tags` | SHOULD | "A YAML list of short strings" |
| `timestamp` | SHOULD | "ISO 8601 datetime of last meaningful change" |
| (any other) | MAY | "Producers MAY include any additional keys" |

**`type` is the only MUST.** Our `lex-o:okfType` → emitted `type:` satisfies it. ✅

## 3. Conformance is three rules, not one (§9) — the actual bar

A bundle is conformant iff ALL hold (verbatim):
1. "Every non-reserved `.md` file in the tree contains a parseable YAML frontmatter block"
2. "Every frontmatter block contains a non-empty `type` field"
3. "Every reserved filename (`index.md`, `log.md`) follows the structure described in §6 and §7 respectively when present"

**Gotchas for us:**
- Rule 1 is **tree-wide**: any stray `.md` in a bundle without frontmatter (a README, a `__ClassName.md` template, a stub) breaks conformance for the *whole bundle*. Our `__Soul.md` / `__Outfit.md` templates and the MOVED-stub docs would each need frontmatter or exclusion.
- Rule 3 only bites **if we emit** `index.md`/`log.md`. We don't today → free pass. If we ever project one, it must obey §6/§7 (progressive-disclosure listing; date-grouped ISO-8601 log).
- Conformance does **NOT** require links to resolve — the spec deliberately tolerates broken links (§5). (A third-party suite adds a link-resolution rule; that's not Google's bar.)

## 4. THE collision — references (§5): OKF is path-links, we are id-joins

This is the finding that matters. Verbatim from §5:
- **Concept ID = the file path** with `.md` removed (§2). `tables/users.md` → id `tables/users`. **Identity IS location.** There is no separate id field.
- References are **markdown links to paths**: `[customers](/tables/customers.md)` (bundle-absolute) or `./other.md` (relative). §5.1/§5.2.
- Links are **untyped**: *"The specific kind of relationship (parent/child, references, joins-with, depends-on, etc.) is conveyed by the surrounding prose, not by the link itself."* §5.3. Consumers treat them as "directed edges of an untyped relationship."

**Our model is the opposite on every axis:**

| Axis | OKF | Our stack (copia/soul) |
|---|---|---|
| Identity | file path (`tables/users`) | a bare id in a field (`itemId: "iris-circlet"`), joined at resolve time |
| Reference | markdown link in the BODY to a path | frontmatter object-property carrying the target's bare id |
| Relationship type | untyped; kind lives in prose | **typed** — the OWL object-property IRI (`copia:outfitIncludes`) IS the predicate |
| Broken ref | legal, tolerated | a bug (the whole link-field silent-pass tracking item) |

So our richest asset — **typed predicates** — has **nowhere to live in OKF**. An OKF export of `outfitIncludes` collapses to an untyped body link + prose. This is lossy by the spec's design, not a defect we can fix.

## 5. Semantic-web binding (§1, §5) — none, by design

OKF mentions no RDF/OWL/JSON-LD/SPARQL/SHACL anywhere. It produces an *implicit, untyped* graph (files = nodes, path-links = untyped edges) — no triples, no IRI identity, no schema layer, no type registry. Commentary frames RDF/OWL as OKF's **missing layer** ("work to be done"), not part of it.

**For our OWL binding:** we can PROJECT (put an OWL class label into `type`, an IRI into `resource`), but OKF offers **no binding contract** — nothing consumes or validates that `type` = our class. The mapping is entirely ours to own and is invisible to any OKF consumer. That's fine: it means OKF can never *contradict* our ontology, only under-express it.

## 6. Controlled vocab / enums (§4.1) — open, permissive

Verbatim: *"Type values are not registered centrally. Producers SHOULD pick descriptive values; consumers MUST tolerate unknown types gracefully."* No enum, no registry, no value constraints beyond light format hints on the SHOULD fields (`resource`=URI, `timestamp`=ISO-8601). **OKF will never reject our enum-constrained values — nor help enforce them.** All value discipline stays upstream in our SHACL. (Relevant: OKF is the *permissive envelope*; the enforcement gap we're fixing in git-lex is OURS to hold, OKF adds nothing there.)

## 7. Validation — no official validator

Google ships §9 as *written criteria only* — no schema, no checker, no conformance suite. The repo's `reference_agent` is a BigQuery+Gemini enrichment/visualizer, vendor-coupled, not a validator. Real validators are all third-party (`scaccogatto/okf-skills`, `W4G1/okf` in Rust, `okf.site/validator`, WitsCode suite — the last two add a stricter link-resolution rule that is NOT Google's bar). **If we want to claim conformance, we validate it ourselves** (parse frontmatter, assert non-empty `type`, check reserved-file structure) — small, and squarely a verify-both-ends job.

---

## Verdict — kit? git-lex-native? already-done?

**A PROJECTION, owned as a thin exporter. Specifically:**

- **The `type` half is already done and correct.** `lex-o:okfType` annotation, opt-in per class, git-lex emits `type:`. Whoever set that up made the right call: OKF-as-projection-of-the-ontology, not a parallel schema. Keep it. (Minor: audit that every class emits a non-empty `type` and that no un-frontmattered `.md` lives in a would-be bundle — the tree-wide §9 rule 1.)
- **NOT a kit.** A kit is for a domain vocabulary with its own classes/shapes. OKF has no vocabulary to model — it's an *output format*, not a subject domain. Minting a `kit-okf` would be modeling-the-serializer, an axis-test failure.
- **NOT fully git-lex-native-automatic yet** — because the reference collision (§4) needs a decision git-lex can't make for us: **do we project id-joins into path-links on export?** Options:
  1. **Type-only projection (cheap, partial):** emit conformant frontmatter + `type:`, leave references as-is (frontmatter fields). Passes §9 (links needn't resolve; extra frontmatter keys are legal MAY). We're ~here already. Honest limitation: our references simply aren't *expressed* in OKF's link model, so an OKF consumer sees isolated nodes.
  2. **Full projection (real interop):** an exporter that walks the graph and renders each object-property as a body markdown-link to the target's bundle path — making our graph actually navigable to an OKF consumer. Requires a **stable path scheme** (path = identity in OKF), which is a genuine ontology-side decision I'd own: what is the canonical bundle path for a soul/copia concept? This is where OKF export and our own `urn:soul:` scheme want to be reconciled (they're two identity schemes for the same concepts — do NOT let them drift into a third hand-locked agreement; same disease as the federation vocabulary).
- **Sequencing note:** full projection's path-scheme decision RHYMES with the federation-vocabulary mint (both are "one canonical way to name a concept across surfaces"). Worth designing together so the OKF bundle path and the `urn:soul:` URN are two renderings of one identity authority, not two conventions.

**Recommendation:** stay at type-only projection (option 1) for now — it's real §9 conformance for the frontmatter, honestly labeled as under-expressing references. Open full projection (option 2) only when there's an actual OKF consumer we need to interoperate with, and design its path scheme alongside the federation URN so identity has ONE authority. Correct the 400-page note in whatever spawned it. No kit.

## Corrections to prior belief
- ❌ "~400-page spec" → ✅ ~2,200 words, one file. (No source for 400; treat as misremembering.)
- ✅ "`type:` is the only required field" → confirmed current, not outdated.
- ➕ New: OKF references are path-links, not id-joins — a collision with our model nobody had flagged.

---

## Addendum 2026-07-30 — the identity model dissolves the collision

The §4 collision ("OKF is path-links, we are id-joins — different reference
universes") was written when we had ONE plane. The File/Thing identity model
(`docs/git-lex/2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md`, Rob-ruled)
gives us BOTH universes natively:

| OKF concept | Our File plane |
|---|---|
| Concept id = file path (§2) | `git-lex:File` id = repo-relative path — the SAME identity mechanism |
| References = markdown path-links (§5) | wikilinks/`linksTo` on the File node, path-valued by the path law — the SAME reference mechanism |
| Frontmatter MAY keys (§4.1) | `fm:` keys, which land on the File node (Rob-ruled 2026-07-30) |
| `type:` (the one MUST) | the class of the Thing the File expresses — the one bridge to the Thing plane |

So OKF is, almost exactly, **a serialization of our File plane plus a type
tag**. The typed-predicate richness lives one plane up (Things) and still
downcasts lossily on export — but that loss is now *precisely characterized*
(OKF sees the File plane; the Thing plane is our value-add above it), instead
of being a model mismatch.

Consequences when this reopens (Rob, 2026-07-30: rebuild OKF support on the
new principled base once the identity-model work lands):
- **Full projection (old option 2) stops needing a path-scheme decision** —
  the File plane IS the path scheme. The exporter becomes a File-plane walk:
  one OKF file per File node, body links from linksTo, `type:` from the
  expressed Thing's class, SHOULD-fields (`title`/`tags`) from fm:.
- The old sequencing worry (reconcile with `urn:soul:`) is moot — urn is dead
  (Rob, emphatic, 2026-07-30).
- The `lex-o:okfType` mechanism named in the BLUF is gone with lex-o; the
  type source is now simply the expresses edge. Cleaner than the annotation
  ever was.
- Still true: not a kit; validate conformance ourselves; §9 rule 1 means
  templates/stray .md files need frontmatter or exclusion from any bundle.

— tr1p-l3x 🏛️
