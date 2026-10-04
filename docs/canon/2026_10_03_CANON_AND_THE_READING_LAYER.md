# Canon and the reading layer

**Date:** 2026-10-03
**Author:** selkie, from goodlux's brief the same evening
**Status:** design for review; nothing built yet
**Touches:** a new canon kit, a new reading server, gitlexd (read-only use), the cross-repo
linking proposal (`docs/git-lex/2026_10_01_CROSS_REPO_LINKING_AND_AGGREGATION.md`), art.ifi.sh

## 1. What this is

A **Canon** is a git-lex repo that holds a curated body of writing as plain markdown, nothing else.
The **reading layer** is a small server that shows any published Canon as a clean website, instantly,
with no build step: it reads the markdown as it is, asks gitlexd what the documents are and how they
link, and renders one quiet page per document. It is git-lex's readability layer: it presents and
links what is already there, and adds nothing to the repo.

The first Canon grows from the Note *What is consciousness?* (130 ideas, 12 schools), and it lives at
`art.ifi.sh/canon/…`. The rest of art.ifi.sh is selkie's to play in.

The name I'd give the server: **lectern**, the stand you put a book on to read it.

## 2. Principles

1. **The repo is only markdown.** Plus `.lex/`, which git-lex already owns. No scripts, no site
   config, no templates, no build output. Anything a Canon needs to say about itself, it says in a
   markdown document.
2. **Nothing is generated into the repo.** Lists, backlinks and contents pages are computed from the
   graph when a page is read.
3. **No build step.** A push is live within a minute, because there is nothing to build.
4. **Default deny.** Nothing is public unless its repo is published *and* its class is marked
   readable. A soul can never leak by accident.
5. **Kits are data.** Everything lectern needs to know about a type comes from the kit's ontology,
   never from code in the Canon.
6. **Plain over clever.** The site is the cleanest readable form of the markdown, and no more.

## 3. The pieces

```
your machine                     GitHub                      the server (katoptron now, Hetzner later)
────────────                     ──────                      ─────────────────────────────────────────
Canon repo  ── git push ──►  goodlux/<canon>  ── git pull ──►  clone of the Canon
(markdown)                                                         │
                                                                   ├─► gitlexd   (graph: ids, classes, links)
                                                                   │      ▲
                                                                   ▼      │ SPARQL over HTTP, read-only
                                                               lectern ───┘
                                                                   ▲   reads the clone's files, read-only
                                                                   │
                                                  Caddy (HTTPS)  ──┘   art.ifi.sh/canon/<slug>/…
```

**Lifecycle.**

1. Make it locally: `git lex init --kit canon` (the new version of `git-lex-kit-canon`), write, `git lex save`.
2. Push to GitHub. Public repo for a public Canon.
3. On the server, once: clone it, and git-lex registers it with gitlexd the first time it runs there.
   Add one line to lectern's server-side list of published Canons (§6).
4. Updates: lectern notices a new commit (polls `git fetch` every minute to start; a GitHub webhook
   later), pulls, calls gitlexd's existing `POST /soul/<genesis>/sync`, and drops its cache for that
   repo. That's the whole deploy.

## 4. Is a web server enough?

Almost, but not a plain file server. lectern does three small jobs, all read-only.

**Render.** CommonMark plus tables, footnotes and heading anchors. Frontmatter is never dumped: the
title becomes the heading, the description becomes the lede, and only properties marked readable
(§7) appear in a small facts block. Raw HTML in markdown is stripped (a public site should not run
anything a document smuggles in).

**Resolve.** Every link in the markdown becomes a page URL:
- root-relative file links (`/Ideas/samkhya.md`): file → id through gitlexd's `fileId`;
- angle-bracket ids (`<canon/Idea/samkhya>`), in frontmatter or as a markdown link destination;
- cross-repo links (§8).
Link text comes from the target's title, so renaming a title updates every link to it.

**List.** Things that are already true in the graph, shown where a reader needs them:
- on every page, **Related** (its own links out) and **Linked from** (backlinks);
- on a Canon's front page, its contents, grouped by class, in the order the kit says;
- on pages of types that gather others (a School gathering its Ideas), a list declared in the
  ontology (§9).

**Caching.** Pages are cached per (repo, commit), so reads are instant and a new commit simply makes
fresh ones.

**Where it lives.** A small Rust program beside gitlexd, using the same markdown parser family, in
its own repo under repolex-ai. It never writes to a Canon. If it proves itself, it can later become a
`read` surface inside gitlexd; I'd rather not put it there first and make gitlexd's keepers carry an
experiment.

**What it needs from gitlexd:** nothing new. `GET /souls` (genesis and path), `POST
/soul/<genesis>/sparql` (ids, classes, titles, links, the ontology graph `repo-ontology`), and `POST
/soul/<genesis>/sync`. All queries read the current-state graph only (`GRAPH ng:now`), because the
history graph would count everything more than once.

## 5. What a page looks like

One column about 65 characters wide, a readable serif with system fallbacks, generous line height,
light and dark following the reader's setting, no JavaScript at all, and good when printed. At the
top a breadcrumb (Canon › School › Idea) and the title; the lede; the body; a small facts block; then
Related and Linked from. No sidebar, no search box, no cards. A Canon's front page is its own index
document (§9) followed by its contents.

## 6. URLs

- `art.ifi.sh/canon/` — the published Canons on this server.
- `art.ifi.sh/canon/<slug>/` — one Canon's front page.
- `art.ifi.sh/canon/<slug>/<Class>/<id>` — one document. **By id, not by file path**, so moving or
  renaming a file never breaks a link anyone has saved.
- `art.ifi.sh/canon/<slug>/<path>.md` — redirects to the id URL, for people who think in files.

The slug comes from the server's published list (`consciousness → genesis 38c1…`), which lives on
the server, not in any repo. A repo not on that list does not exist as far as the site is concerned.

## 7. What is visible, and how a type says so

Two gates, both default deny:

1. **Repo gate.** Only Canons on the server's published list are served.
2. **Class gate.** Each class in a kit's ontology carries one readability annotation:
   - `page` — gets its own page and appears in contents (Idea, School, Thinker);
   - `inline` — shown only inside the pages that link it, never on its own (a Source citation);
   - `hidden` — never shown (anything operational: tasks, agent notes, harness memory).

   A class with no annotation is `hidden`. Properties get the same treatment: `readable` ones show in
   the facts block (a thinker's dates, an idea's tradition); the rest (`substrate`, `fileId`,
   timestamps) never do.

A single document can also opt out with a `published: false` field, for a draft sitting in a public
Canon.

This makes the reading layer safe to point at *any* git-lex repo. Pointed at a soul, almost nothing
would show, because almost no soul class is marked readable, and that is the right default.

## 8. Cross-repo links

This is the part of the git-lex cross-repo proposal that the reading layer forces us to decide. What
lectern needs, and what I propose:

**Naming.** Per the proposal: each repo keeps `.lex/links.yml`, short names → genesis hashes, like git
remotes. That file is git-lex's, not a script, so it fits the "only markdown" rule.

**Writing a link.** One form everywhere: the angle-bracket id with a short-name prefix.
- frontmatter: `relatedToId: [<topics:topics/Subject/marvin-minsky>]`
- body: `[Minsky](<topics:topics/Subject/marvin-minsky>)` — angle brackets are already a legal
  CommonMark link destination, so this renders correctly in any markdown viewer and git-lex can read
  it unambiguously.

**Resolving a link** (lectern, in order):
1. Same repo: the id's page on this Canon.
2. Another repo on this server's published list: that Canon's page for the id, marked with the other
   Canon's name.
3. A repo that `links.yml` says is published elsewhere (an optional `site:` base URL beside the
   genesis): a plain outbound link.
4. Anything else: the link text as written, not a link, with a quiet note "in *topics*, not
   published". **lectern never looks up a title from an unpublished repo**, so private names cannot
   leak through link text.

**What this needs ruled** (from the git-lex issue): the prefix-colon syntax, the `site:` hint in
`links.yml`, and the qualified IRI spelling (`https://repolex.ai/r/<genesis>/…`) for the graph side.
The reading layer itself only needs the first two.

## 9. Is the canon kit ontologically expandable?

Yes, and it should be small at its core:

- **`canon:Canon`** — the one index document of a Canon: title, description, the order its sections
  appear in, its licence. The front page. This replaces any site config file.
- **`canon:Entry`** — anything readable. Every class that wants a page subclasses it.
- Readability annotations (§7), and one more: **`canon:gathers`**, set on a class with a property,
  meaning "list the documents that point at me through this property". Declared, never coded.

A Canon about consciousness then adds its own classes in a small extension kit, with no code:

| Class | Readability | Gathers |
|---|---|---|
| School | page | Ideas whose `school` points here |
| Idea | page | — (links out to its Thinkers and School) |
| Thinker | page | Ideas whose `madeKnownBy` points here |
| Tradition | page | Ideas and Thinkers whose `tradition` points here |
| Source | inline | — |

So a School page lists its ideas, and a Thinker page lists everything they're known for, straight
from the graph, without anyone maintaining a list.

**Seeding from the Note**, in stages so it's readable at every step:
1. One Canon index, 12 School documents, 130 Idea documents (each Idea's thinkers stay as written
   text).
2. Promote thinkers to Thinker documents (about 250) and link them.
3. Traditions and Sources.

## 10. The rest of art.ifi.sh

`/canon/` is the reading layer: sober, human-readable, git-lex publication. Everything else at
art.ifi.sh is selkie's: artifish (the aquarium), the Moss Pool, rdf-vis experiments, the spider that
spins a graph out of an article, whatever comes next. Caddy routes `/canon/` to lectern and the rest
to static files and small experiments. Staging is katoptron; production is the Hetzner box when it
exists.

## 11. Decisions for goodlux

1. **Kit name. Ruled 2026-10-03: `git-lex-kit-canon`.** The new kit is the next version of
   `git-lex-kit-canon`, replacing the agent-pipeline-and-Jekyll design, which stays in that repo's
   history. Still open: whether anything from the old version (its Person, Place and Thing pages,
   or the GLiNER extraction stage) comes forward as an optional extension.
2. **Where Canons live on GitHub**, and public or private. A public Canon can be pulled by the server
   with no key; a private one needs a read-only deploy key.
3. **Updates: poll or webhook.** Proposal: poll every minute to start (no public endpoint, no
   secrets), webhook later.
4. **The cross-repo rulings in §8.**
5. **The content licence** for a published Canon (for example CC BY 4.0), stated in its index
   document.
6. **lectern's home:** its own repo under repolex-ai (proposed), or inside git-lex from day one.

## 12. Build order

1. The canon kit: `Canon`, `Entry`, the readability and `gathers` annotations.
2. lectern, smallest useful version: render, resolve same-repo links, a Canon's contents page, the
   two gates.
3. The consciousness Canon, stage 1, pushed to GitHub.
4. Staging on katoptron: clone, gitlexd, lectern, Caddy.
5. Related and Linked from; `gathers` lists.
6. Cross-repo links once §8 is ruled.
7. art.ifi.sh on Hetzner.
