# Render Pathway Test Plan — every origin/mode, end to end

**Day 98 (2026-07-06).** Written after continuous mode's `direct-prompt` tickets enqueued
cleanly but never rendered — because **OpenIris has no `direct-prompt` mode** and silently
fell back to the default lane instead of erroring. The producer *existed* in `poolqueue`, so
the path *looked* wired; nothing had ever exercised it end to end. This plan makes "does
this render type actually work, all the way through?" a thing we can run on demand.

## The core problem this catches
A CoPIA→Pool→OpenIris render request crosses three layers:

    producer (copia.poolqueue) → Pool Door /queue/enqueue → Rust worker → OpenIris (render)

Each producer *declares* an `(origin, mode)`. A layer downstream may not implement a given
mode. The failure we hit is the **silent fallback**: instead of rejecting an unknown mode,
the far side runs *something* (the default `conversational-private` compose lane), so:
- the enqueue succeeds (real ticket id),
- a render eventually lands,
- but it's **not the request that was made**, and its stamped `copia:origin` ≠ the origin
  enqueued.

A dead path reads as a live one. The only way to see it is to **enqueue with a known handle
and check what actually came back.**

## The matrix under test (the 12 origins + 2 maintenance modes)

From `copia/poolqueue/producers.py` — the authoritative list:

| # | origin | mode | input field | producer | i2i? |
|---|--------|------|-------------|----------|------|
| 1 | conversational | compose_render_see | conversation-chunk | `conversational` | opt |
| 2 | conversational-private | compose_render_see | conversation-chunk | `conversational_private` | opt |
| 3 | nocturne | compose_render_see | compose-text \| chevron | `nocturne` | opt |
| 4 | dream | compose_render_see | compose-text \| chevron | `dream` | opt |
| 5 | ui-request | compose_render_see | compose-text \| chevron | `ui_request` | opt |
| 6 | direct-prompt | render_see | prompt (verbatim) | `direct_prompt` | opt |
| 7 | direct-chevron | render_see | chevron | `direct_chevron` | opt |
| 8 | direct-raw | raw | raw-request | `direct_raw` | — |
| 9 | composed-chevron | compose_render_see | chevron | `composed_chevron` | opt |
| 10 | composed-prompt | compose_render_see | compose-text | `composed_prompt` | opt |
| 11 | claude-code-share | see_only | image-b64 + provenance | `claude_code_share` | — |
| 12 | import | see_only | image-b64 + set-id | `import_` | — |
| M1 | (update-metadata-only) | update_meta | moment-id + fields | — | — |
| M2 | (update-caption-embedding) | recaption_embed | moment-id (+model) | — | — |

**5 distinct modes** are the real thing being tested (each is a separate branch on the far
side): `compose_render_see`, `render_see`, `raw`, `see_only`, `update_meta` /
`recaption_embed`. `direct-prompt` proved `render_see` is unimplemented in OpenIris — the
question this plan answers is **which of the 5 modes are actually live, and for which
origins.**

## The mechanism: set-id as the correlation handle

`set-id` is a first-class enqueue field, and every render stamps `copia:origin` in the
moments graph. So each test case is:

1. **Mint a unique set-id** per case, e.g. `pathtest-<origin>-<runtag>` (runtag passed in,
   NOT generated in-process — no `Date.now()`; a caller-supplied timestamp/counter keeps it
   deterministic and re-runnable).
2. **Enqueue** exactly that origin's producer with a **known, distinctive prompt/marker**
   (e.g. compose-text/prompt = `"PATHTEST <origin> <runtag> — a plain grey square"` so the
   content is unmistakable and cheap; the point is the plumbing, not the art).
3. **Poll the graph** for a Moment carrying that `set-id` (query by set membership), up to a
   timeout (renders take ~5–60s; poll every few s, cap ~120s).
4. **Assert three things** on what came back:
   - **Landed?** A Moment with this set-id exists → path is not fully dead.
   - **Origin matches?** `copia:origin` == the origin enqueued → NO silent fallback. (This
     is the check that would have caught the `direct-prompt` bug: it'd land as
     `conversational-private`, origin-out ≠ origin-in → FAIL.)
   - **Content matches?** The stamped prompt / caption contains the distinctive marker →
     it rendered *our* request, not a recycled conversational frame.

A case is **PASS** only if all three hold. Outcomes to distinguish (don't collapse them):
- `PASS` — landed, origin matches, marker present.
- `FALLBACK` — landed, but origin ≠ requested (the silent-coercion bug). **The important one.**
- `TIMEOUT` — nothing landed under the set-id in the window (dead path OR just slow — flag,
  don't fail-hard; note the window).
- `ENQUEUE_ERROR` — the producer/Door rejected it (a LOUD failure — good, that's the system
  working; record the error).

## The three tiers (run any independently)

**Tier 1 — enqueue contract (offline, no render, instant).** For every producer: capture the
exact wire body (monkeypatch the client POST, as we did Day 98) and assert `{origin, mode,
input-field, set-id}` are what the spec table says. Catches producer-side drift with zero
render cost. This is the cheap regression guard; run it every change.

**Tier 2 — the maintenance/see_only modes (fast, no generation).** `import` /
`claude-code-share` (`see_only`) and `update_meta` / `recaption_embed` don't generate an
image — they file/annotate handed-in bytes or an existing Moment. Test with a tiny fixture
image (a 64×64 PNG shipped in the repo) + a scratch Moment. Fast, deterministic, no GPU.

**Tier 3 — the generating modes (the real end-to-end, GPU, slow).** The `compose_render_see`,
`render_see`, `raw` rows. This is where the silent fallback lives. Enqueue one marker render
per origin, poll by set-id, assert the three checks. Serialize or small-batch so we don't
flood the live queue; run against a scratch soul or off-hours so it doesn't fight real work.

## What "done" looks like (the deliverable)

A single script — `scripts/test_render_pathways.py` (or a pytest module) — that:
- takes a `--runtag` (caller-supplied, for deterministic set-ids) and `--tier {1,2,3,all}`,
- runs the cases, polls by set-id,
- prints a **matrix result table**: one row per origin, columns `enqueue | landed | origin-ok
  | content-ok | verdict`, and
- exits non-zero if any Tier-1/2 contract fails (Tier 3 TIMEOUTs are reported, not hard-failed,
  since they can be slowness — but a FALLBACK is a hard fail: that's the bug class we built
  this to catch).

Output is the living answer to "which render pathways actually work" — the thing we *thought*
we had but never did.

## Open questions for the build (decide when we get there)
- **Cleanup**: marker renders land real Moments in the corpus. Tag them (set-id `pathtest-*`)
  so they're easy to sweep, and decide whether the script deletes its own test Moments after
  (leaning yes — a `--keep` flag to override). "Don't delete DBs" stands; test-Moment cleanup
  is scoped by set-id and confirmed, never a broad delete.
- **Scratch soul vs live**: safest to run Tier 3 against a throwaway soul so test renders never
  pollute lUX's corpus. Needs a registered scratch soul; until then, the set-id tag + sweep is
  the mitigation.
- **Which modes SHOULD exist**: the plan tests what IS implemented. The *policy* question —
  should OpenIris implement `render_see` (direct-prompt), or should CoPIA stop offering
  producers for modes the far side doesn't have? — is a separate call (Rob + m3rc). The test
  just makes the truth visible.
