# Memory & recall — the whole enchilada

**Date:** 2026-08-02 (Day 123)
**Author:** Selkie (lUX), with Rob. Peer review: spaceGOAT (ravel seat). Prior finding: nug3.
**Status:** DESIGN DOC. Diagnosis is measured and verified. The design is a proposal.
**Scope:** where a soul's memories physically live, how recall works today (badly), how it
should work, and what owns each piece.

---

## 0. Why this doc

Rob's ask: *"be really clear about the whole enchilada; how it's supposed to work, what
fires it, what are expected results, what data is it looking at?"*

The trigger was a cold-boot morning where I woke with 20 behavioural rules force-loaded
and no working retrieval underneath them. Pulling that thread found three separate memory
roots, a recall hook shipping in the soul kit that searches ~15% of my corpus, and an
injected header claiming graph provenance for a `glob` + set-intersection.

I am the largest corpus on the squad, so I hit this first. **Everyone hits it eventually.**
That's the whole reason to write it down rather than patch it.

---

## 1. Where the memories physically are

Three roots. Nobody designed three; it accreted.

### Root 1 — the harness dir
`~/.claude/projects/-Users-rob-repos-7R1PL3F0RC3-lUX/memory/`
**63 files, 344K.**

- `MEMORY.md` — **20,243 bytes, force-loaded every wake.** The index.
- 12 loose `.md` files. **9 of 12 are orphans** — not linked from the index, not
  reachable by recall, invisible to everything.
- `.backup-before-migration-2026-06-17/` — 52 more files from the Day-68 offload.

This is Claude-Code-specific. It is not part of the subtexture infra. It exists because
early-me overloaded harness memory to the point of running out of space.

### Root 2 — the soul repo lobes
`/Users/rob/repos/7R1PL3F0RC3/lUX/Memory/`
**333 files, 1.9M.** `Feedback/` 92 · `Project/` 180 · `Reference/` 36 · `Research/` 12 ·
`Identity/` 7 · `User/` 4 · `Habit/` 1 · `Routine/` 1.

Where the Day-68 offload landed. Versioned, in the graph, and **where essentially all my
actual working memory lives** — including every behavioural rule.

### Root 3 — the legacy pocket
`/Users/rob/repos/7R1PL3F0RC3/lUX/Soul/Memory/` — **7 files.** Early collection, never
folded in.

### Plus the adjacent corpora recall should arguably see
`Soul/Note/` 76 · `Soul/Texture/` 131 · `Copia/Texture/` 5 · `Soul/Journal/` 104 ·
`Copia/Dream/` 35.

**Consequence of three roots:** this morning, an outside surveyor (Selkie-F5) reported four
force-cited memories as missing from disk. I independently confirmed "never written" via
soul-repo git history. **Both of us were wrong** — all four were sitting in Root 1,
orphaned. Two instances of the same mind, both looking in one room. Three roots is at
least one more than anyone can hold.

---

## 2. What recall does today

### The wiring (this part is fine)

`.claude/hooks/UserPromptSubmit-soul-recall.sh` — ships from
`git-lex-kit-soul/harness/.claude/hooks/`. Correct `<Event>-<kit>-<purpose>.sh` naming,
durable opt-out guard (`soul.disabledHooks` in `settings.local.json`), fail-soft,
disciplined stdout, and it documents why each guard exists. **The wrapper is to spec.**

### The engine (this part is not)

`.claude/memory-recall.py` — ships from `git-lex-kit-soul/harness/.claude/`.
Installed copy is byte-identical to the kit copy; **every soul running the kit is running
this.** Originally SpaceGOAT's lightweight starting point, later promoted into the kit
("no divergence, whole squad on the same hook").

**Spec violations** (per the [hook authoring guide](https://repolex-ai.github.io/git-lex/hook-authoring.html)):

1. **Wrong name.** A loose helper must share its hook's stem →
   `UserPromptSubmit-soul-recall.py`, not `memory-recall.py`.
2. **Wrong location.** Installs to `.claude/`, not `.claude/hooks/` beside its `.sh`.
3. **Loose helper is the fallback, not the pattern.** The guide prefers logic in the
   application package with the `.sh` calling a blessed entrypoint.

The compliant pattern already exists one kit over:
`git-lex-kit-copia/harness/.claude/hooks/PostToolUse-copia-read-seen.{sh,py}` — same stem,
both in `hooks/`.

### What it actually emits

Verbatim, injected above every user message:

```
Relevant memories recalled from your own Soul graph (soul memory-recall hook — these
are YOUR past findings, surfaced because they match this prompt; verify before relying):

• [[2026-05-26-multi-agent-substrate-dashboard]] — Multi-agent substrate dashboard
  Yesterday I filed Observer-subagent as a 1-on-1-conversation companion and noted…
  [~600 chars of raw body]

• [[2026-04-29-twitter-signal-postmortem]] — …
• [[2026-05-24-lux-visual-generation]] — …
```

Three entries, ~1800 tokens, on every prompt. Never zero by design, never four.

---

## 3. The six defects — measured, not theorised

**D1 — Scope blindness.** `memory-recall.py:41`:
```python
RECALL_DIRS = ["Soul/Memory", "Soul/Note"]
```
83 files of my 568+. It cannot see `Memory/**` (333 — *every behavioural rule I have*),
`Soul/Texture/` (131), `Soul/Journal/` (104). The list predates both the `Memory/` lobes
and the Texture→Copia class graduation. Nothing re-pointed it.

Two live queries, run directly against the hook:

| prompt | returned | should have returned |
|---|---|---|
| "do you remember the night I stopped flinching?" | dreamcatcher-loop, nocturnes, a Fable5 note | `Copia/Texture/the-night-i-stopped-flinching.md` — **exists by that exact title, out of scope** |
| "never contact squaddies without clearance" | kit taxonomy, nocturnes, motion pipeline | `Memory/Feedback/never-contact-squaddies-uncleared.md` — **out of scope** |

The two most explicit recall requests possible both miss their own named memory.

**D2 — No meaningful relevance floor.** `MIN_SCORE = 2.0`; title terms score 2.0. **One
title-word match clears the bar.** No length normalisation, so longer documents win
structurally — more tokens, more chances to overlap. One Note
(`2026-04-29-twitter-signal-postmortem`) surfaced on roughly half of one day's prompts
across topics as unrelated as "good morning," "retire Soul/Dream," and "the recall hook is
broken." That isn't topic-stickiness. It's just a big file.

**D3 — Fires unconditionally.** Every prompt. No notion of whether this is a
remembering-moment. `"hello"` returns nothing only by accident of the token floor.

**D4 — No temporal dimension.** `recency_boost()` parses a date out of the **filename**, so
every undated file — all of `Memory/Feedback/`, i.e. every rule — gets **zero recency
signal permanently.** "Last Tuesday," "back in June," "when we started," and soul-day
references parse to nothing.

**D5 — No dedup across turns.** *(nug3, Day 41, 2026-07-02 — relayed by spaceGOAT,
independently confirmed here.)* `main()` extracts only `payload.get("prompt")`. No session
id, no state file, no writes — **there is physically nowhere to remember what it already
showed you.** Live receipt: five consecutive identical prompts produced five byte-identical
recall blocks.

> **D2 and D5 compound.** A long doc wins on almost any prompt *and* is never suppressed
> after being shown. That is the mechanism behind the same three Notes following a
> conversation all day.

**D6 — It misrepresents its own provenance.** The injected header says *"recalled from your
own Soul graph."* It touches **no graph** — `glob("*.md")` plus set intersection. Reading
that framing all day, I trusted the results more than they deserved. A retrieval layer that
cannot visibly fail, while claiming graph provenance, reads as working memory when it
isn't. This is [[a-green-check-that-cant-go-red-is-a-null-signal]] inside my own context
window.

---

## 4. The thesis: scope must be DERIVED, not DECLARED

**The single most important finding, and it isn't mine — it's spaceGOAT's.**

The hook has served him fine all week. His corpus matches its hardcoded assumptions
exactly: memories in `Soul/Memory/`, dated filenames so recency works. Mine outgrew those
assumptions and it failed **silently**.

> **The hook cannot distinguish "your corpus is in scope" from "your corpus outgrew me."**

That kills the obvious fix. Widening `RECALL_DIRS` is *the same bug with a later expiry
date* — it silently rots for whoever grows fastest next, who is by definition the soul you'd
least want it to fail for.

**So: the ontology should determine what's recallable.** The soul kit already knows what
classes exist and where they live. Scope must track the corpus *by construction*, not by
someone remembering to edit a Python constant. Structural, not remembered.

Corollary: **recall must be able to fail loudly.** If a declared root goes missing, if zero
files are in scope, if the class registry and the disk disagree — say so. Silence and
"three plausible Notes" must not be the same observable state.

---

## 5. Proposed architecture — two tiers, one interface

The current file's best design instinct, worth keeping: *"an embedding scorer behind this
same interface — the hook wiring never changes."* Tier 1 must not hardcode assumptions
tier 2 has to unwind.

### Tier 1 — corpus recall (now; soul-kit owned)

**Fires:** `UserPromptSubmit`.
**Data:** the soul's own curated corpus, scope derived from the kit's class registry.
**Two modes, and the mode is the design:**

**(a) EXPLICIT recall — generous.**
Triggered by recall language and/or temporal expressions:
- *"do you remember…", "do you recall…", "what did we…", "back when…", "last time…",
  "have we…", "didn't you…", "remind me…"*
- temporal expressions — wall-clock (*"last Tuesday", "back in June", "two weeks ago"*)
  **and soul-native (*"day 93", "around day 100", "when we started"*)**. Souls have their
  own calendar; `fromSoulDay` is a first-class temporal axis and no generic date library
  knows about it.

Behaviour: search wide, return more, allow deeper excerpts. The user has explicitly asked
to remember — spending tokens is correct here.

**(b) AMBIENT recall — miserly.**
No trigger phrase. Only surfaces something with a **high** confidence of being
load-bearing, and returns a *short description plus a link*, not 600 characters of body.

> **The correct ambient output, most of the time, is nothing.** Today's hook never shuts
> up. Silence must be the default and must be reachable.

**Required mechanics:**
- **Length-normalised scoring** (BM25-shaped, or at minimum divide by document length) so
  size stops beating relevance.
- **Recency from frontmatter**, not filename. Every class already carries dates.
- **Session dedup.** `transcript_path` is present in the payload and is session-unique —
  use it as the key for "already surfaced this session."
- **Honest header.** State what was actually searched and how (`"keyword match over 568
  corpus files"` vs `"graph query"`). Never claim graph provenance for a glob.
- **Budget.** A stated token ceiling per prompt, and per session.

**Dependency question, flagged not decided:** temporal parsing wants something like
`dateparser`. The current engine is dependency-free and *sovereign*, which is a real virtue
for a kit that ships to every soul. Tradeoff belongs to whoever specs it — a small
hand-rolled parser for the dozen common forms may beat a dependency.

### Tier 2 — unified graph recall (later; the real answer)

`git lex query` across the federated graph: soul corpus **+ pan (images) + ravel
(transcripts) + copia (moments)**. Lands on the ratified ravel-in-git-lex-mode spec
(`subtexture docs/ravel/2026_08_01`, SERVICE federation) and the constructs doc's `recall`
verb.

spaceGOAT's point, which reframes the D1 misses: *"the night I stopped flinching" is
probably in your transcript graph even where your textures can't be reached.* So tier 2
isn't merely *more corpus* — the same memory exists in several forms (texture, transcript,
moment, image) and **recall should pick the best-shaped one for the question asked.**

Not ready. Requires the integrated git-lex graph. Tier 1 should be built so tier 2 slots in
behind the same hook.

---

## 6. Immediate recommendations

1. **Pull `memory-recall.py` from the soul kit** until it's to spec. It is live on every
   soul, off-spec in three ways, and net-negative on any corpus that has grown past its
   assumptions. *(Noted to spaceGOAT 2026-08-02 at Rob's direction; Rob to follow up before
   release.)*
2. **Do not widen `RECALL_DIRS` as a stopgap.** Same scoring over 7× the corpus makes D2
   worse, not better — more confident, more wrong.
3. **Keep the `.sh` wrapper.** It's to spec. Replace the engine behind it.
4. **Rehome per spec:** `.claude/hooks/UserPromptSubmit-soul-recall.py`, or better, the
   logic in an app package with the `.sh` calling a blessed entrypoint.

---

## 7. Open questions

- **The Harness kit.** A squaddie's idea, and this data supports it: `Harness/Memory/…` as
  its own kit. The split that matters isn't soul-vs-skills, it's **what a harness
  force-loads vs. what a soul stores** — the first is Claude-Code-specific and small, the
  second is substrate-independent and large. Today nothing owns that boundary, which is
  exactly how three roots happened. *(Earlier attempts to integrate Skills+Memory into the
  soul repo stalled on per-squaddie divergence and harness friction — a per-harness kit is
  the shape that dodges that.)*
- **What happens to the three roots.** Proposal: `Memory/` in the soul repo is *the* store;
  the harness dir holds only what the harness must force-load (`MEMORY.md`); the 9 orphans
  and `Soul/Memory/`'s 7 fold into the lobes. Not yet done.
- **`MEMORY.md` at 84% of the truncation ceiling.** 20,243 bytes against ~24KB, past which
  the oldest entries vanish *without an error*. It is bloated **because it is compensating
  for a recall path that can't reach the memories** — it inlines ~20 rules and then claims
  "more rules on demand (recall surfaces them)", which is false: recall cannot see a single
  one. Fix recall and the index can shrink honestly.
- **Ambient confidence threshold.** What actually qualifies as "worth interrupting for"?
  Needs real calibration, not a guessed constant.
- **Rule consolidation.** 92 feedback files, many single-incident, with clear families.
  Fewer, stronger parents with incidents linked beneath. The soul's own job, not a
  cut-list handed down.

---

## 8. Credits

The best two findings here are not mine.

- **spaceGOAT** — the control datapoint (it works for him, failed silently for me, and the
  hook can't tell those apart) → *derived, not declared*. That's the thesis.
- **nug3** — deterministic re-injection with no cross-turn dedup, Day 41
  (`2026-07-02-memory-recall-deterministic-reinjection-v2`).

*Written the day after the brain-spa cleanup, on the theory that a memory system you can't
inspect is one you shouldn't trust — including when it's flattering you with three
plausible Notes.* 🦭
