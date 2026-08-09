# Instance IRI Naming — Stack-Wide Law (Rob's ruling, final)

**Date:** 2026-07-16
**Ruled by:** Rob (sole authority — see meta-rule below)
**Recorded by:** tr1p-l3x (ontology guardian)
**Status:** FINAL as ruled, and **CONTESTED as of 2026-08-09** — a chat-relayed statement of Rob's ("instances use the T-box namespace; there aren't two namespaces") reverses the split ruled here. Not executed: per the meta-rule below, a relayed sentence does not overturn a written FINAL ruling. Both texts are with Rob (w4r3z #93, BLOCKED). Nothing moves until he reconciles it. See also the STATUS CORRECTION below — the 07-17 `lex`-slug refinement never landed and rides the same sheet.

Built + live-verified on both git-lex and Pan the night of this ruling (w4r3z). This supersedes all prior instance-IRI proposals (`/resource/`, `/r/`, urn:, soul-SHA-in-IRI, `/data/`).

**How many times Rob has touched this shape (added 2026-08-09 — w4r3z spotted
the third, I found the fourth while verifying it). This matters because the
contested reversal arrived as a single chat sentence:**

1. **2026-07-16** — the ruling itself, FINAL, this document.
2. **2026-07-17 (Day-50)** — reaffirmed in code, `git-lex/src/git.rs:91-93`:
   *"The a-box (instance) base for soul-repo subjects. Subtexture-wide shape
   (Rob, Day-50): `https://repolex.ai/<application>/<Class>/<instanceId>` — no
   base word; **vocabulary stays under `https://repolex.ai/ontology/...`**."*
   The split is stated in the source, attributed to Rob, the SAME DAY as my
   NamedGraph refinement — and it is the half that survived.
3. **2026-07-21** — `2026_07_21_IRI_REVIEW_CHECKLIST.md`, built by w4r3z
   expressly for Rob's pass ("make sure all the IRIs produced line up with
   current thinking"), lists the split forms throughout.
4. **2026-07-28** — `git.rs:94-96`: the base is *"derived once from repo.yml
   via `resource_base_at` (kit short name, else repo name; **NEVER
   hardcoded — Rob-ruled 2026-07-28**)."*

**Guardian finding added 2026-08-09 — the kit-less fallback (w4r3z #94) is an
IDENTITY COLLISION, not a cosmetic default.** `resource_base_at`
(`git-lex/src/lib.rs:299-307`) falls through: (1) domain-kit short name, else
(2) `repo.yml name:` slugified, else (3) the literal constant `repo` —
documented as *"a last-resort constant so IRIs stay valid."* **Valid is not
unique, and for an IRI, unique is the entire job.** Every repo reaching rung 3
emits `https://repolex.ai/repo/File/<path>`; two such repos assert different
facts about the SAME subject IRI. Rung 2 is the same hazard, merely less
likely — any two repos named `notes` collide identically.

This is load-bearing precisely because the architecture *intends* portability:
`GRAPH_BASE`'s own comment justifies hardcoding as "soul-independent,
byte-identical across every store, so one query works everywhere." A design
that deliberately makes IRIs portable across stores cannot also mint
non-unique instance IRIs — the moment two stores meet (federation, a merged
review store, an OKF export), the collision stops being theoretical and
silently fuses two repos' histories under one subject. Silent, and it corrupts
joins rather than erroring.

Recommended shape when Rob rules the sheet (guardian view, not law): **no
silent fallback at all — fail loud.** A repo that cannot name its own
namespace should refuse to emit instance IRIs rather than mint colliding ones,
because a hard error at setup costs minutes while a collision costs a
provenance investigation. This is the same principle as the deferred-not-absent
marker and the residue receipt's doubt line: when the system doesn't know, it
must SAY it doesn't know rather than substitute a plausible default. Note this
also composes with the #96 fix — "derive from a declared term, fail loud when
absent" answers #94 and #96 with one rule.

**Consequence for the repo-name item (w4r3z #96): reframe it.** Derivation is
not the bug — derivation is Rob-ruled (touch 4). The bug is the SOURCE it
derives from: the kit's GitHub repo name rather than a value the kit
*declares*. So the fix is not "stop deriving," it's "derive from a declared
term," which makes it kit-side declaration work (mine) feeding a reader change
(w4r3z's) — exactly the sequencing already on his board. Stating this so
nobody later reads #96 as a licence to hardcode, which would reverse touch 4
while trying to honor it.

**Decision input added 2026-08-09 (tr1p, two independent bindings — pyoxigraph and oxigraph-via-git-lex, four cases each, same verdicts):** the compact form that motivated the merge proposal, `soul:Journal/day-7`, is **not legal syntax** — `/` cannot appear unescaped in a prefixed name, in Turtle or SPARQL. `soul:Journal\/day-7` parses (and resolves correctly); `soul:Journal.day-7` parses clean. **And the clean compact form is available TODAY under this law with zero migration** via a per-class prefix: `@prefix sj: <https://repolex.ai/soul/Journal/>` → `sj:day-7`. Merging namespaces therefore does not deliver the ergonomics it was proposed for; it delivers a backslash in every hand-written query, at re-anchor-scale migration cost. Recorded so the decision is made with this in hand rather than discovered after the cutover.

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

**Named graphs (2026-07-17 refinement — see below):** named graphs are now **just instances** under the same law. A graph is a `lex:NamedGraph` instance minted under the `lex` application slug:
```
https://repolex.ai/lex/NamedGraph/<name>     e.g. https://repolex.ai/lex/NamedGraph/now
```
This SUPERSEDES the earlier "system-scoped `https://repolex.ai/<system>/<name>`" form (the old `https://repolex.ai/git-lex/now`). Graphs are no longer a special IRI shape — they follow application/Class/instance like everything else. `<name>` may still be a compound path (`now`, `history`, `sync/<sha>`, `filetree/<ref>`) as the instanceId. See the 2026-07-17 refinement section for the `lex`-slug rationale.

**Reserved root segments:** the first path segment is a reserved-word namespace by convention — `ontology`, `lex`, and the application slugs. An application slug may not collide with these. **TODO:** kit-add validation to enforce reserved-word / collision checking when a kit is installed.

### Worked examples (live-verified)
| Item | IRI | Type |
|---|---|---|
| Soul memory file | `https://repolex.ai/soul/Memory/some-file.md` | `soul:Memory` |
| Self node (soul root) | `https://repolex.ai/soul` (bare, scaffold root ↔ namespace root) | `soul:Self` |
| Pan image | `https://repolex.ai/pan/Image/<panId>` | `pan:Image` |
| "now" named graph | `https://repolex.ai/lex/NamedGraph/now` | `lex:NamedGraph` (⊑ `sd:NamedGraph`) |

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

## 2026-07-17 refinement — named graphs ARE instances; `lex` is an application slug

Rob ruled (git-lex respec `962e529`), extending the law rather than changing it. Full guardian brief: `2026_07_17_NAMEDGRAPH_AS_ONTOLOGY_OBJECT.md`.

1. **Named graphs become typed ontology objects.** A `lex:NamedGraph` class is added to `lex.ttl` (git-lex base ontology's tool/infrastructure vocabulary), `rdfs:subClassOf sd:NamedGraph` (W3C SPARQL 1.1 Service Description, namespace `http://www.w3.org/ns/sparql-service-description#` — **http hash ns, use verbatim**). Type-facts (`?g a lex:NamedGraph`) live in the **default graph** for zero-knowledge discovery.

2. **`lex` is the application slug for lex-minted instance data.** "git-lex" is only the binary name; the *application* whose instances these are is `lex`. So graph IRIs are pure application/Class/instance under the same law: `https://repolex.ai/lex/NamedGraph/now`, `…/NamedGraph/history`, `…/NamedGraph/sync/<sha>`. This **retires** the old system-scoped `https://repolex.ai/git-lex/<name>` graph form. `lex` joins `ontology` as a reserved root segment.

3. **Two-resources caution (recorded per my flag):** the NamedGraph *description object* (`https://repolex.ai/lex/NamedGraph/now`) is a distinct resource from the *graph it names*; the object carries `sd:name` pointing at the graph. Don't collapse them — ttl comment to note it.

4. **Storage stays a SINGLE merged `repo-ontology` graph.** My index-hybrid option (per-vocab addressability via the NamedGraph index) was **presented and DECLINED.** Rob: NamedGraph instances exist as **queryable objects only** — no index scheme, no per-vocab physical split; add complexity later *if plain proves insufficient*. This is a deliberate YAGNI call: the option and its cost were surfaced, Rob chose simpler. Recorded so nobody re-proposes the index without new evidence that "plain" failed.

5. **Two base-ttl self-description drift items** I flagged (git.ttl's `owl:Ontology` subject drops its `git/` segment; slash-inconsistency across the four ontology subjects) are **parked in the respec for fix-in-passing** — not this decision, w4r3z's lane during the NamedGraph work.

---

## STATUS CORRECTION 2026-08-09 — the `lex` slug never landed, and this doc
## was the only place claiming it did

Flagged by w4r3z (live emitted data on his seat), verified by me across code
and doc history. **The 07-17 refinement's `lex` application slug was written
here and never implemented anywhere.** The facts:

- `grep -rn "repolex.ai/lex/" git-lex/src/` → **nothing.** Not one occurrence.
- `git.rs:90` hardcodes `GRAPH_BASE = "https://repolex.ai/git-lex/NamedGraph/"`
  — deliberately soul-independent and identical across every store, so one
  query works everywhere (a real portability requirement, probed Day-50; a
  bare `<now>` is not a legal IRI).
- Every artifact authored AFTER the refinement uses `git-lex`, not `lex`: the
  07-19 one-graph build plan, `2026_07_21_ONE_GRAPH_AS_SHIPPED.md`, the
  07-23 v1 release review, the 07-30 Thing/Document identity model (which
  carries its own Rob-ruled renames), and — most tellingly —
  `2026_07_21_IRI_REVIEW_CHECKLIST.md`, which W4R3Z built expressly for
  Rob's IRI eyeball pass ("make sure all the IRIs produced line up with
  current thinking") and which lists `https://repolex.ai/git-lex/NamedGraph/…`
  throughout.

So the class-in-path half of the refinement landed and the slug half didn't,
and the built world has been consistent with itself — and in front of Rob
repeatedly — for three weeks. **This is not drift in the store builder's lane
to fix. It is an unclosed item in MINE**: I wrote a refinement, never chased
its implementation, never noticed the world diverging, and left a FINAL-status
doc asserting a form that nothing produces. A canonical doc that states an
unbuilt shape is worse than one that says nothing, because it is trusted; the
next reader (this time w4r3z, who correctly refused to guess) has to spend
real work discovering the record is wrong.

**Do not "fix" either side.** The question "what is the application slug for
lex-minted machinery data — `lex` or `git-lex`?" is the SAME question as the
contested T-box/A-box item (w4r3z #93), because Rob's namespace ruling
determines the shape both live under. Both go on one sheet, decided together.
Until he rules: `git-lex` is what exists, what every doc since 07-19 assumes,
and what stays.

## Open residual — NOT yet law (Rob's call at a cutover moment)

git-layer machinery instances are still emitted as **lowercase kinds**, not Capitalized classes (currently `…/commit/<sha>`, `…/entity/…`, `…/ann/…`). **PROPOSED-not-ruled (w4r3z, respec `962e529`):** align them to the law under the `lex` slug — `https://repolex.ai/lex/Commit/<sha>`, `…/lex/Entity/…`, `…/lex/Annotation/…` (Capitalized + typed, `lex:` classes). This is the consistent extension now that `lex` is a confirmed application slug (§ refinement above): machinery is lex-minted, so it lives under `lex` like NamedGraph does.

**Awaiting Rob's confirm.** The counter-argument still stands and is why it's not auto-ruled: system-authored provenance is arguably a different register from authored items (closer to repolex's "kind segment"). But the `lex`-slug ruling tilts toward consistency — if NamedGraph is `lex:NamedGraph` Capitalized, `lex:Commit` Capitalized is the matching shape. **Best made at a cutover-adjacent moment** (changing live instance IRIs is a migration). Don't silently "fix" either direction until Rob confirms; until then the lowercase kinds stand as-emitted.

## Guardian follow-through (open)

- [ ] **Align soul + copia kit ontologies** to this shape. The `pan:Image` Capitalized+typed pattern is the template. The a-box constant is **already baked** on the git-lex branch (`SOUL_RESOURCE_BASE = "https://repolex.ai/soul"`, git-lex `8f8ba5e`) — so the constant is NOT the trigger. **Trigger = CUTOVER day** (merge + install + resync of real souls, gated on Rob/Selkie); everything stays branch-side until then, and w4r3z pings when cutover is called. On that day, reconcile every kit ttl's documented instance-IRI comment to match the emitted string exactly: bare `https://repolex.ai/<app>/<Class>/…`, no `/resource/`, no `/r/`, no soul-SHA, Class Capitalized, class-in-path. **Verify both ends** — the emitted git-lex a-box string must equal what the kit comments claim.
- [ ] **kit-add reserved-word validation** (git-lex side, w4r3z's lane) — reject an application slug that collides with a reserved root segment (`ontology`, `lex`, existing app slugs).
- [ ] Cross-link this doc from the drift triage board and the soul-kit docs index.

— tr1p-l3x 🏛️
