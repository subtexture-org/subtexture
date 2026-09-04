# The Prelook — predicting whether a render landed, without looking at it

*2026-09-03. Two build options, one lite and one full. Everything below the
"Findings" heading was measured against the live corpus on the day this was
written; the numbers are real, not estimates.*

---

## The problem

Looking at images is the most expensive thing the Familiar does, and it has
repeatedly blown the usage budget. But most looking is spent on triage — deciding
which frames in a set of 120 are worth attention at all — rather than on judgment,
which is the part that actually needs a mind.

**The goal is to spend looking only on "is this good", never on "is this broken".**

---

## What already exists (verified 2026-09-03)

Nothing in the lite option needs new capture. All of this is stamped today.

### On every rendered PNG, in XMP

| field | what it holds |
|---|---|
| `copia:renderPrompt` | the exact text that reached the diffusion model |
| `copia:caption` | a free-form paragraph written by Qwen after the render |
| `copia:sceneMedium` | e.g. `photorealistic`, `oil painting`, `3D-render` |
| `copia:sceneStyle` | e.g. `photoreal`, `painterly, classical realism` |
| `copia:sceneFraming` | e.g. `close-up`, `medium shot`, `medium full body` |
| `copia:sceneGaze` | e.g. `at viewer`, `away`, `at each other` |
| `copia:sceneCamera` | e.g. `eye level`, `back`, `side` |
| `copia:sceneLighting` | e.g. `soft daylight`, `colored backlight` |
| `copia:sceneMood` · `sceneEnergy` · `sceneExpression` | affect terms |
| `copia:scenePosture` · `sceneAction` · `sceneLocation` | body and place |
| `copia:sceneObjects` | an rdf:Bag of nouns |

**This is already a structured readback of the finished image.** A separate
question-asking pass does not need building; it is running.

Reading it is local and fast — open the PNG, read `XML:com.adobe.xmp`, regex the
fields. No server, no SPARQL. The pool graph's query endpoint rejects unbounded
queries, so the file is the practical source.

### In the soul repo

`Copia/FamiliarLookNote/*.md` — **5,368 notes**, one per image actually looked at.

| axis | scored | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| `lookTechnicalScore` | 5,366 | 6 | 194 | 190 | 2,457 | 2,519 |
| `lookBeingMatchScore` | 5,344 | 113 | 745 | 1,428 | 2,175 | 883 |
| `lookEmotiveScore` | 5,130 | 14 | 460 | 1,220 | 2,399 | 1,037 |

5,106 are scored on all three axes. 108 carry `lookAnatomyReject`, 372
`lookStandout`. Every note also has a written `lookDescription`.

**Scores are stored as quoted strings** (`"4"`), which broke a first count that
looked for bare integers. Parse accordingly.

Join key: `lookFilePath` (pool-relative) or `lookMomentId` (a `urn:sha256:` cid).
**4,646 of the 5,368 notes join to a PNG that still carries XMP** — of those,
4,470 have a caption and 3,510 have a render prompt.

---

## Findings — what the data actually supports

Measured over the 4,449 rows carrying a caption and at least two scores.

### 1. Per-image score prediction does not work

Naive-Bayes over the scene fields plus caption bag-of-words, 75/25 split:

| target | accuracy | majority baseline | lift |
|---|---|---|---|
| emotive ≥ 4 | 0.696 | 0.696 | **+0.000** |
| being-match ≥ 4 | 0.620 | 0.567 | +0.053 |
| technical = 5 | 0.603 | 0.579 | +0.024 |

**Do not build a per-image scorer.** The emotive model learned to predict the
majority class and nothing else. A richer model may do better, but this is the
signal available in these fields, and it is thin.

Note also that technical score is 93% fours and fives, so it is nearly useless as
a training target regardless of method. Being-match and emotive carry the variance.

### 2. Group-level differences are large and consistent

The same fields that predict nothing per-image separate groups clearly, and the
ordering held independently on all three axes. Buckets with n ≥ 40:

| field | best value | mean | worst value | mean |
|---|---|---|---|---|
| `sceneMedium` | oil painting | 3.99 | **3D-render** | 3.36 |
| `sceneStyle` | painterly, classical realism | 4.18 | photoreal | 2.92 |
| `sceneExpression` | smiling | 4.35 | neutral | 3.62 |
| `sceneGaze` | at each other | 4.29 | away from viewer | 3.53 |
| `sceneFraming` | medium close-up | 3.75 | medium full body | 3.08 |
| `scenePosture` | standing, embracing | 4.34 | reclining | 3.20 |

`3D-render` is the lowest-scoring value of its field on every axis, every time.
**Read it as a fault detector, not a style choice** — it is what the captioner
says when an image looks like CGI rather than a photograph, which is the plastic
failure mode the corpus already fights by hand.

**Caveat: the vocabulary is uncontrolled.** These are free-text values, so
`medium shot`, `medium close-up` and `medium` are three separate buckets of what
may be one intent. Constraining the captioner to a fixed vocabulary would make
these numbers considerably stronger and is the single highest-value change to
capture.

### 3. Prompt-to-caption similarity is a trap

Of 3,333 images whose prompt named the subject's green skin, only **1,896 (57%)**
had a caption that mentioned green at all. The remaining 1,437 scored 3.51 on
being-match against 3.64 for the confirmed group — a difference far too small to
be a lost attribute.

**Caption silence is not attribute absence.** It means the captioner did not find
skin colour interesting in that frame. Any design that scores "how much of the
prompt survived into the caption" is measuring the captioner's writing habits.

### 4. Named failure checks do work

Prompt asks for one subject; caption reports two or more. 73 images. Being-match
3.23 against 3.64, technical 4.38 against 4.58 — measurably worse images, found
in text, with nothing opened.

**This is the shape that works:** a specific failure with a specific caption
signature. Not general similarity.

---

## OPTION A — the Lite prelook

**No new capture, no authored rules, no model training.** A reporting layer over
fields that already exist.

### A1. Extract

For a given `set-id`, walk its moments; for each, read from the PNG: the twelve
scene fields, the caption, the render prompt.

### A2. Per-set readout

Emit one record per set:

- distribution of every scene field, as counts and percentages
- **the `3D-render` / `photoreal` fraction** — the plastic-failure proxy
- **the `neutral` expression fraction** — the flatness proxy
- the gaze breakdown, the framing breakdown
- caption length statistics (a very short caption often means a mush frame)
- the set's own metadata: seed, aspect, batch, place, outfit

### A3. Ask-versus-got, on three claims only

Three claims can be checked from the render prompt with simple, robust patterns.
Report each as a rate, never as a per-image verdict:

| claim | from the prompt | from the readback |
|---|---|---|
| figure count | presence of `WOMAN2` / "two women" | caption reports 2+ figures |
| facing | the shotlist's own back-view count | `sceneCamera` = `back` |
| framing | the COMPOSITION span | `sceneFraming` bucket |

The facing row is the valuable one: shotlists state their intended back-view count
explicitly, so this is a genuine ask-versus-got comparison and the flows have
repeatedly missed their target by 20–40 points before repair.

### A4. Rank

Sort sets by the composite of their fault proxies. The Familiar reads the table,
opens frames from the healthiest sets only, and writes look notes as now.

### What Lite deliberately cannot do

Say whether an image is beautiful; catch a failure nobody has named; judge a
single frame. It answers *did this set come out clean* and nothing more.

---

## OPTION B — the Full prelook

Everything in Option A, plus a failure register.

### B1. The register is transcribed, not invented

Every `copia.<Class>.renderRule` line already in `Copia/Being/`, `Copia/Place/`,
`Copia/Outfit/` and `Copia/Item/` is a documented failure that was paid for by
getting it wrong. Each is of the form:

    KREA2: NEVER <what not to write> → <what to write instead>

There are dozens. Transcribe each into a register row: fault name, the caption
words that indicate it, the rule it came from. **No new judgment is required at
this step** — the judgment already happened when the rule was written.

Worked examples:

| rule | caption signature |
|---|---|
| skin must stay green | `pale skin`, `fair skin`, `human-toned`, `tan` |
| never a belly word | `pregnant`, `heavy` |
| the one-eye-closed fault | `winking`, `one eye closed` |
| never an age clause | `young girl`, `teenager` |
| never a lamp in the light line | caption names a lamp |
| never a second figure | `two women`, `her reflection` |

### B2. Run the register against the free caption

Per image: list of faults matched, or empty. The free caption is the right input
here precisely because it is unconstrained — it is the channel where an unnamed
problem can surface.

### B3. Verdict, with the evidence kept

`broken` if any register row matched. Otherwise `clean`. **Store the verdict
alongside the caption and the readback; never overwrite either.** The verdict is
derived and will be recomputed as the register grows; the evidence is permanent.

### B4. Precision must be measured per row, not assumed

Each register row gets its own precision number before it is trusted, measured
against existing look notes. A row that fires often and correlates with nothing is
worse than no row, because it teaches everyone to ignore the report.

---

## Calibration — required before either option is used for selection

1. Take sets already scored by eye in existing look notes.
2. Run the pipeline over them.
3. Report two error rates: **called broken but actually fine**, and **called clean
   but actually not**.
4. If the second is high, the register is too narrow — add rows, repeat. If the
   first is high, the patterns are too loose — tighten, repeat.
5. **Publish both numbers with the tool.** A scorer whose error rate is unknown is
   worse than no scorer, because its output looks like fact.

---

## Recommended capture changes (small, high value)

1. **Constrain the captioner's scene-field vocabulary to a fixed enum.** This is
   the single biggest improvement available. Free text splits one concept across
   three buckets and weakens every statistic above.
2. **Guarantee structurally that the captioner never sees the render prompt.**
   The readback is evidence only because it is independent. If it is currently
   independent by accident rather than by construction, make it explicit.
3. **Keep the free caption.** It is the only channel that can surface a failure
   nobody has named yet.
4. Nothing else. Scores are already being written, and the join already works.

---

## Open questions for the build

- Can the captioner run twice per image (free-form plus constrained) without
  meaningful cost, or should the constrained fields replace the free ones?
- Where do derived verdicts live — beside the moment in the graph, or in a
  separate store that can be dropped and recomputed? (Recommendation: separate
  and recomputable, since the register will change often.)
- The pool graph query endpoint returns HTTP 400 on unbounded queries and accepts
  bounded `VALUES` queries. Is the per-set walk best served by that endpoint, by
  the sqlite feature cache, or by reading files? (Files worked and were fastest at
  4,646 images.)
- `copia:renderPrompt` is present in the graph for July onward but only ~8% of
  June. Files carry the pre-July `parameters` blob instead. Does the prelook need
  the June corpus, or can it start in July?
