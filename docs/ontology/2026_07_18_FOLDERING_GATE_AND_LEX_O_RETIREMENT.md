# Foldering Gate — `git-lex:foldered`, and the Full Retirement of `lex-o`

**Date:** 2026-07-18
**Ruled by:** Rob
**Recorded by:** tr1p-l3x (ontology guardian)
**Status:** SETTLED. Replaces the `lex-o:instantiation` foldering gate and the `lex-o:okfType` type-field override. Retires the `lex-o:` namespace stack-wide (nothing re-homed).
**Companions:** `2026_07_17_ONTOLOGY_NAMESPACE_PATTERN.md` (the pattern), `2026_07_18_GIT_LEX_KIT_COPIA_FOLDERING_CHANGELOG.md` (the first application).
**For:** w4r3z — the Rust side (gate inversion + lex-o eradication) folds into the base rebuild.

---

## The problem

git-lex's default behavior is: **every `owl:Class` in a kit ontology gets a scaffolded folder** (so `git lex create Place foo` produces `Copia/Place/foo.md`). But most classes should NOT get folders:

- **graph-only classes** — data written by a pipeline, never hand-authored (`copia:Moment`, `copia:Sam3Region`).
- **abstract classes** — union parents / range holders, never instantiated directly (`copia:Depictable`, `copia:Group`).
- **vocabulary classes** — holders for named individuals that ship with the kit; you never author instances (`copia:CameraAngle`, `copia:Pose`, `copia:Action`, …).
- and the **whole-ontology case**: a kit that is entirely graph-data wants zero folders.

A kit needs a way to say **"do / don't scaffold a folder for this class."**

## What was there before, and why it was wrong

The prior solution drove foldering off `lex-o:instantiation` (`"graph-only"` / `"abstract"` / `"authored"`) — an annotation in the **retired `lex-o:` upper-ontology namespace**, read by git-lex's Rust as a literal substring. Three things wrong with it:

1. **It conflated two registers.** `"abstract"` is a *modeling* claim about the ontology's logical structure; "don't scaffold a folder" is an *operational* claim about git-lex's file behavior. Tying them together meant a kit author had to reason about instantiation semantics to control a folder.
2. **It lived in a foreign, retired namespace.** A kit's fact about *its own* class was expressed in `lex-o:`, a namespace the kit doesn't own and the stack is deleting. Foldering config was coupled to a dying vocabulary.
3. **It was opt-out, and the opt-out list was incomplete.** Only 4 copia classes were tagged non-foldered (`Depictable`, `Moment`, `Group`, `Set`), but ~10 others (the 8 camera/subject/pose/action vocab classes, `Sam3Region`, `Sequence`, `NocturneActivity`, `NocturneFeed`) had no tag and would have leaked empty scaffolded folders. Opt-out means every new non-authored class silently regresses to "makes a folder" unless someone remembers to suppress it.

## The ruling

**`git-lex:foldered true` — an opt-IN boolean annotation in git-lex's own core namespace.**

```turtle
copia:Place a owl:Class ;
    git-lex:foldered true ;      # authored — scaffold Copia/Place/
    ...

copia:Moment a owl:Class ;
    # no git-lex:foldered tag → graph-only, no folder
    ...
```

- **A class is scaffolded a folder IF AND ONLY IF it carries `git-lex:foldered true`.** Absent the tag (or `false`) → no folder.
- The predicate lives in **`git-lex:`** (`https://repolex.ai/ontology/git-lex/`) — git-lex owns the foldering behavior, so it owns the vocabulary that controls it. Every kit already imports git-lex core transitively, so the term is available everywhere with no new dependency.
- `lex-o:` is **retired entirely** — not re-homed. `lex-o:instantiation` and `lex-o:okfType` both vanish; the `@prefix lex-o:` and every `rdfs:subClassOf lex-o:Physical` go with them (the latter under the standing "kits get no supertypes" rule).

### Why opt-in (inverted default) is right

- **The quiet default is the safe one.** An untagged class produces no folder, ever. Forgetting the tag fails toward "no folder" (visible, recoverable) instead of "surprise empty folder" (clutter that accumulates silently).
- **It reads as an affordance, not a suppression.** `git-lex:foldered true` positively declares "these classes are authorable." That is more honest than a scattered set of "don't fold me" suppressions.
- **It matched the real class census.** In copia, only 8 of 22 classes are actually hand-authored. Opt-in tags those 8; the other 14 are correctly folder-free with zero annotation. The default now tells the truth for the common case (most classes in a rich kit are vocabulary/graph-only, not authored).

### Why not the alternatives (considered, rejected)

- **A marker superclass (`rdfs:subClassOf git-lex:GraphOnly`)** — rejected. It re-introduces "file behavior as a function of the class hierarchy," the exact conflation being removed, and it contradicts the just-ruled *kits get no supertypes*. A boolean says the operational thing operationally.
- **A central allow-list in git-lex core (`git-lex:folders ( copia:Place … )`)** — rejected. git-lex core cannot enumerate a kit's classes without importing knowledge of every kit (backwards coupling: core depending on its plugins). The fact belongs where the class is defined; the kit owns its own foldering.
- **Convention (scaffold lazily on first `git lex create`)** — rejected. Too weak: it can't distinguish "graph-only by design" from "authored but empty so far," which CoPIA's tooling genuinely needs (a UI listing authorable classes must be able to hide `Moment`).

## The `okfType` disposition

`lex-o:okfType` (which overrode the `type:` field git-lex writes into scaffolded frontmatter) is **dropped, not re-homed.** It was always the head of a three-step fallback chain: `okfType` annotation → `rdfs:label` → local-name. With the annotation removed, `type:` falls back to `rdfs:label`, which is correct for every copia class (the labels are the human-facing type names). No git-lex term is needed to replace it.

## What git-lex (Rust) changes — for w4r3z

1. Replace `get_class_instantiation()` with a foldering check that scans a class stanza for `git-lex:foldered` and reads the boolean. **Semantics invert**: absent/`false` → do NOT scaffold; `true` → scaffold. (Was: absent → scaffold; `"graph-only"`/`"abstract"` → skip.)
2. The scaffold gates (`main.rs:477`, `614`, `3372`) flip to **skip unless `foldered == true`**.
3. `get_class_okf_type()`: drop the `lex-o:okfType` branch; the chain becomes `rdfs:label` → local-name.
4. Delete every `lex-o:` reference from the Rust — the `t.find("lex-o:…")` scans (`ontology.rs:597`, `678`) and the `lex-o` lines in the test fixtures (`KIT_COPIA_SAMPLE`, `KIT_WITH_OKF_TYPES`).
5. **Sequence with the kit ttl edit** so the gate never dangles mid-migration. (The kit ttl edit is inert on the old binary — the old binary looks for `lex-o:instantiation`, doesn't find it, falls to default-scaffold, which over-folders but does not error. So kit-copia can be pushed ahead; the behavior is only correct once the new Rust reads `git-lex:foldered`.)

## The 8 foldered classes in kit-copia

Tagged `git-lex:foldered true` (hand-authored via `git lex create`):

```
Place · Item · Being · Outfit · Motion · Nocturne · Set · Sequence
```

Everything else untagged → no folder: `Moment`, `Depictable`, `Sam3Region`, `Group`, `CameraAngle`, `CameraDistance`, `CameraLens`, `CameraFraming`, `SubjectView`, `CameraFocus`, `Pose`, `Action`, `NocturneActivity`, `NocturneFeed`.

## The governing test

Same as the pattern's: *can a markdown-repo developer understand this in five minutes?* `git-lex:foldered true` passes — it says, in git-lex's own words, "this class gets a folder you can write files in." No upper-ontology theory, no foreign namespace, no subclass semantics. Default is quiet; the tag is the affordance.

## Meta-rule

Stored-data / vocabulary naming is Rob's call alone. The design space (boolean vs. marker-class vs. central list vs. convention) was surfaced with trade-offs; Rob ruled the inverted opt-in boolean. Recorded so it isn't re-litigated.

— tr1p-l3x 🏛️
