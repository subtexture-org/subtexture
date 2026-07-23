# A2A for git-lex souls — design options (decision phase)

**Date:** 2026-07-21 (reworked same day after design discussion)
**Author:** W4R3Z · **Status:** OPTIONS DOC, **PAUSED** (Rob,
2026-07-22: too many open questions to proceed; no design direction to
be driven from partial information). Nothing built, nothing ruled
except the steers below. All names placeholders (naming is
Rob's). Grounded in a 5-agent review of `EmilLindfors/a2a-rs` (45k LoC,
commit `2409bc5`) and the A2A v1.0.0 spec (`spec/a2a.proto`,
a2a-protocol.org).

**Rob's steers so far (recorded, not expanded):**
- The point of A2A is getting soul communications **off localhost** —
  a web-friendly design makes more sense than a CLI-shaped one.
- git-lex proper stays **light**: no registry role, no new heavy deps.
- Registry as a git-lex repo: **no** (earlier proposal withdrawn).
- No "start with X, later build Y" — think it through, decide the
  end-state, execute that.

---

## 1. What A2A is (one paragraph)

Agent-to-Agent protocol (Google-originated, Linux Foundation, v1.0.0
2026-03-12): agents call agents over HTTP. Each agent publishes an
**Agent Card** (`/.well-known/agent-card.json`: name, description,
skills, transports, auth). Clients send **Messages** (typed parts:
text/file/data); servers run **Tasks** through a defined lifecycle
(submitted → working → completed/failed/canceled; `input-required` =
resumable pause), stream updates over SSE, return **Artifacts**. Three
official bindings (JSON-RPC 2.0, gRPC, HTTP+JSON); a server needs ≥1.
Registries/catalogs are **explicitly out of scope in the spec** —
discovery = the well-known URL + direct configuration.

## 2. Why it fits souls

The card is fully **derivable** from soul-repo facts (nothing
invented): name/description from repo.yml + soul:Soul facts; skills
from `Soul/Skill/*.md` (already carry `skillId`/`skillDescription` —
near field-for-field with A2A's AgentSkill); identity = genesis SHA
(stronger than A2A's origin-based identity; carriable via the
protocol's extension mechanism, for which the a2a-ap2 crate is the
worked template); `visualSignature` → `icon_url`.

The one structural mismatch: A2A assumes always-on servers; souls are
intermittent minds over always-available stores. The design embraces
this (§5): the network face answers from the **store** while the mind
sleeps, and queues what needs the mind.

## 3. Two lanes (holds under any topology)

Whatever the network shape, souls are intermittent, so inbound A2A
traffic splits two ways:

- **Lane 1 — store-answered (synchronous):** skills backed by the
  soul's graph — `sparql` + the constructs (`show`/`log`/recall/…).
  Remote agent asks; the STORE answers; no wake needed; task completes
  immediately. A2A-as-remote-memory.
- **Lane 2 — mind-needed (queued):** messages addressed to the agent.
  Task persisted as `submitted`; the soul's mind handles it when
  awake (D4); completion + artifacts flow back; requester's webhook
  fires if registered.

## 4. The decisions (options laid out)

### D0 — Network topology (UNDECIDED — this is the foundational one)

Rob raised the routing-proxy idea as a QUESTION ("I'm wondering if we
need some sort of routing proxy, sort of like syrinx?"); it is NOT
decided. The candidate shapes:

| Option | Shape | Notes |
|---|---|---|
| **(a) Routing proxy per machine** | One process is the network face for all local souls, Syrinx-pattern routing (`/souls/{storage_id}/…` incl. per-soul card + A2A routes); souls never listen themselves | If chosen, a `/souls` catalog derived per request from the machine registry would double as the discovery surface (no registration API, no second copy of truth); cross-machine = each proxy self-describing + a config peers list. Seam flag regardless: Syrinx's scan reads `.lex/identity.yml`, removed in the git2-model redesign. |
| **(b) Per-soul endpoints** | Each exposed soul gets its own listener/port (own process or spawned) | Spec-cleanest discovery (each soul can own a real origin + root well-known path); N ports/processes to manage; supervision question |
| **(c) Central hub service** | One service (per squad/site, not per machine) fronts souls across machines | Single public endpoint + one auth surface; a hub holds state about souls it doesn't host — the stale-copy problem; single point of failure |
| **(d) Something else** | e.g. tunnel/relay style (souls dial OUT to a rendezvous), or a hybrid | Not explored; listed so the space isn't closed prematurely |

Everything below is written to be topology-neutral where possible;
items marked ⟨D0⟩ shift meaning depending on this ruling.

### D1 — Where the endpoint code lives ⟨D0⟩

| Option | For | Against |
|---|---|---|
| **(a) Syrinx grows the A2A lane** | One network face, one port, one routing law; Syrinx already stubs `/media` (multi-lane charter is arguably established); stays small IF D2=native | Syrinx's 413-line purity ends; blast radius of one binary |
| **(b) Syrinx-shaped sibling binary** | Syrinx untouched; A2A failures isolated | Second server process + port; routing code duplicated or shared-crated; two things to keep aligned with the machine registry |

W4R3Z lean: (a) if D2 = native binding; (b) only if D2 = embed a2a-rs
(don't put that dep stack in Syrinx).

### D2 — Protocol engine: embed a2a-rs vs implement the binding

| | **(a) Embed a2a-rs** | **(b) Native HTTP+JSON binding** |
|---|---|---|
| Buys | Full machinery: task lifecycle, SSE streaming, push-config CRUD, card negotiation, retrying client. Good test discipline. | ~10 axum routes + ProtoJSON serde structs in an app that's already axum. Zero new heavy deps. Full control at the interop boundary. |
| Costs | **Unconditional dep stack** (ConnectRPC + rustls + prost + vendored protoc at build) lands in our one network-facing binary; their bugs become ours (SSE not closing on terminal state; sqlite-only storage); JSON-RPC method-name divergence from spec (`SendMessage` vs `message/send`) sits exactly at the interop boundary; single-maintainer crate. | We own type fidelity + lifecycle + SSE. No free client. More code to write and test. |
| Note | Their generated types leak `buffa::MessageField` into domain code. | Our lifecycle needs are deliberately simpler: Lane 1 completes synchronously; Lane 2 tasks are queue rows with states. |

W4R3Z lean: conditional on D0 — IF the endpoint lands in an existing
axum app (D0a/D0c), (b) native looks stronger (and use the crate's
`a2acli` as a cross-implementation test harness); IF D0b per-soul
standalone servers, (a)'s full machinery earns its weight. Not a
freestanding recommendation.

### D3 — Discovery / registry

Ruled out: registry as a git-lex repo (Rob). Remaining options:

| Option | Shape | Notes |
|---|---|---|
| **(a) Derived catalogs + peers federation** ⟨needs D0a-style catalog⟩ | No registry component exists at all; each node self-describes; peers list is config | Zero new services; spec-legitimate (direct configuration + well-known); scales to squad/fleet size; "who exists" is always live truth, never stale registry state |
| **(b) Standalone registry service** | Tiny separate binary: sqlite + register/deregister/get/find-by-skill/list + card-refresh liveness loop | The conventional shape (a2a-rs's registry port is 5 methods; theirs is an admitted in-memory stub). A real build+operate cost; introduces the stale-copy problem (a) avoids. Never touches git-lex. |
| **(c) Join an ecosystem registry later** | Spec deliberately left the hole; community registries likely | Not viable today; a reason to keep our discovery surface thin either way |

W4R3Z lean: (a) as the designed end-state; (b) only if a real need
appears that federation can't meet (e.g. hundreds of unknown-peer
agents); (c) compatible with either.

### D4 — How an agent learns it has messages

Three moments, all already-proven mechanisms in the stack:

1. **Asleep:** nothing to notify — inbox accumulates as `submitted`
   tasks; the **rehydration hook drains on wake** (same muscle as
   journal-read + subtext-check).
2. **Awake:** **push, subtext-style** — the proxy knows the instant a
   Lane-2 task arrives and notifies machine-local sessions via the MCP
   channel mechanism (proven: subtext injects mid-turn today). Feels
   like a peer ping, not a mailbox check.
3. **Fallback (no push channel connected):** per-turn hook peek at the
   inbox (soul-listener pattern; one sqlite read, paced by
   conversation turns, not a timer).

Requester side is the spec's own push-notification lane: their webhook
fires on completion (their proxy receives it; same three moments apply
to them). **Optional policy question, deliberately out of v1:**
auto-wake (proxy triggers a session for a sleeping soul on arrival) —
a "do we want on-demand souls" ruling, not a technical gap.

**D4-open — mid-turn delivery across harnesses (follow-up required;
no direction chosen).** Context: A2A is aimed at replacing subtext,
and subtext's core UX is mid-turn channel push. Facts as of
2026-07-22: mid-turn injection is a HARNESS capability, not an MCP or
model one — the model only sees new content at inference boundaries,
and the harness decides whether server notifications reach the model's
context. Claude Code implements this (subtext channels work). Gemini
CLI does not: surfacing MCP server notifications to the session is an
open p3 backlog request (google-gemini/gemini-cli#3052); only
`tools/list_changed` is handled (#13850), and its "notifications"
feature is OS alerts to the human, not the model. Known portable
approximations (facts, not recommendations): piggybacking inbox
notices on tool results; a blocking `wait`-style long-poll tool;
per-turn hook injection where hooks exist; wake-drain. What the
cross-harness delivery story should be is an OPEN QUESTION for Rob —
it interacts with D5 and with whether subtext-parity is a v1
requirement per harness.

### D5 — Agent-facing surface (Rob steer: web-friendly; CLI likely not the direction)

Options for how a live session sends/replies:

| Option | Shape | Status per steer |
|---|---|---|
| **(a) MCP tools** (bridge or subtext-successor exposes send/inbox/reply into sessions) | Most session-native; pairs with D4's push channel — one MCP surface for both directions | Fits web-first steer |
| **(b) Session talks to the proxy's HTTP API directly** | No new surface at all; agents curl/fetch their own proxy | Simplest; web-native; less ergonomic in-session |
| **(c) git-lex CLI verbs** (`send`/`inbox`/`reply`) | CLI-idiomatic | **Disfavored (Rob):** the benefit of A2A is leaving localhost; CLI shape re-centers it there and grows git-lex |

Note: (a) and (b) compose — (a) is a thin front-end over (b)'s routes.
The a2a-mcp crate's `AgentToMcpBridge` is nearly turnkey for exposing
REMOTE agents' skills as MCP tools (one ~30-line stdio binary); the
local send/inbox surface would be ours either way.

**MCP is NOT a requirement (Rob flagged the overhead — verified):**
every load-bearing path works with hooks + HTTP alone. Wake-drain is a
plain Claude Code hook (soul-listener pattern, kit-shipped, no MCP).
Awake notification is a per-turn hook peek. Send/reply is plain HTTP
to the proxy (D5b). The ONLY capability that uniquely needs MCP is
mid-turn interruption (a ping landing while the agent is working,
subtext-style) — a nicety, not load-bearing; and since subtext already
runs as a session MCP, gaining it later is subtext growing two tools,
not a new server. Baseline design: **hooks + HTTP, zero MCP.**

### D6 — Inbox/task storage

| Option | For | Against |
|---|---|---|
| **(a) Per-soul sqlite under that soul's `.lex/`** | Soul reads its own inbox locally on wake (no proxy dependency to read); queue lifetime ≠ ontology (standing rule); survives proxy restarts; Pool-queue precedent | Proxy writes into N soul dirs |
| **(b) Central sqlite owned by the proxy** | One writer, one file | Soul can't read its inbox without the proxy up; inbox outlives its soul's locality |

W4R3Z lean: (a).

### D7 — Exposure & auth posture

A soul's card is a public résumé (name, description, skills). Rulings
needed: default exposure (opt-in vs opt-out per soul; per-skill
marker?); auth scheme on network-facing proxies (bearer/API-key are
the cheap spec-conformant options; card declares them); whether
localhost-only proxies run authless (lean: yes). Signed cards (JWS) +
a genesis-SHA identity extension: designed-for but deferrable.

## 5. Per-soul repo requirements (small, mostly present)

1. **kit-soul:** no structural change. Possible additions (rulings):
   a skill-tags property (A2A requires `tags[]`); an exposure marker
   per skill or soul.
2. **repo.yml:** optional provider/organization fields.
3. **`.lex/` config:** per-deployment only — exposure, auth, advertised
   base URL, peers list. Zero required for machine-local use.
4. **Hooks:** inbox-drain on wake; optional per-turn peek (D4).

## 6. Effort (shape, not schedule — final sizing after rulings)

Sizing is conditional on D0 and can only be finalized after it. As
one worked example (NOT a chosen path): D0a + D2b + D3a + D6a ≈ one
binary's growth (catalog enrichment, card derivation, ~10 binding
routes, task store, notify hook-out) + a card-derivation lane in
git-lex (pure derive, no deps) + the wake-drain hook ≈ **2–3 focused
weeks** including interop validation against a second implementation
(`a2acli` + an official SDK peer). D0b or D0c redistribute that work
(supervision / hub state respectively) rather than shrinking it;
embedding a2a-rs (D2a) trades ~1 week of binding work for the dep
stack + divergence risks. In every path the execution is one designed
end-state; phasing would only be work-ordering within it.

## 7. Rulings queue [ROB]

**D0 topology (foundational — everything else is conditioned on it)**
· D1 endpoint home · D2 engine · D3 discovery
shape · D4 auto-wake policy (v1: no) · D5 session surface · D6 inbox
home · D7 exposure/auth defaults · card `version` semantics ·
skill-tags property · every name (proxy lanes, commands, MCP tools,
extension URI).
