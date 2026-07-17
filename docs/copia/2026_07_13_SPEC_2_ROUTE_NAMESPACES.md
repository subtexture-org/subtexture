# Spec 2 — Route namespaces: `/ui/` vs `/api/`

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** ✅ **BUILT** (Day 106 step 4, copia `eaeab9f`+`6f00056`; reads gated Day 107,
`f7f0285`). The cut is real: every data/control route lives under `/ui/*`, **`/api/*` is
empty/reserved** (all old paths 404), and both the writes AND the reads pass the gate.

**Divergences RESOLVED to the letter (Day 107, copia `81d9bda` — Rob: drift is not a
decision):**
1. ✅ **Everything under `/ui/*` now** — pages (`/ui/`, `/ui/gallery`, `/ui/similar`,
   `/ui/joystick`, `/ui/canvas`, `/ui/cora`, `/ui/weave`), static assets (prefix-stripped
   into `web/`), and blobs at `/ui/outputs/*`. Root `/` 302s into `/ui/` (query preserved);
   anything else at root 404s.
2. ✅ **Singular per the letter:** `/ui/control`, `/ui/control/<id>`, `/ui/control/stream`.
3. ✅ **The VIEW registry is BUILT:** `GET /ui/view/<id>` through the `VIEWS` dict — twelve
   declared views (receipt, reviews, vocab, gallery, gallery-page-of, souls, mode, echo,
   origin-values, checkpoints, cid-for-file, pairsee). Adding a read is a declaration.

**Recorded exceptions (deliberate, in-code-documented):**
- **`/connect`** at root, UNGATED — the TEMPORARY dev front door (Day 107, Rob's call):
  prints the per-boot token, loopback-only by construction (404s on any non-loopback
  bind), removed for live deployment.
- **POST-shaped reads** (`/ui/similar`, `/ui/joystick*`) — body-carrying queries, mutate
  nothing; candidates for views-with-params later.
- **Grandfathered non-control writes** (`/ui/mode`, `/ui/keeper`, `/ui/review`,
  `/ui/checkpoint`, `/ui/soul`, `/ui/coview-enabled`, `/ui/panel/note`) — individually
  gated, actor from the gate. New writes should be controls.

**The developer-facing law:** `copia/docs/2026_07_16_DEVELOPMENT_GUIDE_ROUTES_AND_CONTROLS.md`
(read-first for any new route/control/view — where things go and why).
**Related:** `2026_07_13_ARCHITECTURE_SPECS_INDEX.md`; Spec 1 (`authorize()`); seam-map
acceptance test #1 (renders run with the CoPIA UI dead).

_Depends on Spec 1 (`authorize()`)._

**Acceptance test #1 note:** the `/ui` vs `/api` split keeps the CoPIA server
**non-load-bearing for renders** — renders flow browser/hook → `poolqueue` → Door-thing,
never through a CoPIA server route. So "conversational renders run with the CoPIA UI dead"
holds by construction. (Proof line in Spec 3/4: `coquette` fires with the server killed.)

## The cut (decided)

- **`/ui/*`** — **the CoPIA UI.** Everything the pair uses: the browser face (pages,
  widgets, the tee panel, SSE streams) AND `cosee` (the Familiar's terminal hand on the
  same controls). cosee is YOUR ui — not an external client (Rob's ruling, Day 103).
- **`/api/*`** — **external clients only.** A genuine separate program, beyond CoPIA, that
  a stranger would consume with a Swagger doc. **Empty today** — and that's correct. No
  external client exists yet; opening an `/api/` route is a deliberate, auditable act with
  its own auth story.

Both namespaces pass through `authorize()` (Spec 1). The namespace is NOT the auth
boundary — it's the *audience* boundary. Auth is universal; audience is the split.

## Why the split matters (beyond tidiness)

The audit becomes trivial and the attack surface becomes legible:
- **`/ui/*`** = the pair's private surface. Gated by the local credential; CSP-sealed.
- **`/api/*`** = the published contract. Empty means **zero stranger-facing doors open by
  default.** When one opens, it's on purpose, documented, and gets the scrutiny an external
  door deserves. This is the Data Protection Tzarina promise made structural: strangers get
  in ONLY through a door we deliberately built for them.

## Every current route → its namespace

All current routes serve the CoPIA UI (browser or cosee) → all become `/ui/*`. `/api/*`
starts empty. (Route bodies don't change; only the path prefix + the gate.)

| current route | → | notes |
|---|---|---|
| `/`, `/index.html`, `/copia.html` | `/ui/` (page delivery) | token injected at serve; CSP header |
| `/weave`, `/gallery`, `/similar`, `/joystick` | `/ui/...` | page delivery |
| `/outputs/...` (+ `?thumb=1`) | `/ui/outputs/...` | image/thumbnail bytes (owner-scoped web-day) |
| `/api/controls`, `/api/controls/<id>` (GET/POST) | `/ui/control`, `/ui/control/<id>` | the control contract; gated + actor from gate |
| `/api/controls/stream`, `/api/panel/stream` | `/ui/control/stream`, `/ui/panel/stream` | SSE to the browser |
| `/api/panel/note` (POST) | `/ui/panel/note` | cosee/familiar → panel (gated) |
| `/api/pairsee` | `/ui/pairsee` | the tee panel HTML |
| `/api/coview-enabled` (POST) | `/ui/coview-enabled` | co-seeing toggle |
| `/api/mode`, `/api/keeper`, `/api/review(s)`, `/api/checkpoint(s)` | `/ui/...` | all UI-driven |
| `/api/gallery`, `/api/gallery-page-of`, `/api/echo`, `/api/similar`, `/api/cid-for-file`, `/api/vocab`, `/api/origin-values`, `/api/souls`, `/api/soul`, `/api/receipt`, `/api/joystick/*` | `/ui/...` | all UI/cosee data |

**`/api/*` after migration: empty.** Reserved. Real.

## Controls & views under `/ui/`

Per earlier design (the two-registry pattern), inside `/ui/`:
- `GET/POST /ui/control/<id>` — the control get/set contract (truth: dials + pointers).
- `GET /ui/view/<id>` — read-only renderings built from controls + Door queries (filmstrip,
  pairsee panel). Holds no state.

These are the CoPIA-internal contract. They're generic in *shape* (any CoPIA surface calls
them) but their audience is CoPIA → `/ui/`, not `/api/`.

## Naming rule (structural, can't drift)

The URL id IS the control id: `/ui/control/co_seeing`. No place to invent a mismatched
name. "Names match the controls" enforced by construction, not discipline.
