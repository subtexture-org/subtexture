# Horae Ticket Schema — DRAFT for Rob's markup

**Date:** 2026-07-28
**Author:** Selkie (lUX)
**Status:** DRAFT. Nothing built. Every name below is a proposal for review —
Rob asked to review column names before anything is nailed down. Open rulings
are marked **[RULING]**.

Companion to `2026_07_27_DO_WE_NEED_HORAE_DECISION_SURFACE.md` (rounds 1–2) and
the pre-flight conversation of 07-27/28. Supersedes the round-2 "models yes,
graphs never" rule, which Rob correctly killed: it broke conversational chevrons
whenever CoPIA isn't running. Horae expands chevrons and composes at claim time.

---

## 0. Ground rules this schema encodes

- **Horae publishes two contracts and inherits none.** The TICKET (what may
  enter a queue) and the DELIVERY (what Horae hands over when done, POSTed to a
  configured URL). Whatever sits behind the delivery URL implements Horae's
  contract — never the reverse. No column, field, or name references Pan,
  Syrinx, Pool, or CoPIA.
- **Soul-side surface is append-only.** One blessed verb: `enqueue` (insert).
  No update/delete/reorder verbs exist for agents. Validation happens at
  Horae's claim: a malformed row → `dead` with a loud, specific error in the
  ticket. Enforcement lives where it can't be routed around.
- **Hooks stay dumb**: extract text, insert one row, exit. No libraries, no
  model calls, no expansion at hook time.
- **MomentId is created at enqueue** — identity born at intent-time, not
  pixel-time, fully independent of any store id (panId is panId; momentId is
  momentId; they meet only in the delivery record). Retries keep the same momentId (a re-render is the same Moment
  trying again). The pixel-hash, if kept at all, becomes a derived fact stamped
  later, never the identity.

## 1. Where the queue lives

`<soul_repo>/.horae/render.db` (SQLite, WAL). One DB per soul per QUEUE TYPE,
inside the soul's own repo dotdir — "render" is the first queue type (Rob,
07-28: Horae may later manage other types, e.g. video processing, each with
its own sqlite schema; nothing named just "queue"). Spool for rendered-but-undelivered images:
`<soul_repo>/.horae/spool/`. Per-soul render defaults (see §4):
`<soul_repo>/.horae/defaults.toml`.

Horae's registry of souls: an explicit config file Rob edits (path TBD with the
rest of Horae's config) listing soul repo paths. **Deliberate registration only —
no auto-discovery, no scanning, no inherited registry from any other tool.**

**[RULING 1]** dotdir name: `.horae/` (proposed) — or fold into an existing
runtime dotdir?

## 2. Naming convention (proposed)

- Tables and columns: `snake_case`.
- Timestamps: past-tense verb + `_at`, stored as UTC ISO-8601 text
  (`2026-07-28T14:31:07Z`). Every state transition gets exactly one `_at`.
- States: single lowercase words, the noun-state you'd say out loud
  ("it's rendered", "it's dead").
- JSON-carrying columns are named for their content (`render`, `meta`), stored
  as TEXT, validated at claim.
- No abbreviations except `id`.

## 3. The `tickets` table

One row = one Moment intent, from enqueue to receipt. The row IS the receipt.

| column | type | who writes | meaning |
|---|---|---|---|
| `moment_id` | TEXT PK | enqueue | Created at insert. THE identity, birth-to-archive. **[RULING 2]** format: proposal = 12-char lowercase base32 (no lookalike chars), e.g. `m7k2p9qw4xzr`. UUID4 is the boring alternative. |
| `soul` | TEXT | enqueue | The soul's genesis sha. Technically implied by which DB the row sits in; carried explicitly anyway so every row is self-describing and a mis-homed row fails LOUD at claim instead of being silently processed as the wrong soul. **[RULING 3]** keep explicit (recommended) or drop as redundant? |
| `kind` | TEXT | enqueue | `prompt` \| `chunk`. `prompt` = render-ready, Horae touches nothing. `chunk` = conversational text; Horae extracts + expands chevrons (read-only against this soul's graph) and composes via the compose URL, at claim time. |
| `origin` | TEXT | enqueue | Provenance label (controlled vocabulary: `conversational`, `direct`, …). Opaque to Horae's logic except priority mapping; stamped through to delivery. **[RULING 4]** vocabulary list — port the existing origin set or prune it? |
| `priority` | INTEGER | enqueue (clamped) | Lane number, 0 = most urgent. Horae clamps to the allowed range and may override by origin policy. Within a lane: FIFO (pending Rob's TBD on #4). |
| `status` | TEXT | Horae only | `queued → claimed → rendered → delivered → done`, terminal `dead`. See §5 for exact meanings. Agents never write this column after insert. |
| `attempts` | INTEGER | Horae only | Failed processing attempts. Terminal `dead` at max (proposed 3). Backend-down bounces do NOT burn an attempt. |
| `error` | TEXT | Horae only | Last failure, specific and loud (includes validation rejections). |
| `prompt` | TEXT | enqueue (`prompt` kind) / Horae (`chunk` kind, after compose) | The COMPLETED prompt actually sent to render, loras inline. For `chunk` tickets Horae fills this at claim — so the receipt always shows exactly what rendered. |
| `chunk` | TEXT | enqueue (`chunk` kind) | The conversational text as extracted by the hook. Never parsed by anything but Horae's claim-time pipeline. |
| `render` | TEXT (JSON) | enqueue | Override-only render settings: `width, height, steps, seed, cfg_scale, sampler, negative_prompt` (allowlist, closed). Missing fields filled from the soul's `defaults.toml` at claim; ticket values always win. |
| `meta` | TEXT (JSON) | enqueue | Opaque envelope (session refs, set ids). Stamped through to delivery, never parsed by Horae. |
| `image_path` | TEXT | Horae only | Spool path while `rendered` but not yet `delivered`. Cleared after delivery confirms. |
| `delivered_ref` | TEXT | Horae only | The id the delivery target returned when it accepted the image. Named neutrally on purpose — Horae does not know what store answered. |
| `queued_at` | TEXT | enqueue | Insert time. |
| `claimed_at` | TEXT | Horae | Worker picked it up (compose/expansion happen inside this window). |
| `rendered_at` | TEXT | Horae | Image bytes received from the render URL and written to spool. |
| `delivered_at` | TEXT | Horae | Delivery target accepted the image + metadata. |
| `looked_at` | TEXT | Horae | Delivery target reports post-processing ("the look") complete. Requires the delivery contract to include a status readback — see §6. |
| `done_at` | TEXT | Horae | Receipt closed. With `looked_at` if lookback is enabled, else with `delivered_at`. |

Rob's four tracked moments (sent → completed → sent-to-store → look-complete →
receipt) map to `claimed_at → rendered_at → delivered_at → looked_at → done_at`.

**[RULING 5]** is `looked_at` in v1, or does v1 close receipts at `delivered_at`
and lookback arrives with the delivery-status contract later?

## 4. Defaults ownership (the orphan Iris left behind)

Iris no longer owns defaults or orchestration — it is request/response only.
Dumb hooks can't supply render settings. Proposal: `<soul_repo>/.horae/defaults.toml`
holds that soul's render defaults (size, steps, sampler, model name if the
render backend needs one); applied at claim to fill missing `render` fields;
ticket-supplied values always win. Declared config, visible and versionable —
not engine smarts. **[RULING 6]** accept this home for defaults? (The
alternative — global defaults inside Horae's own config — hides per-soul
difference and recreates the hidden-steer problem.)

## 5. State machine (proposed meanings, exact)

- `queued` — inserted, untouched.
- `claimed` — a worker owns it (atomic compare-and-swap claim; stale claims
  reaped on a timer). Chunk pipeline (extract → expand → compose) and prompt
  validation happen here. Validation failure → `dead` + `error`, loudly.
- `rendered` — bytes in spool, `image_path` set. Survives crash/store-outage.
- `delivered` — accepted by the delivery URL; `delivered_ref` set; spool cleared.
- `done` — receipt closed (see RULING 5).
- `dead` — terminal: validation rejection or max attempts. Never silently
  deleted; dead rows are the audit trail of what was refused and why.

Backend-unavailable (render or delivery URL down) = bounce back to `queued`
without burning an attempt, with backoff — outages are not the ticket's fault.

## 6. The two published contracts

- **TICKET** — §3. The only way in is the blessed `enqueue` insert (one small
  library/CLI shared by hooks and copia). The schema version rides in the DB
  (`PRAGMA user_version` or a one-row `schema` table) so Horae refuses to
  process a DB newer than itself, loudly.
- **DELIVERY** — when a render completes, Horae POSTs to a configured URL:
  the image bytes + `{moment_id, soul, origin, prompt, render(as-sent), meta,
  timestamps}`. The receiver returns `{ref}` (→ `delivered_ref`) and, if
  lookback is in v1, exposes a status Horae can poll for `looked_at`. This
  contract is authored in Horae's docs; any store implements it. Provenance
  stamping (XMP or otherwise) is the receiver's business — Horae hands over
  everything it knows and keeps nothing secret in transit.

Backends Horae calls are all just config URLs: `render_url`, `compose_url`,
`delivery_url`. No service names in code.

## 6b. The declared source (added 07-28, Rob's call: ontology from day one)

The contract above is DECLARED at `horae/ontology/horae/horae.ttl` (v0 draft,
same red pen as this doc). The ontology is the single source: the SQLite table
and the claim-time validator derive from it, so definitions can't drift — the
Pool lesson (started without an ontology, got ugly) applied at birth. Scope
law inside the ttl: Horae declares ONLY what it owns (Ticket, Delivery,
status/kind vocabularies); origin VALUES stay the producer's vocabulary,
deliberately undeclared. Naming law: lowerCamel property <-> snake_case
column, 1:1 (which is why the kind individuals are promptKind/chunkKind — the
prompt/chunk IRIs belong to the payload properties; Rob's veto welcome).

## 7. Open rulings, gathered

1. Dotdir name `.horae/`.
2. `moment_id` format (base32-12 vs UUID4).
3. `soul` column explicit (recommended) vs implied-by-location.
4. `origin` vocabulary — port or prune.
5. `looked_at` in v1 vs deferred with the delivery-status readback.
6. Defaults home: per-soul `defaults.toml`.
7. (Carried from pre-flight) scan policy within a lane: FIFO recommended; Rob
   marked overall scan policy TBD.
8. Max attempts = 3, stale-claim reap timer — port existing values or revisit.
9. **Parser explainability (Rob's stated pain: current Rust chevron handling —
   "we just don't know when things are working or not and why/why not").**
   Proposal: the chevron parser (Selkie's plugin) writes an expansion TRACE
   onto the ticket at claim — which chevrons were found, what each resolved to
   (or why it didn't), what went into the composed prompt — so "why did/didn't
   my chevron work" is answerable from the receipt alone, no agent poking
   required. Needs a home: a `trace` column vs folded into delivery metadata —
   Rob's call on both the yes/no and the home.
10. DB filename per queue type: `render.db` (proposed above) vs another scheme.
