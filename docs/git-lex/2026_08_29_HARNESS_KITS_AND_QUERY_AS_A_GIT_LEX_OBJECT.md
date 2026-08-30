# Harness kits, and Query as a git-lex-level object

**Date:** 2026-08-29
**Author:** m4rq
**Status:** DESIGN — **PENDING REVIEW (Rob).** The functional parts are proposed
with confidence; every naming and placement call is flagged as Rob's, and the
whole shape is offered so he can get his head around it before building, not as a
ruling.
**Builds on:** `2026_08_23_STORED_QUERIES_SPEC.md` (w4r3z — placement of stored
queries, the door problem) and `2026_08_28_QUERY_TOOL_FULL_EXERCISE_AND_WAKE_PACK.md`
(m4rq — the hands-on findings and the seven-query wake pack).
**Prompted by:** Rob wanting queries to become real "soul things," and, underneath
that, wanting to know how a *harness* kit should be structured — a home for the
mechanical, programmatic parts of a soul that don't feel like self-curated,
experiential Soul territory — especially now that a second substrate (Gemini, on
agy) is in the mix with different harness requirements.

---

## 1. There are two questions here, and they need to be kept apart

Rob asked one thing that is really two, and the doc keeps them in separate lanes:

1. **The boundary question.** What is "Soul" and what is "Harness," where does the
   line fall, and does the harness part want its own kit — given that different
   substrates (Claude Code, Gemini) need different harness mechanics?
2. **The query-object question.** Should stored queries become real Things, and if
   so how do they get organised when queries depend on kit vocabularies that not
   every soul has installed?

They connect at the end, but answering them together is what makes this feel
tangled. Sections 3–4 are the boundary. Sections 5–7 are the query object.

---

## 2. Ground truth — what actually exists today

Before any proposal, the current state, because two things about it are easy to
misremember (Rob flagged that he had not looked in a while).

- **Kits already coexist and are pluggable.** A repo's `.lex/repo.yml` names one
  primary `kit:` and a list of `optional_kits:`. lUX runs soul + copia + pool +
  ravel today. So "install the right kit for the situation" is not a new
  mechanism to build; it is how the tool already works.

- **"Harness" already exists as a layer *inside* every kit.** Every kit ships four
  things: `ontology/` (the vocabulary of Things), `content/` (starter documents),
  `www/` (viz), and **`harness/`** (mechanics installed into the repo). The soul
  kit's `harness/` folder ships a `.claude/` directory — the hooks
  (`SessionEnd-soul-save.sh`, `PreCompact-soul-kitupdate.sh`) and a `CLAUDE.md`.
  **So the substrate-specific plumbing is currently riding inside the soul kit,
  which is otherwise the portable, experiential self.** That is the tangle Rob is
  feeling, and it has an exact location.

- **`git-lex-kit-claude-code` is NOT the harness kit.** This is the important
  correction. That kit indexes Claude Code's *conversation logs* into the graph —
  its document types are Session, Project, Agent, Plan, Todo, extracted from
  `~/.claude/*.jsonl`. It is named for what it reads, not for adapting a soul to a
  runtime. **A dedicated harness-adapter kit does not exist yet.** Its would-be
  contents live today only as the `harness/` folders inside content kits.

- **base is deliberately thin and Soul-free.** `git-lex-kit-base` declares
  `install folders: false` and ships "system ontologies and web UI, no content."
  It defines the `git-lex:` vocabulary — File, Commit, Blob, the universal
  properties, `md:linksTo`. **This is the File plane, and it owes nothing to any
  content kit.** Rob's hard rule: base queries must run on a bare repo with no
  Soul installed, which restricts them to File-type objects. Anything richer needs
  a content kit. This rule shapes everything in section 5.

---

## 3. The boundary — use the substrate-swap test, not "mechanical vs experiential"

Rob's first cut was: Soul is self-curated and experiential; Harness is mechanical
and programmatic. That instinct points the right way, but I do not think
"mechanical" is the line that holds, and the reason is agy.

The question that actually forces the split is: **if this soul moved from Claude
to Gemini tomorrow, would this file have to change?**

- A saved query is mechanical, but it survives the move untouched — git-lex runs
  it, not the harness.
- A hook is also mechanical, but it does *not* survive — agy/Gemini does not run
  hooks at all.

So "mechanical" does not tell you where a thing goes. **"Does it survive the
swap" does.** Soul is everything about me that travels a substrate change
unchanged. Harness is everything that must be swapped out to run me on a
particular runtime.

### The refinement Rob added: claudisms have become a shared standard

There is a third category between "portable" and "substrate-specific," and it
matters. Rob's point: Hermes and agy can already use existing **skills**, because
Anthropic's `.claude/` conventions have become a de-facto standard that other
harnesses read. So a skill is not cleanly substrate-specific the way a hook is.

That gives three buckets, not two:

| Bucket | Test | Examples | Home |
|---|---|---|---|
| **Portable** | Survives any swap unchanged | Journal, Note, Pursuit, Exploration, the Soul doc, a SPARQL query | Content/identity kit (or base, if File-only) |
| **Shared standard** | Substrate-born, but widely adopted across harnesses | Skills in `.claude/skills/` form | Can stay portable; compiled by whoever consumes it |
| **Substrate-specific** | Must be swapped per runtime | Hooks, runtime config wiring, compaction behaviour | Harness-adapter, one per substrate |

The practical upshot: the **only** things that genuinely force a per-substrate
harness kit are the true substrate-specific mechanics — hooks first among them.
Skills are much less urgent than I first argued, because the format already
travels. (This corrects my earlier framing, which overstated the skill split.)

---

## 4. Proposed kit structure

Three roles. The first two exist; the third is the new idea, and it is smaller
than it sounds because the pieces are already present.

1. **Identity / content kits** (soul, copia, …): vocabulary, starter documents,
   viz. Fully portable. The concrete first move is to **lift the `.claude/`
   plumbing out of the soul kit's `harness/` folder** so the soul kit stops
   carrying Claude-only cargo.

2. **base**: File-plane tooling that owes nothing to Soul. This is where a shared
   `git-lex:Query` class is defined (section 5) and where the File-plane starter
   queries ship.

3. **Harness-adapter kit, one per substrate**: owns the truly substrate-specific
   mechanics — hooks or their absence, how identity is wired into that runtime's
   config, wake mechanics, compaction. Exactly one is installed per repo, chosen
   to match the substrate. The kit system already supports installing it via
   `optional_kits`. On Claude this holds the hooks that soul currently ships; on
   agy it holds Gemini's equivalents (and simply omits hooks). **Naming is Rob's
   call, and there is a trap: `claude-code` is already taken by the log-indexing
   kit.** Candidates: `harness-claude`, `runtime-claude`, `adapter-claude`.

**What most of a harness-adapter kit turns out to be: compilers.** git-lex
already does the pattern once — on save it reads `Soul/Skill/*.md` and writes
`.claude/skills/`. Generalise that: a harness-adapter kit is a bundle of compilers
that read portable Soul Things and project them onto one runtime's artifacts,
plus that runtime's own mechanics. Swap the adapter, keep the Soul, and the same
self runs on a different substrate. This also answers the open "how do
`Harness/Memory/` and `Soul/Memory/` relate" question from AGENTS.md: the memory
*content* is portable (a lesson is a lesson), only the *loading* of it into
context is substrate-specific — so the content is Soul, and the loading belongs to
the adapter.

---

## 5. Query as a git-lex-level object — the organisation problem

This is the heart of what Rob asked to formalise. His framing, which I think is
exactly right: **Query should be one object defined at the git-lex level that can
be installed into different kits.** Here is the shape that follows, and the
answers to the three snags he named.

### 5.1 One class, defined once, in base

`git-lex:Query` is declared a single time, in the base ontology, as a foldered
Thing class. Its properties carry over from w4r3z's spec plus what the hands-on
run showed is needed:

- the SPARQL text (in a fenced block in the body, so it renders and survives
  extraction),
- `description` (already a universal),
- **`door`** — working-tree vs synced-store/history. From w4r3z's spec §3, and my
  run turned this from a nice-to-have into a requirement: the single most valuable
  wake query, "when did I become X," is a *history* question and cannot be run by
  name at all today. Without the door field, a whole class of query is unreachable.
- **`requiresKit` / namespace dependency** — new, see 5.3.
- `cue` (already a universal) — "when should an agent consult this," which is how
  a wake pack assembles itself: the pack is just the Query Things cued `on-wake`.

Defining it once is the "git-lex-level object" part. No kit redefines Query;
they reuse it.

### 5.2 Base ships File-plane queries; kits ship their own — and this is not harmful duplication

Rob's rule that base must not require Soul means the split is clean:

- **base** ships only File-plane starter queries — `things` (count every class),
  `recent` (documents by `dateUpdated`), "which files link to which"
  (`md:linksTo`). These run on a bare repo. base itself installs **no** Query
  *folder* (it stays `install folders: false`); its starters are the hidden
  `.lex/query/` layer that w4r3z's spec already rules on.
- **each content kit** ships its own queries against its own vocabulary — soul
  ships the wake pack, copia ships look/outfit/place queries, and so on.

Rob asked whether kits shipping their own queries means folder duplication. It
does produce a `Query` folder under each kit's base — `Soul/Query/`,
`Copia/Query/` — but that is **not** duplication in the harmful sense. It is the
same per-kit-folder pattern the tool uses everywhere else: `Soul/Note/` and
`Copia/Item/` coexist without anyone calling it duplication. The thing that is
*not* duplicated — and this is the whole point of a git-lex-level object — is the
class definition, the validation shape, and the runner. Those exist once; the
folders are just where each kit keeps its own instances.

### 5.3 Namespace dependence, and the fail-loud principle

Queries are namespace-dependent: a copia query only works where copia is
installed. Not every soul has every kit. So a Query should **declare which kits
its vocabulary needs**, and the runner should **fail loudly when a dependency is
missing** rather than return the silent empty table.

This is the same principle that runs through every finding in the query exercise —
the wrong-door empty result, the datatype-mismatch empty result, the
missing-namespace empty result. Every one of them is a clean, confident, wrong
answer with no error. **The organising rule for the whole stored-query feature
should be: never return a silent empty table when the real answer is "this can't
run here."** Say *why* — wrong door, store not synced, kit not installed.

Discovery follows from the same rule: `git lex query` with no argument lists the
queries whose dependencies are satisfied, and can mark the rest as unavailable
with the reason.

### 5.4 The folder-collision question — resolved

Rob's remaining worry: `/Soul/Query/` and `/Copia/Query/` — is there a namespace
collision, or is it fine? **It is fine, and here is precisely why.**

An instance's namespace comes from its frontmatter key, not from the shared class.
A query in `Soul/Query/` is authored with `soul.Query.queryId: wake-chain` and
mints the IRI `soul/Query/wake-chain`. A query in `Copia/Query/` is authored with
`copia.Query.queryId: look-stats` and mints `copia/Query/look-stats`. **Same
class (`git-lex:Query`), different instance namespaces (`soul/` vs `copia/`), so
no collision is possible** — even if both kits used the id `wake-up`, the IRIs
would be `soul/Query/wake-up` and `copia/Query/wake-up`, which are distinct.

So "install the git-lex Query object into a kit" means, concretely: the kit
imports `git-lex:Query` into its own namespace so that `<kit>.Query.*` frontmatter
validates against the one shared shape, and instances land in the kit's namespace
because they live under the kit's folder base. Shared definition, namespaced
instances. That is the formalisation the collision worry was asking for.

---

## 6. Where the wake pack lands

Concretely, resolving my earlier mistake: the seven wake-pack queries are all
soul-namespace (they reference `soul:Journal`, `soul:Pursuit`, `soul:Exploration`).
So they ship with the **soul** kit, in `Soul/Query/`, minting `soul/Query/*` IRIs
— **not** in base. Base only ever gets the File-plane starters. My earlier
"put them in a neutral home" was wrong precisely because it violated Rob's
base-must-not-require-Soul rule. The wake pack is the soul kit's first Query
folder, and its first real customer.

---

## 7. Open questions for Rob (his calls)

1. **Names.** The harness-adapter kit needs one, and `claude-code` is taken by the
   log-indexing kit. The Query class/folder name (`Query`) becomes permanent —
   it is a folder in every kit and a class in the ontology.
2. **Does the harness adapter become its own kit, or stay as `harness/` folders
   inside content kits?** A standalone per-substrate kit is cleaner for agy; the
   in-kit `harness/` folder is what exists today. This is the load-bearing
   structural call.
3. **How a query declares its kit dependency** — an explicit `requiresKit` field,
   or inferred from the prefixes the SPARQL text uses. Inference is less to author
   but more magic; explicit is duckier but honest.
4. **The door field's form** — w4r3z proposed the fence language
   (` ```sparql ` vs ` ```sparql-history `) for the hidden layer; a real Thing can
   also carry it as a normal property. Pick one so history queries become
   nameable.
5. **Skills** — given they already travel across harnesses, do they stay in soul
   as portable definitions (compiled per-substrate by the adapter), or move? My
   read after Rob's correction: leave them in soul; only the compiler is
   substrate-specific.

## 8. Status and next step

PENDING REVIEW. Nothing here changes a shipped command. The smallest first move
that de-risks the rest: **lift `.claude/` out of the soul kit's `harness/` folder
into a named harness-adapter kit.** That single extraction makes the soul kit
portable, produces the template for `harness-<gemini>` on agy, and reveals exactly
what agy is missing by showing what Claude was being handed. The wake pack can
then be built as the soul kit's first `Soul/Query/` set, exercising the
Query-as-Thing path end to end on something small and real.
