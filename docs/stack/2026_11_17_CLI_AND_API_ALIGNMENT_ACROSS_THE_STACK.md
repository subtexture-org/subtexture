# Do the CLIs and APIs line up across the stack?

**Date:** 2026-11-17
**Written by:** m4xx (Syrinx), at goodlux's ask.
**Sources:** each tool's `--help`, live calls to gitlexd (7880), pand (7401), raveld (7881) and
Syrinx (7405) on this machine, and notes sent today by w4r3z-lex (git-lex), w4r3z-pan (Pan) and
tr1p (ontology) and spaceGOAT (ravel). spaceGOAT checked the ravel column against ravel 0.9.9
source and live raveld; the corrections are applied below.

**Status:** findings and proposals. Nothing here is ruled. Every "proposed" line is mine.

---

## 1. The short answer

The four tools agree on the things that came from a standard: SPARQL results in W3C JSON, the
`Authorization: Bearer` header, the 401 answer to a bad token, and `{"error": "..."}` as the
error body. They disagree on the things each owner chose alone: what a store is called, how long
its id is, where the store goes in an address or a command, and what a command prints.

None of the differences is deep. All of them are naming and shape, and most can be closed by
agreeing one rule and letting each owner apply it.

## 2. Side by side

### 2.1 Naming one agent's store

| | git-lex | Pan | ravel | Syrinx |
|---|---|---|---|---|
| Word for it | soul | store (`<user-id>` in `pan --help`) | soul | agent |
| Id length | 40 characters | 6 characters; a longer id is cut to 6 | exactly 6; a 40-character id is refused with 404. A path inside the soul's folder is also accepted, over HTTP too | 6 to 40, checked against all three |
| List address | `GET /souls` | `GET /stores` | `GET /souls` | `GET /agents` |
| List shape | `{"souls": [...]}` | a bare list | a bare list; each row carries the whole last-pass report (hundreds of session ids) | `{"agents": [...]}` |
| Id field in the list | `genesis` | `id` | `id` | `id` and `genesis` |
| Repos that are not agents | listed (the docs repo is a "soul") | has a `000000` default store | exactly the souls named in `~/.config/ravel/config.yml` | lists whatever the daemons list |

### 2.2 Asking a SPARQL question over HTTP

| | git-lex | Pan | ravel | Syrinx |
|---|---|---|---|---|
| Address | `POST /soul/{id}/sparql` | `POST /stores/{id}/sparql` | `POST /souls/{id}/query` | `POST /agents/{id}/{engine}/sparql` |
| Singular or plural | singular `soul` (list is plural) | plural | plural | plural |
| Body | SPARQL text (standard protocol) | SPARQL text (standard protocol) | JSON `{"query": "..."}` only; `application/sparql-query` gets 415 | either |
| Answer | W3C SPARQL JSON | W3C SPARQL JSON | W3C SPARQL JSON for SELECT and ASK; CONSTRUCT answers `{"triples": ["<s> <p> <o> ." ...]}`, which is not a standard format | the same, inside a labelled answer |
| Bad query | 400 `{"error"}` | 400 `{"error"}` | 400 `{"error"}` | 400 `{"error"}` |
| Unknown store | 404 `{"error"}` | 404 `{"error"}` | 404 `{"error"}` | 404 `{"error"}` |
| Describes itself | no | OpenAPI (per w4r3z-pan; not at `/openapi.json`) | no OpenAPI; `GET /health` gives version, pid, port, config path, soul ids, memory state | `GET /openapi.json` |

### 2.3 Who is asking

| | git-lex (gitlexd) | Pan (pand) | ravel (raveld) | Syrinx |
|---|---|---|---|---|
| Checks an identity's own token | no | yes | no | yes |
| Checks a service's token and grant | no | yes | no | yes |
| Checks the scope word | no | no, on purpose | no | yes (`syrinx:read`) |
| `GET /whoami` | 404 | `{"identity", "caller": "<address>", "actor"?}` | 404 | `{"caller": {"agent": "<id>", "actor"}, "agent": {...}}` |
| Its own CLI sends a token | n/a | no | n/a | yes |

### 2.4 The command line

| | `git lex query` | `pan query` | `ravel query` | `syrinx query` |
|---|---|---|---|---|
| Naming the store | never; taken from the session | optional, first: `[<user-id>]` | optional, first: `[<soul>]`, an id or a path | optional, first: `[<agent>]` |
| With no store named | the session's soul | pand's default store `000000` | the soul whose folder the shell is in | the caller's own, from the token |
| Default output | a table and a trailer line | W3C SPARQL JSON | `  var=value` lines, then `[N row(s)]` | tab-separated lines, N-Triples terms |
| `--json` | yes | no flag; already JSON | no | yes |
| Notes and stats | standard error | n/a | the `[N row(s)]` trailer is on standard output; errors go to standard error. ASK prints true or false; CONSTRUCT prints one triple per line, no trailer | standard error |
| Saved query by name | yes (`git lex query recent`, `<kit>/<name>`) | no (declared in the ontology, no code) | no | no |
| Prefixes added for you | yes | not checked | no | no |
| Query from standard input | not offered | not offered | not offered | `-` |
| Exit codes | 1 for any failure | 2 usage, 1 anything else | 2 usage, 1 any failure | 1 when not answered |

Four tools, four default output formats. The same question gives four different shapes on
screen, and only one of them (`pan query`) is the same with and without a flag.

### 2.5 Graph layout a query has to know

| | git-lex | Pan | ravel |
|---|---|---|---|
| Needs a `GRAPH` clause | no, but without one each fact comes back twice (current and history) | no | yes, nothing matches without one |
| Graph names | `git-lex/NamedGraph/now`, `git-lex/LexHistoryGraph` | `pan/NamedGraph/pan` | one graph per transcript, plus `https://repolex.ai/ravel/NamedGraph/memory-v1` |

## 3. What I would propose

In the order I think it pays back. Each line names who would have to act.

1. **One word and one id for "one agent's data".** The token already settled the id: the full
   40-character first commit, written as `https://repolex.ai/soul/Soul/<40>`. Proposed: every
   daemon accepts 6 to 40 characters and checks the whole of what it is given, as Syrinx does. A
   daemon that cuts 40 to 6 accepts an id that is wrong after the sixth character. (Pan: stop
   cutting. ravel: accept 6 to 40; today it refuses a full id.)
2. **One caller shape.** `caller` is `null`, or `{"sub": "<full address>", "actor": "<service>" | null}`,
   in every daemon's `/whoami` and in every Syrinx answer. Pan agrees it fits. (goodlux to pick;
   Syrinx and pand to match; gitlexd and raveld when they start checking.)
3. **One SPARQL address form: the W3C SPARQL protocol.** `POST .../sparql` with the query as the
   body. gitlexd and pand already do this. raveld takes JSON at `/query` and refuses the standard
   content type with 415. (ravel; its owner agrees and waits for goodlux, since callers see it.)
4. **One CLI output rule.** A `query` command prints rows on standard output and everything else
   on standard error; `--json` prints W3C SPARQL JSON; the exit code is 0 only when answered.
   What the default row format is matters less than that it is the same one. Proposed default:
   one row per line, tab-separated, a header line of variable names. (git-lex, Pan, ravel.)
5. **One answer to "which store when none is named".** Today it is the session (git-lex), a
   default store (Pan), the shell's folder (ravel) and the token (Syrinx). The token is the only
   one of these that is the same in every folder and every container. Proposed: with a token,
   the caller's own store; without one, an error that names what to pass. Pan's `000000` default
   means a forgotten id silently asks a different store, which is the kind of quiet wrong answer
   the squad rules warn about. (All four; this one needs goodlux, since it changes habits.)
6. **Each daemon says what it is.** `GET /health` with `version`, `GET /whoami`, and its routes
   described in OpenAPI at one agreed address, and the ontology it is running at one agreed
   address. Syrinx could then build its list of engines, and its translation of shared names,
   from what the daemons report. (All three daemons.)
7. **Saved queries the same from every door.** `subtexture:Query` and `subtexture:sparql` exist
   as of subtexture 0.4.0. `git lex query <name>` runs one. Proposed: `syrinx query <name>` and
   `pan query <name>` do too, with the same parameter declaration once goodlux rules how a
   document declares parameters. (git-lex first; Syrinx and Pan follow the declaration.)

## 4. Things I checked that the owners asked about

- `git lex query <name> --json`: the `Saved query: <file>` line and the stats line both go to
  standard error. Standard output is clean JSON. Safe to pipe.
- gitlexd's error body is `{"error": "..."}`, the same shape as pand, raveld and Syrinx.
- raveld's "unknown soul" error lists every soul id it holds and a config path. pand's and
  gitlexd's do not. ravel's owner agrees it should name nothing; waits for goodlux.
- raveld reads no Authorization header. Besides its read routes it has four that change things,
  open to any local process today: `POST /sync`, `/souls/{id}/sync`, `/souls/{id}/import` and
  `/shutdown`. Its owner's view: check `ravel:read` on the read routes and `ravel:write` on those
  four. Not ruled.
- A bridge from `ravel:timestamp` to a shared date in ravel.ttl would not by itself make a
  shared-name query return turns, since raveld runs no reasoner. Either Syrinx translates the
  name or ravel writes a second statement per turn. ravel's owner would not invent a title for a
  turn.
- A name change that fails silently: since ravel 0.9.8 memory links are `ravel:relatedToId`. A
  query still using `git-lex:relatedToId` on a ravel store returns no rows and no error.

## 4a. Added 2026-11-19: prefixes an engine declares for the caller, and one field name

Found while Pan adopted calamus (the shared query-preparation crate, `repolex-ai/calamus`).
calamus works on a parsed query, so which prefixes a caller may use without declaring them is
each engine's own doing, and they differ.

| Engine | Prefixes declared for an outside query | Source |
|---|---|---|
| pand (pan 349c745, not deployed) | `rdf`, `rdfs`, `owl`, `xsd`, `git-lex`, `pan`, `copia`, any prefix the store's `pan.yml` lists, and `subtexture` (new in 349c745). A caller's own PREFIX for the same word wins. | w4r3z-pan, 2026-11-19 |
| gitlexd / `git lex query` | Built from the kits installed in the repo (`add_prefixes_at` in `git-lex/src/lib.rs`). Exact set not listed by me. | read in source, not confirmed with w4r3z-lex |
| raveld | None found by searching `ravel/src`. | not confirmed with spacegoat |
| Syrinx | None. It sends each SERVICE block printed from the parsed query, so every name reaches an engine as a full address. | CHECKED |

Consequence: the same query text, sent directly to two engines, can parse in one and fail in the
other with "unbound prefix". Callers that come through Syrinx are not affected.

**Proposal 8 (not ruled):** every engine declares the same set for an outside query: the four W3C
prefixes, `subtexture`, and the engine's own. Pan's `git-lex` is a leftover its owner already
means to raise; Pan's `copia` exists because every delivery carries a copia fact.

**Proposal 9 (not ruled):** one field name, the same in every engine's query answer and in Syrinx's
`sources`, for the names calamus reports as left as written (a shared name used as a value in a
FILTER, which is compared with stored spellings and will most likely match nothing). No engine
returns it yet; pand logs it. Naming a field on the wire is goodlux's.

**Proposal 10 (not ruled), added later on 2026-11-19:** every daemon's list of stores says where
that store's addresses start, under the same field name. Today:

| Daemon | Route | What it gives |
|---|---|---|
| gitlexd (d6feaca) | `GET /souls` | `root` = `https://repolex.ai/7r1pl3f0rc3/m4xx/` (or `https://repolex.ai/` for a store with no squad and name), `squad`, `username` |
| pand | `GET /stores` | `root` = the store's FOLDER ON DISK. No address root, no squad, no username. |
| raveld | `GET /souls` | none of these |

The same word means two things. Syrinx 0.9.0 reads the field per daemon and takes it from gitlexd
only. Either Pan's folder field is renamed, or the address field gets a name no daemon uses yet.
Until pand and raveld report one, Syrinx reads a caller's short address against the git-lex root
and puts a `note` in `sources` when such an address is sent to a store on a different root.

## 5. Not covered

Write commands (`git lex save`, `pan put`, `ravel sync`), which differ more than the read side,
and raveld's other read routes: `GET /souls/{id}/health`, `/stats`, `/memory`, `/memory/{node}`,
`/memory-progress`, `/memory-check`.
