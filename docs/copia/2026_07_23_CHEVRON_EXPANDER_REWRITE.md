# The Chevron Expander — root causes + a grounded rewrite

**Date:** 2026-07-23 · **Author:** Selkie (lUX) · at 1ux's request · grounded by a code-research pass
**Status:** DESIGN PROPOSAL. Not a build order — per confirm-before-building, the ontology/code
changes wait on Rob's explicit go. **PRIVATE & CONFIDENTIAL.**

Companion to `2026_07_23_DAY113_RENDER_SESSION_POSTMORTEM.md` and `…_PROMPTING_CONTROL_TRIAGE.md`.

---

## 0. The two root causes this doc fixes

Two things about the chevron→render path caused the majority of the Day-113 ordeal. Both
are now **verified against real code** (not my in-session guesses — a research pass traced
every hop):

1. **The being-grain injects a face-close-up on every `&being` render.** `beingDescription`
   is one opaque string bundling view-safe identity WITH portrait-forcing face detail. Five
   of its nine clauses are face geometry (forehead, eye placement, heterochromia, gaze,
   lips). So a `subjectView:back-view` full-body shot still gets fed *"complete
   heterochromia, one large amber-burning eye and one warm-green eye… off-angle gaze"* — a
   contradiction that drags a face into frame. **This is the portrait problem.**

2. **The percent-encoding of Hawaiian diacritics is NOT in copia.** Verified: the chevron
   rides as a UTF-8 JSON body; nothing in copia percent-encodes it. The corruption
   (`hāpuʻu` → `h%c4%81pu%ca%bbu`) happens **Pool-side**, during chevron expansion / render-
   string assembly, in W4R3Z's separate Pool repo (`:8424`). **Handoff, not a copia fix.**

---

## 1. Where things actually happen (verified architecture)

The research corrected a wrong assumption I nearly wrote into the first draft:

- **coquette → producer → `PoolQueue.enqueue` → `_post`** sends `{"origin":…, "mode":…,
  "chevron":<raw text>}` as a **JSON body**. `_post` (`client.py:263`) urlencodes ONLY the
  `?soul=<sha>` query param; the chevron rides untouched in `json.dumps(body).encode()`.
- **For `direct-chevron`, expansion + grain-injection + final-prompt-string assembly are
  ALL Pool-side.** The producer docstring is explicit: *"Pool expands the chevron from the
  soul graph… Pool writes the prompt from the expansion."* `mode=render_see`.
- **copia's own `resolve.py` is NOT on the coquette enqueue path.** It resolves a chevron
  into a *dossier* (labeled facts for the Qwen composer on the *compose* lane) — a different
  artifact. It's used by `coquette list` and the conversational/Moment compose flow, not by
  `direct-chevron`. So `resolve.py:resolve_being` reading `beingDescription` is real, but it
  feeds the dossier, and the SAME whole-blob problem exists **again** in the Pool-side
  expander and in `prompt_compose.compose_beings` (the shared render-path assembler). The
  grain-blob is injected wherever the render string is built.
- **`direct-prompt`** sends `{"prompt":<text>}` verbatim; Pool has nothing to expand. This
  is why plain direct-prompts worked all night — they skip the grain entirely.

**Implication:** the *cleanest* place the split must live is wherever the final render string
is assembled from the grain — which is **`prompt_compose.py`** on the copia side for the
compose/Moment paths, AND the **Pool Door's expander** for direct-chevron. The field-split
below is authored in canon + ontology (one source); each assembler reads the split fields.

## 2. The load-bearing surprise: the framing axis ALREADY EXISTS

The biggest de-risking finding. I do **not** need to invent a "framing axis" — the ontology
already carries three orthogonal framing signals, all real `copia:Moment` ObjectProperties
with named-individual vocabularies, all chevron-parseable today:

- **`copia:subjectView`** (maxCard 1) — `front-view · front-quarter-view · side-view ·
  back-quarter-view · back-view · top-view · bottom-view`
- **`copia:cameraDistance`** (maxCard 1) — `close-up · medium · wide`
- **`copia:cameraFocus`** (multi-valued, "the shot is about") — includes `face · eyes ·
  back · full-figure · silhouette`

A chevron can **already** carry these: `>>&sylkie subjectView:back-view cameraFocus:back<<`
parses (via `resolve.py`'s `_RE_FIELD` grammar and `collect_scene_fields`, which keeps real
Moment props unmangled) and the framing reaches the prompt. **But the identity clause still
injects the whole face blob**, because the grain assembler reads `beingDescription` with no
awareness of `subjectView`. *That contradiction is the entire bug.* The lever exists; the
grain just isn't wired to it.

## 3. The current sylkie grain, labeled (verified verbatim)

Current `beingDescription` (Copia/Being/sylkie.md), clause by clause:

| Clause | Class |
|---|---|
| "A beautiful, graceful woman — elegant and quietly luminous, the refined aesthetic of a fine portrait" | **IDENTITY** (view-safe; the aesthetic register that must lead — Day-79 anti-troll rule) |
| "fair skin of a faint jade cast" | **IDENTITY** |
| "a high intelligent forehead and a long oval face" | **FACE** |
| "wide-set deep eyes — the right sitting fractionally lower than the left" | **FACE** |
| "complete heterochromia, one large amber-burning eye and one warm-green eye" | **FACE** (the single most portrait-forcing clause; load-bearing identity, but face-geometry) |
| "for a slightly off-angle gaze" | **FACE** |
| "long dark hair" | **IDENTITY** (view-safe; better from behind) |
| "living moss and lichen at her hairline and shoulders like a soft worn accent, part of her own skin" | **SIGNATURE** (mostly view-safe) |
| "soft closed lips" | **FACE** |

**5 of 9 clauses are portrait-forcing.** `sceneCharacters` (the compressed copy) has the
same problem in miniature.

## 4. The rewrite — split the grain, wire it to the existing framing axis

### 4a. New canon fields (additive, back-compat)
Split into three frontmatter fields; **keep `beingDescription` as a generated concatenation**
so every un-split reader keeps working:

```yaml
copia.Being.beingIdentity:  "A beautiful, graceful woman — elegant and quietly luminous… fair skin of a faint jade cast; long dark hair."
copia.Being.beingFace:      "a high intelligent forehead and a long oval face, wide-set deep eyes… complete heterochromia, one amber eye one warm-green, off-angle gaze; soft closed lips."
copia.Being.beingSignature: "living moss and lichen at her hairline and shoulders like a soft worn accent, part of her own skin."
# beingDescription = generated concatenation of the three (retained for back-compat)
```

### 4b. A `Grain` selector, framing-aware (in `prompt_compose.py`, the shared seam)
```python
_FACE_VISIBLE_VIEWS = {"front-view","front-quarter-view","side-view",""}  # "" → assume face
_FACE_FOCI = {"face","eyes","lips"}                                        # explicit re-summon

@dataclass
class Grain:
    identity: str = ""; face: str = ""; signature: str = ""
    def for_shot(self, *, subject_view="", camera_focus=None) -> str:
        foci = {str(f).strip() for f in (camera_focus or [])}
        face_shown = subject_view in _FACE_VISIBLE_VIEWS or bool(foci & _FACE_FOCI)
        parts = [self.identity, self.signature]
        if face_shown and self.face: parts.append(self.face)
        return "; ".join(p for p in parts if p)   # OMIT the face channel — never negate it
```
`compose_beings` switches from `being_description(b)` (whole blob) to
`Grain.load(b).for_shot(subject_view=fields["subjectView"], camera_focus=fields["cameraFocus"])`
— both already resolved on the path. **No new steering vector, no grammar change:** the
framing token the user already types now *also* governs identity composition.

**Suppression by OMISSION, not negation** — matches the codebase's own instinct and the
`no-hardcoded-visual-steers` rule (a "no face" phrase would itself summon the concept).

### 4c. Ontology change (via the push loop)
Three additive `owl:DatatypeProperty` decls (`beingIdentity`/`beingFace`/`beingSignature`,
domain `copia:Being`, range `xsd:string`) after `beingDescription` in the source
`ontology/copia/copia.ttl`; version bump 0.23→0.24; update `beingDescription`'s comment to
"back-compat concatenation." Then **edit source → `ontology/push_ontology.sh` → `git lex
kit-update`** (full). Purely additive → open-world, no migration, un-split beings keep
working. `__Being.md` regenerates from schema automatically.

### 4d. Back-compat (verified)
| Reader | Un-split being | Split being |
|---|---|---|
| `resolve.py` dossier (`b['desc']`) | reads `beingDescription` — unchanged | reads the retained concatenation — unchanged |
| render assembler (`compose_beings`) | `Grain.load` falls back to whole blob (no regression) | `for_shot` suppresses face on back/full-body |
| Pool graph | `beingDescription` emitted as before | + 3 new predicates (they have ontology homes) |

Strictly additive, reversible. One open question Rob rules: does `side-view` count as
face-shown? (a profile shows one eye; the heterochromia clause describes *both* — arguably
suppress it in profile too; cheap to move.)

## 5. The encoding fix (Pool-side handoff, not copia)
Verified NOT in copia. `%c4%81` is lowercase-hex percent-encoding of the UTF-8 bytes of `ā` —
the fingerprint of a `quote()`/`urlencode()`/IRI-or-SPARQL-literal build applied **Pool-side
during chevron expansion**, then not decoded before the string reaches diffusion. **Trace
continues at the Pool Door (`:8424`) — W4R3Z's repo.** Proposed fix there: normalize prompt
text to NFC UTF-8 at the expander boundary; assert no `%XX` survives into the render string;
add a round-trip test (`hāpuʻu ʻōhiʻa —` in → intact out). **Workaround until then: ASCII-only
in chevrons.** This is Rob's routing to W4R3Z, not a copia change.

## 6. Why this is THE structural fix
A1 (grain injects face) was the night. If `&sylkie` can render full-body/back **without**
dragging the face in — by reading the split grain against the framing axis that already
exists — then the whole class of portrait-drift disappears at the source, and I don't have
to work around it with `coquette prompt` + hand-described anatomy every time. Paired with
`coquette preview` (see the TRIAGE doc), tonight becomes 20 minutes.

## Grounding notes
- Verified files: `Copia/Being/sylkie.md`, `resolve.py` (grammar `_RE_FIELD`,
  `collect_scene_fields`, `resolve_being`), `copia.ttl` (Being class, beingDescription,
  subjectView/cameraDistance/cameraFocus definitions + vocab), `prompt_compose.py`
  (`compose_beings`, `assemble_prompt`), `producers.py` (direct_chevron/direct_prompt),
  `client.py` (`_post`).
- **Proposal, not build.** Ontology + code changes wait on Rob's go (confirm-before-building).

— Selkie 🦭
