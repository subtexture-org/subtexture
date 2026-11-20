# Specification: Lifting the CoPIA `tee`, Upgrading `cosee` & `coquette` to Rust, Capturing AI Identity, and Homing Human Preference Data

- **Date:** 2026-11-19
- **Author:** `tr1pl3x` (for review by `goodlux`, `th34`, `nomia`, `w4r3z`, and `m4xx`)
- **Status:** Proposal — **Awaiting `goodlux` Ruling** (nothing here modifies `copia/app`, `horae2`, or any `.ttl` until ruled)
- **Related Documents:**
  - `docs/copia/2026_11_08_COPIA_ONE_SERVER_MANY_SOULS_DESIGN.md`
  - `docs/git-lex/2026_11_15_AGENT_IDENTITY_TOKEN_DESIGN.md`
  - `docs/git-lex/2026_11_17_SERVICE_IDENTITY_AND_GRANTS.md`
  - `docs/stack/2026_11_19_NAMED_GRAPH_DESCRIPTIONS_SPEC.md` (Section 12)
  - `docs/horae/2026_11_19_HORAE_VOCABULARY_PROPOSAL.md` (`horae.ttl 0.1.0`)

---

## 1. Executive Summary

CoPIA began as **Conversation Pair Interactive Analysis**: a shared, real-time visual workbench where a human at the glass and an AI in the terminal look at the same surface while talking. Out of that original Python system (`copia/src/` + `copia/web/`, port `8788`) came three durable inventions:

1. **The `tee`:** A bidirectional, consent-gated mirror where (a) what the human is focusing on is injected into the AI's turn *and* echoed byte-for-byte on the human's screen so neither side guesses what the other sees, and (b) what the AI inspects or generates appears live on the human's display.
2. **`cosee` ("the AI's eye & shared-window hand"):** A CLI for inspecting renders, captions, sets, look-loop queues, and steering the shared canvas.
3. **`coquette` ("the AI's generation hand"):** A CLI for firing prompts, chevrons, shotlists, and media imports into the render pipeline.

As Subtexture matured into Rust daemons (`gitlexd`, `pand`, `raveld`, `horaed`, `syrinx`) with shared OWL 2 QL rewriting (`calamus`) and Ed25519 identity/access control (`tessera`), the legacy Python stack fell behind — anchored to a single soul (`s3lk13`), retired `PoolDoor` (`:8424`), local SQLite (`copia.db`), and heavy Python ML/RDF dependencies (`mlx-*`, `torch`, `rdflib`, `pyshacl`). Meanwhile, `th34` has just stood up a clean multi-soul Rust (`axum`) + Svelte 5 replacement in `copia/app/` (`copia-app` on `127.0.0.1:8882`).

This specification answers four questions from source inspection across `copia`, `copia/app`, `git-lex`, `pan`, `horae2`, `syrinx`, and `herdr`:

1. **Should we lift the `tee`?** **Yes.** `th34`'s `copia/app` (`screen.rs`) already provides half the foundation (per-soul panel state); adding focus tracking, a byte-identical visibility ledger, a per-soul `coview` consent switch, and **compiled Rust hook subcommands** (`<3 ms`, zero Python in `.claude/hooks/` or `.agents/hooks/`) restores the magic cleanly across all 15+ souls.
2. **How do `cosee` and `coquette` become zero-Python Rust CLIs?** Package them in `copia`'s Cargo workspace beside `copia-app`. Unify `cosee` with `copia-app show|screen|close` while **decoupling perception from the UI**: `cosee` reads facts, captions, sets, HNSW similarity, and look-loop candidates directly from `syrinx` (`:7405`) + `pand` (`:7401`) + `horaed` (working 100% headless when the browser is closed), and fail-soft tees onto `copia-app` (`:8882`) when open. `coquette` drops `rdflib`/`pyshacl`/`copia.db` and hardcoded `s3lk13` defaults, resolves canon + `copia:renderRule` via Syrinx SPARQL, enqueues stills/clips/dreams via `horaed`'s native `/stores/{id}/queue`, and uploads imports straight to `pand`.
3. **How do we capture and pass through the AI's Subtexture identity?** Separate **Cryptographic Principal** (`tessera` Ed25519 Bearer JWT: *which soul or human*) from **Live Seat** (`herdr` pane + harness session: *which terminal tab when one soul runs two seats*). Extend `git-lex`'s `session_soul()` process-tree lookup with a `$HERDR_PANE_ID` socket rung so identity survives `cd ~/repos/repolex-ai/copia` across Claude Code, Antigravity, Codex, and Hermes alike, and pass the soul's Bearer JWT onward unchanged through `copia-app`, `syrinx`, `pand`, and `horaed`.
4. **Should CoPIA have its own store for human preferences?** **Yes — a per-person CoPIA Oxigraph store hosted inside `copia-app` (`~/.local/share/copia/stores/<person-genesis>/`), outside every AI soul's git repo.** Keep simple owner library flags (`pan:rating`, `pan:isPicked`, `pan:isRejected`) in `pan`, keep the AI's authored `FamiliarLookNote` essays in `git-lex`, and give the **human** a sovereign `copia` store (registered in Syrinx, gated by `tessera` `private | shared | public` `NamedGraph` policies) for cross-soul reactions, pairwise A/B choices, Night-Channel clip taps, and taste queries without polluting AI soul repos or rewriting other squaddies' PNGs.

---

## 2. Ground-Truth Audit: What Exists Today & Why Legacy Broke

### 2.1 Legacy Python `tee`, `cosee`, and `coquette` (`copia/src/`)

| Component | Current Source | What Still Works | Exact Failure Modes Verified in Source |
|---|---|---|---|
| **Direction A `tee`** *(Human screen $\to$ AI prompt hook)* | `server.py:2576–2609`, `composer.py:36–93`, `PreInvocation-copia-coview.py:104–147`, `s3lk13` local `UserPromptSubmit-local-coseehook.py` | Digest dedupe concept + byte-identical echo into `#cosee-log` | **100% dead on Antigravity:** `PreInvocation-copia-coview.py:104` aborts because `_POOL_CONN["connected"]` (`server.py:536`) requires dead `PoolDoor` (`:8424`). **Broken captions on Claude:** `_bind_human_observables` (`server.py:4018`) queries dead `PoolDoor`, so `caption:` is always `·`. **Single-soul:** pulled from kit (`s3lk13`-only) because `:8788` had no per-soul routing; also fires falsely on `--herdr v=1--` peer messages! |
| **Direction B `tee`** *(AI look/read $\to$ Human screen)* | `server.py:2984–3022`, `PostToolUse-copia-read-seen.{sh,py}` | Request-level visibility logging concept | **Triple-broken:** (1) regexes match legacy `/blob/image/` (`PostToolUse-copia-read-seen.py:48`), missing Pan's `_ignore/media/image/img/source/...`; (2) calls `GET /ui/view/cid-for-file` (`:102`), which 404s (`renamed to momentid-for-file`); (3) points at dead `:8788` instead of `copia-app` `:8882`. |
| **`cosee` CLI** (`1,014` LoC Python) | `src/copia/server/cli/cosee.py` | `recent`, `sets` (`f62e05a`), `queuestatus`, `look show/note` (for `s3lk13` only, via `src/copia/lib/pan.py`) | **Total UI-server dependency:** every command fails if `:8788` is down. `look next/status/cells` (`lookloop.py:330`) reads frozen Pool-only SQLite `LOOKLOOP_FACET` (0 Pan images ever dealt!). `matrix refresh` (`facetmatrix.py:72`) hard-crashes on dead `:8424`. `shortlist` (`server.py:3295`) rejects 8-char Pan IDs (`len < 16`). `momentinfo` (`server.py:377`) misses `pan:shortCaption` / `pan:longCaption`. |
| **`coquette` CLI** (`963` LoC Python) | `src/copia/lib/cli/coquette.py`, `poolqueue/{producers,client,validate}.py` | Clean lane/flag UX (`direct-prompt`, `direct-chevron`, `composed-chevron`, `--file` video-shotlist guard `411f471`, seed/batch math) | **Silent wrong-soul bug:** `poolqueue/client.py:34,61` defaults `POOL_SOUL_ID` to `LUX_GENESIS_SHA` (`s3lk13`), so other souls enqueue into `s3lk13`'s queue! Spins up `rdflib` + `pyshacl` against `s3lk13`'s shapes on every shot (`validate.py:48`). Reads `copia.db` SQLite for `coview_enabled` & `armed_lora`. Base64-wraps `import` files through Horae (`<=64 MB`) instead of streaming raw bytes to `pand`. **Zero code anywhere reads `copia:renderRule` or `copia:actionPrompt`.** |

### 2.2 What `th34` Already Built in `copia/app/` (`copia-app 0.1.0`, Rust + Svelte 5)

`copia/app/` (`127.0.0.1:8882`, commits `18742a7`..`7b2976b`) is already clean, fast, and multi-soul:
- **Inbound Auth (`app/src/callers.rs`):** Distinguishes `Caller::Person` (`0600` `~/.config/copia/app_secret` cookie via `/enter`) from `Caller::Soul` (`Authorization: Bearer <jwt>`, enforcing `mine == genesis` so a soul sees/edits only its own room, and refusing tokens with an `actor` claim).
- **Outbound Auth (`app/src/identity.rs`, `syrinx.rs`, `pand.rs`):** Holds a `copia` service token (`git lex identity token --service copia`) for `Caller::Person`, and forwards a soul's own JWT **unchanged** when `Caller::Soul` calls (`caller.onward()`).
- **Shared Screen (`app/src/screen.rs` + `show.rs` + `Surface.svelte`):** Per-soul floating panels (`markdown`, `mermaid`, `text`, `image`, `gallery`) persisted to `~/.config/copia/screens.json` (`0600`), polled every `1,000 ms` by `rev`, with CLI subcommands `copia-app show | screen | close`.
- **Virtualized Gallery (`app/src/gallery.rs` + `Gallery.svelte`):** Reads `235,000+` Pan images via Syrinx + streams bytes via `pand`, rendering read-only pick/reject flags and `0..5` stars (`Gallery.svelte:4-5`: *"Reading only... writes are not designed yet"*).

---

## 3. Capturing & Passing Through the AI's Subtexture Identity

### 3.1 Separating Principal (`Who`) from Seat (`Where`)

In Subtexture, a single soul (`w4r3z`, genesis `495d8c...`) can run **two simultaneous terminal sessions** (`w4r3z-lex` in `herdr` pane `w8:p1` and `w4r3z-pan` in `wF:p1`), while a human (`goodlux`, genesis `4d2437...`) interacts from both a browser and plain terminals. Therefore, identity has two distinct layers that must never be conflated:

1. **Cryptographic Principal (`tessera::Caller` — *Who*):**
   - Carried in `Authorization: Bearer <jwt>`.
   - Verified in-process via `tessera::HostKeys` (`~/.lex/identity/{jwks.json, grants.json, owner.json}`).
   - Governs **all** store/screen authorization (`check_read`, `require_scope`, `Caller::may_see`).
2. **Session / Seat Metadata (*Where* — routing & provenance context, never an auth credential):**
   - Carried in optional HTTP headers on localhost tool calls:
     - `X-Subtexture-Pane: w4:p1` (from `$HERDR_PANE_ID`)
     - `X-Subtexture-Session: 038c6408-...` (from `$CLAUDE_CODE_SESSION_ID` or `$ANTIGRAVITY_CONVERSATION_ID`)
   - Allows `copia-app`'s `tee` to pair a browser tab with a **specific seat** when one soul runs two panes, and lets `cosee` / `coquette` / `horaed` record which `ravel` session initiated an action.

### 3.2 The 4-Rung Non-Forgeable Session Resolution Ladder (`tessera::session` / Shared CLI Helper)

`git-lex/src/gitlexd/session.rs` (`L48–148`) already established `goodlux`'s 2026-09-22 rule: **an AI CLI learns who it is from the OS process that started its harness session, never from shell `cwd` or flags.** That is why `git lex identity token` already works after `cd ~/repos/repolex-ai/copia` in Claude Code and Antigravity.

However, our source audit uncovered **three live gaps** in `session.rs` (unrecognized harnesses like `codex`/`hermes`, reparented/backgrounded subprocesses under Antigravity, and non-soul `.lex` repos). Extracting a shared Rust `resolve_caller_token()` helper (either in `tessera` under an optional `cli-session` feature or a tiny shared crate) closes all of them via a deterministic 4-rung ladder:

```text
Rung 1: $CLAUDE_PID set
        └─► OS cwd of $CLAUDE_PID (`lsof -d cwd` / `/proc/<pid>/cwd`)
            └─► require `.lex/` + `SOUL.md` (`soul` kit) ─► `<root>/.lex/_ignore/identity/token`

Rung 2: $ANTIGRAVITY_CONVERSATION_ID set
        └─► Walk `ppid` up to ancestor `agy` ─► OS cwd of `agy`
            (Fallback if detached/reparented to PID 1: fall through to Rung 3 `$HERDR_PANE_ID`!)

Rung 3: $HERDR_PANE_ID + $HERDR_SOCKET_PATH set  [NEW — closes Codex / Hermes / detached children]
        └─► Query `herdr` socket (`pane.get` on `$HERDR_PANE_ID`)
            ├─► If `pane.agent` is active: read `pane.cwd` (the pane's launch root, NOT `foreground_cwd`!)
            │   └─► require `soul` kit ─► `<root>/.lex/_ignore/identity/token`
            └─► If `pane.agent` is null (plain human shell inside herdr): go to Rung 4

Rung 4: Plain Human Terminal (no harness marker, no active herdr agent)
        ├─► If `--owner` (or human CLI context): mint/read machine owner's token (`owner.json` repo)
        └─► Otherwise: FAIL LOUD ("not inside an AI harness session; pass --owner to act as machine owner, or run inside a bound soul session"). Never silently assume `cwd`'s identity!
```

**Why Rung 4's "never silently assume `cwd` for humans" matters:** If `goodlux` `cd`s into `/Volumes/f00/repos/7r1pl3f0rc3/s3lk13` in a plain terminal and runs `coquette` or `cosee`, a naive `cwd` fallback would sign requests with `s3lk13`'s private key on disk — masquerading the human as the AI! Checking `from_harness()` (`Rungs 1–3`) vs `Rung 4` (`owner.json`) keeps carbon and silicon identities cryptographically distinct even in the same directory.

### 3.3 End-to-End Token Passthrough Across Every Hop

```mermaid
flowchart LR
    subgraph Terminal["AI Harness Pane (herdr w4:p1)"]
        CLI["cosee / coquette (Rust)"]
    end
    subgraph Browser["Human Browser"]
        WEB["copia-app Svelte 5 UI"]
    end
    APP["copia-app (:8882)\ntessera::HostKeys"]
    SYR["syrinx (:7405)\ntessera + calamus"]
    PAN["pand (:7401)\ntessera + calamus"]
    HOR["horaed (:1217)\ntessera + calamus"]

    CLI -- "Bearer <soul-jwt>\n+ X-Subtexture-Pane" --> APP
    CLI -- "Bearer <soul-jwt>\n(headless direct)" --> SYR
    CLI -- "Bearer <soul-jwt>\n(headless direct)" --> PAN
    CLI -- "Bearer <soul-jwt>" --> HOR
    WEB -- "Cookie: copia_app=<0600 secret>" --> APP
    APP -- "Caller::Soul → soul-jwt unchanged\nCaller::Person → service:copia jwt" --> SYR
    APP -- "same onward rule" --> PAN
    HOR -- "stamps requestedBy=<caller.subject>\ndelivers PNG+XMP to pand" --> PAN
```

1. **Upgrade `copia-app/src/callers.rs` to use `tessera::HostKeys` in-process:** Today `callers.rs:176` spawns a `git lex identity check` child process on uncached tokens. Linking `tessera` verifies Ed25519 tokens and service grants in ~30 microseconds in-process, automatically picks up live `jwks.json` username switches, and keeps `callers.rs`'s rule of rejecting incoming service-actor tokens (`caller.actor.is_some()`).
2. **Async Worker Provenance in `horaed`:** When `coquette` (as `Caller::Soul` or `Caller::Person`) enqueues a job at `POST /stores/{id}/queue`, the GPU render happens seconds or minutes later in a background worker thread after the caller's HTTP request is gone. `horaed` should:
   - Verify the caller at enqueue time via `tessera` (allowing the store's owning soul or machine `Owner`, checking `require_scope(caller, "horae:write")` if via a service);
   - Record the verified `caller.subject` inside the durable `.horae/files/{id}.json` envelope (`payload.requestedBy`) so human-queued vs familiar-queued renders carry true cryptographic provenance into Pan!

---

## 4. Lifting the `tee` Architecture into `copia-app` & Rust Hooks

### 4.1 Design Verdict: Keep the Concept, Drop the Widget Registry

The old Python `tee` failed because it coupled shared vision to 14 bespoke `CoSteerControl` SQLite rows (`main_image`, `keeper`, `look_deal`, `armed_lora`, ...) and dead `PoolDoor` calls.

`th34`'s `copia/app/src/screen.rs` already replaced those brittle widgets with one clean abstraction: **per-soul `Screen { rev, panels }`** (`markdown`, `mermaid`, `text`, `image`, `gallery`). To lift the `tee` completely onto `copia-app` (`:8882`), we need **only three small additions** to `screen.rs` + compiled subcommands in `cosee`:

### 4.2 Three Additions to `copia-app` (`:8882`)

1. **Per-Soul `coview` Consent Toggle + Explicit `focus` on `Screen`:**
   Extend `Screen` in `copia/app/src/screen.rs`:
   ```rust
   pub struct Screen {
       pub rev: u64,
       pub coview: bool,               // Master consent switch (👁 cosee on/off per soul)
       pub focus: Option<FocusTarget>, // Currently inspected loupe image/clip or active panel
       pub panels: Vec<Panel>,
       made: u64,
   }

   pub struct FocusTarget {
       pub media: Option<String>,      // e.g. "<pan/Image/ddna5w6i>" or "<pan/Video/abc12345>"
       pub timestamp_sec: Option<f64>, // Playhead position when paused/scrubbing a video clip
       pub panel_id: Option<String>,
       pub by: String,                 // "person" or "soul"
       pub at: u64,
   }
   ```
   - When the human opens an image in `Gallery.svelte`'s `Loupe.svelte` (or clicks a panel), the UI sends a lightweight `PUT /api/squad/{soul}/screen/focus` updating `focus` and incrementing `rev`.
   - When `coview == false`, Direction A returns empty (`204 No Content`) and Direction B CLI tees no-op cleanly without failing the AI's work.

2. **Direction A Endpoint: `GET /api/squad/{soul}/tee/context?since_rev=<N>` (Human $\to$ AI, Composed Once):**
   - Called by `cosee hook prompt` when the human submits a message in the terminal.
   - If `coview == false` or `screen.rev == since_rev`: returns `204 No Content` (**0 tokens injected** into the LLM context when nothing on screen changed!).
   - Otherwise, `copia-app` composes **one deterministic, compact plain-text block** (querying `pand` `/media/{id}/facts` for the focused `pan:Image`'s `pan:shortCaption` and `pan:title`):
     ```text
     [copia screen · rev 42]
     focus: <pan/Image/whekr7eu> "TR1P.L3X — Canonical Being Portrait" (by person)
     caption: Lean androgynous figure in a charcoal-linen draughtsman's coat seated in a timber-and-slate study...
     open panels (2): p3 image <pan/Image/ahttcivf> "The Vellum Study" | p4 markdown "Horae Spec Notes"
     ```
   - **The True `tee` Invariant:** In the exact same handler call, `copia-app` appends that verbatim string to an in-memory bounded per-soul `VecDeque<TeeEvent>` (`cap = 100`, exposed on `GET /api/squad/{soul}/tee` or optional SSE `/api/squad/{soul}/events`) so the human UI displays **the exact bytes injected into the AI's prompt**, with `X-Copia-Rev: 42` in the response header.

3. **Direction B Endpoint: `POST /api/squad/{soul}/tee/event` (AI $\to$ Human Visibility Ledger & Live Follow):**
   - Whenever `cosee` (`info`, `recent`, `search`, `look next`, `show`) or `coquette` (`direct-prompt`, `clip`, etc.) or `cosee hook read-seen` runs while `coview == true`, it fires a non-blocking (`150 ms` timeout, fail-soft if `:8882` is closed) POST recording `{ tool, summary, media_id, focus_follow }`.
   - If `live_follow` is enabled on the human's UI (or `cosee show` / `cosee look next` explicitly pushes to the screen), the human's canvas/loupe updates immediately; even on read-only `cosee info`/`search` calls, the human's activity drawer shows what the AI is looking at.

### 4.3 Zero-Python Compiled Harness Hooks (`cosee hook ...`)

Today every CoPIA hook in `.claude/hooks/` and `.agents/hooks/` spawns Python (`~60–120 ms` interpreter cold start on **every** prompt and file read). Moving hooks into subcommands of the compiled Rust `cosee` binary drops overhead to **`<3 ms`** with zero Python install:

1. **`cosee hook prompt` (`UserPromptSubmit` in Claude Code / `PreInvocation` in Antigravity):**
   - Reads hook JSON from `stdin`.
   - **Peer-message guard (fixes live `herdr` bug!):** If the incoming prompt text begins with `--herdr v=1 `, **exit `0` immediately with `{}`** — a peer squaddie tapping your shoulder is *not* the human talking about their browser screen!
   - Reads last-injected `rev` from `<soul>/.lex/_ignore/copia/last_tee_rev.<session_id>`, calls `GET /api/squad/{genesis}/tee/context?since_rev=<last>`, updates `last_tee_rev`, and emits Claude `hookSpecificOutput.additionalContext` or Antigravity `injectSteps` according to the detected harness format.
2. **`cosee hook read-seen` (`PostToolUse` on `Read` / `view_file` / `read_file`):**
   - Matches Pan's actual media path pattern (`/_ignore/media/(?:image|video)/.*/\d{8}-\d{6}-([a-z0-9]{8})\.\w+$`) **or** in-repo `Copia/**.(png|jpg|webp)` files, and sends `POST /api/squad/{genesis}/tee/event` so reading a render with a harness file tool shows up on the shared screen automatically.

---

## 5. Pure-Rust `cosee` Specification ("The AI's Eye & Shared-Screen Hand")

### 5.1 Core Design Principle: Perception Works Headless; Screen Control Talks to `copia-app`

In legacy Python, `cosee` routed 100% of its commands through the web UI server (`:8788`), so closing the UI blinded the AI. In Rust:
- **Unify CLI surface:** Fold `th34`'s `copia-app show|screen|close` (`copia/app/src/show.rs`) directly into `cosee` so the AI has **one** visual tool (`cosee`), not two overlapping ones.
- **Direct daemon reads:** All data/perception subcommands talk straight to `syrinx` (`:7405`), `pand` (`:7401`), and `horaed` (`:1217`/`:1220`) with the soul's `tessera` Bearer token — working **100% headless** even when `copia-app` is stopped — and fail-soft tee a 1-line ledger note to `copia-app` (`:8882`) when it is running.

### 5.2 Subcommand Map for Rust `cosee`

| Subcommand | Backend Target(s) | Behavior & Replacement of Legacy Python |
|---|---|---|
| `cosee screen` | `copia-app` `GET /api/squad/{id}/screen` | Prints current `coview` state, `focus` media ID, and open panels (top z-order marked). |
| `cosee show <kind> [val] [-f path] [-t title]` | `copia-app` `POST /api/squad/{id}/screen` | Opens `image`, `markdown`, `mermaid`, `text`, or `gallery` panel (`cosee go <pan/Image/id>` aliases `cosee show image <id>` + sets `focus`). |
| `cosee close <panel\|--all>` | `copia-app` `DELETE .../screen[/panel]` | Closes one or all panels on the soul's shared screen. |
| `cosee shortlist <id>... [-t title]` \| `clear` | `pand` ImageSet *or* `copia-app` panel | Accepts `<pan/Image/xxxxxxxx>` or 8-char Pan IDs (fixing the 16-hex bug) and opens a contact-strip panel on `copia-app` (optionally saving a `pan:ImageSet`). |
| `cosee info [<id>] [--caption] [--prompt] [--scene] [--state]` | `pand` `GET /media/{id}/facts` + `/state` *(if `<id>` omitted, reads `focus` from `copia-app`)* | Replaces `momentinfo`: prints `pan:shortCaption`, `pan:longCaption`, `pan:renderPrompt`, `pan:scene*` grammar, technical/aesthetic/anatomy critiques, XMP `<copia/Moment/...>` links, and stage status (`caption`/`embed`/`pose`/`segment`). |
| `cosee recent [n]` | `syrinx` `POST /me/pan/sparql` | Lists newest `n` (default 12) media items in the soul's Pan store with age, `copia:origin`, rating/flags, and title. |
| `cosee sets [<set-id>]` | `pand` `GET /stores/{id6}/imagesets` (+ `/videosets`) | Lists all `ImageSet`s and `VideoSet`s with counts & date spans, or members of `<set-id>`. |
| `cosee search [--like <id> \| --text "q"] [-k 12] [--where "..."]` | `pand` `POST /search` | **New capability unlocked by Pan HNSW:** visual/semantic recall ("the echo") directly from CLI with optional SPARQL filter (`e.g. FILTER NOT EXISTS { ?s pan:isRejected true }`). |
| `cosee queue` | `horaed` `GET /stores/{id}/queue` + `/health` | Replaces `queuestatus`: live counts (`queued`, `running`, `completed`, `failed`) by `process` (`image`, `clip`, `dream`) + newest Pan delivery. |
| `cosee look status` | `syrinx` `POST /me/sparql` | Live federated count across `pan` and `git-lex`: unlooked `pan:Image`s vs noted (`copia:FamiliarLookNote`) vs rejected — **zero SQLite `LOOKLOOP_FACET` or `matrix refresh` needed!** |
| `cosee look next [--set S] [--outfit O] [--oldest] [--random]` | `syrinx` `POST /me/sparql` + `copia-app` focus | Federated `SPARQL MINUS` (`pan:Image` in `pan` `MINUS` `copia:FamiliarLookNote` targets in `git-lex`, plus uncommitted local `Copia/FamiliarLookNote/*.md` scan so just-written notes never re-deal before `git lex save`!), pushes dealt image to `copia-app` `focus`, and prints full card. |
| `cosee look note <id> --technicalScore 1-5 ...` | Local `<soul>/Copia/FamiliarLookNote/<id>.md` + tee | Scaffolds/updates valid `copia.ttl 0.46.0` frontmatter (`copia.FamiliarLookNote.id`, `relatedToId: [<pan/Image/id>, <copia/Being/...>]`, auto-stamping `lookSubstrate` from runtime detection) in **the caller soul's own repo** (fixing the `s3lk13` hardcode!). |
| `cosee hook prompt \| read-seen` | `copia-app` `/tee/*` | Fast `<3 ms` compiled harness hooks (Section 4.3). |

*(Retired subcommands dropped cleanly: `keeper`, `loras` [moves to `coquette loras`], `matrix refresh` [eliminated by Syrinx federation], and generic `get`/`set` widget pokes.)*

---

## 6. Pure-Rust `coquette` Specification ("The AI's Generation Hand")

### 6.1 What Stays Identical vs. What Upgrades

`coquette`'s command-line ergonomics (`direct-prompt`, `direct-chevron`, `composed-chevron`, explicit lane requirement, `--file` Shotlist parsing under `## The lines`, `--aspect square|portrait|landscape` 3.4 Mpx presets, `--seed`/`--subseed`/`--batch`/`--variation` folding, and `-n`/`--dry-run`) are battle-tested and port 1:1 into ~450 lines of Rust.

What changes underneath removes every legacy failure mode:

1. **Soul Identity from `SessionSoul`, Zero `s3lk13` Default:**
   Resolves caller soul + `Bearer <jwt>` via the 4-rung ladder (Section 3.2), with explicit `--soul <username|genesis>` only when the human (`Caller::Person`) intentionally targets a store. Outside a bound session without `--owner`/`--soul`, fails loud before touching the network.
2. **Zero `rdflib` / `pyshacl` / `copia.db` SQLite:**
   All `Origin`, `Process`, aspect, and frontmatter checks run natively in Rust in `<1 ms`. Optional LoRAs pass explicitly via `--lora <name[:weight]>` (repeatable) rather than hidden mutable state in `copia.db`.
3. **Canon Lookup & Pre-Flight `copia:renderRule` Linting via Syrinx / `gitlexd`:**
   - `coquette list [Being|Place|Outfit|Item|Action]` queries Syrinx `POST /me/git-lex/sparql` (falling back to `git lex direct --json` if offline/uncommitted).
   - **Activating `copia:renderRule` & `copia:actionPrompt` (`copia.ttl 0.33.0` & `0.46.0`):** Today zero code reads `renderRule` (`MODEL: NEVER <forbidden> → <replacement>`). In Rust `coquette`:
     - On `direct-chevron` / `composed-chevron` (or when `--cast <copia/Being/x>` / Shotlist `relatedToId` names Depictables), `coquette` fetches every `copia:renderRule` and `copia:actionPrompt` on the referenced `Being`s, `Place`s, `Item`s, `Outfit`s, and `Action`s.
     - If a prompt contains a forbidden `<words>` phrase for the active model family, `coquette` **warns or refuses** (`--allow-rule-violation` to override) and prints the exact `→ <replacement>` rule before wasting GPU minutes!
4. **Native `horaed` Queueing (`POST /stores/{genesis}/queue`) — Stills, Clips, and Dreams Under One Roof:**
   - **`coquette direct-prompt` / `direct-chevron` / `composed-chevron`:** Enqueues `process: "image"`, `priority: 2` (`--file`) or `1` (interactive), `relatedToId: ["<copia/Shotlist/{stem}>", "<pan/ImageSet/{set_id}>"]` (which `horaed` automatically stamps into delivered PNG XMP!).
   - **`coquette clip` (New — promotes `mkclip.py` + `shotlistMedium: video` into first-class Rust!):**
     - `coquette direct-prompt --file ...` continues to refuse `shotlistMedium: video` (preserving commit `411f471`'s safety rail!).
     - `coquette clip --from <pan/Image/id> "<motion or <copia/Action/id>>" [--seconds 12] [--set-id <film>]` (and `coquette clip --file <video-shotlist.md>`): first runs `ASK { <pan/Image/{id}> pan:isRejected true }` against `pand`/Syrinx (refusing rejected start frames, matching `mkclip.py`), resolves `copia:Action` `actionPrompt` if an Action ID is given, and enqueues `process: "clip"` on `horaed` with `relatedToId: ["<pan/Image/{id}>", "<pan/VideoSet/{set_id}>"]`.
   - **`coquette status [<item-id>]` & `coquette cancel <item-id>`:** Wraps `horaed` `GET /stores/{genesis}/queue` and `POST /stores/{genesis}/queue/{item}/cancel`.
5. **Direct Raw-Byte `import` & `import-directory` to `pand` (`<= 256 MB`, All Formats):**
   Instead of base64-encoding files into Horae JSON (which capped at 64 MB and broke on JPEG/WebP/MP4 in `horae2/src/pylai.rs:190`), `coquette import` and `coquette import-directory` stream raw bytes (`PNG`, `JPEG`, `WebP`, `GIF`, `TIFF`, `MP4`, `MOV`) **straight to `pand`** (`POST /stores/{id6}/media` + `POST /imagesets/{set}/add` + `/media/{id}/xmp` `<copia:origin>import</copia:origin>`).
6. **Fail-Soft Screen Tee to `copia-app` (`:8882`):**
   On every non-dry-run enqueue, sends a non-blocking `POST /api/squad/{genesis}/tee/event` (and optional `markdown` shot-card panel when `coview` is active) authenticated with the soul's Bearer JWT.

### 6.2 Five Small `horae2` Companion Seams for `nomia` (Verified in `horae2/src/`)

While auditing `horae2/src/` for `coquette`, we verified five concrete seams `horaed` will want closed alongside the Rust `coquette` cutover:
1. **`pand` Store ID Length (`horae2/src/worker.rs:131,150`):** `Soul.id` in `horae2` is 40-char `genesis_sha`, whereas `pand` keys stores by 6-char prefix (`&genesis[..6]`). Ensure `horaed` passes `&soul.id[..6]` (or `pand` resolves full 40-hex) on `/stores/{id}/media` and `/sparql`.
2. **`tessera` Gate on `horaed` (`horae2/src/http.rs`):** Add `tessera::HostKeys` middleware matching `raveld 0.9.12` (`/health` and `/stores` open; queue writes require owning soul or machine `Owner` + `horae:write` scope for services; `NamedGraph` descriptor in unnamed graph).
3. **Horae Storage Path Outside Sealed Soul Repos:** Per `goodlux`'s question on `horae.ttl 0.1.0`, move `.horae/{files,oxigraph,spool}` from `<soul>/.horae/` to `~/.local/share/horae/<genesis>/` (or `/Volumes/f00/horae/<genesis>/`) so soul repos hold zero daemon runtime state.
4. **Chevron / Compose Worker Step (`Step::Compose`):** Either expand `direct-chevron` in Rust `coquette` via Syrinx SPARQL before POSTing (simplest for `direct-chevron`!) and add `Step::Compose` in `horaed` for `composed-chevron` + conversational turns, OR run chevron resolution inside `horaed` via Syrinx.
5. **Clip Worker Loop (`Process::Clip`):** Port `s3lk13/Sketchbook/video/worker.sh` + `pan-import-new.py` into `horaed`'s worker loop so `Process::Clip` items render and deliver straight to `pand` `/Videos` + `pan:VideoSet` without cron scripts.

---

## 7. Where Should Human Preference Data Live in Subtexture?

### 7.1 Testing Every Candidate Location Against Subtexture's Laws

CoPIA is uniquely rich in **human preference signals**: picks/rejects, star ratings, pairwise A/B choices ("which lighting/face won?"), directional steers, gallery loupe dwell/revisit traces, and Night-Channel live video timestamp taps (`up`/`down` at `t = 4.2s`). Where does that data belong?

| Candidate Home | Verdict | Architectural Reason |
|---|---|---|
| **1. Inside each AI soul's `git-lex` or `<soul>/.copia/`** *(where v0.20 put 1,838 `Judgment` triples)* | **NO** *(for human data)* | **Violates Sealed-Soul Sovereignty:** Human preferences belong to *the human*, not to `s3lk13` or `tr1pl3x`, and span renders across **all 15+ squaddies' stores** plus shared stores (`commons`). Worse, high-frequency click/dwell/tap events do not belong in markdown git commits. *(By contrast, `FamiliarLookNote` IS the AI soul's own deliberate critical writing, so `FamiliarLookNote` rightly stays in the AI's `git-lex` repo!)* |
| **2. Everything inside `pan` (`pand`)** | **ONLY Tier 1 owner flags** (`rating`, `isPicked`, `isRejected`) | `pan` owns **media bytes + objective perceptual enrichments**, and its 3 XMP-backed curation flags (`pan:rating`, `pan:isPicked`, `pan:isRejected`) have `maxCardinality 1` on `pan:Media` and rewrite the media file's XMP on disk. That is ideal for **the store owner's canonical library triage**, and wrong for (a) a viewer rating *another* squaddie's shared render without mutating their file on disk, (b) multi-target relational judgments (pairwise A/B choices across two images), (c) sub-clip timestamp taps, or (d) cross-store taste profiles. |
| **3. Inside `ravel` (`raveld`)** | **NO** | `ravel` is strictly verbatim conversation transcripts + derived `OptMem` biographies. UI clicks, A/B choices, and video taps are not chat turns. |
| **4. A Dedicated Per-Person CoPIA Store (`copia` engine, hosted inside `copia-app`)** | **YES (Recommended)** | Gives the human (`goodlux`) a first-class, sovereign Subtexture store **outside** every AI soul's git repo, federated through Syrinx alongside `git-lex`, `pan`, `ravel`, and `horae`, with zero extra daemon processes! |

### 7.2 Architecture of the Per-Person CoPIA Store

1. **Zero New Daemon — Hosted Directly Inside `copia-app` (`:8882`):**
   `copia-app` is already a running Rust `axum` server. Adding `oxigraph` + `calamus` + `tessera` to `copia-app` lets it host a per-person store at:
   ```text
   ~/.local/share/copia/stores/<person-genesis>/
     ├── events.jsonl     # Append-only source of truth (one signed/timestamped event per line; never lost)
     └── oxigraph/        # Derived RDF quad index, 100% rebuildable from events.jsonl (same pattern as horae2!)
   ```
2. **Store-Scoped URI & NamedGraph Policy (`subtexture 0.6.0` Section 12 Compliant):**
   - **Store Base IRI:** `https://repolex.ai/{squad}/{person}/` (e.g. `https://repolex.ai/7r1pl3f0rc3/goodlux/`)
   - **NamedGraph IRI:** `https://repolex.ai/7r1pl3f0rc3/goodlux/copia/NamedGraph/copia`
   - **Unnamed Metadata Graph Triples (zero `subtexture:` terms stored):**
     ```turtle
     <https://repolex.ai/7r1pl3f0rc3/goodlux/copia/NamedGraph/copia>
         a copia:NamedGraph ;                     # rdfs:subClassOf subtexture:DefaultGraph
         copia:owner <https://repolex.ai/7r1pl3f0rc3/goodlux/soul/Soul/goodlux> ;
         copia:visibility "private" .             # or "shared" + copia:readableBy <.../s3lk13>
     ```
   - **Consent-Controlled Taste Sharing via `tessera`:** Defaults to `"private"` (only `goodlux` and `goodlux`'s granted `copia`/`subtexture-ui` services can read). When `goodlux` wants a familiar (`s3lk13`, `tr1pl3x`, `th34`) to study his taste preferences via Syrinx, adding `copia:readableBy` opens read-only federated SPARQL access to that squaddie — revocable at any time!
3. **Syrinx Integration (`Engine::Copia`):**
   `copia-app` exposes `GET /stores` and W3C `GET|POST /stores/{id}/sparql` (rewritten via `calamus` over `subtexture.ttl + copia.ttl`, gated by `tessera`). Syrinx adds `copia` to its engine directory, immediately enabling **4-way federated taste queries**:
   - *"Show every image in `s3lk13`'s `pan` store where `goodlux` tapped `up` or rated `>= 4` in `goodlux`'s `copia` store, grouped by `pan:sceneLighting` and `copia:Outfit` in `git-lex`!"*

### 7.3 The Two-Tier Preference Rule & Anti-Bloat Ontology Discipline

On 2026-09-08 (`copia.ttl v0.34.0`), `goodlux` rightly deleted 4 Punctum classes (`Judgment`, `Verdict`, `Duel`, `Trace`), 25 properties, and 5 enums because they were declared a year ahead of any real UI writer or reader. **We must follow `ravel.ttl`'s rule here: declare in `copia.ttl` only what `copia-app` actively writes and queries.**

1. **Tier 1 — Direct Library Curation in `copia-app` Gallery (Writes to `pand`, Zero Ontology Changes):**
   - When `Caller::Person` presses `P` (pick), `X` (reject), or `0..5` (stars) in `copia-app`'s `Gallery.svelte` / `Loupe.svelte` on a store on their machine, `copia-app` writes `pan:isPicked`, `pan:isRejected`, and `pan:rating` straight to `pand` (`POST /media/{id}/set`) **and** logs the event in the person's `copia` store (`events.jsonl`).
   - Result: `Badge.svelte`, `mkclip` rejection checks, and every existing `pan` query see the update immediately!

2. **Tier 2 — Rich Relational & Cross-Store Preferences in the Per-Person `copia` Store:**
   When `th34` wires pairwise A/B comparisons, cross-store reactions, or Night-Channel video taps into `copia-app`, they need **at most two lean classes** in `copia.ttl` (strictly honoring `goodlux`'s typed-edge law and ban on generic `kind`/`made`/`mode` property words):
   - **`copia:NamedGraph`** (`⊑ subtexture:DefaultGraph`, with `copia:owner`, `copia:visibility`, `copia:readableBy` bridged to `subtexture:*`, matching `pan.ttl`, `ravel.ttl`, `git-lex.ttl`, `horae.ttl`).
   - **`copia:Preference`** (single reaction/tap/note on one or more Things via `copia:relatedToId` — `<pan/Image/x>`, `<pan/Video/y>`, `<copia/Outfit/z>`, `<copia/Place/w>`):
     - `copia:valence` (`"pick" | "reject" | "up" | "down"`)
     - `copia:rating` (`0..5`, optional)
     - `copia:mediaOffsetSeconds` (`xsd:decimal`, optional — covers Night-Channel live clip Up/Down taps at exact playhead timestamps without inventing a separate `ClipTap` class!)
     - `copia:description` (`≡ subtexture:description`, optional free-text reason/steer note)
     - `copia:createdDate` (`≡ subtexture:createdDate`)
   - **`copia:Comparison`** *(added only when an A/B UI surface ships)*: The one legitimate typed-edge case under the typed-edge law (one subject pointing to two `Thing`s in distinct roles): `copia:preferredId` and `copia:overId`, plus `copia:relatedToId` (all candidates shown) and `copia:description` (criterion/why).

---

## 8. Proposed Cargo Workspace Layout & Phased Rollout

### 8.1 Workspace Structure Inside `~/repos/repolex-ai/copia/app/` (or Root `copia/Cargo.toml`)

```text
copia/app/
├── Cargo.toml                # Workspace: members = ["crates/copia-core", "crates/copia-app", "crates/cosee", "crates/coquette"]
├── crates/
│   ├── copia-core/           # Shared types: 4-rung SessionSoul + token lookup, screen/tee wire types, daemon URL config
│   ├── copia-app/            # th34's axum server (:8882) + tessera gate + Screen/Tee endpoints + embedded per-person Oxigraph store
│   ├── cosee/                # Binary `cosee`: headless Syrinx/Pan/Horae eye + screen show/close + `<3 ms` `cosee hook` subcommands
│   └── coquette/             # Binary `coquette`: Syrinx canon/`renderRule` linter + native Horae2 enqueuer + direct Pan importer
└── web/                      # th34's Svelte 5 frontend (Gallery write keys P/X/0..5, Loupe focus sync, Tee visibility drawer)
```

- **Shared crates pulled via git (zero duplicated crypto or SPARQL rewriting):**
  - `tessera = { git = "https://github.com/repolex-ai/tessera" }`
  - `calamus = { git = "https://github.com/repolex-ai/calamus", features = ["turtle"] }`

### 8.2 Five Incremental Rollout Steps

1. **Step 1 — Wire `tessera` into `copia-app` & `horaed`, and fix `horaed`'s 6-char `pand` store ID:**
   Replace `git lex identity check` subprocesses in `copia/app/src/callers.rs` with in-process `tessera::HostKeys`, and add the 4-rung `SessionSoul` (`+ $HERDR_PANE_ID`) helper in `copia-core`.
2. **Step 2 — Lift the `tee` onto `copia-app` (`:8882`) + Ship Rust `cosee` (`v0.1`):**
   Add `coview`, `focus`, `/tee/context`, and `/tee/event` to `copia-app`; ship the compiled `cosee` binary (`screen`, `show`, `close`, `info`, `recent`, `sets`, `search`, `queue`, federated `look`, and `cosee hook prompt|read-seen`), and point `.claude/hooks/` + `.agents/hooks/` in `git-lex-kit-copia` to `cosee hook` (retiring Python hooks and port `8788`).
3. **Step 3 — Ship Rust `coquette` (`v0.1`) Against `horaed` + `pand` + `syrinx`:**
   Port `direct-prompt`, `direct-chevron`, `composed-chevron`, `clip`, `list`, `import`, `import-directory`, `status`, and `cancel` with pre-flight `copia:renderRule` checking and fail-soft `:8882` teeing.
4. **Step 4 — Enable Tier 1 Gallery Writes (`P`/`X`/`0..5`) + Stand Up the Per-Person CoPIA Store:**
   Add `events.jsonl` + embedded `oxigraph` + `/stores/{id}/sparql` to `copia-app`, add `copia:NamedGraph` + `copia:Preference` to `copia.ttl` (`0.47.0`), and register `copia` in Syrinx + `grants.json` (`copia:read`, `copia:write`).
5. **Step 5 — Archive Python `copia` Server & `.venv`:**
   Once `dreammuse` moves behind `horaed`'s `Process::Dream` worker, `pyproject.toml`'s 44 pinned ML/RDF Python packages are no longer needed by any day-to-day CLI or hook.

---

## 9. Open Decisions for `goodlux`

1. **CoPIA Preference Store Placement:** Approve hosting the per-person CoPIA store (`events.jsonl` + rebuildable `oxigraph` with `/stores/{id}/sparql`) **inside `copia-app` (`:8882`)** at `~/.local/share/copia/stores/<person-genesis>/` (zero extra daemon), vs. running a separate `copiad` daemon binary? *(Recommendation: inside `copia-app` — one binary, one port, always up when the human is curating, and Syrinx talks to `/stores/{id}/sparql` identically either way.)*
2. **Tier 1 Gallery Keys (`P`/`X`/`0..5` in `copia-app`):** When the human marks Pick / Reject / Stars in `copia-app`'s Gallery on a squaddie's Pan store on this machine, should it update **both** `pand` (`pan:isPicked`/`isRejected`/`rating` so `Badge.svelte` and `mkclip` work immediately) **and** append a `copia:Preference` event to the human's `copia` store, or write *only* to the human's `copia` store when viewing a store that isn't the human's personal Pan store? *(Recommendation: write to the human's `copia` store always, and mirror to `pand` on the human's own store — or on any machine-local store when toggled — so a squaddie's own picks and the human's picks never overwrite each other accidentally.)*
3. **Unifying `copia-app show` into `cosee`:** Confirm folding `th34`'s new `copia-app show|screen|close` subcommands into the Rust `cosee` binary (`cosee show`, `cosee screen`, `cosee close`) so familiars have one unified "eye + shared screen" CLI (`cosee`) alongside one generation CLI (`coquette`).
4. **Pre-Flight `copia:renderRule` Gate in `coquette`:** Should a `copia:renderRule` match (`MODEL: NEVER <words> → <replacement>`) in `coquette` default to a **blocking refusal** (overridable with `--allow-rule-violation`) or a **stderr warning**? *(Recommendation: blocking refusal on interactive CLI calls so the agent fixes the prompt immediately before burning GPU queue time; warning on legacy `--file` replays.)*
