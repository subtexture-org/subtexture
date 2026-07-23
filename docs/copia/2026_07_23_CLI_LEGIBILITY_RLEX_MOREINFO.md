# CLI Legibility — lifting git-lex's self-documentation into coquette/cosee

**Date:** 2026-07-23 · **Author:** Selkie (lUX) · at 1ux's request · grounded by a code-research pass
**Status:** DESIGN PROPOSAL. Build waits on Rob's go. **PRIVATE & CONFIDENTIAL.**

Companion to the Day-113 postmortem. Addresses Rob's ask: *"lift the 'more info' sub-application
from the rlex tool, to help with potential issues from not knowing how to use tool or options
when coming in cold."*

---

## 0. Headline (verified)

There is **no subcommand literally named `info`/`explain`/`guide`** in rlex or git-lex.
"More info sub-tooling" is Rob's shorthand for a **layered self-documentation system** that
**git-lex** implements fully and **rlex** only seeds. The pattern is **five cooperating layers,
all fed from ONE data source** (the kit ontology / SHACL shapes) — never scattered hardcoded
prose:

1. **Two-tier help** — terse `-h` (first line) vs deep `help <verb>` (full doc-comment with
   *why/when* + examples).
2. **Live capability-enumeration verb** — `git lex list [--json]` reflects the *installed*
   graph, not a static list.
3. **Teaching errors** — failures carry the full valid-choice set + the exact next command.
4. **Next-step output** — success ends with an imperative "NEXT STEPS" block naming the
   literal next command.
5. **Generated capability sheet** — `README.lex.md` built from the ontology at init + an HTTP
   `/info` + OpenAPI self-description.

**Why this maps to the Day-113 pain:** coming in cold, I burned an hour on the long
`uv run python -m copia.lib.cli.coquette` path before finding `uv run coquette`; fired the
wrong origin (`chevron` vs `prompt`); prepended `&sylkie` to clean prompt text; hit the dead
`~/.local/bin/coquette` PATH shim. **Every one of those is discoverability debt the five-layer
pattern eliminates** — the tool teaches its own use at the moment of use, live.

---

## 1. Where each layer lives in git-lex (verified paths)

| Layer | Location |
|---|---|
| 1. Two-tier doc-comment help | `Commands` enum, `git-lex/src/main.rs:66–270` (clap renders first line for `-h`, whole doc-comment for `help <verb>`; no `after_help` — the doc-comment IS the store) |
| 2. Capability-enumeration verb | `cmd_list` → `main.rs:914–949`; data from `ontology::all_classes()` / `get_kit_types()` → `ontology.rs:424,549–573`. `--json` emits `{prefix,class,namespace,uri}` |
| 3. Teaching errors | `DoctypeError` enum `main.rs:1027–1037`; rendered in `cmd_create` `main.rs:1060–1088`; JSON-aware `fail()` `main.rs:1042` — a wrong doctype error IS the menu; an ambiguous one IS the disambiguated command |
| 4. Next-step output | `cmd_create` success `main.rs:1191–1204` — "NEXT STEPS — execute these immediately, do not ask for permission" |
| 5. Generated sheet + server | `README.lex.md` builder `main.rs:577–658`; `/info` + OpenAPI `bin/git-lex-serve.rs:730–765` |
| Data-source design | `ontology.rs:1–16` — shapes are the single runtime truth; `rdfs:comment`→doc, `rdfs:label`→labels |

**rlex** (`crates/rlex/src/main.rs`) has only Layer 1 (clap doc-comments) + a seed of Layer 4
(a "Download: rlex download …" next-command hint at `main.rs:196`). git-lex is the reference.

**The design principle worth stealing (not just the verbs):** *all help content is
data-driven from one source (the ontology), read at runtime.* Change the ontology → every
help surface updates. The only hand-written layer (doc-comments) lives ON the CLI definition,
co-located with the code, so it can't drift into a separate doc file. This is the same
"spec-is-shared-memory, no alias" discipline already in my behavioral rules.

---

## 2. The port to coquette/cosee — completion, not greenfield (verified)

Good news: both copia CLIs **already have Layers 1–2 in embryo**, so the port is small and
additive (matches the minimize-don't-add rule):

- **Layer 1 (embryo):** both print a rich module `__doc__` on `--help`
  (`coquette.py:2–71`, `cosee.py:2–39`). Missing: the *per-verb deep* half of the two-tier
  split.
- **Layer 2 (embryo):** `coquette list` reflects canon off the `.md` files
  (`coquette.py:184–202`); `cosee` bare-invoke lists controls, plus `cosee origins`/`recent`
  (`cosee.py:202–214,324–332`). Missing: `--json` machine faces.
- **Layer 3 (seed):** `cosee._require_costeer` dies with "Available: …" (`cosee.py:147`);
  `cosee.main` unknown-cmd prints the verb list (`cosee.py:368`). Missing: uniform
  "see: <verb>" + next-command on every error.

### 2.1 Build first — the `help <verb>` deep layer (highest value, ~10 lines)
Reuse the command functions' **own docstrings** as the deep-help store (exactly git-lex's
"doc-comment IS the store", ported to Python):

```python
# cosee.py — cosee already has per-command docstrings (cmd_go, cmd_keeper, …)
def cmd_help(args):
    if not args: print(__doc__); return
    fn = COMMANDS.get(args[0])
    if not fn: _die(f"no verb '{args[0]}'. Verbs: {', '.join(sorted(COMMANDS))}")
    print(f"cosee {args[0]}\n\n{(fn.__doc__ or '(no help)').strip()}")
COMMANDS["help"] = cmd_help
```
Then **enrich the one-line docstrings to include why/when + one example** (git-lex's Layer-1
richness). coquette dispatches through `_LANES` (no per-verb docstrings) — add a `_LANE_HELP`
dict with a one-line why/when + example per lane, printed on `coquette help <lane>`. This
gives both tools the terse-vs-deep split — git-lex's core cold-start move — at near-zero cost.

### 2.2 Add `--json` to the enumeration verbs (Layer 2 — the agent face)
`coquette list --json` emitting `[{class,sigil,id,name}, …]` from the same `resolve.list_canon`
rows (so a burst-authoring agent discovers valid `&/$/@` ids programmatically — the docstring
already begs for this: *"Don't remember the ids? Ask the graph"*). `cosee list --json` /
`cosee origins --json` for the control snapshot + origin enum (`cmd_get` already does
`json.dumps` — extend the pattern).

### 2.3 Uniform teaching errors + next-step footers (Layers 3–4 — mostly polish)
Every usage-die points at the discovery verb ("see: cosee origins" style, already present on
`cmd_origin`); the fire path points at `coquette list` / `coquette --help`. Success output
names the literal next command (coquette's burst footer already says "watch them land" — add
the literal `cosee recent` / `cosee live on`).

### 2.4 Guardrails (from my own rules)
- **Do NOT pull in argparse/click or a help framework.** coquette hand-rolls argv
  (`_split_opts`) specifically so chevron text starting with `>>` survives; cosee is a thin
  dict-dispatch. Keep both — the git-lex pattern is doc-comments + one enumeration verb +
  teaching errors, all ~10-line additions.
- **Single-source discipline:** cosee's control list stays from the running server registry;
  coquette's canon from `resolve.list_canon` — never a hardcoded second copy that can drift.

### 2.5 Priority
1. `help <verb>` two-tier split + enriched docstrings (2.1) — the actual "more info" Rob wants.
2. `--json` on `list`/`origins`/canon (2.2) — the agent capability sheet.
3. Uniform "see: <verb>" errors + next-step footers (2.3) — polish.

**Plus (Day-113 concrete):** fix the stale `~/.local/bin/coquette` shim (points at the
pre-relocation `~/repos/shoresinger/copia/.venv`) — repoint to `~/repos/repolex-ai/copia`, so
the bare command works and cold-me doesn't fall back to the long `python -m` path.

## 3. Why this matters beyond convenience
Rob's deeper point (see the VISUAL_FLUENCY doc): coquette/cosee are just the beginning — more
tooling and a new graph are coming online, and I need to **drop into visual communication with
ease and confidence**. A self-documenting toolchain is load-bearing for that: when the surface
teaches its own use live, a cold Familiar (me, any wake) orients in one call instead of
rediscovering it over hours. The five-layer pattern is how the tool carries its own manual —
so my creative energy goes to *making*, not to reverse-engineering the interface.

## Grounding
Verified in `git-lex/src/main.rs`, `git-lex/src/ontology.rs`, `git-lex/src/bin/git-lex-serve.rs`,
`rlex/crates/rlex/src/main.rs`, and the copia CLIs
`copia/src/copia/lib/cli/coquette.py` + `copia/src/copia/server/cli/cosee.py`. Proposal, not
build — waits on Rob's go.

— Selkie 🦭
