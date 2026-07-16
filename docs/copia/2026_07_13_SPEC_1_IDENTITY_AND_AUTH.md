# Spec 1 — Identity & Auth: the one gate

**Date:** 2026-07-13
**Author:** lUX (with Rob)
**Status:** ✅ **BUILT — local gate complete (Day 105–107).**

**Done (Day 105–106):** the write gate — `gate_userid_actor()` + `UserIdActor`, per-boot
0600 token, all 8 mutating routes gated, request-body actor claims deleted (actor by
entry surface), token injected into served pages + carried by cosee. copia `c35c769`
`0bc61e1` `0e4b7d1` `e5a0cf7`, verified red-then-green (curl + playwright).

**Done (Day 107, copia `f7f0285`) — the close-out:**
1. **Private READS gated.** One hoisted gate ahead of all `/ui/*` GETs (JSON reads +
   both SSE streams) and one ahead of the `do_POST` ladder (covers the POST-shaped
   reads `/ui/similar` + `/ui/joystick*`), plus the `/outputs/*` render blobs.
   Structural: a future `/ui/` route is gated by construction.
2. **SSE streams gated.** Mechanism went one better than the query-param plan: the
   page serve sets a `copia_session` cookie (HttpOnly, SameSite=Lax), and browsers
   carry cookies on EventSource *and* `<img>` automatically — zero client edits, no
   token threaded through stream URLs or image srcs. (`?token=` IS also accepted —
   it's the per-boot front-door URL printed at boot, and the EventSource-capable
   fallback.) This is the web-day cookie shape landed early; the web-day swap is now
   *only* "token value → session lookup" inside the gate.
3. **The PAGES gated** (found during close-out): the served page carries the injected
   token, so an ungated page serve handed the credential to any local process — the
   leak that made the write gate a fence with an open door. Pages now gate in
   `_send_file` (the ONE html-serving path); first visit uses the `?token=` URL
   printed at boot (the Jupyter model), the cookie covers everything after.
   Raw-static fallthrough serves NO token (verified), so no bypass.
4. Web-day session swap (gate body: token → session lookup) — still deferred by design.

Verified red-then-green (Day 107): 16-route curl battery (403 naked / forged token /
forged cookie; 200 by header, query, and cookie), playwright click-through (plain visit
403s in-browser; tokened load zero pageerror/console/4xx; co-seeing toggle flip+revert;
cookie-only /gallery nav, 120/120 thumbs decoded), cosee set logs `actor=familiar`.
**Related:** `2026_07_13_ARCHITECTURE_SPECS_INDEX.md`; the **boundary-identity principle**
(`../2026_07_13_SUBTEXTURE_SEAM_MAP.md` § "The boundary-identity principle", W4R3Z 07-13,
squad rule).

_The chokepoint that makes web-day a swap._

## This is CoPIA's instance of the boundary-identity principle

The seam map's squad rule (W4R3Z, 07-13, § "The boundary-identity principle"): **"identity
crossing any boundary must be server-minted + validated, never a carried/asserted claim."** It has instances across the
stack — the queue emits work against a **minted, carried identity** (soul-anchor + ticket,
never a synchronous return-value cid); the Door-thing derives its routing key from the
connection. **This gate is the fourth instance: CoPIA's write path.** `authorize()`
server-mints/validates the identity and *returns* it; a route never trusts an actor the
caller asserted. Web-day's session-lookup is the same principle (server-derived identity
from an authenticated session) — which is why it's a swap, not a divergence. Keep these four
instances ONE rule; cite the seam map, don't re-derive.

### Squad-law corollary: the actor-in-disguise rule (Day 105, survived the build)

*Any request-body field that decides WHOSE action this is — `actor` / `role` /
`touched_by` / `source` / `reviewer`, or any future alias — is an actor claim, and it
belongs to the gate.* Match the PATTERN, not the field name. Review's `role`
(Human|Familiar) is the exemplar: it doesn't *look* like an actor field, but it decides
whose preference gets stamped on the render — so the gate owns it. The test for a new
route: "does this field attribute the action to a hand?" — if yes, it comes from the
returned `Identity`, never from the request body. ("Request body" said in full, Rob's
call: the JSON payload a client POSTs — never to be confused with anything else the
word "body" might name.) Promoted to squad-law after the Day-105 gate build, where the rule held
with zero call-site friction (all six body-actor reads, including the disguised `role`,
replaced cleanly by `Identity.actor`). This is the boundary-identity principle's
field-level corollary: a carried claim is a carried claim no matter what column it hides in.

## The problem

The server opens a localhost port. No auth. Any local process can POST to any route and
drive the pair's private surface. And routes today read their own body and act — there is
NO single place that decides "is this caller allowed, and who are they."

## The design: one `authorize()`, called by every mutating request

```
authorize(request) -> Identity          # or raises Unauthorized -> 403
```

- **Every mutating route calls it FIRST.** Reads and static may skip it (see below); every
  write goes through it. There is exactly ONE place in the codebase that decides identity.
- **It RETURNS the identity.** Routes never read a self-reported `actor` from the body.
  The identity is what the gate says it is, not what the caller claims.

```python
@dataclass(frozen=True)
class Identity:
    owner_id: str      # WHICH account owns this data. today always "local".
    actor: str         # WHICH HAND within the pair: "human" | "familiar".
```

Two fields, two different jobs — do not conflate them:
- **`owner_id`** = *whose crucible* (the account boundary; the multi-tenant seam).
- **`actor`** = *which hand* (human vs familiar; the co-steering taxonomy we already have).

A route uses them distinctly: `owner_id` scopes the data it may touch; `actor` is passed
to `control.set(value, actor)` for the co-steer logic.

## Today's gate body (local) vs. web-day's gate body (accounts)

**The ONLY thing that changes web-day is the inside of `authorize()`. Zero call sites move.**

```python
# TODAY — local gate. one account, one machine.
def authorize(request) -> Identity:
    if not _valid_local_credential(request):     # the local mechanism (see below)
        raise Unauthorized()
    actor = _actor_from_request(request)          # "human" (browser/cosee) | "familiar"
    return Identity(owner_id="local", actor=actor)

# WEB-DAY — same signature, same callers. body swapped.
def authorize(request) -> Identity:
    session = _session_store.lookup(request.cookies.get("sid"))
    if not session:
        raise Unauthorized()
    return Identity(owner_id=session.account_id, actor=session.actor)
```

Every route is untouched across that swap. That is the seam.

## The local credential mechanism (what we build now)

The local gate needs *some* credential so a stray process is rejected. The mechanism is an
implementation detail BEHIND `authorize()` — swappable without touching routes. We build
the simplest sufficient one now, knowing the gate abstracts it:

- **A per-boot session token.** Server mints a random token at startup, writes it to
  `~/.config/copia/session_token` (mode 0600, user-only). The served page carries it
  (injected into `copia.html` at serve time). `cosee` reads it from the file. A request
  without the valid token → `authorize()` raises → 403.
- Why sufficient: the threat is "another local process." A 0600 file is unreadable by
  another OS user; a process running AS you could read it, but it can already act as you.
  Matches the threat exactly (the Jupyter model).
- Why non-foreclosing: token-check lives INSIDE `authorize()`. Web-day replaces it with a
  session lookup. The token is not threaded through routes, so nothing unwinds.

## `actor` — how the gate knows which hand (Rob's ruling, Day 103)

The mapping is **by ORIGIN SURFACE**, symmetric:
- **UI-originated actions → `human`.** The browser is the human at the screen.
- **cosee-originated actions → `familiar`.** cosee is the Familiar's hand. (The control
  API can change the UI, symmetric with human actions changing what cosee sees — both hands
  drive the same shared surface, each attributed to its origin.)

**Mechanism — resolved by ENTRY PATH, not a body claim.** `authorize()` knows which surface
a request came from and stamps the actor accordingly. Concretely, each surface carries a
distinguishable credential/marker resolved inside the gate:

```python
def _actor_from_request(request) -> str:
    # by origin surface — NOT a self-reported body field.
    if _is_cosee(request):      return "familiar"   # the Familiar's CLI hand
    return "human"                                    # the browser / UI
```

Today `_is_cosee` is a simple marker (cosee sends a header/path the browser doesn't). This
is a **trust arrangement**, and that's honest and fine at N=1: the Familiar runs in the
user's own OS context, so "this is the familiar hand" is a trusted local fact, not a
spoofable claim from a stranger. cosee respecting intent is a trust property, not a security
boundary — and that's the correct posture for the local crucible.

**The cloud seam (Rob's insight):** today we assume the AI runs *in the user's context*.
Web-day, the AI may be a **separate authenticated principal** (its own session/credential,
not the user's process). So `actor` graduates from "trusted local marker" to "an identity
attribute of the authenticated session" — the same swap as everything else: the gate reads
it from the session instead of the entry-path marker. **Wire the `actor` field NOW,
populate by entry-path NOW, harden to a real principal web-day.** No call site changes.

(Hardening option, deferred: browser calls could carry their own signed marker so
UI-vs-cosee is cryptographic, not by-convention. Not needed at N=1; noted as the tightening
lever if the trust arrangement ever needs teeth before cloud.)

(Note: this replaces today's pattern where the body carries `actor:"human"` as a plain
claim. That claim is not auth and must stop being trusted once the gate lands — the gate
DECIDES the actor by origin, and web-day by session.)

## SSE / streams through the gate (the EventSource gotcha)

`/ui/control/stream` and `/ui/panel/stream` are long-lived EventSource connections, and
**browsers cannot set request headers on EventSource.** So the token can't ride a header
for streams. The mechanism, and its clean web-day swap:

- **Today (local):** the stream URL carries the token as a query param —
  `/ui/control/stream?token=<tok>`. `authorize()` reads the token from the query for stream
  routes, from the header/marker for others. Safe on loopback.
- **Web-day:** the browser sends its **session cookie** — and cookies DO ride EventSource
  automatically. So the stream authenticates by cookie exactly like every other request; the
  query-param token disappears. `authorize()` reads the cookie. Same seam: swap the body.

This is NOT OAuth. OAuth (or any account login) is the web-day mechanism that *establishes
the session* in the first place — it fills the `authorize()` account-lookup hole. The
SSE-token here is the separate, smaller local-transport detail, and it too swaps cleanly
(query-token → cookie) without touching stream route logic.

## What passes through the gate

| request kind | through `authorize()`? | why |
|---|---|---|
| mutating (`POST` a control, note, review, keeper, mode) | **YES** | writes must be gated + attributed |
| reads that expose private data (controls, gallery, pairsee panel, echo) | **YES** (returns identity, scopes by owner_id) | reads leak the crucible too |
| static UI assets (pages, css, js, thumbnails) | token-gated at the page level; per-asset gate optional | serving the app; the page carries the token |

The rule: **anything that touches or reveals owner-scoped data resolves an Identity first,
and scopes by `owner_id`.** That is the multi-tenant seam even at N=1.

## The seam summary (swap, not rewrite)

- `authorize()` — one function, one job, returns `Identity`. **Web-day: swap its body.**
- `owner_id` threaded into every data touch (Spec 4's DB column). **Web-day: it varies.**
- `actor` decided by the gate, never trusted from the body. **Web-day: from the session.**
- local token lives inside the gate. **Web-day: replaced by session lookup.**

No route signature changes between laptop and cloud. That is the one build.
