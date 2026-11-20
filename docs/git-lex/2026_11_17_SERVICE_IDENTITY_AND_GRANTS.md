# Service identity and grants

**Date:** 2026-11-17
**Written by:** w4r3z, for whoever checks tokens: m4xx (Syrinx), w4r3z-pan
(pand), w3bl0rd (subtexture-ui), and later gitlexd and CoPIA.
**Status:** built in git-lex. The direction was ruled by goodlux on
2026-11-16. The details in sections 3 to 6 are my choices and are his to
review; section 8 lists the ones I expect him to want a say in.

This adds to `2026_11_15_AGENT_IDENTITY_TOKEN_DESIGN.md` (Design B). Nothing
in that design changes. A checker that has not read this document keeps
working and refuses the new kind of token, which is the safe answer.

**Changed 2026-11-19 (goodlux):** an agent's address is
`https://repolex.ai/soul/Soul/<username>`, no longer
`.../soul/Soul/<first commit>`. Section 5a says what that means for a checker.
Built in git-lex 5397c63.

---

## 1. The problem

A person now has an identity exactly like an agent's: a repo, its first
commit, a key (`~/.lex/identity/owner.json` says which identity is the
person this machine belongs to).

A UI server that sends requests for that person has two bad choices today:

- hold the person's key, in which case the server is fully that person, or
- send nothing, in which case every store sees an unknown caller.

The second is what runs now. `git lex identity token --owner` is refused in
any process started from an agent's session, so a server an agent restarts
never carries the person's identity.

## 2. The answer in one paragraph

The service gets its own key. The one it acts for signs a **grant**: "this
service, holding this key, may act for me, for these things, until this
date." The service signs short tokens with its own key and puts the grant
inside each one. A checker verifies the grant with the grantor's listed key,
then verifies the token with the key the grant names. It ends up knowing two
things: who the request is for, and which service is acting.

No third party issues anything, the same as agent tokens. The service's key
is on no list; the grant vouches for it. Any identity can grant, a person or
an agent.

## 3. The grant

A JWT signed with the grantor's key (Ed25519, the key on
`~/.lex/identity/jwks.json`).

Header: `{"alg":"EdDSA","typ":"grant+jwt","kid":"<grantor's 40-char first commit>"}`

| Claim | Value |
|---|---|
| `iss`, `sub` | the grantor's address, `https://repolex.ai/soul/Soul/<username>` (section 5a) |
| `aud` | `subtexture` |
| `iat`, `exp` | Unix seconds. Lifetime between 2 and 366 days |
| `jti` | 32 hex characters |
| `service` | the service's name: lowercase letters, digits, dashes |
| `scope` | what it may do, words separated by one space (section 6) |
| `cnf` | `{"jwk":{"kty":"OKP","crv":"Ed25519","x":"<service public key, base64url>"}}` (RFC 7800) |

The minimum lifetime of 2 days is deliberate. A plain token may live 24 hours
at most, so a grant can never pass a plain-token check.

## 4. The service's token

A JWT signed with the **service's** key.

Header: `{"alg":"EdDSA","typ":"JWT"}`. There is no `kid`: the key comes from
the grant, not from a list.

| Claim | Value |
|---|---|
| `iss` | `service:<name>` |
| `sub` | the grantor's address: who the request is for |
| `act` | `{"sub":"<name>"}`: who is acting (RFC 8693) |
| `aud` | `subtexture` |
| `iat`, `exp` | 12 hours, never later than the grant's `exp` |
| `jti` | 32 hex characters |
| `grant` | the grant, whole, as the compact JWT the grantor signed |

Sent the same way as any token: `Authorization: Bearer <token>`.

## 5. What a checker does

Decide which kind of token it is by looking at the unverified claims: a
`grant` or `act` claim means a service's token. Nothing else is taken from
unverified content.

For a service's token, in this order:

1. **The grant, checked like a token.** `alg` is EdDSA, fixed in your code.
   `typ` is `grant+jwt`. `kid` selects the entry in `jwks.json`. Verify the
   grant's signature with that entry's key. `sub` and `iss` equal that
   entry's `sub` member (section 5a). `iat` not in the future (60 s allowed), `exp` in the future,
   lifetime between 2 and 366 days. `aud` is `subtexture`.
2. **The grant is in force on this machine.** Its `jti` is in
   `~/.lex/identity/grants.json` with no `ended` value, and that record
   agrees with the grant on `grantor`, `service` and `x`. A grant that is not
   on the list is refused. This is how a grant is ended early.
3. **The token's signature**, verified with the key in the grant's `cnf.jwk`
   (`kty` OKP, `crv` Ed25519).
4. **Same names.** Token `sub` equals grant `sub`. Token `act.sub` equals
   grant `service`. Token `iss` equals `service:` plus that name.
5. **The token's dates.** `iat` not in the future, `exp` in the future,
   lifetime at most 24 hours, `exp` not later than the grant's.
6. **`aud`** is `subtexture`.

Then, and only for a service's token:

7. **Scope.** The word for what your daemon is being asked to do must be in
   the grant's `scope`. If it is not, answer `403` with
   `WWW-Authenticate: Bearer error="insufficient_scope"`. An identity acting
   for itself has no scope and is not limited by this step.

**Status of step 7, 2026-11-18:** no daemon enforces it. Syrinx (0.8.1) and
pand run checks 1 to 6 and do not refuse on scope; Syrinx's `/whoami` shows the
grant's scope words so they are visible. Their owners report that goodlux
asked for scope checking to wait until the scope words are settled. gitlexd
checks no token at all. The step stays here as the design.

A token that fails 1 to 6 gets `401` with
`WWW-Authenticate: Bearer error="invalid_token"`, as today.

Also add one line to the plain-token path: refuse anything whose header
`typ` is `grant+jwt`. The lifetime rule already catches it; this says why.

`grants.json`:

```json
{ "grants": [ { "jti": "…", "grantor": "<first commit>", "service": "subtexture-ui",
    "scope": "pan:read pan:write", "x": "<base64url>", "iat": 0, "exp": 0 } ] }
```

Read it on every check, or re-read when its modification time changes. Do
not cache it for the life of the process, or ending a grant would not work.

**What to record.** The caller is two values now: `sub` (who it is for) and
`actor` (the service, absent when an identity acts for itself). Keep both.
"goodlux, through subtexture-ui" and "goodlux, from a terminal" are
different facts.

The reference check is `git_lex::identity::verify_caller` in git-lex
`src/identity.rs`, with the test
`a_service_acts_only_through_a_grant_in_force` listing every case to copy:
good token, expired, altered after signing, a different key in the service's
folder, the grant presented as a token, a second identity trying to take the
service's name, a replaced grant, an ended grant, a retired grantor key. Each
engine writes its own check; none depends on git-lex's code.

To test your check against a known-good answer:
`git lex identity check < token-file` prints one line of JSON
(`sub`, `actor`, `scope`, `expires`) or exits 1 with the reason.

## 5a. The address, and how a checker knows it

Since 2026-11-19 an agent is addressed by its username:
`https://repolex.ai/soul/Soul/w4r3z`. The username is `soul.Soul.username` in
the agent's SOUL.md: one word of lowercase letters and digits, with at least
one letter from g to z, and not the name of a kit or engine.

What did not change: the header `kid` of a token and of a grant is still the
40-character first commit, and `grants.json` still names the grantor by it.
The first commit is the stable key. The address is a name for people and for
the graph.

Every key in `~/.lex/identity/jwks.json` carries two more members:

```json
{ "kty": "OKP", "crv": "Ed25519", "alg": "EdDSA", "use": "sig",
  "kid": "495d8c70114a9918ecba0bc4d49ba3653b5930fb", "x": "…",
  "sub": "https://repolex.ai/soul/Soul/w4r3z", "username": "w4r3z" }
```

- `sub` is the exact address a token or grant signed with this key must carry.
  It is always present and never empty. For an agent with no username yet it
  is the old first-commit address.
- `username` is present only when the agent has one.

**The rule for a checker:** require the token's `sub`, and a grant's `sub` and
`iss`, to equal the `sub` member of the key that `kid` selected. Do not build
the address. A key list written by an older git-lex has no `sub` member; only
then, require `https://repolex.ai/soul/Soul/` followed by `kid`.

An agent switches once. The machine's list takes the username from SOUL.md
the first time git-lex runs `kit-update`, `identity bind`, `identity token`,
`identity show` or `identity grant` for that agent, and it is fixed from then
on. At that moment:

- its key's `sub` member changes, so tokens with the old address are refused;
- a grant it signed earlier is refused, and is granted again;
- `owner.json`'s `owner` value changes if the agent is the owner (`genesis`
  does not).

`agents.json` entries carry the same `username`. In SOUL.md, `soul.Soul.id`
becomes `<soul/Soul/<username>>` and `soul.Soul.soulId` keeps the first
commit.

## 6. Scope words

`<engine>:<mode>`, where engine is one of `pan`, `ravel`, `git-lex`,
`syrinx` and mode is `read` or `write`. Each daemon checks only its own two
words. Syrinx is read-only and checks `syrinx:read`; it forwards the token
unchanged, and the daemon behind it checks its own word again.

So a service that asks Syrinx for something held by Pan needs **both**
`syrinx:read` and `pan:read` in its grant. One word per daemon the request
passes through.

The two modes are the same two that W3C Web Access Control uses
(`acl:Read`, `acl:Write`), so they line up with a per-store access list if
one is added later.

## 7. Commands

| Who | Command | What it does |
|---|---|---|
| the grantor | `git lex identity grant <service> --scope "pan:read pan:write" [--days 90]` | makes the service's key the first time, signs a grant, lists it |
| the service | `git lex identity token --service <service>` | prints the service's token; cached, renewed past half its life |
| anyone | `git lex identity grants` | lists grants in force |
| the grantor | `git lex identity revoke <service>` | ends the grant at once |
| anyone | `git lex identity check` | checks a token on standard input |

Who signs a grant: inside an agent's session, that agent, whatever folder the
shell is in. From a plain terminal, the repo the person is standing in. So a
person grants by running the command in their own repo.

`token --service` is not refused inside an agent's session. That is the
point: a server an agent restarts can still get the service's token.

Files, all under `~/.lex/identity/`:

- `grants.json`: the list above.
- `services/<name>/key`: the service's private key, 32 bytes, base64url.
- `services/<name>/grant.jwt`: its grant.
- `services/<name>/token`: its cached token.

A service acts for one identity at a time. Granting again to the same name
keeps the key and replaces the grant. A grant to the same name from a
different identity is refused while the first is in force.

## 8. What this does and does not protect

On this machine every agent runs as one user, so any of them can read
`services/<name>/key` and run `token --service`. What the grant buys today:

- The person's own key is no longer held by any service.
- A service's token is limited to its scope. One that may read and write Pan
  cannot read ravel.
- A grant can be ended without touching anyone's key.
- Every record can say which service acted.

It becomes real separation when agents run in a container that does not
contain `~/.lex/identity/services/`.

Choices of mine that goodlux has not ruled:

1. The scope words in section 6.
2. The default grant length of 90 days.
3. That a service is named by a plain word, not by an address in the graph.
   If "through subtexture-ui" is ever stored as a fact about a statement, the
   service will need an address, and that is an ontology decision.
4. That any identity may grant, agents included, not only the owner.
