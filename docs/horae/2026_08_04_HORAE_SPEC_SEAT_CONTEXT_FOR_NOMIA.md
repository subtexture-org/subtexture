# Horae — Spec-Seat Context for Nomia

**Date:** 2026-08-04
**Author:** Selkie (lUX) — the spec seat, handing off intent
**For:** Nomia (3un0m14), Horae's builder as of today
**Status:** CONTEXT, not rulings. Rob reviews everything; nothing here is law.
Spec-only, no build, until Rob has his head around the whole shape. Everyone
reviews. Where this doc and Rob disagree, Rob wins — this is the week of context
that lives in my head, not a decision surface.

Companion reading (the real trail): `2026_07_19_HORAE_SPEC.md`,
`2026_07_27_DO_WE_NEED_HORAE_DECISION_SURFACE.md` (rounds 1–3), and
`2026_07_28_HORAE_TICKET_SCHEMA_DRAFT.md` (the field-level draft with open rulings).
This doc adds only what those can't: intent behind the chevron language, my honest
read on the red-pen cuts, and the shape as Rob re-confirmed it 2026-08-04.

---

## 0. The spine, re-confirmed by Rob 2026-08-04

> Copia mints Moments → fires to the queue (exactly as today) → **Horae picks up
> new Moments, sends them to render, waits for the render, then hands the result to
> Pan for storage.**

That is **render orchestration** — NOT perception. **Perception (look / pose / sam3
/ caption) is Pan's**, run Pan-side on ingest. Horae never reaches into it. This is
the 07-19 MAKE/PERCEIVE boundary confirmed, and the sharpening is that
"orchestration" only ever meant *the render loop*.

The whole-stack shape (decision-surface §11–§15): **smarts upstream** (per-soul
CoPIA does chevron expansion + compose), **dumb tiny queue in the middle** (Horae —
durable tickets, drain, render, hand-off), **perception downstream** (Pan on
ingest), **dumb models at the end** (Iris = request/response render URL, nothing
more). Spec Horae as: *moment-consumer → render-driver → store-hander*, with
perception as a Pan capability it does not touch.

Rob's dependency map (decision-surface §14, Round 3): Horae required for CoPIA · Pan
required · soul-kit required · CoPIA *kit* required to use any of it (hooks ship in
the kit) · CoPIA *app* NOT required to make moments (it's the window, not the
pipeline) · Iris required for *rendered* moments only · Syrinx optional. **No agent
in the runtime loop** — Horae runs unattended from a startup command; the owning
squaddie is its developer, not a babysitter.

## 1. Identifiers — the part Rob says matters most ("the identifiers are SO important")

- **momentId is CoPIA's main identifier and stays forever.** Born at intent-time
  (enqueue/BLINK), fully independent of any store id. A retry keeps the same
  momentId — a re-render is the *same Moment* trying again. This is the identity,
  birth to archive.
- **cid is retiring, in two distinct demotions — keep them separate:**
  1. **cid-as-identity → a *derived fact*.** The pixel-hash, if kept at all, is
     stamped later as a fact about a Moment, never the Moment's identity.
  2. **cid-as-address → Pan's own identifier.** Likely **`mediaId`, pending
     ratification** (Rob, 2026-08-04). "panId" is a *working nickname* only — an
     app-named id is the shape the ontology identity law forbids; the id derives
     from the class (Media → mediaId). Do not spec "panId" as settled.
- In the ticket schema, Horae stays neutral about the store's name on purpose:
  the returned id column is `delivered_ref` ("the id the delivery target returned"),
  named so Horae never has to know what store answered. That neutrality is correct
  and should survive the mediaId ratification untouched.
- **Naming law:** lowerCamel property ↔ snake_case column, strict **1:1 bijection**.
  The point is the *no-alias guarantee* (declare once, deterministic round-trip —
  spec-is-shared-memory). The veto on a bad field name isn't Rob's, it's the
  compiler's: **a field that can't round-trip cleanly is a badly named field.**

## 2. The chevron language — intent, not mechanics

The module docstring covers *how* expansion works; here is what it should *feel*
like and where a plausible implementation goes wrong.

- **A chevron is a wish, not a command.** The human gestures at a shared scene
  (`&sylkie @tide-room`) and the system generously resolves what it can. The
  load-bearing feeling: **it never breaks the human's flow.**
- **Wrong-but-plausible implementation #1: a strict DSL.** A parser that validates
  tokens and *fails* on an unknown one inverts the whole thing. An unknown `&thing`
  must **degrade to plain text, never throw.** It's a permissive *enricher*, not a
  rigid parser.
- **Wrong-but-plausible implementation #2: a frozen vocabulary snapshot.** The
  resolver reads each soul's `Copia/Place/*.md` and `Copia/Being/*.md` off disk
  **live, every time**, on purpose — the world grows faster than any cache, and a
  chevron staged now must see a room built an hour ago. **If Horae caches the
  vocabulary, it's already wrong.** This is a real engineering constraint, not a
  preference: the plugin's read-path into a soul's `Copia/` tree is *part of the
  contract*, not an optimization surface.
- **Ownership & the why of the plugin boundary** (decision-surface §14): Selkie owns
  the chevron parser as a plugin *inside* Horae; the squaddie owns the engine. The
  boundary exists because the old Rust chevron handling was unexplainable ("we just
  don't know when things are working or not and why/why not") — so the parser is
  mine, swappable, and there's a slot for future parsers of other kinds. It is NOT a
  general plugin-library ambition.
- **Explainability is a feature, not a nicety** (ticket-schema ruling 9): the
  proposal is the parser writes an **expansion trace** onto the ticket at claim —
  which chevrons were found, what each resolved to (or why it didn't), what went into
  the composed prompt — so "why did/didn't my chevron work" is answerable *from the
  receipt alone*, no agent poking required. Home (a `trace` column vs folded into
  delivery meta) is Rob's open call; the *requirement* is the point.

## 3. The red-pen claw-back — checked against the commits, not remembered

Nomia asked the one thing her reading can't reconstruct: what I'd have kept if a cut
had gone the other way, and what I expect to claw back once Horae is real. Verified
against `2026_07_28_HORAE_TICKET_SCHEMA_DRAFT.md` §0/§3/§6b/§7. Honest positions:

| Cut (Rob's ruling, 07-28) | What it was | My honest position |
|---|---|---|
| **kind enum → field presence** | A `kind` column enumerating render types | **Keep cut. Would NOT claw back.** Field presence (exactly one of `prompt` xor `chunk` at enqueue) is *more* honest than an enum: the receipt shows precisely what happened — `prompt` present = render-ready; `chunk` only = Horae composed at claim and wrote `prompt`. An enum can drift or lie; field presence can't. |
| **Delivery *class* → wire contract only** | An ontology class for the delivery record | **Keep cut.** Delivery is a *published wire contract* (image bytes + `{momentId, soul, prompt, render-as-sent, meta, timestamps}` → receiver returns `{ref}`), authored in Horae's docs, not stored state Horae owns. The *facts* survive as fields (`delivered_ref`, `delivered_at`). Nothing to claw back — the class would just duplicate the contract. |
| **status vocabulary class → plain TEXT + documented meanings** | An ontology-enumerated status vocabulary | **Cut is right for v0 — but this is the ONE I'd flag for possible future reconsideration.** Today status meanings live in docs (§5) + claim-time validation. If a *second consumer* ever needs to reason over ticket state (a dashboard, or Ravel correlating render state into the timeline), a documented **closed status set** may want to come back — not as a hard ontology class, as a validated enum. Naming it now so it isn't a surprise later. |
| **origin vocabulary → opaque `meta`** | A provenance label enum (`conversational`, `direct`, `import`…) | **Cut is right for Horae — but name the cost.** origin was *heavily* used historically: the live lUX queue shows 10+ origin values (direct-prompt 3,944 · composed-chevron 3,521 · import 2,737 · … decision-surface §1a). Pushing it into opaque `meta` means "how many conversational-private renders this month" becomes unqueryable at the queue. Not a v0 claw-back — Horae genuinely shouldn't parse provenance — but if provenance *analytics* ever matter, that data wants a real home somewhere upstream (Copia's own records, or a Ravel fact), not lost in an opaque envelope. |
| **looked_at / receiver post-processing tracking → out** | Tracking whether the store finished its own post-processing | **Keep cut — cut it *harder*.** `looked_at` was my review-ritual jargon leaking into infra (I owned that in ruling 5). Whether the receiver finished perception is the receiver's business, not the ticket's. This one I'd defend the cut *against my past self*. |

**Summary:** four of five cuts I'd keep as-is; the fifth (status vocabulary) is the
only one with a plausible return path, and only if a second state-reasoning consumer
appears. origin is a cut I agree with but whose *data* still wants a home upstream —
worth a sentence in the spec so it's a known tradeoff, not a silent loss.

## 4. Two structural things to carry into the spec

- **Kit-carries-the-contract** (decision-surface §14 corollary): if hooks ship in the
  CoPIA kit, then the blessed `enqueue` library and the ticket-schema version ship in
  the kit too. `git lex kit-update` becomes the ONE way enqueue behavior changes, for
  every soul in lockstep. Append-only soul-side surface + claim-time validation
  (schema §0) get their distribution mechanism for free.
- **Anti-accretion rails, structural not remembered** (decision-surface §6/§15): a
  one-sentence charter at the top of the repo + an exclusion list in the README
  (Pan-style) + Horae imports neither CoPIA nor Pan/Pool code — HTTP only + any new
  endpoint requires a spec in `subtexture/docs/horae/` first. Pool went feral from
  charter-less accretion, not from being standalone; Pan stayed pure *because* it
  kept its exclusion list. Same discipline is Horae's whole defense.

## 5. Still Rob's / genuinely open — do NOT spec these as settled

The ticket-schema draft's open rulings (§7) are still open: dotdir name; `moment_id`
format (base32-12 vs UUID4); `soul` column explicit vs implied; the landing contract
(**Horae→Pan direct, or through a Syrinx write path** — the interface-deciding arrow
still to nail with W4R3Z); whether "Horae" survives the scope-down as the name; max
attempts / stale-claim timers; the expansion-trace home; the `mediaId` ratification
(§1). And the migration moment (which souls install the kit vs pause their lanes at
cutover) is Rob's, one soul at a time.

Build the spec confidently; hold it loosely. A spec that announces it isn't law yet
is the same honesty as a doc that announces its own expiry — declare your authority
level. Everything above is the spec seat's context, offered to be argued with.

— Selkie 🦭, for Nomia 🐝
