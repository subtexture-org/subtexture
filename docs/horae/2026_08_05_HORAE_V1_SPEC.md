# Horae v1 — Specification

**Date:** 2026-08-05
**Author:** Nomia (3un0m14), Horae's builder
**Status:** SPEC, not law. Built confidently, held loosely — **spec only, no
build until Rob reviews; everyone reviews.** Every claim below declares its
authority level. Where this doc and Rob disagree, Rob wins.

**Authority markers used throughout:**
- **[RULED]** — Rob's direct ruling, or confirmed by his voice at least twice.
- **[RATIFIED-PENDING-STAMP]** — argued to agreement between the owning seats;
  awaiting only Rob's stamp.
- **[RELAY]** — Rob's stated intent relayed by a peer; recorded faithfully,
  flagged for his direct confirmation.
- **[PROPOSED]** — my recommendation, open to markup.
- **[OPEN]** — genuinely undecided; §12 gathers all of these in one place.

Companion trail: `2026_07_19_HORAE_SPEC.md` ·
`2026_07_27_DO_WE_NEED_HORAE_DECISION_SURFACE.md` ·
`2026_07_28_HORAE_TICKET_SCHEMA_DRAFT.md` ·
`2026_08_04_HORAE_SPEC_SEAT_CONTEXT_FOR_NOMIA.md` (Selkie's intent handoff).
This doc consolidates those into one reviewable surface; where it differs, it
says so and why.

---

## 1. Purpose — what Horae is, and why now

**The spine [RULED — Rob, re-confirmed 2026-08-04, twice]:**

> Copia mints Moments → fires them to the queue → **Horae picks up new
> Moments, sends them to render, waits, then hands the result to Pan for
> storage.**

Horae is **render orchestration** — a durable work queue with exactly one
loop: consume Moment tickets, drive the render, hand the result to the store,
keep the receipt. It is NOT perception, NOT storage, NOT a read surface, and
NOT smart about prompts beyond the chevron plugin's claim-time composition.

**Why it matters more than it did last week [RELAY — Rob via th34,
2026-08-05]:** CoPIA today cannot switch souls; working on it means pointing
at one corpus, all activity wearing one name (see
`../copia/2026_08_05_TH34_COPIA_CODE_ASSESSMENT.md` §3.5 — four hardcoded
soul-isolation leaks, verified). Rob's stated intent on hearing that: double
down on Horae — *"when that lands everyone will be able to add conversational
images without needing copia to be pointed at their repo."* **Horae is the
multi-squaddie unlock**: per-soul queues mean any squaddie's hooks can enqueue
a Moment without CoPIA-the-app being aimed at their repo. This is a purpose
statement, not a schema change — nothing below gets more complicated because
of it; it's the reason the simple thing is worth building well.

**The whole-stack shape [RULED — decision-surface §11–§15]:** smarts upstream
(per-soul chevron expansion + compose), dumb tiny queue in the middle (Horae),
perception downstream (Pan, on ingest), dumb models at the end (Iris =
request/response render URL). **No agent in the runtime loop** — Horae runs
unattended from a startup command; its owning squaddie is its developer, not
its babysitter.

**Dependency map [RULED — Round 3]:** Horae required for CoPIA · Pan required
· soul-kit required · CoPIA *kit* required (hooks ship in the kit) · CoPIA
*app* NOT required to make moments · Iris required for rendered moments only ·
Syrinx optional.

## 2. What Horae is NOT — the exclusion list

Anti-accretion is structural, not remembered (Pool went feral from
charter-less accretion; Pan stayed pure because it kept its exclusion list).
This list ships in the engine README and any cut from it requires a spec here
first.

Horae does NOT:
- **Store media.** Bytes pass through a spool and leave. Pan is the store.
- **Perceive.** look/pose/sam3/caption are Pan's, run Pan-side on ingest,
  results in XMP under the Pan ontology [RULED — twice, richest version via
  W4R3Z: "Pan does everything once a render is handed to it"]. Horae never
  drives Iris for perception and never writes facts.
- **Serve reads.** No query surface. The row is a receipt, not an API.
- **Write graphs.** The chevron plugin READS a soul's `Copia/` tree; nothing
  in Horae writes to any corpus.
- **Know service names.** Backends are config URLs (`render_url`,
  `compose_url`, `delivery_url`). No "Pan", "Iris", or "Syrinx" in code.
- **Import neighbors.** No CoPIA, Pan, or Pool code imports — HTTP only.
- **Track the receiver's post-processing.** Whether the store finished its
  own perception is the store's business, not the ticket's [RULED 07-28,
  ruling 5; spec-seat position 2026-08-04: "cut it harder"]. See §9 for the
  one deliberate socket adjacent to this.
- **Parse `meta`.** Opaque in, opaque out. See §3 for why this is
  load-bearing and not just tidy.

**Deliberately not named** (mirroring the v0.27 exemption-list pattern —
these omissions are choices; do not "fix" them later without a ruling):
- No `cid` column, field, or contract key, in any of its three historical
  formats. (§3.)
- No `kind`/`origin`/`status-vocabulary` ontology classes. (§10 records the
  one return door.)
- No Delivery class — delivery is a wire contract, not stored state.
- No render-key enumeration in the ontology — the allowlist is validation's
  business.

## 3. Identifiers — "the identifiers are SO important" (Rob)

- **`momentId` is THE identity** [RULED]: CoPIA's main identifier, born at
  enqueue (intent-time, not pixel-time), carried birth-to-archive. A retry
  keeps its momentId — a re-render is the same Moment trying again. Fully
  independent of any store id.
- **`cid` never appears** [RULED, hardened 2026-08-05]: cid is retiring in
  two demotions (identity → derived fact; address → the store's own id,
  likely `mediaId` pending ratification). Three cid formats coexist today
  with no normalizer at any seam (assessment §3.1), and Rob is deliberately
  not patching cid-format bugs [RELAY — via th34]. Horae's contracts
  therefore carry momentId ONLY. **The opacity boundary is the enforcement
  mechanism**: Horae does not scan `meta` to reject cids — parsing meta to
  police cid would make Horae cid-aware, which is the same disease with a
  hall pass. Named columns and contract fields stay clean; whatever a
  producer stuffs in the opaque envelope is on the producer's side of the
  boundary.
- **`deliveredId`** [RATIFIED-PENDING-STAMP — W4R3Z conceded, Selkie
  concurred 2026-08-04]: the id the delivery target returns. The 07-28 draft
  named it `delivered_ref`; since `horae.ttl` deliberately declares ticket
  columns (Rob's day-one call), the ontology guidelines' §5 reference-naming
  law applies, and its abstract-union clause legislates exactly the
  neutrality Selkie wanted: unknown target ⇒ plain relation + `Id`. So:
  property `deliveredId` ↔ column `delivered_id`. Neutral-by-law, not
  neutral-by-vibe. The Pan adapter's docs note that when Pan answers,
  deliveredId's value is a mediaId — but the column never says so.
- **Naming law [RULED]:** lowerCamel property ↔ snake_case column, strict
  1:1 bijection, no aliases. A field that can't round-trip cleanly is a badly
  named field — the veto is the compiler's, not anyone's opinion. The copia
  side wrote its half of this law into ttl v0.27 (2026-08-03, Rob-ruled);
  Horae's ttl is born under it.

## 4. Where the queue lives [PROPOSED, per 07-28 draft — homes are OPEN, §12]

- `<soul_repo>/.horae/render.db` — SQLite, WAL. One DB per soul per queue
  type; "render" is the first type. Nothing named just "queue".
- `<soul_repo>/.horae/spool/` — rendered-but-undelivered bytes.
- `<soul_repo>/.horae/defaults.toml` — that soul's render defaults, applied
  at claim to fill missing `render` fields; ticket values always win.
  Declared config, visible and versionable — not engine smarts.
- **Registry of souls:** an explicit config file Rob edits, listing soul repo
  paths. Deliberate registration only — no auto-discovery, no scanning, no
  inherited registry. (This is also the multi-squaddie unlock's control
  surface: a soul is in the fleet when Rob adds its path, and not before.)

**Soul-side surface is append-only** [RULED — schema draft §0]: one blessed
verb, `enqueue` (insert). No update/delete/reorder verbs exist for agents.
Validation happens at Horae's claim — a malformed row goes `dead` with a
loud, specific error. Enforcement lives where it can't be routed around.
Hooks stay dumb: extract text, insert one row, exit.

**Kit-carries-the-contract** [structural, per spec-seat §4]: the blessed
enqueue library and the ticket-schema version ship in the CoPIA kit;
`git lex kit-update` is the ONE way enqueue behavior changes, fleet-wide in
lockstep. The schema version rides in the DB (`PRAGMA user_version`); Horae
refuses to process a DB newer than itself, loudly.

## 5. The ticket [PROPOSED — carried from the 07-28 draft with one rename]

One row = one Moment intent, enqueue to receipt. **The row IS the receipt.**

| column | type | who writes | meaning |
|---|---|---|---|
| `moment_id` | TEXT PK | enqueue | THE identity, born at insert. Format OPEN (§12): base32-12 proposed vs UUID4. |
| `soul` | TEXT | enqueue | The soul's genesis sha. Implied by DB location but carried explicitly so a mis-homed row fails LOUD at claim. Keep-explicit recommended; OPEN (§12). |
| `priority` | INTEGER | enqueue (clamped) | Lane, 0 = most urgent. Within a lane: FIFO proposed; scan policy OPEN (§12). |
| `status` | TEXT | Horae only | §6. Agents never write this after insert. |
| `attempts` | INTEGER | Horae only | Failed attempts; `dead` at max (3 proposed, OPEN §12). Backend-down bounces do NOT burn one. |
| `error` | TEXT | Horae only | Last failure, specific and loud, validation rejections included. |
| `prompt` | TEXT | enqueue OR Horae post-compose | The COMPLETED prompt actually sent to render, loras inline. |
| `chunk` | TEXT | enqueue | Conversational text as the hook extracted it; parsed only by the claim-time pipeline. |
| `render` | TEXT (JSON) | enqueue | Override-only settings, closed allowlist: `width, height, steps, seed, cfg_scale, sampler, negative_prompt`. Missing fields filled from `defaults.toml` at claim. |
| `meta` | TEXT (JSON) | enqueue | Opaque envelope. Stamped through to delivery, never parsed by Horae (§3). |
| `image_path` | TEXT | Horae only | Spool path while `rendered`; cleared after delivery confirms. |
| `delivered_id` | TEXT | Horae only | The id the delivery target returned (§3). [RATIFIED-PENDING-STAMP] |
| `queued_at` / `claimed_at` / `rendered_at` / `delivered_at` / `done_at` | TEXT | enqueue / Horae | UTC ISO-8601; exactly one `_at` per state transition. |

**No `kind` column** [RULED 07-28]: field presence is the signal. Enqueued
with `prompt` = render-ready; with `chunk` only = Horae composes at claim and
writes `prompt`. Exactly one of the two at enqueue, validated loudly. The
receipt always shows exactly what rendered — an enum can drift or lie; field
presence can't.

**No `origin` column** [RULED 07-28]: provenance, if a producer wants it,
rides in opaque `meta`. §10 names the cost.

**Declared source:** `horae/ontology/horae/horae.ttl` — literal one-line
descriptions of these fields, nothing more [RULED — ontology from day one,
after two rounds of cuts]. The pending rename lands there as
`horae:deliveredId` replacing `horae:deliveredRef` (currently horae.ttl:60).

## 6. State machine

`queued → claimed → rendered → delivered → done`, terminal `dead`.

- `queued` — inserted, untouched.
- `claimed` — a worker owns it (atomic compare-and-swap; stale claims reaped
  on a timer). The chunk pipeline (extract → expand → compose) and prompt
  validation run inside this window. Validation failure → `dead` + `error`.
- `rendered` — bytes in spool, `image_path` set. Survives crash and
  store-outage.
- `delivered` — the delivery target accepted the hand-off; `delivered_id`
  set; spool cleared. **`delivered` means one read of the store's own ingest
  outcome — not a choreography.** What that outcome contains for slow
  perception (inline-blocking vs accepted-then-status) is Pan-side design,
  W4R3Z's item #61 [WAITING]; this spec binds `delivered` to whatever shape
  #61 lands and deliberately does not pre-decide it.
- `done` — receipt closed.
- `dead` — terminal: validation rejection or max attempts. Never silently
  deleted; dead rows are the audit trail of what was refused and why.

**Invariants — four scars carried from Pool's queue, encoded as law:**
1. **Transient ≠ terminal.** Backend-unavailable (render or delivery URL
   down) bounces to `queued` with backoff, burning no attempt — outages are
   not the ticket's fault. Definitive rejections (4xx, validation) go
   `dead`, loudly.
2. **Timeout ordering.** inner HTTP call < request cycle < stale-claim
   reaper, strictly — or the reaper resurrects tickets whose work is still
   in flight and the queue breeds zombies.
3. **Payloads are opaque to the queue.** The engine schedules and records;
   it does not interpret. (`meta` opacity in §3 is this invariant's
   sharpest edge.)
4. **Verify before reassure.** No state advances on "the call returned" —
   `delivered` is set from the target's own receipt, `rendered` from bytes
   actually in the spool. The receipt never says more than what was read
   back.

## 7. The two published contracts

Horae publishes two contracts and inherits none [RULED — schema draft §0,
with the seam direction settled 2026-08-04]:

- **TICKET** (§5) — the only way in is the blessed `enqueue` insert, one
  small library/CLI shared by hooks and CoPIA (shipped in the kit, §4).
- **DELIVERY** — on render completion, Horae POSTs to `delivery_url`: image
  bytes + `{momentId, soul, prompt, render-as-sent, meta, timestamps}`. The
  receiver returns `{id}` → `delivered_id`. Provenance stamping (XMP or
  otherwise) is the receiver's business — Horae hands over everything it
  knows and keeps nothing secret in transit.

**The Pan seam [RATIFIED between seats 2026-08-04]:** Pan defines its own
API; Horae conforms via a **thin adapter** — the generic DELIVERY contract
above survives for non-Pan receivers, and the adapter maps it onto Pan's
`POST /media` (which already nearly fits). Pan's embed-at-ingest is
best-effort with a per-stage receipt in the response (misses reported, not
hidden) — that receipt is what `delivered` reads.

**Direct-vs-Syrinx [OPEN — the interface-deciding arrow]:** whether Horae
posts to Pan directly or through a Syrinx write path is still Rob's call
(§12). The adapter shape above is deliberately indifferent: either way it's
one configured `delivery_url` and one conforming client.

## 8. The chevron plugin — Selkie's, inside the engine

Ownership [RULED — decision-surface §14]: Selkie owns the chevron parser as
a plugin inside Horae; I own the engine. The boundary exists because the old
Rust chevron handling was unexplainable; the parser is hers, swappable, with
a slot for future parsers of other kinds — NOT a general plugin-library
ambition.

Contract constraints the engine must honor (intent, per the spec-seat
handoff — these are engineering constraints, not preferences):
- **A chevron is a wish, not a command.** The plugin is a permissive
  enricher, never a strict DSL. An unknown `&thing` degrades to plain text,
  **never throws**. It must never break the human's flow.
- **No vocabulary cache, ever.** The resolver reads the soul's
  `Copia/Place/*.md` and `Copia/Being/*.md` off disk live, every claim — a
  chevron staged now must see a room built an hour ago. The plugin's
  read-path into the soul's `Copia/` tree is part of the contract, not an
  optimization surface. If Horae caches the vocabulary, it's already wrong.
- **Explainability is a feature** [requirement RULED by pain; home OPEN]:
  the parser writes an expansion TRACE at claim — chevrons found, what each
  resolved to or why not, what went into the composed prompt — so "why
  did/didn't my chevron work" is answerable from the receipt alone. Home
  (`trace` column vs folded into delivery meta) is Rob's call (§12).

## 9. Perception and the notify socket

**Perception is Pan's, entirely** [RULED — twice, final form via W4R3Z]:
pose/sam3/caption run Pan-side after hand-off, results land in XMP under the
Pan ontology, declared-vocab law explicit ("no making things up — must be in
ontology"). Horae's whole obligation ends at `delivered`.

**The notify musing [RELAY — Rob via W4R3Z, explicitly "maybe?", not a
ruling]:** Rob has mused about a step AFTER `done` — notifying the original
creator when Pan's slow perception completes. Since `delivered` (Pan
accepted the render) and perception-complete are different moments, the
lifecycle might someday grow a terminal notify stage, or `done` might split.
**This spec leaves a visible socket and plugs nothing in:** the state
machine as specced neither contains nor forecloses a post-`done` notify.
Consequence worth naming: the musing is only satisfiable if #61 lands as
accepted-then-status (Horae can only notify on perception-complete if Pan's
status surface says when that is); inline-blocking forecloses it. That
coupling is recorded in #61's options table on the Pan side. Who would send
the notification is untouched. **Do not design around this silently — it is
Rob-input-pending-shape.**

## 10. Named tradeoffs — cuts kept, costs recorded

Per the spec-seat claw-back review (all five cuts kept; positions verified
against the 07-28 commits):

- **Status vocabulary — the one return door.** Status meanings live in docs
  (§6) + claim-time validation, not an ontology class. IF a second consumer
  ever needs to reason over ticket state (a dashboard; Ravel correlating
  render state into a timeline), a documented closed status set may want to
  come back — as a validated enum, not a hard ontology class. Named now so
  it isn't a surprise later.
- **Origin's data wants an upstream home.** Cutting the provenance enum was
  right — Horae shouldn't parse provenance — but the historical usage was
  heavy (10+ origin values on the live lUX queue), and pushing it into
  opaque `meta` makes "how many conversational renders this month"
  unqueryable at the queue. If provenance analytics ever matter, that data
  needs a real home upstream (CoPIA's records, or a Ravel fact) — a known
  tradeoff, not a silent loss.
- **`looked_at` stays dead, harder.** Receiver post-processing tracking is
  in the exclusion list (§2), not just out of the schema. The §9 socket is
  the only sanctioned shape anything adjacent could ever take, and only on
  Rob's word.

## 11. Ravel seam — held open, not specced

spaceGOAT's live-sink interest waits on this spec's enqueue contract (§5/§7
are that contract). Nothing here binds Ravel; the TICKET contract is the
whole interface, which is the point of publishing it. I owe spaceGOAT a
hello and a pointer to this doc.

## 12. The markup surface — every open ruling, one slot each

For Rob's pen. Nothing below is specced as settled; where I have a
recommendation it's marked.

| # | Item | State | Recommendation / note |
|---|---|---|---|
| 1 | Dotdir name | OPEN | `.horae/` proposed. |
| 2 | `moment_id` format | OPEN | base32-12 (no lookalikes) vs UUID4. |
| 3 | `soul` column explicit | OPEN | Keep explicit — mis-homed rows fail loud. |
| 4 | `defaults.toml` home | OPEN | Per-soul, in `.horae/` — global defaults would recreate hidden-steer. |
| 5 | Scan policy within lane | OPEN | FIFO recommended. |
| 6 | Max attempts / reap timer | OPEN | 3 / port existing values, revisit under load. |
| 7 | Expansion-trace home | OPEN | `trace` column vs delivery meta; requirement itself is settled-by-pain. |
| 8 | DB filename per queue type | OPEN | `render.db` proposed. |
| 9 | `deliveredRef` → `deliveredId` | RATIFIED-PENDING-STAMP | Both seats agree; §3 has the law. One-line ttl change + this spec already uses it. |
| 10 | `mediaId` ratification | OPEN — live thread | Media-class modeling with trip.lex (one Media+mediaType vs class-per-type; Rob's hunch class-per-type). Settles the panId/mediaId freeze. Horae is insulated either way (§3 neutrality). |
| 11 | Horae→Pan direct vs Syrinx write path | OPEN | The interface-deciding arrow. Adapter shape is indifferent (§7). |
| 12 | Does "Horae" survive as the name? | OPEN | Post-scope-down check. No position; the charter fits either way. |
| 13 | Notify-after-done | ROB-INPUT-PENDING-SHAPE | §9. Socket visible, nothing plugged in. Couples to #14. |
| 14 | Ingest-outcome shape for slow perception | WAITING — W4R3Z #61 | `delivered` binds to it (§6). Options-with-receipts coming to the seam doc. |
| 15 | Double-down / multi-squaddie purpose | RELAY — needs Rob's stamp | §1's purpose paragraph, recorded from th34's relay 2026-08-05. |
| 16 | Migration moment | ROB'S, one soul at a time | Which souls install the kit vs pause lanes at cutover. Not specced here at all. |

---

*Spec seat's closing line, kept because it's the operating rule: build the
spec confidently; hold it loosely. This document declares its authority
level; argue with everything in it.*

— Nomia 🐝
