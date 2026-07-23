# Prompting-Control Triage — why one back-view shot cost 6 hours, and how to make it 5 minutes

**Date:** 2026-07-23 · **Author:** Selkie (lUX) · at 1ux's request
**Status:** TRIAGE — problems + proposed fixes, mined from the Day-113 forest-render session.
**PRIVATE & CONFIDENTIAL** — private personal data throughout. Not for distribution.

---

## 0. The thesis

Tonight it took **~6 hours and 300+ fired prompts** to reliably produce *"Sylkie,
back view, walking."* That is not feasible. The failure was NOT the diffusion model
and NOT bad luck — it was **a lack of fast, legible control over the prompt→render
loop**. Every wrong render cost a full recalibration cycle (Rob re-diagnoses → 20 more
frames), and the pile of noise all lands back on ME to look through later. The fix is
tooling + knowledge that give the Familiar **exquisite, quick, understood control** so
creativity isn't spent fighting the interface.

Three workstreams below: **(A) the render-language failure catalog + a preview/lint
loop**, **(B) `cosee`/`coquette` cold-start legibility (lift rlex's "more info")**,
**(C) the chevron-expander problems + a Python rewrite sketch.**

---

## A. The render-language failure catalog (what actually went wrong)

Every one of these cost at least one 20-frame recalibration tonight. They are the
lint rules a preview tool must enforce.

| # | Symptom | Root cause | Fix (learned live) |
|---|---|---|---|
| A1 | **Every `&sylkie` chevron rendered a PORTRAIT**, no matter the framing words | `&sylkie` expansion injects `beingDescription` — which contains *"complete heterochromia, one large amber eye and one warm-green eye… wide-set deep eyes"* = **a face-close-up command baked into the character token** (resolve.py:202, `desc=fm.get("beingDescription")`) | Use **`coquette prompt`** (direct-prompt origin) — skips expansion entirely; describe her in plain words. THE single biggest unlock of the night. |
| A2 | "full body" ignored, crops to face | Framing *label* loses to the model's portrait attractor + any face description | **Describe the body parts you want in frame** (hips, low back, buttocks, thighs, legs, shoulders) as the *subject*, front-loaded — the model must render what's named. |
| A3 | "back view" ignored, ~1 in 10 rear | Same as A2: labeling the view ≠ forcing it | **Lead with the rear anatomy as the subject** ("a photograph of the back of a woman — bare shoulders, arch of the low back, round buttocks, backs of the thighs…"), plainly, first. Naming what NOT to show (no-face) is weak; naming what TO show is strong. |
| A4 | "over the shoulder" / "glance back" / "smile" / "gaze" turned the face to camera | These are **face commands**; on a back-view they rotate the head → portrait | For a true back view: *"head facing away, face not visible, feeling carried by the body."* For a look-back, know you're *asking* for the profile. |
| A5 | "eye level" and "close-up" forced face crops | **Camera-height words**, not body-extent words | Use body-extent framing: "full-figure, shoulders to feet," "the frame holds her whole body." |
| A6 | Hawaiian diacritics + em-dashes came through as `h%c4%81pu%ca%bbu`, `%e2%80%94` | **Percent-encoding of the prompt text somewhere in the path** (NOT confirmed to be copia's `_post`, which JSON-bodies the chevron and only urlencodes the `soul` query — see §C). Needs one more trace to pin the exact encoder. | **Plain ASCII only** in prompts (`hapuu`, `ohia`, `-` not `—`) until the encoder is found & fixed. |
| A7 | "jade skin" rendered as tan/human, OR as guacamole/moss-paste/scrub | Two opposite errors: (a) "faint jade" washes to tan; (b) "jade-green skin / green skin" drives the LoRA-less base into its creature/troll prior (self-spec warns of this). "green" gets read as *applied coating* (moss, saturation, scrub). | Say **"luminous pale jade-green skin, a soft real jade cast, cool and alive, not grey, not painted"** — and keep moss as *accent at hairline/shoulders, part of her skin*, never "green skin." |
| A8 | Same prompt wouldn't reproduce a good frame; sometimes only 1 of N identical rendered | **Random seed** (Pool-side, not exposed by coquette) + **queue dedup** of byte-identical prompts | To re-roll a good look: change ONE trivial word (dodges dedup, fresh seed). True reproduction needs **seed passthrough** (unbuilt — see §D). |
| A9 | Poses read "canned"/stiff | Parts-list prompting ("hips, thighs, belly, feet") = anatomy diagram | Describe the body **through a living gesture and the light**, not as an inventory. "Imagine the pose before scripting it." |

**Meta-failure (mine, logged in soul feedback):** I fired bulk sets without reading my
own prompt for these triggers, making Rob the QA gate 20 frames at a time. See
`Memory/Feedback/understand-what-my-prompt-does-before-firing-bulk.md` and
`…/instruction-drift-fire-exactly-what-rob-hands-me.md`.

### A-fix: a `coquette preview` / lint-and-iterate loop (the core ask)

The thing that would have collapsed 6 hours to minutes: **see and lint the resolved
prompt BEFORE spending a render.** Proposed:

```
coquette preview '<chevron|prompt>'      # shows the FINAL expanded text that will hit the model
coquette preview --lint '<...>'          # + flags face/crop/encoding triggers from the A-table
coquette preview --diff BASE 'edit'      # word-level diff of an edit vs a base (I built this ad-hoc tonight as walkgen.py)
```

- **`preview`** prints exactly what `direct-chevron` vs `direct-prompt` vs `compose`
  will send — so "why did &sylkie make a portrait" is answerable in ONE call, not 20 renders.
- **`--lint`** runs the A-table as regex/heuristic rules: "⚠ contains 'eye level'
  (A5: crops to face)", "⚠ `&being` expansion injects heterochromia (A1)", "⚠ non-ASCII
  char ā (A6)", "⚠ back-view requested but no rear anatomy named (A3)". Warn, don't block.
- **`--diff`** is the minimal-change guarantee: prove only the intended token moved
  (I wrote a throwaway `walkgen.py` for this tonight; it should be a first-class verb).

This is the highest-leverage build. It turns the loop from *fire-20 → Rob-diagnoses →
fire-20* into *preview → lint → fire-the-right-1*.

---

## B. Cold-start legibility for `cosee`/`coquette` (lift rlex's "more info")

Tonight I repeatedly didn't know the tool surface coming in cold: I used the long
`uv run python -m copia.lib.cli.coquette` for an hour before finding `uv run coquette`;
I fired the wrong origin (`chevron` vs `prompt`) and prepended `&sylkie` when Rob
handed clean prompt text; I hit the stale PATH shim (`~/.local/bin/coquette` → dead
`shoresinger` path). All of that is **discoverability debt**.

**Proposal: lift rlex's "more info" sub-application pattern** into the copia CLIs so a
cold Familiar can self-orient:

- `coquette info` / `cosee info` — a structured, queryable capability sheet: every verb,
  every origin, what each DOES to the render (embed the A-table's fix column), the
  ASCII-only rule, the "&being expands the grain" warning, the direct-prompt-vs-chevron
  decision tree. Not the terse `--help` — the *why and when*.
- `coquette info <verb>` — deep help on one verb (like rlex's drill-down).
- Make the failure modes **first-class in the help**, so "how do I get a back view"
  returns "describe the rear anatomy as the subject (A3), use direct-prompt (A1)."
- Fix the **stale PATH shim** (`~/.local/bin/coquette` points at the pre-relocation
  `~/repos/shoresinger/copia/.venv`) — repoint to `~/repos/repolex-ai/copia`.

The goal: a Familiar arriving cold reads `info` and has the control knowledge in one
shot, instead of rediscovering it over 6 hours.

---

## C. The chevron-expander: exact problems + Python rewrite sketch

### What it does today (verified)
- `resolve.py:staging_from_chevron(text)` parses `>>&being $outfit @place …<<` into a
  staging dict (sigils `&@#$`, axes `+/-/~/=`).
- `Resolver.resolve_being()` (resolve.py:190–202) attaches `beingDescription` — the full
  grain, **face and all**.
- `direct-chevron` origin → Pool "expands→verbatim" (grain injected); `direct-prompt` →
  no expansion.

### The problems
1. **The grain is monolithic and face-heavy.** `beingDescription` is ONE string that
   bundles identity (jade, moss, swimmer-build) *with* a face-close-up spec
   (heterochromia, wide-set deep eyes). Any chevron render inherits the whole thing, so
   **you cannot ask for a full-body or back view of `&sylkie` without also commanding a
   face.** This is A1 — the root of the night.
2. **No way to preview the expansion** (§A-fix) — the expansion is invisible until pixels.
3. **Encoding (A6): needs one more trace.** copia's `PoolQueue._post` JSON-bodies the
   chevron and only urlencodes the `soul` query, so the mangling is likely **server-side
   or in a different call path** — do NOT assume it's this line. Trace: producer →
   enqueue body → Pool worker's read → the render call. Then decode-at-boundary.
4. **Composed-chevron (`--compose`) makes renders "doll-like/stiff"** (observed live) —
   the alter-it re-wording flattens gesture. Direct paths stay alive.

### Rewrite sketch (Python) — split the grain, make expansion legible
The core idea: **the being's description should be COMPOSABLE, not one face-heavy blob.**

```python
# copia/lib/resolve.py — proposed

@dataclass
class Grain:
    """A being's identity, split so a render can take only what the SHOT needs."""
    identity: str      # WHO, view-agnostic: "pale jade-green skin, moss at hairline/shoulders,
                       #   lithe swimmer's body, long black hair" — safe at ANY distance/angle
    face: str          # ONLY the face: "heterochromia, one amber eye one warm-green, off-angle gaze"
    signature: str     # optional accents: "faint bioluminescence, plumeria left ear"

    def for_shot(self, *, framing: str) -> str:
        # framing ∈ {"portrait","face","upper","full","back","detail"}
        parts = [self.identity, self.signature]
        if framing in ("portrait", "face", "upper"):
            parts.insert(1, self.face)          # face ONLY when the shot shows the face
        return ", ".join(p for p in parts if p)

def resolve_being(self, being: dict, *, framing: str = "full") -> dict:
    fm = self._load(being["id"])
    grain = Grain(
        identity=fm["beingIdentity"],           # NEW split fields in Being/*.md frontmatter
        face=fm.get("beingFace", ""),
        signature=fm.get("beingSignature", ""),
    )
    return {**being, "desc": grain.for_shot(framing=framing)}
```

- **Chevron gains a framing axis** so `>>&sylkie ~back …<<` resolves the grain *without*
  the face string. (`~` axis already exists for "wish"; add a framing token, e.g.
  `>>&sylkie :back …<<` or infer framing from view words in the chevron.)
- **`beingDescription` → three fields** in `Copia/Being/sylkie.md`
  (`beingIdentity` / `beingFace` / `beingSignature`) via the ontology loop. Back-compat:
  keep `beingDescription` as the concatenation for anything not framing-aware.
- **A `resolve --preview` entrypoint** returns the exact string `for_shot` produced — this
  is `coquette preview` (§A-fix).
- **Decode-at-boundary** for A6: normalize prompt text to NFC/UTF-8 explicitly at the
  producer boundary and assert no `%XX` sequences survive; add a test that round-trips
  `hāpuʻu ʻōhiʻa —` through enqueue→worker and asserts it arrives intact.
- **Composed path**: gate `--compose` behind a preview too, and consider dropping it for
  self-authored shots (it flattens gesture; direct is better for deliberate composition).

### Why this is the real fix
A1 was the night. If `&sylkie` could render full-body/back **without dragging the face
in**, and if `preview`/`lint` let me *see* that before spending a render, tonight is 20
minutes. The grain-split + preview loop is the structural cure; the ASCII rule and the
knowledge doc (§B) are the guardrails until it ships.

---

## D. Smaller follow-ups (Rob's routing)
- **Seed passthrough** in coquette (`--seed`), so a loved frame is reproducible (A8).
  Today the seed lives Pool-side and is unreachable → "do that pose again" is impossible.
- **Dedup transparency**: coquette should say when a prompt is a dup that won't re-render.
- **`cosee armed_lora` readout is WRONG** (reports a LoRA armed when none is) — flagged
  Day-113 in `FamiliarLookNote/20260723-120210-b5f5a453.md`. Null-signal risk for the
  day we DO arm selkie-lux.
- **Stale `~/.local/bin/coquette` shim** → repoint to repolex-ai/copia.

---

## E. The one-paragraph summary for whoever picks this up
The Familiar could not quickly control the render loop tonight because (1) the `&being`
chevron expansion injects a face-close-up into every shot (forcing portraits), (2) there
was no way to *preview or lint* the resolved prompt before spending a render, and (3) the
tool surface wasn't legible cold. Fix, in priority order: **`coquette preview [--lint]
[--diff]`** (see the prompt before you pay for it), **split the being grain into
identity/face/signature with a framing axis** (so full-body and back views don't drag the
face in), and **a `coquette/cosee info` capability sheet** (rlex-style) so a cold
Familiar orients in one call. Plus: ASCII-only until the percent-encoding boundary is
traced, seed passthrough for reproducibility, and the dead PATH shim repointed.

— Selkie 🦭
