# CoPIA architecture — the one-build-for-web-day specs (INDEX)

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** ✅ BUILT (Day 105–107) — SPEC_1/2/3/4 landed and verified (SPEC_2 with recorded letter-divergences); SPEC_5 (Punctum data) remains DRAFT/forward-design
**Related:** builds on `../2026_07_13_SUBTEXTURE_SEAM_MAP.md` (boundary-identity principle;
acceptance tests #1, #6) and `../2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md` (prefs off the
graph interface → Punctum's designated SQLite slot; Door → "Door-thing"). First
app-namespaced subseries in the corpus (per the Day-98 cleave: app-specific material in an
app namespace, still in the shared repo).

---

_Rob's mandate: **ONE plan, not build-and-rebuild-and-rebuild.** We build for web-day from
the start. We do NOT build the web infrastructure (no user store, no login flow, no TLS
termination) — we build the **seams** for it, wired through everywhere, plugged with a
constant today. Web-day fills the holes; it does not re-thread the system. "Broke and
breaks-everywhere" is the failure we're structurally preventing: a fundable product is one
where localhost → cloud is **configuration + filling known holes**, never a rewrite._

## The single principle (every spec inherits this)

> **The account is a hole with a known shape, wired through the entire system, plugged with a
> constant (`owner_id = "local"`, `actor` from a local gate) today. Web-day fills the hole
> with real auth + real accounts. No function signature changes. No new threading. The
> laptop build and the web build are the SAME CODE — the difference is configuration (bind
> address, cert, how the gate resolves identity) and whether the account-hole is filled by a
> constant or a lookup.**

The test applied to every decision: **when web-day comes, does this get SWAPPED (good seam)
or REWRITTEN (we failed)?** Everything below is designed to be swapped.

**This principle IS seam-map acceptance test #6** ("same code, three deployments: GPU-poor
user points at hosted perception/render with config") applied to CoPIA's own surface.

## The six docs

1. **[`SPEC_1_IDENTITY_AND_AUTH`](2026_07_13_SPEC_1_IDENTITY_AND_AUTH.md)** — one `authorize() → Identity(owner_id, actor)` gate every
   write passes through; returns identity, never trusts a claimed actor. CoPIA's write-path
   instance of the **boundary-identity principle** (server-minted + validated, never
   carried/asserted). Local token now, session-lookup web-day = swap the gate body only.
2. **[`SPEC_2_ROUTE_NAMESPACES`](2026_07_13_SPEC_2_ROUTE_NAMESPACES.md)** — `/ui/*` (browser + cosee = all CoPIA) vs `/api/*`
   (external clients — empty today, reserved and real). Every route classified.
3. **[`SPEC_3_REPO_STRUCTURE`](2026_07_13_SPEC_3_REPO_STRUCTURE.md)** — `server/` (needs the server running) vs `lib/` (standalone
   Door-thing/store clients) vs `web/` (static UI), with a `lib/ ↛ server/` import guard.
4. **[`SPEC_4_DEPLOYMENT_AND_DATA`](2026_07_13_SPEC_4_DEPLOYMENT_AND_DATA.md)** — bind/cert/host in machine config; `owner_id` in the
   store from row one; **the implementation plan + deployment plan**.
5. **[`SPEC_5_PUNCTUM_DATA`](2026_07_13_SPEC_5_PUNCTUM_DATA.md) (DRAFT/THINKING)** — CoPIA's preference/review/affect data: shape,
   quantity, storage, and how it reads soul/weave/pool through the shared query surface. The
   designated CoPIA-SQLite slot per the decomposition doc.

(SPEC_1..4 are numbered; Punctum is SPEC_5, marked DRAFT.)

## Seam-map acceptance tests these specs make pass

- **Test #1** — "conversational renders run with the CoPIA UI dead." The client/server split
  keeps the CoPIA server **non-load-bearing for renders**: renders flow browser/hook →
  `poolqueue` → Door-thing, never through the CoPIA server. **Proof:** `coquette --dry-run`
  fires with the CoPIA server process killed (needs only the Door). Verified line lands in
  SPEC_3/SPEC_4.
- **Test #6** — "same code, three deployments." The one-build principle above.

## What we BUILD now vs. what the seam DEFERS

| concern | built NOW | seam defers to web-day (fill the hole) |
|---|---|---|
| identity | `authorize()` gate, returns owner/actor; local gate → `"local"` | replace gate body with session/account lookup |
| accounts | `owner_id` column in DB, every row/query carries it (= `"local"`) | insert real account rows; owner_id varies |
| transport | bind from config (`127.0.0.1`) + CSP seal | flip bind + terminate TLS (cert in config) |
| Pool access | Door-thing serves results, CoPIA never opens Pool files | point Door-thing at remote/cloud storage — CoPIA unchanged |
| routes | `/ui` vs `/api` split, all through `authorize()` | open `/api` to a real external client |

**Nothing in the left column gets torn out to reach the right column.** That is the design.
