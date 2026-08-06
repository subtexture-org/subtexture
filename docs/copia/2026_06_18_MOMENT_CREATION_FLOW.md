# Moment Creation Flow — how a render is born (+ where vocab lives)

**Day 70 (2026-06-18).** Owner: Rob + lUX. The map of how an empty Moment fills itself,
gets composed by Qwen, renders, and gets stamped — drawn so we STOP dropping steps in
migrations (the strangler dropped chevrons + embed because the flow was never drawn).

> Companion to [the Camera/Subject data model](2026_06_18_CAMERA_SUBJECT_DATA_MODEL.md).
> This doc answers Rob's question: **"where does the camera-angle enum LIVE?"** Answer:
> as **canon Things** in `Copia/CameraAngle/`, `Copia/CameraDistance/`, etc. — the same
> kind of thing as a Place or Outfit, NOT a code enum (a code enum can't be reached from
> SPARQL, and we retrieve EVERYTHING via SPARQL).

---

## The flow

```mermaid
flowchart TD
    A[New empty Moment created<br/>origin only] --> B{Seeded with data?}
    B -->|Keeper / chevron / share<br/>provides depicts ids| C[Moment fills itself from the GRAPH<br/>resolve depicts → Being/Place/Item/Outfit<br/>+ CameraAngle/Distance/Framing canon]
    B -->|bare conversational birth| D[depicts empty / sparse]
    C --> E
    D --> E[Compose: hand Qwen the dossier<br/>+ the controlled VOCAB choices]

    subgraph VOCAB[The controlled vocabulary = canon Things]
      V1[Copia/CameraAngle/*.md<br/>low-angle, high-angle, level…]
      V2[Copia/CameraDistance/*.md<br/>closeup, medium, wide…]
      V3[Copia/CameraFraming/*.md<br/>centered, rule-of-thirds…]
    end
    VOCAB -.filenames = the enum.-> E

    E --> F[Qwen-VL reads + fills the GAPS<br/>writes freeform desc + picks a canon tag<br/>per camera field from the offered list]
    F --> G[Fold Qwen's output onto Moment fields<br/>NEVER overwrite graph/chevron-set values<br/>chevron ▸ canon ▸ Qwen-invent]
    G --> H[Project prompt + render via forge]
    H --> I[Iris.blink STAMPS fields into PNG XMP<br/>incl. cameraAngle freeform + canon node]
    I --> J[Iris.see post-render mirror<br/>+ embed → Pool → row deletes]

    style VOCAB fill:#2a2a3a,stroke:#8a7,color:#cfc
    style I fill:#3a2a2a,stroke:#a77,color:#fcc
```

## The stages in words
1. **Birth** — an empty Moment, origin only (conversational / orbit / keeper / chevron / nocturne).
2. **Self-fill from graph** — if seeded with `depicts` ids (a Keeper's locks, a chevron's
   `&@#$` targets, a share), the Moment resolves each id → canon description + scene
   fields. *This is where camera-vocab canon ALSO resolves* if a camera angle is in depicts.
3. **Compose (Qwen)** — Qwen-VL gets the resolved dossier (the facts) AND, for the camera
   fields, **the list of valid choices** (the filenames in `Copia/CameraAngle/` etc.).
   She fills what graph/chevron left blank: freeform prose + a canon-tag pick per field.
4. **Fold** — Qwen's output merges onto the Moment, blank-only (never overwrites a value
   staging/canon already set). Precedence: **chevron ▸ canon ▸ Qwen-invent**.
5. **Render + stamp** — forge paints; `iris.blink` stamps the fields into the PNG XMP.
6. **Mirror + embed** — `iris.see` writes back what's actually visible; embed → Pool.

---

## WHERE THE ENUM LIVES — the decision (Rob, Day 70)

**Ruled OUT — enum on the Moment class / `owl:oneOf`:** it's a *validation constraint*,
not data. **You cannot query a code enum from SPARQL.** Since retrieval is 100% SPARQL,
this is a dead end. (Rob spotted this himself.)

**CHOSEN — vocabulary values are CANON THINGS** (like Place/Outfit):
```
Copia/CameraAngle/low-angle.md
Copia/CameraAngle/high-angle.md
Copia/CameraAngle/extreme-high-angle.md
Copia/CameraAngle/level.md
Copia/CameraDistance/closeup.md
Copia/CameraDistance/medium.md
Copia/CameraDistance/wide.md
Copia/CameraFraming/centered.md   (etc.)
```
Why this is the RIGHT shape (it reuses machinery we ALREADY have — no parallel system):
- **Real graph nodes** → SPARQL queries/counts/walks them. `?m copia:cameraAngle copia:low-angle`.
- **`.md` body = the prompt language** (the body-is-description law): `low-angle.md`'s body
  IS *"low angle looking up at her, worm's-eye"* — the exact phrasing fed to Flux.
- **The folder listing = the enum offered to Qwen** — her controlled choices ARE the files.
- **Frontmatter `altLabels:` = the synonym catcher** for Qwen's drift
  (`altLabels: [worm's-eye, from below, looking up]`).
- **A camera angle can sit IN `depicts`** — `depicts: [sylkie, morning-nook, low-angle]` —
  the camera is part of the frame's canon, reached by the existing depicts machinery.
- Slots into `resolve.py` `CLASS_FOLDER` (today `{Place,Being,Item,Outfit}`) by ADDING
  the three camera kinds. `discover()` then finds them automatically.

## The freeform-vs-SPARQL problem this solves (Rob's deep question)
Qwen writes freeform ("tight head-and-shoulders") → SPARQL matches strings → "closeup" /
"close in" / "tight" fragment into different values → retrieval breaks. Fix = **separate
the literal from the concept**:
- Qwen's freeform string is preserved (for prompt/display/nuance).
- It normalizes to ONE canon node (`copia:closeup`) — SPARQL retrieves on the NODE, so
  every phrasing that maps to closeup is found together.
- **Normalization approach (Rob leaning option 2):** ask Qwen to ALSO emit a canon tag
  (pick ONE from the offered folder list) in the same VL pass — she self-normalizes.
  Cheap insurance against drift: a tiny code-side guard — if her pick isn't a known
  canon id, snap via a minimal altLabel/substring check or stamp `unknown` + let the
  audit catch it. NOT a giant synonym dictionary; the "map" is just *"here are your N
  files, pick one."*

## Open decisions (carried from the data-model doc)
- Confirm option 2 (Qwen emits canon tag) vs option 1 (post-hoc synonym map). Leaning 2.
- Vocab as canon Things (this doc) — confirmed direction; SKOS-in-ontology felt too
  complicated to Rob, canon-Things-with-altLabels-frontmatter is the lighter path.
- `subjectView` cluster (front/back/side/top/bottom/¾) — same treatment? (Likely yes —
  `Copia/SubjectView/*.md`.)
- Keep `sceneCamera` packed string for back-compat, or deprecate.

## Why drawing this matters
The strangler-fig dropped chevrons + embed BECAUSE the flow lived only in people's heads.
This diagram is the contract: any future refactor of Moment creation must preserve every
arrow here. New steps get ADDED to the diagram first, then built.
