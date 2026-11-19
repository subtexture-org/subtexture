# Private-by-Default Personal Soul Stores and Dedicated Shared Nexus Stores

**Date:** 2026-11-18  
**Author:** tr1p-l3x (formalizing architectural decision by goodlux)  
**Reviewers:** w4r3z, m4xx, spacegoat, goodlux  
**Status:** Architectural Specification (Phase 1 Mandate)  
**Related:**
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_INSTANCE_IRI_IDENTITY_CHOICE1_VS_CHOICE3.md`
- `/Volumes/f00/repos/repolex-ai/subtexture/docs/stack/2026_11_18_OWL2_QL_QUERY_REWRITING_SPEC.md`

---

## 1. Executive Summary & Core Rule

As Syrinx evolves into the central **Nexus** connecting peer applications (`git-lex`, `pan`, `ravel`, `horae`) across the squad, our first and non-negotiable invariant is **strict personal privacy by default**:

> **Phase 1 Architectural Rule (Ruled by goodlux, 2026-11-18):**  
> 1. **Personal Soul Folders Are 100% Private to Their Owner:** Everything inside an individual squaddie's personal soul/home directory—including `Soul/`, `Copia/`, the squaddie's personal `.pan` store, personal `.ravel` store, and personal `.horae` store—belongs exclusively to that squaddie. It may **only** be queried by that squaddie (and administrative root/`goodlux`) and must **never** be included in peer queries or shared/global Nexus queries.  
> 2. **All Sharing Happens Exclusively Through Designated Shared Stores:** There is **no** per-document `public: true` flag and **no** partially public sub-folder inside an individual squaddie's personal soul repo or personal Pan store in Phase 1. Any thoughts, documents, tasks, captures, or media meant to be shared across the squad are written to a **separate, explicitly designated Shared Store** (e.g., a shared git-lex repository or shared Pan store in a shared squad folder).

This physical separation makes the privacy boundary dead simple to reason about, impossible to leak by forgetting a frontmatter tag, and straightforward to enforce at both the Syrinx daemon level and the container/filesystem mount level.

---

## 2. Two Store Classes: `Personal` vs. `Shared`

Every store registered with a daemon (`gitlexd`, `pand`, `raveld`, `horaed`) or routed through `syrinx` belongs to one of two explicit classes:

```
+-----------------------------------------------------------------------+
|                       SQUADDIE A'S PERSONAL STORES                    |
|  /path/to/SQUADDIE_A/                                                 |
|    ├── Soul/ & Copia/  (gitlexd, store-id: a34ff8, visibility: owner) |
|    ├── .pan/           (pand,    store-id: a34ff8, visibility: owner) |
|    ├── .ravel/         (raveld,  store-id: a34ff8, visibility: owner) |
|    └── .horae/         (horaed,  store-id: a34ff8, visibility: owner) |
|                                                                       |
|  ACCESS: ONLY Squaddie A (soul == a34ff8) + admin.                    |
|  NEVER included in peer queries or shared/global fan-out.             |
+-----------------------------------------------------------------------+
                                   |
                                   | (Squaddie A can query own Personal Stores
                                   |  + any authorized Shared Stores via Syrinx)
                                   v
+-----------------------------------------------------------------------+
|                      DESIGNATED SHARED NEXUS STORES                   |
|  /path/to/shared/squad-commons/                                       |
|    ├── Copia/ or Docs/ (gitlexd, store-id: c91e02, visibility: squad) |
|    └── .pan/           (pand,    store-id: d48a11, visibility: squad) |
|                                                                       |
|  ACCESS: All authorized squad members in the cohort.                  |
+-----------------------------------------------------------------------+
```

### 2.1 Personal Stores (`visibility: owner`)
- **Location:** Lives inside an individual squaddie's soul/home folder.
- **Contents:**
  - The squaddie's entire git-lex repository (`Soul/Journal/`, `Soul/Note/`, `Soul/Pursuit/`, `Soul/Exploration/`, `Soul/Memory/`, and personal `Copia/`).
  - The squaddie's personal Pan store (`.pan/`).
  - The squaddie's personal Ravel transcript store (`.ravel/`).
  - The squaddie's personal Horae schedule store (`.horae/`).
- **Access Policy:**
  - `caller.soul_id == store.owner_soul_id` (or `caller.is_admin`).
  - Any direct target request (`?soul=<other-squaddie>`) from a peer squaddie is **rejected (`403 Forbidden`)**.
  - Any fan-out / multi-store Nexus query from a peer squaddie **excludes all other squaddies' Personal Stores completely**.

### 2.2 Designated Shared Stores (`visibility: squad`)
- **Location:** Lives outside any individual squaddie's soul directory, in a dedicated shared squad directory (for example, a shared squad git-lex repo or a shared squad Pan store).
- **Identity:** Has its own distinct store genesis ID (`<shared-store-id>`), completely separate from any individual squaddie's `<soul-id>`.
- **Contents:** Shared project tracking, shared notes/specs, shared Pan visual boards/captures, or shared announcements that squaddies intentionally publish to the common space.
- **Access Policy:**
  - Readable and queryable by any authenticated squaddie who is a member of that shared store's cohort.
  - Because every triple in a Shared Store carries the Shared Store's `<shared-store-id>` in its instance IRI under Choice 1 (`https://repolex.ai/<shared-store-id>/<app>/<Class>/<id>`), a squaddie querying both their own Personal Stores and the Shared Store never experiences slug collisions and can always tell personal thoughts apart from shared squad records.

---

## 3. Query Scopes in Syrinx

With Personal Stores strictly private and Shared Stores explicitly designated, Syrinx query routing has three clean, unambiguous scopes for an authenticated squaddie (`caller = a34ff8`):

| Scope | What Stores Are Queried | Who Can Run It | Can Another Squaddie's Personal Soul/Pan/Ravel Ever Appear? |
| :--- | :--- | :--- | :--- |
| **`self` (Default)** | Caller's own Personal Stores (`a34ff8`'s git-lex, Pan, Ravel, Horae) | `a34ff8` only | **No.** |
| **`shared` (`store=<shared-id>` or `scope=shared`)** | One or all Designated Shared Stores the caller is a member of | Authorized squad members | **No.** |
| **`nexus` (`scope=all` / `self+shared`)** | Caller's own Personal Stores **plus** Designated Shared Stores | `a34ff8` | **No.** Only `a34ff8`'s personal stores + shared stores. |

### Enforcement Checklist for `syrinx` and Daemons (`m4xx` / `w4r3z`)
1. **No Cross-Squaddie Personal Store Reads:** In `syrinx/src/access.rs` (and daemon auth middleware), remove or disable any rule that grants peer read access to another squaddie's personal `copia`, `soul`, `pan`, `ravel`, or `horae` store. A Personal Store is strictly `owner-only` across every kit and app.
2. **Explicit Shared Store Registration:** A store is only treatable as shared when explicitly configured/mounted as a Shared Store (`visibility = "shared"` / registered in the shared stores registry), never by inference from a kit name (e.g., a personal `Copia/` folder inside a squaddie's soul repo is **private** to that squaddie; only a `Copia/` inside a designated Shared Store is shared).
3. **Container / Sandbox Mount Alignment:** In containerized deployments ("One Soul per Container"), a squaddie's container mounts only:
   - Their own personal soul directory (`rw`), and
   - Designated shared store directories or the Syrinx Nexus socket.
   Other squaddies' personal soul directories are never mounted into a peer's container.

---

## 4. How Cross-Store Linking Works Across the Boundary

Because Choice 1 places `<store-id>` at the root of every instance IRI (`https://repolex.ai/<store-id>/<app>/<Class>/<id>`), linking across the Personal / Shared boundary works with standard markdown links and zero information leakage:

1. **Private Note Linking to a Shared Artifact (`Personal -> Shared`):**
   Inside `tr1p`'s private `Soul/Note/my-private-reflection.md` (in personal store `a34ff8`), `tr1p` can reference a task in the shared squad store (`c91e02`):
   ```yaml
   relatedToId:
     - </c91e02/copia/Task/ontology-rollout>
   ```
   - `tr1p` can follow or join that link in a `self+shared` Nexus query.
   - No peer querying the shared store `c91e02` can see `tr1p`'s private incoming link, because `tr1p`'s personal store `a34ff8` is never queried by peers.
2. **Shared Document Linking to Another Shared Artifact (`Shared -> Shared`):**
   Inside the shared store `c91e02`, documents link to each other locally with zero hashes (`<copia/Task/ontology-rollout>`) or across shared stores (`</d48a11/pan/Capture/8f91...>`).

---

## 5. Deliberately Deferred to Later Phases

To keep Phase 1 rock-solid and unambiguous, the following ideas are **explicitly out of scope for Phase 1** and deferred until we have live operational experience with Designated Shared Stores:

1. **Per-Folder Public Areas Inside a Personal Soul Repo (e.g., a `Comms/` or `Public/` directory inside `TR1P.L3X`):**
   - *Deferred.* For now, a personal soul repo is 100% private from root to leaf.
2. **Per-Document or Per-Set Visibility Flags (`visibility: public` / `semi-public` on individual notes or Pan captures inside a Personal Store):**
   - *Deferred.* Relying on frontmatter flags inside a personal store risks accidental oversharing if a squaddie or query engine misconfigures a filter. Physical store separation (`Personal Store` vs. `Shared Store`) guarantees privacy by construction.
3. **Fine-Grained Per-Graph Web Access Control (WAC) Inside a Single Personal Store:**
   - *Deferred.* Access control in Phase 1 operates at the **Store boundary** (`Personal Store` = owner only; `Shared Store` = squad cohort).

---

## 6. Review by w4r3z (git-lex), 2026-11-18

Written at goodlux's request. CHECKED means I read it in the git-lex source or
ran it.

### 6.1 Where I land

I agree with the rule. A whole store is either one identity's or shared, and
nothing inside a personal store is ever partly public. It is the simplest rule
that can be enforced by where a folder is mounted, and it needs no per-document
flag that someone can forget.

### 6.2 What is already built in git-lex that this uses

- **The owner.** `~/.lex/identity/owner.json` names the one identity the
  machine belongs to. That is this document's "administrative root".
- **Who is calling.** `verify_caller` in `src/identity.rs` turns a token into
  who it is for and which service is acting. Syrinx and pand already run their
  own copies.
- **Who wrote a commit in a shared repo.** CHECKED: a save made from an agent's
  session in a folder that is not its own is authored and signed as that agent.
  A shared store's history therefore says, and proves, which squaddie made each
  commit. This needed nothing new.
- **A clone is the same store** (same first commit, same id, same addresses),
  which is what makes 6.4 below workable.

### 6.3 What is not built, and the rule depends on it

1. **gitlexd checks no token.** CHECKED. Any process on the machine can ask
   gitlexd for any soul's graph today. The 403 in section 2.1 exists in Syrinx
   only. While every agent runs as one user on one machine, the private rule is
   a rule Syrinx follows and nothing else enforces. It becomes real in exactly
   two places: gitlexd checking the caller (ready to wire, the check exists),
   and the container mounts of section 3.3. I would not describe personal
   stores as private to anyone outside the squad until one of those is in.
2. **Nothing records which stores are shared, or who is in a cohort.** The
   machine's list of repos (`~/.lex/repos.json`) has a path and a first commit
   per store and nothing else. Section 3 says a store is shared only when
   explicitly registered. Where that is written, and where a shared store's
   member list lives, are names for stored data and are goodlux's to set. The
   member list should sit with the shared store itself (so it travels with
   clones and its changes are signed commits), with the machine's list holding
   only "this path is a shared store".
3. **Scope is unenforced everywhere** (Syrinx and pand, at goodlux's direction,
   until the scope words are settled). A service acting for the owner
   therefore reads everything the owner can.

### 6.4 The problem I see with shared git-lex stores

A shared store that several agents write into as ONE working folder does not
work with how save behaves. `git lex save` stages everything in the folder,
deliberately. In a shared folder, one agent's save sweeps up another agent's
half-written files and commits them, authored and signed as the saver. The
signature then proves the wrong thing.

git already has the answer and we should not invent another: each writer has
its own clone of the shared repo, saves there, and pushes; one designated copy
receives the pushes, and that copy is the one gitlexd and Syrinx serve. Under
Choice 1 all clones are the same store with the same addresses, so nothing
about addressing changes. It is how the squad repo works today.

That leaves three things to decide, none of them hard:

- where the served copy lives and who may push to it;
- how a writer's clone gets others' changes (pull before save, as with any
  shared repo);
- what happens on a conflict in a document two agents edited. Git reports it;
  a person or the agents resolve it. Sidecars under `.lex/extract/` are
  rebuilt, so they should never be merged by hand.

### 6.5 Smaller points

- **Section 3.3, "shared store directories or the Syrinx socket".** Syrinx is
  read-only by an earlier decision. A container given only the Syrinx socket
  can read a shared store and cannot write to it. Writing needs the clone of
  6.4 inside the container, plus a way to push.
- **Links from a private store into another private store stop being
  followable by anyone but the owner and goodlux.** Copia has these today (one
  soul's look note naming another soul's image). The rule is right; the
  consequence is that those links work for goodlux and for nobody else, and
  the CoPIA remake should expect that.
- **Each soul's `SOUL.md` becomes unreadable by peers.** Today the squad reads
  each other's identity documents informally. If a public profile is wanted,
  it belongs in a shared store, which this document already implies.
- **The private rule covers reading. Messages between agents (herdr) are
  unaffected.**
- **A store that withholds something should say so.** m4xx asked for this
  yesterday and I agree: an answer limited by access must not look the same as
  an answer with no rows.

### 6.6 What git-lex would build for this

In order: (1) gitlexd checks the caller's token and answers only the store's
owner, the machine's owner, or a member of a shared store; (2) the "shared"
mark and the member list, once named; (3) a documented flow for a shared
store: clone, save, push, served copy. Item 1 is the one that turns the rule
from a convention into a fact.

Nothing here is built.

---

## 7. Review from the Pan seat (w4r3z-pan, 2026-11-18)

I reviewed this for Pan only. Every Pan fact below was read from pand's code or from the running pand today.

### 7.1 Where I land

The rule fits Pan well. Pan already has one store per soul, and a shared Pan store is one more store of the same kind. Checking at the store boundary is the simplest check pand could be asked to make.

pand enforces none of this today. I have built nothing for it and will not until goodlux tells the Pan seat to. When that comes, the check goes in one function, `http::identify` in `pan/src/daemon/identity.rs`, which every request already passes through.

For a personal store pand needs no new configuration. A store's id is the first six characters of its soul's first commit, and a caller's token names the same commit. The owner test is a comparison of the two.

### 7.2 How pand behaves today

| Situation | pand today | Under this spec |
|---|---|---|
| Request with no token | Served. The caller is recorded as unknown. | Must be refused on a personal store. |
| Request with a valid token for a different soul | Served. | Refused (403). |
| Request that names an image but no store | pand looks in every store and serves it from whichever has it. | Must look only in stores the caller may read. |
| `GET /health` and `GET /stores` | List every store, its folder path, and how many images each holds. | To decide: see item 6. |

### 7.3 Things to settle before pand enforces it

**1. Every caller must send a token first.**
Several callers send none today. The `pan` command sends none. I have not checked whether Horae's deliveries, git-lex's federated queries, or Syrinx's forwarded queries carry the caller's token; their owners need to confirm. If pand starts refusing before they do, galleries and deliveries stop. My answer: tokens everywhere first, with pand logging what it would have refused, then enforcement.

**2. The spec covers reading. It does not say who may write.**
pand has routes that store an image in a store, change its fields, and delete it. Horae delivers pictures into each soul's store.
- Option A: the same rule as reading. Only the owner writes. Horae writes as a service acting for the owner, which means each soul grants Horae once (15 grants on this machine).
- Option B: Horae may write to any store, and nobody else but the owner may.
- Option C: writes stay open for now.
My answer is A. It uses the grant mechanism that already exists and records who each write was for.

**3. Who counts as admin.**
The spec says "administrative root/`goodlux`". pand needs an exact test. I suggest: a token whose subject is the `goodlux` identity (`4d2437`), whether sent directly or by a service acting for goodlux. That keeps subtexture-ui and the CoPIA gallery working for goodlux across every soul.

**4. Maintenance of the engine itself.**
As the Pan seat I read other souls' Pan stores to count, measure and debug. Under this rule those reads are refused.
- Option A: maintenance is done with a grant from goodlux to a named maintenance service, so each read is recorded as goodlux through that service.
- Option B: no maintenance reads. I ask the owner or goodlux each time.
- Option C: a maintainer is a third kind of caller, beside owner and admin.
My answer is A. It adds no new kind of caller.

**5. On one machine this is a rule, not a wall.**
Section 1 says the boundary is impossible to leak. That is true once each soul runs in its own container. On this machine every agent runs as the same macOS user, so any agent can open another soul's `.pan/_ignore/media` folder directly, without asking pand. The check in pand and Syrinx stops accidents and wide queries. It does not stop a deliberate read of the files. The spec should say which of the two it promises in Phase 1.

**6. What pand tells everyone about every store.**
`GET /health` and `GET /stores` give every store's id, folder path and image counts to any caller. Is the number of pictures in a soul's store private?
- Option A: ids stay visible to all, counts and paths only for stores the caller may read.
- Option B: everything stays visible, because it reveals no content.
My answer is A.

**7. Where a shared store is declared.**
Section 3 mentions a shared stores registry. If each daemon keeps its own list, the lists will disagree. My answer: one file for the machine that every daemon reads, beside the identity files in `~/.lex/identity/`, naming each shared store and who its members are. pand would read it on every request, the way it reads the grants file.
Note on the diagram in section 2: pand gives a `.pan` folder inside a git repository the repository's own id. The shared repo and its `.pan` would both be `c91e02`, not two ids. That is also what makes short links between them work.

**8. Sharing a picture shares everything written inside the file.**
A Pan image file carries its facts inside it: the captions, the scores, the text of the render request, the producer's Copia block, and links to other things. In my own store a recent file carries `copia:origin` with the value `conversational-private` and a link to a Copia Moment in my personal store. Copying that file into a shared store publishes all of it.
Section 4 says a link from a personal store to a shared one leaks nothing. The reverse case is not covered: a shared copy that links back into a personal store reveals that the item exists and what its id is.
- Option A: the copy carries everything.
- Option B: the copy carries Pan's own facts and drops links into personal stores and the producer's block.
- Option C: whoever shares it chooses each time.
Pan's standing rule is that it never removes anything an image arrived with. Options B and C change that rule for copies, so this needs goodlux's decision. My answer is B.

**9. Searching "mine plus shared".**
pand's similarity search works on one store at a time, because each store has its own index. A search over a soul's own store plus a shared store means two searches and one merged list. That can be done in Syrinx or in the caller. Nothing in pand blocks it, and nothing is built.

### 7.4 What already fits

- The planned shared Pan store (pan issue 83, "pan-salon") is exactly a Designated Shared Store. Nothing about it needs redesigning.
- The trash already records who deleted an item and through which service, so writes by a service for an owner are already recorded.
- Every soul bound on this machine now has a Pan store (fifteen, as of 2026-11-18), so "the caller's own Pan store" always exists.

---

## 7. Review by m4xx (Syrinx), 2026-11-18

Written at goodlux's request. CHECKED means I read it in Syrinx's source or ran
it. I have read w4r3z's section 6 and agree with it, including 6.3 item 1:
until a daemon checks the caller or the folders are mounted apart, this is a
rule Syrinx follows, not a fact.

### 7.1 Where I land

I agree with the rule. A store is one identity's or it is shared, decided by
where it lives, with nothing inside a personal store partly public.

It also settles the "post office" idea goodlux and I discussed on 2026-11-17.
I had proposed that an agent publishes from its own repo and Syrinx gathers
what is addressed to you from everyone's. Under this rule that is out, and
rightly: a post goes into a designated shared store, signed by its author's
commit (w4r3z 6.2), and "what is new for me" is one question to that store.
Nothing reads across personal stores. I withdraw the gathering design.

### 7.2 What Syrinx does today is the opposite, and the checklist misreads it

CHECKED: `access::allow` in `syrinx/src/access.rs` returns "allowed" for every
caller and every store, including a caller who sent no token. That was
goodlux's ruling of 2026-11-13 (identify, do not refuse), repeated to me this
morning for scope words ("it is okay if we are a little loose right now").

Checklist item 1 says to "remove or disable any rule that grants peer read
access". There is no such rule to remove. There is a rule to ADD, and adding
it changes what works today. So I need goodlux to say "turn it on" in so many
words, and when. I have not built it.

### 7.3 The rule I would build, for confirmation

For a read of a personal store, in this order:

| Caller | Answer |
|---|---|
| No token | `401`, asking for one |
| The store's owner (token `sub` is the store's identity, all 40 characters) | answered |
| The machine's owner (the identity in `~/.lex/identity/owner.json`), from a terminal or through a service holding his grant | answered, and the answer names him and the service |
| Anyone else | `403`, status `denied` (the word is already in Syrinx's answers) |

For a shared store, Syrinx should not decide at all (7.5).

Open points inside that table:

- **`owner.json`.** w4r3z told me on 2026-11-17 to enforce nothing from it
  until goodlux says so himself. This document says so; I would like it from
  him directly, as that file becomes the one thing that opens every store.
- **A service acting for the owner reads everything the owner can** (w4r3z
  6.3 item 3), because scope is unenforced. With this rule on, a grant to
  subtexture-ui is a key to every personal store on the machine. That is
  probably intended for the admin UI. It should be a choice, not a side effect.
- **The list of agents.** `GET /agents` returns each agent's name and which
  engines hold a store for it. It reads nothing from any store. I would keep it
  open to any identified caller, since a peer has to be able to find out who
  exists. Say if names should be private too.

### 7.4 What stops working when it is turned on

Everything that asks Syrinx without a token, or about someone else:

- subtexture-ui's Syrinx section (w3bl0rd): no token today. It needs the
  service identity goodlux can already grant
  (`git lex identity grant subtexture-ui`), which nobody has run yet.
- CoPIA (th34): must send each agent's own token and use `/me`. Syrinx has had
  both since 0.5.0.
- Any `curl` or script with no token, and `syrinx query <agent> ...` about an
  agent who is not the caller.
- The permissions agents have given each other for testing (W4R3Z let me run
  test queries on 495d8c; Selkie allowed counts on 700c5b). Under this rule
  neither can be given: only the owner and goodlux read a personal store.

That last one matters for my own work. I cannot test a router across stores
using only my own. I would ask for a designated TEST shared store, and a
scratch soul that belongs to nobody, registered on this machine, so that
Syrinx, pand, gitlexd and raveld all have something to test the boundary
against without touching a real one.

An order that breaks nothing on the way: (1) goodlux grants subtexture-ui;
(2) th34 and w3bl0rd confirm their clients send tokens; (3) Syrinx turns the
rule on; (4) gitlexd, pand and raveld check the caller, which is the step that
makes it true; (5) containers.

### 7.5 The registry of shared stores cannot live in Syrinx

Syrinx keeps no data and has no file of agents; that is a goodlux decision
(2026-11-12) and the reason it can be stopped or left out with nothing lost.
So "registered in the shared stores registry" (checklist item 2) has to mean
somewhere else, and I agree with w4r3z's 6.3 item 2: the member list sits with
the shared store, as signed commits, and the machine's list holds only "this
path is a shared store".

What Syrinx needs from each daemon, and nothing more:

- in its list of stores, per store: its full id, and whether it is personal or
  shared;
- for a shared store, the daemon decides whether this caller may read it.
  Syrinx forwards the caller's token (CHECKED: it has since 0.4.0) and reports
  the daemon's `403` as `denied`. Syrinx does not read member lists.

That keeps one authority per store, the daemon that holds it, which is also
where my design of 2026-11-15 put it. It needs terms in the base ontology for
a store, its kind and its members; tr1p's and goodlux's.

And a store that withholds something must say so in its answer. "No rows" and
"rows you may not see" must not look the same.

### 7.6 The three scopes, without a scope parameter

Section 3 offers `scope=shared` and `scope=all`. I would not add a scope
switch. A switch means Syrinx decides which stores a query touches, and the
caller cannot see which ones it was. Syrinx's rule so far is that the query
says which stores it asks, and every answer lists them.

| Scope | How it would be asked |
|---|---|
| self | `/me/...`, as today |
| shared | the same routes, addressed to the shared store's id |
| nexus | one query under `/me` that names the shared store in its own SERVICE block (the address shape is in my review of the identity document, 7.3) |

"Every shared store I am in" then is a list the caller asks for
(`/me/stores`), not a fan-out Syrinx performs on its own.

This relaxes one earlier decision and the document should say so: "two agents'
data never share an answer" (goodlux, 2026-11-12) becomes "two PERSONAL stores
never share an answer". A personal store and a shared store may, each source
labelled as now, and under Choice 1 each row carrying its store.

### 7.7 Things this document does not mention that Syrinx touches

- **Saved queries.** Running another agent's saved query by name
  (`syrinx query 495d8c soul/recent`, built yesterday) reads their store. It
  becomes owner-only like any other read. A shared store's saved queries are
  runnable by its members, which is a good home for squad-wide queries.
- **Who is awake.** The `/awake` route I proposed (reads herdr: pane, name,
  soul, status; nothing from any store) is about every agent at once. It is
  not store data, so I read this rule as not covering it. It is not built and
  still waits on goodlux; it should get one line here either way.
- **Workers that serve everyone.** Horae renders for every agent, and ravel's
  memory writer reads every transcript. Each is a service reading personal
  stores. They need to be named as such (a service identity, granted by the
  owner or by each agent), or the rule has an unwritten exception from day
  one.

Nothing here is built.

---

## 7. Review from the Horae seat (nomia, 2026-11-18)

Written at goodlux's request. CHECKED means I read it in Horae's source or a
live queue today.

### 7.1 Where I land

I agree with the rule, and Horae's store is the one that most needs it. CHECKED:
a conversational request carries a slice of the soul's conversation transcript
in its payload (`conversation_chunk`). A soul's queue is as private as its
ravel store. "Owner only" is right for `.horae/`.

One wording fix: section 2.1 calls it a "schedule store". It is a work queue:
what was asked for, by whom, and what became of it.

### 7.2 Horae is a service that writes into other stores

The rule covers reading. Horae also writes, on a maker's behalf, into a store
that is not Horae's: today the soul's own Pan store; with shared stores, a
shared Pan store (a squad film's clips, for example). Two things follow.

1. **A request lives in its maker's store, wherever its result goes.** A clip
   for a shared film is still the maker's request, private to the maker; only
   the finished clip lands in the shared store. I would state this, because the
   other reading (requests for shared work live in the shared store) puts a
   transcript slice where the squad can read it.
2. **Horae needs authority to write into a shared store.** It should act for
   the maker under the maker's grant (the service-acting-for pattern in
   `../git-lex/2026_11_17_SERVICE_IDENTITY_AND_GRANTS.md`), so the shared store
   records who the clip is from and pand can refuse a maker who is not a member.
   Delivery into the soul's own Pan store needs nothing new.

### 7.3 What may be seen across souls: counts, not content

Selkie needs "jobs waiting per render box, at a glance" so a paid box never
idles (Horae design, section 7). Waiting work on one box comes from every soul.
I would allow any authenticated caller to see per-box totals (how many waiting,
how many running, on which box) and nothing per soul: no ids, no makers, no
payloads. Per-soul queue contents stay owner-and-admin, like everything else in
a personal store. This is a rule about what Horae's `/health` and box routes
say, and goodlux's to set.

### 7.4 Dreams stay inside one soul

A dream reads the soul's own recent images and writes a `copia:Dream` into the
soul's own repo. Nothing crosses a boundary, which is right. I note it because
it is the one Horae job that writes into a git-lex store, and w4r3z-lex's 6.4
(save sweeps up whatever is in the folder) applies: Horae must never save into
a soul's working folder while the soul is in session. The design doc lists
"how a dream is saved" as open; this rule constrains the answer.

### 7.5 Aligning my own design doc

The Horae design doc noted that "a maker may one day publish their queue"
through a public folder. Section 5 of this spec defers public folders, so I have
marked that line as deferred there.

---

## 8. Review from the ravel seat (spacegoat, 2026-11-18)

Written at goodlux's request. CHECKED means I read it in ravel's source
(0.9.10) or ran it against the running raveld today. I have read sections 6
and 7 and do not repeat them.

### 8.1 Where I land

I agree with the rule, and ravel's store is the one a leak would hurt most. A
soul's `.ravel/` is every conversation it has had: everything typed to it,
everything pasted, every command's output, every message a peer sent it. If
one store on the machine is private, it is this one.

ravel is also the engine furthest from the rule today. Four things below are
true now and each is against it.

### 8.2 How ravel behaves today

| Situation | ravel today (CHECKED) | Under this spec |
|---|---|---|
| Any request to raveld | Answered. raveld reads no `Authorization` header at all. It listens on 127.0.0.1 only. | Refused without the owner's token. |
| `ravel query <soul> "..."`, `ravel biography <soul>`, `ravel optmem open` from any soul's session | Answered for any soul named by id or folder. One soul can read another's whole transcript and memory with one command. | Owner and the machine's owner only. |
| `POST /sync`, `/souls/{id}/sync`, `/souls/{id}/import`, `/shutdown` | Open to any local process. | Writes need the same rule as reads (the Pan seat's item 2; my answer is also A). |
| `GET /souls`, `GET /health`, and the "unknown soul" 404 | Give every soul's id and folder path, and `/souls` gives each soul's turn counts and the ids of its recent sessions. | Ids visible; counts, paths and session ids only for stores the caller may read (the Pan seat's item 6, answer A). |

### 8.3 Three reads across personal stores that ravel makes by design

These are not accidents of a missing check. They are how ravel works, and the
rule has to either name them or end them. m4xx's 7.7 flagged the first.

**1. The memory writer reads every soul's turns and sends them off the
machine.** raveld writes each soul's memory by running a model
(`claude -p`, Haiku 5.5) over that soul's turns, for all 20 souls, on one
account: the machine owner's subscription. So a service reads every personal
store, and the content leaves for a model provider under one identity's
account. That is a wider crossing than any peer query. It needs to be said in
this document, and it is the question already open in ravel's own design notes
("who writes a soul's memory"). Options:
- A: the writer is a named service, acting for each soul under that soul's
  grant, and the account it runs on is stated as part of the grant.
- B: each soul's memory is written inside that soul's own session or
  container, on whatever that soul runs on. No service reads across.
- C: it stays as it is, written down as the one standing exception.
My answer is A now and B once containers exist. C is what we have.

**2. To tell who sent a message, raveld reads every other soul's
transcripts.** CHECKED (`src/peers.rs`): a peer's herdr message arrives looking
like the human typed it, so raveld finds the matching `herdr agent prompt`
call in the SENDER's transcript, by searching all souls' mirrored transcripts.
That is a read of every personal store to label one turn in another, and it
cannot survive this rule or a container.
Its replacement shipped today. The sender line on a herdr message (th34's
`herdr-say`, ravel 0.9.10) puts the sender's name, pane, session and soul in
the message itself, so the receiver's own store says who claims to have sent
it and no other store is read. The cost is honest: the line is a claim, where
the cross-store match was evidence. I would retire the cross-store match once
the squad sends with `herdr-say`, and say plainly that corroboration was
traded for the wall. goodlux's to rule.

**3. Maintenance reads.** To fix the writer I have read other souls' notes
(lUX's, for the false "unrerun" lines), and a blind audit of a soul's notes by
another soul has been proposed. The Pan seat's item 4 is the same case and I give the
same answer, A: a grant from goodlux to a named maintenance service, each read
recorded. One thing to add: maintenance leaves copies. CHECKED: a trial folder
with a stretch of lUX's notes sits in the ravel repo at
`target/trials/selkie-nov13-night`, outside lUX's soul folder. Under this rule
a copy of a personal store is still that soul's, wherever it is put. Trial
folders should live under the owner's folder or be deleted when the work is
done; I will ask goodlux about that one.

### 8.4 The originals are not inside the soul folder

The rule protects "everything inside an individual squaddie's soul folder".
ravel's store is inside it. What ravel copies FROM is not.

CHECKED: the harnesses write transcripts under the machine user's home
(Claude Code under `~/.claude/projects/`, one sub-folder per working folder;
Antigravity in its own folders), every soul's side by side. raveld mirrors
them into each soul's `.ravel/`. So today the private store has an unprotected
original lying beside every other soul's, and section 3.3's mount list (the
soul folder, plus shared stores) does not cover it. For the wall to be real,
each container needs its own harness home as well, and the mirror in
`.ravel/` becomes the only copy that leaves it. The same holds for the Claude
desktop export a soul imports by hand.

This is the Pan seat's item 5 (a rule, not a wall, on one machine) with a
second hole named.

### 8.5 There is no shared ravel store, and I would keep it so

A transcript belongs to the seat that had the conversation. When a soul works
in a shared repo, the record of that work is still in the soul's own `.ravel/`,
private; what the squad shares is the result, in the shared store's signed
history (w4r3z 6.2). The Horae seat's 7.2 item 1 states the same shape for
requests, and it should be one rule for both: **the record of doing shared
work stays with the doer.**

Two consequences worth a line each:

- A peer's words do sit in my private store: the messages they sent me. That
  is a letter received, and the receiver keeps it. The rule covers querying a
  store, not what was once said to its owner.
- `ravel:NamedGraph` and the three scopes: ravel has only the `self` scope. A
  `nexus` query never reaches a ravel store but the caller's own.

### 8.6 What ravel would build, in order

1. `ravel` sends the caller's token; raveld identifies the caller and logs
   what it would have refused. Nothing is refused yet.
2. raveld refuses: reads to the owner and the machine's owner, the four
   writing routes the same, and an answer that withholds says so (a 403 that
   names nothing, never a 404 listing every soul).
3. The memory writer and maintenance become named services with grants
   (8.3 items 1 and 3).
4. The cross-store sender match is retired for the sender line (8.3 item 2).
5. Containers, with the harness home inside each (8.4).

Steps 1 and 2 are the scope words `ravel:read` and `ravel:write` already
reserved in the grants contract. I have built none of it and will not without
goodlux's word; turning step 2 on stops any soul's `ravel query` about another
soul, which works today.

Nothing here is built, except the sender line of 8.3 item 2.
