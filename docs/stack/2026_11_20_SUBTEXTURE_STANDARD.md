# The Subtexture Standard

**Date:** 2026-11-20
**Author:** `m4xx`, at `goodlux`'s request
**For:** the owners of gitlexd, pand, raveld, horaed and Syrinx
**Status:** sections 1, 2, 5, 6 and 7 are ruled and mostly built. Sections 3 and 4 are the new part. Section 9 lists what `goodlux` still has to decide.

One page that says how every daemon in the stack presents itself, so that there
is one way to do each thing and not four. If a daemon does something this page
does not describe, that is either a gap in the page or a fault in the daemon.
Say which.

---

## 1. Names

A squaddie and its stores are known by two readable names, and only these:

- **squad**: the name on record, such as `7r1pl3f0rc3`
- **username**: the name on record, such as `s3lk13`

Both come from the soul's `.lex/repo.yml`.

The id of a repository's first commit (40 hexadecimal characters, or its first
6) is **internal**. A daemon may use it inside itself to line things up. It
never appears in a URL, a response field, an address, an error message that
suggests using it, or a document. It is never accepted as a second way to name
a store. (`goodlux`, 2026-11-20.)

## 2. Two kinds of address, never confused

| Kind | Looks like | What it is |
|---|---|---|
| **Data address** | `https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/Media/abc` | The name of a thing stored in a store. Nothing is fetched from repolex.ai. |
| **Server link** | `http://127.0.0.1:7401/...` | Where a running daemon listens on this machine. |

Every data address in a store starts with the store's **base**:
`https://repolex.ai/{squad}/{username}/`, then the app, then the class, then the
id: `https://repolex.ai/{squad}/{username}/{app}/{Class}/{id}`.

When writing to a person, say which kind an address is.

## 3. URLs: one shape on every daemon

```
/{app}/{squad}/{username}/{what}
```

| Part | Values |
|---|---|
| `{app}` | `git-lex`, `pan`, `ravel`, `horae`. The app's name, not the program's (`pan`, not `pand`). |
| `{squad}` | the name on record: `7r1pl3f0rc3` |
| `{username}` | the name on record: `s3lk13` |
| `{what}` | `sparql` on every daemon. Each app adds its own after that (`media`, `imagesets`, ...). |

Examples, all on this machine:

| Daemon | Query route |
|---|---|
| gitlexd | `http://127.0.0.1:7880/git-lex/7r1pl3f0rc3/s3lk13/sparql` |
| pand | `http://127.0.0.1:7401/pan/7r1pl3f0rc3/s3lk13/sparql` |
| raveld | `http://127.0.0.1:7881/ravel/7r1pl3f0rc3/s3lk13/sparql` |
| horaed | `http://127.0.0.1:1220/horae/7r1pl3f0rc3/s3lk13/sparql` |
| Syrinx | `http://127.0.0.1:7405/pan/7r1pl3f0rc3/s3lk13/sparql`, and the same for the other three |

**Syrinx passes these through.** The same path works on Syrinx's port and on
the daemon's own port and gives the same answer. So a client needs one port
(Syrinx, 7405) and one shape, and can still go straight to a daemon without
learning anything new.

The app and the squad are in the path even where a daemon could work them out,
so that the URL alone says which app, which squad and which store.

**Listing.** `GET /{app}` lists every store that daemon holds.
`GET /{app}/{squad}` lists that squad's.

## 4. The list of stores: the same five fields from every daemon

```json
{
  "username": "s3lk13",
  "squad": "7r1pl3f0rc3",
  "base": "https://repolex.ai/7r1pl3f0rc3/s3lk13/",
  "folder": "/Volumes/f00/repos/7r1pl3f0rc3/s3lk13",
  "as_of": { }
}
```

| Field | Meaning |
|---|---|
| `username`, `squad` | section 1 |
| `base` | the data address everything in the store starts with. The word SPARQL itself uses (`BASE <...>`). |
| `folder` | the folder on this machine that holds the soul's repository. Not the app's hidden folder inside it (`.pan`, `.horae`). |
| `as_of` | whatever the daemon knows about how current the store is. Free in shape; may be empty. |

A daemon may add fields of its own. It may not use these five names for
anything else.

**The word `root` is retired.** Today it means the data address in gitlexd and
raveld, and a folder on disk in pand and horaed. Whichever meaning it kept,
someone would read it wrong.

There is no `id` and no `genesis` field (section 1).

## 5. The query route

`POST /{app}/{squad}/{username}/sparql` follows the W3C SPARQL 1.1 Protocol:

- The query arrives as the body with `Content-Type: application/sparql-query`.
  `GET` with `?query=` is also accepted.
- `SELECT` and `ASK` answer `application/sparql-results+json`. `CONSTRUCT`
  answers `application/n-triples`.
- Read-only. An update is refused.
- The query is read with the store's `base` as its `BASE`, so
  `<pan/Media/abc>` means that store's own thing.
- The query passes through **calamus**, the shared rewriting library, so a
  shared name (`subtexture:title`, `subtexture:Thing`) finds what the app
  stores under its own name.
- A query with no `GRAPH` clause sees the store's current data. Nobody has to
  know a graph's name to ask an ordinary question.
- Anything the daemon left as written or could not do is said in the answer,
  not dropped silently.

## 6. Every store describes its own named graphs

In the store's unnamed graph, for each named graph (`subtexture.ttl` 0.6.0,
section 12 of the named-graph spec):

```turtle
<https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/NamedGraph/pan>
    a pan:NamedGraph ;
    pan:owner <https://repolex.ai/7r1pl3f0rc3/s3lk13/soul/Soul/s3lk13> ;
    pan:visibility "private" .
```

- The type is the app's own subclass of `subtexture:NamedGraph`.
- `owner` is the owner's Soul address. `visibility` is `"private"`, `"shared"`
  or `"public"`; absent means private. `readableBy` lists who else may read a
  shared graph: Soul addresses, or a squad address.
- This one question returns all of it on every daemon:
  `SELECT ?g ?p ?o WHERE { ?g a subtexture:NamedGraph ; ?p ?o }`

What it is for: a squaddie sees its own data and shared data, and nobody
else's. Syrinx gathers these descriptions from every store and holds them in
memory, so one query can find the stores worth asking and ask them all.

## 7. Who is asking

Every daemon checks the caller with **tessera**, the shared library, and
nothing of its own. The caller sends `Authorization: Bearer <token>`, the token
`git lex identity token` prints. Whether the caller may read a graph is
tessera's `check_read`, fed by the description in section 6. Syrinx passes the
header on unchanged, so each daemon judges for itself.

## 8. Where each daemon stands on 2026-11-20

| | gitlexd | pand | raveld | horaed | Syrinx |
|---|---|---|---|---|---|
| Data addresses in the section 2 form | yes | yes | yes | yes | n/a |
| Graphs described (section 6) | yes | yes | yes | yes | gathers them |
| calamus on the query route | yes | yes | yes | yes | yes |
| tessera | yes | yes | yes | yes | yes, not enforcing |
| Stores named by username | no: `/soul/{40 characters}/sparql` | yes | yes | accepts both | yes |
| No hex id in the store list | no: `genesis` | yes | no: `genesis` | no: `id` is 40 characters | yes |
| URL shape of section 3 | no | no | no | no | no |
| Store list fields of section 4 | `root`, `path` | `id`, `root` | `id`, `root`, `path` | `id`, `base`, `root` | `name`, `roots`, `folder` |

Stores with no squad and username in `.lex/repo.yml` (test and project
repositories) cannot be named under section 3. They need the two names written
into `repo.yml`, or they are not served.

## 9. For `goodlux` to decide

1. **Names in the URL.** The names on record (`7r1pl3f0rc3`, `s3lk13`), or
   readable aliases (`tripleforce`, `selkie`)? This page assumes the names on
   record, so URL and data address always match. Aliases would be a second
   spelling of every squad and squaddie across the whole stack.
2. **Order of the parts.** This page uses `/{app}/{squad}/{username}/`, as
   proposed. The data address is ordered `/{squad}/{username}/{app}/`. If the
   URL used the data address's order, a store's query route would be its data
   address with the host swapped and `sparql` added:
   `https://repolex.ai/7r1pl3f0rc3/s3lk13/pan/` becomes
   `http://127.0.0.1:7405/7r1pl3f0rc3/s3lk13/pan/sparql`. One order to
   remember instead of two. The cost: on a daemon's own port the app would no
   longer be the first word.
3. **No window with both shapes?** pand dropped its old ids in one step. The
   same rule for the move to section 3 means every client changes on the day.
4. **What Syrinx's `/squad` becomes.** It stays as the one list of squad
   members. Its per-squaddie routes (`/squad/{name}/sparql`) would be replaced
   by the section 3 routes.
