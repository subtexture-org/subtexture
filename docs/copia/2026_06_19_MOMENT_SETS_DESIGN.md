# Moment Sets — design & decisions (IN PROGRESS, decisions pending)

**Day 71 (2026-06-19).** Owner: Rob + lUX. Status: **DESIGN DISCUSSION — open
decisions marked ⬜; do not build until they're ✅.** Rob's directive: *"write the
decisions down so we don't rehash."* This is that doc. The next cluster after
Pose/Action ([Pose/Action Data Model](2026_06_19_POSE_ACTION_DATA_MODEL.md)).

> Governing law (Rob): solid data structure FIRST, then build. And: don't design
> member-metadata for a consumer (the LoRA pipeline) that doesn't exist yet —
> design the SET (the container) now, defer training-metadata until the pipeline
> tells us what it needs.

---

## Why we need sets (the uses Rob named — note they're NOT the same KIND)

| Use | Members grouped by… | Kind |
|---|---|---|
| multi-image **nocturne** (a dream's renders) | shared ORIGIN (one wake) | provenance |
| **Dreams** set (DreamMuse text → renders; maybe vectors back in 🤯) | shared ORIGIN (DreamMuse output) | provenance |
| **import** set (the waterfalls, reflections photos) | shared SOURCE (your camera, one batch) | provenance |
| **training** set (for a LoRA) | ASSEMBLED for a purpose; members from ANYWHERE | use / curation |

**The key realization (Rob sensed it — "levels might be mixed, structural vs use"):**
the first three are *"where these came from"* (membership is a fact of origin —
born into ONE). The last is *"what I assembled these for"* (a curated selection that
can draw ACROSS provenance sets — a waterfall photo could be in the waterfalls
import-set AND a Sylkie-LoRA training-set AND a "favorites" collection).

→ So there are **TWO membership concepts**, not one flat list of subclasses:
1. **Provenance set** — born-into-ONE (photoset, nocturne, dreamset).
2. **Curated collection** — added-to-MANY (training set, favorites).

Modeling TrainingSet as a *sibling* of Photoset would be the trap (Rob avoided it):
they're different LEVELS — a training set sits ABOVE, selecting from provenance sets.

## What the ontology ALREADY has (build WITH, not over)

- `copia:Group` (abstract) → `copia:Bag` (unordered) / `copia:Sequence` (ordered).
  Members self-join via `copia:inGroup` (a Group owns no member list). Props:
  groupId(card 1), groupTitle, groupStatus, groupDepictedBy, fromNocturne.
- `copia:Nocturne` — NOT a Group; its own class that `producedGroup` / `producedMoment`
  (an EVENT that points at sets, doesn't contain them). ← the ontology authors already
  felt "event vs set." Useful precedent for the levels.
- ⚠️ `Group` is *declared* abstract (`lex-o:instantiation "abstract"`) but Rob suspects
  it isn't ENFORCED. **Verify** (⬜ D0). Either way: Rob's call — **subclass, don't use
  Bag/Sequence directly.**

## STORAGE — the gating question (Rob: "I can't answer naming until I know storage") ✅ GROUNDED

Checked the live corpus (`Copia/`). **Sets are stored as git-lex `.md` Things — there is
NO database.** Each class = a folder (`Copia/Group/`, `Copia/Nocturne/`, `Copia/Collection/`);
each instance = a `.md` inside it; git-lex extracts `.spo` from frontmatter → the queryable
graph. (Moments are the exception — they live in PNGs.)

→ **This resolves Rob's worry.** The "don't make many classes" concern only applies in
DB-world (schema-per-class, migrations). In git-lex-Thing-world, **many small classes is
CHEAP and idiomatic** — a new class is a new folder + a declaration, SPARQL-listable, zero
migration. So D1 is now a clean design choice on its merits, not a storage-constrained one.

## ⚠️ WHAT WE FOUND: two half-built set concepts already exist (the real rehash to stop)

The corpus has BOTH `Copia/Group/` AND `Copia/Collection/` scaffolded — near-duplicates:
- `Group`: groupId, groupTitle, groupStatus, groupDepictedBy, fromNocturne. (IN the ontology.)
- `Collection`: collectionId, collectionTitle, collectionStatus, collectionDepictedBy,
  fromNocturne, **collectionKind: series | storyline | study**. (STUB exists, but NOT in
  `copia.ttl` — a ghost from an earlier pass that never got wired in.)

**This IS the confusion crystallized** — two attempts at "a set of things," neither clearly
chosen. And it maps onto the two levels we derived:
- **Group/Bag/Sequence = the PROVENANCE level** (born-into-one; has fromNocturne; inGroup).
- **Collection = the CURATION level** (`collectionKind` values series/storyline/study are
  *curatorial* — added-to-many).

→ The ontology already drew the line we derived (provenance vs curation); it just never
finished wiring Collection. So the work is **finish + decide which survives**, not invent.

## Where does a SET's metadata live? (Rob's open question) — ✅ ANSWERED by storage finding

A Moment's metadata lives in its PNG (PNG-is-database). **But a set has no pixels.** So:
- **Set metadata → a git-lex Thing (`.md` file)** in the soul/corpus — id, title, concept,
  status in frontmatter + body. *This is exactly how Outfit works* (an Outfit is a `.md`;
  its member Items just reference it).
- **Membership link → stamped in each member PNG** (`inGroup: <set-id>`). Identifiers in
  the PNG (as Rob said); the set's own body in the `.md`.

→ Proposed decision (D3): **set = `.md` Thing; membership = stamped in member PNG.**
Consistent with the whole "git-lex Things + PNG-Moments" model.

## What metadata on IMPORT? — PROPOSED ✅-able (minimal, by Rob's law)

No LoRA pipeline exists → **don't hand-author per-image training metadata.** On import,
provide only **which set**; auto-capture the rest:
- **auto** (from the file/EXIF): capture date, dimensions, the cid (pixel hash).
- **always** (the one member fact we KNOW regardless of pipeline): `origin: photograph`
  — these are NOT renders; must never be re-fed as synthetic; lets us filter real vs gen.
- **deferred**: captions, trigger words, quality flags, base-model — ALL wait for the
  pipeline. When Flux-training lands, IT tells us what it consumes; a set is a `.md`, so
  adding a field then is one line, no migration. Captions can be auto-drafted via iris.see.

→ Proposed decision (D4): **import = blank-ish; auto technical metadata + origin:photograph
+ set link. Zero hand-authored training metadata until a pipeline exists.**

---

## ✅ DECIDED: storage home for set RECORDS = soul `Copia/` (.md), for now

Rob's call (Day 71): **set records (title/kind/membership-by-query) → `Copia/<SetClass>/<id>.md`
in the soul repo, for now.** We CONSIDERED Pool storage (sqlite / PNG-membership-only) because
sets are higher-volume + machine-written than hand-curated Things, and an app auto-writing to
the soul repo is a mild category-smell. But: today the volume is small (a handful of sets), the
`.md`-Thing pattern is established + maximally queryable (git-lex → graph), and a premature
move to Pool is over-engineering. **Revisit IF volume/write-pressure actually bites** — the
move to Pool (sets.db or PNG-membership-only) stays available; the Pool already builds a graph
FROM PNGs (`pool walk` → oxigraph), so `inGroup` stamped in a PNG is Pool-queryable for free
when/if we want it. For now: soul `.md`. (Membership can ALSO be stamped in member PNGs so the
Pool sees it — belt-and-suspenders — decide per D2.)

Implication confirmed: the importer / set-tools WILL write to `Copia/` in the soul repo. Accepted
for now (low volume). Watch for: auto-write churn → if it grows, that's the signal to move to Pool.

## OPEN DECISIONS (fill in together — ⬜ = undecided, ✅ = decided)

- ⬜ **D0 — Is `Group` actually enforced-abstract?** (verify; doesn't block, informs.)
- ⬜ **D1 — Provenance-set class shape & NAMES.** Subclass-per-use (`copia:Photoset`,
  `copia:DreamSet` ⊂ Bag; `Nocturne` already exists) OR one `copia:MomentSet` ⊂ Group
  typed by a `setKind` field? (Rob: discuss — leaning unclear.)
- ⬜ **D2 — Curated collection: separate concept?** Do we add a `copia:Collection` /
  `copia:TrainingSet` (added-to-many, members across provenance sets) NOW, or defer it
  until training is real and only build provenance-sets tonight? And: does many-membership
  need a NEW property, or `inGroup` made multi-valued?
- ◻️ **D3 — Set metadata home** → PROPOSED: `.md` Thing + PNG-stamped membership. (confirm)
- ◻️ **D4 — Import metadata** → PROPOSED: minimal/auto + origin:photograph. (confirm)
- ⬜ **D5 — Python `MomentSet` module** (add_item/members/create) — AFTER class settled
  (Rob's call). Scope it once D1/D2 land.
- ⬜ **D6 — Naming, written down**: final names for every class/prop so we never rehash.

## Deferred / parked (real, not now)
- The LoRA/Flux training pipeline itself (doesn't exist — sets are designed to not depend on it).
- "Vectors back into Dreams sets" 🤯 (Rob's spark — park it; revisit with DreamSet).
- Curated collections IF D2 says defer.

## Sources / lineage
Builds on existing Group/Bag/Sequence + Nocturne (the event-vs-set precedent). Set-as-`.md`
mirrors Outfit. origin:photograph mirrors the render origin field. No new pattern invented;
the one real design call is the two-membership-levels split (provenance vs curation).
