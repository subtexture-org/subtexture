# Camera / Subject Data Model — the settled foundation

**Day 70 (2026-06-18).** Owner: Rob (the Prompt Master 👑, vision) + lUX (research + build).
Status: **BUILT + SHIPPED — ontology v0.11.0, camera + subject clusters live, proven by render.**

> ## ✅ SHIPPED (Day 70)
> - **Ontology** (`git-lex-kit-copia` v0.11.0, commit `f118e91`, pushed): 5 vocab classes
>   as named individuals — `CameraAngle`(5) · `CameraDistance`(3) · `CameraLens`(4) ·
>   `CameraFraming`(4) · `SubjectView`(7) — + 5 maxCard-1 ObjectProperties on Moment.
>   `sceneCamera` deprecated (back-compat read only). Chosen shape (Rob, Day 70): named
>   individuals NOT owl:oneOf NOT soul-.md — ships with kit, SPARQL-listable no-code-fu,
>   joinable nodes carrying the rdfs:label prompt-form.
> - **Code** (`copia`, commit `e620c87`): MomentDO regen (5 link-id fields);
>   `ontology.label_for(id)` + `ontology.individuals_of(class)` (the dropdown query);
>   `moment_pipeline._project_prompt` projects each field's LABEL into the prompt (id
>   stamps for SPARQL, label renders); `Moment.blink` stamps the ids for free.
> - **Proven by render**: `subjectView:top + cameraAngle:extreme-high + cameraDistance:wide`
>   → composes "seen from the top, extreme high angle, wide shot", stamps all three ids,
>   reads back queryable. The convertible-from-above paints.
>
> ## 🔧 TUNING LEVERS (found by render, left as follow-up — Rob's call: simple labels now)
> The render OBEYS but the overhead fights the being-prefix. Two levers, both proven:
> 1. **Richer labels** — the tight `rdfs:label` ("extreme high angle") works, but the
>    BEEFIER form ("seen from directly above, bird's-eye looking straight down") wins
>    decisively in A/B/C grammar tests. Either enrich the labels or add a `promptForm`.
> 2. **Eye-heavy identity prefix** (Rob's diagnosis — the SHARP one): the being-grain
>    describes the eyes in heavy detail ("wide-set deep eyes, right fractionally lower,
>    complete heterochromia one amber one green") → every prompt carries a strong
>    "draw a detailed FACE" signal → the model pulls the camera frontal to SHOW the eyes,
>    fighting any shot that hides the face (overhead/back). Real tension: identity-fidelity
>    vs camera-freedom. A *trimmed* identity prefix (test C) gave the BEST overhead while
>    keeping her jade/moss. Challenging — revisit deliberately. (Throwaway tests:
>    `/tmp/grammar/`, `/tmp/convtest/`.)

> The governing law (Rob, Day 70): **if we need three fields, make three fields.**
> Cramming N steering vectors into one string makes all N weaker AND is the thing we
> keep coming back to redo (`sceneCamera` packed view+angle+distance; `scenePosture`
> did stance+action+gaze). **One field per steering vector. Stop crushing structure on
> the way into the graph.** This doc exists so the next build starts straight.

---

## The crookedness we're fixing

The showcase engine ALREADY thinks in 3 camera axes (`VIEWS × ANGLES_H × DISTANCES`,
Day 69) — then `compose_camera()` **flattens them into one `sceneCamera` string** to
stamp. The graph loses structure the engine had in hand. So the joystick/SPARQL can't
ask "same scene, lower angle" — the axis is welded shut. That's a self-inflicted data
hole, not a missing capability.

Worse: the single-rig assumption ("Sylkie stands, camera moves") **couldn't express**
things like *"Sylkie driving a convertible, viewed from above."* No field for what she's
DOING, no field for which way she FACES independent of the camera.

## The key insight (Rob's, proven by render): TWO independent clusters

Camera standards (AdA Filmontology, MovieLabs) describe **only where the lens is** —
NOT one of them models which way the subject faces or what it's doing. That's because in
film the director just points the camera at whatever the actor already does; subject
behaviour lives in the script, not camera metadata. So these are genuinely **two
separate concept-clusters** we'd been collapsing:

### CAMERA cluster — where the lens is (piggyback AdA Filmontology scales)
| Field | Values | AdA source term |
|---|---|---|
| `cameraAngle` | extreme-high · high · **level** · low · extreme-low | "Camera Angle / Vertical Positioning" (theirs: straight = our level) |
| `cameraDistance` | close-up · medium · wide *(room to grow to AdA's 8-rung "Field Size": ext-close → close → medium → long → ext-long → panorama)* | "Field Size" |
| *(future)* `cameraRoll` | level · canted/dutch | "Camera Angle Canted" |
| *(future)* `cameraMovement` | static · tracking · … | "Camera Movement Type/Direction/Speed" |

### SUBJECT cluster — what she is / how she faces (its own thing; no camera std covers it)
| Field | Values | Status |
|---|---|---|
| `subjectView` | front · back · side · top · bottom · quarters (¾) | NEW field |
| `sceneAction` | freeform — "driving a convertible" | EXISTS in ontology, underused |
| `scenePosture` | stance — "seated, gripping the wheel" | EXISTS (today does triple-duty: stance+action+gaze — to be cleaned) |
| `sceneGaze` | where attention points | EXISTS |

## The proof (render, 3 seeds, seed-robust)

Prompt composed STRAIGHT from Rob's four fields (no LoRA, plain "a woman"):
> `action: driving a convertible` · `subjectView: top` · `cameraAngle: extreme-high` ·
> `cameraDistance: wide`
> → "a woman driving a convertible car, seen from the top, extreme high angle looking
> straight down from above, wide shot showing the whole car"

**All 3 seeds (12345/777/5150) rendered it correctly** — top-down convertible, woman at
the wheel, whole car in frame. A shot the old single-`sceneCamera` field could NEVER
express. `/tmp/convtest/` (throwaway). The split isn't theory — it paints, robustly.

### Why two fields beat one number (the azimuth lesson)
Earlier test: a pure **azimuth sweep** (0→315°, VR language only, fixed seed) showed
Flux2-Klein honors azimuth ONLY as ~3 coarse attractors (front ≈0 / side ≈90-135 /
back ≈180) and **collapses on the back half** (225/270/315 all rendered the same
left-profile — the model has no sense of azimuth DIRECTION). So a single continuous
"azimuth number" is a FAKE-precise axis the model won't honor. `subjectView` as honest
**cardinal values** (front/side/back/top/bottom/¾) is what the model actually delivers.
The convertible worked BECAUSE subjectView(top) and cameraAngle(extreme-high) were two
agreeing fields, not one number guessing. When they DISAGREE (side view + high angle),
the split lets us still say it. (`/tmp/azsweep/` — throwaway.)

## "Viewed from above" — the ambiguity the split dissolves
"From above" is ambiguous between camera-angle (bird's-eye looking down) and subject-view
(seeing the top of her). For the convertible they coincide; they don't always. Stating
BOTH fields explicitly removes the guess — that's the whole point of the two clusters.

---

## Build sequence (NOT started — foundation-first)
1. **Ontology** (`git-lex-kit-copia/ontology/copia/copia.ttl`, edit at SOURCE): add
   `cameraAngle`, `cameraDistance`, `subjectView` as datatype properties (domain Moment;
   `subjectView` maybe dual-domain Being-default+Moment like posture). Keep `sceneCamera`
   as a back-compat COMPOSED string (human-readable join of the three) OR deprecate —
   decide. Regenerate data_objects.
2. **Engine** (`copia_showcase_engine.py`): `compose_camera()` already has the axes —
   stamp them as THREE fields instead of flattening; add the `subjectView` axis + the
   back-¾ views (fixes the long-standing "¾-back camera angle" TODO in one move).
3. **Stamp / blink:** write the 3 fields; map values to AdA-aligned prompt language.
4. **Chevron:** new field-steers `cameraAngle:` `cameraDistance:` `subjectView:` (the
   grammar already supports arbitrary `field:value` — just needs the vocab + projection).
5. **PNGInfo viewer + joystick axes:** each field becomes an independent joystick axis
   (now it's a REAL axis because it's a real field). Migration of old renders: the packed
   `sceneCamera` string can be parsed back into the 3 fields where it used the `v/a/d` tag.

## Open decisions (for Rob)
- Keep `sceneCamera` as a composed back-compat string, or fully deprecate it?
- `subjectView`: Moment-only, or dual-domain (Being default + Moment realized)?
- `cameraDistance`: start with 3 rungs (close/medium/wide) or adopt AdA's full 8 now?
- Pose/Action cluster cleanup (stance vs action vs gaze decomposition) — separate pass,
  or fold into this one? (Rob hasn't decided pose model yet — deliberately deferred.)

## Sources (standards we're piggybacking, not inventing)
- AdA Filmontology (OWL/RDF, film-scholar) — Camera level: Camera Angle (5-rung
  vertical), Field Size (8-rung), Canted, Movement. https://projectada.github.io/ontology/
- MovieLabs Camera Metadata Ontology (industry RDF).
  https://mc.movielabs.com/docs/ontology/assets-camera-metadata/introduction/
- Confirmed: NO camera standard models subject-facing/action — that's our SUBJECT cluster.
