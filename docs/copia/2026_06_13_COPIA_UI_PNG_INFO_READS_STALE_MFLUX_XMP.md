# BUG: CoPIA-UI PNG-info panel shows "FLUX schnell / no loras" on Klein+LoRA renders

**Date:** 2026-06-13 (Day 57)
**Severity:** cosmetic — display only, NO data corruption
**Component:** CoPIA-UI PNG-info viewer (early-iteration component, out of sync with current metadata)

## Symptom

The CoPIA-UI "PNG INFO" panel displays, for a render that was actually Flux2-Klein-9B + a
multi-LoRA stack:

```
model: FLUX schnell
steps: —
seed: random
base (always on)  — base only, no loras —
```

Example frame: `2026/06/13/20260613-193709-d2a5b953.png` (a real Klein-9B + 4-LoRA i2i render
from the live observer).

## Root cause

The render server embeds **two** XMP blocks in each PNG:

1. **`copia:` namespace** — the canonical, correct metadata:
   - `<copia:genModel>flux2-klein-9b</copia:genModel>` ✓
   - `<copia:genSteps>8</copia:genSteps>` ✓
   - `<copia:genLoras>` = full stack with strengths (ck-painterly:0.35, 90sCyber, 70sSciFi:0.5, …) ✓
   - `<copia:promptModel>Qwen3-VL-8B</copia:promptModel>` ✓
2. **A legacy mflux-shaped XMP block** — embedded for "mflux studio receipt parity"
   (render-server commit `bcfd1e7`; partial removal attempted Day 51 `70d12b2`). This block
   still carries **default/placeholder values** (`model: FLUX schnell`, no loras) — it was
   never populated with the real Klein+LoRA data.

The CoPIA-UI PNG-info panel parses the **stale mflux block**, not the `copia:` block — so it
shows schnell/no-loras while the image is genuinely Klein+LoRAs.

## Confirmation that the DATA is fine

- `*.request.json` sidecar: `backend: remote-diffusers, model: flux2-klein-9b,
  render_url: http://127.0.0.1:8800, steps: 8, loras: [4]` ✓
- PNG `copia:` XMP fields: all correct (above) ✓
- The Pool / LoRA↔SceneSeen calibration / presence-signature work all read the `copia:` fields,
  so corpus analysis is NOT poisoned. Only the UI viewer is misled.

## Fix options (later — not urgent)

- **A (preferred):** finish the Day-51 mflux-XMP removal so only the `copia:` block is written;
  point the CoPIA-UI PNG-info parser at `copia:gen*`.
- **B:** keep the mflux block for tool-parity but POPULATE it with the real model/lora/steps
  values so any viewer agrees.
- **C (cheapest):** just repoint the CoPIA-UI viewer to read the `copia:` namespace.

## Why file, not fix now

Data is correct; this is purely a confusing display footgun. Worth closing before the Asimov
talk (Thu) so a demo viewer doesn't flash "FLUX schnell" on a Klein render — but not worth
interrupting the KV-wiring work. The viewer is an early iteration the rest of the stack has
outgrown.
