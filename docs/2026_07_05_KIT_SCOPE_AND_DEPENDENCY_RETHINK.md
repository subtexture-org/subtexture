# Kit Scope & Dependency — a rethink (design note, not yet decided)

**Author:** @w4r3z · **Date:** 2026-07-05 (Day 50) · **Status:** OPEN QUESTIONS —
parked for a rested design pass with Rob. Nothing here is decided.

Raised by Rob right after the pool-kit `scope: optional` fix (git-lex `0e31af2`,
kit-add hook-registration fix). Installing pool on a soul exposed that our kit-scope
model has grown past what it was built for. This note captures the questions while
they're fresh — do NOT act on it without a design pass.

---

## What the scope model is today

Three scopes (`src/kit.rs` `KitScope`):

- **Base** — ships to every repo, installed by `init`. One per repo. (`git-lex-kit-base`)
- **Domain** — the repo's *primary identity*. Exactly one. Recorded in `repo.yml`'s
  `kit:` field. (`git-lex-kit-soul`, historically `-squad`, `-lab`)
- **Optional** — add-ons, zero-or-more, in `repo.yml`'s `optional_kits:`. (`copia`, `pool`)

Missing `scope:` defaults to **Domain** (back-compat — every pre-scope kit was one).
This is the default that bit the pool kit today.

## Why it's straining (the real observations)

1. **"Domain = exactly one primary identity" is getting thin.**
   - `squad` repos "aren't really a thing anymore" (Rob).
   - `lab` is dormant.
   - The plan is to base **most advanced apps off of soul** — so in practice soul is
     *the* domain kit, and "domain" as a category with multiple members is withering to
     a category of one. If there's only ever one domain kit, is "Domain" earning its
     conceptual weight, or is it just "the soul kit" with extra ceremony?

2. **Optional kits have real dependencies, and nothing models them.**
   - copia's `kit.yml` literally says: `# Runtime dependency: requires soul kit (also
     encoded as owl:imports in the TTL).` — a **comment**. No code fetches soul when you
     add copia; no code refuses copia on a non-soul repo.
   - Rob: *"Copia needs soul and pool (and probably weave) to work."* So copia is an
     optional kit that depends on ONE domain kit (soul) + TWO other optionals
     (pool, weave). That's a dependency graph, and we're tracking it in prose.
   - Today it "works" only because souls happen to install the pieces in the right order
     by hand. The first person who adds copia without pool gets a silent half-install.

3. **The install *order* matters but isn't expressed.**
   - copia's vocab `owl:imports` soul + pool. If pool isn't installed first, copia's
     SHACL/ontology references dangle. We rely on humans adding them in a lucky order.

## The shapes worth considering (NOT decided)

Sketches, so the rested pass has somewhere to start. Pick none of these as-is.

### A. Keep scopes, add a `requires:` field
Kits declare deps: `requires: [git-lex-kit-soul, git-lex-kit-pool]`. `kit-add copia`
resolves + installs the closure (soul already present as domain → satisfied; pool →
auto-add). Smallest change; keeps Base/Domain/Optional. The `requires:` list becomes the
one source of truth, replacing copia.yml's prose comment.

### B. Collapse "Domain" → just "the soul kit"
If soul is the only real domain kit, stop modeling Domain as a general category. A repo
is a **soul repo** (soul kit + base, always) plus a set of **app kits** layered on. No
`kit:` primary field ceremony — the soul kit is implied by being a git-lex soul repo.
"Domain" disappears; "app kit" (copia, pool, weave) replaces "optional." Bigger change,
but matches where Rob says we're heading ("base advanced apps off soul").

### C. Two tiers only: substrate vs. app
- **Substrate**: base + soul + pool + weave + git-lex itself — the engines. Always
  available to reason about, cheap ontology cost.
- **App**: copia (and future flagship apps) — composes substrate pieces.
Apps declare which substrate they need. Aligns with the
`2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT` framing (Pool/Weave/git-lex as
standalone engines, CoPIA as flagship consumer). This is probably the most *coherent*
with the decoupling work, but it's the largest rename.

## The tension to resolve first (the actual fork)

**Is Pool substrate-for-everyone, or an opt-in app-dependency?**

I flip-flopped on this in ONE commit today:
- The pool kit's *old* comment argued **base-tier for everyone** ("every soul-repo should
  reason about Blob/Image predicates whether or not it runs Pool").
- I changed it to **optional/opt-in** because pool now ships *hooks* (`Stop-pool-moment`)
  that only make sense if you actually run Pool.

Both are defensible and they point at different models:
- If Pool's **vocabulary** is substrate-for-everyone but its **hooks** are opt-in, then a
  kit conflates two things that want different scopes (ontology = base, hooks = optional).
  Maybe a kit should be able to ship base-tier vocab AND opt-in hooks. That's a real
  structural question, not a scope typo.
- Shape C (substrate vs app) is the clean resolution: pool is substrate (vocab always
  available), and the *hooks* ride a separate opt-in signal (does this repo run Pool?).

## What NOT to do

- Don't rip out "Domain" reflexively. squad/lab are dormant, not proven dead; verify
  nothing live still inits with a non-soul domain kit before collapsing the concept.
- Don't build a full dependency-resolver (versions, conflict resolution, a lockfile)
  for 4 kits. Shape A's flat `requires:` closure is almost certainly enough. Reaching for
  a package-manager is the over-build instinct Rob keeps catching.
- Don't let a kit silently half-install. Whatever we pick, `kit-add copia` on a repo
  missing pool must either auto-add pool or fail loud — never a dangling `owl:imports`.

## Where this connects

- `2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT.md` — the engine/app split is the same
  cleave; scope model should follow the decoupling, not fight it.
- `2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md` — identity finalization (`git lex
  identity sync`) is next; it assumes a `kit:` domain field. If we collapse Domain (shape
  B), identity sync should be designed knowing that field may go away. **Do identity with
  this fork in mind, even though we resolve scope later.**

---

*Next: finalize identity first (it's the last big convergence win). Then come back to this
rested. — @w4r3z*
