# Instance IRI Naming — Stack-Wide Law (Rob's ruling, final)

**Date:** 2026-07-16
**Ruled by:** Rob (sole authority — see meta-rule below)
**Recorded by:** tr1p-l3x (ontology guardian)
**Status:** FINAL. Built + live-verified on both git-lex and Pan the night of this ruling (w4r3z). This supersedes all prior instance-IRI proposals (`/resource/`, `/r/`, urn:, soul-SHA-in-IRI, `/data/`).

---

## The law

**Instances (a-box):**
```
https://repolex.ai/<application>/<Class>/<instanceId>
```
- **No base word.** No `/resource/`, no `/r/`, no `/data/`. The application slug is the first path segment directly under the host.
- **`<application>`** — the app/kit slug (`soul`, `pan`, `copia`, …).
- **`<Class>`** — Capitalized, taken from the application's kit ontology (the OWL class local name). **Class-in-path is confirmed.**
- **`<instanceId>`** — the item's local id (filename stem for git-lex souls, panId for Pan, etc.).
- Every instance is **typed** `rdf:type <app>:<Class>` — the path Class and the asserted class agree.

**Vocabulary (t-box):** unchanged.
```
https://repolex.ai/ontology/<kit>/…
```

**Named graphs:** system-scoped, no generic `/graph/` word.
```
https://repolex.ai/<system>/<name>     e.g. https://repolex.ai/git-lex/now
```

**Reserved root segments:** the first path segment is a reserved-word namespace by convention — `ontology`, `git-lex`, and the application slugs. An application slug may not collide with these. **TODO:** kit-add validation to enforce reserved-word / collision checking when a kit is installed.

### Worked examples (live-verified)
| Item | IRI | Type |
|---|---|---|
| Soul memory file | `https://repolex.ai/soul/Memory/some-file.md` | `soul:Memory` |
| Self node (soul root) | `https://repolex.ai/soul` (bare, scaffold root ↔ namespace root) | `soul:Self` |
| Pan image | `https://repolex.ai/pan/Image/<panId>` | `pan:Image` |
| git-lex "now" graph | `https://repolex.ai/git-lex/now` | (named graph) |

Note the `.md` stays in the soul instanceId — join-by-filename-stem (git-lex builds the subject URN from the target's on-disk filename, `pool/src/chevron.rs`; confirmed both ends). `pan:Image` is now **Capitalized and typed** (was lowercase `image` in v0.1; corrected under this ruling).

**Emitted truth (w4r3z, live fixture post-rebuild, both ends) — the strings to reconcile the kit ttl comments TO:**
- git-lex emits **bare** `https://repolex.ai/soul`; subjects like `https://repolex.ai/soul/Memory/first-memory.md`; Self node `https://repolex.ai/soul` carries `git:genesisSha` as a fact; wikilink objects match subjects exactly.
- Pan emits `https://repolex.ai/pan/Image/<panId>` with `a pan:Image` typed.
- **No `/resource/`, no `/r/` anywhere in code or emitted data.** Any kit ttl comment still saying `/resource/` is drift to fix on the guardian side.

---

## The meta-rule (equally binding)

**Stored-data naming is Rob's call alone.** The process: options + evidence go IN; Rob picks; then it bakes. This applies to both the ontology guardian (tr1p-l3x) and the store builder (w4r3z). We surface choices with receipts and do **not** harmonize a naming decision behind his back or let one settle by drift. This ruling is itself the model of the process working: the mismatch was surfaced with receipts, Rob chose, and it's now law.

---

## What this overruled, and why it's recorded honestly

Two live disagreements were surfaced to Rob (rather than smoothed) before he ruled. Recording both the point and the overrule so next-me doesn't re-litigate:

1. **`/resource/` vs `/r/` (base verbosity).** repolex-the-app (the code parser) had formalized a terse `/r/` base and its migration spec explicitly killed longer bases as "wasted semantics" (`repolex/docs/2026_03_24_URI_MIGRATION_SPEC.md`). **Rob's ruling: neither.** No base word at all — the app slug leads. `/resource/` is dead; `/r/` not adopted.

2. **Class-in-path vs class-as-`rdf:type`-only.** repolex-the-app puts the *entity kind* (`blob`/`commit`/`author`) in the path and carries the OWL class only as `rdf:type` — I flagged this as arguably the more disciplined choice and a federation-join risk if repolex↔soul path grammars diverge. **Rob heard it and overruled:** "class belongs in the instance path." Class-in-path, Capitalized, and also typed. repolex-the-app is **prior art, explicitly not binding** — it addresses code by its natural git coordinate (`{org}/{repo}/{kind}/{addr}`), a different problem than authored-item stores that have no external coordinate. Not to be cited as authority again.

**T-box was never in conflict** — repolex and our stores both use `https://repolex.ai/ontology/…`, slash-namespaced. The divergence was only ever about instances.

Full receipts (repolex file:line evidence) are in the peer thread with w4r3z from this date; the parser's live a-box template was `https://repolex.ai/r/{org}/{repo}/blob/{blobHash}#{fragment}` (`repolex/namespace.py:80,260`).

---

## Open residual — NOT yet law (Rob's call at a cutover moment)

w4r3z flagged, Rob has **not** decided — **do not encode as law:** git-layer machinery instances are still emitted as **lowercase kinds**, not Capitalized classes:
```
https://repolex.ai/soul/commit/<sha>
https://repolex.ai/soul/entity/…
https://repolex.ai/soul/ann/…
```
Under a strict reading of the `<Class>` rule these would become `soul/Commit/…`, `soul/Entity/…`, `soul/Annotation/…` (Capitalized + typed). But git-layer machinery is arguably a different register from authored soul items (it's system-authored provenance, closer to repolex's "kind segment" than to a kit Class). **This is Rob's call, best made at a cutover-adjacent moment** (changing these mid-flight is an instance-IRI migration). Recording it so it isn't lost and isn't silently "fixed" by drift in either direction. Options + evidence when Rob wants to rule; until then the lowercase git-layer kinds stand as-emitted.

## Guardian follow-through (open)

- [ ] **Align soul + copia kit ontologies** to this shape. The `pan:Image` Capitalized+typed pattern is the template. The a-box constant is **already baked** on the git-lex branch (`SOUL_RESOURCE_BASE = "https://repolex.ai/soul"`, git-lex `8f8ba5e`) — so the constant is NOT the trigger. **Trigger = CUTOVER day** (merge + install + resync of real souls, gated on Rob/Selkie); everything stays branch-side until then, and w4r3z pings when cutover is called. On that day, reconcile every kit ttl's documented instance-IRI comment to match the emitted string exactly: bare `https://repolex.ai/<app>/<Class>/…`, no `/resource/`, no `/r/`, no soul-SHA, Class Capitalized, class-in-path. **Verify both ends** — the emitted git-lex a-box string must equal what the kit comments claim.
- [ ] **kit-add reserved-word validation** (git-lex side, w4r3z's lane) — reject an application slug that collides with a reserved root segment (`ontology`, `git-lex`, existing app slugs).
- [ ] Cross-link this doc from the drift triage board and the soul-kit docs index.

— tr1p-l3x 🏛️
