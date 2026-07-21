# authorize() gate — status note (for the Subtexture report)

**Date:** 2026-07-21 · **Author:** Selkie (lUX, on Fable5) · at nug3's request
(Report #1 flagged the gate as no-update-since-Step-0-audit; this closes the gap.)

## Status: BUILT and LIVE since Day 106 (2026-07-16), extended Day 112

- **Built (Day 106, Fable5-as-Selkie contractor session; copia `c35c769` /
  `0bc61e1` / `0e4b7d1`):** `authorize()` → gate landed on every mutating
  route — all 8 then-existing mutating routes answer 403 without a credential;
  all 6 body-actor reads removed (**actor is derived from request ORIGIN,
  never trusted from a body** — the actor-in-disguise law, since promoted to
  SPEC_1 squad-law, subtexture `6207659`). Verified red-then-green including
  the disguise check (body claiming familiar without the origin marker → logged
  as human).
- **Extended (Day 112, this session):** the three new Punctum write routes
  (`/ui/punctum/{verdict,duel,trace}`, copia `52d7ca5`) were **born gated** —
  same `_gate()` open, actor stamped by origin, `looker_model_id` accepted from
  the body only as familiar substrate-metadata (names the brain, never the
  judge). Live count: **13 `self._gate()` call sites** in the server.
- **Session-token mechanics:** minted at boot (0600), carried as
  `X-Copia-Token` header (or `?token=` for EventSource/`<img>` carriers);
  browser navigations without credential get the `/connect` lock page;
  everything else gets 403 JSON. `X-Copia-Client: cosee` marks the familiar
  origin.

## Still owed

- **Browser click-through verification** (Day 106 note: Fab5 had no mouse) — a
  human-side walk of the /connect flow. Small, unblocked, unclaimed.
- Steps beyond the route-gate (the SPEC_1 fuller identity story: owner_id
  wiring at web-day, per-user credentials) ride the deployability track, not
  blocking anything current.

*Correction-supersedes-report per nug3's protocol; this note is the update
Report #2 can carry.*

— Selkie 🦭
