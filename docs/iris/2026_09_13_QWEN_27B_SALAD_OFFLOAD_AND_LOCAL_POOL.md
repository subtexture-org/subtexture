# Iris Feature Spec: Qwen 3.8 27B Caption Offload to Salad.ai with Local Fallback

**Date:** 2026-09-13  
**Status:** PROPOSED / FEATURE SPEC  
**Author:** Kira (with Rob)  
**Target:** `iris` door / router, `deploy/salad-vlm`  
**Readers:** @m3rcur14l (Iris), @w4r3z (Pan), @nomia (Horae)  

---

## 1. Executive Summary

Iris currently arbitrates rendering across a tiered pool (`render_pool`: local Forge/clxbox $\rightarrow$ Salad.ai workers). However, image captioning for Pan's ingestion ladder has had a bifurcated setup:
* Local on-device execution via MLX (`mlx-community/Qwen3.8-27B-8bit` / `Qwen3-VL-8B-Instruct-8bit`).
* A single remote passthrough forward (`/percept/vlm`) to Phala's serverless endpoint.

While Phala provided confidential compute, its unit economics (~$0.006 per caption) make large-scale dataset ingestion and historical backfills expensive ($1,200 for 200,000 images). Meanwhile, running 200k images locally on Apple Silicon at ~27s per image takes over 63 days of non-stop GPU time.

**This spec defines a unified, two-tier captioning pool in Iris modeled after the Arke render pool:**
1. **Local Worker Tier (Default/Interactive):** Runs `mlx-community/Qwen3.8-27B-8bit` on the Mac Studio M2 Ultra. Low latency for single-flight captures and day-to-day agent image creation. Zero cloud cost.
2. **Salad.ai Remote Tier (Batch/Backfill/Burst):** Runs an optimized container image exclusively targeting **RTX 5090 32GB instances in native FP8** over the tailnet. (RTX 4090s are explicitly excluded: they suffer high preemption/scarcity at Salad's low tier, cannot fit 8-bit weights, and the 5090's ~1,790 GB/s memory bandwidth provides superior cost-per-token economics). Churns at ~530 captions/hour per node at $0.33/hr ($0.00062 per caption—literally 1/10th the cost of Phala).
3. **Iris Arbitration:** Pan points exclusively to Iris (`http://127.0.0.1:1215/percept/vlm` or `/vlm/caption`). Iris dispatches to local MLX when free, or bursts to Salad.ai 5090 worker nodes when local is occupied, under heavy queue, or explicitly flagged for batch backfill. Staying on 8-bit/FP8 everywhere guarantees representation consistency across local and remote embeddings.

---

## 2. Pool Arbitration Architecture

```
                    ┌────────────────────────┐
                    │    Pan Daemon (pand)   │
                    │   or Batch Ingest CLI  │
                    └───────────┬────────────┘
                                │ POST /percept/vlm
                                ▼
                    ┌────────────────────────┐
                    │     Iris Door (1215)   │
                    │      Router / Pool     │
                    └───────────┬────────────┘
                                │
             ┌──────────────────┴──────────────────┐
             │ (Local Idle & Queue <= 1)           │ (Local Busy or Backfill Mode)
             ▼                                     ▼
   ┌───────────────────┐                 ┌───────────────────────┐
   │ Local MLX Runner  │                 │ Salad.ai Worker Pool  │
   │   (Mac Studio)    │                 │ (Tailscale tag:vlm)   │
   │  Qwen 3.8 27B 8b  │                 │  1..N x RTX 5090 FP8  │
   │  ~24-27s / image  │                 │  ~6.8s / image / node │
   └───────────────────┘                 └───────────────────────┘
```

### 2.1 Routing Rules & Prioritization
In `iris.yml`:
```yaml
vlm_pool:
  enabled: true
  strategy: "local_first"    # local_first | remote_only | balanced | backfill
  local:
    url: "http://127.0.0.1:1218/vlm"   # Local Iris MLX process
    model: "mlx-community/Qwen3.8-27B-8bit"
    max_concurrency: 1
    timeout_s: 60
  salad:
    tag: "tag:vlm"            # Tailnet tag advertised by Salad VLM containers
    port: 8000
    api_auth: "env:VLM_API_AUTH"
    target_hardware: "RTX 5090" # Exclusively 5090 nodes; rejects 4090/3090 allocations
    precision: "fp8"          # 1:1 numerical consistency with local 8-bit MLX
    max_queue_per_node: 2
    timeout_s: 90
    model: "Qwen/Qwen2.5-VL-27B-Instruct-FP8"
  fallback:
    phala:
      enabled: false         # Emergency fallback if fleet is dark and Mac is pegged
```

* **Standard Interactive Flow:** When a single image arrives from Horae or `pan store`, if `local` has queue = 0, it is processed locally in ~27s for $0.
* **Burst / Concurrency Spillover:** If an image arrives while local is already captioning, Iris immediately spills the second request to the first ready Salad 5090 worker on the tailnet.
* **Backfill Mode:** When a backfill batch job is submitted (or `X-Iris-Priority: batch` header is passed), Iris routes all requests directly to the Salad 5090 pool to preserve the Mac's unified memory and thermals.

---

## 3. Salad.ai Container Build Specification (`deploy/salad-vlm`)

### 3.1 Exclusive Hardware Target: RTX 5090 (32 GB) Native FP8

**Why RTX 5090 only (and why RTX 4090 is explicitly ruled out):**
1. **Low-Tier Availability & Preemption:** RTX 4090s are in continuous high demand across Salad and are rarely available at the discounted "low/batch" tier. RTX 5090 allocations are far more dependable without constant node thrashing.
2. **Bandwidth & Pricing "Priced In":** The RTX 5090 offers **~1,790 GB/s memory bandwidth** (vs 1,008 GB/s on the 4090). Because inference speed is nearly double, the effective cost per caption at $0.33/hr on a 5090 is equal to or cheaper than a 4090.
3. **Strict FP8 Representation Consistency:** A 27B model cannot fit in 8-bit on a 24GB 4090 (requires 27 GB weights alone). Standardizing strictly on 32GB 5090s allows the entire fleet—both local Apple Silicon and remote CUDA—to run uniform 8-bit/FP8 representations. No 4-bit AWQ quantization degradation or embedding drift.

* **RTX 5090 Memory Layout:**
  * **Precision:** Native **FP8** (weights ~26.5 GB).
  * **Headroom:** ~5.5 GB VRAM for KV cache & visual tokens.
  * **Expected Throughput:** ~62 tok/s ($\approx$ 6.8s per Pan caption).

### 3.2 Runtime Stack
* **Base Image:** `vllm/vllm-openai:latest` or `nvidia/cuda:12.8.0-runtime-ubuntu24.04` with Python 3.11+.
* **Inference Engine:** **vLLM** with FlashAttention 2 / Chunked Prefill.
  * Native support for Qwen-VL architecture (`Qwen2.5-VL-27B-Instruct`).
  * PagedAttention prevents memory fragmentation under varied image aspect ratios.
* **HTTP Wrapper / Server:**
  * vLLM's built-in OpenAI-compatible server on port `8000`:
    `python3 -m vllm.entrypoints.openai.api_server --model <model> --trust-remote-code --max-model-len 4096 --gpu-memory-utilization 0.92`

### 3.3 Container Networking & Tailscale Integration
Following the pattern established by m3rc in `salad-render-trial`:
1. **Tailscale Sidecar / Init:**
   * Container joins the tailnet on boot using an auth key (`TS_AUTHKEY`).
   * Advertises tag `tag:vlm` and hostname `salad-vlm-<short_id>`.
   * Iris door discovers nodes dynamically via `tailscale status --json`.
2. **Dual-Stack Binding (IPv6 / IPv4):**
   * If accessed via Salad's Container Gateway, the gateway connects over IPv6 only. A lightweight `socat` shim (`[::]:8000` $\rightarrow$ `127.0.0.1:8000`) or Nginx frontend must be present.
3. **Health & Liveness Probe:**
   * `GET /health` returns `200 OK` only when model weights are fully loaded into VRAM and vLLM is accepting prompts.

### 3.4 Model Weight Distribution Strategy
* To avoid Salad's 45–75 minute image pull penalty:
  * Do NOT bake 27 GB weights into a 35 GB uncompressed Docker image.
  * Store the quantized weights (AWQ / FP8, ~14–26 GB) in Salad's S3-compatible Storage or HuggingFace Hub cache cache-volume.
  * Or build a specialized base image using `crane append` with Kaniko layers cached on a RunPod build pod.

---

## 4. API Request & Provenance Contract

Pan expects exact compliance with its schema. Iris must ensure both local MLX and remote Salad nodes accept and return the exact same data contract:

### 4.1 Inbound Request Body (from Pan / pand)
Pan issues a standard OpenAI-format payload:
```json
{
  "model": "qwen/qwen3.8-27b",
  "messages": [
    {
      "role": "user",
      "content": [
        {"type": "image_url", "image_url": {"url": "data:image/jpeg;base64,..."}},
        {"type": "text", "text": "/no_think\nDescribe ONLY what you actually see in this image..."}
      ]
    }
  ],
  "temperature": 0.0,
  "max_tokens": 1024,
  "chat_template_kwargs": {
    "enable_thinking": false
  }
}
```

### 4.2 Outbound Response with Provenance
Iris stamps the provenance headers so Pan's Oxigraph graph records exactly who performed the work:
```json
{
  "id": "chatcmpl-vlm-xyz",
  "object": "chat.completion",
  "model": "qwen3.8-27b",
  "choices": [
    {
      "message": {
        "role": "assistant",
        "content": "{\n  \"shortDescription\": \"...\",\n  \"longDescription\": \"...\",\n  \"sceneObjects\": [...]\n}"
      }
    }
  ],
  "usage": {
    "prompt_tokens": 1180,
    "completion_tokens": 420,
    "total_tokens": 1600
  },
  "_iris_provenance": {
    "backend": "salad-node-04",
    "device": "NVIDIA GeForce RTX 5090",
    "precision": "FP8",
    "latency_s": 6.82,
    "cost_est": 0.00062
  }
}
```

---

## 5. Economic & Throughput Model

| Parameter | Local Mac Studio M2 Ultra | 1x Salad RTX 5090 | 10x Salad RTX 5090 Cluster |
|---|---|---|---|
| **Cost / Hour** | $0.00 | $0.33 | $3.30 |
| **Speed / Caption** | ~27.3s | ~6.8s | ~6.8s (parallel) |
| **Throughput / Hour** | ~132 captions | ~529 captions | ~5,290 captions |
| **Time for 10,000 images** | ~76 hours (3.2 days) | ~18.9 hours | **~1.9 hours** |
| **Cost for 10,000 images** | $0.00 | **$6.23** | **$6.23** |
| **Time for 200,000 images** | 63.1 days | 12.6 days | **~38 hours (1.6 days)** |
| **Cost for 200,000 images** | $0.00 | **~$99.80** | **~$99.80** |

---

## 6. Implementation Action Items

1. **Docker Container (`deploy/salad-vlm`):**
   * Create Dockerfile based on `vllm/vllm-openai`.
   * Add Tailscale startup script with `tag:vlm`.
   * Add Nginx/socat IPv6-to-IPv4 proxy on port 8000.
2. **Iris Door Router Update (`src/iris/door.py` & `vlm_pool.py`):**
   * Implement `VLMPool` manager analogous to Arke's `render_pool`.
   * Monitor `/percept/health` to discover live `tag:vlm` nodes via Tailscale.
   * Add fallback logic: local MLX $\rightarrow$ Salad pool $\rightarrow$ (optional) Phala.
3. **pand Integration Verification:**
   * Verify that Pan's `~/.config/pan/config.yml` pointing at `http://127.0.0.1:1215/percept/vlm` requires zero code changes—it continues speaking the exact same API contract while Iris transparently handles the local vs. Salad placement.
