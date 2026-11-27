# The Subtexture Standard

**Date:** 2026-11-20
**Author:** `m4xx`, at `goodlux`'s request
**For:** the owners of gitlexd, pand, raveld, horaed, punctumd and Syrinx
**Status:** sections 1, 2, 3, 5, 6 and 7 are ruled. All five daemons are on the section 3 shape (four live 2026-11-20, punctumd 2026-11-24). Section 4 is proposed; horaed and punctumd already follow it. Section 9 lists what `goodlux` still has to decide.

One page that says how every daemon in the stack presents itself, so that there
is one way to do each thing and not four. If a daemon does something this page
does not describe, that is either a gap in the page or a fault in the daemon.
Say which.

---

## 1. Names

A squaddie and its stores are known by two readable names, and only these:

- **org**: such as `7r1pl3f0rc3`
- **store**: such as `s3lk13`

These are the words pan, ravel, git-lex and horae use, because each of them
also works alone, outside any squad. A store that belongs to nobody is
`default/default`.

**In a squad** (the Subtexture stack installed), the same two values are read
as **squad** and **username**: the org is the squad, and a store named after a
squaddie is that squaddie's own private store. A store in the squad's org
whose name is not a username is a general squad store. This is a Subtexture
convention on top of the two words, not a second pair of fields. Both come
from the soul's `.lex/repo.yml`. (`goodlux`, 2026-11-20.)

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
/{app}/{org}/{store}/{what}
```

| Part | Values |
|---|---|
| `{app}` | `git-lex`, `pan`, `ravel`, `horae`, `punctum`. The app's name, not the program's (`pan`, not `pand`). |
| `{org}` | the name on record: `7r1pl3f0rc3` (the squad) |
| `{store}` | the name on record: `s3lk13` (the username, for a squaddie's own store) |
| `{what}` | `sparql` on every daemon. Each app adds its own after that (`media`, `imagesets`, ...). |

Examples, all on this machine:

| Daemon | Query route |
|---|---|
| gitlexd | `http://127.0.0.1:7880/git-lex/7r1pl3f0rc3/s3lk13/sparql` |
| pand | `http://127.0.0.1:7401/pan/7r1pl3f0rc3/s3lk13/sparql` |
| raveld | `http://127.0.0.1:7881/ravel/7r1pl3f0rc3/s3lk13/sparql` |
| horaed | `http://127.0.0.1:1220/horae/7r1pl3f0rc3/s3lk13/sparql` |
| punctumd | `http://127.0.0.1:7406/punctum/7r1pl3f0rc3/s3lk13/sparql` |
| Syrinx | `http://127.0.0.1:7405/pan/7r1pl3f0rc3/s3lk13/sparql`, and the same for the other four |

**Syrinx passes these through** (built, Syrinx 0.18.0). A SPARQL query and
anything that reads (`GET`) under an app's name works on Syrinx's port and on
the daemon's own port and gives the same answer. So does the one `POST`
that reads, the stored-query fetch `POST /git-lex/{org}/{store}/query/{name}`
(Syrinx 0.21.0, 2026-11-27). A request that changes something goes to the
daemon's own port. Syrinx's own query, joined across
stores, is on the same shape with Syrinx as the app:
`POST /syrinx/{org}/{store}/sparql`. So a client needs one port
(Syrinx, 7405) and one shape, and can still go straight to a daemon without
learning anything new.

The app and the squad are in the path even where a daemon could work them out,
so that the URL alone says which app, which squad and which store.

**Routes that name no store** sit under the app too: `/{app}/stores` lists
the stores, `/{app}/health`, `/{app}/whoami`. Old routes answer 404; there is
no period with both shapes.

A store that belongs to no squad (a standalone install) is `default/default`.

## 4. The list of stores: the same five fields from every daemon

```json
{
  "org": "7r1pl3f0rc3",
  "store": "s3lk13",
  "base": "https://repolex.ai/7r1pl3f0rc3/s3lk13/",
  "folder": "/Volumes/f00/repos/7r1pl3f0rc3/s3lk13",
  "as_of": { }
}
```

| Field | Meaning |
|---|---|
| `org`, `store` | section 1 |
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

`POST /{app}/{org}/{store}/sparql` follows the W3C SPARQL 1.1 Protocol:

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

## 8. Where each daemon stands on 2026-11-24

| | gitlexd | pand | raveld | horaed | punctumd | Syrinx |
|---|---|---|---|---|---|---|
| Data addresses in the section 2 form | yes | yes | yes | yes | yes | n/a |
| Graphs described (section 6) | yes | yes | yes | yes | yes | gathers them |
| calamus on the query route | yes | yes | yes | yes | yes | yes |
| tessera | yes | yes | yes | yes | yes | yes, not enforcing |
| Stores named by name, not id | yes | yes | yes | yes | yes | yes |
| No hex id in the store list | yes | yes | no: `genesis` | yes | yes | yes |
| URL shape of section 3 | yes | yes | yes | yes | yes | yes |
| Store list fields of section 4 | `squad`, `username`, `base`, `folder`, `as_of`; needs `org`, `store` | `org`, `store`, `root` (a folder); needs `base`, `folder`, `as_of` | `org`, `store`, `genesis`, `root` (a data address), `path`; needs `base`, `folder`, `as_of` | all five | all five | `/squad` is its own list: `name`, `squad`, `folder`, `roots` |
| Tokens up to 7 days (tessera 0.1.1) | yes | yes | yes | not checked | not checked | yes |

Repositories with no squad and username in `.lex/repo.yml` (test and project
repositories) are served by gitlexd as `default/{folder name}`.

**How each daemon is started** (Syrinx says this in its error when one is
not running): `gitlexd start`; `pand`; any `ravel` command, such as
`ravel status`; `target/release/horaed` from the `horae2` folder (not
confirmed by its owner); `punctum start`.

A git-lex store whose installed ontology is older than git-lex.ttl 0.22.0 does
describe its graphs, but returns nothing to the section 6 question, because the
old ontology does not say git-lex's graph type is a kind of
`subtexture:NamedGraph`. `git lex kit-update` in that repository cures it.

## 9. Decided, and still to decide

Decided by `goodlux` on 2026-11-20:

- The names in a URL are the squad name and the username on record
  (`7r1pl3f0rc3`, `s3lk13`). No aliases and no second layer of translation.
- The order is app first: `/{app}/{squad}/{username}/...`.
- No period with both shapes. A daemon moves in one step.

- The two words in every daemon's lists, bodies and paths are `org` and
  `store`. `squad` and `username` are how a squad reads them (section 1).
- Syrinx forwards everything that reads. Its older per-squaddie query routes
  are removed.

Still to decide:

1. **Should Syrinx also forward requests that change something** (marks,
   trash, sync, import)? Today it refuses them and names the daemon's port.
2. **Repositories with no org and store** in `.lex/repo.yml` (test and project
   repositories, `commonplace`, `soul`): give them the two names, or stop
   serving them.
