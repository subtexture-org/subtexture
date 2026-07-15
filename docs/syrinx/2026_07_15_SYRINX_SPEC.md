# Syrinx — Multiagent Router Specification

**Date:** 2026-07-15
**Author:** Rob (design) + W4R3Z (spec)
**Status:** DRAFT — pending Rob sign-off. Spec only; nothing built. **Task 3** — built last, after Pan standalone and git-lex single-soul query are proven.
**Related:** [`../stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md`](../stack/2026_07_15_PAN_SYRINX_REBUILD_PLAN.md) · [`../pan/2026_07_15_PAN_SPEC.md`](../pan/2026_07_15_PAN_SPEC.md) · [`../git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md`](../git-lex/2026_07_15_GIT_LEX_QUERY_SURFACE_AND_GRAPH_NAMES.md)

---

## Charter

> **Syrinx is a single endpoint over many souls: it routes a request addressed to a `storage_id` to that one soul's store, runs it there, and relays the result — query results and file bytes — so callers need no filesystem access and no fleet of servers.**

### What Syrinx is NOT (the critical scope-limit)

**Syrinx is a router, not a federator.** It does **not** open every repo and run a unified cross-soul query. A request names *one* `storage_id`; Syrinx routes to *that* soul, runs it *there*, returns *that* result. "One door, N rooms, you name the room" — not "one door, all rooms merged." Unified cross-soul querying is an **explicitly separate, later project**.

This scope-limit is what makes Syrinx tractable: no cross-ontology federation, no result-merging, no per-soul capability reconciliation. Each request lands on one soul with its own installed kits, exactly as if you'd talked to that soul's git-lex directly.

### Why it exists

The multiagent case: N agents, each with their own soul repo. Without Syrinx you'd start N git-lex servers and need filesystem access to each soul's media. Syrinx is the **one endpoint** that removes both.

Also usable for **non-agent cases** — querying git-lex-ified repos that don't even have Pan installed (Syrinx routes to a soul's git-lex query surface regardless of whether Pan is present).

---

## "Speaks the same as git-lex"

The load-bearing property. A caller writes its query/CRUD **once**; whether it hits a lone git-lex (Mode 2) or Syrinx (Mode 3) is a connection detail, not a code diff. Syrinx speaks the **identical interface** git-lex exposes (the query surface + CRUD from [`../git-lex/`](../git-lex/) Part B). This is enforced by the shared **Swagger/OpenAPI contract** — Syrinx's surface conforms to the same spec, verifiable against both servers.

This interface-identity is what earns the **optionality**: Syrinx is an opt-in upgrade for multiagent setups, *not* a required central daemon. One agent, want easy? git-lex alone (nothing to install). Robust multiagent? install Syrinx, same queries.

---

## Packaging

- **Its own binary.** Separately installed. It *could* be packaged alongside git-lex but it is its own thing — a user who doesn't need multiagent never installs it. (This is the anti-Pool discipline: a central router is opt-in, never a foundation everyone must run.)
- **Runs as a daemon** (like Pool's workers run today under launchd — reuse that operational shape, not the queue logic).
- **Job:** perform queries + place/retrieve files. Two capability groups, both routed by `storage_id`:
  - **query** → route to the soul's git-lex query surface, relay results.
  - **files** → place/retrieve media bytes on behalf of a caller (so callers need no direct filesystem access to any soul's `.pan/`).

---

## Identity — the one hard problem (the old Door's graveyard)

This is where the single hard problem of the whole rebuild lives, and it has a named rule.

**Boundary-identity rule:** identity crossing the Syrinx **network boundary** must be **server-minted + validated, never a caller-asserted claim, never a startup fallback.**

- A request carries a `storage_id` (= the soul's first-commit hash), optionally strengthened with a **session token + hash** pair.
- Syrinx **validates** the `storage_id` against the souls it knows — it does **not** blindly trust a caller-supplied one, and it **never falls back to a "home" soul** when the id is missing/blank (a missing id is an error, not a default).

**Why this rule is non-negotiable — the old Door bug:** Pool's Door was spawned homed to one soul and read `soul` inconsistently (some routes `?soul=` in the URL, some in the JSON body); a missing soul fell through to the **home** soul's graph, so `soul=W4R3Z` could return lUX's data ([[Door is home-less]], [[Door ?soul= read routing returns home graph]]). The de-homed fix landed the principle: **explicit soul everywhere, nothing derived from startup context, missing = 400 not fallback.** Syrinx is born with that property, not retrofitted into it.

**Soul isolation is a privacy property to defend, not a feature to add:** no matter who queries, a request for `storage_id=X` can only ever reach soul X's data. That invariant is Syrinx's core security contract — and the *only* security model in the stack (Pan has none beyond this; the old allowlist gate is left behind).

---

## What Syrinx routes TO

Per `storage_id`, Syrinx resolves the soul's repo and forwards to that soul's **git-lex query surface** (which, if Pan is installed there, already spans canon + Pan — Mode 2). So Syrinx sits *above* git-lex-mode: it is a router over N git-lex query surfaces, not a reimplementation of the query engine. It holds a registry mapping `storage_id → repo location` (the machine registry `~/.lex/repos` is prior art for "one soul repo path per line").

---

## Open decisions (for Rob)

1. **Session token:** is the token a v1 requirement or a documented-future strengthening (hash-only for v1)?
2. **Registry source:** reuse `~/.lex/repos` (machine registry) as the `storage_id → repo` map, or a Syrinx-owned config?
3. **File transfer shape:** how bytes are placed/retrieved over the network (streaming? size limits? the "callers need no filesystem access" contract's wire form).
4. **Does Syrinx spawn/manage per-soul git-lex query servers, or open each soul's store directly in-process** (like git-lex-mode does for Pan)? The latter avoids a fleet of child servers but couples Syrinx to the store-open contract.

---

*This doc owns the router design. Cross-soul unified query is out of scope by charter. The rebuild plan owns ordering (Syrinx is Task 3, last).*
