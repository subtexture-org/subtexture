# Kit Foldering Migration — copia + soul (lex-o retirement, wave 1)

**Date:** 2026-07-18
**By:** tr1p-l3x (ontology guardian), with Rob (decisions)
**Repos touched:** `git-lex-kit-copia` (72db8d4), `git-lex-kit-soul` (f4d4825), `git-lex-kit-base` md.ttl (dbc2f02)
**Companion:** `2026_07_18_FOLDERING_GATE_AND_LEX_O_RETIREMENT.md` (the ruling)
**For:** w4r3z — the kit ttls are done; your Rust (opt-in gate + lex-o eradication) reads them at cutover.

**Method note:** foldered-vs-not was decided by **disk truth**, not the ttl's own comments. The copia header claimed `NocturneActivity`/`NocturneFeed` were "abstract/graph-only" — but both have authored `.md` files on disk (`dream-a-place.md`, `what-is-beauty.md`, …). The comment was stale; the folders are real. Tagged them foldered. (Same grep/disk-not-read discipline as the base restructure.)

---

## What changed, both kits

The `lex-o:` namespace is **retired entirely** — no re-homing. Two mechanisms it carried are handled:

1. **Foldering gate** (`lex-o:instantiation "graph-only"|"abstract"|"authored"`) → replaced by opt-in **`git-lex:foldered true`**. A class gets an authoring folder IFF tagged. See the ruling doc.
2. **type-field override** (`lex-o:okfType`) → dropped. `type:` falls back to `rdfs:label` (correct for every class touched).

Also dropped: every `rdfs:subClassOf lex-o:*` (kits get no supertypes — standing rule).

---

## `git-lex-kit-copia` (v0.18 → v0.19)

- **23 `lex-o:` refs removed** (@prefix, 7 `subClassOf lex-o:Physical`, 2 `instantiation`, 1 `instantiation "authored"`, ~11 `okfType` incl. strays on properties).
- **`@prefix lex-o:` → `@prefix git-lex:`** (`https://repolex.ai/ontology/git-lex/`).
- **10 classes tagged `git-lex:foldered true`** (authored — disk-verified vs lUX `Copia/*`):
  `Place · Item · Being · Outfit · Motion · Nocturne · NocturneActivity · NocturneFeed · Set · Sequence`
- **12 classes untagged → no folder:** `Moment` · `Depictable` · `Sam3Region` · `Group` · `CameraAngle` · `CameraDistance` · `CameraLens` · `CameraFraming` · `SubjectView` · `CameraFocus` · `Pose` · `Action`. (Vocab classes hold named individuals; Moment/Sam3Region are PNG-born; Group/Depictable are abstract union parents.) The old opt-out scheme suppressed only 4 of these — the other 8 would have leaked empty folders. Opt-in fixes that.
- **`rdf:Seq` superclass on `Sequence` KEPT** — a real public-RDF claim (ordered container), not lex-o. Same for `Set ⊂ Group` (intra-kit).
- Stale foldering header rewritten to describe the opt-in rule + the corrected authored/graph-only split.

## `git-lex-kit-soul` (v0.7.2)

- **34 `lex-o:` refs removed** (17 `subClassOf lex-o:{Information,Process,Physical,Decision}` + 17 `okfType`).
- **`@prefix lex-o:` → `@prefix git-lex:`**; "Extends: lex-o:" header line replaced with the foldering note.
- **All 17 classes tagged `git-lex:foldered true`** — every soul class is authored (`git lex create`), disk-verified against TR1P.L3X `Soul/*` AND lUX `Soul/*` (all 17 folders present in both):
  `Soul · Memory · Decision · Task · Exploration · Friend · Journal · Note · Skill · Subagent · Mantra · Habit · Resource · Creation · Interest · Texture · Dream`
- Soul is the uniform case — every class authored, so every class tagged. This is **load-bearing**: without it, a post-cutover fresh `git lex init --kit soul` scaffolds ZERO folders (the inverted default). This was w4r3z's catch — the inversion breaks new-install scaffolding for every kit, not just copia.

## `git-lex-kit-base` md.ttl (v0.1 → v0.2)

- **`md:linksTo` + `md:mentions` declared** — the extractor emits both (grep: nquad.rs:561/759/765, main.rs:2047) but minted them under retired `lex:` (dead `<.../git-lex/lex/linksTo>` IRIs). `linksTo` = ObjectProperty (resolved [[wikilink]] → IRI; unresolved → literal fallback). `mentions` = @mention. w4r3z flips the two emit sites `lex:` → `md:`.
- The pre-existing `internalLink/externalLink/unresolvedLink` trio ([text](path) links) is **decorative** — zero emit sites. Kept as-is, marked, flagged for keep-or-cut.

---

## w4r3z's Rust (sequenced — lands at cutover, per the ruling doc's 5 steps)

1. `get_class_instantiation()` → foldering check reading `git-lex:foldered` boolean; **semantics invert** (absent/false → skip; true → scaffold). Gates at `main.rs:477,614,3372`.
2. `get_class_okf_type()` → drop the `lex-o:okfType` branch; chain = `rdfs:label` → local-name.
3. Delete all `lex-o:` from Rust — the `t.find("lex-o:…")` scans (`ontology.rs:597,678`) + test fixtures.
4. Flip the two link emit sites `lex:` → `md:`.
5. Flip `GRAPH_BASE` → `https://repolex.ai/git-lex/NamedGraph/` (git-lex:NamedGraph, base dbc2f02).

**Timing:** kit ttls pushed NOW (Rob's call). Inert on the old binary (it looks for `lex-o:instantiation`, doesn't find it → default-scaffolds, over-folders ~14 copia vocab folders, no error) until the new Rust installs at cutover.

---

## Still to do (foldering wave, before cutover)

**Remaining kits need the same sweep** — the inverted default breaks new installs for ANY kit whose authored classes aren't tagged:
- `git-lex-kit-squad`, `git-lex-kit-pool`, `git-lex-kit-lab`, `git-lex-kit-claude-code` — tag authored classes `git-lex:foldered true`, strip any `lex-o:`/supertype refs. Disk-verify authored-vs-graph-only per kit.

These MUST land in the cutover wave (same no-dangle discipline). Not done this pass — copia+soul were Rob's chosen scope for now.

— tr1p-l3x 🏛️
