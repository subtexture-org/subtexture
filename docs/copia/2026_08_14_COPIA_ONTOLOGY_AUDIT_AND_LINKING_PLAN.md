# CoPIA ontology: what's alive, what's dead, and where the links go

*2026-08-14 · selkie + th34, merged by th34 · read-only on all data, nothing changed.*

This wraps two surveys made independently on 2026-08-12 into one plan:

- **selkie's usage audit** (user's seat): which declared classes and properties
  actually carry data, measured on four surfaces — authored files across all
  eight kit installs, the full 57,164-image XMP corpus, the judgment graph, and
  the code. Original: `2026_08_12_COPIA_ONTOLOGY_USAGE_AUDIT.md` (same folder).
- **th34's linking survey** (coder's seat): where git-lex 0.9.2's `relatedToId`
  and the proposed typed `relatedToXId` variants fit in the 1,466 authored
  Copia documents in lUX. Original: `Soul/Note/copia-linking-survey.md` in the
  4m41th34 repo.

Where one survey's numbers were better, they replaced the other's. Where the
two surveys *disagree*, the disagreement is stated as a decision for Rob, not
smoothed over.

---

## Part 1 — Alive and dead (selkie's audit, condensed)

**Confirmed dead on every surface** — no document in eight repos, no stamp on
57k images, no living code reference:

- The whole **Motion** class (7 properties, all virgin).
- **Nocturne as a document type** (11 properties, never one document —
  NocturneActivity and NocturneFeed are real and stay).
- **Action** and **Pose** as authored classes (the Moment *fields* `action` /
  `pose` are alive at 2,351 / 2,531 stamps).
- On Being: `wearsOutfitId`, plus the amputated scene trio.
- On Place: **all five scene-default fields** — the sneakiest case, because
  `resolve.py` actively reads them and no document has ever fed one.
- On Moment: `inGroupId`, `inSetId`, `inSequenceId`, `private`,
  `promptFragment`, `familiarSteerWish` (never stamped once in 57k).
- Judgment corners: `rating`, `rejectReason`, `bestMoment`/`worstMoment`,
  `featuresetVersion`, `dwellBucket`; Trace has one event ever.

**Looks dead, is alive — do not pare:** the judgment machinery (1,430 Duels and
407 Verdicts live in the graph with no files anywhere), the camera vocabulary
classes (classification targets for `facetmatrix.py`), and Moment itself
(56,370 MomentIds in the PNGs).

**Two fold gaps, one still growing:** 4,490 images carry lineage under legacy
`Source`, which folds to nothing — lineage dark at both ends (tr1p has claimed
the fix). And the writer is stamping undeclared `Chevron`/`ChevronDirection`
on every render (6,359 / 7,760 and counting) while declared `chevronString`
stopped at 1,640. An accruing gap outranks a bigger static one.

**The propagation window:** only the three oldest installs (lUX, TR1P.L3X,
W4R3Z) carry the full 28-folder scaffolding; the newer four hold almost no
copia data. **Pare now and nobody has a migration. Wait, and every install
that starts authoring inherits the cleanup.**

## Part 2 — The linking picture (th34's survey, corrected by selkie's counts)

**Copia already speaks the typed form.** Six class-local reference properties
with declared ranges are in real use, bare-id valued — and where selkie counted
values instead of keys, her numbers replace mine (templates emit blank keys, so
key-counting flatters):

| property | real values | range | note |
|---|---|---|---|
| `lookBeingId` | 1,051 | Being | every look note |
| `lookMomentId` / `lookImageId` | 1,051 | (Moment) | **723 hold a file stem, 327 the urn** |
| `equippedByBeingId` | ~69 | Being | |
| `connectsToPlaceId` | ~35 | Place | |
| `includesItemId` | 33 outfits | Item | already YAML-list form |
| `inPlaceId` | **12** (of 33 keys) | Place | rest are template blanks |

So the typed `relatedToXId` design isn't a new pattern — it standardizes an
installed base of ~2,200 real values. Whatever ships must be something these
can migrate to cheaply, or it will be ignored.

**⚠ The convention collision (settle before anything migrates).** git-lex 0.9's
comment says a trailing "Id" signals the qualified `<kit/Class/id>` shape. But
every existing trailing-Id value in copia is **bare** (`"abyssal-veil"`),
resolved by the declared range. Same suffix, two shapes, both currently
"correct" — and the regenerated templates already advertise the universal
fields, so authors meet the ambiguity today. th34's recommendation: declared
range ⇒ bare id; open target (`relatedToId`) ⇒ qualified. It's what the data
already does and costs zero migration.

**The universal fields verified end-to-end:** a Note authored with all five
(`id`, `title`, `abstract`, `cue`, `relatedToId`) lands them on the git-lex
predicates with the `relatedToId` resolved to a full cross-kit IRI. The
machinery works; the conventions are what's unsettled.

**Ranked linking opportunities:**

1. **`Dream.fromSoulDay` → a Journal edge** (39 dreams). An integer that
   restates `<soul/Journal/day-N>` — the cleanest cross-kit case in the data
   and the poster child for `relatedToJournalId`. Author the edge, derive the
   number, or the two will eventually disagree.
2. **The depictedBy family — pare or retarget, but not as-is.** Both surveys
   converged here from opposite sides. selkie: mostly template blanks
   (`itemDepictedBy` 69 keys / **15 values**, `outfitDepictedBy` 18/8).
   th34: the values that DO exist are **filepaths in three different shapes**,
   including one markdown path in `Place.depictedBy`. A reference expressed as
   an address, sparsely used, inconsistently written. Right target is the
   Moment (pool cid now, panId after Pan) — declare direction now, migrate
   values after Pan.
3. **Load-bearing prose links → Thing edges, selectively.** 855 markdown links
   run between Copia documents; the architectural ones (Item↔Item counterpart
   pairs, Outfit→Place "lives in", Sequence/Set→what they showcase) exist only
   on the File plane today. Lift those; leave citations alone. Standard: add
   an edge when the prose asserts a relation the graph should answer for.
4. **`Texture.spark` → parked.** 40 values referencing conversation moments;
   the true target is a Ravel Thing, which doesn't exist yet.
5. **FamiliarLookNote: deliberately NO authored links.** The facet matrix
   already derives outfit-per-moment; hand-linking 1,050 leaf records is the
   cue-on-everything failure again.
6. **Bare `title:` (103 docs) → governed `copia.X.title`** — mechanical, makes
   them searchable on the universal predicate. `tags:` (96) stays ungoverned
   per the standing ruling, except hand-promoting the few that are secretly
   cues.

## Part 3 — Where the surveys collide: `dreamMomentId`

The one direct conflict, preserved as found:

- **selkie's audit:** declared, 39 dreams, zero use → **pare list**.
- **th34's survey:** every dream is unlinked from its own imagery → **cheap
  win, fill it**.

Both readings are factually right. The decision is whether a dream *should*
link to the moment it dreamed from. If yes, it's one field away and the Dream
pilot (below) is the moment to fill it. If no, it dies with the rest of the
pare list. What it must not do is stay declared-and-empty, which is how fields
end up wired-never-fed like Place's scene defaults.

## Part 4 — The decision list (each needs one sentence from Rob)

1. **Value-shape rule:** bare id on range-declared properties, qualified on
   open `relatedToId`? (Recommended; zero migration.)
2. **The two-id question:** every doc now offers class id (`dreamId`, required)
   AND universal `id` (optional). If both present and disagreeing, which
   anchors the Thing?
3. **The pare list:** go/no-go on Part 1's dead wood — the propagation window
   argues *now*.
4. **`dreamMomentId`:** fill or pare (Part 3).
5. **The chevron gap:** accruing on every render; who owns stopping it? (tr1p
   flagged; unclaimed as of the audit.)
6. **The pointer-fix pass:** 723 look notes hold a stem where the urn belongs.
   The write path corrects on touch; the untouched majority needs one pass.
7. **The pilot:** Dream — 39 documents, one cross-kit edge (fromSoulDay), one
   intra-kit edge or pare (dreamMomentId), one undeclared key to resolve
   (`dreamComposedFor`, 2 docs, warns on every query). Every mechanism the big
   classes need, nothing expensive at risk.

## Method notes worth keeping

- *selkie:* for existence questions, sample nothing — a 45-frame sample called
  a dozen fields dead that the full 57k pass proved alive. Count everything.
- *th34:* count **values, not keys** — templates emit blank keys, and a blank
  emits no triple; key-counting flattered three fields in the first pass of
  this very document.
- Reproduction commands for all counts: bottom of selkie's original audit.
