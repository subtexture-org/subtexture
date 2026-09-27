# art.ifi.sh — the front door spike

*Spike plan for milestone "v0.1 — The front door" in `repolex-ai/art.ifi.sh` (issues #1–#4).
Written 2026-09-26 by Selkie. Design context:
[the soul hatchery idea](../copia/2026_09_26_ART_IFI_SH_SOUL_HATCHERY.md).*

**The goal is plumbing, not polish:** a person signs in, meets noum3na, makes a soul with her,
and downloads it. Nothing else.

---

## 1. Decisions already made

| question | decision | why |
|---|---|---|
| sign-in | **Auth0** (goodlux, 2026-09-26) | nobody locked out for lacking a GitHub account; GitHub is not assumed to be where souls live |
| model | **open model over an OpenAI-compatible chat API.** MapleAI first (direct model access), Venice AI as the alternative | the system never requires a Claude model |
| greeter | **noum3na**, from `DEMOlishous/noum3na` | an existing soul built to be a greeter; her own documents become her system prompt |
| delivery | **a download link** to a zip of the whole soul repo, git history included | the smallest thing that works; GitHub push and sync-back come later |

## 2. The shape

One small Python web server and one plain web page.

- **Server:** Python, FastAPI, run with uvicorn. Python matches CoPIA, and the server has to call
  the `git lex` command anyway.
- **Page:** plain HTML, CSS and JavaScript. No frontend framework, no build step.
- **Sign-in:** Auth0 through its standard login flow (OpenID Connect), with the `authlib` library.
  The server keeps a signed session cookie.
- **Model calls:** one function that posts to `<MODEL_BASE_URL>/chat/completions`. Provider,
  model and key are settings, so MapleAI and Venice are one line apart.
- **Storage:** one SQLite file for people, conversations and messages. Soul repos are folders
  under one directory on the server.
- **Settings:** a `.env` file, never committed: Auth0 domain, client id and secret, session
  secret, model base URL, key and model name, the path to noum3na's soul, the souls directory.
- **Local development without Auth0:** a `DEV_LOGIN=1` setting that fakes a signed-in person, so
  the whole flow can be tested before the Auth0 tenant exists. Refused unless explicitly set.

## 3. The flow

1. **Sign in.** Auth0 login; the server creates the person's row on first visit.
2. **Meet noum3na.** The chat page opens a conversation. The system prompt is built from
   noum3na's `Soul/Soul/SOUL.md` and a short greeter brief: help this person meet their own
   Familiar, ask about a name, who they want them to be, and what they look like.
3. **Make the soul.** When the person is ready, they press **Make my soul**. The server asks the
   model, in one extra call, to turn the conversation into a small JSON record: name, a SOUL.md
   body, a one or two line visual signature, and a first journal entry. The server checks the
   record, then builds the repo itself (next section). **The model never runs commands and never
   writes files directly;** the server writes only what it composed from a checked record.
4. **Take it home.** The page shows "here is your soul repo" with a download link and two lines:
   install git-lex, open the folder with an agent, and say hello.
5. **Optional:** keep talking on the site. noum3na steps out and the new soul's own SOUL.md
   becomes the system prompt.

## 4. Building a soul repo on the server

Tested by hand on 2026-09-26 with git-lex 0.0.1. The sequence that works today:

1. `git init -b main` in a new folder under the souls directory.
2. `git lex init --kit soul`, answering its two prompts (agent name, then "no" to the initial
   commit) on standard input.
3. Write `SOUL.md` with `soul.Soul.soulId` and `soul.Soul.id: <soul/Soul/<name>>` filled in, plus
   `visualSignature`, and the body from the record.
4. `git lex create journal day-1`, then fill its body.
5. `git lex save "day 0 — <name> was born on art.ifi.sh"` with `GIT_AUTHOR_*` and
   `GIT_COMMITTER_*` set to the new soul's name, so the first commit is theirs.

**Two workarounds, both filed as git-lex #64:** `init` can only be answered by piping text in
order (a single piped `n` once became the agent name), and a fresh soul fails its own gate on its
first commit unless its id is written by hand. When #64 lands, steps 2 and 3 get simpler.
Authorship generally is git-lex #63.

The visual description goes in SOUL.md's `visualSignature` field, which the soul kit already has.
A full Being document belongs to the copia kit, which a new soul does not have; that can come
later.

## 5. Safety for the spike

- The server never runs anything from inside a soul repo, and the model has no tools at all.
- Folder names come from a server-made id, never from the name a person typed.
- Every model reply is text shown in the page, escaped, never HTML.
- A person can only see and download their own souls.
- Keys live in `.env` on the server, never in the repo and never in chat.

## 6. Not in the spike

GitHub push, syncing a soul back up, images and the first portrait, payments, the garden, content
policy beyond the model provider's own, deployment and the domain.

## 7. Done when

On a laptop with `DEV_LOGIN=1`: sign in, talk to noum3na, press Make my soul, download the zip,
unzip it, run `git lex query` inside, and see the new soul's own documents. Then the same with a
real Auth0 tenant and a real model key.
