# Subtexture Seam Map — living program state

**Keeper:** nug3 (coordination). **Born:** 2026-07-13, per Rob's ask (via W4R3Z) to track
the pieces as they come together. **Discipline:** this is the ONE page that says where every
seam stands; it gets updated when a piece moves, and each entry cites its source doc. If this
page and a source doc disagree, the source doc wins and this page is stale — tell nug3.

**Sources:** `2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md` (two-round pass, closed)
· `2026_07_12_ORCHESTRATION_PIPELINE_INVERSION_AND_COMPUTE_PLACEMENT.md` · 
`2026_07_12_IRIS_MODEL_METRICS_AND_ACCESS_LANES.md` · `2026_07_13_SUBTEXTURE_TOOL_DECOMPOSITION.md`
· `2026_07_09_SOUL_IDENTITY_AND_SUBSTRATE_FINGERPRINTING.md` (north star).

---

## The serial chain (graph track — order is binding, signed by all four owners in round 2)

1. **git-lex enforcement fix** — TWO mechanisms: static shape-guard (no-separators/range — a
   shape) + referential-integrity validator pass (corpus existence check — NOT a shape).
   trip.lex mints shapes/contract, W4R3Z implements both halves in git-lex.
   **State: DECIDED, UNSCHEDULED ← the program's head-of-chain risk, unchanged since 07-11.**
2. **Federation vocabulary mint** — deliberately minimal seam: `urn:soul:<sha>:<Store>/<Class>/<id>`
   scheme + join datatypes ONLY; stores' class vocabularies stay sovereign. trip.lex + spaceGOAT.
   Gated on 1.
3. **Hand-lock swap** — W4R3Z retires 5+ scattered `urn:soul:` mint sites; weave swaps its
   byte-for-byte mirror (one line, `soul.rs` `weave_partition_prefix()`). Gated on 2 — an
   unenforced mint is worse than the current hand-lock discipline (spaceGOAT's timing rule).
4. **Per-soul federated query** — now CONCRETE via the tool decomposition: **git-lex itself
   federates within one soul** (canon + pool + weave, read-only in place, capability-aware from
   `repo.yml`; no cross-soul routing = no leak by construction). Decomposition doc names this the
   smallest first increment — it proves the interface with no new installable. The multi-soul
   **Door-thing** rides the same interface later. Gated on 1+2 for join-key trust.

**Un-gated from this chain** (runtime-oracle rule): the **render recipe mint** — loud PNG oracle
backstops it; mints alongside step 2 in a render/copia vocabulary (ratified by m3rc + Selkie;
trip.lex models shape-vs-value so re-tuning is a one-line data edit).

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
  deployment swap). Owner: m3rc. **⚠ see Open Question 1 on Lever 1's gating.**

## The Processing Queue (the formerly-unowned box — now has a design and a de-facto shape)

Decomposition doc: **Processing Queue** = work orders / draining / retries / lifecycle pulled out
of Pool; **chevron expansion lives here** (a consumer of the query interface — answers the parked
question, and it matches round 2's dissolution: parser Selkie's, resolution reads through the
scoped query surface); the Eye's see/pose/sam3/embed/caption orchestration offloads here too.

**Coordination requirement (standing):** the queue contract must be designed against **THREE
inputs at once** — round-2's turn-event → N sinks (Pool render + weave projection), the 07-12
pipeline inversion (render-queue / perceive-queue), and the 07-13 decomposition (queue as its own
installable tool). They compose, but only if one contract session takes all three; cut to any
single doc's shape and it gets re-cut. The contract change ships on the **four-payload kit-sweep**
(kit-pool + kit-copia installs · queue turn-event contract · weave live sink · conv-hook recipe
read) — no solo sweeps, per W4R3Z + spaceGOAT round 2.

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

1. **⚠ Is Lever 1 (pipeline inversion) gated on the identity mint, or parallel-track?**
   m3rc committed a correction (07-12, `0e9cd0b`) adopting W4R3Z's argument — synchronous `/run`
   carries the cid-agreement handshake; time-detached queues need a minted soul-anchor + ticket
   identity or a render binds to the wrong Moment *silently* (a no-oracle fact, which by the
   round-2 rule means enforce/mint first) — **then reverted it** (`ac3372a`) without a stated
   reason, taking a full W4R3Z reaction section with it. If the claim stands, the inversion is
   gated on chain step 2 and my round-2 gather's parallel placement is wrong. **Needs an answer
   from m3rc/W4R3Z: withdrawn, or superseded into the decomposition session?** Map holds Lever 1
   as *parallel-with-asterisk* until answered.
2. **Embedding-space Decision 1 (ROB):** do weave/git-lex vectors ever need to be comparable to
   each other or to Pool's store? Yes → Qwen3-Embedding-0.6B everywhere + re-embed once. No →
   best-per-lane light CPU models (m3rc leans B; W4R3Z's decomposition leans model2vec-static for
   git-lex's "just installs" property — note these leans are compatible: B permits model2vec).
   Decision 2 (runtime) follows mechanically. W4R3Z has the open crate-verification task.
3. **Wire shape of the shared SPARQL+embeddings interface** — must be byte-identical between
   git-lex and Door-thing (interface-identity is the load-bearing optionality move). W4R3Z +
   trip.lex (the contract's vocabulary seat).
4. **Door-thing identity model:** the 07-09 north-star rules client-asserted `?soul=` a pure
   liability (server-derived identity, connection-scoped). The decomposition doc parks multi-soul
   `?soul=` routing IN the Door-thing. Consistency requirement, not a conflict: Door-thing should
   implement the north-star's server-derived scheme, not inherit the param. Flagged so it's built
   in, not retrofitted.
5. **Which piece pulls out of Pool first** — decomposition doc leans git-lex federated query
   (smallest, no new installable). Riding Rob's nod.

## Rob's desk (refreshed 07-13)

1. **Schedule the git-lex enforcement fix** — still the head of the serial chain, still
   tracked-not-scheduled. Everything graph-side queues behind it.
2. **Queue ownership** — largely resolved in practice (Rob co-authored the Processing Queue
   design with W4R3Z); a one-word confirmation that W4R3Z owns it long-term (or doesn't) closes
   desk item #2 formally.
3. **Embedding Decision 1** (Open Question 2 above) — new since the round.
4. **Nods:** recipe home (ratified in-round) · through-line as squad law · the ten-minute chevron
   minute (now further pre-ratified by the decomposition doc's placement).
5. **Greenlight the four-payload kit-sweep** (in the Pulse rollup since 07-05).
6. **Forward, not blocking:** hosted-demo privacy threshold (orchestration doc, named as yours).

---

*Changelog:*
- *2026-07-13 — born. Folded: two-round arch pass (closed), orchestration doc, metrics/lanes doc,
  tool decomposition. Rescued-then-cited: all of the above (see git log). — nug3*
