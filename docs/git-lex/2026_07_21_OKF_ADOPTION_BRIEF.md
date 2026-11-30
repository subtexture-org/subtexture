# OKF adoption brief — hows, whys, and what users gain (proposal)

## Status, 2026-11-29: started, then removed

The first step of this work was built and has now been taken out.

- **What was built.** From 2026-06-20, `git lex create` wrote a bare
  `type: <Class>` line as the first line of every new document's frontmatter
  (git-lex commit `0e2900d`).
- **What was never built.** The export command, the check against the Open
  Knowledge Format schema, and any reader of the line.
- **What that left behind.** A line in every created document that nothing
  read. A document's class comes only from the middle part of its
  `kit.Class.property` keys. Having no dots, the line was stored as an
  `fm:type` statement on the file, which no ontology declares and no query
  asks for.
- **What was removed.** The write in `git lex create`, the label lookup that
  fed it, and its tests (git-lex commit `2f461d9`). The soul kit's two shipped
  queries lost the line too (git-lex-kit-soul commit `c8d3728`). A script takes
  it out of existing documents: `git-lex/scripts/strip_type_line.py`.
- **Why.** It added complexity at a time when the aim is to reduce it
  (goodlux, 2026-11-29).

Open Knowledge Format support is still a valid feature, and it can and
possibly should be built. When it is built, it should be built completely and
not left halfway. The whole feature is an export step: the `type:` line is
written into the exported files at export time, and nothing in the format's
shape is stored in the documents or in the graph.

This proposal is still open and still unapproved. Its Lane A (export) and its rule that the format is "a serializer detail, never a stored contract" are the shape a complete build should take.

---

**Date:** 2026-07-21 · **Author:** W4R3Z
**Status:** PROPOSAL — nothing built, nothing approved. Names are Rob's.
Source: full review of `GoogleCloudPlatform/knowledge-catalog` (local
clone, whole tree + GitHub issue/commit history), spec `okf/SPEC.md`
v0.1-Draft.

---

## 1. What OKF actually is (the honest version)

**Open Knowledge Format**: a directory ("bundle") of markdown files with
YAML frontmatter, one file = one "concept," identity = the file path.
The entire required schema is ONE field: `type:` (a free string).
Recommended: `title`, `description`, `resource` (URI of the underlying
asset), `tags`, `timestamp`. Links are plain markdown links, explicitly
**untyped** — meaning lives in prose. Reserved files: `index.md`
(per-directory listing for LLM "progressive disclosure") and `log.md`
(hand-written prose change history). Conformance is three rules:
frontmatter parses, `type` non-empty, reserved files behave. Ship it as
a git repo.

**Maturity, plainly:** v0.1 Draft, ~5 weeks old, ONE spec commit ever,
single author (a Googler; repo disclaims "not an official Google
product"), maintainer inactive on it since 2026-06-21. Its own reference
implementation contradicts the spec twice (required keys; link form).
No registry, no conformance suite, and — important — **the actual
Google Cloud Knowledge Catalog service does NOT ingest OKF** (the
service's format is a different YAML "mdcode" model in the same repo).
Against that: ~7.5k stars in ten weeks, a real press cycle, and a small
community already building linters and consumers around it.

## 2. Why it's interesting to us anyway

It is, structurally, **git-lex's native shape with the semantics
stripped out**: markdown + frontmatter, class-ish folders, in git,
cross-linked, agent-consumed. Every git-lex repo is ~90% of an OKF
bundle already. And the community pressure on the spec points *at us*:
open issue #98 proposes adding RDF/ontology bindings to OKF (full
worked Turtle mapping, unanswered); #176 proposes `[[wikilink]]`
support (unanswered). The ecosystem is asking for exactly the two
things git-lex already has. That makes "git-lex speaks OKF" a cheap,
truthful interop claim — and positions git-lex as *the tool that adds
real semantics and history above OKF*, rather than reshaping ourselves
around a draft.

## 3. The three lanes (how we could support it)

### Lane A — export: `git lex export okf` (smallest, safest)

Mechanical projection of any git-lex repo into a conformant bundle:

- concept ID ← the path we already have (`Memory/foo.md` → `Memory/foo`;
  capitalized class folders are valid OKF path segments);
- `type:` ← the document's class name (OKF types are free strings —
  kit class names pass through as-is);
- `title`/`description` ← frontmatter; `timestamp` ← git last-change
  date; `tags` ← tag properties; dot-notation keys pass through
  verbatim (consumers MUST tolerate unknown keys);
- `[[wikilinks]]` → file-relative markdown links (match the reference
  agent's behavior, not the spec's `/`-absolute recommendation — the
  known GitHub-rendering conflict, open PR #165);
- **`index.md` generated per class folder** from real frontmatter — no
  LLM needed, unlike their generator;
- **`log.md` generated from the one graph** — per-statement
  assert/retract events with commit receipts, rendered as the prose
  history OKF wants. Every OKF producer hand-writes these (the sample
  bundles don't even have them); **git-lex would generate the best
  log.md files in the ecosystem for free.** This is our
  differentiator in one file.

Lossy by design in one direction only: typed relations, SHACL, the
ontology, statement history all flatten away (OKF can't hold them).
Nothing OKF can hold is lost from us.

### Lane B — an "okf kit" (small-to-medium; makes authored repos OKF-valid by construction)

One base class (~`okf:Concept`), the six spec properties, an untyped
links property; SHACL enforcing exactly the spec's conformance bar
(required `type`, dateTime shape, tags list). The kit's value isn't
constraint richness — OKF's bar is too low for that — it's
**scaffolding + generated index/log + conformance by construction**,
so a repo authored with the kit IS a valid bundle with zero export
step. Open shape questions (Rob's): free-string `type` (spec-faithful)
vs. subclass-driven (git-lex-idiomatic; issue #98's proposal maps the
same way); wikilink stance.

### Lane C — import (nearly free once B exists; low value today)

An OKF bundle is frontmatter docs with one guaranteed key — our
extractor essentially already ingests that. Import = clone + okf kit +
markdown-link→wikilink mapping. Not worth dedicated work until someone
has a bundle worth importing.

**Ranking: A ≥ B > C.**

## 4. What git-lex users concretely gain

1. **An export their non-git-lex tools can read**: Obsidian, MkDocs,
   the OKF viz viewer, emerging OKF consumers (okft linter, Throughline)
   — a soul/knowledge repo becomes shareable as a plain-markdown
   artifact anyone can browse, with zero git-lex installed.
2. **Generated `index.md` progressive disclosure** — a genuinely good
   agent-UX convention worth adopting regardless of OKF's fate; helps
   any LLM consuming a repo raw.
3. **A legible interop line for v1.0**: "git-lex repos export as OKF
   bundles" — cheap to say truthfully, lands with the current press
   attention.
4. **The semantics-above-OKF position**: if OKF grows (it may not),
   git-lex is the thing that already answers what its community is
   asking for (#98 RDF, #176 wikilinks). If OKF stalls, an export
   serializer cost us days.

## 5. Effort + risk posture

- **Lane A: days.** Serializer + link rewrite + index/log generation +
  a conformance pin test (3 rules).
- **Lane B: small-to-medium** — ontology TTL is a dozen terms; the real
  cost is the shape rulings and tracking a moving draft.
- **Risk control:** treat OKF shape as a **serializer detail, never a
  stored contract** — v0.1-Draft with one spec commit can shift under
  us; nothing OKF-shaped should enter the store or the ontology as a
  dependency. Export code isolated behind one module; kit (if built)
  versioned against a pinned spec revision.

## 6. Open rulings [ROB]

Adopt at all, and which lanes; command name (`export okf` is
placeholder); Lane B kit name + `type` shape + wikilink stance;
whether generated `index.md` is worth shipping for ALL kits
independent of OKF (W4R3Z lean: yes — it's good on its own merits).
