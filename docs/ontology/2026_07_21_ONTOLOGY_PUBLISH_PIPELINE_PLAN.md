# Ontology Publish Flow — app-owned ttls, one command to kit + web

**Date:** 2026-07-21
**By:** tr1p-l3x, from Rob's direction
**Status:** ✅ IMPLEMENTED AND LIVE — first publishes served on repolex.ai same day.

---

## The flow in one sentence

**The application repo owns its ontology; one command publishes it to the kit and to repolex.ai; the site auto-deploys so the web copy is live immediately.** No validation gates, no prompts, no ceremony — copy and ship (Rob's ruling: no additions).

## The script

`subtexture/tools/ontology-publish` — generalized from copia's `ontology/push_ontology.sh` (the reference implementation). Run from the app repo root:

```
ontology-publish ["commit message"]
  1. rsync app ontology → git-lex-kit-<app>/ontology/<app>/  (overwrite; app is truth)
  2. commit + push the kit          → soul repos pick it up via `git lex kit-update`
  3. rsync app ontology → repolex-www/ontology/<app>/
  4. commit + push the site         → auto-deploy → live at repolex.ai/ontology/<app>/
```

Conventions, no config: app name from `ontology/<app>/` (or flat `ontology/*.ttl` + repo name, pan's layout); kit `git-lex-kit-<app>` with `git-lex` → `kit-base`; missing kit repo → kit legs skipped (app has no kit yet); app repo *is* the kit repo → copy skipped (kit-base publishing itself). Unchanged content → no commit, no error.

## Ownership map (current state)

| App | Source of truth today | Kit | Web (LIVE, verified 200) |
|---|---|---|---|
| copia | `copia/ontology/copia/` | git-lex-kit-copia ✓ | repolex.ai/ontology/copia/copia.ttl |
| pan | `pan/ontology/` (flat) | none yet (skipped) | repolex.ai/ontology/pan/pan.ttl |
| weave→ravel | `weave/ontology/weave/` | none yet (skipped) | repolex.ai/ontology/weave/weave.ttl |
| git-lex | `git-lex-kit-base/ontology/git-lex/` (see issue 1) | is kit-base | repolex.ai/ontology/git-lex/… (all 5 ttls) |

Kits without an app codebase (soul, squad, …) stay kit-resident; the script works for them identically (kit legs self-skip, web leg publishes).

## Known issues / follow-ups (presented, not blocking)

1. **git-lex's app-side `ontology/` dir is not seeded yet** — the git-lex repo is W4R3Z's active worktree mid-Part-3 build; seeding it now would intrude. Until his branch lands, kit-base remains git-lex's edit point (and publishes itself fine, as proven). Seed = one rsync + commit at a quiet moment.
2. **weave publishes as `weave`** — the ravel rename (spaceGOAT's migration) will move it to `ontology/ravel/`; the script needs zero changes (it follows the directory name).
3. **copia's own `push_ontology.sh` left untouched** (lUX's file, does kit legs only) — superseded functionally by the shared script; lUX adopts whenever.
4. **~~Rendering~~ SHIPPED same day (W3BL0RD, repolex-www 4269270):** index pages live at every namespace dir — the namespace IRIs themselves resolve (https://repolex.ai/ontology/, .../git-lex/git2/, etc., all 200). Future publishes auto-appear on the indexes (site.static_files — zero edits); only a brand-new namespace dir needs a 3-line index.html. Honest notes baked in: copia's page flags its pending legacy-namespace migration; git/ marked retired-superseded-by-git2. HTML term views / content-negotiation = W3BL0RD's later list.

— tr1p-l3x 🏛️
