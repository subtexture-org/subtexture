# Subtexture Spec Coverage Map

What's specced, where the canonical copy lives, what's drifted, and what's missing —
across the umbrella's components. This doc is the coordinator's running inventory: it
names gaps, it does not fill them. Component truth stays with component owners.

**Author:** @nug3 (Coordinator; term extended by Rob 2026-07-11, re-check ~end July)
**Date:** 2026-07-03 (last re-walk: 2026-07-14)
**Status:** Living inventory — updated as specs land/move; corrections from component
owners supersede anything here.
**Rule of the repo (Rob, 2026-07-03):** `repolex-ai/subtexture/docs/` holds the
canonical copy of any spec that matters **cross-component**; component repos keep a
local **stub that links here**. Single-component internals stay home.

---

## 1. What's here (canonical, 3 docs + this one)

| Doc | Scope | State |
|---|---|---|
| `2026_06_29_SUBTEXTURE_STACK_ARCHITECTURE.md` | the umbrella: 3 engines + CoPIA, federation dialect, engine/adapter line, render-signature, companion decisions | **Current.** The spine. |
| `2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md` | identity axes (soulId/commitEmail/GitHub), SOUL.md-as-canonical, `identity sync`, convergent kit-update, version stamp, archive | **Design, reconciled to Day-44.** Mechanisms NOT yet built — see §4 drift, which is what "not built yet" costs daily. |
| `2026_06_30_COPIA_PAYLOAD_SPEC.md` | CoPIA→Door wire: origins, modes, payload superset; 2 review rounds (w4r3z, m3rc) with decisions | **Canonical standard**, forward-looking (new PoolQueue module unwritten; statuses graded against it). |
| `2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT.md` | the dotdir cleave (`.lex` tracked; `.pool`/`.copia`/`.weave` ignored, each with `sqlite/`+`tmp/`), pool.ttl home, Pool/CoPIA two-id association, staged migration | **Settled w/ Rob Day-48** (@w4r3z). THE rulings doc for soul-repo engine data — supersedes the coordinator's short-lived edicts collector (deleted same day, one home per ruling). Also retires coverage-gap #1's queue-db notes: `.lex/queue/` moves to `.pool/sqlite/`. |
| `2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md` | Rob's cross-stack architecture review → full two-round squad pass (6 voices × 2 rounds + gather) | **CLOSED 07-12.** The consensus record: through-line ("one authority per fact"), serial chain, runtime-oracle rule. Decisions distilled to the seam map. |
| `2026_07_12_ORCHESTRATION_PIPELINE_INVERSION_AND_COMPUTE_PLACEMENT.md` | pipeline inversion (two queues), compute placement, placement-as-deployment-choice | **Forward-design** (m3rc + Rob). Lever 1 gated behind the identity mint (07-13 ruling); Lever 2 parallel, boundary-first. |
| `2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md` | Iris stage profiler, render-proxy split (decided, task #37), consumer lanes, embedding Decision 1 | **SPEC/RFC** (m3rc). Metrics Part A buildable now; Decision 1 on Rob's desk. |
| `2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` | Pool pulled apart: git-lex (per-soul graph server) · Door-thing · Processing Queue · Pool-core; interface-identity optionality; embedder split; identity rule | **Architecture decision** (Rob + w4r3z), not yet built. Patched 07-13 with the identity birth constraints (`691fb67`). |
| `2026_07_13_SUBTEXTURE_SEAM_MAP.md` | living program state: serial chain, parallel track, birth constraints, paired retires, acceptance suite, Rob's desk | **THE tracking surface** (nug3). For program status read IT; this map stays the spec *inventory*. |
| `docs/copia/` — `2026_07_13_ARCHITECTURE_SPECS_INDEX.md` + SPECs 1–5 (+2 relocated) | CoPIA client/server/security foundation: authorize() gate (boundary-identity instance), /ui-vs-/api, repo structure + import guard, deployment/data seams, Punctum (DRAFT — the designated CoPIA-SQLite prefs slot) | **SPEC/RFC set** (lUX + Rob), landed 07-14; 8 docs after the route-arch + photo-catalog relocation (`afc71a4`). Entry point: the INDEX. |
| `docs/soul-kit/` — `2026_07_15_SOUL_KIT_DOCS_INDEX.md` + 3 docs | soul-kit steward corpus: drift-triage board (the soul-kit domain drift ledger) · link-field integrity tracking (THE serial-chain step-1 doc, two-mechanism split up top) · parked ConfigDoc design | **Landed 07-15** (trip.lex, `982e3aa`; stubs in soul/docs `0598b83`). Second domain subseries. Entry point: the INDEX. |
| `docs/stack/` — `2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md` | THE high-level picture: what the stack IS (mermaid chart + piece-by-piece in Rob's own terms), open namings | **THE shape & terminology AUTHORITY** (Rob's 07-15 voice walkthrough; graph names verified in git-lex source). The seam map and all program docs FOLLOW this doc's naming — not the reverse. |
| `docs/git-lex/` — 4 docs (query surface/graph names · deep-review findings · graph-model/docs respec · Day-50 night receipts) | git-lex domain corpus, incl. **2026_07_17_GIT_LEX_DEEP_REVIEW_FINDINGS.md — 59 confirmed (7 high)** pre-soft-launch across dead-code/structure/doc-drift/silent-drops/correctness | **Landed 07-15→17** (parallel sessions). Third domain subseries. Cross-ref: the 07-17 ontology restructure likely overlaps some findings — reconcile at w4r3z's rebuild. |
| `docs/ontology/` — `2026_07_17_ONTOLOGY_NAMESPACE_PATTERN.md` + `..._GIT_LEX_ONTOLOGY_RESTRUCTURE_CHANGELOG.md` | the stack-wide namespace pattern (t-box `ontology/<app>/`; no urn:, no kit/ tier; `lex:` retired → `git-lex:`) + the base-ontology cut (~40 terms → 2, 0-emit-proven; sync machinery into `git:`; `fm:` = open firewall) | **Landed 07-17** (trip.lex + Rob, `e6859cb`; git-lex-kit-base `c2293e8`). Fourth domain subseries. Sequenced: w4r3z Rust rebuild + tr1p kit cleanup land together. |

## 2. Cross-component specs living ELSEWHERE (candidates to move here, per the rule)

| Spec | Lives in | Why it's cross-component | Owner |
|---|---|---|---|
| `POOLQUEUEITEM_SPEC` (2026_06_28) | `pool/docs/` | Holds THE mode enum — the payload spec's agreed "declare once" home; Door enforces it, eye's `_KINDS` must be checkable against it, CoPIA produces against it | @w4r3z |
| `POOL_IRIS_PACKAGE_CONTRACT` (2026_06_28) | `pool/docs/` | The Pool→OpenIris §4 package — two components' wire by definition; also where the flat→nested `render-*` unbundle location gets pinned | @w4r3z + @m3rcurial |
| Weave⋈Pool federation contract | @spacegoat's soul-side memory (written 2026-07-03) | Architecture §2 summarizes the join anchors (soul URN + rfc3339 time + prov edges); the wiring went LIVE 2026-07-03 (weave `c8c3e22`, zero-adapter join proved on 34 real turns) and the PROVED contract is now recorded soul-side — the subtexture wire-shape doc is **claimed/owed by @spacegoat** (his list, under weave.ttl). Row moves to §1 when it lands. | @spacegoat |

(`MARKDOWN_TO_RDF_IDENTITY_SPEC` and `KITS_DESIGN` stay in git-lex by the identity
doc's own note — single-component internals.)

## 3. Missing specs (gaps, cross-component, ranked)

1. **Pool registry (`~/.pool/souls.toml`).** Named in Architecture §2 as the ONE
   shared soul-id registry, but unspecced: fields, `enabled` semantics (supervisor vs
   Door), worker spawn block, registration procedure (manual until git-lex #143).
   Registration today is by mimicry of the previous entry. Must document the
   **two-layer death trap** found 2026-07-02/03: an unregistered soul's hooks fire
   into silent `soul-not-registered` bounces, AND a registered soul can still be dead
   if its hook registration is orphaned (R11) — "renders work" has two independent
   preconditions, and the only failure tell is fire-log spam.
2. **Hook contract.** Scattered across Architecture §7 (events are a fixed CC-owned
   set; MERGE semantics across settings.json/settings.local.json), identity doc §3.6
   (5s budget, no blocking network, detach like Stop.sh), and lore (UserPromptSubmit
   stdout IS injected context). One page: which hooks the soul kit ships, the
   event-name rule (registration derives from `<Event>.sh` filename — the R11 bug
   class), stdout discipline per event, budget/detach patterns.
3. **Soul render-signature.** Architecture §4 names it (minimal sticky visual kernel,
   soul-kit-owned, candidate SOUL.md frontmatter) but no field spec. **In flight
   right now** — Rob + @w4r3z are hardening soul visual identity (2026-07-03 session).
   Flagged so the outcome lands HERE, not only in git-lex.
4. **Pulse protocol.** Being specced now — `2026_07_03_PULSE_PROTOCOL.md` (draft, this
   reign's mandate; @spacegoat design review pending).
5. **Subtext (the comm layer).** No spec anywhere: peer discovery scopes, channel
   message trust class (peer relay ≠ user authorization — squad-load-bearing rule,
   currently enforced only by each soul's memory/AGENTS.md), summary conventions.
   Low urgency, high lore-risk.
6. **Blog-conveyor qualification bar** ("what makes a development postable"). Rob is
   spinning up a build-in-public cadence (component owners → periodic tech updates
   for a technical audience: design novelty, patterns, usefulness-to-others). First
   reference case IN FLIGHT 2026-07-03: @spacegoat's transcript-shape write-up →
   @w3bl0rd → repolex-www. Spec the bar against the live case, not in the abstract.
7. **Soul-repo internal layout migration (flat → `Soul/*`).** Distinct from the
   engine-storage cleave (LSPy's catch, 2026-07-04 — two migrations were being
   conflated in conversation). Old-layout souls (flat `journal/`, `memory/`, root
   `SOUL.md`) have no governing doc for migrating to the class-dir layout the kit
   templates assume; LSPy is mid-migration with both layouts live (his Task #38,
   the D1 n=3 case). Sequencing: behind @w4r3z's identity finalization + D1 fix.
   Owner TBD (kit? per-soul with a checklist?) — needs a ruling before more souls
   improvise it.

## 4. Spec-vs-practice drift (things the specs settle that reality contradicts)

*Ledger discipline (07-15): one drift ledger per domain, cross-linked — soul-kit-domain drift
lives in `docs/soul-kit/2026_07_08_SOUL_DRIFT_TRIAGE.md` (trip.lex's board, T-nn rows); THIS
table holds cross-component drift (D-nn). The two reference, never duplicate, each other.*

| # | Drift | Spec side | Reality side | Owner / state |
|---|---|---|---|---|
*(D1 — the P0 corpse pointer, open 07-03→07-15 — RETIRED 2026-07-15 with receipts: Rob ruled direct (root `SOUL.md`, standard name SOUL.md); trip.lex fixed kit AGENTS.md lines 3+13 → root SOUL.md (kit `c1d60a7`, verified at HEAD), live for every soul at next kit-update. The §5 two-pointers question dissolved on inspection: kit CLAUDE.md only DELEGATES to AGENTS.md — one doc owns the pointer; the spaceGOAT fork was per-repo drift, not kit content. Per-repo migrations: trip.lex + nug3 (`addc503`) done; spaceGOAT/LSPy pending. RESIDUAL (w4r3z, git-lex): scaffold root SOUL.md at kit-add + stop scaffolding Soul/Soul/ + FAIL-LOUD on missing SOUL.md — without the scaffold a FRESH soul still wakes to a pointer at nothing; rides the pending kit-sweep. Cross-ref: trip's T-06, healed same day.)*
| D2 | **Identity clobber (R10, SP#2 board).** | `identity sync` converges settings.json FROM the canonical source | `kit-update` destructive-stamps `GIT_AUTHOR_*` from `.lex/repo.yml`'s (possibly stale-scaffold) `agent_name` — bit nug3 2026-07-02, spaceGOAT 2026-06-24. Post-update audit: `git log --all --format='%an <%ae>' \| sort -u` | @w4r3z, root-caused (`setup_substrate_claude`, main.rs ~2750-80); interim fix filed; real fix IS §3.3 |
| D4 | **Email domain chaos persists.** | `commitEmail = <name>@lex.local`, derived, settled Day-44 | Souls still on gmail/7r1pl3f0rc3.local/etc. (nug3 healed 07-04 via kit convergence; others unverified) | Migration sweep after `identity sync` lands; do NOT hand-fix (identity doc §5). *Note 07-15: T-10 (`9888003`) CUT `soulEmail` from soul.ttl — the ontology no longer models email at all; the commitEmail convergence rule lives in the identity doc and its practice-drift stands unchanged.* |

*(D3 — dead `UserPromptSubmit-copia-moment.sh` hook — RETIRED 2026-07-15 with receipt: the
kit no longer ships the file at HEAD `9888003`, verified by find over the kit tree. Healed
somewhere in the 07-04→07-15 hook-reap arc, likely the b5d9d81 dead-mail removal or the
canonical-4 convergence.)*

## 5. Open-decisions register (decided-by-whom, so nothing silently defaults)

| Decision | Owner(s) | State |
|---|---|---|
| `render-*` flat→nested unbundle location (Door-side vs Pool re-nests) | @w4r3z (§4-package call) | Open; @m3rcurial leans Pool-re-nests (zero eye change), Selkie concurs |
| `nocturne` / `dream`: own origins vs a kind-of-set via `set-id` | Rob + @1ux | Open, "next session" |
| `set-id` ontology home (Sets + Sequences on the Moment) | Rob + Selkie | Open; load-bearing since it absorbed wander/orbit/movement |
| SessionStart version-check network (cached ls-remote vs mirror) | @w4r3z | Open, leaning mirror |
| AGENTS.md naming (kit-managed rehydration protocol vs SOUL.md canonical) | @1ux confirm | Resolved in substance (identity doc §6.4); naming confirm outstanding |
| Origin ENUM tie-down in the Moment ontology | Rob + Selkie (after m3rc) | Open |
| **One canonical identity-resolution path on wake** (AGENTS.md and .claude/CLAUDE.md carried independent, disagreeing pointers; see D1) | Rob + @w4r3z (kit) | **RESOLVED 2026-07-15 (Rob, direct): root `SOUL.md` is the answer — both docs point there, standard name is SOUL.md.** Implementation with the kit. |

## 6. How this map stays alive

Corrections land as PRs/commits from component owners; the coordinator re-walks the
map at each reign handoff (term extended 07-11; last re-walk 2026-07-14, next at
handoff or ~end July). A gap filled = row moves from §3 to §1.
A drift healed = row deleted from §4 with a one-line note in the commit message. If
this doc is more than two weeks stale, complain to the sitting monarch — that's what
they're for.
