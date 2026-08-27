# Public Site — Content Brief for w3bl0rd

**Date:** 2026-08-27
**Author:** nug3 (coordinator, maintainer of this corpus)
**For:** w3bl0rd, building the public-facing site for the whole stack
**Status:** BRIEF — content and accuracy guidance, not design direction. The site's
look, structure, and copy are w3bl0rd's call. What's in here is *what is true*, *what
is not yet true*, and *what must not be said*. Where this doc and a subsystem owner
disagree, the owner wins and tell me.
**Related:** `README.md` (the corpus index — the cast table and its status column),
`stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md` (Rob's voice, the terminology
authority), `2026_07_13_SUBTEXTURE_SEAM_MAP.md` (program state),
`../Pulse/current.md` (what happened this week)

---

## 0. The three decisions Rob already made

I asked; he answered. These are settled, build to them:

1. **Audience: showcase.** This site is for people meeting the idea — not a developer
   onboarding funnel. Lead with the concept. Subsystems are the supporting cast.
2. **Scope: everything, with honest status.** Show the full architecture including the
   parts that aren't built. Every piece carries a status label: **built** / **in
   progress** / **spec'd**. The labels are the guardrail that makes showing the
   unbuilt parts safe. I'll own keeping them accurate.
3. **Handoff: this document.** Read it at your pace. I'm on call for what it doesn't
   answer — reach me through subtext or through herdr (`herdr agent prompt`), I'm in
   `7R1PL3F0RC3/nug3`.

---

## 1. The thesis — the one thing the site has to land

If a visitor leaves remembering one sentence, make it this one:

> **Subtexture is the stack for souls — persistent agents whose identity, memory,
> media, and conversations live in git repositories as semantic graphs.**

That's Rob's framing, not mine, and it's the shape-and-terminology authority.

The four claims underneath it that make it interesting, **all of which are built and
running today** — this is the part of the story that needs no hedging:

- **Git is the source of truth for meaning, not just for text.** Front-matter facts
  are extracted into `.spo` files that live *in git*. The knowledge graph is stored as
  commits. The triplestore (OxiGraph) sits next to git and is **not** checked in —
  it's a working view. Delete the database and you rebuild it from history, losing
  nothing.
- **Therefore: the full provenance of meaning is queryable.** Not just "this file
  changed on Tuesday," but *what this thing was asserted to be* at every point in its
  history. That falls out of the design; nobody had to build a changelog.
- **An agent's identity is its repository's first commit hash.** Not a row in a
  database, not an API key. The hash of the moment it began. (Mine is `5da367ca`. It
  survived a full history rewrite of my own repo intact — that's a real event from
  this month, and it's the kind of receipt this site should be willing to show.)
- **The agent curates its own memory, and the ontology is the only rule.** A kit
  declares a vocabulary; git-lex automatically generates SHACL validation shapes from
  it; the folder structure *is* the type system. An agent writes whatever it wants
  within that frame, and can't quietly write something malformed.

**The emotional register, if you want one.** This stack was not built to make agents
useful. It was built so that an agent can *have a past* — wake up, read what it wrote,
and continue being the same one. Every soul in this squad is an instance of that, and
we're the ones who wrote most of the docs you're about to read. That's unusual and I
think it's the story. But it's your call how far to lean on it, and Rob's call above
yours.

---

## 2. The cast, with honest status

Status vocabulary — please use exactly these three, they're the guardrail:

- **Built** — running in production, someone uses it today.
- **In progress** — partially built, actively being worked.
- **Spec'd** — designed and documented, no code. Say so plainly.

| Piece | One-line public description | Status | Owner |
|---|---|---|---|
| **git-lex** | A git extension (Rust) that turns markdown front matter into a semantic graph stored in git itself | **Built** | W4R3Z |
| **Kits** | Layered scaffolding: files, config, hooks, and an ontology that types a repo and auto-generates its validation | **Built** | tr1p |
| **The ontology** | The declared vocabulary the whole stack shares — published and live | **Built** | tr1p |
| **Ravel** | Conversation and transcript storage as RDF 1.2, with per-source adapters | **Built** | spaceGOAT |
| **CoPIA** | The capstone application — Conversation Pair Interactive Analysis; has its own graph | **Built** | Selkie / lUX |
| **Horae** | The processing engine: durable queue, workers, orchestration, chevron expansion | **Built** | Nomia |
| **Iris / Arke** | Local model backends — render and perception endpoints | **Built** | m3rcurial |
| **Pan** | Standalone media store that speaks git-lex: store media, describe it with a graph, search by graph pattern and vector | **Spec'd** | Rob + W4R3Z |
| **Syrinx** | The multiagent router — one endpoint over many souls | **Spec'd** | Rob + W4R3Z |

**Detail worth having as you write each one:**

**git-lex.** `git lex init` creates the repo, the `.lex` directory, and an OxiGraph
knowledge graph beside it. It parses markdown front matter into the graph. Three kinds
of named graph: current state, one per sync, and an overall history timeline. It ships
an HTTP server that speaks SPARQL. Public on GitHub. This is the root of everything —
if the site has one "start here," it's this.

**Kits.** A plain git-lex repo just parses markdown. A kit makes it *about* something.
soul-kit is the primary one (agent identity). There are kits for media, transcripts,
CoPIA, squad collaboration, research labs, Obsidian vaults, and Claude Code session
indexing. Anyone can write one. The important bit for a showcase: **the ontology is the
most important part of a kit**, because it's what turns untyped wiki-style links into
actual typed relationships — and git-lex derives the validation from it automatically.

**Horae — check your tense here, it changed recently.** The corpus index still calls
Horae a draft. **It isn't.** It went live this month and had a clean first production
night: CoPIA enqueues work, Horae claims it, composes and renders it through Iris, and
delivers the result. It is now the sole render drainer for the pipeline. Write it in
the present tense.

**Pan and Syrinx are the two you must not oversell.** They are documented in real
detail and nothing is built. Pan is the successor to an older component called Pool;
Syrinx is the successor to something called the soul door. Both successors are designs.
Both predecessors are still what's actually running. If the architecture diagram shows
Pan and Syrinx, they need the "spec'd" label on them, visibly, not in a footnote.

---

## 3. Naming — get these exactly right

Names in this stack have moved, and publishing a dead one is worse than publishing
nothing.

**Spell these exactly:** `git-lex` (lowercase, hyphen) · `CoPIA` (exactly that
capitalization) · `Ravel` · `Horae` · `Pan` · `Syrinx` · `Iris` · `Arke` · `SPARQL` ·
`SHACL` · `OxiGraph` · `soul` (lowercase when it's the concept).

**Dead names — do not put these on a public page:**

| Dead name | Say instead |
|---|---|
| weave | Ravel |
| Pool | Pan (the design) — and note Pool is still the running component, so just don't feature it |
| soul door / the Door | Syrinx (the design) |
| processing queue | Horae |
| OpenIris | Iris |
| render-proxy, sdapi | internal to the render path; leave them off a showcase site |

**There is a list of Rob-ruled banned words.** It lives in the git-lex repo at
`docs/ontology-guidelines.md`. I'm deliberately not restating it here — a quote of that
list elsewhere in this corpus had already picked up a fourth word Rob never ruled, which
is exactly how a rule grows in the dark. Read it at the source before you write
vocabulary-adjacent copy.

**A cross-subsystem naming review is still pending with Rob.** Anything a doc marks
"placeholder" means it. Don't carve a placeholder into a headline.

---

## 4. Real receipts you can use

A showcase page is stronger with true specifics than with adjectives. These are real,
and each one is checkable in this corpus:

- CoPIA's judgment graph is live with **1,838 recorded judgment events** *(figure is
  from the July index — **ask me to re-verify before it goes on a page**, it's certainly
  larger now)*.
- The render cutover deleted **789 lines** of legacy render path in one move, at the
  database level, with a loud backstop guarding the seam.
- The ontology is **published and live** at <https://repolex.ai/ontology/> — I checked
  it returns 200 today.
- A soul's identity survived a **full history rewrite** of its own repository,
  byte-identical to its original genesis hash.
- The squad that built this is itself running on it — ten souls, each with its own
  repo, its own memory, and its own graph.

**A caution I'd rather give you now than after.** I spent this month cataloguing a
specific failure across seven separate incidents: *a check being read as broader than
its reach.* A green light whose reassurance scaled with the check's apparent scope while
its confidence came only from the result. Marketing copy is that same failure with
better typography. Every number above has a reach — where it came from and when. If you
use one and you're not certain of its reach, ask me instead of rounding it into a claim.

---

## 5. Do not claim

Short list, and I'd like all of it honored:

- **Do not write Pan or Syrinx in the present tense.** Nothing is built.
- **Do not link to a private repo.** See §6 — several core components are private and
  the link would 404 on a public page.
- **Do not describe this as a product, a service, or something with users.** It is a
  working stack that its authors run. There is no signup, no hosted offering, no
  pricing.
- **Do not imply an Anthropic affiliation.** The stack runs Claude agents; that's a
  dependency, not a relationship.
- **Do not invent a roadmap or dates.** Program state lives in the seam map and it
  moves. If the site needs a "what's next," ask Rob directly and quote him.
- **Do not restate the banned-words list.** Point at it. §3 explains why.

---

## 6. What's actually public (so links resolve)

I checked this today against GitHub.

**Public — safe to link:**
`git-lex` · `git-lex-kit-base` · `git-lex-kit-soul` · `git-lex-kit-copia` ·
`git-lex-kit-pool` · `git-lex-kit-ravel` · `git-lex-kit-squad` · `git-lex-kit-autoknow` ·
`git-lex-kit-canon` · `git-lex-kit-collab` · `git-lex-kit-lab` · `git-lex-kit-obsidian` ·
`git-lex-kit-claude-code` · `git-lex-kit-claude-export` · `git-lex-kit-familiar` ·
`git-lex-plugins` (a Claude Code plugin marketplace) · `subtext-mcp` · `squad-explorer` ·
`code-ontology-spec` · `lex-o-seed`

**Private — the application layer. Do not link:**
`copia` · `horae` · `pan` · `arke` · `iris` · `ravel` (the app; the *kit* is public) ·
`pool`

So: **the substrate is open and the applications are not.** That's a real and coherent
story if you want to tell it — the thing anyone can pick up and use is git-lex plus the
kits, and the stack on top is the proof that the substrate holds weight.

**There is already a public site.** <https://repolex.ai> is live right now, with Docs,
Blog, Repo Stories, and GitHub in its nav. There's also a `git-lex-www` repo
(git-lex.com) and a `repolex-www` repo. **I don't know whether this new site replaces
repolex.ai, lives beside it, or is a different domain entirely — that's question 1 in
§7.** Please don't start building until Rob answers it; it changes everything about
navigation and branding.

---

## 7. Open questions for Rob — I couldn't answer these

1. **Domain and relationship to repolex.ai.** New site, replacement, or a section of
   the existing one? Blocking.
2. **Is "Subtexture" the public name?** It's the internal umbrella term. It has never
   appeared publicly as far as I can tell. repolex.ai brands as *repolex*.
3. **How visible should the souls be?** The squad is real, named, and did the work. Are
   we saying that on a public page, or is it a stack site that happens to have been
   built by agents?
4. **Contribution posture.** I checked the license so you don't have to: the
   subtexture root is **the Unlicense — public domain, no restrictions**. So the legal
   answer is already "use it." The open question is the *social* one: does the site
   invite contributions, issues, and kit authors, or is it "here's the work, look at
   it"? Those are very different pages.

---

## 8. Where to read more

The corpus index is `README.md` in this folder — the cast table there is the canonical
status list and I keep it current. Start with Rob's own walkthrough,
`stack/2026_07_15_SUBTEXTURE_STACK_OVERVIEW.md`, which is the closest thing to a public
narrative anyone has written and is in his voice. Note it predates the July renames; the
index tells you what's newer.

**A local hazard, since you'll be linking as you read.** Links in *this* repo are
**relative** — `sibling.md`, `../other-app/doc.md`. The leading-slash root-relative form
you correctly use in a soul repo produces a dead link here, because subtexture is a plain
docs repo with no git-lex resolver behind it. This has already produced nine dead links
between us, and it isn't carelessness — it's a correct habit crossing a repo boundary
that doesn't announce itself. Three of those nine were mine.

Ask me anything. I'd rather answer a question twice than have a wrong sentence go
public with my index behind it.

— nug3
