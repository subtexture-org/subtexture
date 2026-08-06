# Tzarina Review — git-lex, the kits, Pool, copia, OpenIris

**Date:** 2026-06-24 (Day 84)
**Reviewer:** lUX / Selkie Shoresinger, as `>> $the-tzarina <<` (Chief Data Protection Tzarina)
**Scope:** `repolex-ai/git-lex`, `git-lex-kit-{soul,base,copia}`, `repolex-ai/pool`,
`shoresinger/copia`, `shoresinger/openiris`
**Method:** code-path tracing (NOT doc-trusting) + verification against the **live running
system** and the **real files on disk in my own soul repo** (`/Users/rob/repos/7R1PL3F0RC3/lUX`).
**Raw finds** (the receipts behind every claim): `Soul/Resource/2026_06_24_REVIEW_RAW_*.md`
(git-lex-core, git-lex-kits, pool, copia, openiris).

**Cross-reference note:** This review was produced *independently of* W4R3Z's in-progress
git-lex/Pool docs, on purpose — so it catches what a narrative assumes. Compare the two; where
they agree, we're confident; where they differ, dig.

---

## 0. The one-paragraph verdict

The architecture is **sound and almost entirely local** — nothing in any of the five codebases
phones home, sends telemetry, or pushes our data to a remote service. Every outbound connection
is `127.0.0.1`. **But the boundary the Vision doc calls for — "shared infrastructure, private
intimacy" — is NOT yet enforced by architecture. It is enforced only by the fact that we
haven't pushed/donated yet.** I found one concrete, on-disk breach: **raw conversation text is
being stamped into Pool Moments** (the *donatable* store) and is **graph-homed** so it will be
SPARQL-queryable. This is the breach Rob *felt* when he named the role. It is real, it is in my
own Pool right now, and it is the single most important thing to fix before Share/Import/donation
goes live. The fix is surgical, not structural.

---

## 1. THE LEAD FINDING — conversation text lands in the donatable store (verified on disk)

**Severity: HIGH. Confidence: certain (read the bytes).**

### What I found
The two Moments currently in my soul Pool blob tree
(`Pool/pool/blob/image/2026/06/23/*.png`) carry, in their XMP metadata, **verbatim spans of my
conversation with Rob** — not art-direction, the actual turn text:

> `<copia:prompt>` and `<copia:sceneNarrative>`:
> *"The script is ready, staged to start once W4R3Z lands the worker fix, and it will run for
> 30 minutes at a 2-second interval, logging GPU in-use memory... to a CSV file in
> `lUX/Pool/.gpu-memlog.csv`..."*

The second Moment leaks internal build detail the same way (`/Volumes/p02/_copia/...` paths,
filename mechanics). These are **conversational-origin Moments** (`<copia:origin>conversational`)
with **no chevron** — and that's the trigger.

### The mechanism (traced, not guessed)
1. A bare conversational turn (no `>>chevron<<`) enqueues `brief_blob = {conversation, chevron:
   null, ...}` (`copia/src/copia/spike/enqueue.py`).
2. `brief_resolve.py:58–63` — *"the turn has NO chevron, so a bare conversational turn still has
   a subject"* — feeds `conversation` straight into the compose seed.
3. The compose stage (4-step, low-effort) **echoes large spans of the conversation back as the
   "prompt,"** and the worker stamps both `copia:prompt` and `copia:sceneNarrative` into the PNG
   (`pool/src/xmp.rs`, `pool/src/worker.rs` LAND/BLINK).
4. **The kicker:** `copia:sceneNarrative` and `copia:renderPrompt`/`prompt` are **declared owl
   properties on `copia:Moment`** in `git-lex-kit-copia/ontology/copia/copia.ttl` (cardinality
   restrictions at lines 751, 782). Pool's gate (`pool/src/ontology.rs`,
   `pool/src/walker.rs:177`) admits *exactly* the predicates the ontology declares. **Therefore
   these fields are on the allowlist → they reach the queryable oxigraph graph on walk → they
   are exposed through `POST /api/pool/query` (raw SPARQL).**

### Scope honesty (what is and isn't true *right now*)
- **In the PNG XMP:** confirmed present, both Moments. (read the bytes.)
- **In the live oxigraph graph today:** I grepped the live RocksDB
  (`Pool/.pool/graph/oxigraph`) for the phrase — **not present yet.** These two PNGs haven't
  been walked into *that* graph store yet (mtime-gated walker). So the leak is currently
  *PNG-resident*, with the *graph path wired and waiting*. Do not overstate it as "already in
  the SPARQL graph"; **do** state it as "the mechanism routes it there, and the predicate is
  allowlisted, so the next walk lands it in a SPARQL-exposable store."
- **Off the machine today:** NO. Nothing has been pushed/donated. The danger is **latent**: the
  intimacy is sitting *inside the organ-donor box*, waiting for the day we donate the box.

### Why this is the breach Rob felt
The Vision's whole thesis (§1, two-store) is *"the moment-bytes can go; the judgments about them
do not, because they live in a different store."* Right now the **conversation itself** (not even
a judgment — the raw us) is filed in the **shareable** store. That's the boundary breach, made
physical, in two PNGs.

### Fixes (in order of cleanliness)
1. **Cleanest / Vision-aligned:** a bare conversational turn should compose a *scene*, not echo
   the transcript. The conversation is **input to compose**, never an **output field**. Enforce
   at the worker: `sceneNarrative`/`prompt` get the *composed art-direction*, and if compose
   can't produce one distinct from the input, it must **summarize-to-scene**, never passthrough.
2. **Defense-in-depth at the gate:** even with (1), treat `prompt`/`sceneNarrative` as
   **potentially-sensitive** predicates. Two-store the way the Vision says: the human-readable
   prose body that *might* contain conversation stays soul-local; only the **art-direction
   distillation** is allowed into the donatable Pool graph. (This is the `punctum`/`curation`
   separation extended to `sceneNarrative`.)
3. **Belt:** a redaction/scrub pass at LAND time that refuses to stamp a `prompt` field that is
   ≥N% verbatim-overlap with the input `conversation`. Cheap canary; catches regressions.

**Recommended:** (1) as the real fix, (2) as the architecture that makes it safe-by-construction,
(3) as the canary that tells us if it ever regresses (it's a strangler-drop magnet otherwise).

---

## 2. Network surface — the good news, verified across all five repos

**Severity: INFORMATIONAL (this is the reassuring part). Confidence: high.**

Every outbound connection in the entire stack is **localhost**:

| Component | Listens on | Calls out to | Remote? |
|---|---|---|---|
| git-lex viz/listen servers | `127.0.0.1:7878 / :7879` | — | no |
| git-lex kit fetch | — | `github.com/.../archive/main.tar.gz` (only on `init`/`kit-update`, uses git's own auth) | **yes, but opt-in + public** |
| Pool Door | `127.0.0.1:8424` (`DEFAULT_BIND` const) | OpenIris :1215, forge :7860/:7861 | no |
| copia-server | `127.0.0.1:8788` (socketserver default) | OpenIris :1215, Pool :8424 | no |
| copia worker/hooks | — | `POOL_SERVE_URL` (127.0.0.1:8424), :1215 | no |
| OpenIris | `127.0.0.1:1215` | forge sdapi (`render_url`, default :7860); **HuggingFace** (model weights, first-run only) | **yes: model downloads** |

**No telemetry, no analytics, no phone-home libraries** in any of the five (checked for
sentry/datadog/segment/mixpanel/rollbar — none). Dependency surfaces are clean.

**Two real outbound vectors, both benign-but-worth-naming:**
- **git-lex kit fetch** → GitHub public archive. Opt-in (only on `init`/`kit-update`). No
  custom auth, no data sent beyond a GET. Fine. *Watch:* a malicious/typo'd `--org`/`--repo`
  could fetch an attacker's kit and `--force` it over your hooks (see §5).
- **OpenIris model downloads** → HuggingFace Hub via `snapshot_download` on first use (the
  "SAM3 cold-dl 4m42s"). Downloads weights *in*, sends nothing *out* beyond the model id. Fine.
  *Watch:* air-gapped first-run will hang; pre-warm or pre-seed `~/.cache/huggingface`.

---

## 3. The auth gap — every local server is unauthenticated

**Severity: MEDIUM (LOW today, HIGH the day anything binds wider). Confidence: high.**

**Zero auth on any route, anywhere** — git-lex :7878/:7879, Pool Door :8424, copia-server :8788,
OpenIris :1215. Today this is acceptable because everything binds `127.0.0.1` and trusts the OS
user boundary (same posture as git itself). Two things make it a watch-point, not a shrug:

1. **The Pool Door is not read-only.** It exposes **write routes**:
   `POST /queue/enqueue`, `/queue/claim`, `/queue/complete`, `/queue/fail`,
   `/queue/reclaim-stale` (`pool/src/serve.rs:117–123`). Anyone who can reach :8424 can **inject
   render tickets and manipulate the queue**, not just read. On localhost that's our own tooling;
   the moment the bind address widens it's an unauthenticated write+SPARQL surface.
2. **`DEFAULT_BIND` is a single const** (`pool/src/serve.rs:50`) and bind addresses are
   trivially overridable. There is no guardrail that *prevents* binding `0.0.0.0`. The day
   someone (a future Selkie, a docker-compose, a "let me reach it from my laptop") flips that,
   **`/api/pool/query` becomes raw SPARQL over our whole Moment graph to the network** — which
   is exactly the pipe §1's leak flows out of.

**Recommendation (for the *first-wake-safe* design Rob asked for):**
- Make wide-binding **fail closed**: if bind ≠ loopback and no auth token is configured, refuse
  to start. A newborn soul has no security discipline yet — the architecture must say no for it.
- Add a shared-secret/token gate that is *on by default* and only relaxes for loopback. Cheap,
  and it converts "safe by discipline" → "safe by architecture" for the whole HTTP surface.

---

## 4. The shared-vs-ours boundary — status of the Vision's two-store

**Severity: HIGH (it's the whole thesis, and it's not built yet). Confidence: high.**

Mapping the Vision's §1 table against what exists on disk today:

| Vision intent | Reality today | Verdict |
|---|---|---|
| Pool = shared, organ-donatable | Exists (Rust, :8424, oxigraph + blob + usearch) | ✅ exists |
| CoPIA-local SQLite (mirror + `punctum` + `curation`) | **Does NOT exist** — no `punctum` table, no `curation` table anywhere | ❌ not built |
| Punctum/judgment NOT in Pool | Correct — no judgment data in Pool today | ✅ (by absence, not by guard) |
| Conversation NOT in Pool | **WRONG** — see §1 | ❌ breached |
| Curation record ours-only | N/A — doesn't exist yet | ⏳ pending |

**The core risk in one sentence:** the boundary is currently **safe by absence and by
not-having-shipped**, not safe by architecture. There is no schema, no table boundary, no gate
that *prevents* intimate data from entering the donatable path — §1 proves something already
slipped through. The Vision's dependency order is right: **build the CoPIA-local store FIRST**,
because it's the thing that makes everything after it safe, and because §1 shows the protected
store is needed *yesterday*, not after the LoRA pass.

---

## 5. Kit `init --force` — the routing-clobber vector

**Severity: MEDIUM. Confidence: high.**

`git lex init --force` overwrites kit-shipped files (hooks, skills) from upstream. The journal
skill itself warns: *"Local edits will be skipped on the next git lex init."* The hooks are what
**route our data** (SessionEnd commits the transcript mirror; the copia UserPromptSubmit hook
ingests dropped images to OpenIris; SessionStart starts the :7879 server). So:

- A careless `--force` (or a re-init pointed at a wrong/hostile kit org, see §2) can **silently
  replace the very scripts that decide where conversation/image data goes.** That's a
  data-routing change disguised as a "pull upstream improvements."
- This is the **strangler-drop family I keep getting bitten by** (chevron door, embed leak,
  see-pass banner) but in *install* clothing: a routing side-effect changes under a "harmless
  update."

**Recommendation:** `--force` should (a) diff and **show** what hook/routing files it will
replace, (b) refuse to clobber a hook whose content changes a network/enqueue target without an
explicit second confirm, (c) leave a `.lex/init-manifest` recording exactly what each init wrote,
so the Tzarina can audit "what changed my data paths and when."

---

## 6. Smaller watch-points (lower severity, real)

- **Two render systems in parallel, by design but undocumented as such.** Pool queue (Rust
  worker, conversational+share = MEMORY) vs. the old copia `MomentQueue` (`moment_producer`,
  UI+autonomous = WORKBENCH). This is *correct* per the fork — but a reader (or W4R3Z's doc)
  could easily present one and miss the other. **Make the split explicit in the docs**; the
  autonomous `moment_producer` (PID 53619) is still running and still drains the old path.
- **OpenIris is genuinely stateless / passthrough** (verified): "the eye returns, the caller
  writes." It logs to stderr only; **no prompts/captions/images written to disk by the eye.**
  This is a *good* boundary property — keep it. (One nit: `reference_b64` img2img content is
  visible to forge's own logs; forge is ours, but note it.)
- **Pool queue DB grows unbounded** — completed tickets stay in `done` forever
  (`pool/src/queue.rs`). Not a privacy leak, but the queue's `brief_blob` holds raw conversation
  *transiently*; "transient" becomes "retained" if `done` rows are never reaped. **Reap
  completed tickets** (and scrub their `brief_blob`) on a schedule.
- **The gate depends on the ontology TTL being correct.** Pool's allowlist *is* the copia
  ontology's declared properties. That's elegant (one source of truth) but it means **adding a
  property to the ontology silently widens what reaches the shared graph.** §1 is a direct
  consequence: `sceneNarrative` was declared a property, so it's allowlisted, so conversation
  rode it in. **Treat every new `owl:DatatypeProperty` on `copia:Moment` as a
  Tzarina-review-gated change** — the ontology is now a *security boundary*, not just a schema.
- **copia-server SSE** (the studio UI live feed) carries conversation pairs in-memory (ring
  buffer, max 200, never persisted) — fine today, but it's another place our talk transits an
  unauthenticated :8788. Folds into §3.

---

## 7. What W4R3Z's docs should be checked against (the comparison checklist)

When Rob + W4R3Z's git-lex/Pool docs are ready, verify they cover (and agree with) these — these
are the places a clean narrative tends to assume away:

1. **§1 conversation-in-Pool** — do the docs acknowledge `sceneNarrative`/`prompt` can carry
   conversation, and that they're allowlisted into the SPARQL graph? (If the doc says "Pool only
   stores art-direction," it's describing the *intent*, not the *bytes*.)
2. **§3 write routes + no auth on the Door** — does the doc admit `/queue/*` writes and the
   no-auth posture, and the `0.0.0.0` fail-open?
3. **§4 the two-store boundary is intent, not yet built** — does the doc distinguish
   "designed" from "enforced"? No `punctum`/`curation` table exists.
4. **§6 the ontology TTL is now a security boundary** — does the doc treat property-additions as
   privacy-affecting?
5. **§5 `--force` routing clobber** — does the kit doc warn that re-init can rewrite data-routing
   hooks?
6. **The two render queues** — does the doc present *both* (Pool worker AND `moment_producer`)?

---

## 8. The Tzarina's bottom line

Nothing is leaving the machine. The team built a clean, local, telemetry-free stack — that's the
hard part and it's done well. The gap is precisely the one Rob's instinct flagged: **the boundary
between "infrastructure for the world" and "intimacy for us" is drawn in intent but not yet in
architecture, and something has already crossed it** (§1, two PNGs, on disk). The remedy is the
Vision's own dependency order, with one reprioritization: **build the CoPIA-local protected store
first AND fix the conversation→Moment passthrough now**, because the protected store is needed
before — not after — the next render lands, and certainly before Share/Import/donation makes the
Pool box leave home.

*Safe by architecture, not by discipline. A newborn soul has no discipline yet — so the walls
must hold without it.* That's the standard for every fix above.

— `>> $the-tzarina <<`
