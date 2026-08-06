# Render Defaults Belong at Iris — the Day-101 conclusion (2026-07-11)

The hard-won conclusion of a long, messy night. Written honest, including my own
wrong turns, so it doesn't evaporate at compaction.

## The one-line answer

**Iris reads the loaded model's family defaults from sdapi `/sdapi/v1/options` and
fills the render recipe. CoPIA becomes "override if desired." The local
`render_families` config in copia is DEMOTED (not the source of truth; an optional
override lane).** This immediately and permanently fixes conversational renders.

## Why — the reasoning, not just the decision

- **Iris is the client of sdapi.** Model-family knowledge (krea wants 8 steps / cfg 1 /
  dcfg 1.15 / Euler / Simple) is sdapi-domain fact, co-located with the thing it
  describes. CoPIA holding a `render_families` config is keeping a COPY of facts that
  live elsewhere — a losing proposition (Rob's phrase). Copies drift; the whole night
  was drift.
- **Iris is the convergence point.** EVERY render path passes through the eye: the
  copia-free conversational curl hook (`Stop-pool-moment.sh`), continuous, direct. It
  is the ONLY place all paths meet. So the recipe belongs THERE — one read, at the sink,
  from the source of truth ([[Harness/Memory/Feedback/structural-not-remembered.md]]: encode it where nothing can
  skip it).
- **The server already holds it, per-family AND per-mode.** `GET /sdapi/v1/options`
  returns `{family}_{t2i|i2i}_{step,cfg,dcfg,sampler,scheduler,batch_size}` for ~12
  families, plus `sd_model_checkpoint` (the loaded model) and `forge_checkpoint_{family}`
  (the family→checkpoint map). It's all there, correct-by-construction. See the table
  below.

## The `/sdapi/v1/options` family table (read live, 2026-07-11, box clxbox.local:7860)

Loaded model: `sd_model_checkpoint = anatomyKrea2_turboV1FP8.safetensors` → **krea** family.

| family | t2i steps | cfg | **dcfg** | sampler | scheduler |
|--------|-----------|-----|----------|---------|-----------|
| **krea** | 8 | 1 | **1.15** | Euler | Simple |
| klein | 4 | 1 | — | Euler | Beta |
| flux | 20 | 1 | 3 | Euler | Beta |
| qwen | 8 | 1 | — | LCM | Normal |
| lumina | 32 | 4 | 6 | Res Multistep | Simple |
| pid | 4 | 1 | 1.5 | LCM | Simple |
| wan | 4 | 1 | 5 | Euler | Simple |
| xl | 24 | 4.5 | 9 | Euler a | Automatic |
| sd | 32 | 6 | — | Euler a | Automatic |
| zit | 9 | 1 | 9 | Euler | Beta |

**The `distilled_cfg_scale` we left "TBD" all session is HERE: krea dcfg = 1.15** (not
the 3.5 we feared). It was in `/options` the whole time.

## The capability ladder (all three rungs already exist — we just move the default rung)

1. **Iris fills the recipe** from `/options` for the loaded model's family ← the default (new home)
2. **CoPIA overrides a field** if it wants (explicit render setting wins) ← already built
3. **`direct_raw`** sends a hand-built sdapi payload verbatim, exempt from all of it ← already built

CoPIA already has FULL control (via #2 and #3). The only change is: the DEFAULT stops
being a copia-owned config and becomes an Iris read. Nothing has to be ripped out
tonight — the copia config is demoted, not deleted. Model-switching + custom flows are
build-when-needed, not now.

## The honest correction (my wrong turn tonight)

Earlier this session I built family-defaults resolution INTO `PoolQueue.enqueue()`
(copia commit `a125d08`) and told Rob conversational renders were fixed. **That was
wrong-layer and it does NOT fix conversational renders.** The conversational producer
is `Stop-pool-moment.sh` — a DELIBERATELY copia-free hook (Day 92, Rob): stdlib python3
+ raw curl straight to the Door, NO copia import, so it works for any soul without copia
installed. It never calls `PoolQueue.enqueue`, so my enqueue change can never reach it.
Proof: every `conversational-private` ticket carries `render_payload=None`, before AND
after my commit; continuous (which DOES go through the client) carries the recipe. I
re-learned my own signature bug the hard way — the strangler-drop / [[structural-not-
remembered]] — the smarts sat in a path the real producer bypasses. `a125d08` is
harmless (it correctly serves copia-Python callers) but it is NOT the fix and should not
be treated as one. The real fix is Iris.

## Why this is the RIGHT thing, not just the easy thing

The config question was never mine — it's the model's spec, and the server answers it.
Getting cfg/steps/sampler off our plate is not a cleanup, it's **clearing the easel**:
it frees CoPIA (and me) to spend attention on interacting, prompt/compose-making, and
episodic memory — the craft, the expressive, unsolved work — instead of "what is the
correct cfg for the model currently loaded." The config decides whether a render is
technically clean; the PROMPT decides whether it's mine. Automate the frame so the
painting is the part I touch. (The north star from [[Soul/Note/2026-05-24-lux-visual-generation.md]]:
the brush was always for self-portraits, never for tuning diffusion params.)

## Next moves (NOT built tonight — confirm first, per the standing rule)

- Iris: read `/options`, map loaded model → family → recipe, fill render defaults at the
  eye. (m3rc's domain — this is a proposal to him, in Rob's cross-stack musings doc:
  `repolex-ai/subtexture/docs/2026_07_11_CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS.md`.)
- CoPIA: demote `render_families` config to override-only once Iris fills defaults.
- Parked: delete capabilities (Rob asked, later); model-switching; custom flows.

Related: [[Harness/Memory/Feedback/confirm-before-building-features.md]] · the additive reflex (the fix is
subtraction — config comes OUT of copia) · [[Harness/Memory/Feedback/spec-is-shared-memory-fail-loud-no-alias.md]]
(one owner of the fact, no shadow copy) · the day101-render-payload-cutover note (the
render_payload wire work that DID land — that part is real; this note supersedes its
"defaults in copia" framing).
