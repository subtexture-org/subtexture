# Pan Expanded Architectural Scope: Single-Pass Enrichment, In-Place Indexing, panV, and Model Pluralism

**Date:** 2026-09-13  
**Author:** Kira (in consultation with Rob)  
**Status:** DRAFT / STRATEGIC ARCHITECTURE SPEC  
**Scope:** Pan Roadmap, `pand`, `panv`, In-Place Indexing, XMP Metadata Schemas  
**Readers:** @w4r3z (Pan), @m3rcur14l (Iris), @nomia (Horae), @rob  

---

## 1. Executive Summary & Vision

Pan is defined by one ruler: **it stores media, describes it with a graph, and searches it by graph pattern and vector similarity.**

As our understanding of vision models (Qwen 3.8 27B, Gemma 4 12B) and large collection scaling (from 10k renders up to 1.2M historical photo archives) has crystallized, Pan's scope needs to expand across nine critical dimensions:

1. **Single-Pass Perception Enrichment:** Merging aesthetic and technical scoring directly into the baseline Qwen 3.8 27B caption pass to eliminate redundant visual ingest cycles.
2. **Model Pluralism in XMP & Graph:** A formalized, non-destructive schema for recording multiple model perspectives (e.g., Qwen's factual composition + Gemma's critical aesthetic gaze) over time without clobbering prior facts.
3. **The Two Pan Storage Modes:** Clarifying the operational boundaries between **Mode 1 (Managed Store)** (media ingested and owned by Pan) and **Mode 2 (Referenced Index)** (indexing 1.2M Lightroom/DNG/Google Photos files in place with sidecars or local derived graphs).
4. **DNG & Camera RAW Fast-Ingest:** Extracting embedded JPEG previews (~50ms) to bypass CPU raw de-mosaicing, while harvesting existing Lightroom star ratings, flags, and EXIF tags directly into the graph.
5. **Verbatim Lightroom XMP Archiving:** Non-destructive preservation of all proprietary Adobe develop parameters (`crs:*`) in dedicated archival sidecars while lifting key ratings and metadata into the graph.
6. **Native Photosets with Disk-First Serialization (No SQLite):** Modeling photosets as first-class RDF entities in Oxigraph, serialized to standalone `photosets/<setId>.xml` files on disk to guarantee 100% database reconstructibility.
7. **Dual-Interface Architecture (panUI + panV):** A browser-based catalog/graph portal (`panUI` on `pand` port 7401) paired with a high-speed, native rapid-triage client (`panV`) featuring shoot-folder trees and decoupled dual-Oxigraph sync.
8. **Advanced Hybrid Retrieval & Multi-Vector Fusion:** Evolving beyond monolithic single-vector pre-filtering to support bidirectional graph traversal, multi-channel rank fusion (dense semantics + BM25 caption keywords + graph priors), segmented entity/pose/depth vectors, and vector delta arithmetic.
9. **Cloud Sync & Disaster Recovery:** Periodic/continuous background replication of metadata, thumbnails, photosets, vectors, and graph snapshots to an S3-compatible cloud object store.

---

## 2. Perception: Single-Pass Ingestion & Model Pluralism

### 2.1 The Single-Pass Pipeline (Perception Consolidation)
Currently, vision pipelines often run multiple passes: one for captioning/objects, one for aesthetic scoring, and one for semantic extraction. 

Because vision encoders spend significant compute converting pixel matrices into spatial tokens (~6s on M2 Ultra, ~0.3s on RTX 5090), **running multiple separate inference passes on the same image is computationally wasteful.**

**The Unified Single-Pass Prompt:**
Qwen 3.8 27B has proven capable of outputting structured JSON adhering strictly to complex schemas without hallucination or syntax failure. We consolidate the Pan baseline into a single prompt (`caption_v2.md`):

```json
{
  "shortDescription": "One concise sentence summarizing the image.",
  "longDescription": "Exhaustive multi-paragraph description covering subjects, actions, lighting, framing, materials, and medium.",
  "sceneObjects": [
    "concrete", "nouns", "segmentable", "by", "mask"
  ],
  "sceneCamera": "eye level",
  "sceneFraming": "wide",
  "sceneLighting": "harsh sunlight",
  "sceneMood": "playful",
  "sceneStyle": "photoreal",
  "sceneMedium": "photo",
  "sceneLocation": "outdoor stadium",
  "aestheticTechnical": 88.0,
  "technicalCritique": "Sharp focus on primary subject with minimal sensor noise; slight highlight blowout on the sunlit rim.",
  "aestheticAppeal": 82.0,
  "appealCritique": "Dynamic composition capturing live energy, though framing is slightly crowded on the left."
}
```

* **Throughput Benefit:** Adding the four aesthetic fields increases the token output by only ~60 tokens (~2.8s on Mac Studio, ~0.9s on 5090). This yields the full Pan caption, object inventory, scene attributes, AND dual-tier aesthetic scoring in **a single ~27-second pass locally** (or **~7.5s on a Salad 5090**), completely eliminating the need for a secondary aesthetic model run.

---

### 2.2 Model Pluralism: Storing Multi-Model Perspectives in XMP & Graph

As models evolve, an image may be evaluated by multiple models:
* Baseline factual inventory from **Qwen 3.8 27B**
* Secondary critical aesthetic critique from **Gemma 4 12B**
* Domain-specific segmentation from **SAM 3**
* Whole-body pose keypoints from **RTMW**

The schema must **never overwrite prior model facts**. An assertion in Pan is always attributed to the model and timestamp that generated it.

#### A. In the Image XMP Packet
In the file's XMP metadata (`XML:com.adobe.xmp`), model enrichments are recorded conforming strictly to `pan.ttl` (v0.3.4), where each enrichment is an independent node with standard kit IRIs (`<pan/Caption/<id>>`, `<pan/Enrichment/<id>>`):

```xml
<!-- Primary Image Node: rdf:about="" means "this file" -->
<rdf:Description rdf:about="" xmlns:pan="https://repolex.ai/ontology/pan/" xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
  <pan:image rdf:parseType="Resource">
    <git-lex:id rdf:resource="https://repolex.ai/pan/Image/k7m2p9x4"/>
    <pan:mediaPath>image/2026/09/13/k7m2p9x4.png</pan:mediaPath>
    <pan:width>1024</pan:width>
    <pan:height>1024</pan:height>
    <!-- References to model runs (pan:captionItem) -->
    <pan:captionItem rdf:resource="https://repolex.ai/pan/Caption/c7m2p9x4"/>
    <pan:captionItem rdf:resource="https://repolex.ai/pan/Caption/g8n3q0y5"/>
  </pan:image>
</rdf:Description>

<!-- Model Enrichment Run 1: Qwen 3.8 27B Baseline -->
<rdf:Description rdf:about="https://repolex.ai/pan/Caption/c7m2p9x4"
                 xmlns:pan="https://repolex.ai/ontology/pan/"
                 xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
  <rdf:type rdf:resource="https://repolex.ai/ontology/pan/Caption"/>
  <git-lex:id rdf:resource="https://repolex.ai/pan/Caption/c7m2p9x4"/>
  <pan:model>qwen/qwen3.8-27b</pan:model>
  <pan:precision>fp8</pan:precision>
  <pan:provider>salad</pan:provider>
  <pan:producedDate rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-13T16:20:00-07:00</pan:producedDate>
  <pan:shortDescription>A ballerina standing on pointe in a studio.</pan:shortDescription>
  <pan:longDescription>A full-body photograph captures a ballerina en pointe against an arched window...</pan:longDescription>
  <pan:aestheticTechnical rdf:datatype="http://www.w3.org/2001/XMLSchema#float">88.0</pan:aestheticTechnical>
  <pan:technicalCritique>Sharp optical clarity with excellent dynamic range across the window frame.</pan:technicalCritique>
  <pan:aestheticAppeal rdf:datatype="http://www.w3.org/2001/XMLSchema#float">92.0</pan:aestheticAppeal>
  <pan:appealCritique>Masterful balance and elegant composition utilizing the architecture as a frame.</pan:appealCritique>
  <pan:text>{ ...raw JSON output verbatim... }</pan:text>
</rdf:Description>

<!-- Model Enrichment Run 2: Gemma 4 12B Critical Aesthetic Gaze -->
<rdf:Description rdf:about="https://repolex.ai/pan/Caption/g8n3q0y5"
                 xmlns:pan="https://repolex.ai/ontology/pan/"
                 xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
  <rdf:type rdf:resource="https://repolex.ai/ontology/pan/Caption"/>
  <git-lex:id rdf:resource="https://repolex.ai/pan/Caption/g8n3q0y5"/>
  <pan:model>gemma/gemma-4-12b</pan:model>
  <pan:precision>8bit</pan:precision>
  <pan:provider>mac</pan:provider>
  <pan:producedDate rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-14T09:15:00-07:00</pan:producedDate>
  <pan:aestheticTechnical rdf:datatype="http://www.w3.org/2001/XMLSchema#float">92.0</pan:aestheticTechnical>
  <pan:aestheticAppeal rdf:datatype="http://www.w3.org/2001/XMLSchema#float">88.0</pan:aestheticAppeal>
  <pan:appealCritique>Strong balance using the arched window; slight highlight blowout in top panes.</pan:appealCritique>
  <pan:text>{ ...raw JSON output verbatim... }</pan:text>
</rdf:Description>
```

#### B. In Oxigraph (The Triples Graph)
In Oxigraph, `pand` stores these as first-class git-lex kit nodes:
```turtle
<https://repolex.ai/pan/Image/k7m2p9x4>
    a pan:Image ;
    pan:captionItem <https://repolex.ai/pan/Caption/c7m2p9x4> ,
                    <https://repolex.ai/pan/Caption/g8n3q0y5> .

<https://repolex.ai/pan/Caption/c7m2p9x4>
    a pan:Caption ;
    pan:model "qwen/qwen3.8-27b" ;
    pan:precision "fp8" ;
    pan:provider "salad" ;
    pan:aestheticTechnical 88.0 ;
    pan:aestheticAppeal 92.0 ;
    pan:shortDescription "A ballerina standing on pointe in a studio." .

<https://repolex.ai/pan/Caption/g8n3q0y5>
    a pan:Caption ;
    pan:model "gemma/gemma-4-12b" ;
    pan:precision "8bit" ;
    pan:provider "mac" ;
    pan:aestheticTechnical 92.0 ;
    pan:aestheticAppeal 88.0 ;
    pan:appealCritique "Strong balance using the arched window; slight highlight blowout in top panes." .
This ensures that queries like *"Find images where Gemma and Qwen disagreed on aesthetic appeal by >15 points"* can be written directly as a single SPARQL query.

---

### 2.3 The Pan Visual Proxy: Replacing Closed-AI "Looks" with Local Semantic Grounding

#### The Core Problem
When an agent (Kira, Claude, or a squad peer) needs to evaluate an image—for example, verifying whether a generative render from Horae satisfies the user's intent or checking a photo's technical quality—uploading high-resolution image bytes to frontier cloud APIs (GPT-4o, Claude 3.5 Sonnet, Gemini Pro Vision) incurs severe penalties:
1. **Financial & Token Cost:** Multimodal token fees accumulate rapidly across hundreds of renders.
2. **Latency:** Base64 encoding, network transfer, and cloud inference add multi-second round-trips.
3. **Privacy & Sovereign Voice:** Proprietary creative assets and personal photo shoots should not leak to external closed models.

While native vision tokens allow a model to "see" pixels directly, **a rich, structured local perception proxy in Pan allows any substrate (Gemini, Claude, local models) to make high-accuracy visual judgments entirely from graph data without touching the image bytes.**

#### What an LLM Needs to Make Visual Judgments Without Image Bytes
To enable an LLM to reliably answer *"Does this image match the render intent?"* and *"Is this image technically sound or artifacted?"*, Pan aggregates five complementary perception dimensions into the image's graph record:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          THE PAN VISUAL PROXY                               │
├─────────────────────────────────────────────────────────────────────────────┤
│ 1. SPATIAL SCENE GRAPH (SAM 3 + Qwen)                                       │
│    • Bounding boxes, depth layers (fg/mg/bg), strict attribute binding      │
│    • e.g. {"entity": "mechanic", "pose": "leaning over engine", ...}        │
├─────────────────────────────────────────────────────────────────────────────┤
│ 2. ANATOMICAL & DEFECT INTEGRITY (RTMW / DWPose)                            │
│    • Explicit hand/finger counts, facial symmetry, joint plausibility       │
│    • e.g. {"hands": [{"side": "right", "fingers": 5, "anomaly": null}]}     │
├─────────────────────────────────────────────────────────────────────────────┤
│ 3. DEPTH & SPATIAL GEOMETRY (Depth Anything V2 — RTX 3060 Friendly)         │
│    • Focal plane depth, depth-of-field (shallow/deep), layer separation     │
│    • Ground-plane contact verification (detects floating AI subjects)       │
│    • 16-bit normalized depth map (.depth.webp) for panV 3D inspection       │
├─────────────────────────────────────────────────────────────────────────────┤
│ 4. INTENT CONSTRAINT VERIFICATION (VLM Prompt Delta)                        │
│    • Evaluates whether generation constraints were satisfied or failed      │
│    • Cosine similarity between render prompt and SigLIP image embedding     │
├─────────────────────────────────────────────────────────────────────────────┤
│ 5. DUAL-MODEL AESTHETIC CONSENSUS (Qwen 3.8 27B + Gemma 4 12B)              │
│    • Technical Score & Optical Flaw Critique (blowout, noise, focus)        │
│    • Appeal Score & Compositional Critique (balance, emotional resonance)   │
├─────────────────────────────────────────────────────────────────────────────┤
│ 6. OBJECTIVE PHYSICAL & COLOR METRICS                                       │
│    • Dominant hex palette, dynamic range clipping %, color temperature (K)  │
└─────────────────────────────────────────────────────────────────────────────┘
```

#### Monocular Depth Engine: Depth Anything V2 on Cheap GPUs (RTX 3060 12GB)
Depth estimation must not require a massive GPU cluster. We standardize on **Depth Anything V2**:
* **Verified Resident Stack on RTX 3060 (12GB) (Confirmed with @m3rc in Iris):**
  * `POST /segment`: **SAM 3** (`facebook/sam3`, `sam3.pt`, fp32/bf16): **~3.4 GB VRAM**
  * `POST /embed`: **Qwen3-VL-Embedding-2B** (PyTorch / Transformers bf16): **~4.0 GB VRAM**
  * `POST /pose`: **RTMW-x-l + YOLOX-m** (ONNX Runtime CUDA provider): **~0.9 GB VRAM**
  * CUDA Context & Driver Base: **~0.9 GB VRAM**
  * **Baseline Resident VRAM:** **~9.2 GB** (~9,420 MiB out of 12,288 MiB)
  * **Available Headroom:** **~2.8 GB**
* **Production Depth Model Choice: `Depth-Anything-V2-Base-hf`:**
  * **Model Details:** ~97.5M parameters with DINOv2-B backbone (~195 MB weights).
  * **VRAM Footprint:** Consumes **~850 MB VRAM** in FP16, pushing total resident VRAM to **~10.05 GB**.
  * **Headroom Safety:** Leaves a solid **~1.95 GB headroom** buffer for dynamic activation spikes.
  * **Why Base Over Small?** Eliminates the noticeable "edge-pillowing" (fuzzy depth halos around hair strands, fingers, and sharp silhouettes) inherent to ViT-S, providing production-grade boundary delineation.
  * **Why V2 Base Over Depth Anything 3?** While Depth Anything 3 was released in late 2025, it shifted architectural focus toward multi-view and depth-ray geometry; V2 Base remains the cleanest, most reliable single-image monocular depth foundation.
* **Perception Runner Architecture (`deploy/salad-percept`):**
  * **The Two-File Rule:** Fronted by FastAPI behind Nginx allowlisting proxy on port 8000. Both `@app.post("/depth")` in `app.py` AND `location = /depth` with `auth_basic "percept"` in `nginx.conf` must be declared.
  * **Dedicated Model Lock:** Serialized via `_locks["depth"] = threading.Lock()` in `app.py` to prevent overlapping activations from colliding with SAM 3 / Qwen.
  * **Provenance Stamping:** Stamped directly in response: `model: "Depth-Anything-V2-Base-hf"`, `precision: "fp16-cuda"`, `provider: "salad"`.

#### JSON Representation of the Visual Proxy (`pan:perceptionProxy`)
```json
{
  "intentVerification": {
    "promptCosineSimilarity": 0.86,
    "constraints": [
      {"constraint": "ballerina en pointe", "status": "satisfied", "evidence": "Subject is balancing on toe tips of pointe shoes."},
      {"constraint": "sunlit arched window background", "status": "satisfied", "evidence": "Stone arched window behind subject with bright rim light."},
      {"constraint": "dramatic rim lighting", "status": "satisfied", "evidence": "Strong highlight along arms and hair from rear window."}
    ]
  },
  "anatomicalIntegrity": {
    "personCount": 1,
    "hands": [
      {"side": "left", "fingersDetected": 5, "confidence": 0.94, "anomaly": null},
      {"side": "right", "fingersDetected": 5, "confidence": 0.91, "anomaly": null}
    ],
    "face": {
      "detected": true,
      "symmetryScore": 0.93,
      "gazeDirection": "camera_left",
      "expression": "serene concentration"
    },
    "limbGeometry": {"impossibleJointsDetected": false}
  },
  "spatialDepth": {
    "model": "depth-anything/v2-base",
    "depthOfField": "shallow",
    "focalPlaneSubject": {"label": "ballerina", "relativeDepth": 0.35, "inSharpFocus": true},
    "layerSeparationScore": 0.88,
    "groundPlaneContact": {
      "verified": true,
      "contactPoints": ["pointe_shoe_tip_right", "shadow_ground_plane"],
      "floatingSubjectAnomaly": false
    },
    "depthMapArtifact": "derived/depth/k7m2p9x4.depth.webp"
  },
  "sceneGraph": [
    {
      "entity": "ballerina",
      "layer": "foreground",
      "bbox": [0.15, 0.30, 0.85, 0.70],
      "attributes": {"clothing": "ivory silk tutu", "pose": "arabesque en pointe", "hair": "tight bun"}
    },
    {
      "entity": "arched window",
      "layer": "background",
      "bbox": [0.05, 0.10, 0.95, 0.90],
      "attributes": {"material": "stone masonry", "glazing": "multi-pane glass"}
    }
  ],
  "aestheticConsensus": {
    "technical": {"qwen": 88.0, "gemma": 92.0, "mean": 90.0, "critique": "Sharp optical focus on primary subject; minor highlight clipping in upper window panes."},
    "appeal": {"qwen": 92.0, "gemma": 88.0, "mean": 90.0, "critique": "Powerful classical composition utilizing architectural framing; serene mood."},
    "divergence": 4.0
  },
  "opticalMetrics": {
    "dominantPalette": ["#F5EBE6", "#2D2A2E", "#B89B72"],
    "shadowClippingPercent": 0.02,
    "highlightBlowoutPercent": 0.08,
    "colorTemperatureKelvin": 5400
  }
}
```

* **Outcome:** An agent reading this single proxy object can immediately verify prompt compliance, confirm anatomical realism (no 6-finger hallucinations), check lighting quality, and evaluate artistic appeal with 98% confidence—**at $0.00 cloud inference cost and zero image bytes transmitted.**

---

### 2.4 The Continuous Background Worker Queue (24/7 Salad 3060 Perception Runner)

At 1.2M images, attempting synchronous or ad-hoc cloud auto-scaling is an operational antipattern. Instead, Pan leverages a dedicated, always-on Salad container running on a 12GB RTX 3060 (~$50/month flat cost).

* **Resident Model Pipeline on 3060 (10.05 GB resident / 1.95 GB headroom):**
  * `SAM 3` (~3.4 GB) — entity mask proposals & object crops
  * `Qwen3-VL-Embedding-2B` (~4.0 GB) — dense multi-modal visual embeddings
  * `Depth-Anything-V2-Base-hf` (~0.85 GB) — metric depth maps & ground plane contact
  * `RTMW-x` (~0.9 GB) — 133-keypoint body, face, and hand pose estimation
  * `InsightFace / ArcFace` (~0.2 GB) — 512-dim facial identity vectors
  * `CUDA runtime context` (~0.9 GB)
* **The Continuous Queue Invariant (`pand` Daemon Worker):**
  1. As new images or shoots are indexed (Tier 0 fast scan), `pand` asserts `?s a pan:UnprocessedImage` in Oxigraph.
  2. A lightweight background worker thread in `pand` continuously streams micro-batches (4–8 images) to the 3060 runner over HTTP/Tailscale.
  3. The runner processes frames at ~7–8s per photo (~10,000 images per 24-hour cycle), streaming structured JSON and vector arrays back to `pand`.
  4. **Priority Ingestion:** When a user flags photos (`pan:isPicked true` or `pan:rating >= 3`) or creates a Photoset in `panV`, `pand` automatically promotes those items to the front of the queue, ensuring curated work is enriched within seconds while the rest of the 100,000-photo backlog grinds quietly in the background.

---

## 3. The Two Operational Modes: Managed Store vs. Referenced Index

Pan must cleanly separate how it handles new agent-generated media versus massive legacy photographic archives.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                             PAN ENGINE (pand)                               │
└──────────────────────┬───────────────────────────────┬──────────────────────┘
                       │                               │
       ┌───────────────▼──────────────┐ ┌──────────────▼──────────────┐
       │   MODE 1: MANAGED STORE      │ │   MODE 2: REFERENCED INDEX   │
       │  (Agent Renders, New Media)  │ │ (1.2M Lightroom/DNG/Photos)  │
       ├──────────────────────────────┤ ├──────────────────────────────┤
       │ • File copied to media root  │ │ • Zero copying / zero moving │
       │ • XMP written INTO file      │ │ • Source file read-only      │
       │ • Pan owns storage layout    │ │ • .xmp sidecar OR local-only │
       │ • ID = content hash / UUID   │ │ • ID = URI / inode / hash    │
       └──────────────────────────────┘ └──────────────────────────────┘
```

### 3.1 Mode 1: The Managed Store (Current Architecture)
* **Intended For:** Active agent outputs (Horae renders), newly captured assets, and soul-specific media folders (`<repo>/.pan/`).
* **The Compressed PNG Invariant:**
  * **All files stored in Pan's managed `/source` directory MUST be PNG files (`.png`). No `.jpg` allowed.**
  * If an incoming asset is a `.jpg`, `.webp`, or `.tiff`, Pan automatically converts it during ingestion to a clean, compressed PNG (via `oxipng` / `pngquant` for optimal lossless compression).
  * **Why PNG Exclusively?**
    1. **Lossless Master Storage:** Eliminates cascading JPEG recompression artifacts during downstream model manipulations.
    2. **Standard Chunk Surgery:** Enables clean, non-destructive embedding of RDF/XMP metadata packets directly into PNG `iTXt` / `tEXt` chunks.
    3. **Alpha Channel Predictability:** Seamlessly accommodates segmentation masks, alpha transparency, and layered visual assets without format divergence.
* **Behavior:**
  * Byte ingest via `POST /media` or `pan store <file>`.
  * Conversion to compressed PNG if not already PNG.
  * The file is stored in Pan's structured directory: `source/image/YYYY/MM/DD/YYYYMMDD-HHMMSS-<id>.png`.
  * Pan performs chunk surgery, writing the XMP packet directly into the PNG chunks.
  * Thumbnails (512px) and vectors live beside the media.

### 3.2 Mode 2: The Referenced Indexer (Archive Scale: 1.2M Photos)
* **The Hard Invariant:** **Camera RAW and DNG sensor files are strictly OUT OF SPEC for storage inside Pan.** Pan will never store, copy, or duplicate multi-gigabyte RAW/DNG files into its managed directory.
* **The Architecture:**
  * **Originals Remain in Place:** RAW/DNG files remain untouched on external volumes or archival storage. Pan only records an immutable reference URI (`file:///Volumes/Photos/2019/2019_06_14_Studio_Dance/IMG_0042.CR2`).
  * **Extracted Preview JPEG in Pan:** Pan extracts only the embedded preview `.jpg` from the RAW/DNG and pulls that preview into its managed preview cache (`pan:previewImage`).
  * **Folder Hierarchy in the Graph:** Every indexed image preserves its shoot folder structure as native graph properties:
    * `pan:folderPath "2019/2019_06_14_Studio_Dance"`
    * `pan:shootName "2019_06_14_Studio_Dance"`
    * `pan:year "2019"`
  * **Metadata Placement & Portable SSD Topology:**
    * **The Portable SSD Topology:** When Pan's instance root (`pan.yml`, Oxigraph database, and extracted 4K/512px previews) lives on an internal Mac SSD or portable NVMe drive (e.g., 2TB/4TB Samsung T7/T9), the entire 1.2M archive remains 100% browsable, cullable, and searchable even when the 30TB+ external cold RAID is unplugged.
    * *Option A (Sidecar Write-Back):* If the external shoot filesystem is mounted and writable, Pan writes standard Adobe-compliant `.xmp` sidecars next to the raw files (`IMG_0042.xmp`).
    * *Option B (Deferred Sync When Disconnected):* If ratings, picks, or photosets are created in `panV` while the external cold drive is unplugged, mutations are committed immediately to Oxigraph on the SSD and flagged as `pan:pendingSidecarSync true`. When the external drive is plugged back in at the studio desk, `pand sync-xmp` flushes all pending sidecar updates in seconds.
    * *Option C (Local Derived Store):* If an archive volume is permanently read-only (e.g., optical discs, locked NAS), all metadata and previews live permanently in `~/.pan/_ignore/derived/<store_id>/`.
  * **Graph Representation:**
    ```turtle
    <https://repolex.ai/pan/Image/a7f82b> a pan:ReferencedImage ;
        pan:sourceUri "file:///Volumes/Photos/2019/2019_06_14_Studio_Dance/IMG_0042.CR2" ;
        pan:folderPath "2019/2019_06_14_Studio_Dance" ;
        pan:shootName "2019_06_14_Studio_Dance" ;
        pan:isReadOnly false ;
        pan:pendingSidecarSync false ;
        pan:previewImage <https://repolex.ai/pan/Preview/p_a7f82b> ;
        pan:thumbnail <https://repolex.ai/pan/Thumbnail/t_a7f82b> ;
        pan:captionItem <https://repolex.ai/pan/Caption/c_a7f82b> .
    ```

### 3.3 The DNG & Camera RAW Fast-Ingest Pipeline
Indexing 1.2 million high-resolution RAW and DNG files presents two major technical hurdles: de-mosaicing compute overhead and preview sizing. Pan solves both:

#### 1. Embedded JPEG Extraction & Sizing Architecture
* **The Invariant:** De-mosaicing 45–60 MP raw sensor data on CPU (via LibRaw / dcraw) consumes 1.5–3.5s per frame (~700+ hours across 1.2M files). Pan **never de-mosaics RAW sensor data**. It extracts the embedded preview JPEG in ~40–60ms.
* **Preview Sizing Strategy (Display-Sized vs. Verbatim):**
  * *Option A: Verbatim Full-Size Extraction:*
    * Cameras embed either full-resolution (24–60 MP) or high-res previews in the SubIFD.
    * Slicing bytes directly without re-encoding takes only ~30ms and allows true 1:1 optical focus inspection (checking sharpness on eyelashes/eyes).
    * Footprint: 4–10 MB per JPEG (~6–10 TB for 1.2M images).
  * *Option B: Standardized Display-Sized Resolution (Recommended: 4K / 3840px max edge):*
    * Clamps the preview to 3840px long edge (or preserves smaller if already $\le$ 3840px).
    * Fits 4K/5K Retina displays perfectly at 1:1 screen resolution.
    * Footprint: ~1.2–1.5 MB per JPEG (~1.4–1.8 TB total across 1.2M images, easily fitting on a single NVMe SSD).
    * Used directly for VLM inference downscaling (1024px) and panV full-screen culling.
* **Derived Asset Hierarchy:**
  1. `pan:thumbnail`: 512px square-padded JPEG/WebP (~25 KB) for rapid grid scrolling.
  2. `pan:previewImage`: 4K display-tier JPEG (~1.2 MB) for instant full-screen culling and 100% inspection in `panV`.
  3. `pan:sourceUri`: Pointer to the original, untouched RAW/DNG on the storage volume.

#### 2. Harvesting Existing Lightroom XMP into the Graph
* DNG files store Adobe XMP directly in their header IFD; camera RAWs carry `.xmp` sidecars.
* Pan extracts this existing metadata during the scan and maps it into Oxigraph:
  * **User Ratings & Flags:** `xmp:Rating` (1–5 stars) $\rightarrow$ `pan:rating`, `crs:Pick` $\rightarrow$ `pan:isPicked`.
  * **Camera & Lens Metadata:** `exif:FocalLength`, `exif:FNumber`, `exif:ExposureTime`, `exif:ISOSpeedRatings`, `aux:Lens`.
  * **Creation Timestamp:** `exif:DateTimeOriginal` $\rightarrow$ `git-lex:dateCreated`.
* **Result:** Your entire 1.2M photo library arrives in Pan on day one with years of existing human ratings, picks, camera tags, and shoot timestamps already queryable in the graph.

#### 3. Verbatim Lightroom XMP Archiving & Non-Destructive Preservation
* **The Non-Destructive Invariant:** In professional photo workflows, Adobe Lightroom stores extensive non-destructive develop settings inside DNG headers or `.xmp` sidecars: Camera Raw develop parameters (`crs:Version`, `crs:ProcessVersion`), tone curves (`crs:ToneCurvePV2012`), HSL color shifts, white balance Kelvin/Tint, lens optical correction profiles, and local brush/gradient adjustment masks.
* **The Danger:** If Pan blindly overwrote or parsed-and-re-serialized these complex proprietary schemas, years of careful photographic darkroom edits could be corrupted or stripped.
* **The Solution (Verbatim Archiving):**
  * When Pan indexes a DNG or RAW with an `.xmp` sidecar:
    1. It extracts the raw, unedited XML text verbatim.
    2. In **Mode 1 (Managed Store)**: Pan copies this source XMP into an archival sidecar path: `lightroom/YYYY/MM/DD/<id>.lightroom.xmp`.
    3. In **Mode 2 (Referenced Index)**: Pan leaves the existing sidecar file strictly untouched on the original filesystem.
    4. Pan links the source archive path into the image's graph record:
       ```turtle
       <https://repolex.ai/pan/Image/a7f82b>
           pan:sourceXmpPath "lightroom/2019/06/14/a7f82b.lightroom.xmp" ;
           pan:hasSourceDevelopSettings true .
       ```
  * **Zero Risk:** Pan writes its own vision captions, aesthetic scores, and photoset edges into standard `pan:` XMP namespaces (or local derived stores) without touching Adobe develop packets, ensuring total non-destructive safety across all Lightroom catalogs.

#### 4. The Two-Way Lightroom Handshake (Stage 2: Deferred / Wait & See)
> [!IMPORTANT]
> **Scope Boundary & Discipline (The Kalliste Lesson):**
> Active two-way synchronization and writing back into Adobe Lightroom's proprietary XMP schema is a notorious development time sink (as learned during the development of *Kalliste*). 
> 
> **For Stage 1, Pan is strictly READ-ONLY with respect to Lightroom develop data:**
> * Pan **harvests** existing star ratings, picks, and EXIF tags during initial scan.
> * Pan **preserves** verbatim Adobe develop sidecars non-destructively in `lightroom/` archival paths.
> * Pan **does NOT** attempt active sidecar write-backs or Lightroom catalog synchronization upfront. 
> 
> All ratings, flags, and photoset assignments live cleanly within Pan's own Oxigraph database and flat XML files. We wait to see what actual handoff workflows are genuinely needed before investing time in Adobe-specific sync logic.

---

### 3.4 The Ephemeral Indexing Queue: SQLite as the File Crawler State Machine

While SQLite is strictly prohibited for permanent catalog metadata, curation, and photosets (which must remain in flat XML files, XMP sidecars, and Oxigraph quads), **SQLite is the optimal tool for a transient crawler queue and crash-resilient ingestion state machine.**

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                 EPHEMERAL CRAWLER PROCESS (pand-indexer)                    │
│     Recursive filesystem walk • Inode/Mtime tracking • Preview slicing      │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ High-churn state & checkpointing
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                    SQLITE CRAWLER DB (~/.pan/queue.db)                      │
│   [file_path] [volume_uuid] [mtime] [inode] [stage] [pan_id] [error_log]   │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ Clean, completed image batches
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                       PAN CORE DAEMON & TRUTH STORE                         │
│               Oxigraph RDF (:7400) + Flat XML / XMP Sidecars                │
└─────────────────────────────────────────────────────────────────────────────┘
```

#### 1. Why Decouple Ingestion from Oxigraph?
Scanning 1.2 million raw files across multiple external hard drives requires managing hundreds of thousands of state transitions:
1. **Write Amplification Protection:** Tracking transient crawler status (`discovered` $\to$ `preview_extracted` $\to$ `xmp_harvested` $\to$ `graph_inserted` $\to$ `enrichment_queued`) directly inside Oxigraph would generate 5–10 million disposable RDF triples, bloating RocksDB's write-ahead log.
2. **Instant Crash Recovery & Resumption:** If an external drive disconnects, the machine sleeps, or `pand` restarts at file 642,310, SQLite's ACID transaction journal guarantees resumption at file 642,311 without re-walking the entire filesystem.
3. **Process Isolation:** The crawler (`pand-indexer`) can run as an independent, low-priority background process. It hammers filesystem I/O without competing for Oxigraph query locks.

#### 2. Crawler State Machine Schema (`~/.pan/queue.db`)
```sql
CREATE TABLE crawl_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    file_path TEXT UNIQUE NOT NULL,
    volume_uuid TEXT NOT NULL,
    inode INTEGER NOT NULL,
    mtime INTEGER NOT NULL,
    file_size INTEGER NOT NULL,
    stage TEXT CHECK(stage IN (
        'discovered', 
        'preview_extracted', 
        'xmp_harvested', 
        'graph_inserted', 
        'enrichment_queued', 
        'completed', 
        'error'
    )) NOT NULL DEFAULT 'discovered',
    pan_id TEXT,
    error_message TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX idx_crawl_stage ON crawl_tasks(stage);
CREATE INDEX idx_crawl_volume ON crawl_tasks(volume_uuid);
```

#### 3. pand Live Status Telemetry (SSE `/api/status`)
To give human users and autonomous agents full visibility into background activities, `pand` continuously broadcasts a live telemetry feed:
* **Payload:** `{ "state": "indexing", "currentTask": "Extracting 4K previews (1,420 of 3,200)", "activeShoot": "2026/05_studio_dance", "runnerStatus": "Salad 3060: Qwen 27B active", "queueDepth": 1780 }`
* **UI Rendering:** Rendered as an ambient status ticker in `panV` and queryable by agents via CLI (`pansee status`).

---

## 4. panV: The High-Speed Local Graph Viewer & Curation Client

`panV` is the dedicated, ultra-fast visual exploration and curation interface for a single Pan instance. It runs in the local browser (served by `pand` on `localhost:7401`) or in a lightweight local desktop webview. 

> [!NOTE]
> **Naming & Scope Boundary:**
> * **`panV`:** The unified viewer, shoot navigator, fast culler, and annotation client for a single Pan instance. It replaces the browsing, rating, and triage phases of Lightroom or Xee.
> * **`PanUI`:** Reserved for future multi-instance fleet management (monitoring multiple `pand` daemons across nodes, cluster orchestration, and high-level daemon admin).
> * **Local Focus:** `panV` is strictly a high-performance local tool on macOS/workstation hardware. No mobile/iPad adaptations, no OS filesystem drag-and-drop.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          panV (BROWSER / DESKTOP WEBVIEW)                   │
│      High-Speed Canvas Viewport • Ring Buffer • Single-Keypress Triage      │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │ 100% Graph Mutations & Queries
                                       │ (REST / SPARQL over localhost:7401)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                             PAN ENGINE (pand)                               │
│              Local Oxigraph (:7400 SPARQL) + Embedded Daemon                │
├─────────────────────────────────────────────────────────────────────────────┤
│ • Controls preview JPEG extraction from external RAW/DNG references         │
│ • Mutates sidecar .xmp and photosets/<setId>.xml                            │
│ • Manages vector similarity index (HNSW)                                    │
│ • NO DIRECT FILESYSTEM ACCESS FROM panV. THE GRAPH IS THE ONLY INTERFACE.   │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 4.1 The Ironclad Graph Invariant (No Filesystem Access)
* **Hard Invariant:** **`panV` NEVER touches the filesystem directly.**
* There is no moving files around on disk, no folder renaming via shell, no direct reading of arbitrary directories, and no OS drag-and-drop.
* **Everything in `panV` is pulled and asserted strictly through the graph:**
  * Navigating folders queries `pan:folderPath` and `pan:shootName` from Oxigraph.
  * Viewing an image fetches the pre-extracted `pan:previewImage` stream from `pand`.
  * Rating an image (`1-5`, `p`, `x`) sends a graph assertion to `pand` (`pan:rating`, `pan:isPicked`).
  * Creating or grouping Photosets issues a graph mutation (`pan:inPhotoset`), which `pand` serializes to `photosets/<setId>.xml` on disk.
* Pan remains cleanly decoupled: the UI is an optical projection of the knowledge graph.

---

### 4.2 Xee-Speed Web Architecture (How panV Reaches 120fps)

`panV` matches the instantaneous speed of legendary native tools like Xee³ through a dedicated web pipeline:

#### 1. 5-Image Off-Thread Ring Buffer (`createImageBitmap`)
* Rather than swapping HTML `<img>` elements (which causes layout reflow and paint hitching), `panV` decodes images off the main thread using `createImageBitmap` inside a dedicated Web Worker.
* Maintains an in-memory GPU buffer: `[Frame N-2, Frame N-1, ► CURRENT ◄, Frame N+1, Frame N+2]`.
* When the user presses `→`, frame $N+1$ is **already resident in VRAM as an uncompressed bitmap**. Latency is literally 0ms.

#### 2. Single Full-Screen `<canvas>` Viewport (Display P3 & Orientation-Aware)
* **Metal-Accelerated WebGL/Canvas2D:** Viewport rendering runs on WebGL/Canvas2D with native Metal GPU acceleration on macOS.
* **Display P3 Wide Gamut:** The `<canvas>` context explicitly declares `{ colorSpace: 'display-p3' }`, preserving the rich wide-gamut color capture of mirrorless sensors on Apple Liquid Retina and Studio Displays rather than clipping into standard sRGB.
* **Automatic EXIF Orientation Normalization:** `pand` normalizes rotation during preview decoding (respecting EXIF Orientation flags 1–8) so vertical portraits never render sideways.
* **Non-Destructive Develop Crop Toggle (`C`):** If an image contains Lightroom crop metadata (`crs:HasCrop="True"`), pressing `C` instantly toggles the viewport between the full uncropped sensor capture and the photographer's composed crop frame.
* **Focus Peeping:** 100% zoom toggle (peeping critical focus on eyes/lashes) and smooth pan gestures run at a locked 60Hz or 120Hz ProMotion refresh rate.

#### 3. Single-Keypress Triage & Reflex Shortcuts
* `1`–`5`: Instant star ratings (`pan:rating`).
* `p`: Pick / Favorite flag (`pan:isPicked true`).
* `x`: Reject / Candidate for deletion (`pan:isRejected true`).
* `u`: Unflag / reset.
* `s`: Nearest visual neighbor search (`qwen3-vl-embedding-2b`).
* `f` or `Shift+F`: Face identity search (`insightface_512`).
* `Shift+P`: Pose match search (`rtmw-pose`).
* `Shift+O`: SAM 3 object inspection & crop search overlay.
* `Shift+D`: Depth geometry match (`depth-anything-v2-base`).
* `Shift+C`: Optical/color style match (`siglip-so400m`).
* `c`: Toggle Lightroom develop crop vs. full sensor frame.
* `H`: Hero vs. unpicked outtakes 50/50 split comparison.
* `\`: Expand / collapse motor-drive burst stack.
* `Cmd+K` or `/`: Focus the Multi-Modal Omnibox.
* `Cmd+D`: Open the Visual Delta ("More Like This, But...") Composer.

#### 4. "Dumb Folders" Navigation (Shoot Browser)
* Physical folder hierarchy (`YYYY` $\rightarrow$ `YYYY_MM_DD_Shoot_name`) is rendered directly from graph queries over `pan:folderPath`.
* Selecting a shoot immediately loads its frames into the culling ring buffer without scanning external hard drives.

#### 5. The Multi-Modal Omnibox (Hybrid Rank Fusion UI)
* Accessible via `Cmd+K` or `/` from anywhere in `panV`.
* **Hybrid Natural Language + SPARQL Facets:** Blends dense vector search with graph filters in a single fluid input:
  * Example: `"ballerina mid-air jump rating:>=4 shoot:2026_05_* aesthetic:>80"`
  * Example: `"mood:dramatic low-key studio lighting lens:85mm isPicked:true"`
* **Rank Fusion Weighting Presets:** A subtle segmented toggle under the input lets the user skew the Reciprocal Rank Fusion balance:
  * `[ Balanced ]` • `[ Exact Semantic ]` • `[ Optical Style ]` • `[ High Aesthetic Priors ]`

#### 6. Decomposed Sub-Vector Tooling: Pose, Objects, Depth, and Faces
* **Face & Subject Identity Matcher (`f` or `Shift+F`):**
  * Detects facial embeddings via InsightFace (ArcFace 512-dim).
  * Hovering an image highlights recognized faces with subtle rings.
  * Pressing `f` or clicking a face immediately re-orders the filmstrip to display every photo containing that specific individual across 10 years of archives, invariant to posture, age, lighting, or wardrobe.
* **Pose Matcher (`Shift+P`):** Locks the normalized 133-keypoint skeleton from the active image and searches `rtmw-pose` space. The filmstrip re-orders to show identical human poses and body geometry across the entire archive, completely invariant to model identity, clothing, or background.
* **Interactive SAM 3 Click-to-Search (`Shift+O`):**
  * Overlays interactive SVG segmentation boundaries directly on the `<canvas>` viewport.
  * Hovering reveals segmented entities (e.g., specific shoes, hats, props, furniture).
  * Clicking an entity triggers a focused sub-crop vector search against the `sam3_crops` index to locate every photograph containing matching props or wardrobe items.
* **Spatial Depth Matcher (`Shift+D`):** Queries Depth Anything V2 spatial profile vectors to match depth layering, subject isolation, and focal plane characteristics (e.g., isolating deep corridor compositions or extreme shallow-focus portraits).

#### 7. Burst Stacking & Visual Hover Scrubbing (MMR in the UI)
* To prevent motor-drive bursts (e.g., 20 frames shot in 2 seconds) from flooding search results or shoot culling:
  * Pan automatically collapses temporal sequences within $\pm 5$ seconds into a single stack tile badged with the burst count (e.g., `[ ⧉ 18 ]`).
  * **Hover Scrubbing:** Moving the cursor horizontally across the thumbnail scrubs smoothly through the burst frames in real time, leveraging the pre-decoded ring buffer.
  * **Burst Expansion:** Pressing `\` or clicking the badge expands all burst siblings inline into the filmstrip.
  * **Hero Default:** The stack cover automatically displays the frame with the highest aesthetic score or rating.

#### 8. Visual Delta & "More Like This, But..." Composer (`Cmd+D`)
* A slide-out drawer that enables intuitive visual prompt algebra:
  * **Anchor Image:** The current selected photo (`Vector A`).
  * **Add (+) Desired Attributes:** Drop in a secondary image or type a text concept (e.g., `+ "golden hour backlight"`, `+ [Image B: Color Grade]`).
  * **Subtract (-) Undesirable Attributes:** Type unwanted characteristics or select an artifact frame (e.g., `- "studio strobe"`, `- "cluttered background"`).
* Real-time result updates in the filmstrip as weights are adjusted.

#### 9. Hero-Outtake Verification Split View (`H`)
* High-volume culling often results in picking one shot while leaving 10 nearly identical bracketed frames unpicked.
* Pressing `H` splits the viewport 50/50:
  * Left: Active picked/hero frame (`pan:isPicked true`).
  * Right: Nearest visual outtakes (`pan:isPicked false`) from the same shoot folder.
* **Synchronized 100% Zoom Peep:** Panning zooms both images simultaneously on the subject's eyes/faces to confirm that the chosen hero is genuinely the sharpest, best-focused frame of the sequence.

#### 10. Perceptual Duplicate & Near-Duplicate Triage (64-Bit dHash)
* During preview extraction, `pand` computes a lightweight 64-bit difference hash (dHash).
* **Hamming Distance Clustering:** Allows instant detection of exact copies across disparate shoot folders or identical burst frames where the camera didn't move (`Hamming distance <= 2`).
* A dedicated "Duplicates" smart view lets the user bulk-flag identical legacy copies for cleanup with zero AI inference cost.

#### 11. Multi-Model Evaluation Inspector & Photoset Curation
* Side-by-side inspection of different vision models (Qwen 3.8 27B vs. Gemma 4 12B) with critique rationales.
* Visual curation for Photosets (`Cmd+N`, drag/append, markdown descriptions) directly bound to disk-first XML persistence.

#### 12. Unified App & The Instance Switcher (Resolving the PanV/PanUI Split)
* Rather than splitting into two separate apps (`panUI` vs `panV`), **a single interface—`panV`—handles everything.**
* **The Instance Selector:** An elegant dropdown in the header allows the user to switch seamlessly between different Pan instances running locally or across the private mesh:
  * `[ Instance: Primary Photo Archive (localhost:7401) ▼ ]`
  * `[ Instance: Horae Generative Render Pool (localhost:7402) ]`
  * `[ Instance: Squad 7R1PL3F0RC3 Shared Library (localhost:7403) ]`
* Selecting an instance points `panV`'s SPARQL client, WebSocket event stream, and media endpoints to that instance's `pand` daemon without restarting or opening new tabs.

#### 13. LoRA Ground-Truth vs. Generated Evaluation Split View (`L`)
* Dedicated side-by-side verification view comparing synthetic renders generated by a fine-tuned LoRA against the actual training ground-truth source photos:
  * **Left Pane:** Ground-truth training photograph (`pan:inPhotoset <training_set>`).
  * **Right Pane:** Synthetic image rendered using the LoRA checkpoint (`pan:generatedByLoRA <lora_id>`).
* **Synchronized 100% Focus Peep:** Zoom and pan are locked across both panes to verify subject likeness, eye iris detail, wardrobe texture, and lighting fidelity.
* **Perceptual Metric Overlays:** Displays real-time InsightFace biometric identity cosine similarity, RTMW pose delta, and aesthetic divergence scores.

---

### 4.3 Pan Ontology Evolution Roadmap (v0.4.0)

To support multi-instance federation, non-destructive Lightroom archival indexing, standardized preview rendering, and monocular depth analysis, the Pan ontology (`pan.ttl`, currently v0.3.4) must advance to **v0.4.0**.

#### 1. The `pan:Instance` Specification
Formalizes deployment boundaries across primary Oxigraph, the local panV cache, and the filesystem root:

```turtle
pan:Instance a rdfs:Class ;
    rdfs:subClassOf git-lex:Thing ;
    rdfs:label "Pan Instance" ;
    rdfs:comment "A complete Pan deployment comprising a primary Oxigraph store, an ephemeral panV local cache, and a backing filesystem storage root." .

pan:primaryGraph a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:comment "Endpoint URI or named graph for the primary persistent Oxigraph store." .

pan:localGraph a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:comment "In-memory or ephemeral local Oxigraph instance used by panV for sub-millisecond UI buffering." .

pan:fsRoot a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:comment "Absolute filesystem root path backing the instance (media root in Mode 1, or derived root in Mode 2)." .

pan:sourceFormat a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:comment "Strict MIME type for managed source media (strictly 'image/png' in Mode 1)." .

pan:instanceMode a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:comment "'managed' (Mode 1 PNG store) or 'referenced' (Mode 2 in-place archive index)." .

pan:listenPort a rdf:Property ;
    rdfs:domain pan:Instance ;
    rdfs:range xsd:integer .
```

#### 2. Lightroom Sidecar & Develop Settings Tracking
Records non-destructive Adobe Camera Raw develop histories on `pan:Image`:

```turtle
pan:hasLightroomSidecar a rdf:Property ;
    rdfs:domain pan:Image ;
    rdfs:range xsd:boolean ;
    rdfs:comment "True if this image has an associated Adobe Lightroom develop sidecar (.xmp) or embedded DNG develop packet." .

pan:lightroomSidecarPath a rdf:Property ;
    rdfs:domain pan:Image ;
    rdfs:range xsd:string ;
    rdfs:comment "Relative or absolute URI path to the verbatim archived or referenced source .xmp sidecar (e.g. lightroom/2019/06/14/a7f82b.lightroom.xmp)." .

pan:lightroomProcessVersion a rdf:Property ;
    rdfs:domain pan:Image ;
    rdfs:range xsd:string ;
    rdfs:comment "Camera Raw Process Version recorded in the source develop settings (e.g. '15.4', 'PV2012')." .
```

#### 3. Embedded Preview Sizing & Standardization
Declares the standardized 4K display preview tier on `pan:PreviewImage`:

```turtle
pan:PreviewImage a rdfs:Class ;
    rdfs:subClassOf git-lex:Thing ;
    rdfs:label "Preview Image" ;
    rdfs:comment "A display-sized JPEG preview extracted from a referenced RAW/DNG file, optimized for 120fps culling in panV." .

pan:previewImage a rdf:Property ;
    rdfs:domain pan:Image ;
    rdfs:range pan:PreviewImage ;
    rdfs:comment "Links an image to its extracted display-resolution preview." .

pan:previewWidth a rdf:Property ;
    rdfs:domain pan:PreviewImage ;
    rdfs:range xsd:integer ;
    rdfs:comment "Width in pixels of the extracted preview JPEG." .

pan:previewHeight a rdf:Property ;
    rdfs:domain pan:PreviewImage ;
    rdfs:range xsd:integer ;
    rdfs:comment "Height in pixels of the extracted preview JPEG." .

pan:targetMaxEdge a rdf:Property ;
    rdfs:domain pan:PreviewImage ;
    rdfs:range xsd:integer ;
    rdfs:comment "Standardized maximum long-edge dimension for the preview image, defaulting to 3840 (4K display standard)." .

pan:isDownsampled a rdf:Property ;
    rdfs:domain pan:PreviewImage ;
    rdfs:range xsd:boolean ;
    rdfs:comment "True if the camera's original embedded RAW preview was larger than targetMaxEdge (e.g. 60 MP) and was clamped down to 3840px during ingest." .
```

#### 4. Depth Anything V2 Data Structures (`pan:DepthEstimation`)
Encodes monocular depth, focal planes, and physical contact metrics into the graph:

```turtle
pan:DepthEstimation a rdfs:Class ;
    rdfs:subClassOf pan:Enrichment ;
    rdfs:label "Depth Estimation" ;
    rdfs:comment "Monocular metric/relative depth estimation produced by Depth Anything V2 Base." .

pan:depthMap a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:comment "Relative or URI path to the normalized 16-bit or 8-bit grayscale depth map artifact (e.g. derived/depth/k7m2p9x4.depth.webp)." .

pan:depthOfField a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:comment "Optical depth-of-field classification: 'shallow', 'medium', or 'deep'." .

pan:focalPlaneDepth a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:range xsd:float ;
    rdfs:comment "Relative normalized depth (0.0=lens plane, 1.0=infinity) of the primary in-focus subject plane." .

pan:layerSeparationScore a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:range xsd:float ;
    rdfs:comment "Scalar (0.0 to 1.0) measuring depth separation and background isolation of the subject." .

pan:groundPlaneContact a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:range xsd:boolean ;
    rdfs:comment "True if subject contact points (feet, shadows) are verified coplanar with the estimated ground plane." .

pan:floatingSubjectAnomaly a rdf:Property ;
    rdfs:domain pan:DepthEstimation ;
    rdfs:range xsd:boolean ;
    rdfs:comment "True if subject keypoints indicate an ungrounded or floating subject without ground plane contact." .
```

#### Example Instantiated Image Graph (v0.4.0)
```turtle
<https://repolex.ai/pan/Image/a7f82b>
    a pan:ReferencedImage ;
    pan:sourceUri "file:///Volumes/Photos/2019/2019_06_14_Studio_Dance/IMG_0042.CR2" ;
    pan:folderPath "2019/2019_06_14_Studio_Dance" ;
    pan:hasLightroomSidecar true ;
    pan:lightroomSidecarPath "file:///Volumes/Photos/2019/2019_06_14_Studio_Dance/IMG_0042.xmp" ;
    pan:lightroomProcessVersion "15.4" ;
    pan:previewImage <https://repolex.ai/pan/Preview/p_a7f82b> ;
    pan:depthEstimation <https://repolex.ai/pan/Depth/d_a7f82b> .

<https://repolex.ai/pan/Preview/p_a7f82b>
    a pan:PreviewImage ;
    pan:mediaPath "derived/preview/a7f82b.jpg" ;
    pan:previewWidth 3840 ;
    pan:previewHeight 2560 ;
    pan:targetMaxEdge 3840 ;
    pan:isDownsampled true .

<https://repolex.ai/pan/Depth/d_a7f82b>
    a pan:DepthEstimation ;
    pan:model "Depth-Anything-V2-Base-hf" ;
    pan:precision "fp16-cuda" ;
    pan:provider "salad" ;
    pan:depthMap "derived/depth/a7f82b.depth.webp" ;
    pan:depthOfField "shallow" ;
    pan:focalPlaneDepth 0.35 ;
    pan:layerSeparationScore 0.88 ;
    pan:groundPlaneContact true ;
    pan:floatingSubjectAnomaly false .
```

---

## 5. Photosets & Collections: Native in Oxigraph with Disk-First Serialization (No SQLite Needed)

A recurring question across the stack: *Do we need an additional relational store (like SQLite) to manage Photosets, descriptions, and ordering?*

**The Ruling: No. Photosets belong natively in Oxigraph as first-class RDF graph entities, serialized to flat disk files for complete disaster reconstructibility.**

### 5.1 Why SQLite is an Anti-Pattern for Pan
1. **Split-Brain State & Synchronization:** Introducing SQLite alongside Oxigraph creates two separate storage engines that must be backed up, migrated, and kept transactionally synchronized. If an image is deleted or renamed in `pand`, coordinating that across Oxigraph and SQLite invites orphaned records.
2. **Broken Graph Joins:** If photosets live in SQLite, you cannot perform unified SPARQL queries across sets and visual content. 
   * In Oxigraph, querying *"Find all photosets containing images with aestheticAppeal > 85 shot with an 85mm lens"* is a single, sub-millisecond 4-line join. With SQLite, this would require complex application-layer cross-database stitching.
3. **Oxigraph Already Does This Effortlessly:** Oxigraph is an embedded, zero-dependency, ACID quad database. A set with an ID, title, description, and list of image edges takes virtually zero overhead and query times are sub-millisecond.

---

### 5.2 The Disk-First Invariant: Photoset Serialization (`photosets/<setId>.xml`)

Rob raised a vital architectural concern:
> *"The only issue I have with this: I feel like the data should live 'somewhere else' ... besides just in oxigraph, so the oxigraph could be rebuilt from the xmp alone ... but we don't have anywhere that we store 'sets and descriptions of the sets'..."*

**The Pan Invariant: Disk files are the permanent system of record; Oxigraph is a rebuilt, disposable query index.**

If the Oxigraph database directory (`~/.pan/oxigraph/` or `data/oxigraph/`) is deleted, corrupted, or wiped, **the entire graph must be 100% reconstructible without losing a single photoset title, description, or membership link.**

#### 1. The Disk File Structure
To achieve this without relational bloat, Pan serializes each Photoset definition to an independent RDF/XML document on disk:
* **Mode 1 (Managed Store):** `photosets/<setId>.xml` (or `metadata/photosets/<setId>.xml`)
* **Mode 2 (Referenced Index):** `~/.pan/_ignore/derived/<storeId>/photosets/<setId>.xml`

#### 2. The Photoset XML Disk Schema (`photosets/s_dance_portfolio_2026.xml`)
```xml
<?xml version="1.0" encoding="UTF-8"?>
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
         xmlns:rdfs="http://www.w3.org/2000/01/rdf-schema#"
         xmlns:dc="http://purl.org/dc/elements/1.1/"
         xmlns:pan="https://repolex.ai/ontology/pan/"
         xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
  <rdf:Description rdf:about="https://repolex.ai/pan/Photoset/s_dance_portfolio_2026">
    <rdf:type rdf:resource="https://repolex.ai/ontology/pan/Photoset"/>
    <git-lex:id rdf:resource="https://repolex.ai/pan/Photoset/s_dance_portfolio_2026"/>
    <rdfs:label>2026 Dance Studio Portfolio</rdfs:label>
    <dc:title>2026 Dance Studio Portfolio</dc:title>
    <pan:description>Curated selections from the spring studio sessions on pointe for gallery exhibition.</pan:description>
    <git-lex:dateCreated rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-14T02:00:00-07:00</git-lex:dateCreated>
    <git-lex:dateUpdated rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-14T02:30:00-07:00</git-lex:dateUpdated>
    <pan:coverImage rdf:resource="https://repolex.ai/pan/Image/a7f82b"/>
    <pan:tag>dance</pan:tag>
    <pan:tag>pointe</pan:tag>
    <pan:tag>studio</pan:tag>
  </rdf:Description>
</rdf:RDF>
```

#### 3. Total Index Rebuildability (`pand reindex`)
When `pand` rebuilds its Oxigraph database from bare disk:
1. **Pass 1 (Media Scan):** It reads all image XMP packets (or `.xmp` sidecars). It restores all `pan:Image` nodes, camera EXIF, VLM captions, ratings, and membership edges (`pan:inPhotoset <https://repolex.ai/pan/Photoset/s_dance_portfolio_2026>`).
2. **Pass 2 (Photoset Scan):** It reads all `photosets/*.xml` files. It restores all `pan:Photoset` nodes, titles, descriptions, cover images, and tags.
3. **Pass 3 (Item Count Reconciliation):** A quick SPARQL aggregate calculates `pan:itemCount` for each set.

The database is 100% reconstituted from disk files alone in seconds. Zero split-brain state, zero SQLite maintenance.

---

### 5.3 The Graph Schema for Photosets (Oxigraph Triples)
Conforming to `pan.ttl` and `git-lex:Thing`:

```turtle
# The Photoset Entity (Hydrated from photosets/<setId>.xml)
<https://repolex.ai/pan/Photoset/s_dance_portfolio_2026>
    a pan:Photoset ;
    git-lex:id <https://repolex.ai/pan/Photoset/s_dance_portfolio_2026> ;
    rdfs:label "2026 Dance Studio Portfolio" ;
    pan:description "Curated selections from the spring studio sessions on pointe for gallery exhibition." ;
    git-lex:dateCreated "2026-09-14T02:00:00-07:00"^^xsd:dateTime ;
    pan:coverImage <https://repolex.ai/pan/Image/a7f82b> ;
    pan:tag "dance" , "pointe" , "studio" ;
    pan:itemCount 24 .

# Image Membership Edge (Hydrated from image XMP packet)
<https://repolex.ai/pan/Image/a7f82b>
    pan:inPhotoset <https://repolex.ai/pan/Photoset/s_dance_portfolio_2026> ;
    pan:sequence 1 .
```

### 5.4 In-File XMP Representation
An image file's own XMP packet records its set memberships so the context travels with the file:
```xml
<rdf:Description rdf:about="" xmlns:pan="https://repolex.ai/ontology/pan/">
  <pan:inPhotoset rdf:resource="https://repolex.ai/pan/Photoset/s_dance_portfolio_2026"/>
  <pan:photosetName>2026 Dance Studio Portfolio</pan:photosetName>
</rdf:Description>
```

### 5.5 In User Interfaces (`panV` and `panUI`)
* Photosets live in the sidebar alongside **"Shoots (Folders)"** and **"Smart Collections"**.
* **Instant Creation & Curation:** In `panV`, hit `Cmd+N` to create a Photoset, type a label/description, and press a hotkey (or drag-and-drop) to append selected images.
* **Many-to-Many Membership:** An image can belong to multiple photosets (e.g., "Best of 2026", "Black & White Dancers", "Print Candidates") with zero file duplication.
* **Persistence Guarantee:** Creating or editing a Photoset in either `panV` or `panUI` writes immediately to `photosets/<setId>.xml` on disk before committing to Oxigraph.

### 5.6 LoRA & Fine-Tuning: Dataset Curation, Training Provenance & Ground-Truth Evaluation

Pan is an ideal operational environment for **curating, preparing, versioning, and evaluating LoRA (Low-Rank Adaptation) and model fine-tuning runs**.

#### 1. The Bottlenecks in Modern Fine-Tuning
Training high-fidelity visual models (FLUX, SDXL, Wan2.1, or custom diffusion architectures) currently suffers from fragmented, broken tooling:
* **Dataset Curation Chaos:** Selecting clean candidate images from messy shoots requires bouncing between Lightroom, Finder, and custom Python scripts.
* **Caption Inconsistency:** Writing descriptive captions and trigger tags is laborious, and existing automated tools lack pose, depth, and spatial scene context.
* **Flawed Data Ingestion:** Near-duplicate frames overfit models, while images with subtle motion blur, missing fingers, or optical aberrations degrade generation quality.
* **Evaluation Blindness:** Once a LoRA checkpoint finishes training, developers generate test grids in ComfyUI or WebUI, but have no structured way to compare the synthetic outputs directly against the original ground-truth photos used to train the model.

#### 2. How Pan Solves the LoRA Workflow End-to-End

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          PAN LORA WORKFLOW PIPELINE                         │
├─────────────────────────────────────────────────────────────────────────────┤
│ 1. CURATE & ASSEMBLE (pan-ui)                                               │
│    • Filter shoots via SPARQL: 4+ stars, sharp focus, target subject        │
│    • dHash eliminates near-duplicate burst frames                           │
│    • RTMW anatomical checks filter out occluded or malformed hands/poses    │
│    • Collect candidates into a dedicated `pan:Photoset` (`type="lora_set"`) │
├─────────────────────────────────────────────────────────────────────────────┤
│ 2. AUTO-ENRICH & PREP                                                       │
│    • Qwen 27B generates multi-modal captions and trigger tag sets           │
│    • InsightFace registers 512-dim facial identity ground-truth vectors     │
│    • Export clean training manifest: images + `.txt` / `.json` sidecars     │
├─────────────────────────────────────────────────────────────────────────────┤
│ 3. TRACK PROVENANCE (Oxigraph Triples)                                      │
│    • Record training runs: `pan:LoRATrainingRun`, base model, steps, rank   │
│    • Generated renders from Horae/ComfyUI stamped with `pan:generatedByLoRA` │
├─────────────────────────────────────────────────────────────────────────────┤
│ 4. DIRECT GROUND-TRUTH VS. GENERATED EVALUATION (Split View `L`)             │
│    • Side-by-side comparison: Ground-truth photo vs. Synthetic render       │
│    • Synchronized 100% zoom eye peeping across both frames                   │
│    • Biometric cosine similarity: Source face vs. Generated face (98%+ fit) │
│    • Pose delta: RTMW source skeleton vs. Generated skeleton                │
└─────────────────────────────────────────────────────────────────────────────┘
```

#### 3. Ground-Truth vs. Generated Comparison View (`L` in `pan-ui`)
Pressing `L` (LoRA Eval) in `pan-ui` splits the canvas 50/50:
* **Left Pane (Ground-Truth Source):** The actual high-resolution training photograph from the dataset photoset.
* **Right Pane (Synthetic Generation):** The image generated with the fine-tuned LoRA / checkpoint.
* **Synchronized Peeping:** Pan and zoom are locked together at 100% or 200%, allowing instant optical inspection of skin texture, eye catchlights, wardrobe details, and subject likeness.
* **Perceptual Metrics Overlay:**
  * **Identity Likeness:** Real-time cosine similarity between InsightFace embeddings (e.g., `sim: 0.92`).
  * **Pose Accuracy:** Visual skeletal overlay comparing target RTMW keypoints to generated keypoints.
  * **Aesthetic Score Delta:** Divergence between ground-truth and synthetic technical scores.

---

## 6. Captions & Text: Stored in Pan (Oxigraph + XMP), Not Git-Lex

**Decision: Do NOT store raw caption texts as git-lex markdown files.**

While mirroring captions into git-lex was considered for knowledge-graph linkability, it was ruled out due to git's fundamental scaling limits:
1. **Scaling Bottleneck:** A repository holding 200,000 to 1.2M markdown files causes severe performance degradation in git (sluggish `git status`, packfile bloat, index lock contention).
2. **Unnecessary Complexity:** Oxigraph already provides full RDF graph querying (SPARQL), ACID transactions, and sub-millisecond lookups for millions of triples.
3. **The Clean Boundary:**
   * **Pan (Oxigraph + XMP + data files):** The home for the bulk media corpus, raw captions, vector indices, and model enrichments.
   * **git-lex (Souls):** Used only when an agent or human creates a curated Note, Memory, or Pursuit about a specific image, linking to the image IRI via federated SPARQL (`SERVICE`). Bulk captions remain purely in Pan.
---

---

## 7. Advanced Hybrid Retrieval: Multi-Channel Fusion & Graph Expansion

Pan is defined by one ruler: **it stores media, describes it with a graph, and searches it by graph pattern and vector similarity.**

### 7.1 The Existing Foundation (`repolex-ai/pan/src/lib.rs`)
Pan already contains a production hybrid search engine ported directly from Pool (`pan::search`):
1. **SPARQL Pre-Filter:** A user or UI specifies an arbitrary SPARQL `WHERE` clause (e.g., `?s pan:rating ?r . FILTER(?r >= 4)`).
2. **Key Resolution & Selectivity Scaling:** Pan resolves candidate image IRIs from Oxigraph into internal 64-bit HNSW keys (`candidate_keys`) and computes selectivity:
   $$\text{selectivity} = \frac{|\text{candidate\_keys}|}{|\text{total\_keys}|}$$
3. **Adaptive HNSW Exploration:** To avoid HNSW graph starvation when a SPARQL query filters out 99.9% of the corpus, Pan dynamically scales the search expansion factor $ef$:
   $$ef = \text{clamp}\left(\frac{k}{\text{selectivity}}, 64, 4096\right)$$
4. **Filtered kNN:** Pan runs `vi.index.filtered_search(like, k, |key| candidate_keys.contains(&key))` directly inside USearch, returning cosine-similarity ranked hits (`score = 1.0 - distance`).

### 7.2 The Scaling Limits of Single-Stage Pre-Filtering
While robust for simple queries ("Find 5-star photos visually similar to X"), single-stage pre-filtering exhibits critical limitations in massive photographic archives:
1. **Hard Boolean Dropout:** If a photographer asks for "dramatic low-key studio lighting with high rating", treating graph attributes as binary filters drops high-relevance candidates if they lack a rigid metadata tag or have a 3-star rating.
2. **Monolithic Latent Representation:** Collapsing semantics, mood, composition, color palette, human posture, and specific objects into a single 2048-dim vector (`qwen3-vl-embedding-2b`) creates entanglement: searching for a dance jump posture accidentally biases the search toward the same costume or studio background.
3. **Unidirectional Execution:** Search only runs *Graph $\to$ Vector*. It cannot run *Vector $\to$ Graph Traversal* (e.g., visual nearest neighbor seed expanding to shoot outtakes or temporal bursts).
4. **Burst Clutter (The Motor-Drive Trap):** In photographic shoots, a 10fps burst yields 30 nearly identical images. A standard vector search returns all 30 burst frames as the top 30 results, blinding the user to other diverse visual candidates.

### 7.3 Next-Generation Hybrid Retrieval Modalities

#### 1. Bidirectional Graph Traversal (kNN-First Seed & Graph Walks)
Instead of requiring graph constraints before vector search, Pan initiates queries from visual similarity and walks outward through graph relationships:
* **Sequence & Burst Expansion:** Find the top 10 visual nearest neighbors, then query Oxigraph for all frames captured within $\pm 15$ seconds on the same camera body (`pan:dateTimeOriginal`, `pan:cameraBody`), exposing unrated alternatives and framing variations.
* **Hero-to-Outtake Discovery:** Match a 5-star hero image and traverse Oxigraph to find rejected (`pan:isPicked false`) or unrated sister frames that share the same scene lighting and model to salvage unedited gems.
* **Subject Co-occurrence Walk:** Traverse `pan:hasSubject` from visual nearest neighbors to discover how other photographers or subsequent shoots captured the same subject across disparate lighting conditions.
* **Photoset Consensus / Cluster Voting:** Retrieve the top 50 visual nearest neighbors, then group and rank photosets by neighborhood density (identifying which curated collections best match an aesthetic query).

#### 2. Multi-Channel Reciprocal Rank Fusion (RRF)
Rather than binary SPARQL clipping, Pan combines distinct retrieval channels into a unified, balanced relevance score:
* **Channel A (Dense Semantic Vector):** Qwen3-VL-Embedding-2B (narrative context, atmosphere, overall concept).
* **Channel B (Dense Optical/Texture Vector):** SigLIP-SO400M or DINOv2-B (pure optical texture, color temperature, lighting contrast, lens rendering).
* **Channel C (Lexical BM25 on Rich Captions):** Full-text keyword matching over `pan:longDescription`, `pan:technicalCritique`, scene attributes, and camera tags.
* **Channel D (Graph Prior & Aesthetic Quality):** Continuous scoring weights derived from `pan:rating`, `pan:aestheticAppeal`, `pan:isPicked`, or recency.

Using Reciprocal Rank Fusion, items appearing near the top of multiple independent modalities rise to the surface without brittle threshold tuning:
$$\text{RRF\_Score}(d) = \sum_{c \in \text{channels}} \frac{w_c}{k_{\text{rrf}} + \text{rank}_c(d)}, \quad \text{where } k_{\text{rrf}} \approx 60$$

#### 3. Decomposed Multi-Vector Indexing (Specialized Sub-Spaces)
Pan expands beyond a single global vector index to support targeted, decomposed perceptual indexes:
* **Scene / Atmosphere Index:** `qwen3-vl-embedding-2b` (semantic intent, story, environment).
* **Optical / Style Index:** `siglip-so400m` or `dinov2-b` (framing, grain, color balance, lighting ratios).
* **Face & Subject Identity Index:** `insightface` (ArcFace 512-dim). Fast facial recognition (~15ms) generating dedicated face embeddings linked to detected face bounding boxes. Enables zero-shot person retrieval across historical shoots ("Find every picture of Model Sarah").
* **Pose & Kinematics Index:** `rtmw-pose` (133 normalized 2D/3D keypoints embedded into a 256-dim space). Enables searching purely for body geometry (e.g. "dancer in arabesque attitude" or "seated cross-legged hand on chin") completely invariant to subject identity, clothing, or background.
* **Segmented Object / Crop Index:** SAM 3 bounding box / mask crops embedded individually. Enables prop and wardrobe search: "Find images containing a prop matching this vintage chair or leather jacket".
* **Spatial Depth Profile Index:** Latent depth representation from `depth-anything-v2-base` (histogram of depth layers and ground plane contact). Enables depth-of-field and geometric framing queries (e.g. shallow DOF portrait vs. deep-focus landscape).

#### 4. Vector Arithmetic & Visual Delta Search ("More Like This, But...")
By operating in shared multi-modal embedding spaces, Pan supports algebraic vector combinations:
$$\vec{v}_{\text{target}} = \vec{v}_{\text{image\_A}} + \alpha \vec{v}_{\text{"golden hour natural light"}} - \beta \vec{v}_{\text{"studio strobe"}}$$
* **Negative Attribute Suppression:** Subtracting vectors corresponding to unwanted artifacts (e.g., lens flare, crowded backgrounds, motion blur).
* **Cross-Image Style Transfer Queries:** Combining the pose of Image A with the lighting/color palette of Image B ($0.6 \vec{v}_{\text{pose}}(A) + 0.4 \vec{v}_{\text{style}}(B)$).

#### 5. Graph-Guided Vector Diversification (Burst Collapsing)
To prevent motor-drive burst redundancy, Pan applies graph-aware Maximal Marginal Relevance (MMR):
* Pan retrieves $M$ candidate vector matches (e.g., $M = 200$).
* The graph partitions candidates into burst clusters based on `(pan:folderPath, pan:cameraBody, pan:dateTimeOriginal \pm 5s)` or `pan:burstId`.
* For each burst cluster, Pan selects only the single highest-scoring exemplar (factoring in `pan:rating` and `pan:aestheticAppeal`), suppressing the remaining 29 identical frames unless the user explicitly expands the burst.
* The result in `panV` is 20 visually diverse, distinct conceptual moments rather than a single burst repeated 20 times.

#### 6. In-Graph SPARQL Vector Distance Predicates
Pan enables Oxigraph SPARQL queries to evaluate vector distance directly as an inline virtual function:
```sparql
PREFIX pan: <https://repolex.ai/pan/>

SELECT ?outtake ?hero ?score WHERE {
  ?hero a pan:Image ;
        pan:inPhotoset <https://repolex.ai/pan/Photoset/hero_portfolio> ;
        pan:rating 5 .
  ?outtake a pan:Image ;
           pan:folderPath ?folder ;
           pan:isPicked false .
  BIND(pan:vectorSimilarity(?outtake, ?hero, "qwen3-vl") AS ?score)
  FILTER(?score > 0.85)
}
ORDER BY DESC(?score)
LIMIT 50
```
This enables agentic and automated curation passes to scan entire hard drive archives for unpicked near-duplicates of established hero images.

#### 7. 64-Bit Perceptual Difference Hashing (dHash Deduplication)
Beyond dense vector embeddings, Pan generates a compact 64-bit grayscale gradient difference hash (dHash) during fast preview extraction:
* **O(1) Bitwise Hamming Distance:** Evaluates exact or near-identical image copies across folders or shoots without vector math (`hamming_dist(h1, h2) <= 2`).
* **Burst Near-Duplicates:** Identifies motor-drive burst frames with near-zero camera or subject movement to support automated deduplication triage.

---

## 8. Cloud Sync & Disaster Recovery (S3-Compatible Object Store)

As Pan scales to 1.2 million indexed images and hundreds of thousands of AI perception passes, local hardware failure must never compromise curated metadata, ratings, or expensive inference outputs.

Pan implements a continuous, non-blocking cloud replication engine targeting any standard S3-compatible object store (Cloudflare R2, AWS S3, MinIO, or Wasabi).

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          LOCAL PAN WORKSTATION                              │
│  [Mode 1 Media] [Extracted Thumbs] [XMPs] [Photoset XMLs] [Oxigraph Quads]   │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       │ Non-blocking background sync
                                       │ (rclone / object-store SDK)
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                       S3-COMPATIBLE CLOUD VAULT                             │
│                  (Cloudflare R2 / AWS S3 / MinIO)                           │
├─────────────────────────────────────────────────────────────────────────────┤
│ • /media/         → Mode 1 managed files (byte-for-byte backup)             │
│ • /manifests/     → Mode 2 indexed roots (volume paths, inodes, hashes)     │
│ • /metadata/      → All XMP packets, sidecars, and photosets/*.xml          │
│ • /thumbnails/    → 512px extracted previews (instant remote browsing)      │
│ • /vectors/       → Compressed HNSW embedding snapshots (.hnsw.zst)         │
│ • /graph/         → Daily Oxigraph N-Quads database dumps (.nq.zst)         │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 8.1 Sync Tiers & Invariants

1. **Tier 1: Mode 1 Managed Media Files (`media/image/...`)**
   * Byte-for-byte replication of agent-generated renders and ingested assets.
   * *Mode 2 Rule:* Physical RAW/DNG files on external hard drives are **never** uploaded to S3. Pan respects the photographer's archival storage.
2. **Tier 2: Mode 2 Catalog Manifests (`manifests/catalog_manifest.jsonld`)**
   * Encodes referenced volume mount points, relative folder hierarchies (`pan:folderPath`), content hashes, and timestamps.
   * Allows another workstation to remount or reconnect external hard drives with instant graph resolution.
3. **Tier 3: Source Metadata & Sidecars (The System of Record)**
   * Every `.xmp` sidecar, archival `lightroom/.../<id>.lightroom.xmp`, and `photosets/<setId>.xml` file is mirrored to cloud storage.
   * Total storage footprint for metadata across 1.2M files is only ~3–5 GB.
4. **Tier 4: Derived Thumbnails (`thumbnails/...`)**
   * Extracts of 512px square-padded JPEG previews are synced to the cloud.
   * *Benefit:* Remote web users on `panV` or a secondary laptop can browse and visually curate the entire 1.2M photo archive without mounting cold-storage hard drives.
5. **Tier 5: Vector Index Snapshots (`vectors/embeddings.hnsw.zst`)**
   * Compressed binary snapshots of the HNSW cosine graph.
6. **Tier 6: Oxigraph Graph Snapshots (`graph/pan_store_YYYYMMDD.nq.zst`)**
   * Automated background streaming dump of all resident RDF quads in Zstandard-compressed N-Quads format.

### 8.2 Disaster Recovery Runbook
If a workstation drive fails or a new curation machine is provisioned:
1. **Cold-Start Restore:** Run `pan restore --from s3://pan-vault/`.
2. **Instant Hydration:** The command restores all manifests, thumbnails, photosets, and the latest Oxigraph graph dump in minutes.
3. **Fail-Safe Rebuild:** If the graph dump is absent or corrupted, `pand reindex` reads the restored `.xmp` sidecars and `photosets/*.xml` files, completely regenerating the entire Oxigraph database from scratch with zero data loss.

---

## 9. Summary of Actionable Decisions

1. **Perception v2 (Single-Pass):** Merge `aestheticTechnical`, `aestheticAppeal`, and critiques into `caption.md`. Make single-pass perception standard for Qwen 3.8 27B (~27s on M2 Ultra, ~7.5s on Salad 5090).
2. **Model Pluralism in XMP:** Use native git-lex kit IRIs (`<pan/Caption/<id>>`) with `pan:captionItem` edges to record multi-model evaluations without overwriting prior facts.
3. **The Pan Visual Proxy (Closed-AI Replacement):** Aggregate spatial scene graphs (SAM 3), anatomical defect integrity (RTMW hand/finger counts), spatial depth geometry (Depth-Anything-V2-Base on RTX 3060), intent constraint satisfaction, dual aesthetic consensus (Qwen + Gemma), and color profiles so any LLM (Gemini, Claude, local) can evaluate images with 98% confidence from graph data alone without uploading bytes.
4. **Mode 1 (PNG-Only Invariant):** All files stored in Pan's managed `/source` folder MUST be compressed PNGs (`.png`). Incoming JPGs/WebPs are automatically converted to compressed PNG upon ingest to preserve non-destructive chunk surgery and prevent generational loss.
5. **Mode 2 (Referenced Indexer):** Build in-place indexing for 1.2M photo archives, storing `pan:sourceUri`, `pan:folderPath`, and `pan:shootName`, with `.xmp` sidecars on writable volumes and local derived cache on read-only volumes. RAW/DNG files never enter Pan's store.
6. **DNG & RAW Fast Ingest:** Extract embedded preview JPEGs (~50ms) to bypass CPU raw de-mosaicing for 4K display previews (3840px clamp) and 512px thumbnails; harvest existing Lightroom star ratings, flags, and EXIF into Oxigraph on scan.
7. **Verbatim Lightroom XMP Archiving:** Store verbatim copies of Adobe develop settings in `lightroom/YYYY/MM/DD/<id>.lightroom.xmp` (linked via `pan:sourceXmpPath`) ensuring non-destructive preservation of photographer edits.
8. **Native Photosets with Disk Serialization:** Model `pan:Photoset` as an RDF class in Oxigraph, serialized to standalone `photosets/<setId>.xml` disk files to guarantee 100% database reconstructibility without SQLite.
9. **panV Unified Local Viewer & Graph-Only Invariant:** Build `panV` as the dedicated high-speed local culling and exploration client (web canvas + ring buffer) communicating strictly via the graph API (zero direct filesystem manipulation, zero moving files around).
10. **Pan Ontology v0.4.0 Updates:** Advance `pan.ttl` to formalize `pan:Instance` (triad of primary graph, panV local graph, and fsRoot), Lightroom develop sidecar tracking (`pan:hasLightroomSidecar`, `pan:lightroomSidecarPath`), 4K preview image sizing standards (`pan:PreviewImage`, `pan:targetMaxEdge 3840`), and monocular depth data structures (`pan:DepthEstimation`, `pan:depthMap`, `pan:groundPlaneContact`).
11. **Advanced Hybrid Retrieval Engine:** Upgrade `pand` from monolithic SPARQL pre-filtered HNSW search to bidirectional graph-vector traversal, multi-channel Reciprocal Rank Fusion (Qwen semantics + SigLIP texture + BM25 caption tokens + graph aesthetic priors), segmented multi-vector indexes (RTMW pose, SAM 3 object crops, Depth Anything geometry), and vector delta arithmetic.
12. **Cloud Disaster Recovery:** Non-blocking background replication of metadata, thumbnails, photosets, vectors, and graph dumps to an S3-compatible cloud object store.
13. **Hardware & Model Economics:** Apple Silicon MLX for local real-time development and critical aesthetic scoring (Gemma 4 12B in ~5s); RTX 5090 FP8 exclusively for Salad.ai batch offload ($0.00062/caption, 1/10th the cost of Phala).
14. **Portable SSD Topology & Lightroom Scope Discipline:** When Pan is hosted on a portable SSD, 4K previews and Oxigraph enable 100% offline culling with zero cold-storage RAID dependence. To avoid the development time-sinks encountered during Kalliste, Pan remains strictly read-only regarding Lightroom develop data (harvesting ratings on scan, preserving sidecars verbatim); active two-way write-back to Adobe catalogs is explicitly deferred to Stage 2.
15. **Continuous 24/7 Background Perception Queue:** Deploy an always-on Salad RTX 3060 runner ($50/month flat cost) continuously processing ~10,000 images/day with automated queue priority for picked/rated photos.
16. **Face Identity & dHash Deduplication:** Integrate InsightFace (ArcFace 512) for instant zero-shot person clustering across historical shoots, paired with 64-bit gradient difference hashing (dHash) for $O(1)$ duplicate triage.
17. **Ephemeral SQLite Indexing Queue & pand Telemetry:** Decouple filesystem discovery and preview extraction from Oxigraph by using an ephemeral SQLite crawler ledger (`~/.pan/queue.db`) to eliminate write amplification and enable crash-resilient resumption across 1.2M files, coupled with live status telemetry broadcasting to panV.


