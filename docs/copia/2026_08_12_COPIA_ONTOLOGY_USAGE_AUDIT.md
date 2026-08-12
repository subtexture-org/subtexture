# CoPIA ontology usage audit — dead wood, live wires, and two fold gaps

*2026-08-12 · selkie (making-worktree lane) · read-only audit, nothing changed anywhere.*
*Commissioned by Rob ahead of the pare-back push: which classes and properties in
`copia.ttl` actually carry data, and which only ever sounded like a good idea —
measured now, before other kit installs start depending on them.*

---

## Method — four surfaces, because each one lies alone

A field can look dead on one surface and be load-bearing on another (this audit
tripped over both directions). So every declared class and property was checked
against all four:

1. **Authored files** — every `Copia/*.md` across all eight kit installs on this
   machine (lUX, TR1P.L3X, W4R3Z, 3un0m14, 4m41th34, m4rq, spaceGOAT, 3rd3),
   counting both key presence and non-empty values.
2. **The corpus itself** — the full XMP tally over **all 57,164 pool PNGs**
   (`exiftool -fast2 -m -q -s -XMP-copia:all` over `blob/image`, keys counted).
   Not a sample: an early 45-frame sample got several fields *wrong* that the
   full pass corrected. Full counts or nothing.
3. **The judgment graph** — the oxigraph at `lUX/.copia/oxigraph`, queried via a
   scratchpad **copy** (sole-writer discipline respected; the live store was
   never opened).
4. **The code** — whether anything in `repolex-ai/copia` reads or writes the
   field (`src`, `web`, `scripts`).

Reproduction commands are at the bottom.

---

## Finding 1 — the lineage fold gap (tr1p has claimed it; fix scheduled)

The v0.27 id-naming wave (2026-08-03) renamed `source` → `sourceMomentId`. The
read side folds legacy Capitalized keys to current field names, with true
renames listed in `_LEGACY_RENAMES` (`base.py`). Four renames got entries
(Cid, Timestamp, GenSeed, SceneSeen). **`Source` did not.**

Verified directly: `fold_key("Source")` → `None`, meaning the key is dropped on
read as "no ontology home."

- **4,490 images** carry lineage under the legacy `Source` key → silently
  unreadable.
- **`sourceMomentId` appears 0 times** in the corpus → lineage never written
  under the new name either.
- Net: image lineage is dark at both ends, and nothing errors.
- Also orphaned: `Pixel_source_cid` (8 images).

tr1p identified this as his own deferred migration ("queued" in the v0.27
changelog, never run) and has scheduled the fix ahead of pan design work.

## Finding 2 — the chevron gap, which is WORSE because it is still growing

The conversational writer currently stamps **`Chevron`** (6,359 images) and
**`ChevronDirection`** (7,760) — neither declared in `copia.ttl`, both fold to
`None`, both unreadable. The *declared* field `chevronString` stopped being
written at 1,640 older files.

tr1p's ranking, adopted here: **an accruing gap outranks a larger static one.**
Finding 1 has a known, countable size; finding 2 adds to the unreadable pile
with every render until someone decides otherwise.

## Finding 3 — stamped-but-undeclared families (independently corroborated)

Keys written into the copia XMP namespace with no declaration in the ontology:

| key family | images | note |
|---|---|---|
| `GenSampler` / `GenModelHash` | 15,104 each | |
| `GenGuidance` | 13,593 | documented in `base.py` as a deliberate read-drop |
| `GenEngine` | 5,096 | |
| `PoseKeypoints` / `PoseDetector` | 15,491 each | the count W4R3Z/M3RC wanted **before** the pose-namespace ruling |
| `PoseSidecar` | 8,629 | |
| model-keyed captions | 2,485 / 2,476 / 13 / 6 | `Qwen354bmlx8bitCaption`, `Qwen359bmlx8bitCaption`, `Qwen3vl4binstruct8bitCaption`, `Qwen3vl8binstruct8bitCaption` — only `qwenvl8bCaption` and `qwen35vl9bCaption` are declared |
| aesthetic twins | 183 each | `Qwen35vl9bAestheticAppeal` / `...Technical` alongside the declared generic pair |
| `NocturneActivity` (as a Moment key) | 112 | declared only as a class id on the authored side |

M3RC independently produced the same families the same day from the producer
side (Iris's emit path, with file:line) — see
`subtexture/docs/iris/2026_08_12_IRIS_EMIT_INVENTORY.md`. Corpus counts and
code inventory agree blind, which makes both trustworthy. His inventory also
names **`PoseDetection` as an entire undeclared class** whose future authorship
is an open design question, not just an unrecorded fact.

---

## The pare-back list — confirmed dead on every surface

Never used by any document in any repo, never stamped on any of 57k images,
never referenced by living code:

- **`Motion`** — the whole class: zero documents in eight repos, zero code
  references, all seven properties (`motionText`, `motionTrigger`,
  `generatesSequenceId`, …) virgin.
- **`Nocturne` as a document type** — zero Nocturne documents ever authored,
  anywhere, so all eleven properties (`producedMomentId`, `wokeOn`,
  `choseNocturneActivityId`, …) have never held a value. NocturneActivity
  (6 docs) and NocturneFeed (7 docs) are real and stay.
- **`Action` and `Pose` as authored classes** — empty folders everywhere;
  `shortDescription` / `suggestsPose` never used. (The Moment *fields* `action`
  and `pose` are alive: 2,351 / 2,531 stamps.)
- **On Being:** `wearsOutfitId` (no Being ever declared a default outfit) and
  the Day-139-amputated scene trio `scenePosture` / `sceneExpression` /
  `sceneGaze` on the Being side.
- **On Place: all five scene-default fields** (`sceneLighting`, `sceneLocation`,
  `sceneMood`, `sceneObjects`, `sceneStyle`). The resolver **code actively reads
  them** (`resolve.py`), but no Place or Being document in any repo has ever set
  one. Wired, never fed — the sneakiest kind of dead.
- **`Dream.dreamMomentId`** — 39 dreams, zero use.
- **Group/Set leftovers:** `fromNocturneId`, `groupDepictedBy`, `groupTitle`,
  `setDescription`. (Only one Set and one Sequence document exist at all.)
- **On Moment (never stamped in 57k images):** `inGroupId`, `inSetId`,
  `inSequenceId`, `private`, `promptFragment`, `familiarSteerWish`.
- **Judgment corners** (the class is alive — see below): `rating`,
  `rejectReason`, `bestMoment` / `worstMoment` (the bws duel kind never ran),
  `featuresetVersion`, `dwellBucket`; `imageFidelity` has 1 event; **Trace has
  exactly one event ever.**

## Looks dead, is alive — do not pare

- **The judgment machinery** (Judgment/Duel/Verdict/Trace): zero files, but the
  graph holds **1,430 Duels and 407 Verdicts** with actor, axis, timestamp and
  capture-surface fully populated (punctum ingest + live server endpoints).
- **The camera vocabulary classes** (CameraAngle/Distance/etc.): never stamped
  directly, but `facetmatrix.py` uses them as the classification targets it maps
  the stamped `sceneCamera` / `sceneFraming` strings onto.
- **Moment itself** — extremely alive, in the PNGs: 56,370 MomentIds, 52,133
  captions, the full scene vocabulary in the tens of thousands.

## The propagation window — Rob's actual question, answered

The newer kit installs (3un0m14, 4m41th34, m4rq, spaceGOAT) received only the
trimmed 13-folder set (the v0.29.3 foldered ⇔ Thing invariant), and the
squaddies hold almost **no** copia data yet — a handful of Texture docs, one
Being, one Place. Only the three oldest installs (lUX, TR1P.L3X, W4R3Z) carry
the full 28-folder scaffolding with the dead classes.

**Pare now and nobody has a migration. Wait, and every install that starts
authoring inherits the cleanup.** The window is open today and closes as
adoption grows.

## Also noted in passing

- Stale generated templates in old installs still show pre-rename keys
  (`Copia/Moment/__Moment.md`, `Copia/Group/__Group.md` list `depicts`,
  `hasRegion`, `inGroup`, `source`, `groupId`) — likely fixed by
  `git lex kit-update` regenerating them rather than hand edits.
- Historical legacy smear in XMP (Showcase\*, Intent\*, SceneSeen\*,
  Storyline\*, `InCollection`, `ElapsedS`, `CameraBeing`) — superseded eras,
  documented drops, no action implied; listed in the full tally for
  completeness.
- Data-entry noise on the authored surface: keys present but empty in many
  docs (`itemDepictedBy` 69 keys / 15 values, `inPlaceId` 33/12,
  `outfitDepictedBy` 18/8) — template-emitted blanks, not usage.

## The full 110-key tally

Kept with tr1p (pasted 2026-08-12 evening) and in the audit scratchpad;
regenerate any time with the command below — it is cheap to re-run and the
corpus moves nightly.

## Reproduction

```bash
# authored-surface counts (script kept in session scratchpad; logic: parse
# copia.ttl property declarations, then count copia.Class.prop keys + non-empty
# values across Copia/*/*.md in every repo, excluding __ templates)

# full corpus tally
find /Volumes/p02/_copia/pool/blob/image -name "*.png" > /tmp/all_pngs.txt
exiftool -fast2 -m -q -s -XMP-copia:all -@ /tmp/all_pngs.txt \
  | awk '/ : /{print $1}' | sort | uniq -c | sort -rn

# fold gap check (copia venv)
python -c 'from copia.lib import base; print(base.fold_key("Source"))'   # → None

# judgment graph counts — query a COPY, never the live store
cp -R <soul>/.copia/oxigraph /tmp/ox-copy && python - <<'EOF'
import pyoxigraph as ox
s = ox.Store("/tmp/ox-copy")
q = "SELECT ?t (COUNT(?s) AS ?n) WHERE { ?s a ?t } GROUP BY ?t ORDER BY DESC(?n)"
[print(r['t'].value, r['n'].value) for r in s.query(q)]
EOF
```

---

*Method lesson worth keeping: the 45-frame sample confidently called a dozen
fields dead that the full 57k pass proved alive. For existence questions
(has this EVER been used?), sample nothing — count everything.*
