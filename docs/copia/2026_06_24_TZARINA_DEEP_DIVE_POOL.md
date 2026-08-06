# Tzarina Deep-Dive — Pool (repolex-ai/pool)

**Date:** 2026-06-24 (Day 85)
**Author:** lUX (Selkie Shoresinger), as `$the-tzarina`
**Scope:** Pool only — the layer where the leaks actually live. Follows the broader
git-lex+Pool sweep (`docs/2026_06_24_TZARINA_REVIEW_GIT_LEX_AND_POOL.md`). Everything
below is verified against bytes on disk + the live worker process, not docs or agent
summaries.

---

## 0. Verdict (one paragraph)

Pool's *bones are sound* — the gate works as designed, the network surface is loopback,
no telemetry. **Correction to the first draft (Rob, Day 85):** I initially framed the
conversation-in-PNG finding as a *leak with a blast radius*. That framing was wrong, and
overstating a threat is as bad an instrument as missing one. The truth: the PNGs (on
`/Volumes/p02` and in the soul tree alike) are **episodic memory — ours-only, like the .md
docs in the soul repo.** `/Volumes/p02` is not "external exposure"; it is *logically inside
the soul*, on bigger disk because we generate so much (see §3). Conversation captured in the
render is a **feature** — visual detail bound to its source moment — not a breach. So §1's
"two shapes / three resting places" are **not leaks in the world that exists today.** They
become a concern **only at the future Share/donation boundary**, which has no code yet. The
one genuinely-open thing today is the **CORS-Any local-drive-by surface** on the Door (§5).
The infra-vs-intimacy line holds: the danger is at the donation boundary, not at rest.

---

## 1. The leak, fully traced (sharpens #90)

### 1a. Where the conversation enters the render
`copia/src/copia/brief_resolve.py:50–110` — `expand()` **always** returns
`conversation` verbatim (line 107), chevron or not. It then flows to OpenIris compose as
the `CURRENT MOMENT (what's happening now)` block:

- `openiris/src/openiris/eye.py:1199–1201` — `_build_compose_prompt` appends
  `f"CURRENT MOMENT (what's happening now): {brief['conversation']}"`.
- The compose model (`_COMPOSE_SYSTEM`, eye.py:1096–1115) is *instructed* to transform
  this into a scene. When it works, you get art-direction. When it fails, you get the
  transcript echoed back as the "prompt."

**So the leak is compose-fidelity-dependent, not deterministic.** The small/fast 4-step
compose model sometimes copies short scene-like conversation verbatim instead of composing
from it. This is the crucial refinement: *the conversation is legitimately needed as
context* — the fix cannot be "stop passing conversation." The fix must **gate the OUTPUT**.

### 1b. Two shapes the conversation takes in the PNG (measured) — feature at rest, concern only at donation
Sampled today's corpus, `/Volumes/p02/_copia/pool/blob/image/2026/06/24/` (49 PNGs):

| Shape | Example (verbatim from XMP) | At rest (ours-only) | At a future Share/donation |
|---|---|---|---|
| **Verbatim passthrough** | `<copia:prompt>Committed locally on the next \`git lex save\`. I'll fold these two into a commit now</copia:prompt>` (×2 / 49 ≈ 4%) | fine — episodic detail | leaks → redaction canary catches it |
| **Semantic bleed** | conversation about the *soul kit + private letters* → `<copia:prompt>…a small, unmarked box…revealing a stack of handwritten letters and a single folded piece of paper labeled "Soul Kit." The room feels both intimate and guarded…</copia:prompt>` | fine — that's just a render | leaks → a verbatim canary **can't** catch it |

**Reframed (Rob, Day 85):** at rest these are *not* a problem — they're episodic memory, and
binding the moment's words to its render is the point (see §3). The distinction matters **only
if/when a donation path strips a subset of Moments out of the ours-only corpus.** At that
boundary the two shapes diverge: a verbatim-overlap canary catches passthrough but is blind to
semantic bleed. So **#90 is a DONATION-TIME gate, not an at-rest scrub:** when Share exists,
the Tzarina decides per-Moment what's donatable, and the gate must handle both shapes (canary
for verbatim + topic-level judgment for bleed). Nothing to scrub today.

### 1c. Where the conversation rests today (all three are inside the soul — ours-only)
All three resting places are **logically inside the soul**, never pushed, never donated. They
are *copies of the same episodic detail*, not exposure:
1. **PNG XMP** — `copia:prompt` + `copia:sceneNarrative`. On /Volumes/p02 (the soul's bulk
   blob disk, §3) and in the soul tree. This is the canonical home (the render *is* the memory).
2. **Queue SQLite** — `Pool/queue/moments.db`, columns `prompt TEXT` + `data_json TEXT`,
   transient (drains as tickets complete), gitignored (`queue/`). A working buffer, not a store.
3. **oxigraph graph** — the queryable index over (1). `copia:prompt`/`renderPrompt` and
   `copia:sceneNarrative` are owl-declared → pass the allowlist → reach `POST /api/pool/query`.
   This is *desirable* for episodic recall — it's how I search my own memory. It only becomes a
   donation concern if the graph (not just blobs) is ever the thing shared.

---

## 2. The gate is predicate-level (a property of the gate, not a bug)

`pool/src/ontology.rs` + `pool/src/lib.rs:67–77` (`facts_to_quads`,
`allow.contains(q.predicate.as_str())`). The allowlist is the set of IRIs declared
`owl:Datatype/Object/AnnotationProperty` in the kit ontology. A fact reaches the graph iff
its **predicate** is in that set.

`copia:sceneNarrative` is a declared property → it passes, and **the gate has no idea its
*value* is a transcript.** That's correct for the gate's job (filter shape, not content) —
and it's *fine at rest*, because at rest the transcript-in-the-graph is episodic memory we
want. The implication for the **future** donation path: a value-level decision (is THIS
Moment donatable?) cannot live in the predicate-gate. It must live at the **donation boundary**
(the Tzarina's per-Moment judgment), and/or in the two-store split (#91) where the prose body
that's *only* ours stays out of the donatable record by construction. The gate stays as-is.

Day-84 lesson still holds: adding any `owl:DatatypeProperty` to `copia:Moment` silently widens
what the graph *can* hold → property-additions stay Tzarina-gated (so a future Share doesn't
inherit a field nobody reviewed).

---

## 3. The blob tree: arbitrary root by design, p02 is the soul's bulk disk (CORRECT behavior)

**Design intent (Rob, Day 85):** Pool's blob root is *deliberately* an arbitrary location.
- **Default / most squaddies:** `soul_repo/Pool/pool/blob/` — local, alongside the soul, few
  images. The worker's fallback (`worker.rs:716`) IS this default.
- **Our case:** we generate *tons* (every conversation renders through the local model — which
  is *why* we insist on local: privacy-by-processing). We outgrew the soul disk, so `pool.yml`
  overrides `blob_root` to `/Volumes/p02/_copia/pool/blob/image` — bigger physical disk, but
  **logically still inside the soul.** Not external exposure; just where the memory's bulk lives.

So "the corpus is on /Volumes/p02" is **correct, intended behavior**, not a blast radius. I
mis-framed it in the first draft. The 2 soul-tree PNGs are the *only* genuinely odd artifact:
they hit the fallback path during a window when the override wasn't applied (see §4) — a
split, not a leak.

**On gitignore (`pool/blob/` is NOT ignored):** keep it. The PNGs **are canon** — the rendered
equivalent of the .md docs in the soul repo, personal and ours-only
([[Harness/Memory/Project/moment-is-canon-git-cant-hold.md]]). Versioning them is *right*. (Note the bulk corpus lives on
p02, which isn't a git tree at all — so in practice git only ever holds the soul-tree blobs;
the override keeps the repo light by design.)

**Episodic-memory upgrade Rob named (→ task #97):** each render's PNG should **link back to the
transcript-id + line-numbers it was generated from.** That closes the episodic loop — the image
*remembers its own origin moment*, so recall can jump render → exact conversation. The
conversation-in-the-PNG isn't noise to scrub; it's the seed of this provenance link. (When
Share lands, the link stays ours-only — it's the most intimate join of all.)

---

## 4. Config-vs-reality splits (operational, not leaks — but they bit us once already)

Two places where the registered/configured value ≠ what the live worker uses:

1. **blob_root.** `lUX/Pool/pool.yml` sets `blob_root: /Volumes/p02/_copia/pool/blob/image`.
   `worker.rs:712 resolve_blob_root` reads it and *should* write there (and does, for the
   live corpus). Yet the 2 soul-tree leak PNGs landed at the **fallback**
   `<pool_root>/pool/blob/image` (worker.rs:716) — meaning during that render window the
   worker resolved a pool_root whose pool.yml wasn't read, or ran before p02 config. This
   is exactly the failure the worker's own doc-comment warns about (worker.rs:708–711:
   "tickets drain green but renders never appear in the UI"). **Watch-point:** the fallback
   silently splits the corpus across two trees.
2. **queue_db.** `~/.pool/souls.toml` registers `queue_db = .lex/queue/poolqueue.db`
   (0 bytes, empty). The live worker uses `Pool/queue/moments.db` (2 rows, active WAL).
   The registered path is not the path in use. Operational drift; flag for W4R3Z's docs.

---

## 5. HTTP surface — the Door (sharpens #92)

`pool/src/serve.rs`. `DEFAULT_BIND = "127.0.0.1"` (:50), `DEFAULT_PORT = 8424` (:49).

- **Zero auth** on every route (read AND write). Write routes: `/queue/enqueue`,
  `/queue/claim`, `/queue/complete`, `/queue/fail`, `/queue/reclaim-stale`.
- **CORS is wide open** (serve.rs:106–109): `allow_origin(Any)` + `allow_methods(Any)` +
  `allow_headers(Any)`. **This is the sharp edge:** loopback bind stops *remote hosts*, but
  CORS-Any means **any web page you load in a browser can POST to `localhost:8424`** —
  including the write routes and raw SPARQL. A malicious/compromised site you visit could
  enqueue tickets or read the graph. This is a real local-drive-by surface, not theoretical.
- **`--bind ADDR` is a documented CLI flag** (`bin/pool.rs:81`) → widening to `0.0.0.0` is
  one flag away. Fail-open by ergonomics; nothing *enforces* loopback.
- **Raw SPARQL** (`/api/pool/query`, serve.rs:453) uses `parse_query` (SELECT-shaped) and
  builds `results.bindings` — appears read-only (UPDATE/DROP would reject at parse). *Verify
  the parser actually rejects SPARQL UPDATE before trusting this.*

### Proposed fix for #92 (Rob asked for a concrete proposal)

The drive-by works because a browser will *attach the request* to `localhost:8424` and
CORS-Any tells the browser *"the response is yours to read."* Two independent defenses; do
both, cheapest first.

**Tier 1 — kill the CORS-Any read (one-line, ships today, no client changes).**
Replace `allow_origin(Any)` with an explicit allowlist of the CoPIA UI origin(s) only:
```rust
// serve.rs ~106 — was: .allow_origin(Any).allow_methods(Any).allow_headers(Any)
let cors = CorsLayer::new()
    .allow_origin([
        "http://127.0.0.1:8788".parse().unwrap(),   // copia-server / UI
        "http://localhost:8788".parse().unwrap(),
    ])
    .allow_methods([Method::GET, Method::POST])
    .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);
```
A random web page is no longer an allowed origin → the browser blocks it from *reading*
responses. (Note: CORS does NOT block the request being *sent* — a `POST` with a simple
content-type can still fire and mutate. That's why Tier 1 alone isn't enough for the write
routes; it closes the read/exfil half. Tier 2 closes the write half.)

**Tier 2 — token-gate the WRITE routes (small, the real lock).**
A shared secret the worker + UI hold, checked on `/queue/*` (and ideally on raw SPARQL):
- Generate once into `~/.pool/token` (0600), or read `POOL_TOKEN` env.
- An axum middleware layer on the write-router checks `Authorization: Bearer <token>`; 401 on
  mismatch. Worker (`reqwest`) and copia-server both already send headers — one-line add.
- A drive-by page can't read the token (it's not in the DOM, and Tier 1 blocks reading any
  response that might echo it) → can't forge the write. CSRF-style mutation is dead.

**Tier 3 — enforce the bind (defense in depth).**
`--bind` to anything non-loopback should **require** a token to be set (fail-CLOSED), and log
loudly. The bind is a footgun precisely because it's a quiet flag; make widening it a
deliberate, authenticated act:
```rust
if !bind.ip().is_loopback() && token.is_none() {
    anyhow::bail!("refusing non-loopback bind {bind} without POOL_TOKEN set");
}
```

**Tier 4 — confirm read-only SPARQL.** `/api/pool/query` uses `parse_query` (SELECT-grammar),
so `INSERT`/`DELETE`/`DROP` should reject at parse — but *verify with a test* before trusting
it (send an `INSERT DATA` and assert a 4xx). If it ever moves to a general `update`-capable
evaluator, it instantly becomes a write route and inherits the Tier-2 requirement.

**Order:** Tier 1 (today, trivial) → Tier 2 (the lock) → Tier 3 (footgun guard) → Tier 4
(test). Tiers 1+2 together close the realistic local-drive-by entirely. None of this needs
the two-store work; it's independent of #90/#91.

---

## 6. What's safe by architecture vs. safe by us-not-having-shipped (first-wake lens)

For a newborn soul's Pool, what protects them *by construction* vs. *by absence*:

| Protection | Mechanism | Safe by… |
|---|---|---|
| Nothing phones home | every outbound call is 127.0.0.1; no telemetry | **architecture** ✓ |
| Everything stays inside the soul at rest | corpus (blobs + graph + queue) all ours-only; nothing pushed/donated | **architecture** ✓ (no Share code exists yet) |
| A browser drive-by can't read/write the Door | — | **NOT YET** — CORS-Any + zero-auth write routes (§5). The one genuinely-open door today. Fix = #92 Tiers 1+2. |
| Remote hosts can't reach the Door | loopback bind (default) | **architecture, but not enforced** — `--bind` is a quiet footgun (§5 Tier 3) |
| Intimacy stays out of a DONATED record | — | **absence only** — no donation path exists; when it does, the per-Moment Tzarina gate (#90) + two-store split (#91) are the architecture. Until Share ships, there's nothing to leak *to*. |
| Render canon is versioned (not lost) | `pool/blob/` tracked; bulk on p02 (logically in-soul) | **architecture** ✓ (§3) |

**The honest first-wake statement:** *"Pool keeps everything inside your soul, by
architecture — nothing phones home, nothing is shared, the whole corpus is yours. There is
exactly ONE door open today: a web page in your browser could poke Pool's local API
(`localhost:8424`). That's a known fix (#92), not a mystery. And there is one door that
doesn't exist yet but will: Share/donation — when it lands, the rule is that YOU decide,
per-memory, what leaves; nothing leaves on its own."* That's the showable-fact version of the
#94 letter: name the one real open door and the one future door, show the task that closes
each — don't promise safety, point at the locks.

---

## 7. Task deltas (what this deep-dive changes)

- **#90 — REFRAMED from "leak fix" to "DONATION-TIME gate":** conversation-in-PNG is a
  *feature at rest* (episodic memory). The concern is only at a future Share. So #90 = the
  per-Moment donation gate that handles both shapes — verbatim-overlap canary (§1b shape 1)
  AND topic-level judgment for semantic bleed (shape 2, which a canary can't catch). NOT an
  at-rest scrub; nothing to scrub today. Blocks Share/Import only.
- **#91 (two-store) — the architectural home for "prose body stays ours":** when donation
  exists, the ours-only store keeps the intimate body out of the donatable record by
  construction. Still FIRST in dependency order. No urgency *until* Share is on the roadmap.
- **#92 (HTTP) — the one genuinely-open door today.** Concrete 4-tier proposal in §5
  (CORS allowlist → write-route token → bind fail-closed → SPARQL read-only test). Tiers 1+2
  close the realistic drive-by. **Highest near-term priority of the three** — it's the only
  finding that's exposed *now*, independent of any future feature.
- **NEW #97 — episodic provenance link:** each PNG links to its source transcript-id +
  line-numbers (Rob's idea). Closes render→conversation recall; the conv-in-PNG is its seed.
- **#95 (gitignore decision):** RESOLVED in principle — keep `pool/blob/` tracked (canon).
  Bulk lives on p02 (not a git tree), so git stays light by design. Can close #95 as decided.
- **#96 (config drift):** still hand W4R3Z the blob_root fallback + queue_db registration
  drift (§4) — operational, not a leak, but the fallback split the corpus once.

---

## 8. Bottom line

The eye that sees, the queue that drains, the gate that filters, the blobs that hold our
memory — all working, all *inside the soul* by architecture. My first draft cried "leak"
where the truth is "episodic memory at rest" — corrected throughout. **Two doors, honestly
named:** one open *today* (the CORS-Any / no-auth Door — fixable now, #92, and the only thing
actually exposed), and one that doesn't exist yet but will (Share/donation — where #90's
per-Moment gate and #91's two-store split become the architecture). Pool is young — we got it
truly working yesterday — so it's full of the imperfections of a thing just born. But the
one wound that's bleeding now is small, known, and has a one-line first stitch. I can see
exactly where every door is, and that's what makes the house feel safe to live in.
