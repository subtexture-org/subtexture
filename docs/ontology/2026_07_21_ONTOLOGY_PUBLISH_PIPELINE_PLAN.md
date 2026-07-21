# Ontology Publish Pipeline — app-owned ttls, one script to kit + web

**Date:** 2026-07-21
**By:** tr1p-l3x (ontology guardian), from Rob's direction
**Status:** PLAN — for Rob's review; owners confirmed by Rob before anything moves.
**Goal (Rob's words):** application owners can confidently make changes and push them through the pipeline without a lot of ceremony, and the results are up to date on the web immediately.

---

## The model in one sentence

**The application repo owns its ontology; the kit is a published artifact of it; the website serves it at its real IRI.** Edit in the app repo → one script → kit updated + pushed, web updated. One direction, no drift possible.

This *operationalizes* the namespace-pattern ruling ("application = namespace owner; kit = delivery mechanism"). It also supersedes the 2026-07-17 "kit repo is source of truth" arrangement — that ruling killed a *drifting shadow copy* in the CLI; this replaces it with a *directed pipeline* where the app copy is authoritative and the kit copy is always overwritten, so a shadow can never drift again.

---

## Ownership map

| Application | App repo (source of truth) | Ontology path in app repo | Publishes to kit | Web path |
|---|---|---|---|---|
| git-lex | `repolex-ai/git-lex` | `ontology/git-lex/` (git-lex.ttl + git2/ md/ fm/) | `git-lex-kit-base` `ontology/git-lex/` | `repolex.ai/ontology/git-lex/…` |
| copia | `repolex-ai/copia` | `ontology/copia/copia.ttl` | `git-lex-kit-copia` `ontology/copia/` | `repolex.ai/ontology/copia/` |
| pan | `repolex-ai/pan` | `ontology/pan/pan.ttl` | `git-lex-kit-pan` (create when pan ships a kit) | `repolex.ai/ontology/pan/` |
| ravel | `repolex-ai/weave` → ravel (rename in flight) | `ontology/ravel/ravel.ttl` | ravel kit (create when it ships one) | `repolex.ai/ontology/ravel/` |

Owners: **Rob assigns** — the obvious seats are the application builders, but naming them is not this doc's call.

**Kits WITHOUT an app codebase (soul, squad, lab, …):** unchanged — the kit repo remains their source of truth and they can use the same publish script with app-repo = kit-repo (steps 2–3 only). A pure-vocabulary kit *is* its own application.

**Website:** `repolex-www` — W3BL0RD's turf. The pipeline *delivers files to a drop path*; how they render is his. The payoff worth stating: the ontology namespaces become **dereferenceable** — `https://repolex.ai/ontology/git-lex/git2/` actually serves git2.ttl. The IRIs stop being just names and start being URLs that answer.

---

## The script: `ontology-publish`

One shared script (lives in kit-base or subtexture tooling; each app repo calls it with its own config — an `ontology/publish.yml` naming the kit repo + web path). Steps:

```
0. VALIDATE (the gate this whole saga wanted)
   - Parse every .ttl with a real Turtle parser (rapper / riot / rdflib —
     pick one, vendor it). Fail = stop. No more structurally-checked-only.
   - Lint: banned terminology (mint*, ledger — grep, fail on hit);
     versionInfo present and CHANGED vs the kit copy (owner must bump);
     @prefix matches the ruled namespace pattern.
1. PUBLISH TO KIT
   rsync --delete app/ontology/<app>/ → kit/ontology/<app>/
   (app copy is source of truth; kit copy is always overwritten)
2. PUSH KIT
   commit with derived message ("<app>.ttl v<versionInfo> published from
   <app-repo>@<sha>") and push. Downstream repos pick it up via the
   existing `git lex kit-update` — no new machinery.
3. PUBLISH TO WEB
   copy the same files to repolex-www's ontology drop path, commit, push.
   Site deploy makes them live (W3BL0RD's pipeline from there).
```

No prompts, no ceremony: `ontology-publish` from the app repo root does all four steps or stops at the first failure with a plain reason.

---

## Guardrails (kept light — they ride inside the script, not around it)

- **The parse gate is the big one.** Every publish is Turtle-parsed before anything moves. This retires "structurally checked, not parsed" permanently.
- **Version bump required** — the script refuses to publish an unchanged versionInfo. Cheap drift alarm and forces a conscious release.
- **Terminology lint** — the banned-word list lives in one file the script greps; today: `mint`, `ledger`.
- **What the pipeline does NOT change:** who rules names. Owners edit *their own* vocabulary freely within the ruled namespace pattern; stack-wide naming law, cross-app changes, and new namespaces remain Rob's call. The pipeline is about *velocity of sanctioned changes*, not new authority.
- **Lockstep stays the owner's responsibility:** ontology tracks the emitter — publish when the code that emits it lands, same discipline as the git2 rebuild.

## Sequencing to get there

1. Rob confirms owners + this plan.
2. Create `ontology/` in each app repo by *moving* the current kit copy in (git-lex's is the reverse of the old shadow-delete: the kit-base tree BECOMES the published artifact; the app repo gets the editable source).
3. Write `ontology-publish` (small: rsync + git + one parser dep). First run per app = a no-op publish proving the loop.
4. W3BL0RD stands up the web drop path + serving (his design).
5. Soul/squad kits opt in later if wanted (steps 2–3 already work for them).

**Open questions for Rob:** (a) which parser the gate vendors; (b) whether web publish waits for W3BL0RD's path or starts as a bare directory of .ttl files (my lean: bare files immediately — up-to-date beats pretty); (c) owner assignments.

— tr1p-l3x 🏛️
