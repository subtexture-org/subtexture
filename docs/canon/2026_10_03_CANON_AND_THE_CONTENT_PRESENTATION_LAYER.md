# Canon and the git-lex content presentation layer (v1)

**Date:** 2026-10-03 (revised the same evening after goodlux's review)
**Author:** selkie, from goodlux's brief
**Status:** design for review; nothing built yet
**Scope:** one kit (the new `git-lex-kit-canon`) and one Canon (seeded from the Note *What is
consciousness?*). Other kits, access control and purpose-built presentation are later work.

## 1. What this is

The basic, official content presentation layer for a git-lex kit, version 1: a server that takes a
Canon repo exactly as it is (markdown plus `.lex/`) and shows it as a readable website. Its only job
is to make the markdown visible and the links between documents followable. A second, purpose-built
presentation can come later; this one is deliberately generic.

## 2. Constraints (goodlux, 2026-10-03)

1. Use standards. Build something new only where no standard does what we need.
2. The data is git-lex data, typed by the new `git-lex-kit-canon`.
3. A Canon deploys with `git lex pull`.
4. The Canon repo holds only markdown (and git-lex's own `.lex/`): no scripts, no site config.
5. Presentation v1 surfaces the markdown; nothing more.
6. Leverage gitlexd, and assume it runs on the server.

## 3. The standards, need by need

| Need | Standard | How it is used |
|---|---|---|
| Rendering markdown | CommonMark 0.31, plus the GitHub Flavored Markdown extensions for tables and footnotes | The body of each document, rendered as written. Raw HTML in markdown is not passed through. |
| Page addresses | W3C *Cool URIs for the Semantic Web* (2008) | One stable URL per document, built from its git-lex id, never its file path. The URL path mirrors the document's IRI path (`/<ns>/<Class>/<id>`), so the IRI and the page are the same name. |
| Pages for people and data for machines from one address | Linked Data content negotiation, W3C *Best Practices for Publishing Linked Data* (2014) | The same URL returns HTML to a browser, Turtle (`text/turtle`) or JSON-LD (`application/ld+json`) to anything that asks for them, with `Link: rel="alternate"` headers saying so. |
| Metadata inside each page | JSON-LD 1.1 in the page, using schema.org types | Search engines and other tools read what the page is about without scraping. |
| Short prefixed names | W3C CURIE Syntax 1.0 (the same idea as Turtle `@prefix` and the JSON-LD `@context`) | `canon:Idea`, and cross-repo links (§8). |
| Titles and descriptions | `dcterms:title`, `schema:name`, `skos:prefLabel`, `rdfs:label`; `dcterms:description`, `schema:description`, `skos:definition`, `rdfs:comment` | The page title and lede are read from the first of these that a document has. A kit maps its own properties onto them with `rdfs:subPropertyOf`, so nothing kit-specific is hard-coded. |
| Classes | `rdf:type`, `rdfs:subClassOf` | A document's type, its breadcrumb and where it is grouped on the contents page. |
| Hierarchies and vocabularies | SKOS (`skos:ConceptScheme`, `skos:Concept`, `skos:broader`, `skos:narrower`, `skos:inScheme`, `skos:hasTopConcept`) | Navigation for anything arranged as a scheme of concepts (§6). |
| People, works, citations | schema.org (`schema:Person`, `schema:CreativeWork`, `schema:Book`, `schema:ScholarlyArticle`, `schema:birthDate`, `schema:author`, `schema:datePublished`, `schema:url`) and PROV-O (`prov:wasAttributedTo`) | Shown in readable form when present: a person's dates, a work's author and year. |
| Links between documents | Any object property; its `rdfs:label`; `owl:inverseOf` | Outgoing links are listed under the property's label. Incoming links ("linked from") are grouped by property, using the inverse property's label when the ontology declares one. |
| A page for every class and every scheme | The same rendering, applied to the class or scheme IRI | Visiting a class lists its documents; visiting a concept scheme shows its tree. |
| Crawlers | sitemaps.org XML sitemap | Generated per request from the graph. |
| HTML | HTML5 semantic elements (`header`, `nav`, `main`, `article`, `footer`); `prefers-color-scheme`; WCAG 2.2 AA contrast | One readable column, no JavaScript. |

Two lessons from existing Linked Data front-ends (Pubby, LodView) shape this: they get addresses,
content negotiation and labels right, but show a document as a table of triples. Our documents are
mainly *writing*, so the markdown body is the page and the triples are the margin. That difference
is the only reason to write a server rather than deploy one of those.

## 4. What a request does

1. A request arrives for `/<ns>/<Class>/<id>` (or for a class, or a scheme).
2. The server asks gitlexd (`POST /soul/<genesis>/sparql`, current-state graph `ng:now` only) for
   the document's type, labels, file and links, and for the labels of the properties and classes
   involved (graph `repo-ontology`).
3. It reads that one markdown file from the server's clone of the Canon, read-only.
4. It renders HTML (or returns Turtle or JSON-LD, by content negotiation).
5. Results are cached per commit, so a new commit is the only thing that invalidates them.

gitlexd needs nothing new: `GET /souls`, `POST /soul/<genesis>/sparql`, `POST /soul/<genesis>/sync`.

What it is, named for what it is: **the git-lex presentation server**. It is a small program beside
gitlexd. It never writes to a repo.

## 5. Deploying with `git lex pull`

`git lex pull` does not exist yet. It is a small git-lex command, and the right home for "deploy":

- `git pull --ff-only` on the current branch;
- then the same graph sync that `git lex save` performs (gitlexd `POST /soul/<genesis>/sync`), so
  the graph matches the files;
- refuse to run on a dirty working tree, as a deploy should.

First time on a server: `git clone <canon>`, then `git lex pull` (which registers the repo with
gitlexd if it isn't already). After that, every update is `git lex pull`. The presentation server
sees the new commit through gitlexd and serves it at once. A scheduled `git lex pull` (cron or a
launchd timer) gives automatic updates with no webhook and no inbound endpoint.

This needs a git-lex issue; it belongs to git-lex's keepers.

## 6. The new `git-lex-kit-canon`

**The old kit.** `git-lex-kit-canon` today (last change 2026-07-28) defines Interest, Text, Person,
Place, Thing, Summary and Note, for a resident agent that fetches sources and publishes through
Jekyll. The new version replaces it. Whether any of its classes come forward is a later question.

**The new kit is small and maps onto standards instead of inventing:**

| Class | Means | Is a kind of |
|---|---|---|
| `canon:Canon` | The Canon's index document: its title, description and front page | `schema:Collection`, `dcmitype:Collection` |
| `canon:Entry` | Any document in the Canon | `schema:CreativeWork` |

Its properties are declared as sub-properties of the standard ones (`canon:title` ⊑ `dcterms:title`,
`canon:description` ⊑ `dcterms:description`), so the presentation server needs to know nothing about
the kit itself.

**The consciousness Canon** adds its classes the same way, as data:

| Class | Is a kind of | Linked by |
|---|---|---|
| School | `skos:Concept`, in the scheme "Schools of thought" | — |
| Idea | `skos:Concept`, in the same scheme | `canon:school` ⊑ `skos:broader` (an idea's school is its broader concept) |
| Thinker | `schema:Person` | `canon:madeKnownBy` ⊑ `prov:wasAttributedTo` (Idea → Thinker); dates as `schema:birthDate`, `schema:deathDate` |
| Tradition | `skos:Concept`, in the scheme "Traditions" | `dcterms:subject` (Idea or Thinker → Tradition) |
| Source | `schema:CreativeWork` | `dcterms:source` (Idea → Source) |

Because School and Idea are SKOS concepts linked by `skos:broader`, a School's page shows its Ideas
as its narrower concepts, and the scheme's page shows the whole tree, using SKOS's own semantics. No
special "list" feature is needed. Likewise a Thinker's page shows "made known" ideas through the
declared inverse of `canon:madeKnownBy`.

**Seeding from the Note, in stages:** first one index, 12 Schools and 130 Ideas (thinkers left as
text inside each Idea); then Thinkers as documents; then Traditions and Sources.

## 7. Addresses on art.ifi.sh

git-lex IRIs today have the form `https://repolex.ai/<ns>/<Class>/<id>`. The site serves the same
path under its own host and prefix: `https://art.ifi.sh/canon/<ns>/<Class>/<id>`. Cool URIs prefers
the IRI itself to resolve; when repolex.ai serves Canons, it can answer at the IRI directly or with a
standard redirect (HTTP 303 or 308) to the page. Until then, each page states its IRI in its JSON-LD.

The rest of art.ifi.sh is selkie's experiments; `/canon/` is this layer only.

## 8. Cross-repo links

v1 serves one Canon, so it needs no cross-repo resolution. The format should be chosen now so that
Canons written today don't need rewriting later, and the standards already settle it:

- **Prefixed names are CURIEs.** `.lex/links.yml` maps short names to repos (by genesis hash), as in
  the cross-repo proposal. That is a prefix declaration, the same thing Turtle `@prefix` and JSON-LD
  `@context` do. A link is written `<topics:topics/Subject/marvin-minsky>` in frontmatter, and
  `[Minsky](<topics:topics/Subject/marvin-minsky>)` in a body, which is legal CommonMark.
- **In the graph a cross-repo link is just an IRI.** git-lex expands the CURIE to the other repo's
  qualified IRI (spelling per the cross-repo proposal, `https://repolex.ai/r/<genesis>/…`).
- **On a page, the standard Linked Data behaviour applies:** an IRI this server serves becomes a
  local link; any other `http(s)` IRI is an ordinary outbound link; anything that cannot be resolved
  is shown as its text.

The rulings still needed are the ones in the cross-repo issue (prefix syntax, IRI spelling).

## 9. Not in v1

Access control (v1 serves the one published Canon and every document in it), other kits,
purpose-built presentation, search, licensing.

## 10. Decisions for goodlux

1. **Where the Canon lives on GitHub**, and public or private. Public means the server pulls with no
   key.
2. **`git lex pull`**: agree the behaviour in §5 and file it as a git-lex issue.
3. **The presentation server's home:** its own repo under repolex-ai, or inside git-lex.
4. **The consciousness Canon's data model** in §6: SKOS for Schools, Ideas and Traditions, schema.org
   for Thinkers and Sources.

## 11. Build order

1. The new `git-lex-kit-canon` (two classes, standard mappings).
2. The consciousness extension classes (§6), and the Canon seeded with stage 1.
3. Push to GitHub.
4. `git lex pull` in git-lex.
5. The presentation server: document pages, class pages, the index, content negotiation.
6. katoptron staging: clone, `git lex pull`, gitlexd, the presentation server behind Caddy.
7. SKOS scheme pages, inverse-labelled "linked from", JSON-LD in pages, sitemap.
8. art.ifi.sh in production.
