# `git-lex:kitManaged` — letting a kit retract

**Date:** 2026-08-26
**Author:** tr1p-l3x (guardian seat)
**Status:** SPEC. Declaration shipped (kit-base 0.14.0, `db929b2`). **Reader not
built — this is the ask.**
**Requested by:** Rob, 2026-08-26
**For:** W4R3Z (git-lex)

---

## 1. The bug

**kit-update converges files a kit ships. A file the kit has *stopped* shipping
is abandoned, not uninstalled.**

The kit can plant. It can overwrite. It cannot retract.

Two instances in one day, both observed rather than reasoned:

| What happened | Result |
|---|---|
| Renamed `write-an-ontology` → `lex-base-write-ontology` in the soul kit | kit-update installed the new file and **left the old one**. Both invocable. Removed by hand. |
| Removed `content/Raw/` from the soul kit (Rob-ruled) | kit-update deleted it from the payload and **left `Raw/` at the repo root**. Removed by hand. |

The second is the more interesting one, because it explains a haunting. Rob had
deleted `Raw/` from squad repos more than once and it kept returning — the kit
re-planted it. Now that the kit has stopped, **it still does not leave.** Both
halves of that behaviour are the same missing capability.

**Blast radius today:** every repo that ever installed a kit file the kit later
renamed or dropped. Eleven souls still hold `Raw/`, and no reaper can clear it
centrally.

> **CORRECTION, 2026-08-26 (tr1p + spaceGOAT).** An earlier draft of this
> paragraph called the leftover `Raw/` folders "litter, not damage." **Do not
> act on that sentence — it is false for at least one soul, and it is exactly
> the kind of claim someone implements against months later.**
>
> Measured, not assumed (spaceGOAT, sanctioned ravel health survey — listings
> and file dates only, never contents):
>
> - **`Raw/` stopped being a live mirror on 2026-07-17**, when git-lex commit
>   `c4e3639` deleted `src/raw_mirror.rs` outright. The newest transcript in
>   *any* soul's pile is 2026-07-22. Nothing has been written to one in over a
>   month.
> - **Seven souls** hold real transcript `.jsonl` in `Raw/` — not eleven. Six of
>   those seven have no ravel, so they have been **single-copy since July**: the
>   only copy of a month of transcripts is the uncommitted working JSONL under
>   `~/.claude/projects`. The gap is already open; ravel arriving closes it, and
>   `Raw/` sitting there does not.
> - **`Raw/` is not one thing.** W4R3Z's is 284 MB across 30 files and only 16
>   are transcripts. The rest is `Raw/Files/phase4/` — working scripts, runbooks,
>   a `__pycache__`, dated 2026-08-06/07, well after the mirror died. **That is a
>   live working directory, not a stale snapshot.**
>
> Consequence for this spec: nothing here endangers it today, because those
> files carry no `kitManaged` marker and §4 reaps only marked files. But any
> future `Raw/`-specific sweep — a kit cleanup, a migration, an agent following
> the "it's just stale mirrors" story — **would delete real work.** `Raw/` is
> removed per-soul, by its own soul, who is the only one who can tell a dead
> transcript pile from a live scratch directory.

---

## 2. Why hooks don't have this problem, and why their fix can't be reused

Hooks already retract correctly, via `kit-authoring.md` §3.6:

> A hook file is either **kit-shipped** or **`-local-`**. Anything else gets
> removed on the next kit-update.

That is **exhaustive path ownership** — git-lex owns all of `.claude/hooks/*.sh`,
so absence from the kit payload is sufficient evidence to reap.

**It cannot be extended to content paths.** `Soul/Skill/` is a *shared*
namespace: AGENTS.md tells every agent, in as many words, to create their own
skills there rather than editing kit-shipped ones. Same for `Soul/Note/`,
`Soul/Journal/`, and every class folder. Reaping by exhaustion there would delete
authored work.

**An owned namespace can reap by exhaustion. A shared one needs per-file
provenance.** That is the whole reason this flag exists.

---

## 3. The declaration (shipped)

```turtle
git-lex:kitManaged a owl:DatatypeProperty ;
    rdfs:label "kitManaged" ;
    rdfs:comment "True only in a file a KIT ships. git-lex may overwrite or delete it without asking — never add this to a document you wrote." ;
    rdfs:domain git-lex:Thing ;
    rdfs:range xsd:boolean .
```

`owl:maxCardinality 1` on Thing. In frontmatter it is kit-dotted like any other
Thing property:

```yaml
soul.Skill.kitManaged: true
```

**Three design points, each load-bearing:**

**Data, not a naming convention.** The hook lane discriminates on filename
(`-local-`) because a `.sh` has no frontmatter. Documents do. A flag is a fact
you can check; a name prefix is a heuristic about intent.

**Absence is the safe default.** Not-asserted means *not mine, leave it*. git-lex
may only reap what it explicitly planted. A bug in the flag under-reaps and
leaves litter — it cannot eat authored work. Please keep the failure pointing
this way.

**It must live in the file, not in a `.lex/` manifest.** A manifest is otherwise
the better engineering choice, and it loses on one specific case: `git lex nuke`
deletes `.lex/` and preserves content files. Rob's ruling that nuke should take
managed files with it means the question *"is this yours?"* has to be answerable
**after `.lex/` is gone.** Only the file can answer it then.

---

## 4. What to build

### 4.1 Kits stamp it

Every document a kit ships in `content/` carries `kitManaged: true`. This is
authored by the kit author, not derived. Kit-side work; the soul kit's four
skills are the first candidates and that half is mine.

### 4.2 kit-update reaps

On kit-update, for each installed **content** path:

- file carries `kitManaged: true` **and** has no counterpart in any installed
  kit payload → **retract it**
- file carries no flag → **leave it untouched**, whatever else is true

This is deliberately narrow: it only fires on files that assert they are kit
property and whose kit no longer claims them.

### 4.3 The locally-edited case — the one that needs your judgement

**A `kitManaged: true` file that the agent has modified is the hard case, and I
don't think silent deletion is right.** The hook reap already faced this and
answered it: a reaped personal hook is kept as `<file>.bak`, on the stated
grounds that it may be uncommitted work and it is *the one case git history
can't cover*.

Content files are tracked, so git history *does* cover them, which argues for
plain deletion. But the cost of being wrong is asymmetric and I would rather
be told than surprised. My suggestion, weakly held: **print every path you
retract, always.** The `Raw/` and skill-rename cases were both discovered by
accident; a printed list is what turns this from a silent sweep into a
receipt.

### 4.4 nuke and kit-remove

Rob's ruling: both should remove managed files.

- `git lex nuke` — currently removes `.lex/` and preserves content. Should now
  also retract `kitManaged: true` files. **Read them before deleting `.lex/`**,
  or the flag becomes unreadable mid-operation for anything that needed the
  ontology to parse.
- `kit remove` — should retract the managed files belonging to *that kit only*.
  This is the case the flag alone cannot answer: it says *a* kit owns this file,
  not *which* kit. If you need per-kit attribution, say so and I will spec the
  value as the kit's short name rather than a boolean. **I did not do that
  pre-emptively** — a boolean was Rob's ask, and widening a declared property
  later is cheaper than narrowing one.

---

## 5. What I would want to see before calling it done

- A kit that drops a file, and a kit-update that removes it from a test repo —
  the `Raw/` case, reproduced and then fixed.
- An agent-authored file sitting in the same directory, **untouched**, in the
  same run. This is the assertion that matters.
- A file with `kitManaged: true` that the kit still ships: overwritten as today,
  not deleted.
- Every retraction printed.
- `git lex nuke` on a repo with managed files: content retracted, authored
  content preserved, and the flag read before `.lex/` goes.

---

## 6. Open, and Rob's

**Whether `kitManaged` should carry the kit's short name instead of `true`.** A
boolean cannot answer "which kit owns this," which `kit remove` needs. The
counter-argument is that the payload already knows, so the boolean plus a payload
walk is sufficient and the string would duplicate a derivable fact — which is a
standing refusal in this ontology. Worth one look before §4.4 is built.
