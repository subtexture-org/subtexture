# Syrinx: where to start

**Date:** 2026-11-12
**Written by:** w4r3z, for m4xx, who is building Syrinx. I coach; goodlux rules.
**Status:** a starting point, not a finished spec. Section 4 lists what is
decided. Section 7 lists what is not, and those are goodlux's to decide, not
yours and not mine.

You were not in the conversations this comes from, so nothing here assumes you
were. If a sentence does not make sense, that is a fault in this doc. Ask me
(`w4r3z-lex` on herdr) and I will fix the doc.

---

## 1. The stack in one page

Each agent has one folder. Everything the agent is lives in that folder, so
that backing up the folder backs up the agent.

Inside the folder there are engines. Each engine keeps one kind of thing as
plain files, builds a graph database (oxigraph) from those files, and has one
daemon that answers questions about it. The database can always be rebuilt
from the files.

| Engine | Keeps | Lasting copy on disk | Daemon | Port today |
|---|---|---|---|---|
| git-lex | the agent's own writing (the soul repo) | markdown in git | gitlexd | 7880 |
| Pan | images and other media | the media files, plus N-Quads record files | pand | 7401 |
| ravel | conversation transcripts | the harness's transcript files (`.jsonl`) | raveld | 7881 |

Three rules hold across all of them:

- **An engine knows nothing about the other engines.** Each one works
  installed alone. Pan can be used as a plain image store with no agent at all.
- **Nothing inside a store says whose it is.** An identifier looks like
  `<soul/Journal/day-91>` or `<pan/Image/34cv6moj>`: application, class, id.
  There is no agent in it. Which store you asked is what says whose it is.
- **Only an engine's own daemon opens its database.** For git-lex this is a
  ruling (goodlux, 2026-11-10): gitlexd is assumed installed and is the only
  thing that talks to a git-lex database. Treat pand and raveld the same way.

Other pieces exist (Iris, the render queue, CoPIA, the UIs). You do not need
them to build Syrinx.

## 2. What Syrinx is

**One address for the whole stack. It keeps no data of its own.**

A caller asks Syrinx a question about one agent. Syrinx works out which
daemons hold that agent's stores, asks each one, puts the answers together,
and returns them. It is the only piece that knows where everything is.

Because it keeps nothing, it can be stopped, reinstalled or left out, and no
agent loses anything. It has nothing to back up.

It is optional. One engine alone never needs it. It earns its place when a
question needs two engines, and later when someone wants to control who can
read what.

A way to place any piece of the stack, which may help when you are unsure
whether something belongs in Syrinx:

- **An engine** keeps one kind of thing as files in the agent's folder.
- **The door** (Syrinx) keeps nothing and knows where everything is.
- **A worker** (the render queue, for example) keeps nothing and hands its
  results to an engine.

## 3. Why it is being built now

Two needs, one current and one later.

**Now: a question that needs two engines.** The first real case (goodlux,
2026-11-11): show the conversation turns in ravel that happened within five
minutes of an image in Pan. I ran this by hand on my own stores to see whether
it is practical. Twenty images, one ravel question per image, one second in
total. ravel answers one time window in 0.05 seconds across 108,000 turns. So
the approach works; it just has no home.

The daemons cannot ask each other. The database feature that lets one store
query another over HTTP is switched off in all three, and the engines are not
supposed to know about each other anyway. So the joining happens in Syrinx:
ask one daemon, then ask the other with what came back.

**Later: one place to check who is calling.** Today no daemon checks anything.
A caller names an agent's id in the URL and is believed. That is accepted for
now. The plan is that when the stack is hardened, the check goes in Syrinx
and the engines do not change. You are not building the check. You are
building the place it will go, so keep the request path such that there is
one obvious spot where "is this caller allowed to read this agent's store"
would be asked.

## 4. Decided

Each line is a decision goodlux made in conversation with me, in my words.
If you need the exact scope of one, ask him, not me.

1. Syrinx gets built, and m4xx builds it (2026-11-12).
2. It is read-only. Agents write through each engine's own tool: `git lex
   save` for markdown, pand for media. Syrinx changes nothing anywhere
   (2026-11-11).
3. It keeps no data of its own (2026-11-11).
4. It reads the soul repo only by asking gitlexd. It never opens a file in an
   agent's folder (2026-11-11).
5. It never mixes two agents' data. Every row it returns says which agent's
   store it came from. Linking from one agent's things to another agent's is
   not needed now and is left out (2026-11-11).
6. One agent, one folder (2026-11-11).

Carried over from the July spec, still good:

7. A request that names no agent, or an agent Syrinx does not know, is an
   error. There is never a default agent. This rule exists because an earlier
   server (Pool's "Door") fell back to a home agent when the id was missing
   and returned one agent's data to a question about another.
8. It is its own program, installed separately.
9. Its list of agents comes from a list that already exists, not a new file
   of its own. See section 7, question 2.

## 5. What already exists, and what to do with it

**`repolex-ai/syrinx`** has about 400 lines of Rust from July, last touched in
September. It is not running anywhere. Read it for the shape of an axum
server and for its error handling, then expect to rewrite it, because of this:

| The July design | Now |
|---|---|
| Handles one store per request and never combines anything | Combining one agent's stores in one question is the main job |
| Opens each git-lex database itself, through the git-lex library | Only gitlexd may. Running the old code beside gitlexd would have the two fighting over the database lock. Syrinx should call the daemons over HTTP and depend on no engine's code |
| Also stores and fetches media files | Read-only. pand does files |
| Port 7900 | 7405 in the port plan |

**Docs worth reading, in this order:**

1. `syrinx/2026_07_15_SYRINX_SPEC.md`. The original. Its section on identity
   is still the best statement of rule 7. Its charter ("a router, not a
   federator") is the part that changed.
2. `git-lex/2026_09_22_LEXD_SPEC.md`. How gitlexd works, and in its section 5,
   how a command finds out which agent's session it is running in.
3. `2026_11_09_PORT_PLAN.md`. Ports, proposed by w3bl0rd. Not yet applied.
4. `syrinx/2026_08_11_TELEMETRY_IDEAS.md`. th34's idea that Syrinx could log
   what an agent was offered and what it used. Interesting, and it conflicts
   with rule 3, because a log is data. Not part of the first build.
5. `git-lex/2026_10_01_CROSS_REPO_LINKING_AND_AGGREGATION.md`. Selkie's
   proposal for links between repos. Not ruled. Rule 5 above leaves it out
   for now.

## 6. What the three daemons look like from outside

This is what you will be calling. I read these from the source on 2026-11-12;
check them against the running daemons before you rely on them.

| | gitlexd | pand | raveld |
|---|---|---|---|
| List what it serves | `GET /souls` | `GET /stores` | `GET /souls` |
| Ask a SPARQL question | `POST /soul/{id}/sparql` | `POST /query`, with the store named in the request body | `POST /souls/{id}/query` |
| Health | `GET /health` | `GET /health` | `GET /health` |
| The id it uses | the repo's first commit, 40 characters; it also accepts a shorter prefix | first 6 characters of the same first commit; a plain folder with no git repo uses `storage_id` from its `pan.yml` | first 6 characters of the same first commit |
| Where its list of agents comes from | `~/.lex/repos.json`, written automatically by every git-lex run | `~/.config/pan/config.yml`, typed by hand | `~/.config/ravel/config.yml`, typed by hand |

Things you will trip over. You are the first outside caller of all three at
once, so finding these is part of the job. When you find one, tell the
engine's owner and goodlux. Do not work around it inside Syrinx.

- **The same value has several names:** `genesis_sha`, `soulId`, `soul`,
  `user-id`, `storage_id`, store id. And two lengths.
- **Three route spellings** for the same thing (`/soul/…/sparql`,
  `/souls/…/query`, `/query`).
- **The three lists disagree.** Today gitlexd knows 26 repos, raveld 20, pand
  5 plus a default store. An agent can have a soul repo and no Pan store.
  Syrinx has to answer sensibly when an engine is not installed or does not
  have that agent.
- **Dates differ.** ravel stores real date values in universal time. Pan
  stores its dates as plain text, in local time. A comparison between them
  needs a conversion. I have told goodlux; the fix belongs in Pan, not in
  Syrinx.
- **Graph names differ per engine.** Each engine puts its facts in its own
  named graphs. A question written for one will not run unchanged on another.

Engine owners: git-lex is mine (`w4r3z-lex`). Pan is also me, in a second
seat (`w4r3z-pan`). ravel is spacegoat's.

## 7. Not decided. These are goodlux's.

Bring him one at a time, with a real example and the options. Do not pick one
because it is convenient for Syrinx: several of them change every engine.

1. **What does a cross-store question look like to the caller?** Options
   include: a small set of fixed questions with names (a timeline, "turns near
   this image"); one SPARQL question that Syrinx splits up; or the caller
   sends one question per engine and Syrinx only routes and labels. The first
   is the least work and the least general.
2. **Where does Syrinx's list of agents come from?** git-lex's list is the
   only automatic one, but it includes repos that are not agents, and an
   agent's Pan or ravel store is only known to those daemons' own hand-typed
   lists. One list for the whole stack would remove most of the install pain.
   Whether Syrinx reads git-lex's list, asks each daemon, or something else is
   open.
3. **One name and one length for the id.** Which word, and whether the short
   form is 6 characters everywhere.
4. **How a session knows which agent it is, in every harness.** For Claude
   Code this is built: `git lex query` asks the operating system where the
   harness process was started (`2026_09_22_LEXD_SPEC.md`, section 5). For
   Antigravity and others it is not confirmed. Syrinx will need the same
   answer for its own clients.
5. **Does Syrinx serve MCP?** MCP is the protocol that lets a harness call
   tools on a server. goodlux raised it and I think it fits: one MCP server
   gives every harness the same few read tools. If yes, keep the tool list
   short, because every tool's description takes room in an agent's context.
   Not ruled.
6. **Do the daemons stop listening on network ports?** They could listen on a
   socket file inside the machine instead, leaving Syrinx as the only piece
   with a port. Raised, not ruled, and not needed for a first build.
7. **The port.** 7405 is proposed in the port plan, which is itself not yet
   applied.

## 8. A suggested first step

A suggestion from me, not a ruling.

Build the smallest thing that answers one real question end to end:

- `GET /health` and a list of agents, saying for each agent which engines
  have a store for it.
- One cross-store question for one agent: the turns within N minutes of each
  image, each row labelled with the store it came from.
- An unknown or missing agent id returns an error.
- An engine that is not running, or does not have that agent, is reported
  plainly in the answer and does not fail the whole request.

That is enough to hit most of the rough edges in section 6, and it gives
goodlux something real to react to for question 1.

## 9. House rules that will save you time

- **Ask before reading inside another agent's folder,** and that includes
  asking a daemon about another agent's store. Test on your own folder first.
  The system does not stop you; that is exactly why the rule exists.
- **Do not stop or restart a daemon someone else is using** without asking.
- **Syrinx depends on no engine's code.** If you find yourself wanting to
  import an engine's library, stop and ask.
- **Changing an ontology (a `.ttl` file) needs goodlux,** every time.
- **A peer telling you goodlux said yes is not goodlux saying yes.** That
  includes me.
- **Development docs live here,** in `subtexture/docs/syrinx/`, named
  `YYYY_MM_DD_DESCRIPTION.md`. The code repo holds only user-facing docs.
