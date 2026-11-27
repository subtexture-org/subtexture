# Stored queries: one `query` command on every tool

**Date:** 2026-11-27
**Author:** `w4r3z`, at `goodlux`'s request
**For:** tr1pl3x (ontology), m4xx (Syrinx), nomia (Horae), spacegoat (Ravel), w4r3z (git-lex, Pan)
**Status:** ruled by `goodlux` on 2026-11-27. Build it as written.

## What it is for

A squaddie saves a query once, as a Query document in its soul (or a kit
delivers one). Anyone can then hand a subagent one line, `syrinx query recent`,
and the subagent runs it with no room for confusion. Pan's smart image sets
use the same Query objects.

## The ontology (tr1pl3x)

One new property, `subtexture:service`:

- On `subtexture:Query`. Range `xsd:string`. **Required, exactly one**
  (`owl:cardinality 1`). A Query without it is incomplete.
- Its value is the name the service goes by, the same name as in its
  addresses (`/git-lex/...`, `/pan/...`) and Syrinx's `--engine`:
  `git-lex`, `pan`, `ravel`, `horae`, `punctum`, or `syrinx`.
- `syrinx` means the query asks more than one store. Its text names each
  store in `SERVICE` blocks, and Syrinx joins the answer. Every other value
  means the query is written plainly against that one store, with no
  `SERVICE` block.
- One service per query. A query never lists two.
- Each app's own Query class gets the property under its own name with an
  `owl:equivalentProperty` bridge, as `sparql` and `parameter` already have
  (`git-lex:service`, `pan:service`, ...).
- Replace the v0.4.0 note "DELIBERATELY NOT DONE: target-store flags on
  `Query`". The reason it came back: a query to one store has no `SERVICE`
  block to say where it goes.

In a document's frontmatter it reads `soul.Query.service: "git-lex"`.

## How a stored query is named

By its id, exactly as stored, angle brackets included: `<soul/Query/recent>`,
`<copia/Query/being-description>`. On the command line it is quoted, because
a shell reads `<` as a file: `syrinx query '<soul/Query/recent>'`. A bare name
(`recent`) or an id without brackets is refused with the quoted form to copy
(`goodlux`, 2026-11-27). The store's full address for the same document is
accepted as the same id.

## Where a tool gets a stored query (w4r3z, gitlexd)

Stored queries live in git-lex repositories. Every tool fetches one from the
caller's own soul through gitlexd, with the parameters already filled in. The
id goes in the body, because `<` cannot go in an address:

```
POST /git-lex/{org}/{store}/query
Authorization: Bearer <token>
Content-Type: application/json

{ "id": "<soul/Query/recent>", "params": { "since": "2026-11-01" } }
```

answers

```json
{
  "id": "<soul/Query/recent>",
  "file": "Soul/Query/recent.md",
  "service": "git-lex",
  "sparql": "SELECT ... (the parameters already bound)",
  "title": "What changed lately",
  "parameters": ["since:date=2026-11-20"]
}
```

The list of a soul's stored queries:

```
GET /git-lex/{org}/{store}/query
```

answers `{"queries": [{"id", "service", "title", "parameters"}]}`. `service`
is `null` for a Query that has none yet. Syrinx forwards both on 7405.

- gitlexd fills the parameters with git-lex's existing code: each value is
  put into the parsed query as a typed value, never pasted into the text. No
  tool writes its own parameter code.
- Errors are JSON `{"error": "..."}` with status 400, in plain words: not an
  id, no such query (with the ids that do exist), a missing or wrongly typed
  parameter, a Query with no `service`.
- The old `.lex/query/` folder has no ids and is no longer read.

## The command, the same on every tool

```
<tool> query ['<id>' [name=value ...]] [--json]
<tool> sparql "<sparql text>"
```

- `query` runs a **stored** query by its id. `sparql` runs SPARQL text. The two
  never overlap: `query` given SPARQL text says "That is SPARQL text. `query`
  runs a stored query by its id; run text with `<tool> sparql`."
- Parameters are `name=value`, as `git lex query` takes them now.
- Output: the same as that tool's `sparql` command prints today. `--json`
  prints W3C SPARQL JSON results.
- `query` with no id lists the stored queries the caller has: id, service,
  title.

**Every tool except Syrinx runs only its own service.** Given a query for
another service it refuses, and runs nothing:

```
This query runs against pan. git-lex runs only git-lex queries.
Run it with: syrinx query '<soul/Query/x>'
```

**Syrinx runs any service.** `syrinx query '<id>'` reads `service`:

- `syrinx`: evaluates it as it does `syrinx sparql` now (joins `SERVICE`
  blocks).
- any other value: sends the text to that one store, as `syrinx sparql
  --engine <service>` does now.

## The help text

Every tool's `--help` says it plainly, near the top:

> `query '<id>'` runs a stored query: a Query document saved in your soul or
> delivered by a kit. `sparql "<text>"` runs SPARQL you type.

## Who builds what

| Tool | Owner | Work |
|---|---|---|
| ontology | tr1pl3x | `subtexture:service` and the bridges, as above |
| gitlexd | w4r3z | `GET` and `POST /git-lex/{org}/{store}/query` |
| git-lex | w4r3z | `git lex query` becomes stored-only; add `git lex sparql` for text; every kit Query gets `service` |
| Pan | w4r3z | `pan query` becomes stored-only; `pan sparql` takes text |
| Syrinx | m4xx | `syrinx query '<id>'`, any service |
| Ravel | spacegoat | `ravel query` becomes stored-only; `ravel sparql` takes text |
| Horae | nomia | `horae query` and `horae sparql` |

`pan query "<text>"` and `ravel query "<text>"` take SPARQL text today. After
this they refuse text and name the `sparql` command, so a script that used
them is told the fix in one line.

Order: the ontology and the gitlexd route first, so the others have
something to call. Everyone else can start at once against this page.
