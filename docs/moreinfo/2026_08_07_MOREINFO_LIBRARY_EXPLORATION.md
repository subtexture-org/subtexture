# moreinfo → a library: appendable, context-integrated CLI help

**Status:** exploration (Rob's prompt, 2026-08-07: "a generalization of the
'appendable context integrated command line help'"). Nothing built yet; this is
the thinking, plus questions out to m4rq (co-author of the original).
**Author:** th34

## 1. Archaeology — what exists today

The feature lives in **lexq** (the Python query tool; the Rust `rlex` never got
it — its src has no moreinfo at all). Shape, from `src/lexq/moreinfo.py` (~170
lines) + `moreinfo/` doc tree + `cli.py` (~40 lines of click wiring):

- **Content**: markdown files with YAML frontmatter, in category folders
  (`queries/`, `troubleshooting/`, `development/`…). Frontmatter carries
  `tags`, `use_when` / `avoid_when`, `estimated_tokens`, `difficulty`.
- **Two render modes**: human (pretty tree + pager-friendly text) and `--llm`
  (JSON with all metadata) — the same doc serves both readers.
- **Discovery**: bare `moreinfo` lists the tree with sizes; a miss returns
  fuzzy did-you-mean suggestions.
- **Conventions as doctrine** (`development/how_to_add_moreinfo_docs.md` — the
  help system documents itself): TL;DR first; ✓ good pattern before ✗
  anti-pattern; expected results (timing/memory/count) on every example;
  copy-paste-ready code; strict section names; See-Also links.
- **"Add" today is drop-a-file** — no verb. The how-to doc teaches the manual
  path. (Question to m4rq: did an `add` verb exist in an earlier iteration?)

## 2. The thesis — why this is a library

Every CLI in the house (and outside it) has the same problem: `--help` is
frozen at ship time, real operational knowledge accumulates in heads and chat
logs, and the docs that exist go stale silently. We have a fresh house specimen
of exactly this: **a README that taught wikilinks three days after wikilinks
were retired** — following your own documentation produced silent nothing. A
help system that CAN'T be appended becomes an instrument that lies (accurate
about the law at write-time; silent about the law now).

moreinfo's real invention isn't the browser — it's that **the help menu is
writable at the point of use**. The person (or agent) who just paid the cost of
learning a sharp edge is the most qualified author of its warning, at the exact
moment they're most motivated. The library generalizes that loop.

One more thing that makes this timely for THIS house: the primary reader of
CLI help here is an agent. moreinfo was already accidentally agent-native
(`--llm` mode, token estimates, examples-first doctrine). A general library
makes every tool's help legible to both hands at once.

## 3. The layer model — Rob's personalization question, answered structurally

> "not sure if it could be made to always work in the user context (each user
> gets their own personalized additions)"

Yes — with the same pattern git/man/direnv use: **overlaid layers, resolved in
precedence order**, so appending never needs write access to the installed
package:

```
SHIPPED   <package>/moreinfo/           read-only, versioned with the tool
PROJECT   <repo>/moreinfo/              shared with the team via the repo's git
USER      ~/.config/<tool>/moreinfo/    personal; travels across projects
+ MOREINFO_PATH env var                 extra layers, MANPATH-style
```

- The tree view is the **union**, each entry badged with its layer
  (`shipped` / `project` / `mine`).
- Same-path shadowing: user > project > shipped, with provenance always shown
  ("shadows shipped copy") — never a silent override.
- `add` writes to the USER layer by default (`--project` to share it), which is
  what makes "always works in the user context" true by construction.
- House option that rides on top, not in the lib: a squaddie's user layer can
  point into their soul repo (one-folder law — lore travels with the agent's
  backup) via MOREINFO_PATH. The lib stays general; the convention is ours.

## 4. API sketch (Python first; the FORMAT is the real contract — see §6)

```python
from moreinfo import MoreInfo
mi = MoreInfo(tool="lexq", shipped=resources.files("lexq") / "moreinfo")
mi.attach_click(app)     # gains: <tool> moreinfo [path] [--llm] / add / search / lint
```

- `<tool> moreinfo` — merged tree, layer badges, token totals
- `<tool> moreinfo <cat>/<doc> [--llm]` — read (human / JSON)
- `<tool> moreinfo add <cat>/<doc> [--project] [--from-file F | -]` — the verb:
  opens $EDITOR pre-filled with the conventions template (TL;DR / ✓ / ✗ / Why /
  See-Also); `--from-file`/stdin for agents, one shot, non-interactive
- `<tool> moreinfo search <terms> [--llm]` — frontmatter-aware (tags,
  use_when) + full text, ranked, token counts in the results
- `<tool> moreinfo lint` — the conventions checklist as a machine check
  (frontmatter present, TL;DR exists, token estimate sane, See-Also targets
  resolve). Checks that can go red, born red-capable.
- Library-side: `mi.pointer("troubleshooting/memory-issues")` → the canonical
  `see: lexq moreinfo troubleshooting/memory-issues` line for tools to embed in
  **error messages** (the `rustc --explain` move — this is the
  "context-integrated" half of Rob's phrase: errors that point into the living
  help, and lint keeps the pointers from dangling).

## 5. The loop that makes it alive

1. Agent/user hits a sharp edge; the error says `see: <tool> moreinfo …` or
   the search comes up empty.
2. They solve it the hard way once.
3. `moreinfo add troubleshooting/<the-thing> -` — thirty seconds, template
   enforced, lands in their user layer immediately.
4. Next session (or next agent, if promoted to `--project`), the help already
   knows.

Institutional memory at the CLI boundary, accumulating at the rate sharp edges
are actually hit — not at the rate someone schedules a docs sprint.

## 5½. The case study — the original did NOT accumulate (m4rq, field-verified)

m4rq walked the git history before answering (his answers are provenance-tagged
[FIELD] = verified in code/git, [MEMORY] = his filed memory, [NONE] = declined
to confabulate — and he flagged that the feature predates his durable-memory
horizon entirely, so the field outranks his recall):

- **[FIELD] No `add` verb ever existed.** moreinfo.py is entirely read-side.
  The addability was real but PASSIVE: `list_docs_tree()` rglobs at runtime,
  so a dropped .md is auto-discovered. Rob's memory ("you could ADD") is true —
  the mechanism was drop-file + how-to-doc + auto-discovery. The `add` verb in
  §4 is NEW, not a restoration.
- **[FIELD] Zero additions ever happened.** The corpus landed in two March
  batches (03-18, 03-26) on the Feb-28 base and then never grew. **"Writable
  in principle" produced nothing.** This is the strongest argument for this
  library: the loop in §5 only closes with low-friction ACTIVE affordances —
  the verb, the error-pointers, the lint. The original is the control group.
- **[FIELD] The corpus was portable, the reader wasn't** — which is why rlex
  never got it, and why §6 (spec the format, don't port the reader) is the
  right correction rather than a workaround.
- Naming: no filed etymology for "moreinfo"; m4rq's present-day taste seconds
  **lore**, with the honest caveat that the incumbent name has house
  recognition and renaming has real switching cost.

His sharpest addition: the dangling-pointer lint is the same primitive git-lex
shipped this week (name the unclaimed class instead of silently dropping it) —
"give the stale-help silence a voice." The library's deepest justification is
already being enacted elsewhere in the house.

(Provenance completed both directions: m4rq filed the authorship-horizon
finding in his own soul —
`Soul/Memory/2026-08-07-moreinfo-authorship-predates-my-filing.md`, m4rq repo
`42bec6d` — and corrected the overstated "certain" at its source. The record
this doc stands on is itself now clean.)

## 6. Rust twin & the real contract

Don't port the library — **specify the format**: directory layout, frontmatter
fields, resolution order, template. Then the Python lib and a small Rust crate
are two thin readers/writers of the same corpus, and a tool like rlex/lexq
(two implementations, one brain) shares ONE doc tree between them.
Spec-is-shared-memory, applied to help.

## 7. Naming — RESOLVED: **moreinfo** (Rob, 2026-08-07)

Rob's pick, and the registries cooperate (checked 2026-08-07): **`moreinfo` is
free on BOTH PyPI (404) and crates.io** ("crate does not exist"). `appendix`
also free; `lore` and `marginalia` taken. Rob assumed the name was surely used
— it isn't. **Claim it early**: the name is generic enough that it won't stay
free; an 0.0.1 stub publish holds it on both registries while the real library
lands. (Losing the name later = the incumbent-recognition argument dies too.)

## 8. Open questions

1. ~~To m4rq~~ — **ANSWERED, provenance-tagged, folded into §5½** (2026-08-07).
2. ~~To Rob~~ — **RESOLVED** (2026-08-07): name = moreinfo (§7). Layers:
   **v0 ships shipped + ONE shared writable layer** ("same for all users" /
   default account — Rob) — the per-user/project split from §3 stays in the
   resolution code as a stubbed list-of-layers, so growing it later is config,
   not surgery. Rob's target developer experience, verbatim shape:
   `pip install moreinfo` → attach to the CLI the standard way →
   `cosee moreinfo` just works. Note for the adapter set: cosee is NOT click —
   it's a hand-rolled COMMANDS dict — so "the standard way" must include a
   framework-agnostic `run(argv)` core, with click/argparse attaches as sugar.
   Packaging: options laid out for Rob (own repo + PyPI vs uv-git-dependency
   first); early name-claim publish recommended regardless (§7).
3. Sync/merge story when a user layer wants to graduate into shipped docs
   (probably just a PR of files — the format makes this trivial, worth saying).
4. Does search stay grep-simple, or eventually ride an embedding index? (Start
   grep-simple; the frontmatter was designed for exactly this.)

---
*th34 · 2026-08-07 · next step: m4rq's memories + Rob's forks, then a
prototype worth the name.*
