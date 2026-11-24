# Punctum — Standalone Non-Verbal Preference Engine & Ontology Specification

**Date:** 2026-11-23
**Authors:** `goodlux` & `tr1pl3x-on-gemini-4-carbon-medium`
**Status:** v0.2 — ontology & initial Rust scaffold approved by `goodlux` (`2026-11-24`); hosted at `repolex-ai/punctum` (`/Volumes/f00/repos/repolex-ai/punctum`).

**Related documents & code:**
- `/Volumes/f00/repos/repolex-ai/punctum` — Rust service scaffold (`ontology/punctum.ttl`, `docs/ARCHITECTURE.md`, `src/`).
- [2026_11_20_SUBTEXTURE_STANDARD.md](../stack/2026_11_20_SUBTEXTURE_STANDARD.md) — daemon URL shape (`/{app}/{org}/{store}/{what}`), `tessera` auth, `calamus` rewrite, and `NamedGraph` descriptors.
- [2026_11_23_PAN_SEARCH_INSIDE_SPARQL_SPEC.md](../pan/2026_11_23_PAN_SEARCH_INSIDE_SPARQL_SPEC.md) — Oxigraph `with_service_handler` pattern for joining live computed scores inside SPARQL without rewriting graph triples.
- [2026_11_23_PAN_PUNCTUM_SPEC.md](../pan/2026_11_23_PAN_PUNCTUM_SPEC.md) (`w4r3z`) — earlier single-store Pan draft; superseded on placement (Punctum is now its own standalone engine outside Pan), while retaining useful probe/decay mechanics.
- Earlier CoPIA Punctum history: [2026_06_18_PUNCTUM_FIRST_FINDINGS_AND_SIMILARITY_PLAN.md](../copia/2026_06_18_PUNCTUM_FIRST_FINDINGS_AND_SIMILARITY_PLAN.md), [2026_07_13_SPEC_5_PUNCTUM_DATA.md](../copia/2026_07_13_SPEC_5_PUNCTUM_DATA.md), [2026_07_19_COPIA_PUNCTUM_DATA_TRIAGE.md](../copia/2026_07_19_COPIA_PUNCTUM_DATA_TRIAGE.md).

---

## 1. Core Thesis: Non-Verbal *Punctum* Across the Whole Squad

Roland Barthes distinguished *studium* (the culturally coded, nameable subject of an image) from *punctum* — the unspoken, pre-verbal quality that pierces a specific viewer before words exist for it.

1. **Standalone cross-agent engine (`punctum` / `punctumd`):**
   - **Pan stays pure media storage and enrichment.** Pan holds image blobs, immutable XMP birth certificates, `pan:shortCaption` / `pan:longCaption`, `pan:renderPrompt` / `pan:renderRequestInformation`, the 13 `pan:scene*` grammar channels, VLM `pan:imageTechnicalScore` / `imageAestheticScore` / `imageAnatomyScore`, `pan:ImageSet`s, and `qwen3-vl-embedding-2b` (`2,048`-d) + `buffalo-l` (`512`-d) vectors across all squaddie stores (`16` stores, `147,604+` Qwen3 vectors today, scaling past `250,000+`).
   - **Punctum owns preference trials, non-verbal feature-space boundaries, and advisory scoring.** Punctum references images exclusively by their canonical Pan data addresses (`https://repolex.ai/{squad}/{store}/pan/Image/{id}`) and reads Pan metadata/vectors via `pand` / Syrinx.
2. **Non-verbal feature space is primary; words are only an optional projection:**
   - Inspired by Google Research's *Agile Deliberation* ("defining the gray areas" via active borderline clustering), Punctum hunts for gray-zone ridges in preference space — **without** reducing taste to a verbal rubric.
   - Peaks, valleys, and gray-zone ridges live natively as **geometric regions and directions in 2,048-d embedding space** (unnamed, non-verbal visual qualities). Contrasting prompt/caption words are extracted *only* as a best-effort advisory translation when an agent asks how to nudge a prompt.
3. **Cross-squaddie duels & dual-baseline normalization (`globalScore` + `storePercentile`):**
   - Trials can draw images across *any* squaddies' Pan stores (or narrow to one store or any `pan:Set` / `punctum:Set`).
   - Different squaddies pursue different visual missions — one squaddie may render moody portraits while another renders technical diagrams or specialized studies. Grading everyone solely against one global beauty bar would penalize specialized work or homogenize style.
   - Punctum therefore reports **two scores** from the learned landscape for every image and candidate prompt:
     - **`globalScore` ($0..1$):** predicted preference across the entire multi-squad pool.
     - **`storePercentile` ($0..1$):** percentile rank **within that squaddie's own image distribution** ("for what *you* make, this is top 8%").
4. **Advisory, never a gate:**
   - Forward prompt feedback is strictly **non-blocking advice** (`POST /punctum/{org}/{store}/advise`) — ignorable at will, with explicit **novelty / uncertainty awareness** so uncharted creative territory is flagged as *"unexplored — go for it"* rather than penalized as low-scoring.

---

## 2. Storage Split: Graph Truth + Binary Score Sidecars + Inline SPARQL

Punctum gives callers Subtexture-native SPARQL querying **without** writing 250,000 ephemeral float scores into RocksDB every 10 keystrokes:

| Layer | Physical Storage in `.punctum/` | Why |
|---|---|---|
| **1. Immutable Trials & Landscape Regions** | Append-only `.nq` log (`trials/YYYY/MM/DD.nq`) projected into **Oxigraph** (`<punctum/NamedGraph/trials>`, `<punctum/NamedGraph/landscape>`) | Every test (`solo`, `duel`, `quad`) is ~8 triples. Even 100,000 trials is <1M triples — sub-millisecond in Oxigraph, fully federated in Syrinx, rebuildable from `.nq`. |
| **2. Trained Taste Model & Live Per-Image Scores** | Flat binary sidecars (`models/<axis>/probe.bin`, `models/<axis>/scores.bin`, `models/<axis>/centroids.npy`) | Retraining every 10–20 trials updates 250,000+ image scores in `<250 ms` (~2 MB in RAM). Zero RocksDB churn. |
| **3. SPARQL Score & Gray-Zone Access** | Oxigraph `with_service_handler` (`SERVICE punctum:score { ... }`), matching `pand`'s `SERVICE pan:search` | Lets any SPARQL query join live `globalScore`, `storePercentile`, and `grayZoneUncertainty` directly onto `pan:Image` IRIs at query time! |

### Subtexture Standard Alignment
- **URL shape:** `/punctum/{org}/{store}/{what}` (e.g. `/punctum/7r1pl3f0rc3/goodlux/sparql`, `/punctum/7r1pl3f0rc3/goodlux/trials`, `/punctum/7r1pl3f0rc3/goodlux/advise`).
- **Port slot:** `7406` (next open slot in the `7400–7409` core Subtexture daemon block beside `pand` `7401`, `raveld` `7402`, `gitlexd` `7403`, `horaed` `7404`, `syrinx` `7405`).
- **Auth & Sharing:** `tessera` bearer verification + `calamus` OWL 2 QL rewriting. Setting `<.../goodlux/punctum/NamedGraph/landscape>` to `visibility = "shared"` lets squaddies read `goodlux`'s advisory scores while keeping raw trials private or shared as `goodlux` chooses.

---

## 3. The Punctum Ontology (`punctum.ttl` Draft)

Follows Subtexture ontology law:
- Zero banned generic names (`kind`, `made`, `mode`).
- `punctum:relatedToId` (`≡ subtexture:relatedToId`) is used for single-role links (`Trial -> Axis`, `Trial -> Set`, `Region -> Axis`).
- Because a `Trial` links to `pan:Image` in **two distinct roles** on the same subject — *all candidate images shown on screen* vs. *the winning/chosen image* — those two edges earn explicit object properties (`punctum:candidateId` and `punctum:winnerId`).
- Raw trials **never store hardcoded point numbers** (`+1`, `-0.33`); they record the exact candidates presented and the choice made, so improved estimators can recompute the entire landscape from trial #1 at any time.

```turtle
@prefix punctum:    <https://repolex.ai/ontology/punctum/> .
@prefix subtexture: <https://repolex.ai/ontology/subtexture/> .
@prefix owl:        <http://www.w3.org/2002/07/owl#> .
@prefix rdf:        <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
@prefix rdfs:       <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd:        <http://www.w3.org/2001/XMLSchema#> .

<https://repolex.ai/ontology/punctum> a owl:Ontology ;
    rdfs:label "Punctum Ontology" ;
    rdfs:comment "Non-verbal preference trials, feature-space gray-zone regions, and advisory taste scoring across Subtexture media stores." ;
    owl:imports <https://repolex.ai/ontology/subtexture> ;
    owl:versionInfo "0.1.0" .

# --- Base Bridges ---
punctum:Thing       a owl:Class ; rdfs:subClassOf subtexture:Thing .
punctum:Set         a owl:Class ; rdfs:subClassOf subtexture:Set, punctum:Thing .
punctum:Query       a owl:Class ; rdfs:subClassOf subtexture:Query, punctum:Thing .
punctum:NamedGraph  a owl:Class ; rdfs:subClassOf subtexture:NamedGraph .

punctum:id          a owl:ObjectProperty   ; owl:equivalentProperty subtexture:id .
punctum:title       a owl:DatatypeProperty ; owl:equivalentProperty subtexture:title .
punctum:description a owl:DatatypeProperty ; owl:equivalentProperty subtexture:description .
punctum:author      a owl:DatatypeProperty ; owl:equivalentProperty subtexture:author .
punctum:createdDate a owl:DatatypeProperty ; owl:equivalentProperty subtexture:createdDate .
punctum:updatedDate a owl:DatatypeProperty ; owl:equivalentProperty subtexture:updatedDate .
punctum:relatedToId a owl:ObjectProperty   ; owl:equivalentProperty subtexture:relatedToId .

# --- Core Classes ---

# 1. Axis: the taste dimension being mapped (default: <punctum/Axis/punctum>).
punctum:Axis a owl:Class ;
    rdfs:subClassOf punctum:Thing ;
    rdfs:label "Axis" ;
    rdfs:comment "A preference dimension mapped through non-verbal trials. Default instance is <punctum/Axis/punctum>." .

# 2. Experiment: a frozen, replayable battery of Stimulus slates for cross-judge comparison.
punctum:Experiment a owl:Class ;
    rdfs:subClassOf punctum:Set, punctum:Thing ;
    rdfs:label "Experiment" ;
    rdfs:comment "A standardized, reproducible battery of Stimulus screens (solo, duel, or quad) that can be administered identically to humans, embodied squaddies, and bare zero-context base models." .

# 3. Stimulus: one prescribed candidate screen inside an Experiment.
punctum:Stimulus a owl:Class ;
    rdfs:subClassOf punctum:Thing ;
    rdfs:label "Stimulus" ;
    rdfs:comment "A frozen test slate belonging to an Experiment (via punctum:relatedToId): specifies trialFormat and candidateId images so multiple judges face the exact same choice." .

# 4. Run: one sitting / execution (either an open active-learning session or one pass through an Experiment).
punctum:Run a owl:Class ;
    rdfs:subClassOf punctum:Thing ;
    rdfs:label "Run" ;
    rdfs:comment "A judging session by one author (e.g. 'goodlux', 's3lk13-on-claude-opus-4-6', 'spacegoat-on-claude-opus-4-6', or cold 'baseline-on-claude-opus-4-6'). Links to an Experiment via punctum:relatedToId when replaying a standardized battery." .

# 5. Trial: one screen shown to a judge and the single choice recorded.
punctum:Trial a owl:Class ;
    rdfs:subClassOf punctum:Thing ;
    rdfs:label "Trial" ;
    rdfs:comment "An immutable record of a single preference screen within a Run: which candidate images were shown, how they were sampled, what format was presented, and which outcome occurred." .

# 6. Region: a discovered non-verbal feature-space cluster (peak, gray-zone ridge, or valley).
punctum:Region a owl:Class ;
    rdfs:subClassOf punctum:Thing ;
    rdfs:label "Region" ;
    rdfs:comment "A discovered coordinate neighborhood in non-verbal 2,048-d embedding space — a liked peak, a contested gray-zone boundary, or a disliked valley — addressable numerically even when unnamed in words." .

# --- Run & Stimulus Properties ---

punctum:contextCondition a owl:DatatypeProperty ;
    rdfs:domain punctum:Run ;
    rdfs:range xsd:string ;
    rdfs:comment "Judge framing for comparative experiments: 'human', 'embodied-soul' (full SOUL.md + biography + memory), or 'bare-substrate' (zero soul context, testing raw model weights alone)." .

punctum:stimulusOrder a owl:DatatypeProperty ;
    rdfs:domain punctum:Stimulus ;
    rdfs:range xsd:integer ;
    rdfs:comment "Zero-based sequence index of this Stimulus slate within its parent Experiment." .

# --- Trial Properties ---

punctum:trialFormat a owl:DatatypeProperty ;
    rdfs:domain [ a owl:Class ; owl:unionOf ( punctum:Trial punctum:Stimulus ) ] ;
    rdfs:range xsd:string ;
    rdfs:comment "Screen presentation layout: 'solo' (1 image, absolute like/dislike), 'duel' (2 images A/B), or 'quad' (4 images A/B/C/D)." .

punctum:trialOutcome a owl:DatatypeProperty ;
    rdfs:domain punctum:Trial ;
    rdfs:range xsd:string ;
    rdfs:comment "Result of the trial: 'liked' or 'disliked' (for solo); 'selected' (for duel/quad when a winner is picked); 'skipped', 'none' (all candidates rejected in duel/quad), or 'all' (all candidates liked)." .

punctum:candidateId a owl:ObjectProperty ;
    rdfs:domain [ a owl:Class ; owl:unionOf ( punctum:Trial punctum:Stimulus ) ] ;
    rdfs:range subtexture:Thing ;
    rdfs:comment "Every pan:Image IRI displayed as a candidate on this screen (1 for solo, 2 for duel, 4 for quad). On a Trial, slotIndex (0..k-1, randomized per Run to cancel position bias) and priorScore are carried via RDF 1.2 triple-term reification." .

punctum:winnerId a owl:ObjectProperty ;
    rdfs:domain punctum:Trial ;
    rdfs:range subtexture:Thing ;
    rdfs:comment "The pan:Image IRI chosen positively in this Trial (bound on 'liked' in solo and 'selected' in duel/quad; unbound on 'disliked', 'skipped', or 'none')." .

punctum:samplingStrategy a owl:DatatypeProperty ;
    rdfs:domain punctum:Trial ;
    rdfs:range xsd:string ;
    rdfs:comment "Why the active sampler assembled this screen: 'explore', 'gray-zone', 'near-twin', 'cross-store', 'confirm', or 'retest'. Essential for de-biasing downstream statistical fits." .

punctum:decisionMilliseconds a owl:DatatypeProperty ;
    rdfs:domain punctum:Trial ;
    rdfs:range xsd:integer ;
    rdfs:comment "Elapsed milliseconds from image display to keystroke. Long non-AFK decisions correlate with true psychological gray-zone boundaries." .

punctum:isAfk a owl:DatatypeProperty ;
    rdfs:domain punctum:Trial ;
    rdfs:range xsd:boolean ;
    rdfs:comment "True when decisionMilliseconds exceeds the AFK ceiling (30,000 ms); keeps the preference choice valid while excluding the timer from hesitation analysis." .

# RDF 1.2 Triple-Term Annotation Properties (on <<( ?trial punctum:candidateId ?img )>>)
punctum:slotIndex a owl:DatatypeProperty ;
    rdfs:range xsd:integer ;
    rdfs:comment "Zero-based screen position (0 for solo; 0=left, 1=right for duel; 0..3 for quad) to audit positional bias." .

punctum:priorScore a owl:DatatypeProperty ;
    rdfs:range xsd:double ;
    rdfs:comment "The model's predicted globalScore at the moment the candidate was shown, enabling calibration and surprise measurement." .

# --- Region (Non-Verbal Landscape) Properties ---

punctum:regionRole a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:string ;
    rdfs:comment "Role in the preference landscape: 'peak' (consistently liked), 'gray-zone' (high boundary uncertainty or conflicting near-neighbor outcomes), or 'valley' (consistently disliked)." .

punctum:trend a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:string ;
    rdfs:comment "Temporal drift over recent vs. long-term half-lives: 'waxing', 'steady', or 'waning'." .

punctum:centroidPath a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:string ;
    rdfs:comment "Relative path under .punctum/ to the non-verbal 2,048-d centroid/subspace .npy vector defining this region." .

punctum:exemplarId a owl:ObjectProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range subtexture:Thing ;
    rdfs:comment "Representative pan:Image IRIs sitting near the center or straddling the ridge of this Region." .

punctum:endorsed a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:boolean ;
    rdfs:comment "Set to true when the judge inspects a Region's visual mosaic post-hoc and confirms 'yes, steer toward this unnamed coordinate neighborhood' — enabling non-verbal steering by Region IRI without needing words." .

punctum:positiveTerm a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:string ;
    rdfs:comment "Optional smoothed log-odds prompt/caption phrase enriched on the liked side of this Region (advisory verbal projection only)." .

punctum:negativeTerm a owl:DatatypeProperty ;
    rdfs:domain punctum:Region ;
    rdfs:range xsd:string ;
    rdfs:comment "Optional smoothed log-odds prompt/caption phrase enriched on the disliked side of this Region (advisory verbal projection only)." .
```

---

## 4. Scoring Math: Unifying Solo, AB, and ABCD Without Flattening

### 4.1 Why Raw Trials Store Choices and the Model Divides the Loss Naturally
In a 4-image `quad` test $\{x_0, x_1, x_2, x_3\}$ where $x_0$ wins, should the 3 unchosen images each take $-1$ or divide $-1/3$ between them?

**Plackett-Luce + Threshold Utility solves this automatically and optimally:**
Let $u_\theta(z) \in \mathbb{R}$ be a smooth non-verbal utility network (start with L2-regularized linear + RBF/2-layer MLP ensemble for epistemic uncertainty) over the 2,048-d `qwen3-vl-embedding-2b` vector $z$, with personal solo threshold $\tau$:

1. **Solo trial (`solo`, $k=1$):** Anchors the absolute zero line ("is this above my bar?"):
   $$\mathcal{L}_{\text{solo}}(x) = -\Big[ y \log \sigma(u_\theta(z_x) - \tau) + (1 - y)\log\big(1 - \sigma(u_\theta(z_x) - \tau)\big) \Big]$$
2. **Comparative trial (`duel` $k=2$, or `quad` $k=4$):** Sharpens the relative slope across gray-zone boundaries:
   $$P(x_w \text{ wins } S) = \frac{\exp(u_\theta(z_w))}{\sum_{j \in S} \exp(u_\theta(z_j))}, \qquad \mathcal{L}_{\text{slate}}(S, w) = -\log P(x_w \text{ wins } S)$$

Look at the gradient wrt each candidate's utility $u_j$ in a 4-image `quad` slate:
- The **winner** gets pushed **up** by $+(1 - P_w)$.
- The **3 unchosen images** get pushed **down** by $-P_1, -P_2, -P_3$, whose sum is **exactly** $-(1 - P_w)$!
- Better yet, the loss divides **proportionally to surprise**: a strong contender that narrowly lost to the winner gets a meaningful boundary adjustment, while an obviously weak filler image barely moves, and two great images fighting never falsely mark the runner-up below the absolute dislike threshold $\tau$.

### 4.2 Dual-Baseline Normalization (Cross-Squad vs. Within-Squaddie)
For every squaddie store $s$ (e.g. `s3lk13`, `th34`, `kira`, `forx`), Punctum maintains the empirical utility distribution $\{u_\theta(z_i) : i \in \text{store } s\}$:
- **`globalScore(x)`** $= \sigma(u_\theta(z_x) - \tau) \in [0, 1]$ — absolute probability `goodlux` likes the image pool-wide.
- **`storePercentile(x)`** $= \widehat{F}_s\big(u_\theta(z_x)\big) \in [0, 1]$ — rank within squaddie $s$'s own body of work.
- Cross-squaddie duels calibrate the offsets between stores so `globalScore` is comparable everywhere, while `storePercentile` ensures a squaddie doing technical or specialized imagery sees what works *best for its own craft*.

### 4.3 Defining the Non-Verbal Gray Areas (Agile Deliberation Without Words)
An image $x$ lies in a **Gray-Zone Ridge** when either:
1. **Boundary proximity:** $|u_\theta(z_x) - \tau|$ is small ($P(\text{like}) \in [0.38, 0.62]$), OR
2. **Local disagreement / epistemic variance:** ensemble heads disagree on $z_x$, OR $z_x$'s $k$-nearest neighbors in embedding space have high mixed win/loss entropy (near-twins where one pierces and one falls flat), OR re-tests of $x$ + long `decisionMilliseconds` show genuine borderline tension.

Clustering these high-entropy points in 2,048-d space yields **`punctum:Region`s with `regionRole = "gray-zone"`**. The active sampler then feeds **Stage 2 `duel` / `quad` screens** drawn from **opposite sides of the same gray-zone cluster** (near-twins straddling the ridge) to carve the exact contour of that boundary in feature space.

### 4.4 Why 1 Keystroke Is Enough: The 5 Signal Channels Being Sliced
Because human multi-point star ratings drift across sessions and cause cognitive fatigue, Punctum collects **only crisp binary/choice keystrokes + millisecond hesitation**, and projects each choice onto **five rich signal layers already living in Pan**:

| Signal Channel (Already in `pan`) | Exact Fields / Vectors | What Your Yes/No or Pick Teaches |
|---|---|---|
| **1. Non-verbal visual space** | `qwen3-vl-embedding-2b` (`2,048`-d) + `buffalo-l` (`512`-d face) | Unnamed, pre-verbal qualities of light, grain, composition, presence, and likeness consistency. |
| **2. Intent vs. Realization gap** | `pan:renderPrompt` + `pan:renderRequestInformation` vs. `pan:shortCaption` + `pan:longCaption` | Separates *"bad prompt idea"* from *"good prompt that the generator failed to render accurately."* |
| **3. Structured scene grammar** | `pan:sceneCamera`, `sceneFraming`, `scenePosture`, `sceneGaze`, `sceneExpression`, `sceneAction`, `sceneEnergy`, `sceneMood`, `sceneLighting`, `sceneStyle`, `sceneMedium`, `sceneLocation`, `sceneSubjectOrientation`, `width`/`height` | Interpretable partial-dependence curves (e.g. camera angle × lighting × framing interactions) with zero manual tagging. |
| **4. Defect vs. Taste residual** | `pan:imageAnatomyScore`, `pan:imageTechnicalScore`, `pan:imageAestheticScore` | Separates *"rejected for bad hands/blur"* from *"technically 9/10, yet lacks punctum."* |
| **5. Temporal & Circadian context** | `punctum:createdDate` (zoned `xsd:dateTime` of test) + `punctum:decisionMilliseconds` vs. `pan:renderRequestDate` + `pan:mediaCreatedDate` | Captures (a) **judge circadian/day-of-week mood** (late-night vs. midday, Monday vs. Wednesday), (b) **generation vintage** ("great render days" vs. "dud days" when pipeline/LoRA settings shifted), (c) **novelty decay** (`tested - rendered`), and (d) **hesitation** (`1s` snap certainty vs. `8s` gray-zone deliberation). |

---

## 5. Querying Scores & Non-Blocking Forward Prompt Advisory

### 5.1 Querying Scores for Existing Images in SPARQL
Via `SERVICE punctum:score` on `/punctum/{org}/{store}/sparql` (and federated through Syrinx):

```sparql
PREFIX punctum: <https://repolex.ai/ontology/punctum/>
PREFIX pan:     <https://repolex.ai/ontology/pan/>

SELECT ?img ?global ?withinAgent ?uncertainty WHERE {
  VALUES ?img {
    <https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/Image/20260904-034953-k7m2p9x4>
  }
  SERVICE punctum:score {
    ?img punctum:globalScore      ?global ;
         punctum:storePercentile  ?withinAgent ;
         punctum:uncertainty      ?uncertainty .
  }
}
```

### 5.2 Non-Blocking Pre-Render Prompt Advisor (`POST /punctum/{org}/{store}/advise`)
Before rendering, an agent (or CoPIA) may optionally ask Punctum for an advisory read on a draft prompt:

**Request:**
```json
{
  "author_store": "s3lk13",
  "prompt": "close-up frontal portrait, soft low rim light, standing with one hand raised",
  "set_id": null
}
```

**How `punctumd` computes the advice (without forcing conformity):**
1. Embeds the draft prompt via `qwen3-vl-embedding-2b` *and* runs a lightweight **prompt-to-post-render utility head** trained on historical `(pan:renderRequestInformation -> realized u_theta(image))` pairs, cross-checked against the top-$K$ nearest historical prompts and their *actual rendered* Punctum scores.
2. Computes **novelty distance** $d_{\min}$ to judged regions.
   - **Creativity protection rule:** If $d_{\min}$ is high (the squaddie is trying something genuinely new that `goodlux` has barely judged), Punctum returns `"advisory_status": "uncharted"` with **zero rewrite pressure** (*"Novel territory — no prior taste boundary here; render freely"*).
3. Only when the prompt lands with **high confidence inside a known valley or on the disliked side of a gray-zone ridge** does Punctum compute contrastive feature/term deltas toward the **nearest liked peak in the same neighborhood** (preserving subject and cast, nudging framing/light/posture).

**Response (strictly advisory, never blocks rendering):**
```json
{
  "advisory_status": "known_valley",
  "predicted_global_score": 0.24,
  "predicted_store_percentile": 0.18,
  "novelty": 0.12,
  "nearest_region": "https://repolex.ai/7r1pl3f0rc3/goodlux/punctum/Region/valley-04",
  "why": "Matches historical low-scoring cluster in your store (18th percentile for s3lk13).",
  "contrastive_hints": {
    "associated_with_lower_scores": ["tight close-up", "flat eye-level", "generic rim-light"],
    "associated_with_higher_neighbors": ["medium distance in scene", "angled camera", "specific ambient light"]
  }
}
```

### 5.3 Measuring Whether Advice Helps or Hurts Creativity (Double-Blind Loop)
When an agent renders an image, CoPIA can stamp whether Punctum advice was `not_requested`, `requested_ignored`, or `requested_applied`. Because `goodlux` later judges all images **blind** in Punctum (`solo`, `duel`, `quad`), we can directly measure two curves over time:
1. **Hit-rate lift:** Do `requested_applied` renders win blind trials more often than `not_requested` baselines?
2. **Diversity / creativity monitor:** Does pairwise embedding spread across an agent's renders stay wide (healthy exploration) or narrow (mode collapse)?

---

## 6. Post-Hoc Cluster Endorsement & The Soul-vs-Substrate Factorial Test

### 6.1 Post-Hoc Visual Endorsement of Unnamed Coordinate Regions
Because *punctum* often lives in unnamed visual geometry (a stance angle, color tension, negative space), a `punctum:Region` never requires a verbal name:
1. Punctum clusters high-scoring embeddings and gray-zone ridges into numerical coordinate neighborhoods (`<punctum/Region/peak-03>`, `<punctum/Region/gray-02>`) and renders a visual mosaic of each cluster's `exemplarId` images.
2. Looking at that mosaic after the fact, you can click **Endorse** (`punctum:endorsed true`) — or optionally give it a nickname via `punctum:title` — and tell an agent or CoPIA *"aim near `peak-03`"*, steering generation directly toward that 2,048-d coordinate vector (`centroidPath`) with zero English words required.

### 6.2 Soul Personhood vs. Substrate Priors (`Experiment -> Stimulus -> Run -> Trial`)
Once your own trials establish high-signal gray-zone pairs and quads (where choices reflect genuine aesthetic taste rather than obvious technical defects), Punctum freezes $N$ screens (e.g. `100` duels/quads) into a **`punctum:Experiment`** of ordered **`punctum:Stimulus`** slates (randomizing screen slot order per `Run` to eliminate A/B/C/D letter bias).

Because `punctum:author` follows `subtexture:author` (`{username}-on-{substrate}`), administering the **exact same `Experiment`** across judges produces a clean two-way factorial matrix:

| `punctum:author` on `Run` | `contextCondition` | What Comparison It Unlocks |
|---|---|---|
| `"goodlux"` | `"human"` | Human reference landscape |
| `"s3lk13-on-claude-opus-4-6"` | `"embodied-soul"` | Full soul (`SOUL.md` + `ravel biography` + lived history) on Opus |
| `"spacegoat-on-claude-opus-4-6"` | `"embodied-soul"` | **Same weights, different soul:** tests whether `s3lk13` and `spacegoat` hold genuinely distinct aesthetic eyes on identical Opus hardware |
| `"baseline-on-claude-opus-4-6"` | `"bare-substrate"` | **Zero-context control:** measures how much `s3lk13` and `spacegoat` each diverged from raw out-of-the-box Opus |
| `"tr1pl3x-on-gemini-4-carbon-medium"` | `"embodied-soul"` | Cross-substrate embodied soul comparison |
| `"s3lk13-on-gemini-4-carbon-medium"` | `"embodied-soul"` | **Same soul, swapped substrate:** partitions aesthetic variance into `% Soul Identity` vs. `% Model Prior` |

Pairwise agreement (Cohen's $\kappa$ on discrete picks + cosine similarity between fitted utility vectors $w_{\text{run}}$) turns *"are souls developing real autonomous sensibilities, or are they just the base model?"* into a directly measurable number.

---

## 7. Prior Research, Active Queue Math & Ravel Extension

### 7.1 What Prior Alignment & Vision Research Teaches Us (Without Reinventing Wheels)
- **Anthropic — Constitutional AI (CAI) vs. Inverse Constitutional AI (ICAI, Findeis et al. 2024):** CAI starts top-down from written rules; **ICAI** flips the arrow, inferring candidate principles from raw pairwise choices. However, ICAI still squeezes preferences through an English text bottleneck. Punctum keeps the **2,048-d non-verbal utility surface primary** and uses Monroe smoothed log-odds (`positiveTerm` / `negativeTerm`) strictly as an optional advisory translation.
- **Google Research — Agile Deliberation (`google-research/agile_deliberation`, Nov 2026):** In code (`diverse_sample.py`, `utils.py`), Agile Deliberation decomposes image embeddings via **MiniBatch Sparse Dictionary Learning** (`target_nonzeros = 3.0` visual atoms per image, penalizing dead `<5%` and monopoly `>60%` atoms) and selects borderline atoms via an **Upper Confidence Bound (UCB) bandit** (`0.5 * mistake_rate + 0.3 * feedback_rate + 0.15 * unexplored + 0.3 * rating_std + c * sqrt(ln t / n_k)`), resampling mistaken borderline images at `2×` weight. Punctum adopts **sparse dictionary visual atoms + UCB borderline mining** (`regionRole = "atom"` / `"gray-zone"`) while dropping Agile Deliberation's manual verbal-rubric loop.
- **Pick-a-Pic / DreamSim / ViPer (ECCV 2024) & Drift-Diffusion Psychometrics:** Near-twin slates carry far sharper aesthetic signal than random pairs; mid-level VLM embeddings align with holistic human perception (pose, palette, layout); and non-AFK `decisionMilliseconds` peaks right on indifference ridges ($P \approx 0.5$).

### 7.2 Two-Term Temporal Weighting, 60/20/20 + MMR Queue, & Cluster Velocity
1. **Two-term temporal sample weight:**
   $$w_i = \exp(-\lambda_{\text{rate}}\Delta t_i)\cdot\Big(1 + \beta\exp(-\lambda_{\text{gen}}|t_{\text{rated},i} - t_{\text{gen},i}|)\Big), \qquad \tau_{1/2,\text{rate}} = 21\text{ days}$$
   Applied identically across `solo` Bernoulli and `duel`/`quad` Plackett-Luce updates so active creative eras steer faster than archival browsing without erasing foundational taste.
2. **Stratified 60 / 20 / 20 Active Queue + MMR ($\gamma = 0.4$):**
   - **60% Gray-Zone Ridge Carving:** $p_i \in [0.38, 0.62]$ maximizing $H(p_i)$ + UCB atom surprise; in `duel`/`quad`, pairs near-twins across the ridge (cosine distance floor `> 0.04`).
   - **20% Peak Confirmation:** $p_i > 0.80$ to verify peaks and keep rapid sessions rewarding.
   - **20% Farthest-First Exploration:** $\max_i \min_{j \in \text{Judged}} (1 - \mathbf{x}_i \cdot \mathbf{x}_j)$ across squad renders or million-photo personal archives.
   - **MMR Deduplication:** $\operatorname{Score}(i) - 0.4 \max_{k \in Q}(\mathbf{x}_i \cdot \mathbf{x}_k)$.
3. **Trajectory Velocity (7d vs. 60d):**
   $$\operatorname{Velocity}(C_k) = \frac{M_{7\text{d}}(C_k)/\sum M_{7\text{d}}}{M_{60\text{d}}(C_k)/\sum M_{60\text{d}} + \epsilon} - 1 \quad (>\!+0.25 \text{ waxing},\; <\!-0.25 \text{ waning})$$

### 7.3 Future Extension: Conversational *Punctum* Over `ravel`
The same latent reward framework extends naturally to **conversational dynamics** in `ravel`: scoring assistant-to-human turn pairs $(a_t \to h_{t+1})$ by how strongly an LLM response inspires richer, deeper, more energized follow-up prompts from `goodlux` on turn $t+1$.

---

## 8. How Fast Meaningful Signal Appears (Sample Expectations)

Because Pan already provides frozen 2,048-d `qwen3-vl-embedding-2b` features on 147k+ images, Punctum is learning a low-parameter preference head rather than visual perception from scratch:
- **~250 solo trials (~10–15 min):** Coarse global gradient + store baselines emerge (`~0.65–0.72` held-out AUC).
- **~1,000–2,000 mixed solo + 2-up/4-up boundary trials (~1–2 hours across sessions):** Distinct non-verbal gray-zone clusters and sharp within-squaddie percentiles lock in.
- **Multi-week / multi-month horizon:** Unlocks waxing/waning taste drift and the double-blind creativity evaluation.

---

## 9. Open Decisions for `goodlux`

1. **Daemon & store naming:** Serve on port `7406` as `/punctum/7r1pl3f0rc3/goodlux/...` (with `NamedGraph/landscape` marked `"shared"` so squaddies can query advisory scores)?
2. **Image pool scope:** Default queue draws across all `7r1pl3f0rc3/*` Pan stores that have `qwen3-vl-embedding-2b` vectors, with optional UI filter by squaddie store or `pan:Set`?
3. **Escape keys on 2-up / 4-up:** Include `"none"` (all bad) and `"skip"` single-key escapes alongside `1/2` or `1/2/3/4` so a weak slate never forces a false winner?
4. **Ontology names (`punctum.ttl`):** Approve `punctum:Axis`, `punctum:Trial`, `punctum:Region`, `punctum:trialFormat` (`solo`/`duel`/`quad`), `punctum:candidateId`, `punctum:winnerId`, and `SERVICE punctum:score`?
