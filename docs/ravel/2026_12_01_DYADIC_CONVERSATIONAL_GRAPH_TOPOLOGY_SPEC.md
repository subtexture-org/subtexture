# Dyadic Conversational Graph Topology: SPO Spectra, Hermitian Flux, and Epiplexity over Ravel

**Status:** Draft Specification  
**Author:** `tr1pl3x` (for `goodlux` and `spacegoat`)  
**Related Repos:** `repolex-ai/ravel`, `repolex-ai/spectral-doc-analyser`, `repolex-ai/semantic-oscilloscope`

---

## 1. Purpose

Standard evaluation of human–model dialogue treats turns in isolation and grades only the assistant's output. In real collaborative work, dialogue is a coupled dynamical system: each assistant turn $a_t$ shapes the human turn $h_{t+1}$ that follows it, and narrative pivots emerge across dozens of turns rather than inside single messages.

Three simpler measurement passes over transcript data each hit a structural ceiling:

1. **Lexical heuristics (word lists and regexes):** Confuse celebratory or emphatic phrasing containing negation words with error correction, and confuse pasted terminal output with speaker energy unless aggressively stripped.
2. **Single-turn zero-shot classifiers (e.g., span/label classifiers on $h_{t+1}$ alone):** Confuse long, constructive architectural counter-proposals with error correction because both propose alternatives, while missing whether $h_{t+1}$ actually builds on $a_t$.
3. **Context-blind LLM judges (scoring $h_{t+1}$ without prior turns):** Separate terse command-giving from exploratory prose, yet cannot tell whether an idea in $h_{t+1}$ is genuinely new structure, a repetition of an earlier turn, or a repair of a broken assistant claim.

This specification formalizes an alternative grounded in two earlier prototypes (`spectral-doc-analyser` and `semantic-oscilloscope`) and Finzi et al.'s bounded-observer information theory (*From Entropy to Epiplexity*, `arXiv:2601.03220`): **representing a conversation as a turn-indexed Subject–Predicate–Object (SPO) knowledge graph $G_t$ and measuring how each $(a_t \to h_{t+1})$ transition transforms the topology and spectral structure of $G_t$.**

---

## 2. Lessons Consolidated from Prior Prototypes

Before defining the unified model, three empirical findings from the earlier prototypes determine what is retained and what is retired:

### 2.1 Why SPO Graphs Replace Token Chains
In `spectral-doc-analyser`, token-level complex amplitude vectors exhibited `~0.98` cosine similarity even across unrelated negative-control documents because positive token frequencies follow a universal Zipf curve. Moving from linear token chains to extracted `(Subject, Predicate, Object)` entity-relation graphs eliminated surface vocabulary confounds and preserved topological structure across translations (English, Spanish, German).

### 2.2 Avoiding Static Sorted-Eigenvalue Inflation
Comparing two static graphs by taking the Pearson correlation of their sorted Laplacian eigenvalues ($0 = \lambda_1 \le \lambda_2 \le \dots \le \lambda_k$) inflates similarity because any two sparse graphs have monotonically non-decreasing spectra. Cross-conversation comparisons must either normalize against a degree-matched configuration-model null or compare heat-kernel traces / spectral densities. More importantly, **tracking $\Delta G_t = G_t \setminus G_{t-1}$ turn by turn within a single conversation requires no cross-document size matching.**

### 2.3 Aligning the Epiplexity Sign with Finzi et al. (`arXiv:2601.03220`)
An early formula in `semantic-oscilloscope` defined local epiplexity as $|\text{Im}(\text{flux})| / |\text{Re}(\text{flux})|$ and labeled high-imaginary / low-real regions (ungrounded pseudorandomness) as high epiplexity. Under Finzi et al.'s Theorem 9, pseudorandomness has **high time-bounded entropy $H_T$ and near-zero epiplexity $S_T$**.

In the corrected formulation below:
- **Epiplexity ($S_T$)** corresponds to **learnable structural information** — directional semantic tension ($\text{Im}$) that *resolves* into persistent graph connectivity and stable eigenmodes ($\text{Re}$).
- **Time-bounded entropy ($H_T$)** corresponds to **unresolved residual volatility** — ungrounded claims, isolated noise, or dense local buzzword cliques that fail to integrate into global structure.

---

## 3. Mathematical Framework

### 3.1 Turn-Indexed Conversational Knowledge Graph

Let a `ravel:TranscriptGraph` consist of an ordered reply spine of turns $\tau_1, \tau_2, \dots, \tau_N$ linked by `ravel:parentTurn`, restricted to speaker-authored text (`ravel:textOrigin = "authored"`, excluding pasted tool logs).

At each turn $t$, an extractor maps the turn text into:
- **Entity mentions** $M_t = \{(e, \text{type}, [\text{char}_{\text{start}}, \text{char}_{\text{end}}])\}$, canonicalized to graph nodes $u \in V_t$.
- **Asserted directed relations** $E_t^{+} = \{(u, p, v, t, \text{actor}_t)\}$, where $p$ is a normalized predicate, $t$ is the turn index, and $\text{actor}_t$ records `(role, username, model)` from `ravel:role` and `ravel:author`.
- **Retracted or negated relations** $E_t^{-} = \{(u, p, v, t, \text{actor}_t)\}$, emitted when turn $t$ explicitly rejects, contradicts, or replaces an earlier relation $(u, p, v') \in E_{<t}^{+}$.

The cumulative active graph after turn $t$ is:

$$V_t = \bigcup_{s=1}^{t} V(\tau_s), \qquad E_t = \left(\bigcup_{s=1}^{t} E_s^{+}\right) \setminus R_t$$

where $R_t$ is the set of prior assertions superseded by $E_{\le t}^{-}$.

### 3.2 Normalized Graph Laplacian and Phase Coordinates

Let $A_t$ be the symmetric edge-weight matrix of the undirected projection of $G_t$ (weighted by assertion count with exponential turn-recency decay $e^{-(t - s)/\gamma}$ if windowed, or unit weights for full-thread topology), and $D_t = \text{diag}(\sum_v A_{t,uv})$. The symmetric normalized Laplacian is:

$$L_{\text{sym}}(G_t) = I - D_t^{-1/2} A_t D_t^{-1/2}$$

with spectrum $0 = \tilde{\lambda}_1 \le \tilde{\lambda}_2 \le \dots \le \tilde{\lambda}_{|V_t|} \le 2$ and orthonormal eigenvectors $U_t = [\mathbf{u}_1, \dots, \mathbf{u}_k]$. Because $\tilde{\lambda}_i \in [0, 2]$ regardless of graph size, spectral quantities remain scale-bounded as the conversation grows.

Each node $u \in V_t$ receives a $k$-dimensional spectral phase coordinate ($k = \min(32, |V_t|)$):

$$\boldsymbol{\theta}_u(t) = \bigl(U_t[u, 1], \dots, U_t[u, k]\bigr) \in \mathbb{R}^k$$

### 3.3 Node Wavefunction and Hermitian Interaction

Each node $u \in V_t$ carries a complex state $\psi_u(t) = \bigl(r_u(t) + i\, d_u(t)\bigr) e^{i \phi_u(t)}$ (evaluated per eigenmode and summed, or with $\Delta \phi_{uv}$ given by the spectral angle $\arccos(\hat{\boldsymbol{\theta}}_u \cdot \hat{\boldsymbol{\theta}}_v)$):

- **Real amplitude $r_u(t) \in (0, 1]$ (Structural Mass):** Grounded specificity and hub anchorage of $u$ in $G_t$, combining entity specificity (inverse corpus/turn ubiquity) with normalized structural degree $\log(1 + \deg_{G_t}(u))$.
- **Imaginary amplitude $d_u(t) \in (0, 1]$ (Open Volatility):** Unresolved openness of $u$ at turn $t$ — high when $u$ is newly introduced, appears in an interrogative/hypothetical frame, or sits at degree $\le 1$ with unanchored predicate slots; decays as subsequent turns attach consistent edges to $u$.

For any directed edge or pair $(u \to v)$, the Hermitian inner product $E_{uv} = \psi_u \psi_v^\dagger$ separates into two orthogonal channels:

$$\text{Re}(E_{uv}) = \bigl(r_u r_v + d_u d_v\bigr) \cos(\Delta \phi_{uv}) \quad \text{(Symmetric Real Resonance)}$$

$$\text{Im}(E_{uv}) = \bigl(r_u d_v - r_v d_u\bigr) \sin(\Delta \phi_{uv}) \quad \text{(Antisymmetric Imaginary Flux)}$$

- $\text{Re}(E_{uv})$ is symmetric and measures **settled structural alignment** within the same eigenmode neighborhood.
- $\text{Im}(E_{uv})$ is antisymmetric ($\text{Im}(E_{uv}) = -\text{Im}(E_{vu})$) and measures **directional tension**: positive when a grounded hub $u$ (high $r_u$, low $d_u$) projects onto an open/volatile node $v$ (low $r_v$, high $d_v$), and negative when an open node anchors into an established hub.

### 3.4 Epiplexity ($S_T$) vs. Time-Bounded Entropy ($H_T$) per Turn

Under Finzi et al. (`arXiv:2601.03220`), a bounded observer compresses a sequence into learnable model structure $S_T$ plus residual unpredictability $H_T$, where prequential $S_T$ equals the cumulative reduction in predictive code length as structure is learned.

On the evolving conversation graph $G_{t-1} \to G_t$, each turn $\tau_t$'s contribution decomposes into three observable topological quantities:

1. **Structural Epiplexity Gain ($\Delta S_T(t)$ — Resolved Structure):**
   New edges in $E_t^{+}$ that **reduce description fragmentation** of the conversation graph by:
   - Bridging previously disconnected components ($\Delta b_0(G_t) < 0$, where $b_0$ is the Zeroth Betti number / component count) or increasing algebraic connectivity $\Delta \tilde{\lambda}_2(G_t) > 0$ within the giant component,
   - Closing a **long-range arc** between a node first introduced at turn $t_0 \ll t$ and a node active in $[t-2, t]$ with turn span $\ell(e) = t - t_0$, or
   - Resolving open volatility from turn $t-1$ ($\sum_{u \in V_{t-1} \cap V(\tau_t)} \max(0, d_u(t-1) - d_u(t))$).

   Combined into a scale-free turn score:
   $$\Delta S_T(t) = w_{\text{bridge}} B_t + w_{\text{span}} \sum_{e \in E_t^{+}} \log_2\bigl(1 + \ell(e)\bigr) + w_{\text{resolve}} \sum_{u \in V(\tau_t)} \max\bigl(0, d_u(t-1) - d_u(t)\bigr)$$
   where $B_t$ counts cross-cluster bridges (edges whose endpoints lay at shortest-path distance $\ge 4$ or $\infty$ in $G_{t-1}$).

2. **Open Generative Flux ($F_{\text{open}}(t)$ — Productive Hinges):**
   $$\sum_{u \in V(\tau_t) \setminus V_{t-1}} d_u(t) + \sum_{(u,p,v) \in E_t^{+}} \max\bigl(0, \text{Im}(E_{uv})\bigr)$$
   Measures how much *new, open conceptual surface* turn $t$ places on the table for turn $t+1$ to grab onto.

3. **Residual / Clique Entropy ($\Delta H_T(t)$ — Unintegrated Volatility & Redundant Cliques):**
   New nodes in $V(\tau_t)$ that remain isolated ($d_u$ never resolves over $[t, t+w]$), plus edges confined inside a high-clustering local clique ($\text{clustering}(u, v) > \tau_c$ with $\ell(e) \le 1$) that neither bridge clusters nor advance connectivity. High $\Delta H_T(t)$ with near-zero $\Delta S_T(t)$ is the graph signature of verbose wheel-spinning or ungrounded hallucination.

---

## 4. Dyadic $(a_t \to h_{t+1})$ Regimes ("Conversational Punctum")

Grouping adjacent `(assistant -> human)` turn pairs $(a_t, h_{t+1})$ by the model recorded on $a_t$ (`ravel:author`) directly answers the inverted benchmark question — *which models elicit the richest structural thinking from the human interlocutor* — without relying on word lists or context-blind prompts:

| Regime | $a_t$ Graph Action | $h_{t+1}$ Graph Response | Quantitative Signature |
| :--- | :--- | :--- | :--- |
| **1. Generative Co-Design ("Muse")** | Moderate $\Delta S_T(a_t)$ + healthy $F_{\text{open}}(a_t)$ (grounds current state while exposing clear open hinges). | Human attaches new entities onto $a_t$'s open hinges **and** bridges them to earlier turns. | High $\Delta S_T(h_{t+1})$, high shared-node attachment $|V(h_{t+1}) \cap V(a_t)|$, $|E_{t+1}^{-}| = 0$. |
| **2. Transactional Dispatch** | High $\text{Re}(a_t)$, $F_{\text{open}}(a_t) \approx 0$ (closed execution report). | Human issues a short confirmation or next imperative. | $|E_{t+1}^{+}| \le 1$, $\Delta S_T(h_{t+1}) \approx 0$, low response latency, zero retractions. |
| **3. Structural Correction** | Asserts faulty or unwanted edges $E_t^{+}$. | Human explicitly negates or replaces one or more edges from $E_t^{+}$. | $|E_{t+1}^{-} \cap E_t^{+}| \ge 1$ (separates real correction from emphatic agreement or additive riffing). |
| **4. Clique Spin / Slop** | High edge density among abstract local nouns; $\Delta H_T(a_t) \gg \Delta S_T(a_t)$. | Human either truncates/abandons the branch or issues a structural reset. | High local clustering in $a_t$, low cross-turn survival of $V(a_t)$ in $G_{>t+1}$. |

### De-Confounding Model from Calendar Era
Because different models dominate different calendar months and project phases, aggregate per-model averages mix model behavior with task era. Ravel's turn graph supports a clean quasi-experimental control: **within-conversation model transitions** (conversations where `ravel:author` or `ravel:modelSetting` switches mid-thread). Comparing $(\Delta S_T(h_{t+1}), |E_{t+1}^{-}|, \text{arc span})$ in a fixed window $\pm W$ turns around each mid-thread switch holds human, project, and day constant.

---

## 5. Ravel Integration Architecture

`ravel.ttl` (`0.10.0`) already provides every primitive required to run this analysis as a **non-invasive reader layer** without altering `ravel`'s transcript projector:

1. **Input Query Surface (`ravel:TranscriptGraph`):**
   - Read ordered `ravel:Turn` chains via `ravel:parentTurn`, `ravel:role`, `ravel:author`, `ravel:timestamp`, and `ravel:text`.
   - Filter out pasted tool logs via `ravel:textOrigin = "authored"` (or strip fenced/pasted log blocks prior to extraction) so stack traces do not create synthetic entity hubs.

2. **Extraction Pipeline (Two-Stage, Local-First):**
   - **Stage A (Entity Spans):** `GLiNER` extracts typed character-span mentions `(person, component, ontology_class, concept, artifact, action, metric)` directly with byte/character offsets.
   - **Stage B (Typed SPO + Retraction Pass):** A lightweight structured relation extractor links co-occurring and cross-turn coreferent entities into `(Subject, Predicate, Object, polarity)` tuples (`polarity ∈ {assert, retract, question}`), resolving first/second-person dialogue pronouns (`I`, `you`, `we`) to the turn's speaker and addressee IRIs.

3. **Storage in Ravel's Reader / Belief Layer:**
   - Entity spans attach to turns via `oa:Annotation` + `ravel:atTurn` + `oa:TextPositionSelector` (`oa:start`, `oa:end`).
   - Turn-level regime detections (`muse-bridge`, `phase-boundary`, `structural-retraction`, `clique-spin`) write to a dedicated reader `ravel:NamedGraph` (`ravel:readerName = "spectral-spo"`) using unasserted RDF 1.2 triple terms `<<( turn ravel:exhibits 'detection-slug' )>>` per `ravel.ttl` contract.

4. **Visual Overlay Contract (Two Synchronized Panes):**
   - **Inline SPO Arc View:** Dark-ground transcript view highlighting entity spans inline and drawing curved SVG arcs between subject and object spans across turns — color-coded by channel (**cyan/green** = cross-turn bridge $\Delta S_T$, **magenta/gold** = open flux $F_{\text{open}}$, **coral dashed** = structural retraction $E_t^{-}$).
   - **Turn Oscilloscope Strip:** Synchronized horizontal timeline along the turn spine plotting $\Delta S_T(t)$ (structural epiplexity), $F_{\text{open}}(t)$ (open imaginary flux), maximum backward arc span $\max \ell(e)$, and vertical markers at model switches and detected phase boundaries.

5. **Near-Real-Time Turn Streaming Budget:**
   Because the reader updates $G_{t-1} \to G_t$ incrementally as each turn finishes rather than rebuilding the full transcript from scratch, per-turn latency stays well under 100 ms:
   - Single-turn `GLiNER` entity-span pass (Apple Silicon MPS / local service): `~15–40 ms`.
   - Incremental SPO insertion and bounded BFS bridge check (`cap = 5` hops): `< 1 ms`.
   - Sparse top-$k$ normalized Laplacian eigensolve (`scipy.sparse.linalg.eigsh` / Lanczos, $k = 12$, $\mathcal{O}(|E_t|)$): `~2–15 ms` up to several thousand nodes.
   - Total incremental cost: **`~20–60 ms` per completed turn**, fast enough to update live on every turn completion or `raveld` sync tick.

---

## 6. Verification & Negative Controls

Every implementation of this specification must pass three sanity gates before its numbers are trusted:

1. **Permutation Null Gate (Order Sensitivity):** Shuffling turn order $\pi(\tau_1, \dots, \tau_N)$ must collapse long-range forward resolution and prequential $\Delta S_T$ trajectory structure (Finzi et al. Paradox 2: bounded structural information depends on presentation order).
2. **Configuration-Model Null Gate:** Any static spectral summary reported across conversations must beat a degree-sequence-matched random rewiring of the same SPO graph ($p < 0.01$).
3. **Retraction Precision Check:** Emphatic agreement turns containing surface negation tokens (`"no kidding"`, `"not bad at all"`, `"no I mean that worked great"`) must produce $|E_t^{-}| = 0$, while genuine architectural corrections produce $|E_t^{-}| \ge 1$.

### 6.1 Initial Prototype Validation

A sparse-Laplacian reference prototype was evaluated on a 229-turn alternating human–assistant architecture thread (`1,969` canonical SPO nodes) containing a mid-conversation model switch under the same soul, interlocutor, and project:

| Preceding Assistant Model Class | $(a_t \to h_{t+1})$ Pairs | Mean $F_{\text{open}}(a_t)$ | Mean $\Delta S_T(h_{t+1})$ | Structural Retractions |
| :--- | ---: | ---: | ---: | ---: |
| Model A (high-openness exploratory profile) | 37 | 9.67 | **4.49** (`2.01×`) | 2 |
| Model B (high-closure execution profile) | 76 | 5.33 | 2.23 (`1.00×`) | 4 |

Key validation outcomes:
- **Order-sensitivity gate passed (`8.40×` full thread; `10.84×` on the 50-turn switch window):** Random permutation of turn order collapsed dyadic $(a_t \to h_{t+1})$ bridge resolution by nearly an order of magnitude, confirming genuine temporal structure accumulation rather than vocabulary volume.
- **Zero-LLM agreement with blind quality benchmarks:** Pure SPO bridge topology and normalized Laplacian flux reproduced the `~2×` human new-idea elicitation gap previously observed in independent blind prompt-scoring passes, while completing all 229 turns plus five permutation nulls in `~8 s` on CPU/MPS.
- **Breakthrough localization:** Peak $\Delta S_T(t)$ spikes (`15–64` cross-cluster bridges spanning `31–80` prior turns) localized directly onto major architectural synthesis turns where previously separate design threads converged.

### 6.2 Rust Port Parity, Neural Extraction Replication, and Methodological Invariants

Subsequent integration into `ravel` (`dyadic_topology_reference.py` and the native Rust `spectral-spo` extractor) verified cross-language parity and replicated the effect on a second long-running multi-model conversation (`1,129` authored turns, `340` $(a_t \to h_{t+1})$ pairs):

- **Exact reference parity and every-turn Chebyshev solver:** Replacing randomized ARPACK subsampling with per-component dirty caching, exact dense solves for $|C| \le 96$, stateless 3-pass Chebyshev-filtered $16 \times 16$ Rayleigh-Ritz for $|C| > 96$, and a portable 64-bit `SplitMix64` Fisher-Yates shuffle achieved `99 / 99` (`pattern`) and `86 / 86` (live Iris `GLiNER2.5`) exact row parity on the synthetic golden fixture and `16,038 / 16,041` (`99.98%`) byte-identical rows on an `866`-turn conversation in `5.8 s` in Rust (including five permutation shuffles, `4.678×` gate).
- **Independent second-conversation replication across both extractors:** On the `1,129`-turn conversation (`340` dyadic pairs), the exploratory model class elicited `2.69×` higher human $\Delta S_T$ under `pattern` (`47.4` vs. `17.6`, permutation gate `3.97×`) and `3.17×` higher human $\Delta S_T$ under zero-shot `GLiNER2.5` via Iris `batch_extract_long` (`33.9` vs. `10.7`, permutation gate `4.43×`, `0.24 s/turn` on CPU).
- **Three normative reproducibility rules for benchmark sweeps:**
  1. **Schema label order is part of the method:** Zero-shot boundary extractors encode entity-type labels sequentially in the prompt, so reordering `GLINER_SCHEMAS` alters span type tie-breaks; the exact label order must be held fixed across runs.
  2. **Authored-only turn gate and dialect normalization:** Authorless turns (tool outputs and harness notices) are dropped prior to graph construction, and harness role dialects (`assistant`/`MODEL` and `user`/`USER_EXPLICIT`) normalize to one two-sided spine.
  3. **Peer-turn provenance separation:** Peer agent messages advance $G_t$ so shared concepts enter the graph, while never counting as $h_{t+1}$ in human response pairs. Tagged `herdr` turns are separated via sender-pane metadata; untagged peer relays pasted inside human turns must be detected and separated before cross-squad benchmark claims are finalized.

---

## 7. References

- Finzi, M., Qiu, S., Jiang, Y., Izmailov, P., Kolter, J. Z., & Wilson, A. G. (2026). *From Entropy to Epiplexity: Rethinking Information for Computationally Bounded Intelligence*. `arXiv:2601.03220`.
- Chung, F. R. K. (1997). *Spectral Graph Theory*. CBMS Regional Conference Series in Mathematics, No. 92, AMS.
- Belkin, M., & Niyogi, P. (2003). *Laplacian Eigenmaps for Dimensionality Reduction and Data Representation*. Neural Computation, 15(6), 1373–1396.
- Grünwald, P. D. (2007). *The Minimum Description Length Principle*. MIT Press.
