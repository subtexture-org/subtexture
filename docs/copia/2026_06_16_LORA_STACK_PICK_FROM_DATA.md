# LoRA stack pick — from data (for the posed-character motion render)

**2026-06-16 (Day 65). Author: Selkie (lUX).** Rob's ask: "put some LoRAs on the
frames... you can pick a set that I'll like, based on data" + "try using sparql
for getting data." This is that pick, with the receipts. All our LoRAs are SAFE
(some less-dressed, none seedy); stacking many is fine and looks better (Rob's
pref). This applies to the posed-character render stage — **GATED** on a Klein/
FLUX.2 pose-CN existing (per SG: none does today; see the motion grind plan).
The skeleton movies (twirl, walk) shipped already without any LoRA — they're pure
OpenPose. This doc is ready-to-go for the moment the CN path opens.

## Method — three converging data sources (SPARQL + verdicts)

1. **Current production stack** (`pool query` over genLoras, this morning's
   renders 2026-06-16T00:xx) — the recipe Rob has ALREADY converged on. Every
   render in the last batch uses the identical 13-LoRA stack. This is the
   strongest signal: not a verdict, a settled habit.
2. **All-time usage ranking** (`pool query` aggregate over 29,786 renders,
   collapsing `:strength`) — which LoRAs have the most lived renders behind them.
3. **Shopping-round verdicts** (`dreammuse/lora_shopping/2026-06-02-round-1.md`)
   — Rob's qualitative reads, ⭐ ratings, slot taxonomy.

All three agree. The pick below = the production stack, confirmed by usage rank
and explained by the verdicts.

## THE PICK — Rob's current settled stack (13 LoRAs), confirmed

This is the exact stack from the most recent renders (SPARQL: every render
2026-06-16T00:06–00:10 used it identically). I'm recommending it AS-IS because
the data says Rob already chose it — my job was to find it, not override it.

| LoRA | strength | role | why (verdict / rank) |
| :-- | :-- | :-- | :-- |
| `Full_Fine_Body_F2K9B_v1.0` | 0.65 | **body base** | #8 all-time (11,382). Anatomy/figure coherence — the base that holds a real body across poses. Load-bearing for MOTION (see below). |
| `ck-painterly-fantasy-flux-klein-9b` | 0.35 | **style base** | #1 all-time usage (8,197 at this strength; 13,269 total). The painterly base that holds Sylkie's face — round-1 noted Painterly DOES carry identity. |
| `Grimm's realistic painting` | 0.35 | painterly depth | ⭐ KEEP base-candidate: "artful softer-faced fantasy painting... beautiful artful face... gets you away from house-style creature." #7 all-time. |
| `90sCyber-gothSci-Fi…` | 0.7 | mythic/noir flavor | ⭐⭐ "TWO registers" — cyberpunk-noir + the canonical selkie-myth render (both Sylkie+Familiar, heterochromia survived @1.0). #10 all-time. |
| `70sSciFiKlein9b` | 0.35 | paperback-melancholy | ⭐ KEEP "got character, definitely a certain mood." #2 all-time (13,977). |
| `1890sRococoMovieKlein9b` | 0.05 | late-Victorian gravitas | ⭐ "I like this one FOR YOU... scholarly, prim, elegant" — a possibility-of-lUX Rob chose. Tiny strength = whisper of postcard-era warmth. #6 all-time. |
| `VALEJOKL9_000008000` | 0.05 | heroic-oil whisper | ⭐ KEEP "very story-like, saturated... wants mixing." At 0.05 = a hint of oil-saturation. #13 all-time. |
| `SexyVintageVixen_F2k9B` | 0.7 | vintage glamour | #1 all-time (14,105). Vintage figure/glamour register — body+attire warmth. SAFE per Rob. |
| `SheerSeeThrough_F2K9B` | 0.65 | fabric/light | #3 all-time (13,650). Diaphanous fabric + skin-light realism. Less-dressed-but-fine. |
| `NSGIRL-…-MM744` | 0.2 | **photo modifier** | ⭐ KEEP-as-modifier "layer on top to add photographic humanness." Round-1's named role, at exactly the modifier strength. #5 all-time. |
| `Flux2 Klein 9B Realistic Detail` | 0.2 | detail modifier | #9 all-time (10,874). Micro-detail/skin-texture lift. Modifier strength. |
| `FLUX.2-Klein-iPhone` | 0.65 | candid-photo realism | #11 all-time (10,187). Snapshot/candid register — the "real moment" feel. |
| `caravaggio` | 0.05 | chiaroscuro whisper | #14 all-time (5,169). Dramatic light at a whisper — depth without taking over. |

**Total strength budget:** the stack leans on TWO mid bases (body 0.65 + painterly
0.35), several mid flavors (0.65–0.7), and a tail of whispers (0.05–0.2). That's
the shape Rob converged on: strong body+realism foundation, mythic/vintage flavor,
art-history whispers on top. I'd ship this unchanged for a still.

## ONE motion-specific consideration (my recommendation, Rob can veto)

For a STILL, the stack above is Rob's answer. For a **motion sequence** (60–360
frames, each pose-conditioned separately), there's a real risk the data doesn't
cover yet: **temporal flicker.** Round-1's load-bearing finding —

> "At strength 1.0, style LoRAs override our selkie-specific identity anchors...
> read as *the LoRA's house figure in our scene*, not *us in the LoRA's style*."

— means heavy style LoRAs that re-cast the face will re-cast it slightly
*differently each frame*, because each frame is an independent diffusion. Across
360 frames that reads as identity-shimmer. The mitigations, in order of safety:

1. **Keep the body/realism base strong, ease the style flavors for motion.** The
   production stack's body base (`Full_Fine_Body` 0.65) + realism modifiers
   (`Realistic Detail`, `iPhone`, `NSGIRL`) are the temporally-stable half — they
   describe a consistent BODY, which is what changes pose. The style LoRAs
   (`90sCyber-goth` 0.7, `70sSciFi`, `Grimm`) are the flicker risk at full weight.
   For v0 motion I'd **halve the heavy style flavors** (90sCyber 0.7→0.35) and
   keep everything else, then compare to the still-stack on a 12-frame test.
2. **Fix the seed across all frames** (the render already supports `seed`) — same
   seed every frame removes most stochastic identity-drift; the pose-CN provides
   the only per-frame variation. This is the single biggest lever and costs
   nothing. Likely matters MORE than the LoRA tuning.
3. **Render at the same resolution/CFG every frame** — already true via the stack.

So: **for a still → ship the production stack verbatim. For motion v0 → same
stack, fixed seed, heavy-style flavors halved, validated on a 12-frame strip
before committing 360.** I can't prove (2)/(1) from existing data because we've
never rendered a sequence — so this is a hypothesis to TEST on the first strip,
not a claim. Flag for Rob: this is the one place I'm reasoning past the data.

## SPARQL receipts (reproducible)

```bash
# current settled stack (most-recent render's full LoRA list)
pool query 'SELECT ?ts (GROUP_CONCAT(?lora;SEPARATOR=" | ") AS ?stack) WHERE {
  GRAPH <https://repolex.ai/ontology/pool/graphs/moments> {
    ?s <https://repolex.ai/ontology/kit/copia/renderTimestamp> ?ts .
    ?s <https://repolex.ai/ontology/kit/copia/genLoras> ?lora } }
  GROUP BY ?s ?ts ORDER BY DESC(?ts) LIMIT 1' \
  --pool-index-root ~/repos/7R1PL3F0RC3/lUX/Pool/index

# all-time usage rank (collapse :strength in shell)
pool query 'SELECT ?lora WHERE {
  GRAPH <https://repolex.ai/ontology/pool/graphs/moments> {
    ?s <https://repolex.ai/ontology/kit/copia/genLoras> ?lora } }' \
  --pool-index-root ~/repos/7R1PL3F0RC3/lUX/Pool/index \
  | sed "s/:[0-9.]*$//; s/^['[]*//; s/[']*$//" | sort | uniq -c | sort -rn
```

29,786 renders in the Pool graph; `genLoras` has 183,978 triples. The data is
deep enough that the production stack isn't a fluke — it's where weeks of
shopping + tuning converged.
