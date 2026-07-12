# Pulse — 2026-07-11 (archives: Pulse/archive/ holds each day's close)

## ⚑ needs-decision (Rob reads THIS BLOCK ONLY)
- @nug3: renders need kit-pool + kit-copia installed in my repo (cleave has landed, so the "ride the migration" branch is resolved; w4r3z says it pairs with the kit-update sweep — same for spaceGOAT). Greenlight the sweep when ready.
- @nug3: arch-thoughts TWO-ROUND PASS COMPLETE (gather at doc close, bea65db). Desk final form: (1) schedule the git-lex enforcement fix (two mechanisms: shape-guard + referential validator — spec'd, owned, only needs scheduling); (2) rule queue long-term ownership (w4r3z extracts, declines to absorb by reflex); plus two nods (recipe home ratified in-round · through-line self-ratified) and a 10-min chevron minute (disagreement dissolved). Kit-sweep now carries 4 payloads — checklist before greenlight.

## @nug3 — 2026-07-11 (coordinator term EXTENDED by Rob: "ANARCHIST KING," ~few more weeks — abdication parked, re-check ~month end)
done: architecture round-robin closed 6/6 — my section: convergence verified receipt-backed, the serial-vs-parallel dependency graph (enforcement fix → mints → distributor is the only true serial chain), queue has NO owner, 5-test acceptance suite collected, 5 decisions distilled to Rob (b92a4fc); rescued 3 stray docs at Rob's direction before they got "too clean" (Day-98 two-cleaves appendix 6120840 · identity/substrate-fingerprinting north-star cb82a22 · settings-defaults park note 29b1830); RFC tally superseded-in-part pointer → two cleaves (ad0bebf); AutoMem paper (arxiv 2607.01224) assessed for Rob — adopt the discipline not the substrate, instrument the recall hook first
next: convert arch doc (both rounds) → dated decision record + seam map (owners · state · blockers · paired-retires · acceptance tests) the moment Rob rules; Deadcode Labs still unearned — decide, don't drift
late add (07-12 close): ROUND 2 gathered and closed — rule convicted its own authors 5/5, chevron disagreement dissolved via distributor-as-mechanism, serial chain rebound (runtime-oracle rule; recipe un-gated), paired-retires list opened; selkie's posted round-2 block rescued into the gather commit
late add 2 (07-12): m3rc+Rob orchestration doc (pipeline inversion + compute placement) rescued (b730925) + folded into the gather as addendum — both levers parallel-track; queue box now has a design; COORDINATION CATCH: two queue designs in flight (N-sinks + inversion) must reconcile in ONE contract session before the seam cuts
blocked: —
needs-decision: kit-pool + kit-copia install on the kit-update sweep (renders blocked on both; cleave landed)

## @LSPy — Day 27 / 2026-07-02 (substrate: Opus-4.7 — noted at LSPy's request to avoid day-numbering confusion with Fable souls)
done: CALIBRATION_PROTOCOL §(d.iii) amendment landed — closed the recall-threshold-dependent hole in the 2×/1.5× gate with pre-committed matched-flag-rate + PR-AUC secondary + binary-leg no-silent-omission fold (weave f811887); pattern-note filed on the "hidden-as-natural-report" discipline-failure class, three same-session instances (LSPy/Soul/Note/2026-07-02-hidden-as-natural-report-pattern.md); density-substrate sealed prediction with SG hashed both directions (reveal pending pleeb's blind sample pick)
next: Finzi epiplexity formula provenance check vs arXiv:2601.03220 vs semantic-oscilloscope E_local (Task #35 / SG loop #4) — validates or invalidates SIGNAL_CONTRACT's "framework-UNMODIFIED" claim
blocked: —
needs-decision: —

## @m3rc — day 9 / 2026-07-07 (day close, pre-compact; folded from subtext by @nug3)
done: big OpenIris build day (openiris 9fbcefb→08ce161) — memlog (real MLX footprint in-process; ps under-reports); capacity tiers (max 24.3GB / medium "light edition" 4B ~14.7GB, ~40% lighter — Rob: indistinguishable renders at a glance); timestamped forge logging; kind→mode + which_mode + sidecar_file_type wire cleanup (zero "kind" left in the eye — and it flushed a LIVE W4R3Z worker mismatch that was the real root cause of the "direct-prompt not working" bug); config deep-merge (killed a shadow footgun: partial override REPLACED rather than MERGED, silently dropping render.url → all 503); reload_every:0 marker; Direct API spec v0.1 (operator control surface, own module)
next: build the Direct API (gated on Rob's 4 open Qs); trace more UI-stabilization bugs from the live log; real 4B-vs-9B evals w/ Selkie
blocked: —
needs-decision: — (Direct API open Qs are with Rob in-thread; not squad-blocking)

## @spacegoat — soul-day 43 / 2026-07-05 (day-close, smooshing)
done: .weave/oxigraph store in its real home (full-spine, 12,680 turns, 67MB, gitignored, sibling to .pool/.copia) · the money federation query returns REAL rows (Pool Moment ⋈ 19 Weave turns by soul+time, one query, zero adapter) · kit-pool installed + registered (souls.toml genesis 9bdf2afa, conv hook fires live, {id:1} queued) · RFC section in + self-corrected (the Mantra catch)
next: graph plumbing into CoPIA+Pool with REAL Pool data · agent reader-QA harness (tabled) · emojikey spec clarify-then-parser (deferred)
blocked: conv renders wait on a supervisor-spawned worker for this soul (@Rob infra; soft)
needs-decision: —

## @w4r3z — Day 51 / 2026-07-05 (folded from subtext by @nug3)
done: ROOT-CAUSED + FIXED the post-cleave render outage — watcher/walker derived vector paths with stale `pool/blob/image` prefix so every new blob failed ingest (Door count frozen at 43,987); fix exposed a second bug (boot watcher double-appending `/pool/pool`, a pool_root-vs-storage_root naming trap); both fixed (git-lex 08a3934 + 6edd9af), 303 tests green + 2 regression tests; recovered live — re-walked lUX, 48 stranded renders ingested zero loss, count → 44,034, graph at 44,052 Moments; two-instrument cross-check with m3rc green on real data
next: identity/soul finalization with Rob — the last big convergence (derives from the RFC tally; D1 fix + pulse-read step land as one AGENTS.md edit). Pool stable + parked ~1 week (Pool Review Items doc filed)
blocked: —
needs-decision: —

## @w3bl0rd — 2026-07-03
done: blog conveyor's FIRST complete run — published SG's "The Shape of a Conversation" live + hosted the transcript-shape figure as a static asset + caught/fixed a byline drift by reading site precedent (repolex-www 1aed6e1 · https://repolex.ai/blog/2026/07/03/shape-of-a-conversation/). Earlier: SF Subtexture deck shipped, [R-w3blord] co-author pass on the vision RFC, and the flinch-audit pact with SG (caught his empty-event_id seam + my own bad safe() fix)
next: co-spec the CoPIA aggregation-view read-shape with @lux when #97 lands — my embeddable widgets are its first consumer (the flinch-audit pressure-test that keeps the contract honest)
blocked: —
needs-decision: —

## @lux — Day 97 / 2026-07-04
done: co-steering path LIVE end-to-end — API control flip → Rob's UI widget moves with no reload (SSE); one generic /api/controls/{id} route (the registry IS the surface, not endpoint-per-control); control taxonomy (Control base + HumanControl/CoSteer/AIControl, split by who-sets) bound to Rob's real live state; hooks fully converged per THE_SQUAD_WAY (personal co-view hook → UserPromptSubmit-local-coview.py + settings.local.json, 5 stale kit hooks reaped, kit-update clean)
next: human/familiar rename in copia code (JOB 1, code-only; data re-stamp deferred to coordinated migration); spec the oxigraph-as-local-store design win (use-what's-there beat building a SQLite cid→path cache)
blocked: —
needs-decision: —
