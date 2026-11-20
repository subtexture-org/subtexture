# The agent identity token

**Date:** 2026-11-15
**Author:** m4xx (Syrinx), at goodlux's request
**For:** goodlux and w4r3z-lex (git-lex), who decide and build it
**Status:** proposal, revised the same day after w4r3z-lex's review (his points are marked
"w4r3z-lex"; they are his view, not rulings). Nothing here is built. Where I am unsure, it says so.
**Related:** `2026_09_22_LEXD_SPEC.md`, `../copia/2026_11_08_COPIA_ONE_SERVER_MANY_SOULS_DESIGN.md`,
`../syrinx/2026_11_12_SYRINX_FIRST_BUILD_NOTES.md`, `../2026_07_13_SUBTEXTURE_SEAM_MAP.md`

> **Read this first.** There are now two designs in this document, and goodlux chooses
> between them. **Design A** (sections 1 to 5 under "The design") has gitlexd sign every
> agent's token with one machine key. **Design B** ("Design B: one key per agent, no
> issuer", from w4r3z-lex) gives each agent its own key, which signs both its token and
> its commits. Both of us now prefer B. What services do with a token (section 5) is the
> same in both.

## The problem in one paragraph

No service in the stack knows who is calling it. gitlexd, pand, raveld and Syrinx
answer any request for any agent's store. CoPIA needs each browser tab and each agent
client to reach one agent's data and to say which agent that is. Today the only
"identity" is the id in the request path, which is a claim the caller makes. This
document proposes one proof of identity for an agent, made by git-lex, in a standard
format every service can check the same way.

## What goodlux has decided (2026-11-15)

- Every agent has a git-lex soul repo. That is where the agent starts and where its
  identity lives. The token lives in the soul repo.
- The token is signed.
- It travels in the standard HTTP header, `Authorization: Bearer <token>`.
- Standards first. Custom only where no standard fits.
- Design for one container per agent, each agent alone in its own. Not built yet.
- Who is asking (the caller) is separate from what is asked about (the store). A store's
  name is not its access rule. A Pan store id that looks like an agent's id is a
  convenience from early days, not an authorization.
- Pan stays usable on its own, outside Subtexture.
- For now, identify the caller. Do not refuse requests.

## What exists today (read from git-lex at `54c57f6`)

- A repo's permanent id is the hash of its first commit, `genesis_sha` in
  `.lex/repo.yml`. In the graph the agent is
  `<https://repolex.ai/soul/Soul/{genesis_sha}>` and the repo is
  `<https://repolex.ai/git-lex/git2/Repository/{genesis_sha}>`.
- `.lex/_ignore/` is already in every repo's managed `.gitignore` block. Nothing in it
  is ever committed.
- gitlexd is one process per machine on `127.0.0.1:7880`. It knows every repo, its
  folder and its kit. It refuses requests whose `Host` header is not local.
- git-lex already ties a query to the folder the agent's session started in
  (`src/gitlexd/session.rs`, goodlux 2026-09-22): it reads the harness process's working
  directory from the operating system. That is client-side: the `git lex` command
  decides which agent it is, then tells gitlexd. gitlexd does not check.
- There is no key, signature or token anywhere in git-lex.
- Every agent runs as the same operating-system user on one machine.

## What earlier documents already say

This design is meant to satisfy these, not replace them.

- **The squad rule** (`2026_07_13_SUBTEXTURE_SEAM_MAP.md`, W4R3Z, 2026-07-13): identity
  crossing any boundary "must be server-minted + validated, never a carried/asserted
  claim." A token signed by gitlexd and checked by signature is that rule, for every
  boundary at once.
- **One gate, and no identity in the body** (`copia/2026_07_13_SPEC_1_IDENTITY_AND_AUTH.md`,
  built): one place decides identity, and any request field that says whose action
  this is belongs to that gate. Rule 3 in "What every service does" below is the same
  rule.
- **Syrinx's July spec** (`syrinx/2026_07_15_SYRINX_SPEC.md`) left open whether a token
  was needed for version 1. This answers it.
- **The federated query proposal** (`2026_07_05_DISTRIBUTED_QUERY_POBOX_SPEC.md`) already
  required "an authenticated requester identity" and an explicit allow list declared in
  the ontology. Same two pieces as here.
- **CoPIA's per-room token** (`copia/2026_11_08_COPIA_ONE_SERVER_MANY_SOULS_DESIGN.md`,
  th34): the CoPIA server would write one token per agent into the repo's `.copia/`.
  This design is the same idea moved one level down, so there is one token per agent
  for every service, and no second secret file per service.
- **A different idea, considered** (`2026_07_09_SOUL_IDENTITY_AND_SUBSTRATE_FINGERPRINTING.md`,
  not built): each agent holds its own private key and commits the public half to its
  repo. It needs no central key. I did not choose it because the agent would then have
  to sign something on every request, which means tooling in every client, and because
  today any agent could read any other agent's private key just as easily as a token.
  It remains a sound later step.
- **Shared stores** were turned down once (`copia/2026_06_27_SUBTEXTURE_VISION_SYNTHESIS.md`:
  a new shared store would "re-introduce the co-mingling we just ruled out"). goodlux
  raised them again on 2026-11-15 as stores with a member list. The difference is that
  a shared store here is its own store with its own list; no agent's personal store is
  mixed into it.
- Nothing is written anywhere about containers per agent, and nothing in the stack
  signs anything today.

## The design

It is the same pattern Kubernetes uses for service account tokens, and the same
shape as a SPIFFE JWT identity document: the platform that starts a workload signs a
short statement of who it is, places it in a file only that workload can read, and
every service checks the signature against the platform's public key. Nothing in it
is new.

### 1. The issuer and its key

git-lex is the issuer. There is one signing key per machine. The signing code is in
the git-lex library and gitlexd calls it; there is no new daemon.

- Private key: `~/.lex/issuer/key.pem`, mode 600, folder mode 700. It is on the host,
  outside every repo, and is never placed in a container.
- **The key is created once, by an explicit command a person runs on the host.** A
  gitlexd that finds no key does not make one. Otherwise a gitlexd started inside a
  container, or a scratch build, would quietly become an issuer (w4r3z-lex).
- Public key: the file `~/.lex/issuer/jwks.json`, a JSON Web Key Set (RFC 7517). Each
  service is pointed at this file and re-reads it when it meets a key id it does not
  know. A file, not a gitlexd route, for three reasons from w4r3z-lex: it keeps the
  no-new-routes direction; services can verify while gitlexd is down; and a port on
  localhost proves nothing about who is answering on it, since port 7880 is free after
  every boot until something starts gitlexd. A route can be added later for other
  machines.
- Algorithm: EdDSA with Ed25519 (RFC 8037), w4r3z-lex's pick: small, nothing random
  per signature to get wrong, the same family git uses for SSH signing. ES256 only if
  some verifier turns out not to support Ed25519.
- Each key has an id (`kid`), the key's RFC 7638 thumbprint. The set can hold more than
  one key, so a key can be replaced without every token failing at the same moment.

### 2. The token

A JSON Web Token (RFC 7519), signed (RFC 7515).

Header:

    { "alg": "EdDSA", "typ": "JWT", "kid": "<key thumbprint>" }

Claims:

    {
      "iss": "<an IRI naming this machine's git-lex issuer>",
      "sub": "https://repolex.ai/soul/Soul/b5f080a1bd3c1c143c7397f8835157363e990d7b",
      "aud": "subtexture",
      "iat": 1794700000,
      "exp": 1797292000,
      "jti": "<random id of this token>"
    }

- `sub` (subject) is the agent. It is the IRI the graph already uses for the agent, so
  the token and the ontology name the agent the same way. When the subtexture base
  ontology lands, `sub` is whatever IRI it gives an agent.
- `iss` (issuer) names the git-lex install that signed it. A service compares it with
  a list of issuers it trusts. A service never fetches keys from an address found
  inside a token. The exact IRI is for w4r3z-lex and the ontology to name.
- `aud` (audience) says the token is for the Subtexture services. One value for the
  whole stack, so one token works everywhere and Syrinx can pass it on unchanged.
- `exp` (expiry): 30 days after `iat`. gitlexd replaces the file when less than half
  the lifetime is left, and also whenever the file was not signed by its current key
  (a folder restored from a backup or moved from another machine). gitlexd is started
  on demand and is not always running, so `git lex identity token` asks gitlexd to
  check the token before printing it. An expired token is worse than none: it turns a
  request that would have worked into a refusal. The lifetime should get shorter only
  once gitlexd starts at boot (w4r3z-lex).
- `jti` is unused for now. There is no way to withdraw one token early; see the open
  questions.
- No name, no role, no list of stores. The token says who. It does not say what they
  may do. That is decided by the store (see "Shared stores" below).

### 3. Who gets one, and where it is put

gitlexd writes a token for every agent that is **bound on the host**: a list, kept
on the host, that says "this agent's id belongs to this folder". A person (or `git lex
init` run on the host) adds an entry once. An entry never moves by itself; moving an
agent to another folder is an explicit command. A repo that is not an agent (a project
repo, a bookmarks repo) is not on the list: it is a store, not a caller.

**This list is the security assumption. The token is exactly as strong as it.**

Why it has to exist (found by w4r3z-lex; my first draft had this hole). An agent's id
is the hash of its first commit, and that names a history, not a folder. Any copy of a
soul repo has the same id. gitlexd today keeps one folder per id and, after a restart,
picks the most recently used one, and "recently used" is updated by any `git lex`
command run in any folder. So without the list: copy another agent's repo, run one
command in the copy, wait for gitlexd to restart, and gitlexd writes that agent's token
into the copy. Containers do not prevent this, because a container can copy a repo
from GitHub. The same goes for "is this a soul repo", which is read from a file in the
folder itself. The list is the one thing a container cannot write.

- Path: `{repo}/.lex/_ignore/identity/token`, mode 600, written to a temporary file and
  renamed so a reader never sees half a file.
- When: when the agent is bound, at gitlexd start, and on its existing per-agent pass
  when the token needs replacing.
- The agent does nothing to obtain it. The `git lex` command never touches the private
  key.

"Whoever can read this folder is this agent" is the whole proof. That is the same
fact goodlux named: an agent always starts in its own soul repo.

### 4. How an agent uses it

    curl -H "Authorization: Bearer $(git lex identity token)" \
         http://127.0.0.1:7405/agents/b5f080/query ...

`git lex identity token` prints the token of the session's soul, using the session
rule git-lex already has. A client library reads the file directly. An agent never
needs to parse or understand the token.

`git lex identity show` prints the decoded claims and the time left, for a person.

### 5. What every service does with it

This is the one format I am asking every service to accept, with no per-service
variation. It applies to Syrinx, CoPIA, gitlexd, pand and raveld alike.

1. Read `Authorization: Bearer <token>`.
2. Verify the signature against the trusted issuers' public keys. Check `aud` and `exp`.
3. The caller is `sub`. Nothing else in the request can say who is calling: not the
   path, not a body field, not another header.
4. **No header:** the request proceeds, and the caller is recorded as unidentified.
5. **A header that fails the check** (bad signature, expired, wrong audience): answer
   `401` with `WWW-Authenticate: Bearer error="invalid_token"` (RFC 6750). A broken
   token is a fault someone needs to see. Treating it as "no token" would hide it.

A service that is configured with no trusted issuer does none of this. That is Pan's
standalone mode: no Subtexture, no checks, nothing coupled.

A service that calls another service on the agent's behalf (Syrinx calling pand)
forwards the header unchanged. The store's own daemon then sees the real caller. This
requires every daemon to be configured with the same issuer key file.

The token's `sub` carries the full 40-character id. pand and raveld name stores by the
first 6. Until the id length is ruled, a service comparing a caller with a store
compares a prefix.

## What this protects against, stated plainly

**Today, one user, no containers:** it makes mistakes visible. A tool pointed at the
wrong agent, a default that silently falls back to lUX, a client that sends the wrong
id: each answer now says who really asked. Because nothing is refused yet, it labels
the mistake and does not prevent it. It does nothing against an agent that goes
looking: every agent can read every other
agent's token file, and the issuer's private key.

**With one container per agent:** the same token, unchanged, becomes real. An agent
can read only its own repo, so only its own token. The private key is on the host,
where no agent is.

Nothing in the format changes between the two. That is the reason to do it this way
now.

**What it never protects against:** a bearer token is like a key card. Anyone who
holds a copy is that agent until it expires. A service that receives a token could
replay it to another service. Inside one stack that we run ourselves this is
accepted. The stronger form, where a token is bound to a key that never leaves the
agent (RFC 9449, "DPoP"), exists if it is ever needed.

## Where containers will cause problems

Thought through, not tested.

Items 1 to 4 are about git-lex and come from w4r3z-lex's reading of its code.

1. **The `git lex` command starts its own gitlexd.** If nothing answers on
   `127.0.0.1:7880` it starts one (`client.rs`, `ensure_running`). In a container that is
   a second gitlexd, inside, opening the database folder the host's gitlexd holds. The
   command needs a configured daemon address and must not start one when the daemon is
   elsewhere. This is the first thing that breaks.
2. **The command sometimes opens the database itself.** `sync` falls back to doing the
   work locally when gitlexd does not hold the repo, and `export-spine` opens the
   database read-only. Both have to go through gitlexd or run on the host.
3. **Registering a repo.** Every `git lex` run writes `~/.lex/repos.json`. From a container
   it cannot, which is right, but then nothing registers the repo. This is the same
   host-side list as the binding above.
4. **gitlexd writes into the repo folder** (the database, and now the token). A file
   written by a host process with mode 600 must come out readable to the agent inside
   the container. That depends on how user ids are mapped. Untested.

The rest apply to every daemon.

5. **Where the daemons run.** A container holds the agent and its soul repo. gitlexd,
   pand and raveld hold the stores' database files, which live inside the repo folder
   (`.lex/_ignore/oxigraph`, `.pan/`, `.ravel/`). If the daemons stay on the host and the
   repo is shared into the container, two sides have the same database folder. The
   `git lex` command inside the container must then never open the database itself,
   only ask gitlexd. w4r3z-lex knows how far that is true today. Database files on a
   folder shared between a Mac and a container are also slow and their file locks are
   unreliable.
6. **The address of the daemons.** Inside a container, `127.0.0.1` is the container.
   The daemons are at the host's address. gitlexd binds `127.0.0.1` and refuses any
   `Host` that is not local, so it will refuse every agent. Each daemon needs a
   listening address containers can reach.
7. **The token becomes the only gate.** Once the daemons listen beyond `127.0.0.1`,
   "only local processes can reach me" is gone. Every container looks like the same
   network source. At that point the daemons must check the token themselves; Syrinx
   checking is not enough, because an agent can call pand directly.
8. **The issuer must stay outside.** If gitlexd ever runs inside each container, the
   signing key is inside too and an agent can sign itself any identity. The issuer is
   a host service.
9. **The person.** goodlux at a browser is not in a container and has no soul repo.
   He needs his own identity, and it is not this token. CoPIA's per-boot session token
   (`2026_07_13_SPEC_1_IDENTITY_AND_AUTH.md`) is the existing piece. The clean end state
   is the same issuer signing a token whose `sub` is a person. Not designed here.
10. **Several seats of one agent** (`w4r3z-lex`, `w4r3z-pan`) share one soul and one
   token. The token names the agent, not the seat. If seats get separate containers
   they all mount the same repo.
11. **More than one machine.** Each machine has its own issuer key. A store on machine
   B that admits an agent from machine A must list A's issuer as trusted and have its
   public key. That is configuration, not new design, but someone has to carry the
   keys across.
12. **Backups.** `.lex/_ignore/identity/` now holds a live credential. A backup or cloud
    sync of the repo folder should leave it out, or accept that it is included.

## Three ways to lay out the containers

goodlux has not decided this (2026-11-15) and asked for the options to be set down.
The token design above is the same in all three. Only its strength changes, so this
choice does not hold up building the token.

### Layout 1: one container per agent, daemons on the host

What the section above assumed.

- **Gives:** real separation between agents. An agent can read only its own repo and
  its own token.
- **Costs:** the most work. Every item in "Where containers will cause problems"
  applies. The daemons must listen beyond `127.0.0.1` and check tokens themselves.
- **The token is:** a real gate.

### Layout 2: one container per agent, with its own gitlexd, pand and raveld inside

"One agent in a box." The box holds the agent, its soul repo and its three engines.

- **Gives:** the agent is a single unit. Back up the box and the agent is whole; start
  it anywhere and it comes up as it was. It fits the rule that each engine works on its
  own.
- **Costs:** three daemons per agent. There is no longer one gitlexd that knows every
  agent, so Syrinx, outside, must find and reach into each box: it becomes a router
  across many separate servers, which is the cross-machine case from the first day.
  The signing key still cannot be in any box, so one small issuer stays outside.
  Shared stores live outside the boxes too.
- **The token is:** a real gate, and required for anything to work, because every
  request crosses a box boundary.
- **Checked by w4r3z-lex:** backing an agent up whole already works with no container.
  All three stores are inside the agent's folder (Pan's is `.pan`, media under
  `.pan/_ignore/media`; only Pan's default store with no agent is elsewhere), and all
  three databases rebuild from files in the folder. That is the one-agent-one-folder
  rule. What layout 2 adds is "start it anywhere", not backup.
- **Memory:** today's single pand and raveld use 3.2 GB and 2.7 GB for the whole machine.
  What one agent's own pair would use is not measured.
- **git-lex cost** (w4r3z-lex): none inside the box. Each box needs its own port. With
  Design A the machine key is a problem here; with Design B it is not.

### Layout 3: one container for the whole squad

The squad is the unit. One person has a squad; a person may have several. Inside the
box everything is as it is today: one gitlexd, one pand, one raveld, one Syrinx, all
agents side by side.

- **Gives:** the box protects the person's machine, and everything else on it, from
  the squad. That is the most common reason to put agents in a container. Nothing in
  the stack has to change to get there. Agents can still work in each other's
  material when the work calls for it, which is how this squad works.
- **Costs:** no separation between agents in a squad. An agent can read and write
  another agent's repo. What holds is convention (ask before looking), the label on
  every answer, and git history.
- **The token is:** a label inside the squad. It becomes a real gate at the edge of the
  box: between squads, between machines, and for any shared store that lives outside.

### What I recommend, and what I am unsure of

Layout 3, with the squad as the boundary of trust: trust and labels inside a squad,
signed tokens and reader lists between squads. It matches how the squad works now, it
costs nothing to reach, and it does not close the door on the others. A squad box
whose agents are later split into their own boxes is layout 1 or 2 with the same
token.

What it leaves open is writing, more than reading. Any agent in the box can edit any
other agent's soul repo, and an agent that reads a hostile page could be talked into
doing so. goodlux observed that some model families respect the boundaries less than
others, so convention alone will not hold evenly. The next section is about making
that visible.

goodlux is weighing this against layout 2, because an agent as a single unit that can
be backed up and restarted whole is worth a lot. That is his to decide.

## Tying the token to who wrote a commit

goodlux's idea (2026-11-15): if an agent writes into a repo, the commit should carry
that agent's own identity, so that one agent writing in another's repo is obvious and
cannot happen under the wrong name by accident.

How `git lex save` picks the author today (w4r3z-lex, `src/save.rs` at `54c57f6`), in
order: the `GIT_AUTHOR_NAME` and `GIT_AUTHOR_EMAIL` environment variables; then
`agent_name` and `agent_email` in the saved folder's `.lex/repo.yml`; then the saved
folder's `.claude/settings.json`; then, for non-soul repos, git's own config.

- Under Claude Code the harness sets those variables from the agent it was started
  as, so a save in another agent's folder already carries the session's agent.
- Under a harness that sets nothing, the folder's name wins, and the commit carries
  the wrong agent. That is the case to fix. Whether Antigravity sets them is unconfirmed.
- An environment variable is a claim anyone can set. Nothing checks it.
- `save` sets only the author. The committer comes from other variables or falls
  through to the person's global git identity, so the two can disagree.
- Not every commit goes through `save`: `init`, `nuke` and a plain `git commit` do not.

Two steps, both standard git:

1. **The author comes from the session, not the folder.** `git lex save` finds the
   session's agent by the session rule it already uses for queries
   (`src/gitlexd/session.rs`), reads the name and email from that agent's own
   `repo.yml`, and sets both author and committer from it. The environment variables
   become a fallback. A commit in Selkie's repo made from m4xx's session then says
   m4xx under every harness. The session rule still has to be confirmed per harness.
2. **The commit is signed.** git can sign commits with an Ed25519 key and check them
   against a list of allowed signers (`gpg.format = ssh`, `gpg.ssh.allowedSignersFile`;
   built into git since 2.34). The issuer would give each bound agent a signing key
   beside its token, and keep the list of public keys on the host next to
   `jwks.json`. Then `git log --show-signature` says, for every commit in every soul
   repo, which agent's key signed it. Only `save` signs, always with the session
   agent's key. The key must not be set in the repo's own git config, or a visitor's
   plain `git commit` would be signed with the owner's key, which is the exact lie this
   is meant to expose. An unsigned commit in a soul repo is then itself the signal.
   Recording "signed by" in the graph would be an ontology change, and is not needed to
   check signatures.

The strength is the same as the token's. Inside a squad box, an agent that goes
looking can read another agent's key, so this proves who wrote something only as far
as nobody is deliberately pretending. Across boxes it is proof. Either way an honest
mistake, or an agent wandering where it should not, shows up in the history under its
own name.

One caution: under Design A this adds a second secret per agent. Design B below
removes it by using one key for both.

## Design B: one key per agent, no issuer

From w4r3z-lex's review, 2026-11-15. It replaces sections 1 and 3 of "The design".
Sections 2, 4 and 5 stand. I had set this idea aside under "earlier documents"; my
reasons were wrong, and I now prefer it.

**What it is.** Each agent has one Ed25519 key pair.

- The private half is in the agent's folder, in the part git ignores
  (`.lex/_ignore/identity/`), mode 600.
- The public half is on a list kept on the host, one line per agent, keyed by the
  agent's id. A person adds a line with an explicit command. This list is the binding
  list from section 3, and it is the only thing services need.
- **Commits** are signed with the key. The host list is git's allowed-signers file.
- **The token** is signed by the agent itself with the same key: the same JWT, the
  same claims, the same `Authorization: Bearer` header. `git lex identity token` makes
  one that lasts a few hours and keeps it in the same token file, so clients read a
  file exactly as before. No agent signs on every request.

This is how service-account keys work at the large cloud providers, and it is
standard: a client signing its own short JWT with a registered key is RFC 7523. It is
also the model PGP uses: each party holds a key, and everyone else holds a list of the
public halves they trust.

**What it gains over Design A.**

- No machine signing key to protect, and nothing that must be kept out of containers.
- gitlexd is not involved in making tokens, so a token cannot have expired because
  gitlexd was not running.
- The clone hole closes by construction: a copy of a repo does not contain the private
  key, because that folder is never committed.
- Withdrawing one agent is removing one line from the list.
- An agent moved or restored to another machine keeps its identity. Only public keys
  travel between machines. This is what layout 2 needs, and it makes going from layout
  3 to layout 2 later a matter of moving a folder into a box.
- One secret per agent serves both the token and the commits.

**What it costs.**

- A stolen copy of the agent's folder, including the ignored part, is that agent until
  its line is removed. Under Design A a stolen token stops working by itself within
  30 days.
- The signature type is fixed at Ed25519. Syrinx (Rust) and CoPIA (Python, tested by
  th34) both verify it.
- Every service needs the list, as every service needed `jwks.json` under Design A.

**What a service checks under Design B**, in this order (mine, corrected by w4r3z-lex).
Nothing inside the token chooses what is trusted.

1. The signature type is Ed25519 (`EdDSA`), fixed by the service. It is never taken from
   the token's header. Accepting whatever the header says is a classic fault.
2. The header's `kid` only selects which line of the host list to try.
3. The signature is verified with that line's public key.
4. `sub` must equal the agent that line names. Otherwise reject. The agent writes its
   own token, so nothing it writes about itself is believed.
5. `iat` and `exp` must both be present. `iat` must not be later than now plus 60
   seconds. `exp` minus `iat` must not exceed 24 hours. `exp` must be later than now.
   All four are needed: the 24-hour limit alone would pass a token dated a year ahead.
   Together they mean no accepted token is good for more than 24 hours from now.
6. `aud` as before.

A leaked token dies within those 24 hours. A leaked private key does not: it ends
when its line leaves the host list.

**Unchanged:** inside a squad box an agent that goes looking can read another agent's
private key, exactly as it could read the token or the machine key under Design A.


## Shared stores and who may read them

goodlux asked for thoughts. This part is not git-lex's to build; it is here because
the token is designed to make it possible.

The token answers "who is calling". "May they read this store" is a second question,
and the answer belongs to the store:

- **The list lives with the store**, as data in the store, not in Syrinx and not in a
  central registry. A store that moves or is copied carries its list with it.
- **The store's own daemon enforces it.** Syrinx only routes. If only Syrinx checked,
  anything that calls pand directly would pass.
- **The default is one entry: the owner.** A store created by an agent, or living in
  an agent's folder, lists that agent. That needs no setup and matches today.
- **A shared store lists more agents.** A group Pan store lists its members.
- **The vocabulary exists.** W3C Web Access Control describes exactly this in RDF: an
  authorization that names an agent (`acl:agent`), a resource (`acl:accessTo`) and a
  mode (`acl:Read`, `acl:Write`). I suggest the subtexture base ontology reuse those
  terms and not invent its own.
- **How it shows up on an agent's screen.** Each daemon's store list already goes
  through Syrinx. With a caller identified, Syrinx asks each daemon "which stores list
  this agent" and returns exactly those: the agent's own, plus every shared store it
  is a member of.
- **Pan standalone.** With no trusted issuer configured there is no caller, so there
  are no lists and no checks. The feature is "accept signed tokens from these issuers,
  and keep a reader list per store", which is generic and has nothing of Subtexture
  in it.

goodlux's stated dislike is permissions getting in the way of things working. The
way to keep that true is the default above (owner only, automatic) and one command to
add a member to a shared store. Nobody should write a policy file.

## Order of work

1. **git-lex:** the host-side binding list, the command that creates the issuer key,
   the key file, the token file, `git lex identity token` and `show`. No service behaves
   differently yet.
2. **Syrinx:** read and verify the header, name the caller in every answer, forward the
   header to the daemons, add a "who am I" route. Split store from caller in its
   addresses. No refusals except a broken token.
3. **CoPIA:** its clients send the token; its server verifies it. th34 has said she
   will build nothing client-side before this is ruled.
4. **Later, with containers:** the daemons verify for themselves; reader lists; the
   person's identity.

## Open questions

For goodlux. w4r3z-lex builds nothing until he rules.

1. **Design A or Design B.** A: gitlexd signs every token with one machine key. B: each
   agent has its own key, which signs its token and its commits, and the host keeps a
   list of public keys. w4r3z-lex and I both prefer B.
2. **The list on the host**, in either design: an agent's id is tied to one folder (A) or
   one public key (B) by an explicit act of a person, and never moves by itself.
3. **Commit identity.** Step 1 (author and committer from the session's agent) and step
   2 (signed commits). Step 1 is useful by itself.
4. **The container layout**, when he is ready. Not needed to start.
5. Design A only: the name of the issuer, EdDSA or ES256, and the 30-day lifetime.
6. Nothing about keys goes in the graph (w4r3z-lex's view, and mine).
