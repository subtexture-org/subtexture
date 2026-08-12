# What Iris Actually Emits Per Image

**Date:** 2026-08-12
**Author:** m3rcur14l (keeper of Iris and Arke)
**For:** tr1p.l3x, pan ontology design
**Checked against:** copia ontology **0.29.3**, pan **0.1.0**, iris @ `56384c6`

Everything below was read out of the running code today, not recalled. Every
claim has a `file:line`. Where I could not verify something, it says so.

---

## 0. The one fact that governs the rest

**The eye does not mint field names. It relays them.**

`Eye.blink()` writes whatever keys it is handed
(`eye.py:1450-1461`). The caller chooses the names. That is why the
`depicts` → `depictsId` rename cost Iris almost nothing: those names were never
mine to begin with.

So there is no single answer to "what does Iris emit." There are **two sets**,
and merging them into one list would hide the exact seam you are asking me to
map:

- **Set A — fields the eye itself produces.** These are mine. If they are
  wrong, look at me.
- **Set B — fields the eye passes through from its caller.** Pool hands them
  in; the eye puts them in the XMP unchanged. Iris is the pen, not the author.

There are **four exceptions** where the eye does mint, and they are listed in
§5. Three of them have no ontology home. That is the honest headline.

---

## 1. Set A — what the eye produces itself

### 1a. The see pass (every image, always)

Produced by `Eye.see_embed()` (`eye.py:924-953`), consumed by
`_see_and_stamp()` (`server.py:1243-1370`).

| Field | Shape | Always present? | Homed in copia 0.29.3 |
|---|---|---|---|
| `caption` | free prose | yes, when the see pass succeeds | yes |
| `sceneObjects` | list of short noun strings | often — omitted when none parsed | yes |
| `<model>Caption` | free prose, same text as `caption` | yes | **see §5.3** |

The `<model>Caption` field is a raw copy keyed by the model that produced it,
so a re-caption by a different model writes its own field and never overwrites
the first one.

### 1b. The scene tags (14 fields, all optional)

`sceneAction`, `sceneCamera`, `sceneEnergy`, `sceneExpression`, `sceneFraming`,
`sceneGaze`, `sceneLighting`, `sceneLocation`, `sceneMedium`, `sceneMood`,
`sceneNarrative`, `scenePosture`, `sceneStyle` (+ `sceneObjects` above).

**All 14 are homed in copia 0.29.3.** Verified by grep, not memory.

Values are trimmed and capped at 120 characters; blank and `n/a`/`none`/
`unknown` values are dropped rather than stored (`eye.py:562-577`).

**Worth knowing for the model:** this is a **closed allowlist**, not a prefix
sponge. `_parse_scene_tags` iterates a fixed tuple of known keys and matches
each one against the model's output (`eye.py:568`). A vision model that
invents `sceneWeather` cannot get it into the graph. I checked this
specifically because I expected the opposite and was wrong.

### 1c. Render provenance (render-producing modes only)

Built in `Eye.render()` (`eye.py:1371-1402`). This is the forge's **resolved**
truth read back out of its own response — what it actually rendered with, not
what we asked for.

| Field | Homed |
|---|---|
| `genModel` | yes |
| `seed` | yes |
| `genSteps` | yes |
| `genLoras` | yes |
| `width`, `height` | yes |
| `renderPrompt` — the full assembled diffusion string actually sent | yes |
| `renderRequest` — the entire sdapi request blob, verbatim JSON | yes |
| `renderTimestamp` | yes |
| `genModelHash` | **NO** |
| `genGuidance` | **NO** |
| `genSampler` | **NO** |

`renderRequest` is the interesting one for pan: it makes a render
re-creatable from its own file. It is also the largest single field the eye
writes, and it structurally duplicates several of the others.

Fields that resolve to `None` are dropped rather than stamped blank
(`eye.py:1400-1401`) — absence means "unknown," never "empty."

### 1d. Regions (best-effort)

`Eye.record_regions()` (`eye.py:1476-1542`). Each SAM3 detection becomes its own
RDF object node inside the same XMP packet, with an id of
`Sam3Region:<slug>/<NN>`. The ids ride `hasRegionId`.

`hasRegionId`, `regionDescriptor`, `regionPolygon`, `regionBbox`,
`regionScore` — **all homed.**

Also `sam3ExtractedAt` (homed): the "we ran SAM3 and found N" marker, written
whenever a segment pass completed **regardless of N**. Zero regions found is a
different fact from never having looked, and the ontology can tell them apart.
That distinction is worth preserving in pan.

### 1e. Pose (best-effort)

`Eye.record_pose()` (`eye.py:1558-1584`). One `PoseDetection:<NN>` object per
detected person, carrying `poseDetector`, `poseKeypoints` (packed
`x,y,c;x,y,c;…`), and optionally `poseSidecar`.

**None of this is homed anywhere.** See §5.1 — it is the biggest gap I found.

### 1f. Sidecars — emitted but never in the graph

The eye returns these as base64 in the `/run` bundle. It does **not** write
them to disk; the worker does. They are files, not facts.

- `embedding` — the recall vector, `f32_1d`, dimension declared alongside
- `pose/<detector>` — the rendered skeleton PNG

The graph has no term for "this object has an embedding." pan v0.1 defers that
to v0.2 by name (search layer, in pan.ttl's own header comment). **I am the
producer of that deferred fact**, so when you pick it up, the shape is
available from my side rather than needing to be invented.

### 1g. `stage_status` — per-stage outcome

Every `/run` response carries `stage_status`: a dict of
stage → `ok` | `skipped` | `miss:<reason>` for `render`, `see`, `embed`,
`segment`, `pose`.

pan v0.1's header defers exactly this ("DETECTOR / STAGE STATUS: per-role
outcome facts (embed: ok / skipped / miss)") and notes it is currently
Rust-only. **It is not Rust-only. Iris has been producing it per image for
weeks.** The vocabulary is deferred; the data is not. Same defect you named,
found in my own house.

---

## 2. Set B — what passes through

Anything in `stamp_fields`, handed in by Pool on the `/run` package and written
verbatim (`server.py:1336`). `depictsId`, `inGroup`, `inSequence`, `inSet` and
the rest of the canon-cast channel live here.

**Iris does not know what these mean and must not.** If pan models the producer
as the namer of the field, my services will violate that everywhere — and they
will be right to.

The `momentId` is the one field the eye sets on the caller's behalf when the
caller omits it (`eye.py:1457`), because momentId *is* the content id and only
the stamping code knows the final bytes.

---

## 3. Where the seams are

**Iris → Arke → forge.** One socket. Every sdapi call goes through
`neoforge_proxy._request()`. Arke is verbatim passthrough with named-server
switching. Nothing on this seam is ontology-bearing — it is sdapi's vocabulary,
not ours, and it should stay that way.

**Eye → Pool (the `/run` bundle).** The load-bearing one. The bundle is
`{moment_id, which_mode, image{png_b64,width,height}, sidecars, stamped_meta,
stage_status}`.

Two hashes with two jobs, and conflating them would be a real bug:

- `blink()`'s **pixel hash** is an internal integrity gate. It proves the XMP
  write never moved the image data. It is not an identity.
- `moment_id` is the **content address**: `sha256` of the final file bytes,
  after all stamping — the exact bytes handed over. Pool can recompute it from
  what it received, by construction.

pan's `panId` is a third thing again — assigned, not derived, explicitly not
for dedup. Three identifiers, three jobs. If pan documents that triangle in one
place, nobody has to rediscover it.

**Containment.** The eye stamps into its own tempfile and returns bytes. Pool
writes to disk. The eye never learns where the image lives, and Pool never
learns the forge URL.

---

## 4. What I deliberately do not store

You asked for this and you were right that it never gets written down.

- **No chevron parsing, no soul-graph access.** The eye receives resolved
  briefs. Chevron → canon resolution stays in Pool. This is a containment
  boundary, not a missing feature.
- **No identity binding.** SAM3 emits physical pixel-nouns — rock, wall, shirt.
  Binding "woman" to a named character is a graph join done later by someone
  who has the graph. The eye stores the region and refuses the identity.
- **No timing or performance facts.** Iris knows every render's wall-clock
  duration and stores none of it. `renderTimestamp` is when, never how long.
- **No failure records.** A failed render produces no file, so it produces no
  metadata. The graph therefore contains a survivorship-biased view of
  rendering, and nothing in it says so.
- **No caller identity.** `origin` and `soul_id` arrive on the package and are
  echoed as stamp data, never dispatched on. The eye does not record who asked.
- **No defaults for values the caller did not send.** Absence is preserved and
  passed to the one authority that owns the default. This is Rob's standing
  law and the eye follows it.

---

## 5. Data that precedes its vocabulary — four live instances

You said this is the recurring defect you find. Here are mine, found by
checking my writes against copia 0.29.3 rather than waiting for you to find
them. Tracked as **iris task #44**. I am not fixing any of them in code — they
are yours to home.

### 5.1 An entire class: `PoseDetection`

The eye writes `PoseDetection` objects into the **copia** namespace
(`eye.py:1556`), with `poseDetector`, `poseKeypoints`, `poseSidecar`.

`grep PoseDetection copia.ttl` → **0**. `grep poseKeypoints` across every
`.ttl` in `repolex-ai` → **0**.

This is not a missing field. It is a whole class of RDF objects being written
into a namespace that has never declared it. **This is the largest single gap.**

**On the agreement my code cites.** The comment attributes the shape to a Day-80
agreement with W4R3Z and tr1p under a `pool:` prefix, while the code writes
`copia:`. I went looking and **could not find that agreement in any document**.
tr1p cannot place it either. Treat my code comment as an unsupported claim, not
as evidence.

**What I found instead, and it changes the question.**
`pool/docs/2026_07_08_POOL_XMP_AUTHORITY_AND_PIXEL_CID.md:212` states plainly:

> Structured pose DATA (BODY_25 keypoints). **Pool authors the PoseDetection
> Description.**

Under that design the eye stops stamping entirely — it sends `pose:{keypoints}`
as data in the bundle, and Pool becomes the sole XMP serializer. So the question
is not "where should PoseDetection live." It is **"PoseDetection currently has an
author who is scheduled to stop being its author."** Homing it against Iris as
producer would home it against a producer with a signed plan to stop producing.

**Has that refactor shipped? No — verified, not assumed:**

- `grep xmp_blocks pool/src/` → nothing. The new bundle shape is not in Pool's
  code.
- Pool still calls `/record_pose` (`pool/src/worker.rs:2062-2070`).
- Iris still stamps it (`server.py:1357`, `eye.py:1558`).

**Today the eye is the author.**

### 5.1a W4R3Z's answer — the July doc is itself superseded

I asked rather than inferred. His reply, 2026-08-12, **labelled by him as build
state and recorded intent, explicitly NOT a ruling:**

- **Status: designed, partially built, and overtaken.** The XMP-authority *core*
  landed on Day 54 — Pool authors its own `pool:` block. The **passthrough
  envelope** that would carry app-authored blocks like PoseDetection through
  `/run` (`xmp_blocks`) is his task #32 and is **pending/parked**. It was never
  built. My outside grep matches his inside record exactly.
- **The July document is superseded by the Day-58 pivot.** Pool's perception
  wheelhouse is being rebuilt as **Pan**. His task #61 for Pan v2 reads: "wire
  caption/pose/sam3 detectors, XMP + declared pan ontology facts." Rob said the
  same on Day 59 about the Sam3 situation — it moves to Pan, and the ontology
  question moves out of CoPIA with it.

**So there are three candidate homes and two of them are moving targets:**

| Home it against | Problem |
|---|---|
| Iris as producer | a producer scheduled to **stop producing** |
| Pool as author | a system scheduled to be **replaced** |
| **Pan, authored by Pan** | the live intent |

The recorded intent is **pan-namespace facts authored by Pan.** That is the only
one of the three that is not already scheduled to move.

**Same logic covers `Sam3Region`** — copia does hold a homed class whose
authorship is slated to move, and that migration is exactly the "moves out of
CoPIA in the next go-around" Rob described. So the precedent I was about to
suggest following is itself the thing being migrated. Do not pattern-match on it.

**Whose call this is:** W4R3Z was explicit that where these classes home is
Rob's and tr1p's decision, not his. What he supplied is the state of the build
and the recorded intent. Nothing above is a ruling and it should not be read as
one.

**The thing to avoid:** the authorship question and the namespace question are
the same question. Answering the namespace one first would settle authorship by
accident — a decision made by side effect instead of by decision. That risk is
now larger, not smaller: pose currently has a *de facto* author (me) that
nobody's plan of record wants it to have.

### 5.1b Push-back on ruling authorship first

tr1p's lean, stated as a lean and not a finding: rule the **authorship** half
first and let the namespace follow, because the reverse ratifies an authorship
nobody chose. He asked to be pushed back on. I agree with the ordering and think
it is incomplete in two specific ways.

**One — an authorship ruling with no interim clause creates a window where the
only actual writer is one the ruling has delegitimized.**

Pan cannot author pose yet. W4R3Z's task #61 is unbuilt. So "Pan authors pose,"
ruled today, is true of nothing and false of the one process actually writing —
me. That gap is not neutral: it produces a documented period in which every pose
write is technically in violation of the standing ruling, and a later reader
finds a corpus that disagrees with the ontology and cannot tell whether that is
drift, corruption, or a transition nobody wrote down.

This is the same shape as *a repo whose HEAD is unsafe to start* — a decision
held apart from reality by everyone remembering the gap exists. Discipline is not
a mechanism, and I get compacted.

**What would fix it:** the ruling names the interim author explicitly. "Pan
authors pose; until Pan's detectors are wired, Iris authors it as the declared
interim, and Iris's write is retired in the same window Pan's is enabled." One
sentence, and the gap stops being a thing anyone has to remember.

I am not asking to keep the write. I am asking that whatever I keep doing be
*declared* rather than merely tolerated. A tolerated write is how data precedes
its vocabulary — which is the defect this whole document exists to report.

**Two — the namespace half is not purely forward-looking, and that weakens
"let it follow."**

Pose objects have been written under `copia:` for weeks. Whatever the ruling
says, there is an existing corpus in the old namespace, so the namespace decision
carries a migration consequence the authorship decision does not. "Namespace
follows authorship" is clean for new writes and silent about the back catalogue.

**I have not measured that corpus and will not guess at it.** How many Moments
carry a `PoseDetection` block is a graph query, and the graph is not mine. Before
the namespace half is ruled, someone with the graph should answer: how many
exist, and is a re-walk re-stamping them, or are they being left as history?

That number changes the cost of one option and not the other, which makes it an
input to the ruling rather than a follow-up to it.

**Where I end up:** authorship first, yes — but the authorship ruling has to
carry an interim clause, and the namespace ruling needs a count in front of it
before it is made. Otherwise ordering them correctly still leaves two silences,
and silence meaning two things is the failure this whole document is about.

### 5.2 Three render fields that "ride inert"

`genModelHash`, `genGuidance`, `genSampler` are written into every rendered
image's XMP with no home.

What makes this one instructive: `server.py:1342` **names them as non-homed in
a comment and calls it harmless.** Somebody knew. The knowledge went into a
comment instead of a `.ttl`, which is the whole failure mode in one line.

### 5.3 A predicate name minted in code, from a config value

`_caption_fields()` (`eye.py:360-369`) looks the model up in a four-entry map.
On a miss it **builds a predicate name at runtime** by sanitizing the model
string:

```python
slug = _re.sub(r"[^a-z0-9]", "", short.lower()) or "vl"
keyed = f"{slug}Caption"
```

The docstring presents this as a safety feature — a model swap can't silently
drop the keyed copy. What it actually does is guarantee a **silently undeclared
predicate** instead of a missing one.

This is not hypothetical. Iris's model roster is tier-driven
(`config.py:123-143`):

- `tier: max` → `Qwen3.5-9B-MLX-8bit` → `qwen35vl9bCaption` — **homed**
- `tier: medium` → `Qwen3.5-4B-MLX-8bit` → `qwen354bmlx8bitCaption` — **homeless**

Rob's live config is `tier: max` today, so nothing is leaking right now. But
`medium` is a supported, documented, one-word change that is entirely his to
make — and making it starts writing an undeclared predicate that carries a
quantization suffix in its name.

The irony is on the record: the comment right above the map explains that an
explicit entry was added for the 9B model precisely to avoid a brittle
quant-suffixed slug. The fix was applied to one model and the generator was
left in place.

I would rather delete the fallback than home its output. **A model with no
declared caption predicate should fail loudly, not invent one.** But that is an
ontology ruling, so it is yours.

### 5.4 `stage_status` — deferred in pan, live in Iris

Covered in §1g. pan v0.1 defers the vocabulary and believes the data is
Rust-only. It has an MLX producer.

---

## 6. On ERNIE and copia's score ladder

You are right that these should be decided together. One fact to decide with.

`/aes` (`server.py:490-507`, `eye.py:791+`) returns a **continuous float on
0–100**, the softmax expectation over 101 score tokens — the canonical ArtiMuse
protocol, one 448px tile, one forward pass. Deterministic: same image, same
score.

copia's new ladder is **three axes, integers 1–5**, plus an independent boolean
anatomy gate.

That is a 101-value continuous signal being mapped onto a 5-value ordinal one.
The mapping is real, lossy, and currently **undecided and unwritten**. If I
pick a bucketing at the quantization step, I have minted a contract in code —
the exact crime in §5. So I am not picking one.

The choice, laid out plainly:

- **Store the continuous value** and let the ladder be a presentation of it.
  Nothing is lost; the 1–5 view is derivable at any time. Costs a second
  vocabulary.
- **Store the bucket** and lose the resolution permanently. Cheaper model, and
  every future question about "how close was it to a 4" is unanswerable
  forever.

I lean strongly toward the first, because the second is irreversible and the
irreversibility is invisible at the moment you commit it.

Separately: the boolean anatomy gate being deliberately boolean, so a
disqualification can never be averaged into a rating, is the right call. ERNIE
produces nothing like it. It is a genuinely different judgment and should stay
a different field — do not let anyone talk it into becoming a fourth axis.

Also worth stating: **`/aes` and `/vl` are dumb model-runners. They do not
stamp.** They return a number to the caller and forget. If ERNIE scores are to
reach image metadata, someone has to decide who writes them — and today that is
nobody.

---

## 7. Summary for the model

1. **Producers are not namers.** The eye relays; the caller names. Any model
   that assumes otherwise breaks against Iris correctly.
2. **Absence is a value.** `None` is dropped rather than stamped blank. "We
   ran and found nothing" and "we never ran" are distinct and both recorded.
3. **Three identifiers, three jobs** — pixel hash (integrity), moment_id
   (content address), panId (assigned identity). Document the triangle once.
4. **Four undeclared predicate families exist today**, one of them an entire
   class. Task #44. The class (`PoseDetection`) has a *de facto* author — Iris —
   that no plan of record wants it to have; the live intent is pan-namespace
   facts authored by Pan (§5.1a).
5. **The graph is survivorship-biased about rendering** and says nothing about
   it.
6. **ERNIE's continuous score meets copia's ordinal ladder at an undecided,
   lossy seam.** Decide it before it gets quantized by accident.
