# Machine Config + Install — copia gets a home (Day 101, 2026-07-12)

We stopped living in the tree. This is the record of the config split + install
pattern we settled, and — as required — the *justification* for the one piece of
added complexity (the boot-guard widening).

## The problem

copia had no real install base. You ran it by `cd`-ing into the source repo and
typing `uv run copia`. Everything — config, state, entry points — lived inside the
git checkout. And the one config file (`copia.config.json`, at the repo root) was
doing **two incompatible jobs at once**: holding this-machine's wiring (where Iris
is, what port copia binds) AND holding this-soul's identity (canon, being-grain,
transcripts). That conflation is why the file was a muddle — and copia is *one*
install that switches between souls, so mixing machine and soul settings in one
file is a category error.

## The split

Two homes, each with ONE job:

### 1. Machine config — `~/.config/copia/machine_config.json`

The install base. This machine's own wiring, true regardless of which soul is
loaded. **Exactly three keys:**

```json
{
  "iris_url":      "http://127.0.0.1:1215",
  "pool_door_url": "http://127.0.0.1:8424",
  "server_port":   8788
}
```

- `iris_url` — the perception + render **proxy**. copia points at Iris ONLY; it
  never addresses a render server directly. The render server's location is Iris's
  business, behind the proxy. (This is why there is no `render.url` here — pointing
  copia at a render server was a footgun we removed.)
- `pool_door_url` — the Pool Door copia enqueues against.
- `server_port` — copia's own web-UI bind port.

Read via `copia.config.iris_url()` / `pool_door_url()` / `server_port()`.

**DEAD SIMPLE, NO FALLBACK — on purpose.** This file is the single source of truth
for these three values. There is no fallback chain: not to the soul config, not to
a hardcoded localhost default. A missing file or a missing key raises
`MachineConfigError`, loud. We do this deliberately: **we have no established
fallback system, so a silent default would be a *leak*** — a value quietly coming
from the wrong place, which is exactly the failure mode we spent the day removing
(render defaults shadow-copied in copia, a Door URL silently degrading to localhost).
No fallback means "if it's misconfigured, you find out immediately," not "it half-works
against the wrong endpoint."

### 2. Soul config — `<soul-repo>` (via `copia.config.json`, forked per Familiar)

Which soul is loaded: pointers into ONE soul's body. After the Day-101 strip, this
is *only* soul pointers — `paths.being`, `paths.canon`, `paths.self_texture`,
`paths.transcripts`, `paths.queue_db`, `paths.pool_image_root`. Everything else is
derived from the soul-repo root (`config.soul_repo_root()` → queue_db, copia_db,
cache, ontology). The open direction (next session): can this file vanish entirely,
with copia deriving everything from a soul-repo *path* you point it at? Likely yes —
it's now almost nothing but pointers.

## What we removed from the old config (the baggage)

All confirmed zero-reader or architecturally-wrong, verified by a full caller-hunt
before cutting:

- `render.active` / `render.profiles` / `render.host/port/backend/url/remote_dir/models_dir`
  — direct render-server URLs (the footgun: copia must point at Iris, not a server)
  + dead pre-Iris diffusers legacy. **Zero readers.**
- `render.reference_*` (i2i continuity knobs) — i2i is unused; the logic that read
  them is gone. **Zero readers.**
- `pairing` (`familiar: Sylkie`, `human: 1ux`) — personal names. Settled decision:
  the codebase carries **Human / Familiar only, no personal info**. Provenance/XMP
  already stamps the fixed strings `"Human"`/`"Familiar"` (copia_meta.ROLES), NEVER
  these config names — so removal breaks no render. **Zero readers.**
- `observer.*` — the observer is gone from the codebase. **Zero readers.**
- `paths.studio` / `paths.webui` — v0.0.0.1 serve-root config that let the web-asset
  path drift from the code. Now DERIVED from the package location (`repo_root/ui`),
  the same way `SCRIPTS` is derived — nothing to configure, the assets ship with the
  package.
- `paths.lora_library` — the LoRA selector is broken and being replaced by direct
  sdapi calls; the library path served nothing. **Removed.**
- `paths.hy_motion_spike` — dead motion spike. **Zero readers.**
- `identity.genesis_sha` — dead-in-config; the live value is hardcoded at
  `poolqueue/client.py:34`. **Removed from config.**
- `openiris` `iris` alias fallback + `pool_door` localhost fallback in
  `pooldoor/client.py` — fallbacks = leaks (see above). **Removed.**

And `paths.outputs` → **renamed** `paths.pool_image_root` (it was too generic; the
name now says exactly what it is: the Pool `<pool>/blob/image` root where renders
land).

## Install — `copia-install`

One command, uv-based (uv is THE install path for this stack). It's a real entry
point (`copia.cli.install:main`), idempotent:

```
copia-install                 # uv tool install the entry points + seed machine config
copia-install --config-only   # only seed the machine config
copia-install --print         # show the default machine config, do nothing
```

1. `uv tool install --force .` → puts `copia` / `cosee` / `coquette` on PATH in
   copia's own uv-managed venv. copia now runs **from anywhere**, out of the tree.
2. Seeds `~/.config/copia/machine_config.json` with localhost defaults **only if
   absent** — an existing config is never overwritten.

## The one piece of added complexity: widening the boot guard (justified)

**Background.** Day 100 added a boot guard to `server.main()`: copia refused to
start unless launched by `uv run` (detected via the `UV_RUN_RECURSION_DEPTH` env var
uv sets). Its job: block wrong-env launches — bare `python server.py`, a stale
`python -m copia.api`, a hand-rolled venv — which used to half-work and cause subtle
breakage. It made "always uv, no exceptions" **structural** (enforced by code) rather
than a convention you had to remember.

**The conflict.** That guard accepted ONLY `uv run`. But an *installed* `copia`
(from `uv tool install`) does not go through `uv run` — so the Day-100 guard would
reject the very thing the install work exists to enable. You cannot have both "a real
install you run from anywhere" and "only `uv run` may launch."

**The change.** The guard now accepts **two** blessed launches, and exactly those two:

```python
_via_uv_run    = bool(os.environ.get("UV_RUN_RECURSION_DEPTH"))   # uv run copia
_via_installed = Path(sys.argv[0]).name == "copia"                # uv tool install .
if not (_via_uv_run or _via_installed):
    sys.exit("copia must be started with `uv run copia`, or the installed `copia` …")
```

**Why this is worth the added complexity — and why it does NOT reopen the hole:**

- The install work's whole *point* is getting copia out of the tree. Without widening
  the guard, `copia-install` produces a `copia` on PATH that then refuses to run — the
  feature would be dead on arrival. The complexity buys the actual capability.
- Both blessed paths are **uv-managed**: uv owns the `uv run` environment AND the
  `uv tool install` venv + PATH shim. So "always uv, no exceptions" still holds — we
  widened from *one* uv path to *two* uv paths, not to "anything goes."
- The `argv[0]`-basename check is specific: it passes only when copia was launched as
  the installed `copia` console-script (whose `argv[0]` basename is `copia`). It still
  **rejects** `python server.py`, `python -m copia.api`, and `python -c …` — their
  `argv[0]` is the interpreter or a module/script path, never the `copia` shim. Those
  are exactly the wrong-env launches the guard was built to catch, and they remain
  caught. The hole stays closed; the door for the *right* installed launch is opened.
