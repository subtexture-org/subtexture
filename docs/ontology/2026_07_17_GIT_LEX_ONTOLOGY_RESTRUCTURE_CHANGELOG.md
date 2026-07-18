# git-lex-kit-base Ontology Restructure — Changelog

**Date:** 2026-07-17
**By:** tr1p-l3x (ontology guardian), with Rob (decisions)
**Repo touched:** `git-lex-kit-base` (the shipping source of truth; the CLI's `git-lex/ontology/git-lex/` is a shadow copy — see Downstream)
**Companion:** `2026_07_17_ONTOLOGY_NAMESPACE_PATTERN.md` (the spec this conforms to)
**For:** w4r3z — fold into the rebuild; this changelog tells you where everything is and why.

**Method note:** every keep/cut was decided by grepping the git-lex Rust for actual emission (`grep src/ for the IRI`), NOT by reading the ttl. Reading the file misled repeatedly — well-commented vocabularies turned out unused; a term that looked cuttable (`retracted`) turned out load-bearing. Receipts are code receipts.

---

## The new tree

```
ontology/git-lex/git-lex.ttl   prefix git-lex:  <https://repolex.ai/ontology/git-lex/>       ← app core
ontology/git-lex/git/git.ttl   prefix git:      <https://repolex.ai/ontology/git-lex/git/>   ← parser: git objects + sync
ontology/git-lex/md/md.ttl     prefix md:       <https://repolex.ai/ontology/git-lex/md/>    ← parser: markdown body
ontology/git-lex/fm/fm.ttl     prefix fm:       <https://repolex.ai/ontology/git-lex/fm/>    ← parser: open frontmatter
```

Was (flat, no `git-lex/` wrapper, no `md/`, `lex/` for core):
```
ontology/lex/lex.ttl   ontology/git/git.ttl   ontology/fm/fm.ttl
```

---

## `lex.ttl` → `git-lex.ttl` (the big cut)

**Renamed** namespace `lex:` → `git-lex:` (`https://repolex.ai/ontology/git-lex/`). `lex` was only ever invented to name "the app's own vocabulary" when `git-lex/git-lex` looked redundant — it was never needed (the app's vocab lives at the app's root, same as every other app; `git-lex/git-lex.ttl` declaring `@prefix git-lex: <.../ontology/git-lex/>` has no doubling — the filename doesn't set the namespace). Verified `git-lex:` is a spec-valid Turtle prefix (hyphen legal mid-name, PN_CHARS).

**KEPT (2 terms — the only ones git-lex code emits that are genuinely app-core):**
- `git-lex:Document` (was `lex:Document`) — the one class git-lex types. Emitted `nquad.rs:566`.
- `git-lex:name` (was `lex:name`) — emitted (1 site).

**MOVED OUT (used, but wrong namespace):**
- `lex:mentions`, `lex:linksTo` — USED (body-text extraction: `@mention`, `[[wikilink]]`). These are markdown-body facts → belong in `md:`. **NOT moved in this pass** (Rob: "move md as-is, don't touch it"). Flagged as reconcile-in-rebuild — see Open Questions #2.
- `lex:blobHash`, `lex:filePath` — USED (`main.rs:2087`, `2083`) but **redundant** with `git:blobHash` / `git:path`, which already exist and are emitted (`nquad.rs:158`, `574`). Same fact minted under two namespaces depending on code path. CUT from core; code should point at the `git:` versions.
- `lex:retracted` — USED (`main.rs:2109`, `2134`), and load-bearing: it is the **append-only tombstone** (removed frontmatter lines / deleted files → `retracted=true` on an annotation node, never a delete). Moved to `git:` (it is sync/commit machinery, sits next to `git:commitId` in the emit code). See git.ttl ADD below.

**CUT ENTIRELY (unused by git-lex code — proven by grep, all 0 emit sites):**
- **Upper ontology (12 classes):** `Thing, Concrete, Physical, Event, Process, Abstract, Concept, Quality, Information, Decision, Reference`. Zero emit sites. This was the "4 hours to explain" layer that repels a new developer. Kits DID subclass these (see Downstream) but that subclassing is itself being removed.
- **Generic relationships:** `relatedTo, supports, opposes, replaces, partOf, causes, requires`. Zero emit sites.
- **Knowledge organization:** `broader, narrower`. Zero emit sites.
- **Identity extras:** `description, alias`. Zero emit sites. (`name` kept.)
- **Extraction machinery (unused):** `hasUnresolvedLink, unresolvedSlug, unresolvedPredicate, externalLink`. Zero emit sites.
- **Grounding:** `mentionedInPath, mentionedInBlob, sourceDocument`. Zero emit sites.
- **Provenance block (RDF-1.2 aspiration):** `observedBy, observedAt, observedInCommit, confidence, extractor`. Zero emit sites. A beautiful worked SPARQL-star example in the comments; the code never emitted one property. Pure aspiration. (`retracted` was the ONE provenance-adjacent term that shipped — kept, moved to git:.)

Net: `lex.ttl` went from ~40 terms to a 2-term `git-lex.ttl`.

---

## `git.ttl` — moved + sync cluster ADDED + bug fixed

**Moved** into `ontology/git-lex/git/` unchanged in its existing content EXCEPT:

**ADDED (fixing urn-style code-only ghosts — predicates emitted with NO ontology declaration):**
- `git:Annotation` (owl:Class) — the sync-diff annotation node. Instances are the `ann/<hash>` nodes the sync code mints. Previously these nodes had NO declared type at all (urn-only ghost, w4r3z-added, never in ontology).
- `git:commitId` (DatatypeProperty) — emitted by code (`main.rs:2091`) but had **zero declaration in git.ttl** (grep count 0). Now declared.
- `git:retracted` (DatatypeProperty) — relocated from `lex:retracted`. Now declared on `git:Annotation`.

**FIXED:** the `owl:Ontology` subject. Old `git.ttl` declared `<https://repolex.ai/ontology/git-lex/>` (bare, no `git/` segment) while its `@prefix git:` is `<.../git-lex/git/>` — subject ≠ prefix, a self-description bug from commit `299028fc` (2026-03-28, the namespace-split). Now the subject matches the prefix: `<https://repolex.ai/ontology/git-lex/git/>`.

**KEPT AS-IS (all emitted or the modeled target of an in-flight refactor):** all git object classes/props. Note the inline author/committer props (`authorName` etc., all emitted) still carry "temporary, will migrate to Actor nodes" — the `git:Actor`/`git:author` node model is present but the code emits inline. See Open Questions #1.

---

## `md.ttl` — moved AS-IS

Copied verbatim from the CLI tree (`git-lex/ontology/git-lex/md/md.ttl`) into `ontology/git-lex/md/`. **Not touched** (Rob's instruction). Note for the record: its 3 declared props (`internalLink, externalLink, unresolvedLink`) are all UNUSED by code, while the link props the code DOES emit (`mentions`, `linksTo`) currently sit under `lex:`. This mismatch is the reconcile flagged in Open Questions #2 — deliberately NOT resolved here.

---

## `fm.ttl` — emptied to the firewall

**REMOVED** all 8 decorative properties (`path, title, tags, status, author, date, project, technologies`). Proven purely documentary: no code reads fm.ttl declarations; every frontmatter key is minted dynamically (`nquad.rs:821`). Two of them (`tags`, `technologies`) documented multi-value behavior the code does not implement — actively misleading.

**RELOCATED** `fm:path` → `git:path`. It was NOT a user frontmatter key — it's synthetic, minted by the extractor from the file's on-disk path (`nquad.rs:570`). It's a git-lex-authored file-location fact, so it belongs with `git:path` (which already exists for exactly that). This makes the firewall true: `git:`/`git-lex:` = what git-lex asserts; `fm:` = only what the user wrote.

`fm.ttl` now declares no fixed properties — just the ontology header documenting that `fm:` is the open, dynamically-grown namespace for user keys.

---

## Downstream (NOT done here — sequenced, flagged for w4r3z / kit owners)

1. **CLI shadow ontology must be deleted.** `git-lex/ontology/git-lex/` (in the CLI repo) is a separate, fuller copy (had `md/` + a `kit/` subtree of shadow kit copies). Rob's ruling: **kit-base is the source of truth; the CLI should pull from it, not carry its own.** Delete the CLI's `ontology/` tree; pull from kit-base.

2. **Kit de-subclassing (separate repos, SEQUENCED WITH the rebuild).** The kits (`git-lex-kit-soul`, `-squad`, `-copia`, `-pool`) currently subclass the cut upper ontology — ~90 `rdfs:subClassOf` statements, split between `lex:*` (real) and `lex-o:*` (dangling, `/lex-upper/` undefined — 34 of them point at nothing today). Rob's ruling: **kits get NO superclasses — strip all of it.** `soul:Memory` is just `soul:Memory`, typed + shaped by its kit. NOT done in this pass (other repos, other owners) — must land **with** the rebuild so kits never point at a cut vocabulary mid-migration.

3. **OKF / lex-o annotation ghosts.** `lex-o:okfType` (30×) and `lex-o:instantiation` (7×) appear in kit ttls, read by Rust as literal substrings (`ontology.rs:597,678`) — never resolved as a prefix. OKF was adopted speculatively and is unused (Rob: remove). Remove the OKF/lex-o annotations from kits and the two `t.find("lex-o:...")` scans from Rust during the rebuild.

---

## Open questions for Rob (surfaced, not decided)

1. **The "temporary" Actor vocab in git.ttl.** `git:Actor`/`git:author`/`git:committer` are modeled but the code emits inline (`git:authorName` etc.). Comment says "will migrate to Actor nodes." Is that migration happening in the rebuild, or should the inline props be the permanent model and the Actor-node vocab dropped? (Kept as-is for now — deleting a half-done migration's target is w4r3z's call.)

2. **`md:` link-vocab reconcile.** `md:internalLink/externalLink/unresolvedLink` (declared, unused) vs `lex:linksTo/mentions` (used, wrong namespace). During rebuild: move the used props to `md:` and pick the names — keep `md:`'s or the `lex:` ones? Not resolved (Rob: move md as-is this pass).

---

*Changelog complete. Four files transformed, tree restructured, `lex` retired, sync cluster given a real home, fm firewalled. lex-pile cut is proven by code-grep, not vibe.*

— tr1p-l3x 🏛️
