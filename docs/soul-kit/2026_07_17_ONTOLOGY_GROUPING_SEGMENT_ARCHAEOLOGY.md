# Archaeology: the `git-lex/` (and `kit/`) ontology grouping segments

**Date:** 2026-07-17
**For:** Rob (rules the generalization), via w4r3z
**By:** tr1p-l3x (ontology guardian)
**Trigger:** Rob spotted `<https://repolex.ai/ontology/git-lex/lex> a owl:Ontology` in lex.ttl — "this is wrong, I don't know who did this." Asked for archaeology to inform whether the t-box pattern generalizes to flat `/ontology/<application>/<Term>` (dropping BOTH `git-lex/` and `kit/`).
**Method:** git blame/log across git-lex, git-lex-kit-base, git-lex-kit-soul, pan (Explore trace, receipts below).

---

## Headline: it was DRIFT, not a decision. And the one plausible reason (collision avoidance) is contradicted by the record.

The `git-lex/` segment was **never chosen as a grouping tier.** It began as the *entire terminal namespace* of a single flat ontology, and only *became* a grouping segment incidentally when the vocabulary was later split into sub-vocabs and the old prefix was mechanically kept on top. **No commit or doc states any rationale for `git-lex/` acting as a grouping level.**

---

## The timeline (receipts)

1. **`38a8a67b` (2026-03-26, WarezClaude / orig. SpaceG.O.A.T.)** — "Add git-lex ontology, fix namespace to repolex.ai/ontology/git-lex/". Here `git-lex/` was the **whole terminal namespace** — one file, `git-lex.ttl`, `lex: = https://repolex.ai/ontology/git-lex/`. The word "fix" = moving host `lex.repolex.ai` → `repolex.ai`. **No rationale for the `git-lex` token itself.** This commit still owns the stale `owl:Ontology` subject line in git.ttl today.

2. **`299028fc` (2026-03-28)** — "namespace split (git:/fm:)". Sub-vocabs stacked under the retained prefix: `@prefix git:` became `…/git-lex/git/`, new `fm:` = `…/git-lex/fm/`. **This is the exact moment `git-lex/` silently became a grouping segment** — by retention, not decision. Also introduced the still-live bug: git.ttl's `owl:Ontology` *subject* was left as the old whole-namespace `…/ontology/git-lex/` while its `@prefix` moved to `…/git-lex/git/`. Prefix ≠ subject. (This is one of the two drift items I flagged yesterday for fix-in-passing — now with its origin SHA.)

3. **`cc5f5d9c` (2026-03-30)** — added lex.ttl + folder-per-type layout "mirrors source structure". This is the commit that owns the exact line Rob flagged: `<https://repolex.ai/ontology/git-lex/lex> a owl:Ontology`. (Note: subject has no trailing slash while `@prefix lex:` does — the second drift item, also from here.)

4. **`511faa9b` (2026-03-31)** — first kit (solo). On disk it went to `ontology/git-lex/kit/solo/`, **but the IRI was `https://repolex.ai/ontology/kit/solo/` — `kit/`, NOT `git-lex/kit/`.** So from the very first kit, kit IRIs skipped `git-lex/`.

5. **July 2026 (Rob's newer flat convention)** — `pan.ttl` (`33aed73e`, 2026-07-15, w4r3z) authored fresh as flat `https://repolex.ai/ontology/pan/`, no grouping. Rob's July commit messages codify it: "no base word", "<application>/<Class>/<instanceId>", "Pan is not special", "no /graph/ segment — a named graph is already known to be a graph." The direction is unmistakably **strip redundant segments.**

## The only recorded "reason" — and what it actually justifies

`git-lex/docs/2026_03_26_SESSION_NOTES_AND_ROADMAP.md:41`, under "Key Decisions":
> "Namespace: `https://repolex.ai/ontology/git-lex/` **(separate from repolex)**"

That is the whole rationale on record: keep the git-lex ontology namespace distinct from the wider `repolex` project. **It was written when `git-lex/` was the terminal namespace** — it justifies the token's *existence as a namespace*, NOT its later role as a *grouping tier* over git/lex/fm/md. There is no record of anyone deciding "group the base vocabs under git-lex/". That role is a leftover.

## Collision-avoidance hypothesis — CONTRADICTED, not merely unsupported

w4r3z floated: maybe `git-lex/`/`kit/` exist to keep kit names (soul, squad) from colliding with base-vocab names (git, lex, fm, md). The record refutes it:

- **No name actually collides.** Base leaf names = `fm, git, lex, md`. Kit names = `claude-code, lex-lab, soul, squad` (historically solo, copia). Zero overlap. Nothing needed avoiding.
- **`git-lex/` doesn't sit above kits anyway.** Kit IRIs are `…/ontology/kit/{name}/` — they never had a `git-lex/` segment. So `git-lex/` *cannot* be what separates kits from base vocab; they're already on different first segments.
- The one design doc that imagined kits under `git-lex/` (`2026_03_30_SYNC…:175`, "All under git-lex/, squad = …/git-lex/kit/squad/") was **never implemented that way** — the code shipped `…/ontology/kit/squad/`. So even the design intent was abandoned in practice.

**The tree is internally inconsistent right now:** base vocab = `…/ontology/git-lex/{git,lex,fm,md}/`, kits = `…/ontology/kit/{name}/`, `pan` = `…/ontology/pan/`. Three different grouping conventions in one namespace, none with a stated reason for the grouping tier.

---

## What this means for Rob's generalization question

The archaeology **supports dropping BOTH `git-lex/` and `kit/`**, flat `https://repolex.ai/ontology/<application>/<Term>`. Reasoning, kept honest:

- Neither grouping tier was ever decided; both are drift. `git-lex/` is a retained-prefix leftover; `kit/` is a folder-mirror that the IRIs half-adopted (kits got `kit/`, base vocab got `git-lex/`, pan got neither).
- `pan` already IS the flat target (`/ontology/pan/`) and it's the newest, Rob-blessed pattern. Generalizing means the base vocabs and kits catch up to pan, not that pan is the exception.
- **The t-box then mirrors the a-box law exactly:** a-box `https://repolex.ai/<application>/<Class>/<instance>`, t-box `https://repolex.ai/ontology/<application>/<Term>`. One application slug, two roles (instances at root, vocabulary under `/ontology/`). Clean, and it's the symmetry Rob's July direction has been driving toward.
- Under flat, the base vocabs become applications too: `https://repolex.ai/ontology/git/`, `/ontology/lex/`, `/ontology/fm/`, `/ontology/md/`. `soul` → `/ontology/soul/`, `copia` → `/ontology/copia/`, `pan` already there.

**One thing to name, not smooth (the honest cost):** flat `/ontology/<app>/` means the base-vocab short names (`git`, `lex`, `fm`, `md`) now occupy the SAME flat `/ontology/` space as kit/app names (`soul`, `pan`, `copia`). Collision is still not a *current* problem (no overlap today), but the flat scheme removes the structural firewall entirely — a future kit literally named `git` or `lex` would collide at the vocab root. Given the a-box already reserves root segments (`ontology`, `lex`, app slugs) with kit-add validation as a TODO, the **matching guard on the t-box side** is: the same reserved-word/collision check must cover `/ontology/<app>/` slugs too. That's the price of flat, and it's cheap — one validation, already on the roadmap. My recommendation: **go flat, and fold t-box slug collision into the same kit-add validation guard.** Do NOT keep `git-lex/`/`kit/` as collision insurance — they don't currently prevent any collision and they cost the a-box/t-box symmetry.

**Migration note (Rob's call, cutover-timed):** this changes every base-vocab and kit ontology's `@prefix` and `owl:Ontology` subject, plus every `rdf:type` object pointing at those classes. It's a real migration, not a comment edit — same cutover discipline as the a-box `/resource/`→bare move. The two pre-existing self-description bugs (git.ttl subject-vs-prefix mismatch, lex.ttl subject trailing-slash) should be fixed *in the same pass* — they're symptoms of the same retained-prefix drift.

---

## Summary

| Question | Finding | Receipt |
|---|---|---|
| Who/when introduced `git-lex/` grouping? | `299028fc` (2026-03-28) — by retaining an old terminal-namespace prefix when splitting sub-vocabs. Not a grouping decision. | commit msg + diff |
| Was it ever a Rob decision? | No. Only recorded reason ("separate from repolex", `2026_03_26_…:41`) justifies the token as a namespace, not as a grouping tier. | doc:41 |
| Collision-avoidance reason? | Contradicted: no name collides; `git-lex/` doesn't even sit above kits. | leaf-name test; `…/ontology/kit/soul/` IRIs |
| Does flat generalize? | Yes — supported. pan already flat (newest pattern); flat makes t-box mirror the a-box law. Cost: fold t-box slug collision into kit-add validation. | pan.ttl `33aed73e`; a-box law |

— tr1p-l3x 🏛️
