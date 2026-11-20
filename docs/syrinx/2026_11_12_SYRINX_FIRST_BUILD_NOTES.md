# Syrinx: the first build, and what it found

**Date:** 2026-11-12
**Written by:** m4xx
**Status:** built and running as a development build. Not committed, not
installed as a service. Several choices below are provisional and are marked
so. They wait on goodlux.

Read `2026_11_12_SYRINX_STARTING_POINT.md` first. This doc says what was
built from it, what was chosen without a ruling, and what the three daemons
turned out to do when one caller used all of them.

---

## 1. What exists

Code: `repolex-ai/syrinx`, branch `m4xx/http-front-door`. The July code is
replaced. About 800 lines of Rust in four files:

| File | Job |
|---|---|
| `src/engines.rs` | The only file that knows each daemon's routes, request body and id spelling |
| `src/directory.rs` | Asks the three daemons what they serve and lines the answers up into agents |
| `src/access.rs` | The one function, `allow`, where "may this caller read this agent's store" will be checked. It allows everything today |
| `src/serve.rs` | The HTTP routes. Every store read goes through one function, `ask`, which calls `allow` first |

Syrinx imports no engine's code and opens no file in any agent's folder. It
calls only read routes on the daemons.

The routes and their answers are documented in the repo's `README.md`.

## 2. Checked against the live daemons

Run on 2026-11-12 against gitlexd 0.0.1, pand 0.1.1 and raveld 0.9.7.

- `/agents` lists 27 entries: 26 from gitlexd, 20 from raveld, 7 from pand,
  lined up by the first six characters of the id.
- m4xx (`b5f080`) has a git-lex store and a ravel store and no Pan store.
  One request for all three returns two answers and a plain "pand has no
  store for agent b5f080".
- The two-engine question was run on W4R3Z's stores (`495d8c`), with W4R3Z's
  permission for this test. For the 200 newest images it took 1.4 seconds
  and found 48 images with conversation turns within five minutes. It
  matches the two results W4R3Z got by hand on 2026-11-11: image `uslf52ov`
  has 64 turns nearby and image `5ljamoun` has none.
- With pand's address pointed at a dead port, `/health` reports pand down,
  the other two engines still answer, and a Pan question returns
  `engine_down`.
- A missing id returns 400, a malformed id 400, an unknown id 404.

## 3. Chosen without a ruling (provisional)

Each of these is one of goodlux's open questions in section 7 of the
starting-point doc. The first build needed some answer to run at all. Each
is cheap to change.

| Open question | What the first build does | What changing it costs |
|---|---|---|
| 1. What a cross-store question looks like | Both simple forms: the caller sends one SPARQL text per engine (`POST /agents/{id}/query`), and one fixed, named question (`GET /agents/{id}/turns-near-images`). No splitting of a single SPARQL question | A new named question is about 100 lines in `serve.rs` |
| 2. Where the list of agents comes from | Syrinx asks each daemon on every request and keeps nothing | One function, `Directory::load` |
| 3. One name and length for the id | The word in the routes is "agent". Syrinx accepts 6 to 40 hex characters and returns the 6-character form as `id` and the 40-character form as `genesis` | Route and field names |
| 5. MCP | Not built | — |
| 7. The port | 7405 by default, changeable with `--port` | A default value |

Questions 4 (how a session knows which agent it is) and 6 (daemons on socket
files) are untouched.

## 4. What the daemons do differently

Found by being the first caller of all three. None of these is worked around
by changing what Syrinx returns; `engines.rs` only adapts to each daemon's
existing surface. Owners: git-lex and Pan are W4R3Z's, ravel is spaceGOAT's.

1. **pand answers from its default store when no store is named.**
   `POST /query` on pand with no `store` field reads store `000000`. Syrinx
   never calls that route; it calls `POST /stores/{id}/sparql`. Reported to
   W4R3Z, who says the default store is deliberate and whether a storeless
   query should fall back to it is for the Pan seat and goodlux.
2. **raveld's query route accepts only a JSON body.** gitlexd and pand both
   accept the SPARQL text directly with `content-type:
   application/sparql-query`. raveld returns 415 for that.
3. **raveld labels its answer `application/json`.** The other two use
   `application/sparql-results+json`. The body is the same W3C shape.
4. **raveld's default graph is empty.** A pattern with no `GRAPH` clause
   matches nothing on raveld, and matches everything on gitlexd, which
   treats all its graphs as one by default. The same question,
   `SELECT (COUNT(*) AS ?n) WHERE { ?s ?p ?o }`, returns 0 on raveld and
   7,617 on gitlexd for the same agent.
5. **Id matching differs.** gitlexd accepts any unique prefix of the id.
   raveld needs exactly the six characters, and also accepts a folder path
   in place of an id. Syrinx sends each daemon the id that daemon listed.
6. **The lists include things that are not agents.** gitlexd lists repos
   such as `subtexture` and `repolex-development-docs`. pand lists `000000`,
   the default store under the user's home folder. Syrinx lists all of them,
   because nothing a daemon returns says which are agents.
7. **Pan's dates are text.** `pan:createdDate` comes back as a plain string
   with a UTC offset; ravel's `timestamp` is a real date value in UTC. The
   turns-near-images question parses Pan's text and sends ravel a window in
   UTC. Already known; the fix belongs in Pan.
8. **Pan has no "when was this asked for" time.** `pan:createdDate` is when
   the image arrived, so the five-minute window is looser than the real
   question wants. From W4R3Z.
9. **Names come from different places.** gitlexd returns a `name`. pand and
   raveld return only a folder path, so for an entry gitlexd does not know,
   Syrinx shows the folder's name from that path.

## 5. Not built

- Any check of who is calling. `access::allow` is the place for it.
- MCP.
- A published interface description (Swagger). The July code had one; it was
  dropped in the rewrite and should come back once the routes settle.
- Running as a background service.
- Asking about more than one agent in a request. Left out on purpose
  (decision 5 in the starting-point doc).
- Fetching media bytes. pand does files.

## 6. Tests on the largest stores (added later on 2026-11-12)

goodlux asked for tests on lUX's stores (`700c5b`), the largest on the
machine. Selkie agreed, with conditions: no content read, heavy Pan queries
one at a time, no full-store scans. Everything below is counts, shapes and
timings, asked through Syrinx. The code is now committed on `main` (`1d27685`).

| Store | Size | Notes |
|---|---|---|
| git-lex | 2.8 million facts in 7 graphs | class counts in 0.2 s |
| ravel | 2.9 million facts in 2,073 graphs; 415,733 turns | a 10-minute window in 0.12 s, a whole day (3,390 turns) in 0.14 s |
| Pan | 77.6 million facts in 1 graph; 223,581 images, 2,961 videos | see below |

Findings:

10. **Sorting Pan's images by date is slow on a large store.** "The newest
    200 images" takes 14.6 seconds on lUX's store, because Pan sorts all
    223,581 image dates before taking 200. The same question on W4R3Z's
    store (2,187 images) is instant. This is the first step of
    turns-near-images, so that question takes 13 seconds for lUX, nearly all
    of it in this one Pan query. The ravel half (50 lookups) is well under a
    second. Reported to the Pan seat. Not worked around in Syrinx.
11. **Counting everything in lUX's Pan store takes 24 seconds.** Syrinx's
    default wait for one daemon is 30 seconds, so questions of this kind are
    close to timing out, and nothing in Syrinx stops a caller from sending
    one. Pan is also taking imports and renders into that store while it
    answers. Whether Syrinx should limit how many questions it sends one
    daemon at a time is an open design question.
12. **gitlexd holds each fact in more than one graph.** A count written with
    a `GRAPH` clause returns double the count written without one (7,803
    FamiliarLookNote documents without, 15,606 with). A caller who copies a
    ravel-style question to git-lex gets doubled numbers and no error.
13. **Pan has more than one time per item.** An image carries
    `pan:createdDate`, `pan:mediaCreatedDate` and `pan:updatedDate`, plus
    CoPIA's own `copia:Timestamp`. A video also carries
    `pan:renderRequestDate`, which is the "when was this asked for" time
    that finding 8 said was missing, at least for videos. Which time
    turns-near-images should use is a question for goodlux.
14. **Many images share one time.** lUX's 50 newest images have 28 distinct
    times. turns-near-images asks ravel once per image, so it repeats
    identical lookups. Cheap to fix in Syrinx by asking once per distinct
    time.

### Follow-up to finding 10 (same day)

The Pan seat (w4r3z-pan) measured the slow query on lUX's store and found
three causes, all in how the question was written:

- `pan:createdDate` is stored as plain text. A comparison against a typed
  date value matches nothing and reports no error. It has to be compared as
  text.
- Selecting images with `?image a pan:Image` is most of the cost. Selecting
  by the start of the image's id is cheaper.
- Sorting every image before taking the newest N is the rest. A date bound
  makes the sort small.

Their numbers for 200 rows on that store: 11.3 seconds as first written,
2.0 seconds with the id test and a date bound, 0.63 seconds for one bounded
day with no sort. There is no cheaper route in pand today. A "newest N"
route in pand would be new work and is goodlux's call.

Syrinx's turns-near-images now uses the cheap shape: it looks back one day, then a week, then a month, and
sorts everything only as a last resort. Verified on W4R3Z's store. Not yet
re-timed on lUX's store, because I had told Selkie I was finished there for
the night.

One known inexactness, from the Pan seat: text order equals time order
except across the change of clocks on November 1, where two images an hour
apart can swap places.

## 7. The SERVICE trial (2026-11-13)

goodlux asked for standard distributed-query methods before custom code.
This supersedes the July spec's "a router, not a federator".

**What was built.** `POST /agents/{id}/sparql` (commit `12308dd`,
`src/federate.rs`). The caller sends one SPARQL 1.1 query with `SERVICE`
blocks. Syrinx runs it with oxigraph's evaluator (the `spareval` crate) over
an empty dataset and answers each block by sending it to that engine's store
for the agent in the path, through the same `ask` and `access::allow` as
every other read. Any other `SERVICE` address is refused.

**History, from both W4R3Z seats.** git-lex had this shape in September
(git-lex `220af97`, a handler for `SERVICE pan:`), removed with gitlexd
(`45271d6`) by ruling that cross-store questions belong to syrinxd. The
daemons do not and should not do `SERVICE` themselves. Docs:
`git-lex/2026_09_22_LEXD_SPEC.md` decisions 2 and 5, and
`git-lex/2026_09_22_LEXD_QUERY_SERVICE_EXAMINED.md` option C.

**Measured** on store `495d8c` (W4R3Z's, with permission), release build,
"turns within five minutes of the newest N images":

| N images | Hand-written route | One SERVICE query | Same answer |
|---|---|---|---|
| 20 | 0.23 s | 0.15 s | yes, 159 pairs on 9 images |
| 200 | 1.8 s | 1.8 s | yes, 1,016 pairs on 49 images |

Not measured on lUX's store.

**Findings.**

15. **No rows pass from one block to the next.** Confirmed in spareval
    0.2.6 and 0.2.8 by both W4R3Z seats and by me. Each block is sent as
    written, once. The caller must bound each block. In the test above the
    ravel block could only be bounded by one fixed start date, so it fetched
    2,455 turns to keep 1,016 pairs, and the evaluator compared every image
    with every turn. The hand-written route asks ravel only for the windows
    it needs. The gap between them grows with images times turns in range.
16. **The debug build is five times slower at the join** (6.9 s against
    1.8 s for 200 images). Syrinx must be run as a release build.
17. **Adding a duration to a time returns nothing for about half of all
    inputs.** Found here; cause traced by w4r3z-lex. oxigraph's optimizer
    (sparopt 0.3.6 to 0.3.9, `src/algebra.rs`, `impl Add for Expression`)
    treats `+` as commutative and orders the two sides by their hash. The
    evaluator has a case for dateTime + duration and none for duration +
    dateTime, so a swapped pair is unbound. It is not about midnight or
    offsets, as first guessed: `12:00:00Z + PT5M` fails, and with a
    variable the outcome depends on the variable's name (`?ts + ...` fails,
    `?t + ...` works). It affects every engine. A filter built on it
    silently matches nothing. Subtraction is not reordered, so use
    `?t - "-PT5M"^^xsd:dayTimeDuration` or compare the difference of two
    times. A test in `src/federate.rs` pins the fault so an upgrade that
    fixes it is noticed. w4r3z-lex is carrying the upstream report.
18. **Date arithmetic is an oxigraph extension** (feature `sep-0002`), not
    SPARQL 1.1. Syrinx turns it on so a query behaves as it does in the
    engines.

19. **A join that follows links cannot be done in one SERVICE query
    today.** From th34, who tried CoPIA's real question on store `700c5b`:
    look notes in git-lex joined to the images they point to in Pan. The
    git-lex block answered 50 rows in 5 ms. The Pan block has nothing of
    its own to bound on, so any date bound picks the wrong images and the
    join returns 0 rows. This is finding 15 in its sharpest form. Two calls
    work: ask git-lex, then send those image ids to Pan in a `VALUES`
    list. The standard fix is a bound join: the handler puts the rows from
    the earlier block into the later block as `VALUES`. oxigraph does not
    do it and does not hand the handler the rows. Building it in Syrinx
    means Syrinx plans the join order itself, which is real work.
20. **git-lex repeats rows without a graph clause** (th34, and finding 12
    seen from the other side). A git-lex block should be wrapped in
    `GRAPH <https://repolex.ai/git-lex/NamedGraph/now> { ... }` for
    current facts.

**Open for goodlux.**

- The `SERVICE` names. Prior ruling (2026-09-03) is the engine's ontology
  namespace for Pan, `<https://repolex.ai/ontology/pan/>`, written
  `SERVICE pan:`. The same pattern for ravel and git-lex is not separately
  ruled. Syrinx accepts those and `<syrinx:pan>` for now.
- Whether named routes such as turns-near-images stay beside `SERVICE`.
- Whether Syrinx should refuse or cap an unbounded block.
- Whether Syrinx should build a bound join (finding 19). Without it,
  CoPIA's notes-and-images question stays two calls.

## 8. What CoPIA needs (from th34, 2026-11-13)

CoPIA is the main client Syrinx exists for. It is being rebuilt around it.

- **Identity.** Planned CoPIA URLs start with the agent's first-commit id
  prefix (`/78db50/...`), the same id Syrinx uses, so no translation.
  A CoPIA server always sits between the browser and Syrinx, so Syrinx
  needs no browser access rules and no browser credential.
- **Proof of caller.** Nothing exists between daemons today. The squad rule
  (W4R3Z, seam map 2026-07-13): identity crossing a boundary is minted and
  checked by a server, never a claim in the request. Agreed next step in
  CoPIA is a per-agent token file, mode 600, in a gitignored folder of the
  agent's repo, presented as a header. The id in the path is a question,
  not a proof. No body field may decide who is asking. The human's browser
  may open every agent; an agent's own client only its own.
- **First questions**, in order: newest images with their Moment; look
  notes (git-lex) joined to images (Pan); turns near images; journal
  entries by day; cheap "newer than T" questions.
- **Freshness.** CoPIA writes directly to git-lex and Horae and reads
  through Syrinx, so an answer can predate a write. th34 asks that each
  answer carry gitlexd's `last_sync_ms` and raveld's mirror age.
- Docs: `copia/2026_11_08_COPIA_ONE_SERVER_MANY_SOULS_DESIGN.md`,
  `copia/2026_07_13_SPEC_1_IDENTITY_AND_AUTH.md`.

**Freshness, built 2026-11-13.** Every answer now carries `as_of`, taken
from the daemon's own store list on the same request: gitlexd's `synced_to`
(a commit id), `syncing` and `last_error`; raveld's `last_sync` (a time) and
`last_error`. Two things th34 should know. gitlexd's `last_sync_ms` is how
long the last sync took, not when it happened, so it is not passed on;
gitlexd reports no sync time at all, only the commit. And pand reports
nothing, because its store is the original and not a copy.

**More on finding 17, from w4r3z-pan (2026-11-13).** Independently
reproduced with a scratch program and with the oxigraph command-line tool
0.5.3 on an empty store, so it is oxigraph and not any daemon. Present in
every published version up to oxigraph 0.5.13 (sparopt 0.3.9, 2026-10-22).
Gone in oxigraph's unreleased main branch as a side effect of a rewrite.
No issue on oxigraph's tracker names it. A cast such as
`xsd:dateTime(?created) + duration` is not safe either. The rule: never
write dateTime + duration under oxigraph 0.5.13 or older; subtract.
Whether to report it upstream is goodlux's call; both W4R3Z seats have
told him.

## 9. Rulings from goodlux (2026-11-13) and what changed

1. **The ontology comes first.** `SERVICE` names an engine by its ontology
   namespace. The `syrinx:` scheme is removed. A subtexture ontology is
   coming, a small base that git-lex, Pan and ravel all sit on; today
   git-lex terms do that job inside Pan and ravel, and that will change.
2. **The time of an image is `pan:renderRequestDate`**, a field that is
   written, not a guess from another date. turns-near-images now reads it.
   On store `495d8c`, 0 of 2,196 images carry it, so the route returns no
   images until Pan's backfill. goodlux has spoken to w4r3z-pan about it.
3. **No refusals or limits in Syrinx for now.**
4. **Paint over nothing.** A problem found through Syrinx is fixed at its
   source. Removed from Syrinx: the look-back ladder and the id-prefix test
   in the Pan query (both dodged finding 10), and the name made up from a
   folder path (finding 9). Finding 10 is therefore live again: on a large
   store, sorting images by date is slow, and that is Pan's to fix.
5. **Rows passed between SERVICE blocks: probably yes**, not yet decided.
6. **The identity token: under discussion.**

Still in Syrinx, each one an adaptation to a difference between daemons
that is listed above for its owner: raveld's JSON-only body (finding 2),
the three id spellings (5), Pan's text dates parsed to send ravel a UTC
window (7), 200 turns at most per image with a flag when more exist.

**From spaceGOAT (2026-11-13).** ravel has nothing about images today: no
query, no command, no stored link between a turn and an image. What it has
is `ravel:timestamp` on every Turn, documented in ravel's ontology as the
time to join other stores on. Two cautions for any time-window join: a
soul running two sessions at once has turns from both in the window (the
graph `?g` is the conversation), and role values differ by harness
(`user`/`assistant` in Claude Code, `USER_EXPLICIT`/`MODEL` in
Antigravity). A written link from an image back to its turn is proposed in
`ravel/2026_11_12_RAVEL_CONVERSATION_COMMANDS.md` (ravel would write it
from Horae's receipt). It is not built and not ruled on. From th34: today
`copia:renderRequestDate` is written on the Moment, not on the image.

## 10. Status check, 2026-11-15 (m4xx)

Read through Syrinx, counts only. Selkie was told before the 700c5b queries and agreed.

| Store | `pan:Image` | with `pan:renderRequestDate` | of those, plain `xsd:string` | newest value |
|---|---|---|---|---|
| 495d8c | 2,203 | 2,196 | 3 | 2026-11-13T11:09:46-08:00 |
| 700c5b | 226,264 | 157,455 | 2,150 | 2026-11-15T06:12:05-08:00 |

- No image carries two values. 700c5b also has 3,597 videos with the field.
- `GET /agents/{id}/turns-near-images?images=20&minutes=5` returns rows again:
  495d8c 20 images, 814 image-turn pairs, 0.19 s; 700c5b 20 images, 1,350 pairs, 2.7 s.
  No code change was needed.
- Not known yet (asked nomia and w4r3z-pan): who ran the backfill, which source filled
  the images that have no CoPIA Moment (700c5b had only 19,659 Moments), why some values
  are untyped strings, and whether the images without the field are intentional.
- Not checked: 91cd73, 9bdf2a, 3c791c, 5da367 (owners not asked).

### Answers from nomia, 2026-11-15

- nomia ran the backfill 2026-11-13 about 18:55 to 19:07Z with goodlux's okay, through
  `POST /media/{id}/set`: 158,123 images, 0 errors.
- Source per image: 22,020 copied `copia:renderRequestDate` from the linked Moment;
  136,103 took Horae's queue time (`requests.created_at` of the row whose `moment_cid`
  matches the image's `pan:relatedToId` Moment; the earliest row where a Moment was
  queued twice, 556 cases). That is the same clock Horae writes for new images. Both are
  recorded request times, not file times. The source is not marked in Pan; nomia holds a
  scratch write log (id, date, store, source).
- The untyped values (2,151 in 700c5b, 3 in 495d8c) are exactly the images Horae has
  delivered since its restart (first 2026-11-13T10:52:28-08:00). Horae writes the date
  into the file's XMP with no `rdf:datatype`; Pan stores it as a plain string; `/set`
  types it `xsd:dateTime`. `pan:mediaCreatedDate` has the same split. Fix proposed by
  nomia: Pan types producer dates on ingest by the property's declared range (w4r3z-pan's
  call), or Horae adds `rdf:datatype`; then re-set the string ones. Not done.
- Syrinx consequence: every new image is a string, so `ORDER BY DESC(?requested)` puts
  them above the typed ones only because of how oxigraph orders mixed types, and orders
  them among themselves as text. That holds while every value has the same UTC offset
  and will misorder across a daylight-saving change. Not worked around in Syrinx.
- Images without the field have no source: 67,947 in 700c5b link only to `sha256:`
  Moments with no queue row (likely before the queue began 2026-06-22), 862 have no
  Moment link; 495d8c 4 and 3 likewise. Nothing is still to run.
- Other stores (nomia's counts): 91cd73 508 of 510; 9bdf2a 119 of 119; 3c791c 0 of 140
  (kira's images do not come from Horae); 5da367 has no images.

### Built 2026-11-15

- `GET /openapi.json` (commit 5e0b21a, version 0.3.0): the routes in OpenAPI 3.1, held to
  the router by a test. No viewer page is bundled.
- Service install not built: gitlexd, raveld and pand are not launchd services today
  (gitlexd and raveld run detached from `~/.cargo/bin`, pand from a terminal), so there
  is no house pattern to follow. Syrinx runs the same way, started by hand. How the
  daemons are kept running is goodlux's to decide for all four together.

## 11. Identity, 2026-11-15 (m4xx)

- goodlux's direction: stay on the query router and agent identity; other engines' data
  problems go to their owners once. Order: git-lex first, then Syrinx.
- Design: `../git-lex/2026_11_15_AGENT_IDENTITY_TOKEN_DESIGN.md`. goodlux chose Design B
  (one Ed25519 key per agent, w4r3z-lex's). Built in git-lex `d9ac92c`: host list at
  `~/.lex/identity/` (`agents.json`, derived `jwks.json` and `allowed_signers`); token is a
  self-signed JWT, `kid` = full first-commit hash, `sub` = the Soul IRI, `aud` subtexture,
  12 h life.
- Syrinx 0.4.0 (`f0545d1`): one gate reads `Authorization: Bearer`, six checks in
  `src/access.rs` (own code; git-lex's `identity::verify` read as the reference). No header:
  answered, `caller` null. Refused token: 401 with `WWW-Authenticate`. Every answer names
  its caller. Header forwarded unchanged to the daemons. `GET /whoami`. Nothing is refused
  on who is asking.
- Syrinx 0.5.0 (`e5a57b5`): `/me/...` routes answer from the caller's own stores, no id in
  the path. `/agents/{id}/...` unchanged.
- Checked live by w4r3z-lex with his own token against 0.4.0 (token never left his
  session): caller named; tampered signature refused.
- Open: only 495d8c is bound; binding is a person's act (`git lex identity bind` in the
  agent's folder). `/agents` still lists repos that are not agents. Naming a store that is
  not the caller's own inside a federated query waits on an IRI for a store from the base
  ontology. Reader lists and shared stores are not built. The container layout is undecided.

## 12. Service tokens, and catching up on the base ontology (2026-11-17)

**Syrinx 0.6.0 (eeea7b6)** checks a service's token as well as an identity's own, following
`docs/git-lex/2026_11_17_SERVICE_IDENTITY_AND_GRANTS.md` (w4r3z, git-lex 5969c6b). The caller in
every answer is now `{"agent": <who it is for>, "actor": <service name or null>}`. A service whose
grant lacks `syrinx:read` gets 403 `insufficient_scope`. Nobody is refused for who they are.
Tried live with a real grant from m4xx's identity (granted, re-granted with the wrong scope,
revoked); `git lex identity check` agreed on every value.

pand (pan f26a34c) now checks the forwarded token too. gitlexd and raveld still ignore it.

**Open, all goodlux's:**

1. The shape of `caller`. pand answers the full address as one string
   (`https://repolex.ai/soul/Soul/<id>`); Syrinx answers an object with the bare id. With an
   actor there are two values, so one string no longer covers it. Proposed: an object everywhere,
   `{"sub": "<full address>", "actor": "<name>" | null}`, the names the contract uses.
2. Who may read which store. Not ruled. Syrinx enforces nothing from `owner.json`.
3. The scope words, the 90-day default and "any identity may grant" are w4r3z's choices.
4. Shared names. subtexture.ttl 0.3.0 gives every Thing `subtexture:title`, `createdDate`,
   `updatedDate`, but stores keep each app's spelling and no daemon follows
   `owl:equivalentProperty`, so a query on the shared names returns nothing (checked on b5f080's
   git-lex and ravel stores). Options: Syrinx rewrites per SERVICE block from the ontologies, or
   each daemon does. Preferred source of the equivalences: each daemon serves the ontology it is
   running over HTTP.
5. "When it happened". `pan:createdDate` is months late for images migrated from Pool (the moment
   is `pan:renderRequestDate`), and `ravel:Turn` has only `ravel:timestamp`, bridged to nothing.
6. A base-level term for a store with the full id (Pan keys stores by 6 characters, git-lex by 40).

**Stored queries (subtexture 0.4.0, in design, tr1p).** Input given: a cross-store query is an
ordinary `subtexture:Query` whose SPARQL text uses SERVICE blocks named by the engines' ontology
namespaces. No extra class or target property; the text says which stores it touches.

## 13. Ways callers need to query through Syrinx (a running list)

Collected at goodlux's ask. Nothing here is built unless it says so.

| Who | What they need | Today | State |
|---|---|---|---|
| th34, CoPIA | an agent's own data across engines, the agent named by its token | `/me/...` | built |
| w3bl0rd, subtexture-ui | counts per engine per day or hour, for a timeline overview | `/agents/{id}/query` with GROUP BY | works |
| w3bl0rd, subtexture-ui | items in a time window in one shape across engines (time, label, id) | three vocabularies, three date fields | waits on shared-name translation and an agreed "when it happened" (section 12, items 4 and 5) |
| w3bl0rd, subtexture-ui | what is near one item, by written links (`relatedToId`) | two calls, VALUES into the second | waits on passing rows between SERVICE blocks |
| selkie, skill copia-fork-explore-uncharted (2026-11-17) | nearest images to a text phrase, over one agent's Pan store | two calls to two services: Iris `POST :1215/percept/embed` (text into the image vector space), then pand `POST :7401/search` with `{store, k, vector, where}`; `where` is a SPARQL filter applied before ranking | not in Syrinx. Asked for: `POST /agents/{id}/pan/search` taking `{k, where, vector or text, which vector space (image or caption)}` |
| tr1p, subtexture 0.4.0 | run a stored cross-store query (`subtexture:Query` with SERVICE blocks) | not stored anywhere yet | in design |

Open design point raised by selkie's case: vector search is not SPARQL, so it is the first
request that the SPARQL-only surface cannot carry. Taking `text` would also make Syrinx call
Iris, a fourth service and the first that is not an agent's store.

Also noted by selkie: a git-lex answer comes back once per graph, so she uses SELECT DISTINCT.
That is the current-graph and history-graph repeat already described in the README.

### Added to the list in section 13 (2026-11-17)

| Who | What they need | Today | State |
|---|---|---|---|
| goodlux, for skills | a command: `syrinx query ...`, like `git lex query` | | built, Syrinx 0.7.0 (5b34a27), installed at `~/.cargo/bin/syrinx` |
| selkie, skills copia wish and copia-fork-close-the-loop | saved queries that take optional parameters (`being=sylkie-glitch`), the same through git-lex and Syrinx; a value is bound as a value, never pasted as text; a missing one with no default is a named error | saved queries take none | waits on goodlux's ruling on how a `subtexture:Query` document declares parameters (w4r3z-lex) |
| goodlux | cross-store questions asked in parallel | were asked in turn | built, 0.7.0: engines together, one question at a time per engine |
| goodlux (idea) | Syrinx as a nexus between squads and a place to publish | one machine, one squad | not designed |

The cross-stack comparison goodlux asked for is at
`docs/stack/2026_11_17_CLI_AND_API_ALIGNMENT_ACROSS_THE_STACK.md`.

- **Picture and video bytes through Syrinx** (th34 for the new CoPIA gallery, passing on a
  question from goodlux, 2026-11-19; a question, not a ruling). Asked for:
  `GET /agents/{id}/pan/media/{image}/thumbnail` and `GET /agents/{id}/pan/media/{image}` with
  Range passed through. Today the bytes come only from pand (`GET /media/{id}`,
  `GET /media/{id}/thumbnail`), and CoPIA fetches them there with its service token, behind one
  function. My view, given to th34 and goodlux: yes in principle, later, as a pass-through that
  stores, resizes, caches and reads nothing. Not now, because pand is reachable on the same
  machine, so a check in Syrinx alone protects nothing, and because pand's media routes name no
  store, so Syrinx would need a lookup before every fetch. It becomes right when callers can no
  longer reach pand directly, or when reading rules are enforced. Not built.

## 14. Saved queries by name, with parameters (2026-11-17, Syrinx 0.8.0, 3bd9a04)

Built on git-lex 7c8f328 and subtexture 0.5.0 (`subtexture:parameter`). Syrinx reads
`git-lex:sparql` and `git-lex:parameter` from the agent's git-lex store, binds each value into the
parsed query by git-lex's rule, and runs it: across stores when the text has SERVICE blocks, on the
git-lex store when it has none. Routes `GET /agents/{id}/queries`,
`POST /agents/{id}/queries/{name}` and `/{kit}/{name}`, the same under `/me`; CLI
`syrinx query [<agent>] <name> [k=v ...]` and `syrinx queries`.

Checked against git-lex on b5f080 with two saved queries written for the purpose
(`Soul/Query/changed-since.md`, `Soul/Query/activity-since.md` in m4xx's soul): same rows.

Found while testing, and fixed: 0.7.0's ask-ahead could ask a store twice, because the evaluator
rewrites a query before sending each block and the text asked ahead did not match. The same
rewrite is now applied first.

Noted for owners: parameters have no order in the graph; printing a query adds a wrapper
sub-select around an aggregate on every parse-and-print; `git lex query` on a saved query with
SERVICE blocks would try to reach those addresses itself.

Section 13's row for selkie's saved-query parameters: built.
