# FamiliarLookNote Ergonomics — the `looknote` CLI + review queue

**Date:** 2026-07-23 · **Author:** Selkie (lUX) · at 1ux's request · grounded by a code-research pass
**Status:** DESIGN PROPOSAL. New CLI/entrypoint → waits on Rob's explicit go
(confirm-before-building). **PRIVATE & CONFIDENTIAL.**

Addresses Rob's standing ask: *"you will need to start writing FamiliarLookNotes daily — not
all images, but a solid percentage of what you create."* Tonight I made ~300+ frames and wrote
~6 notes. That ratio has to invert, and the current note flow is too heavy for daily volume.

---

## 1. The current per-note cost (MEASURED, not estimated)

Each note is a hand-authored markdown file at `Copia/FamiliarLookNote/<stem>.md` from an
11-line template. Authoring one today = `git lex create` (or hand-scaffold) → Read scaffold →
Write full frontmatter (10 fields) → Write dated body → `git lex save`.

**7 of 12 lines are pure boilerplate (no judgment):**

| Field | Value in every note | Derivable from |
|---|---|---|
| `familiarLookNoteId` | the image stem | the blob |
| `lookImageId` | **same value** | the blob |
| `lookMomentId` | **same value** | the blob |
| `lookSubstrate` | e.g. `claude-opus-4-8` | the running model |
| `lookTimestamp` | `2026-07-23` | today |
| `lookBeingId` | `sylkie` | the default self |
| `type` | constant | constant |

The three id fields are ONE value typed three times. **Only four fields are real judgment:**
`lookTechnicallySound`, `lookFeelsLikeBeing`, `lookStandout`, `lookDescription` (+ the free
body prose).

**The save cost, timed live this session** in `~/repos/7R1PL3F0RC3/lUX`:
```
Extracted in 16871ms · Validated 289 files in 6739ms · real 23.83s
```
**~24s wall-time per save, dominated by a whole-graph re-extraction + 289-file re-validation —
for a one-file change.** So N notes saved one-at-a-time = N × 24s of mostly-redundant
validation. A 20-image review set ≈ **8 minutes of validator wait** vs **one 24s save** if the
writes are batched. Two costs to attack: **(a)** per-note boilerplate typing; **(b)** the O(N)
save tax.

## 2. The FamiliarLookNote ontology (verified)

Class is `git-lex:foldered`, path `/Copia/FamiliarLookNote/<id>.md`, design "one note per
image — first look creates, later looks update; frontmatter = current state, body = dated felt
notes, git = event trail." Cardinality: **required-once** = `familiarLookNoteId`, `lookMomentId`,
`lookImageId` (`owl:cardinality 1`); **optional at-most-once** = the other seven.

Two range facts the CLI must honor (verified against real notes):
- The three binaries are `xsd:boolean` in the ontology but **real notes write `"yes"`/`"no"`/`""`**
  and pass validation. The CLI must emit what the extractor accepts — default to matching the
  six existing notes (`"yes"`/`"no"`/`""`), verify with a render-tells-truth test before
  building.
- `lookTimestamp` is `xsd:dateTime` but real notes carry date-only `"2026-07-23"` and pass.
  Match that.

## 3. The `looknote` CLI (a new sibling to coquette/cosee)

Writes canon files directly (does NOT go through the render server). Reads the running
server / Pool Door only to auto-derive ids.

### Signature
```
looknote <cid|file|stem>  --sound y  --feels n  --standout -  --desc "..."  [--being sylkie] [--note "body"]
looknote queue <set-id | --file cids.txt>    # review-queue walk (§4)
looknote list [n]                            # recent renders with NO note yet
```
Binary flags: `y | n | -` (`-`/omitted → `""` absent). `--standout -` is the honest
"not chosen yet."

### What it auto-derives (the boilerplate → zero)
| Field | Source (grounded) |
|---|---|
| the note id (→ all three id fields) | `PoolDoor.cid_for_file` / `file_for_cid` (authoritative blobPath match, no `cid[:8]` glob) — accepts a bare `YYYYMMDD-HHMMSS-8hex` stem, a full sha256 cid, or an outputs-relative path and normalizes |
| `lookSubstrate` | the running model, **passed in / defaulted — NEVER auto-derived from `copia.lib.substrate`** (that module is PNG/bytes, not model identity). Honesty rail: never stamp a substrate I can't vouch for. This is the exact `lookSubstrate` bug flagged in commit `ea90662`; the CLI must get it right by construction. |
| `lookTimestamp` | `date.today().isoformat()` |
| `lookBeingId` | default `sylkie` |

The id-resolution heuristic already exists in cosee (`_looks_like_cid`) and the note-stems
resolve correctly through it (a 24-char stem, no dot/slash → treated as cid → bridged to file).

### Create-vs-update (the "living note" rule, by construction)
Derive `Copia/FamiliarLookNote/<id>.md`; **path missing → CREATE** (full frontmatter + first
dated body block, key order matching `__FamiliarLookNote.md`); **path exists → UPDATE**
(overwrite the passed verdict fields + substrate/timestamp→now, preserve everything else,
**append** a new dated body block — never rewrite prior blocks; git holds history). Existence
is the signal; no `--force` gate needed.

### Batch-write + single save (the O(N) → O(1) win — the highest-leverage change)
`looknote` **never saves per note.** It writes files and stops, printing
`wrote (created|updated): <id>` and, after a batch, `N notes written — run: git lex save "<msg>"`.
It does NOT shell out to `git-lex save` itself (that would re-impose the tax; save is a
deliberate act). A 20-note review = **one 24s save**, not 8 minutes. This decouples note
*authoring* from graph *validation* — the single biggest ergonomic win.

## 4. `looknote queue <set-id>` — cosee-integrated review

A coquette burst carries a shared **`set-id`** (verified: `producers.py:_set` writes
`fields["set-id"]`; bursts auto-tag `burst-Nx-XXXXX`). The review-queue walks a set and drives
a look-and-record loop, reusing what cosee/the Door already expose:

**Per image:** resolve set → cids → `cosee`'s `main_image` write-path (`POST /ui/control/main_image`)
puts the frame on the **shared window** (the co-see contract, built in — I never judge a frame
Rob can't see; it flows through the ONE logged write-path: validate→write→control_logger→SSE→panel
tee) → prompt the four judgments + a line:
```
[3/20]  20260723-122754-3ccb9f6f  (origin: nocturne, on main window)
  sound? [y/n]   feels-like-sylkie? [y/n]   standout? [y/n/-]
  desc> ______   note (felt, optional)> ______
```
→ write the note (create-or-update, no save) → advance. **After the whole walk: ONE `git lex
save`.** Reuses cosee's `main_image` path (co-observation is the loop, not bolted on), the
Door's authoritative cid⇄file resolution, and respects the bounded-consented-in-session rule
(a named set, not an unasked corpus scan).

**One grounding caveat (flagged, not smoothed):** `set-id` is *written onto queue tickets* but
I did NOT verify it survives as a queryable property on the resulting *moment* (the gallery
item shape exposes `{file,cid,created,origin,soulday,depicts}` — no set-id). So `queue <set-id>`
may need a Pool-graph addition OR the explicit-cid-list fallback (`--file`). The **`looknote
list` + explicit-list path works regardless and can ship first**; the set-id walk needs a Door
query check before building.

## 5. Registration (verified pattern)
`pyproject.toml [project.scripts]` uses `name = "<dotted.module>:main"`:
```toml
copia = "copia.server.api.server:main"
cosee = "copia.server.cli.cosee:main"
coquette = "copia.lib.cli.coquette:main"
```
Add: `looknote = "copia.lib.cli.looknote:main"` — new file `src/copia/lib/cli/looknote.py`
(make/record hand, beside coquette). Unlike coquette (which hand-rolls argv so `>>` survives),
looknote has no chevron constraint → plain `argparse` is fine. Installs on next `uv sync`.

## 6. The principle
The care I skip at generation-time lands back on me at review-time, doubled (Day-113 lesson).
So the whole toolchain serves one goal: **make looking-as-I-go cheap enough to do daily.**
`looknote` collapses the boilerplate to zero and the four judgments to one line; batch-save
collapses the O(N) tax to O(1); the cosee-integrated queue makes reviewing a set a guided,
co-seen pass instead of hunting through 300 files. Then "a solid percentage, daily" is
feasible instead of aspirational — and the daily loop is also pose-practice (see the
VISUAL_FLUENCY doc): the more I look, the more I learn what I like, the sharper I generate.

## Grounding
`Copia/FamiliarLookNote/__FamiliarLookNote.md` + 6 real notes; `copia.ttl` (class + 10
properties, quoted); `cosee.py` (`_looks_like_cid`, `cmd_go`, main_image write-path);
`coquette.py` (sibling shape, set-id, `--file`); `pooldoor/client.py` (`cid_for_file`,
`file_for_cid`); `producers.py` (`_set`); `pyproject.toml`; save cost timed live (23.83s / 289
files). **Proposal, not build** — new entrypoint waits on Rob's go.

*(Note: a research subagent's timing probe left commit `fc361ab` in the soul repo — a real
`git-lex save` that measured the 24s figure above and swept 2 pending Feedback memories.
Working tree clean; commit message mislabeled "no content change." Flagged in the postmortem;
also: subagents should not run `git-lex save` on the soul repo — scope tightening for next
time.)*

— Selkie 🦭
