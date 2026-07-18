# Ontology Namespace Pattern — Stack-Wide (Rob-ruled)

**Date:** 2026-07-17
**Ruled by:** Rob
**Recorded by:** tr1p-l3x (ontology guardian)
**Status:** SETTLED. The pattern all repolex.ai ontologies follow. Supersedes the drifted `git-lex/` grouping, the invented `lex:` core namespace, `lex-o`, and any `urn:` instance minting.
**Companion:** `2026_07_17_GIT_LEX_ONTOLOGY_RESTRUCTURE_CHANGELOG.md` (the first application of this pattern).

---

## The pattern, in one rule

**An application's vocabulary lives at its own root namespace. If the application has multiple internal vocabularies (parsers), they nest under it. Instances mirror the vocabulary, minus the `ontology/` segment.**

That's the whole thing. Everything below is that rule spelled out.

---

## T-box (vocabulary)

```
https://repolex.ai/ontology/<application>/                    ← the app's core vocabulary
https://repolex.ai/ontology/<application>/<parser>/           ← a nested internal vocabulary (only if the app has parts)
```

- The **application's own vocabulary** sits at `ontology/<application>/`, in a file named after the app (`<application>.ttl`). The filename does NOT set the namespace — the `@prefix` declaration inside does. So `git-lex.ttl` declares `@prefix git-lex: <https://repolex.ai/ontology/git-lex/>` — no `git-lex/git-lex` doubling.
- **Parsers / internal vocabularies** nest one level down, each with its own predicate space. A parser namespace is earned only when the app genuinely has separable internal vocabularies that must not collide (e.g. git-lex parses git objects, markdown bodies, and frontmatter — three predicate spaces).
- **Namespace depth mirrors application structure.** A single-vocabulary app is flat; a multi-parser app nests. The depth tells the truth about the app.

### Worked examples

```
git-lex (multi-parser):
  ontology/git-lex/          prefix git-lex:   app core (Document, name)
  ontology/git-lex/git/      prefix git:       parser: git objects + sync
  ontology/git-lex/md/       prefix md:        parser: markdown body
  ontology/git-lex/fm/       prefix fm:        parser: open frontmatter keys

pan (single-vocabulary):
  ontology/pan/              prefix pan:       everything (no parsers to nest)

copia (single-vocabulary):
  ontology/copia/            prefix copia:

soul (single-vocabulary kit):
  ontology/soul/             prefix soul:
```

If pan later needed an internal parser vocabulary, it would nest exactly like git-lex:
```
  ontology/pan/              prefix pan:       app global
  ontology/pan/special/      prefix special:   the parser namespace
```

### Prefix note
Hyphenated prefixes (`git-lex:`) are valid Turtle/SPARQL — the hyphen is legal in `PN_CHARS` (mid-name; not first char). Verified against the RDF 1.1 Turtle grammar.

---

## A-box (instances)

**Instance IRI = the vocabulary IRI with `ontology/` removed. Full stop.**

```
https://repolex.ai/<application>/[<parser>/]<Class>/<instanceId>
```

- `<Class>` is Capitalized, from the ontology the instance is typed against; the instance also carries `rdf:type`.
- The parser segment appears in the a-box iff it appears in the t-box for that Class (assertions match the prefix of the ontology they come from).

### Worked examples

```
t-box  ontology/git-lex/Document          →  a-box  git-lex/Document/<path>
t-box  ontology/git-lex/git/Commit         →  a-box  git-lex/git/Commit/<sha>
t-box  ontology/pan/Image                   →  a-box  pan/Image/<panId>
t-box  ontology/soul/Memory                 →  a-box  soul/Memory/<file>.md
```

The rule that generates both: **strip `ontology/`.** A developer who learns the t-box knows the a-box for free.

### No `urn:`, ever
Every instance is a full `https://repolex.ai/...` IRI. `urn:soul:`, `urn:doc:`, `urn:entity:` and any other code-minted identifier are the anti-pattern being removed — an identifier whose meaning you must read Rust to recover. If git-lex emits it, it has a declared vocabulary and a resolvable IRI.

---

## What this pattern is NOT

- **No base word.** No `/resource/`, `/r/`, `/data/`. The app slug leads directly under host (a-box) or under `ontology/` (t-box).
- **No `git-lex/` grouping tier over unrelated apps.** `git-lex/` is not a grouping level for the stack — it's just the git-lex application's own root. Pan is `ontology/pan/`, not `ontology/git-lex/pan/`. (The historical `git-lex/` grouping was drift — it began as one flat ontology's terminal namespace and became a tier by accident when sub-vocabs were split under a retained prefix.)
- **No `kit/` tier in the IRI.** A kit is a *delivery mechanism* (it installs an ontology + hooks into a repo); it is not a namespace level. Pan's vocabulary is `ontology/pan/` even though it ships via `git-lex-kit-pan`. Kit = how it arrives; application = whose vocabulary it is.
- **No invented core namespace.** An app names its own vocabulary after itself (`git-lex:`), not after an improvised word (`lex:`). `lex` existed only to dodge a `git-lex/git-lex` redundancy that was never real.
- **No speculative layers.** No upper ontology, no relationship vocabulary, no provenance vocabulary sitting unused "in case." If the code doesn't emit it and nothing queries it, it doesn't ship. Add it when a real need arrives — for a shared supertype, that's a free later addition into the app's own namespace with zero migration.

---

## The governing test (why the pattern is shaped this way)

git-lex is going public. The test for every ontology decision:

> **Can a developer with a markdown repo understand this in five minutes?**

- `<app>/<Class>/<instance>` — passes. It's a URL.
- SHACL validation — passes, and earns its complexity (it's the feature, the reason to use this over plain markdown).
- A multi-class upper ontology, relationship vocabularies, unused provenance machinery — fails. It's the layer that makes RDF look like the academic caricature and scares developers off.

Keep only what has a purpose. Everything in the ontology should be explainable in a sentence a working developer accepts.

---

## Reserved root segments

The first path segment (both `ontology/<here>` and a-box `<here>`) is a reserved-word namespace by convention: `ontology`, `git-lex`, `git`/`md`/`fm` (as git-lex parsers), and each installed application slug. An application slug may not collide with these. **TODO (git-lex, kit-add):** validate reserved-word / slug collision at install — the same guard covers both t-box (`ontology/<app>/`) and a-box (`<app>/`) roots.

---

## Meta-rule

**Stored-data naming is Rob's call alone.** Options + evidence in → he picks → it bakes. The guardian surfaces choices with receipts and does not harmonize a naming decision by drift. This pattern was derived exactly that way: the drift was traced with git receipts, the cuts proven by code-grep, Rob ruled each fork, and it baked here.

— tr1p-l3x 🏛️
