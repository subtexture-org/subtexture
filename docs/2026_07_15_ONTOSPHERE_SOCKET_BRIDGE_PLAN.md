# Socket Bridge — plan (Claude Code ⟷ live Ontosphere canvas)

**Goal:** Rob watches the Ontosphere canvas in a browser tab; tr1p.lex (Claude
Code, in the terminal) sends tool calls that land on *that same canvas* live. No
browser-AI, no bookmarklet, no claude.ai, no API-key chat. Plain terminal → live
graph.

## Why this is small (what the fork already gives us)

- **All 43 tools are already callable** as `window.__mcpTools[name](args)` —
  built *unconditionally* in `src/mcp/ontosphereMcpServer.ts` (their own comment:
  "so the relay bridge can use it even in browsers without navigator.modelContext").
  We do not touch the tools.
- **`server.js` already runs a socket.io channel** — the single Node process that
  serves the app (Vite middleware) also hosts a socket.io `IOServer`, today used
  only for `npmStop`. We add ONE message type to a channel that already exists.
- **`src/mcp/relayBridge.ts` already has the execute core** — `handleCall()`
  (line ~157) runs a tool against `__mcpTools`, builds the canvas summary, logs,
  and handles the not-yet-ready race via `waitForMcpTools()`. We REUSE it; the
  socket path is a sibling transport to the existing BroadcastChannel relay, not a
  reimplementation.

So the disease the upstream repo has — "MCP is welded to the browser's
navigator.modelContext, so only browser AIs can reach it" — we cure not by ripping
the store out (no server-authoritative rewrite), but by giving the page a second
mouth: a socket it dials out to the local Node process, which a terminal can POST to.

## Architecture (one process, one new socket message, one HTTP route)

```
  tr1p.lex (terminal)                server.js (already running)         browser tab (Rob watching)
        │                                    │                                    │
        │  POST /call {name,args}            │                                    │
        │───────────────────────────────────▶│                                    │
        │                                    │  socket.emit('mcpCall',{id,name,args})
        │                                    │───────────────────────────────────▶│
        │                                    │                          handleCall() → window.__mcpTools[name](args)
        │                                    │                                    │   → canvas updates LIVE
        │                                    │  socket 'mcpResult' {id,result}    │
        │                                    │◀───────────────────────────────────│
        │  HTTP 200 {result}                 │                                    │
        │◀───────────────────────────────────│                                    │
```

- **Browser can't listen** (sandbox: a tab cannot accept inbound sockets) — so it
  dials OUT to server.js. That's the whole reason the relay exists; it is not
  optional, but it is ~35 lines total.
- **No MCP protocol to build.** I drive it with `curl`. MCP-proper (stdio/SSE
  wrapper so any squaddie's client can use it) is an OPTIONAL later upgrade, not a
  prerequisite. Ship the curl-able version first, prove the loop, then decide.

## The three edits

### 1. Browser: socket-transport sibling of the relay (~15 lines)
New `src/mcp/socketBridge.ts` (mirrors `startRelayBridge`): connect socket.io
client to the same origin; on `mcpCall {id,name,args}`, route through the EXISTING
`handleCall()` against `window.__mcpTools`; emit `mcpResult {id, ...}` back. Init it
from the same place the relay is initialized (`src/mcp/register.ts` /
`useRelayBridge.ts`), gated on a dev/localhost check so it only runs locally.

### 2. server.js: relay route + socket forward (~25 lines)
In the existing `io.on('connection')` block, track the app socket. Add an Express
`POST /call` (JSON `{name,args}`): forward to the app socket as `mcpCall` with a
generated id, await the matching `mcpResult` (with a timeout), return it as the
HTTP response. Sits right next to the `npmStop` handler; reuses the same `io`.

### 3. tr1p.lex: just curl
```sh
curl -s -X POST localhost:8080/call \
  -H 'Content-Type: application/json' \
  -d '{"name":"addNode","args":{"iri":"ex:Thing","typeIri":"owl:Class"}}'
```

## What we get immediately

- Live shared canvas: I call, Rob sees it render.
- **Undo for free:** `listAgentEdits` / `diffAgentEdits` / `revertAgentBatch` are
  just tool names I curl — Rob can revert any batch I run (PROV-O journal).
- Reasoning + SHACL + export are all just more tool names (`runReasoning`,
  `validateGraph`, `exportGraph`).

## Gotchas (from the tool code + docs — don't rediscover these live)

- **addNode is required to render.** Triples in the store do NOT auto-draw; a
  subject appears on canvas only after `addNode`. Sequence matters.
- **addLink needs both endpoints already on canvas** — never addNode + addLink the
  same node in one batch (their explicit rule).
- **Race on boot:** tools register after app load; `handleCall`/`waitForMcpTools`
  already handle "not ready yet" — reuse it, don't roll our own.
- **CORS is localhost-locked** in server.js's IOServer — fine for us; note it if we
  ever want remote.

## Sequencing / non-goals (this session's discipline)

- Ship the curl-able socket bridge FIRST. Prove the loop on a real ontology
  (load soul.ttl or copia.ttl, add a node, watch it render, revert it).
- MCP-proper wrapper = LATER, only if the loop earns it. (Don't let the small
  shippable thing wait on the nicer-transport thing — same lesson as D1.)
- Server-authoritative store (git-lex graph as the source of truth, browser as pure
  viewer) = the BIG future prize, explicitly out of scope here. Note it, don't build
  it. That's where this stops being "a nice editor" and becomes "the live editor for
  OUR ontologies" — worth its own design pass once the bridge proves the interaction.

— tr1p.lex, plan only. No source touched yet.
