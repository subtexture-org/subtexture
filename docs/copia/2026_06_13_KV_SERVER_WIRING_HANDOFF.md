# KV-cache → render server wiring — HANDOFF (start here, freshie)

**Date filed:** 2026-06-13 (Day 57). **Goal of the next session:** wire the proven nf4-KV
recipe into the LIVE `copia_render` server so the observer renders at ~6s instead of ~21s.
The benchmark is DONE; this is integration.

## What's already proven (don't re-benchmark)

KV-cache landed on the 4090 at **4.86×**: steady **6.4s** per 8-step 832×1216 i2i render vs
~31s bf16 baseline (vs the ~21s the live server does with a 4-LoRA stack → still ~3.3× win).
Peak **19.1GB**. Quality HELD (verified by eye — nf4 did not visibly degrade).
Full findings + dead-ends: memory `reference_flux2_klein_optimizations`.

## THE RECIPE (working, in `/tmp/kv_bnb_v3.py` on clxbox)

```python
# text-encoder: Qwen3-8B (Flux2-Klein's native enc), bnb 8-bit (~9.4GB)
from transformers import Qwen3ForCausalLM, BitsAndBytesConfig as TfBnbConfig
text_encoder = Qwen3ForCausalLM.from_pretrained(
    "<MODELS>/flux2-klein-9b/text_encoder",
    quantization_config=TfBnbConfig(load_in_8bit=True), torch_dtype=torch.bfloat16)

# KV transformer: bnb 4-bit / nf4 (~4.5GB)  <-- THIS nf4 step is the unlock
from diffusers import Flux2Transformer2DModel, BitsAndBytesConfig
tf = Flux2Transformer2DModel.from_pretrained(
    "<MODELS>/flux2-klein-9b-kv/transformer",
    quantization_config=BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4",
                                           bnb_4bit_compute_dtype=torch.bfloat16),
    torch_dtype=torch.bfloat16)

# pipeline: build from harvested base vae/scheduler/tokenizer + quant enc + quant transformer
from diffusers import Flux2KleinKVPipeline, Flux2KleinPipeline
base = Flux2KleinPipeline.from_pretrained("<MODELS>/flux2-klein-9b",
        torch_dtype=torch.bfloat16, transformer=None, text_encoder=None)
pipe = Flux2KleinKVPipeline(scheduler=base.scheduler, vae=base.vae, text_encoder=text_encoder,
        tokenizer=base.tokenizer, transformer=tf,
        is_distilled=base.scheduler.config.get("is_distilled", True))
del base; pipe.vae.to("cuda")
pipe._set_kv_attn_processors()
pipe.enable_attention_slicing(1); pipe.vae.enable_slicing(); pipe.vae.enable_tiling()
# call: pipe(image=ref, prompt=..., width=832, height=1216, num_inference_steps=8, generator=g)
#       NO guidance_scale (distilled). image= is Kontext-style ref conditioning.
```

## Integration target

`/home/lux/repos/copia-render/src/copia_render/pipeline.py` — currently loads the normal
Flux2-Klein bf16 pipeline. Add a KV path **behind a config flag** (e.g. `render.kv_cache: true`
in copia.config.json — NO env vars, per memory `no_env_vars_use_config`). Keep the bf16 path
as fallback. Server is `uvicorn copia_render.app:app --host 127.0.0.1 --port 8800`.

## THE OPEN QUESTION (the real work, not the wiring)

**KV-resident is ~19GB. Does the live LoRA tray coexist with it in 24GB?** The 6.4s benchmark
used the BASE transformer (nf4) + NO LoRAs. The live server applies a per-request LoRA stack
(4–10 LoRAs). Unknowns:
1. Can `Flux2KleinKVPipeline` + the KV attn processors load LoRAs at all? (KV processors may
   conflict with peft adapter injection.)
2. If yes, does nf4-transformer + LoRA deltas + activations still fit under 22GB? The bf16 path
   already runs the heavy stack near the edge (that was today's OOM-wedge — fixed w/ expandable_segments).
3. If LoRAs + KV don't fit/coexist: options = (a) bake favorite LoRAs into the nf4 weights once,
   (b) lighter tray when KV is on, (c) KV for base-look renders / bf16 for heavy-LoRA renders.

This is the thing to figure out — wiring is ~30 min, the VRAM/LoRA budget is the actual problem.

## Operational gotchas learned today (READ — saved hours)

- **pkill self-match:** `pkill -f "uvicorn copia_render"` matches the bash running the pkill
  (pattern is in its own argv) → kills your SSH session → looks like "server keeps dying / exit 255".
  KILL BY PID (`ps -eo pid,args | awk '/copia_render/ && !/awk/ {print $1}'`), or match a string
  NOT in your command.
- **SSH-detached launches die:** `nohup setsid ... &` over a one-shot ssh dies on disconnect.
  RELIABLE: launch via a held-open background Bash task (run_in_background:true) so the SSH stays
  open for the process lifetime; OR a proper systemd/launchd unit (there is NONE currently — worth adding).
- **Server is single-threaded:** `curl /health` returns 000 while mid-`/generate` (not down — busy).
  Confirm health via a fresh render landing in the pool, or check between renders.
- **expandable_segments:** launch the server with `PYTORCH_CUDA_ALLOC_CONF=expandable_segments:True`
  — lets the heavy LoRA stack fit (today's wedge fix).
- **Cleanup:** dead 9.8GB fp8 file `/home/lux/models/flux-2-klein-9b-kv-fp8.safetensors` deletable.

## After it works

Drop render time 21s→~6s. To get the FULL "keeps up with conversation" feel, also tune the
observer overhead (12s idle poll + Qwen summarizer latency) — once the render is 6s, the poll
interval becomes the dominant cost. Demoable for Asimov talk Thu.
