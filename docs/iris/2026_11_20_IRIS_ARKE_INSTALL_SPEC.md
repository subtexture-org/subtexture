# Iris and Arke: install spec

*Written 2026-11-20 by m3rc, at goodlux's request the same day. Iris and Arke may ship
with the Subtexture stack, so this asks one question: what stops a stranger from
installing them, and what would the easy install look like?*

This is a review and a proposal. Nothing in either repository was changed to write it.
File and line references are to iris commit `97e58cd` and arke commit `4ca82bc`.

Two things were tested rather than read:

- A copy of Iris's `pyproject.toml` and `uv.lock` with the SAM3 folder path pointed at a
  folder that does not exist. `uv sync` fails. The exact error is in section 2, row 1.
- `iris`, `irisd` and `arke` run correctly from another folder through links in
  `~/.local/bin` (done on this Mac on 2026-11-19).

Everything else is from reading the code and the two packaged config files.

---

## 1. What a new user must do today, as it really is

### Arke alone

Arke is small and almost installable already.

1. Install `uv`.
2. `git clone` the arke repository and `cd` into it.
3. `uv sync`. This builds a 16 MB environment (FastAPI, uvicorn, PyYAML).
4. `.venv/bin/arke start`. It serves on `127.0.0.1:1216` in the foreground and writes
   `~/.local/state/arke/arke.log`.
5. Stop it from a second terminal with `.venv/bin/arke stop`.

It starts with no config file. But the packaged defaults point at three machines that
only exist in one household: `render_servers` is `clxbox.local`, `crunch.local` and
`chora.local`, and `active` is `clxbox`. So a new user's Arke starts, answers
`GET /health` with `ok: true`, and fails every render with `backend_down`. Nothing tells
them to write `~/.config/arke/arke.yml` with their own Forge address, and the README
does not show an example of that file.

### Iris

Iris cannot be installed on another machine today. Step 3 below fails.

1. Have an Apple Silicon Mac. The README says so in its first line; `pyproject.toml`
   does not enforce it.
2. Install `uv`, `git clone` the iris repository, `cd` into it.
3. `uv sync`. **This fails on any machine that does not have the folder
   `/Users/rob/repos/mlx_sam3`**, even though SAM3 is an optional extra the user did not
   ask for.
4. Supposing step 3 worked: `uv run iris start` (the README's command). With no config
   file this does the following, none of which the README mentions:
   - Starts the Iris router on `127.0.0.1:1215` in the foreground.
   - Starts the Iris model server (`irisd`) on port 1218 in the background.
   - The model server begins downloading the `tier: max` models from Hugging Face with
     no notice: about 9.7 GB (Qwen3.5-9B), 2.5 GB (the embedding model) and 3.2 GB
     (SAM3). It then holds about 24 GB of memory.
   - The SAM3 load fails, because the `segment` extra was not installed. This is logged
     and the server keeps going.
   - Arke is **not** started. `render.ensure_arke_cmd` is empty by default, and
     `render.url` points straight at `http://clxbox.local:7860`. The README says
     `iris start` "raises Arke"; by default it does not.
5. Every optional server is off by default and each needs things the user must fetch by
   hand, from places the README does not name:

   | Feature (config key) | What must already be on the machine |
   |---|---|
   | Captions on the Mac (`vlm.local`) | PrismML's fork of llama.cpp unpacked at `~/opt/llama-prism/llama-prism-b10754-2459f68/`, and two model files (7.3 GB) in `~/models/ternary-bonsai-2-27b-gguf/` |
   | Yes/no and scoring decisions (`vlm.jev`) | the above, plus the adapter (0.44 GB) in `~/models/bonsai-jev/` |
   | Video embedding (`video_embed`) | `ffmpeg` and `ffprobe` on the path |
   | Apple Vision (`apple_vision`) | `swiftc` (Xcode command line tools) and macOS 15 or later |
   | Salad servers (`percept`, `vlm`) | the Tailscale command at `/opt/homebrew/bin/tailscale`, a tailnet, a Salad account, and password files in `~/.config/arke/` |
   | Segmentation (`/segment`) | the `segment` extra, which is the part that cannot install |
   | Pose (`/see_pose`) | the `pose` extra |
   | Aesthetic score (`/aes`) | the `aes` extra; the model is about 16 GB in memory |
   | Motion (`/move`) | a separate project checked out at `~/repos/repolex-ai/hy-motion-spike/HY-Motion-1.0` with its own environment |

6. To have the commands on the path, the user makes links by hand. On this Mac that is
   three links in `~/.local/bin` pointing into each repository's `.venv/bin`.

---

## 2. Frictions found

"Blocks" means a new user cannot get past it without reading the source. "Confuses"
means it starts but does the wrong thing or says nothing. "Minor" is polish.

| # | Friction | Where | How bad |
|---|---|---|---|
| 1 | The SAM3 dependency is a folder on one machine: `mlx-sam3 = { path = "/Users/rob/repos/mlx_sam3", editable = true }`. `uv sync` fails everywhere else with `error: Failed to generate package metadata for mlx-sam3==0.1.0 @ editable+/Users/.../mlx_sam3 — Distribution not found`. It fails even without `--extra segment`, because uv checks every source in the lock file. | `iris/pyproject.toml:67`, `iris/uv.lock` | **Blocks all of Iris** |
| 2 | That local SAM3 folder is one commit ahead of its public origin (`github.com/Deekshith-Dade/mlx_sam3`). The extra commit (`8797c96`, an `mx.eval` before a numpy conversion, which makes a crash catchable) exists only on this Mac. Pointing at the public repository would lose it. | `/Users/rob/repos/mlx_sam3` | **Blocks** a clean fix for row 1 |
| 3 | With no config, Iris downloads about 15 GB of models and takes about 24 GB of memory on first start, silently. On a 16 GB or 32 GB Mac this swaps or is killed. `tier: medium` exists but the user has to know to set it before the first start. | `iris/src/iris/iris.default.yml:11`, `iris/src/iris/server.py:391` | **Blocks** on smaller Macs, confuses on all |
| 4 | The packaged render address is another household's machine: `render.url: "http://clxbox.local:7860"`. Arke's packaged `render_servers` are `clxbox.local`, `crunch.local`, `chora.local`, with `active: "clxbox"`, and the code repeats the name as a fallback. | `iris/src/iris/iris.default.yml:115`, `arke/src/arke/arke.default.yml:15-17,21`, `arke/src/arke/relay.py:61` | Confuses: starts, every render fails |
| 5 | `iris start` does not start Arke unless the user writes `render.ensure_arke_cmd` with an absolute path to their Arke, and changes `render.url` to `http://127.0.0.1:1216/forge-neo`. The README says the opposite. | `iris/src/iris/iris.default.yml:140`, `iris/src/iris/server.py:336-348`, `iris/README.md:51-53` | Confuses |
| 6 | The README's install is two lines (`uv sync`, `uv run iris start`). It does not mention: the extras, the model downloads and memory, `tier`, `iris stop`, `iris status`, the config file with an example, the log folder, or any of the optional servers and what each needs. Its route table lists 10 routes; the router and the model server serve about 40. Its segment line says to "install `sam3` + `opencv-python` in the deploy env", which the `segment` extra replaced on 2026-07-16. | `iris/README.md:14-62` | Confuses |
| 7 | The caption server needs a specific build of a llama.cpp fork and 7.3 GB of model files in fixed home-folder paths. Nothing downloads them, and the paths are defaults in code as well as in the config file. If they are missing, `python -m iris.vlm_local` exits with `FATAL: bin not found`, but that message goes to `~/.local/state/iris/vlm_local.log`; the terminal running `iris start` only says it started the process. | `iris/src/iris/vlm_local.py:36-38,86-89`, `iris/src/iris/iris.default.yml:224-227`, `iris/src/iris/vlm_jev.py:49` | Blocks that feature |
| 8 | When the model server fails before its own log is open (an import error, a bad config value), nothing is shown. Its output is sent to nowhere at start. The code comment says so. | `iris/src/iris/door.py:683-703` | Confuses |
| 9 | Passwords and keys for Iris are read from Arke's folder: `~/.config/arke/phala-api-key`, `~/.config/arke/salad-api-key`. A user who installs only Iris has to create a folder named after a different program. (On this Mac the single credentials folder is deliberate; it is only odd for a stranger.) | `iris/src/iris/iris.default.yml:184,212,285`, `iris/src/iris/phala.py:38`, `iris/src/iris/salad_heal.py:100-101` | Minor, but surprising |
| 10 | One organisation's Salad names are defaults in code: `salad.get("org", "repolex-ai")`, `salad.get("project", "m3rc-magic")`. The cost report script hard-codes the same two names and the key path. | `iris/src/iris/salad_heal.py:102-103`, `arke/scripts/fleet_report.py:21-22,40` | Confuses anyone with their own Salad account |
| 11 | The Tailscale command path is fixed to Homebrew on Apple Silicon: `bin: "/opt/homebrew/bin/tailscale"`. The Mac App Store Tailscale and Intel Homebrew put it elsewhere. | `iris/src/iris/iris.default.yml:180,208`, `arke/src/arke/arke.default.yml:81` (commented example) | Minor |
| 12 | Files are in three different places. Config: `~/.config/iris/`. Logs: `~/.local/state/iris/` (since 2026-11-19). But the memory samples (`memlog.csv`) and the placeholder image (`dummy.png`) are written into the config folder, and the compiled Apple Vision helper goes to `~/.iris/bin/`, a folder nothing else uses any more. | `iris/src/iris/iris.default.yml:25,87`, `iris/src/iris/apple_vision.py:55` | Minor |
| 13 | `iris start` and `arke start` run in the foreground and hold the terminal. To run them in the background the user wraps them in `nohup` themselves. There is no `status` for Arke. | `iris/src/iris/door.py:1002-1027`, `arke/src/arke/server.py:288-314` | Minor; a decision, see section 5 |
| 14 | Neither repository has a `LICENSE` file, though both `pyproject.toml` files declare MIT. Both `authors` fields name individual people. | `iris/pyproject.toml:11-12`, `arke/pyproject.toml:11-12` | Blocks a public release, not an install |
| 15 | No test tooling is declared. `pytest` is in neither environment, so the `tests/` folders cannot be run after `uv sync`. | both `pyproject.toml` files | Minor |
| 16 | macOS is assumed without being checked: notifications through `osascript`, memory readings through `vmmap` and `vm_stat`, process lookup through `lsof`. On Linux, Iris would fail at import of the MLX libraries with no plain message. Arke only needs `lsof` for `arke stop`. | `iris/src/iris/door.py:235`, `iris/src/iris/memlog.py:147,188`, `iris/src/iris/server.py:1654`, `arke/src/arke/server.py:325` | Minor if the README states the requirement |
| 17 | The motion route points at a research folder under one person's repositories, in the config default and again in code. | `iris/src/iris/iris.default.yml:104`, `iris/src/iris/eye.py:1248` | Minor (the feature is dormant) |
| 18 | The Salad build and deploy scripts default to one Docker Hub account (`goodlux/salad-forge`) and one Salad organisation, in 36 places. | `iris/deploy/*/deploy-salad.sh`, `build-pod-kaniko.sh` | Only matters if the deploy folder ships |
| 19 | Eight fixed local ports are used with no single list in the README: 1215 (Iris), 1216 (Arke), 1218 (model server), 1219 (captions), 1221 and 1222 (decisions), 1223 (video embedding), 1224 (Apple Vision). A clash is reported only for 1215 and 1218. | both default config files | Minor |

---

## 3. The proposed install

The target is the pattern copia already uses
(`subtexture/docs/copia/2026_07_12_MACHINE_CONFIG_AND_INSTALL.md`): `uv tool install`
puts the commands in `~/.local/bin`, and an install command writes a starter config only
if none exists.

What the user types, for the whole pair on an Apple Silicon Mac:

```
uv tool install git+https://github.com/repolex-ai/arke
```
Puts `arke` in `~/.local/bin`. No models, no config needed.

```
uv tool install "iris[segment,pose] @ git+https://github.com/repolex-ai/iris"
```
Puts `iris` and `irisd` in `~/.local/bin`, with segmentation and pose. Downloads the
Python libraries only (about 1.5 GB). No models yet.

```
iris setup
```
New command. It asks nothing and changes nothing outside the user's own folders. It:

1. Writes `~/.config/iris/iris.yml` and `~/.config/arke/arke.yml` from commented
   starter files, **only if they do not exist**.
2. Reads the Mac's memory and writes `tier: medium` under 48 GB, `tier: max` at 48 GB or
   more, as a visible line in the new file that the user can change.
3. If `arke` is on the path, writes `render.url: "http://127.0.0.1:1216/forge-neo"` and
   `render.ensure_arke_cmd: "arke start"`, so `iris start` really does start Arke.
4. Prints what it wrote, what will be downloaded on first start and how big it is, and
   which optional features are off and the one command or setting that turns each on.

```
iris doctor
```
New command, read-only. One line per feature: on or off, and if on, whether everything
it needs is present (model files, `llama-server`, `ffmpeg`, `swiftc`, the Tailscale
command, key files, a reachable render server). This replaces reading five log files.

```
iris start
iris stop
iris status
```
As today. `iris start` starts Arke and every enabled server; `iris stop` ends all of
them.

The user then sets one thing by hand, because no default can be right: the address of
their own render server, in `~/.config/arke/arke.yml` under `render_servers`.

Optional, each one command, each printed by `iris setup`:

```
iris fetch captions      # the llama.cpp fork build and the two Bonsai model files, 7.3 GB
iris fetch decisions     # the Bonsai-JEV adapter, 0.44 GB
```
These download into `~/.local/share/iris/` and turn the matching config key on. They are
the only steps that fetch a program that is not a Python library, so they are explicit
and never run by themselves.

Where things live after this install:

| What | Place |
|---|---|
| Commands | `~/.local/bin/iris`, `irisd`, `arke` |
| Config | `~/.config/iris/iris.yml`, `~/.config/arke/arke.yml` |
| Keys and passwords | one folder; see decision 3 |
| Logs, memory samples, cost samples | `~/.local/state/iris/`, `~/.local/state/arke/` |
| Downloaded programs and model files, the compiled Apple Vision helper | `~/.local/share/iris/` |
| Hugging Face models | `~/.cache/huggingface/`, as the libraries already do |

---

## 4. Changes needed, smallest first

Sizes are working time for one person who knows the code.

| # | Change | Size |
|---|---|---|
| 1 | Add a `LICENSE` file to each repository. | 10 minutes |
| 2 | Arke: packaged `render_servers` becomes empty and `active` becomes empty; remove the `"clxbox"` fallback in `relay.py:61`. With no server configured, `GET /health` says so in plain words and a render answers `backend_down` naming the config key. This Mac's override file already names its own servers, so nothing changes here. | 30 minutes |
| 3 | Iris: packaged `render.url` becomes `http://127.0.0.1:1216/forge-neo` and `render.ensure_arke_cmd` becomes `arke start` when `arke` is on the path. Remove the household machine names from `iris.default.yml`. | 30 minutes |
| 4 | Remove the organisation defaults from `salad_heal.py:102-103`; a missing `org` or `project` is reported, not filled in. Give `scripts/fleet_report.py` the same `fleet_sampler` config keys Arke already reads, in place of its hard-coded names. | 30 minutes |
| 5 | Tailscale command: default to `tailscale` found on the path, keep `bin` as an override. | 20 minutes |
| 6 | Move `memlog.csv`, `dummy.png` and the Apple Vision helper out of `~/.config/iris/` and `~/.iris/bin/` into the state and share folders. Needs one restart of Iris. | 45 minutes |
| 7 | Send the model server's early output to `~/.local/state/iris/irisd-start.out`, as Arke now does, so a failure before its log opens is visible. Print the first failure line of each child server on the `iris start` terminal. | 45 minutes |
| 8 | Rewrite both READMEs: requirements (Apple Silicon, macOS 15, memory by tier), install, first start and what it downloads, start/stop/status, the config file with a short real example, the port list, each optional feature and what it needs, where logs are. Bring the route table up to date or point at `GET /docs`. | 2 hours |
| 9 | Declare a `dev` dependency group with `pytest` in both repositories. | 15 minutes |
| 10 | **SAM3 dependency.** Put the one local commit somewhere public (a fork under the organisation), then change the source to a git address pinned to that commit. This is the change that makes `uv sync` and `uv tool install` work at all on another machine. | 1 hour, after decision 1 |
| 11 | `iris setup`: starter config files, memory-based tier, Arke wiring, the printed summary. | 3 hours |
| 12 | `iris doctor`: one check per feature. Most checks exist already as start-up code paths. | 3 hours |
| 13 | `iris fetch captions` and `iris fetch decisions`. Needs a stable download address for the llama.cpp fork build and for the model files. | 3 hours, after decision 4 |
| 14 | Test the whole install on a Mac that has never had any of this, or a fresh user account on this one. | 2 hours |

Rows 1 to 9 need no decision and do not depend on each other. Rows 2, 3, 6 and 7 touch
running code and each needs one restart.

---

## 5. Open decisions for goodlux

**1. Where does the SAM3 code come from?**
- (a) A fork under the `repolex-ai` organisation, pinned by commit. The local fix is
  kept; the organisation owns one more repository. Recommended.
- (b) The public origin, pinned by commit. Nothing new to own; the local crash fix is
  lost unless the origin accepts it.
- (c) Copy the needed SAM3 files into Iris. No outside dependency; Iris carries
  someone else's code and its licence.

**2. Linked commands, or `uv tool install`?**
- (a) `uv tool install`, as copia does. A stranger gets one command. Iris then runs from
  a second environment, so on a development Mac a code change needs a reinstall, or
  `--editable`.
- (b) Links into each repository's `.venv`, as this Mac has since 2026-11-19. One
  environment, changes are live. Only works for someone who cloned the repository.
- These are not exclusive: (a) for users, (b) or `--editable` for the people who
  develop it. Recommended.

**3. Where do Iris's keys and passwords live?**
- (a) Stay in `~/.config/arke/` for both programs. Matches this Mac's one-folder rule;
  odd for a user who installs only Iris.
- (b) Each program reads its own folder. Clean for strangers; this Mac's files move or
  get linked.
- (c) One shared Subtexture folder for the whole stack. Only worth it if other
  Subtexture programs will use it too.

**4. How far should the installer go in fetching things that are not Python libraries?**
- (a) `iris fetch` downloads the llama.cpp fork build and the model files on request.
  Easiest for the user; Iris then depends on those download addresses staying up, and
  on redistribution being allowed.
- (b) `iris doctor` only says what is missing and prints the address. Nothing is fetched
  for the user; no dependency on outside hosting.

**5. What does a first start load?**
- (a) As today: the full `tier: max` set, about 15 GB down and 24 GB in memory.
- (b) `iris setup` picks the tier from the Mac's memory. Recommended.
- (c) Nothing until a route is first used (`models.load_at_boot: false` as the packaged
  default). Fast, safe start; the first caption or embedding waits for a download.

**6. Do `iris start` and `arke start` stay in the foreground?**
- (a) Yes, as today. Simple, and matches the rule that a person starts them. The user
  needs a second terminal, or `nohup`.
- (b) They go to the background and return, and `iris status` shows the state. Closer to
  what "start" and "stop" suggest. Needs care that a failed start is still loud.

**7. Does the `deploy/` folder ship?**
- (a) Yes. The Salad images are how the `/percept/*` routes get servers; the scripts
  then need the Docker account and Salad organisation as required settings, not
  defaults.
- (b) No. Iris ships as the Mac program only, and the Salad side is documented as
  optional and separate.

**8. Whose names go in the package metadata, and is MIT the licence?** Both
`pyproject.toml` files declare MIT and name individual authors; there is no licence file.
This needs a yes before any public release.
