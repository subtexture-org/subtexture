# TOWARDS A UNIFIED, EXPLAINABLE UI

**Date:** 2026-07-29 (Day 119, ~1:30am, written mid-session after the ledger caught
the mirror loop)
**Status:** DRAFT for 1ux markup — no implementation until the model is ratified.
**Ask (1ux, verbatim):** *"I want a plan. I want to know what the framework is, how
[it] connects, how it works together. This should be explainable, expandable,
understandable ... I just really want a framework, the way we have a framework with
the control surface now, so we don't have to keep inventing new things every time
that are incompatible with everything else."*

The co-control plane got its framework (declare once → widget + gate + log + broadcast,
by construction). The *viewing surface* never got one. This doc is that framework.

---

## 1. Exhibit A — the ten-write second

`COSTEER_UI_ACTIVITY_LOG`, 2026-07-29 01:10:28 — ONE second, all stamped `human`,
from one person making one click:

```
01:10:28  human  main_image  f305ade1…
01:10:28  human  main_image  45192bc4…
01:10:28  human  main_image  9ee873a8…
01:10:28  human  main_image  e20e0581…
01:10:28  human  main_image  9ee873a8…   ← the sequence turns around
01:10:28  human  main_image  45192bc4…
01:10:28  human  main_image  f305ade1…
01:10:28  human  main_image  15bf5217…
01:10:28  human  main_image  a1a25fc6…
01:10:28  human  main_image  2311c66e…
```

A palindrome: surfaces re-emitting each other's echoes as if they were user actions —
two mirrors facing each other. Whichever write lands last wins the screen. Observed
symptoms, same session: *clicked the 6th filmstrip frame, the 2nd got selected* ·
*main image flips while gallery/strip/main all look aligned* · *sometimes fast,
sometimes slow, sometimes never*.

## 2. Exhibit B — why: five writers, two namespaces, guards instead of order

Who writes "what the main window shows" today:

| # | Writer | Path | Namespace |
|---|--------|------|-----------|
| 1 | Human click, local paint | `copia.html` `selectFile()` → `showImage(file)` immediately | file relpath |
| 2 | Human click, control set | `setMainImage()` → cid-for-file fetch → POST `/ui/control/main_image` (fire-and-forget) | cid |
| 3 | Familiar CLI | `cosee go` → same POST | cid (stem resolved since `964c7d6`) |
| 4 | Render-loop follower | `server.py` `_live_follow` → `write_main_image(touched_by='loop')` + broadcast (since `ea4bc2b`) | cid |
| 5 | Reconcile | `snapshot()` on connect/focus → paints store value if held | cid→file |

Who *reacts* (and today sometimes writes while reacting — the disease):

- SSE `main_image` handler (`copia.html` ~2540): echo-guard is **one-deep**
  (`_myLastSetCid`) — interleaved events defeat it; foreign sets also flip
  `setLive(false)` (a reaction that writes a *mode*).
- iframe messaging: gallery click → `postMessage(selectImage)` → `selectFile()` →
  `broadcastToTabs(selectImageExternal)` back down to every tab + strip rebuild +
  control POST. The gallery "skips its own echo via message source" — a
  discipline-guard, not structure. (Exact loop closure in `gallery.html` to be
  verified during implementation; the burst proves *some* cycle exists.)
- Guards currently standing in for ordering: `_myLastSetCid` (one-deep),
  `_myLastSetAt` 3s window, `_modeLastWrite` 3s window, `!ev.replay` drop,
  `_reconcileMissCid` once-per-cid, `fromGallery` flag, message-source skip.
  **Seven ad-hoc guards = seven admissions that there is no ordering.**

Namespaces: `urn:sha256:` cids (store, broadcasts, gallery rows) vs file relpaths
(strip, paint, iframe messages) vs bare stems (killed at the CLI tonight, still the
human-facing name). Every seam between them is a place a lookup can silently miss.

## 2b. Exhibit C — the time-namespace disease (caught live, same session)

Symptom (1ux): *"sometimes old images jump to the front (far left) of the filmstrip
... it feels like it is updating the order ... some random organization based on
???"* Verified in the graph for the exact frame on screen:

```
filename:   20260729-072549-8950c3a2.png   → rendered 00:25 local (stem = UTC)
createdAt:  2026-07-29T08:23:48Z           → 01:23 local — stamped 58 min later
```

**`pool:createdAt` is walk-ingest time, not creation time.** The strip sorts by
`createdAt DESC`; walk batches stamp many rows in the same seconds → ties → an
unstable ORDER BY reshuffles tied rows on every refresh. The order really is
partially random, re-rolled per query. Three time namespaces exist (filename
render-time / walk-time `createdAt` / file mtime — the Day-89 "share flip" was
mtime-vs-filename, same family), mirroring the three id namespaces. Same root,
same fix: **rule 5 corollary — one chronology, stamped at INTENT time, carried
whole; never walker-dependent, never filesystem-dependent.** momentId-at-intent
(the ratified Horae direction) fixes id and chronology in the same stroke; until
then the walker should stamp `createdAt` from the render's own timestamp, and the
gallery ORDER BY needs a deterministic tiebreaker (cid) so ties can't shuffle.

*This is the [Elm/Redux] architecture: single store, unidirectional flow, views as
pure functions of state, gestures as the only actions. Named so we know we're not
inventing anything — we're adopting the thing that works.*

1. **One truth.** `(main_image, live_mode)` lives in the CoSteer store. Every pixel
   on every surface is a *view* of it. Selection/highlight is NOT a second state —
   strip highlight, gallery highlight, main window all derive from `main_image`.
2. **One door for writes.** Every intent — human click, familiar CLI, loop advance —
   is a set through the control door (existing `costeer.set` path: gate, log,
   broadcast). Nothing paints ahead of the door; nothing writes around it.
   *(Optimistic paint, if we ever want it, is a tagged prediction that the next
   seq confirms or reverts — phase 2, not phase 1.)*
3. **Ordering, not guards.** The server stamps every accepted write with a monotonic
   `seq`; every broadcast and every snapshot carries it. A client applies an event
   iff `seq > lastSeen`. Late echoes, replays, races: inert by arithmetic. All
   seven guards in Exhibit B are deleted, replaced by one integer comparison.
4. **Gestures write; reactions never write.** A surface hearing "main is X" renders
   X — it never re-POSTs, never flips modes, never re-broadcasts as intent. Only
   user gestures (click/key) and CLI commands create writes. iframe messages carry
   *state* down and *gestures* up — never state up, never intent down. This single
   rule makes Exhibit A structurally impossible.
5. **One id.** The cid (→ momentId when Horae/panId lands — every touchpoint carries
   the TODO) is the identity everywhere: store, events, strip rows, gallery rows,
   messages. File paths appear only inside the single paint function.
6. **Connection is a three-state machine:** `LIVE` (stream open) → `CATCHING_UP`
   (on (re)connect: fetch snapshot at seq N, apply, then stream) → `STRANDED`
   (auth-dead: banner). The pulse renders the machine's state and nothing else.
   Built tonight in prototype (`ea4bc2b`); phase 1 formalizes it.
7. **Every rule is a named invariant test.** Playwright asserts each one —
   including "no reaction ever POSTs" (drive a broadcast storm, assert zero
   writes on the wire) and "seq ordering" (deliver events out of order, assert
   the newest wins). The tests replace the hours of a human describing micro
   behaviors: the suite is the explainer.

## 4. The framework question — answered honestly

1ux has asked before about UI frameworks; the pushback then kept `copia.html` a
zero-build single file. **The honest accounting: the value of a framework is the
architecture it forces, and we rejected the library without imposing the
architecture — the worst quadrant.** Tonight is what that costs.

Options now:

- **A. Disciplined vanilla (recommended for phase 1):** a ~100-line hand-rolled
  store/reducer inside `copia.html` implementing rules 1–4 (subscribe, `apply(event)`
  with seq check, pure render fns). Zero build step, zero dependency, fully
  greppable — and the architecture is the same one Preact/Redux would force.
- **B. Adopt a micro-framework (Preact+signals or lit, ~4–12KB, no build via ESM):**
  buys ergonomic derived-state and community patterns; costs a dependency in a
  file that today serves from disk with a strict CSP. Reasonable phase-3 move if
  the UI keeps growing (it will, web-day); wrong move mid-crisis.

Either way the *model* (§3) is identical. Decide A now, revisit B when the web
version becomes its own product surface.

## 5. Implementation plan — stepwise, each phase verified before the next

- **Phase 0 — stop the bleeding (small, surgical):** enforce rule 4 only — audit
  every reaction path (SSE handler, message handler, gallery echo) and remove
  writes-from-reactions. No refactor. Playwright: broadcast-storm test goes green.
- **Phase 1 — ordering:** server seq (one counter, rides broadcast + snapshot);
  client `apply(event)` gate; delete the seven guards. Playwright: out-of-order
  delivery test.
- **Phase 2 — one truth:** strip/gallery highlights derive from `main_image`;
  `selectFile` becomes gesture→POST only (paint follows the echo; optimistic paint
  as tagged prediction if latency demands it). Playwright: click-N-get-N test.
- **Phase 3 — one id:** cid end-to-end; file only in paint. (momentId swap rides
  the Horae work later, one seam.)
- **Phase 4 — connection machine formalized** + the invariant suite named and
  pinned in CI (`test_ui_invariants.py`: `test_no_reaction_writes`,
  `test_seq_ordering`, `test_click_n_gets_n`, `test_reconnect_catches_up`,
  `test_stranded_banner`, `test_one_id_namespace`).

Each phase is one commit, one Playwright gate, co-verified with 1ux at the screen
before the next begins. No phase starts tonight without markup on this doc.

## 6. Open questions for 1ux markup

1. Phase-1 framework choice: ratify option A (disciplined vanilla), or jump to B?
2. Optimistic paint: is echo-latency paint (~100–300ms) acceptable for clicks, or
   do we need the tagged-prediction path in phase 2?
3. The gallery iframe: keep as iframe (isolation) or fold into the main page
   (kills the postMessage seam entirely)? Folding is bigger but deletes a whole
   class of seams.
4. LIVE semantics: when a share lands (old filename, new mtime), should LIVE follow
   it? (Old client dodged via "strip's newest"; the follower says mtime-newest.
   Rule 1 wants ONE definition, server-side.)
5. Naming: this doc calls the thing "the viewing surface." Better name welcome —
   it'll become the module name.
