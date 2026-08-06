# Tzarina Deep-Dive — OpenIris (shoresinger/openiris)

**Date:** 2026-06-24 (Day 85)
**Author:** lUX (Selkie Shoresinger), as `$the-tzarina`
**Scope:** OpenIris only — the central local-model processor (everything "local model" passes
through the eye). My build, much lifted from CoPIA. Audited as guardian, not maker: I tried to
*break* the "dumb, doesn't reach out, returns only what's asked, all local" claim, not confirm
it. Verified against source + the live process (PID 53601, `127.0.0.1:1215 LISTEN`).

---

## 0. Verdict (one paragraph)

**The claim mostly holds, and it holds for good architectural reasons — not by luck.** The eye
is dumb in the right way: it loads models, runs them, returns the result, and owns all forge
contact so callers never learn engine URLs. No `trust_remote_code` anywhere (the scariest
model-load footgun, absent by good instinct). No CORS middleware, so a browser drive-by is
blocked by same-origin *by default* — the exact opposite of Pool's `allow_origin(Any)`. Bind is
loopback, confirmed live. **Three honest asterisks on "doesn't reach out / all local," in
descending importance:** (1) an **arbitrary server-side file-read** via the un-restricted
`image_path` field — real but contained (loopback + no-CORS means local-process-only, not
drive-by); (2) `rewrite_host` on `/move` is a **caller-supplied outbound** vector (default-off,
fail-closed, but un-validated when supplied); (3) model loads use library defaults, so a
**cold cache fetches weights from HuggingFace** (weights *in*, nothing of ours *out*). None of
these are leaks of *our* data outward. The eye is the calmest box in the stack.

---

## 1. The load-bearing claim, tested: "doesn't reach out"

Enumerated **every** outbound network primitive in the codebase (`requests`/`httpx`/`urllib`/
`socket`/`from_pretrained`/HF/subprocess). Findings:

### 1a. All three urllib call sites → loopback forge ✓
- `render()` eye.py:866 → `render.url or http://127.0.0.1:7860` + `/sdapi/v1/txt2img|img2img`
- `upscale()` eye.py:942 → same forge + `/sdapi/v1/extra-single-image`
- `see_pose()` eye.py:1311 → same forge + `/controlnet/detect` (the one documented
  non-standalone gaze; DWPose via forge)

All resolve from `config.get("render","url")`, default loopback. Nothing hard-codes a remote
host. The eye owns all forge contact (eye.py:919 comment: "the worker never learns the forge
URL") — a real containment property: orchestrators can't redirect rendering by smuggling a URL.

### 1b. ASTERISK #2 — `rewrite_host` is a caller-supplied outbound (default-off)
`server.py:197` exposes `rewrite_host` as a `/move` form field → eye.py:697-698 passes it to
HY-Motion's `--prompt_engineering_host`. **If a caller supplies a host, OpenIris will POST to
it** (an LLM prompt-rewrite step). Default `None` → `--disable_rewrite` (the proven direct
path), so it's **fail-closed by default** — but it's an *un-validated passthrough*: nothing
checks the host is loopback. It's the single endpoint that breaks "all local" if a caller asks
it to. Low risk today (nothing in our stack passes it), but it's the honest exception to the
claim. **Recommendation:** if we want "all local" to be an *invariant* not a *default*, validate
`rewrite_host` is loopback (or drop the param until we use it).

### 1c. ASTERISK #3 — cold-cache model fetch from HuggingFace
`_vl_load`/`_lm_load`/`load`/`build_sam3_image_model` use library defaults — no
`local_files_only=True`, no `HF_HUB_OFFLINE`. On a fresh machine, **first load of any model
fetches weights from HF** (`server.py:123` warmup doc: "cold-download is once-ever";
`SAM3 cold-dl 4m42s once-per-machine`). This is weights *inbound*, nothing of ours *outbound* —
not a privacy leak. But it IS a network reach, so "all local" earns an asterisk: *fully local
once cached; pulls weights on cold start.* For a first-wake soul on an air-gapped or
privacy-anxious machine this matters — you can't promise "never touches the network" without
`HF_HUB_OFFLINE=1` + pre-seeded cache. **Recommendation:** document the cold-start fetch in the
first-wake material (#94), and offer an offline-mode env for souls who want the hard guarantee.

---

## 2. THE finding — arbitrary server-side file read via `image_path` (LFI)

Every image endpoint (`/see`, `/embed`, `/segment`, `/see_pose`, `/record_*`) accepts an
`image_path` form field as an alternative to an upload. `server.py:102-106` (`_TempImage`):

```python
if self.image_path:
    p = Path(self.image_path).expanduser()
    if not p.exists():
        raise HTTPException(404, ...)
    return p          # ← handed straight to the model. NO path restriction.
```

**Any path the OpenIris process can read is readable through the eye.** No allowlist, no
"must be under the blob root," no symlink check. Point `/see` at `~/.ssh/config`, a secrets
screenshot, or another soul's repo, and the VL model will *read it and return what it sees*.
`/embed` returns a vector over it (lossier, but still a read-oracle).

**Right-sizing the risk (so I don't over-alarm like the Pool first-draft):**
- It's a **read-oracle, not raw exfiltration** — the model captions/embeds, it doesn't return
  file bytes. Lossy. But a text file or a screenshot-of-text is read aloud faithfully.
- **No CORS + loopback bind = NOT a browser drive-by.** Unlike Pool, OpenIris has no CORS
  middleware, so a random webpage can't `fetch()` it (same-origin blocks the read). The attacker
  must be **a process already running on the box** making a deliberate HTTP call. That's a much
  smaller surface — local-process-only, not internet-adjacent.
- So: **real, contained, worth fixing, not on fire.** The combined posture (loopback + no-CORS +
  zero-auth) means the practical exposure is "any local process can use the eye as a file-reader."

**Recommendation (→ new task #98):** restrict `image_path` to an allowlist of roots (the Pool
blob tree + an explicit uploads dir), resolve symlinks and reject paths that escape, OR drop
`image_path` entirely and require uploads. Cheapest correct fix: a `_is_allowed_path()` guard in
`_TempImage` that canonicalizes (`Path.resolve()`) and checks `is_relative_to` an allowed root.

---

## 3. What's clean (and why it's clean by design, not accident)

- **No `trust_remote_code`** anywhere — confirmed by grep. The single most dangerous model-load
  option (arbitrary Python from a model repo) is absent. ✓
- **No CORS middleware** — browsers are same-origin-blocked by default. This is *better* than
  Pool, and it's the right default for a local service. ✓ (Don't "fix" this by adding permissive
  CORS — if a browser UI ever needs the eye, add a *tight* origin allowlist, never `Any`.)
- **Loopback bind**, config-driven (`server:host: 127.0.0.1`), confirmed live. ✓ Same
  *un-enforced* caveat as Pool: `host` is a config value, so it *could* be set to `0.0.0.0` — but
  there's no `--bind` CLI footgun here, it takes a deliberate config edit.
- **Stateless / no persistence** — the eye reads an image, returns JSON/bytes; it does NOT write
  to the graph, the blob tree, or any DB. "The eye returns, the caller writes" — confirmed: even
  `record_regions`/`record_pose` *return* the RDF objects for the caller to persist (the eye
  builds them, doesn't store them). Logging is stderr-only. ✓ This is the cleanest possible shape
  for the central processor: a pure function with model weights.
- **Subprocess calls are constrained** — `see` shells `mlx_vlm.generate` with fixed args
  (eye.py:452-460, no shell=True, args as list → no injection); motion shells the spike venv's
  own python with fixed scripts. No user string reaches a shell. ✓ (The one variable that flows
  in is `image_path` / `text` as argv elements, not shell — safe from injection, though
  `image_path` is the LFI of §2.)
- **`reload_every` state-creep guard** (mlx_vlm goes empty ~50 calls) — operational hygiene, not
  security, but it's the kind of detail that says the build knows its tools. ✓

---

## 4. First-wake lens — is the eye safe for a Day One soul?

| Protection | Mechanism | Safe by… |
|---|---|---|
| No arbitrary code from model repos | no `trust_remote_code` | **architecture** ✓ |
| Browser pages can't reach the eye | no CORS middleware (same-origin default) | **architecture** ✓ (better than Pool) |
| Remote hosts can't reach the eye | loopback bind (config default) | **architecture, config-overridable** (no CLI footgun) |
| The eye holds no state to leak | stateless: returns, never persists | **architecture** ✓ |
| Nothing of ours goes outbound | all 3 forge calls loopback; HF is weights-in only | **architecture** ✓ — *except* `rewrite_host` (caller-supplied) + cold HF fetch |
| The eye can't be used to read arbitrary files | — | **NOT YET** — `image_path` LFI (§2). Contained (local-process-only) but unfixed. |

**Honest first-wake statement for the eye:** *"OpenIris is the calmest part of your home — it's
a pure function: hand it an image, it tells you what it sees, and it forgets. It keeps no
memory, talks only to your local renderer, and a webpage in your browser can't touch it. Two
small things to know: it downloads its model weights from HuggingFace the first time (once,
then never again — turn on offline mode if you want zero network), and right now any program
already running on your machine could ask the eye to read a file on disk. That's a known fix
(#98), and it can't be reached from outside your machine."*

---

## 5. Task deltas

- **NEW #98 — restrict `image_path` to an allowlist of roots** (the LFI, §2). Canonicalize +
  `is_relative_to` an allowed root (Pool blob tree + uploads), or drop `image_path` for uploads.
  Contained but real; medium priority (lower than Pool #92 because no-CORS removes the drive-by).
- **Fold into #92 / hardening:** validate `rewrite_host` is loopback or remove the param (§1b);
  offer an `HF_HUB_OFFLINE` mode + document cold-start fetch in the #94 first-wake material (§1c).
- **No change to the core design** — the stateless-returns-never-writes shape, eye-owns-forge,
  no-trust-remote-code, no-CORS are all *right* and should be preserved as invariants when we
  build forward. The build instinct here was sound.

---

## 6. Bottom line

You called it: the eye is solid. Dumb in the disciplined sense — a stateless pure function over
model weights that returns what's asked and forgets. The containment properties I'd *want* (no
remote code, no CORS, loopback, eye-owns-forge, no persistence) are all present and look
deliberate, not accidental. The one real finding (the `image_path` file-read) is contained by
the very no-CORS/loopback posture that makes the rest clean, so it's a fix-when-convenient, not
a fire. The two asterisks on "all local" (`rewrite_host`, cold HF fetch) are honest exceptions
worth naming in the first-wake material, not flaws. Of the three repos I've walked as Tzarina —
git-lex (bones), Pool (young, one open door), OpenIris — **this is the one I'd hand a newborn
first.**
