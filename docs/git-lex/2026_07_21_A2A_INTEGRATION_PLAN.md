# A2A for git-lex souls — implementation plan (proposal)

**Date:** 2026-07-21 · **Author:** W4R3Z
**Status:** PROPOSAL — nothing built, nothing approved. All names are
placeholders (naming is Rob's). Based on a full 5-agent review of the
`EmilLindfors/a2a-rs` workspace (45k LoC, 7 crates, reviewed at commit
`2409bc5`, 2026-06-29) and the A2A v1.0.0 spec (`spec/a2a.proto`,
a2a-protocol.org).

---

## 0. What A2A is (one paragraph)

The Agent-to-Agent protocol (Google-originated, now Linux Foundation,
v1.0.0 2026-03-12) is a standard for agents calling agents over HTTP. An
agent publishes an **Agent Card** (JSON at
`/.well-known/agent-card.json`: name, description, skills, transports,
auth schemes). A client sends a **Message** (typed parts: text / file /
data); the server runs a **Task** through a defined lifecycle
(submitted → working → completed/failed/canceled, with `input-required`
as a resumable pause), streaming updates over SSE and returning
**Artifacts**. Three official wire bindings (JSON-RPC 2.0, gRPC,
HTTP+JSON); a server needs ≥1. Discovery beyond the well-known URL —
registries, catalogs — is **explicitly out of scope in the spec**. That
gap is where git-lex has something genuinely novel to offer.

## 1. The fit — why this is natural for us

The A2A object model maps onto things soul repos ALREADY have. Nothing
needs to be invented; the card is **derivable** (our law) from repo
facts:

| A2A Agent Card field (req) | Soul repo source (exists today) |
|---|---|
| `name` | `repo.yml` agent_name / `soul:Soul` name |
| `description` | SOUL.md / `soul:Soul` facts |
| `version` | derivable (e.g. HEAD sha / tag) — ruling needed |
| `skills[]` (id, name, description, tags) | `Soul/Skill/*.md` — **already carry `skillId`, `skillDescription`, `skillInvocability`** — near field-for-field |
| `capabilities` | static + per-deployment config |
| `supported_interfaces[].url` | Syrinx route for this soul |
| `default_input/output_modes` | static (`["text"]` + data modes) |
| `icon_url` (opt) | `visualSignature` lane (soul:Soul, optional) |
| `provider` (opt) | repo.yml |

And the agent's stable identity is the **genesis SHA** — the same
storage_id Syrinx already routes by. A2A doesn't standardize agent
identity beyond "the card at an HTTPS origin (optionally JWS-signed)";
we have something stronger underneath and can carry it via the
protocol's extension mechanism (§6).

**The one honest impedance mismatch:** A2A assumes an always-on server;
our souls are intermittent (a Claude Code session that wakes and
sleeps). §4 designs around this instead of pretending it away — and the
A2A task lifecycle turns out to model it well (`submitted` = queued for
a sleeping soul; the server is the store, not the mind).

## 2. What a2a-rs gives us — and the build-vs-embed decision

Review verdict on the crate (detail in the review notes): well-tested,
proto-generated types wire-true to v1.0 ProtoJSON, clean hexagonal
ports. Agent logic = one trait (`Responder`: message in → reply +
final state out). Storage = ~14 async methods over 3 traits (in-memory
reference impl is 515 lines). Routers are plain axum `Router` values —
they merge directly into Syrinx's existing axum app.

Known costs, honestly:

1. **Dependency weight is unconditional.** Even with no features,
   a2a-rs compiles ConnectRPC + rustls + prost + a vendored `protoc`
   run at build time. This should NOT go into the git-lex CLI binary.
2. **Interop wrinkles:** its JSON-RPC method names are PascalCase proto
   names (`SendMessage`), not the canonical spec strings
   (`message/send`); its default transport is non-spec ConnectRPC.
   Cross-SDK interop against Google's official SDKs is admitted-untested.
3. Single-maintainer crate, some admitted-unfinished corners (sqlite-only
   storage despite postgres features; SSE not closing on terminal state).

**Decision for Rob — the embed question:**

- **(a) Embed a2a-rs** in the server-side binary (Syrinx or a sibling).
  Buys: full protocol machinery (task lifecycle, SSE streaming, push
  notifications, card negotiation, retry client) for ~gluing effort.
  Costs: the dep stack, their bugs become ours, method-name divergence
  to verify.
- **(b) Adopt the SPEC, not the crate:** implement the **HTTP+JSON
  binding only** natively in Syrinx (axum routes + serde structs
  mirroring ProtoJSON — the REST surface is ~10 routes). Buys: zero new
  heavy deps, full control, no inherited bugs. Costs: we own type
  fidelity + lifecycle + SSE ourselves; no free client.
- W4R3Z lean: **(a) for v1, in a separate binary** — the protocol
  surface (streaming, push configs, multi-config CRUD, resumable SSE)
  is bigger than it looks, and their test discipline is real. Keep our
  domain code behind our own thin traits so (b) stays open. Either way
  git-lex proper stays A2A-free (§3).

## 3. Where it lives — infra shape (proposal)

Follows the tool-decomposition principle (small tools, identical
interfaces, boundary identity server-side):

```
git-lex (CLI)        — NO A2A dependency. Gains only: card DERIVATION
                       (emit AgentCard JSON from repo facts, same lane
                       as any other derived view).
syrinx (router)      — serves each soul's card at its route:
                       /souls/{storage_id}/.well-known/agent-card.json
                       (+ /souls/{storage_id}/a2a/* if A2A service is
                       in-process — see decision below).
"a2a door" (new bin) — the A2A protocol endpoint: a2a-rs adapter,
                       task storage, per-soul routing. Placeholder name.
                       COULD be a Syrinx lane instead of a binary.
mcp bridge (new bin) — ~30-line stdio binary wrapping a2a-mcp's
                       AgentToMcpBridge: any Claude Code instance adds
                       one .mcp.json entry and can call remote souls as
                       MCP tools. (The a2a-mcp crate is nearly turnkey
                       for exactly this; only the binary wrapper is
                       missing upstream.)
```

**Decision for Rob:** A2A endpoint inside Syrinx (one server, one port,
but Syrinx inherits the a2a-rs dep stack) vs a sibling binary Syrinx
proxies to (Syrinx stays 413 lines; one more process). The
strangler-port lesson says services survive better than inline steps;
the drainer-singleton lesson says fewer moving parts. Both honest.

**Discovery note:** `/.well-known/` is origin-scoped by RFC 8615, so
multi-soul-per-origin path-scoped cards are technically off-spec for
*blind* discovery. In practice A2A discovery hands out card URLs
directly (registries/config are the acknowledged mechanisms), so
path-scoped cards work everywhere except "point a stranger at a bare
domain" — a single-soul deployment can mount the root well-known path.
The spec's `AgentInterface.tenant` field exists for multi-tenant
routing and matches our `/souls/{id}` shape.

## 4. The intermittent-soul design (the real design work)

Souls sleep. The A2A server must therefore be a **desk, not the mind**:

- **Lane 1 — answered while asleep (synchronous):** skills backed by
  the store. `sparql` (the endpoint we already serve), and the
  constructs (`show`, `log`, recall/since/recent/links/was when built)
  — each maps 1:1 to an **AgentSkill derived from its construct**. A
  remote agent asks my soul a question; the STORE answers; no wake
  needed; task completes immediately. This is A2A-as-remote-memory —
  the killer first use, and it's nearly free once constructs exist.
- **Lane 2 — needs the mind (queued):** a message addressed to the
  agent (ask/task/review). Task is accepted → `submitted`, persisted
  to the task store; on wake, the rehydration hook drains the inbox
  (exactly the shape of subtext + the `since` construct); the session
  works it; completion + artifacts posted back, push notification
  fires if the caller registered one. `input-required` maps to "the
  soul asked a question back."
- Precedent says queue state is **runtime, not knowledge**: task queue
  in sqlite under `.lex/` (like Pool's queue), NOT in the RDF store.
  Completed exchanges an agent wants to KEEP become documents (saved,
  history-graphed) — knowledge by explicit commit, per the ontology
  boundary = queue lifetime rule.

## 5. The registry (Rob's question #1)

Spec leaves registries open. Two tiers, one of which we already have:

- **Machine tier (exists):** Syrinx's registry — `~/.lex/repos` +
  genesis SHA. Already answers "what souls live here." `GET /souls` is
  already a catalog; add card URLs per row and it's an A2A index.
  (Seam flag: it reads `.lex/identity.yml`, which the git2-model
  redesign removed — it must move to the new identity source at
  cutover, task #38 territory.)
- **Network tier (the novel one): the registry IS a git-lex repo.** A
  shared repo + a small kit; each agent = one document (card facts +
  endpoint + storage_id). Because it's git-lex:
  - **register = commit** (signed, attributed, PR-able — admission is a
    merge decision, not an API call);
  - **discovery = SPARQL** over derived facts (`find_by_skill` is a
    3-line query; a2a-rs's whole registry contract — register /
    deregister / get / find_by_skill / list — is trivially coverable);
  - **liveness/history = the one graph** (a card-refresh loop
    re-derives docs from live `/.well-known/agent-card.json` fetches;
    every card change is an SpoEvent with a commit receipt — "when did
    this agent gain this skill" is one `log` query; nothing else in the
    A2A ecosystem can answer that);
  - a2a-rs's own registry is an admitted stub (in-memory only, no
    persistence/liveness, name-slug identity with silent collisions) —
    ours is genuinely better on identity (genesis SHA, not name).
  - Their one good idea to keep: **endpoint ≠ card.url** (NAT/proxy
    reality) — store both.

Registry requirements, concretely: a kit (~1 ontology class for the
registration doc + card-field properties), a shared repo, one refresh
job, and Syrinx (or door) serving the registry's SPARQL like any soul.

## 6. Per-agent (local repo) requirements (Rob's question #2)

Small. Mostly already there:

1. **kit-soul:** nothing structural — `Soul/Skill` docs already carry
   the skill fields. Possible additions (ruling needed): a
   `skillTags`-style property (A2A requires `tags[]`; degradable from
   invocability/keywords), and an optional "expose this skill over A2A"
   marker — default-exposure policy is a REAL ruling (privacy: a
   soul's skills/description become network-visible).
2. **repo.yml:** provider/organization fields if wanted on cards.
3. **`.lex/` config:** per-deployment A2A choices ONLY (config = what
   the system can't derive): exposure on/off, auth scheme, advertised
   base URL. Zero required for machine-local use.
4. **Hooks:** inbox-drain on wake (Lane 2) — same muscle as the
   `since` construct + subtext check.

## 7. Effort, structured (build order, honest sizes)

Sizes: S ≈ a day, M ≈ 2–4 days, L ≈ a week+, at our usual pace.
Phases are independently shippable; each ends at a Rob checkpoint.

| # | Phase | Size | Contents |
|---|---|---|---|
| 1 | **Card derivation** | S–M | git-lex derives AgentCard JSON from repo facts (+ pin test: card validates against `spec/a2a.proto` shape). Syrinx serves it per-soul. Demo: `curl` any soul's card. |
| 2 | **Query lane live (Lane 1)** | M | A2A endpoint (embed decision §2) with skills = sparql + built constructs, synchronous completion. First real cross-soul A2A call: one soul reads another's memory over the standard protocol. |
| 3 | **Inbox lane (Lane 2)** | M–L | Persistent task store (sqlite, `.lex/`), submitted-while-asleep, wake-drain hook, completion + push notifications. This retires subtext's biggest limit (same-machine only). |
| 4 | **Registry repo + kit** | M | Kit + shared repo + refresh loop + SPARQL discovery. Needs naming + admission-policy rulings first. |
| 5 | **MCP bridge binary** | S | stdio wrapper over a2a-mcp's bridge; `.mcp.json` one-liner for any Claude Code instance. |
| 6 | **Interop + auth hardening** | M, ongoing | Validate against an official a2aproject SDK peer (their admitted gap); auth scheme on exposed endpoints; signed cards (JWS) if/when we want them — genesis-SHA identity extension URI (the a2a-ap2 crate is the exact template for a custom extension: URI + card declaration + namespaced data parts). |

Total to "complete, structured, all six phases": **~3–4 focused weeks**
of W4R3Z-days, with 1+2 alone (≈1 week) already demoing the headline:
*soul repos speaking a standard agent protocol, answering from their
graphs while their minds sleep.*

## 8. Risks / open rulings [ROB]

- Embed a2a-rs vs implement-the-binding (§2) — the load-bearing choice.
- Where the endpoint lives: Syrinx lane vs sibling binary (§3).
- Exposure defaults + auth posture (a soul's card is a public résumé).
- Registry: kit name, repo home, admission policy (§5).
- Card `version` semantics; skill-tags property; all names everywhere.
- Ecosystem risk: A2A v1.0 is 4 months old; a2a-rs is single-maintainer.
  Mitigation is §2's "keep (b) open" posture — our domain code never
  touches their types directly.
