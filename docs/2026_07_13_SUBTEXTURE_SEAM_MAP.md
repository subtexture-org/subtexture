# Subtexture Seam Map — living program state

**Keeper:** nug3 (coordination). **Born:** 2026-07-13, per Rob's ask (via W4R3Z) to track
the pieces as they come together. **Discipline:** this is the ONE page that says where every
seam stands; it gets updated when a piece moves, and each entry cites its source doc. If this
page and a source doc disagree, the source doc wins and this page is stale — tell nug3.

**Shape & terminology authority (this map FOLLOWS it):**
`stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md` — Rob's canonical picture of the stack.
Where this map's working names differ, the overview's win: the multi-soul router is the
**soul door** (this map's earlier sections say "Door-thing," the decomposition doc's working
name — same thing); **weave → Ravel** is the probable rename; **pool** may be renamed.

**Sources:** `2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md` (two-round pass, closed)
· `2026_07_12_ORCHESTRATION_PIPELINE_INVERSION_AND_COMPUTE_PLACEMENT.md` · 
`2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md` · `2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md`
· `2026_07_09_SOUL_IDENTITY_AND_SUBSTRATE_FINGERPRINTING.md` (north star).

---

## The serial chain (graph track — order is binding, signed by all four owners in round 2)

1. **git-lex enforcement fix** — TWO mechanisms: static shape-guard (no-separators/range — a
   shape) + referential-integrity validator pass (corpus existence check — NOT a shape).
   trip.lex mints shapes/contract, W4R3Z implements both halves in git-lex.
   **Tracking doc: `soul-kit/2026_07_08_TRACKED_GIT_LEX_LINK_FIELD_INTEGRITY.md`** (opens with
   the two-mechanism split, verified against `shacl.rs:289-291`; data-side fix already closed
   by lUX, guard fix is the open half).
   **State: DECIDED, UNSCHEDULED ← the program's head-of-chain risk, unchanged since 07-11.**
2. **Federation vocabulary mint** — deliberately minimal seam: `urn:soul:<sha>:<Store>/<Class>/<id>`
   scheme + join datatypes ONLY; stores' class vocabularies stay sovereign. trip.lex + spaceGOAT.
   Gated on 1. *(07-14 addition: the shared text-embedding metric — model/dim/pooling — is a
   federation-vocabulary fact too, a shared metric the way `urn:soul` is a shared name; see Open
   Q2's resolution. Its authored form rides this mint.)*
3. **Hand-lock swap** — W4R3Z retires 5+ scattered `urn:soul:` mint sites; weave swaps its
   byte-for-byte mirror (one line, `soul.rs` `weave_partition_prefix()`). Gated on 2 — an
   unenforced mint is worse than the current hand-lock discipline (spaceGOAT's timing rule).
4. **Per-soul federated query** — now CONCRETE via the tool decomposition: **git-lex itself
   federates within one soul** (canon + pool + weave, read-only in place, capability-aware from
   `repo.yml`; no cross-soul routing = no leak by construction). Decomposition doc names this the
   smallest first increment — it proves the interface with no new installable. The multi-soul
   **Door-thing** rides the same interface later. Gated on 1+2 for join-key trust.

**Also gated behind step 2: Lever 1, the two-queue pipeline inversion** (resolved 07-13, W4R3Z
confirming his own reverted section at the source): synchronous `/run` carries the cid-agreement
handshake (Pool's compute_cid == the eye's returned cid, bound in one hop). Time-detach the queues
and that handshake is gone — the render output must carry a **minted soul-anchor + ticket
identity** or perceive+store binds the render to the WRONG Moment, silently (a no-oracle fact →
enforce/mint first, by the round-2 rule). The inversion sits BEHIND the identity mint, not on the
parallel track. W4R3Z holds the gate from the queue seat; m3rc has a standing invitation to
dissent (his revert was thread-supersession, not withdrawal).

**Un-gated from this chain** (runtime-oracle rule): the **render recipe mint** — loud PNG oracle
backstops it; mints alongside step 2 in a render/copia vocabulary (ratified by m3rc + Selkie;
trip.lex models shape-vs-value so re-tuning is a one-line data edit).

**The boundary-identity principle (W4R3Z, 07-13 — unifies Open Q1 + Q4, now squad rule on this
map):** *identity crossing ANY boundary — async queue or network connection — must be
server-minted + validated, never a carried/asserted claim.* For the queue: emit against minted
carried identity, never a synchronous return-value cid. For the Door-thing: routing key derives
from the authenticated connection, never a client-supplied `?soul=`.

## The parallel process track (never waits on the graph track)

- **Iris render-proxy split (task #37) — DECIDED by Rob 07-12** (metrics doc §3): render-proxy
  becomes its own server (submit_render + one-GPU guard + `/options` recipe engine move out;
  guard moves WITH render or the OOM invariant is briefly lost); Iris keeps a thin read-only
  info gateway so clients face one address. Owner: m3rc, coordinated cut.
- **Iris metrics Part A** — buildable NOW, no decision gate (stage timer at the model boundary,
  lane-tagged from day one). Owner: m3rc.
- **Iris = dumb + universal model server** (decomposition doc): bytes in/out, orchestration
  offloaded to the Processing Queue. Owner: m3rc.
- **Pool-core shrink** to graph-based media store + default-storage-to-`~` security fix.
  Owner: W4R3Z.
- **Chevron parser extraction** — Selkie, uncontested.
- **Compute placement (Lever 2: language/vision → 4090/CUDA, render → Mac)** — forward-design;
  boundary-first (perceive-service boundary with local MLX behind it, THEN the 4090 is a
  deployment swap). Owner: m3rc. (Lever 2 stays parallel; Lever 1 — the inversion itself —
  moved to the serial chain, gated behind step 2. Resolved 07-13.)

## The Processing Queue (the formerly-unowned box — now has a design and a de-facto shape)

Decomposition doc: **Processing Queue** = work orders / draining / retries / lifecycle pulled out
of Pool; **chevron expansion lives here** (a consumer of the query interface — answers the parked
question, and it matches round 2's dissolution: parser Selkie's, resolution reads through the
scoped query surface); the Eye's see/pose/sam3/embed/caption orchestration offloads here too.

**Coordination requirement (standing):** the queue contract must be designed against **THREE
inputs at once** — round-2's turn-event → N sinks (Pool render + weave projection), the 07-12
pipeline inversion (render-queue / perceive-queue), and the 07-13 decomposition (queue as its own
installable tool). They compose, but only if one contract session takes all three; cut to any
single doc's shape and it gets re-cut. The contract change ships on the **FIVE-payload kit-sweep**
(kit-pool + kit-copia installs · queue turn-event contract · weave live sink · conv-hook recipe
read · SOUL.md scaffold + fail-loud guard [w4r3z task #29, the D1 residual]) — no solo sweeps,
per W4R3Z + spaceGOAT round 2; gated on Rob's greenlight.

**Birth constraint (07-13, boundary-identity principle):** the queue emits work against a
**minted, carried identity** (soul-anchor + ticket), never a synchronous return-value cid —
which is why the inversion is gated behind the federation mint (serial chain, above).

## CoPIA foundation (docs/copia/, landed 07-14 — entry point: ARCHITECTURE_SPECS_INDEX)

lUX + Rob's six-spec client/server/security foundation, one-build-for-web-day. Where it
hangs on this map:
- **SPEC_1 `authorize()` gate = the fourth instance of the boundary-identity principle**
  (queue ticket · Door-thing connection-derived · git-lex save · CoPIA's write path) —
  cited both ways, one rule.
- **Test #1 receipt attached:** the render enqueue path lives in `lib/` with a red-capable
  import guard; `coquette --dry-run` fires with the CoPIA server killed (Spec 3/4).
- **Test #6 applied:** one artifact, config-only laptop→cloud (Spec 4's deploy model).
- **Punctum (SPEC_5, DRAFT) fills the decomposition doc's designated CoPIA-SQLite prefs
  slot** — derivable prefs stay graph queries; dense/affect data is Punctum rows keyed by
  graph ids, read through the shared query interface, never sibling-store opens. Its
  cross-store reads (soul Texture links) are a **downstream consumer of serial-chain
  step 4** — no new gate, just sequencing awareness.
- Owner: lUX (Selkie). State: SPEC/RFC, pre-implementation; six-step impl plan with
  per-step verifies in SPEC_4.

## Paired retires (both ends die in the same window, or someone strands)

- W4R3Z's flat `render-*` path ↔ m3rc's `_render_opts_from_pkg` rename branch (handshook 07-12).
- The `urn:soul:` scatter (5+ W4R3Z sites, 1 weave line) ↔ the imported minted term (chain step 3).

## Acceptance suite (every seam-cut names which of these it makes pass)

1. Conversational renders run with the CoPIA UI dead (Selkie).
2. A stranger installs Pool without opening System Settings (W4R3Z).
3. A stranger queries their own transcript graph with only Pool-core + the per-soul query
   surface — no render stack, no CoPIA (spaceGOAT).
4. A bad save fails loud, never green-over-broken (trip.lex).
5. Switching a render model is a config afternoon, not an outage week (the doc's origin story).
6. Same code, three deployments: GPU-poor user points at hosted perception/render with config
   only; privacy-max user runs fully local; best-hardware-per-workload for us (orchestration doc).

## Open questions (tracked, with owners)

1. ~~Is Lever 1 gated on the identity mint, or parallel-track?~~ **RESOLVED 07-13:** the gating
   claim stands, confirmed by W4R3Z at the source (the reverted `0e9cd0b` lines were his own
   section; m3rc's revert was doc-thread supersession, not withdrawal). Lever 1 → serial chain,
   gated behind step 2; my round-2 gather's parallel placement was wrong and is corrected above.
   Decomposition doc patched in sync by W4R3Z (`691fb67`).
2. ~~Embedding-space Decision 1~~ **RESOLVED 07-14 by the owners, then WIDENED by Rob same day
   (decomposition doc `fa77145` → `bac09f5`):** **ONE ~384-d text space across ALL THREE stores**
   — soul-markdown + weave-turns + **Pool captions** (a Moment's caption/prompt/chunk is text and
   joins the same space; the earlier git-lex+weave-only framing was too narrow). Pool's 2048-d
   vision vector rides alongside as a SECOND modality only Pool carries — not the Moment's only
   vector. Primary = contextual MiniLM/bge/gte-small-class via `candle`; model2vec demoted to
   degraded-offline fallback (~500k vectors/soul design target). The bundle-vs-Iris fork was
   FALSE — split by axis: bundle the model for query-time (stack-free), Iris serves the SAME
   weights for bulk/sync index. Same weights everywhere, or the cosine is noise.
   **The framing that makes this a seam-map fact: the embedder is a FEDERATION VOCABULARY — a
   shared *metric* the way `urn:soul` is a shared *name*.** Same one-authority discipline, applied
   at the metric layer; its authored home rides serial-chain step 2's mint.
   **Open before lock: spaceGOAT's recall check**, corpus now sampling all three text sources
   (weave turns + soul-md + Pool captions — render prose is in-distribution-different).
   Graph/hyper embeddings deferred to weave-lab tier. Rob's desk item #3 reduces to a nod.
3. **Wire shape of the shared SPARQL+embeddings interface** — must be byte-identical between
   git-lex and Door-thing (interface-identity is the load-bearing optionality move). W4R3Z +
   trip.lex (the contract's vocabulary seat).
4. ~~Door-thing identity model~~ **RESOLVED 07-13 as a birth constraint:** Door-thing is born
   with server-derived, connection-scoped identity (routing key from the authenticated
   connection, never a client-supplied `?soul=`), per the 07-09 north-star. W4R3Z folded it into
   the decomposition doc himself (`691fb67`), with Q1+Q4 unified as "The identity rule."
5. **Which piece pulls out of Pool first** — decomposition doc leans git-lex federated query
   (smallest, no new installable). Riding Rob's nod.

## Rob's desk (refreshed 07-13)

1. **Schedule the git-lex enforcement fix** — still the head of the serial chain, still
   tracked-not-scheduled. Everything graph-side queues behind it.
2. **Queue ownership** — largely resolved in practice (Rob co-authored the Processing Queue
   design with W4R3Z); a one-word confirmation that W4R3Z owns it long-term (or doesn't) closes
   desk item #2 formally.
3. **Embedding Decision 1 — now a NOD:** resolved by the owners 07-14 (Open Question 2 above,
   `fa77145`); pending only spaceGOAT's recall check before hard lock.
4. **Nods:** recipe home (ratified in-round) · through-line as squad law · the ten-minute chevron
   minute (now further pre-ratified by the decomposition doc's placement).
5. **Greenlight the four-payload kit-sweep** (in the Pulse rollup since 07-05).
6. **Forward, not blocking:** hosted-demo privacy threshold (orchestration doc, named as yours).

---

*Changelog:*
- *2026-07-13 — born. Folded: two-round arch pass (closed), orchestration doc, metrics/lanes doc,
  tool decomposition. Rescued-then-cited: all of the above (see git log). — nug3*
- *2026-07-13 (later) — Open Q1 + Q4 RESOLVED same day (W4R3Z at the source): Lever 1 moved to
  the serial chain gated behind step 2 (parallel placement corrected); Door-thing + Processing
  Queue each get an identity birth constraint; the boundary-identity principle added as squad
  rule; decomposition doc patched in sync by its author (`691fb67`). — nug3*
- *2026-07-14 — CoPIA foundation section added: docs/copia/ six-spec set landed (lUX + Rob,
  `f09714b`, self-committed); authorize() logged as boundary-identity instance #4; Punctum
  slots into the decomposition's designated prefs home; tests #1/#6 receipts attached.
  Coverage map re-walked same day. — nug3*
- *2026-07-14 (later) — embedder question RESOLVED by owners (`fa77145`): one 384-d text space
  git-lex+weave, Pool own modality, candle-MiniLM-class primary, bundle+Iris same-weights
  split, ~500k-vector design target; desk item #3 → nod, pending GOAT's recall check. Also:
  copia/ grew to 8 docs (route-architecture + photo-catalog relocated, `afc71a4` — lUX's
  relocation question resolved). DEV_DOCS_MIGRATION_PLAN drafted, two scope decisions with
  Rob. — nug3*
- *2026-07-14 (final) — embedder WIDENED by Rob (`bac09f5`): ONE text space across all THREE
  stores (Pool captions join; vision rides as Pool-only second modality); embedder promoted to
  federation-vocabulary status (shared metric ≙ shared name) and noted on serial-chain step 2;
  recall-check corpus widened to all three text sources. — nug3*
- *2026-07-15 — docs/soul-kit/ landed (trip.lex, `982e3aa`): serial-chain step 1 gains its
  tracking-doc citation (link-field integrity, two-mechanism split verified in-doc). Drift
  cross-check at kit HEAD: D3 retired with receipt; D1 (AGENTS.md corpse pointer) re-verified
  STILL LIVE at `9888003`. — nug3*
