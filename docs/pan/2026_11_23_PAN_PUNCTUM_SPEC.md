# Punctum in Pan: storing taste, and learning it

**Status:** spec, not built, nothing ruled. goodlux named the idea Punctum and
asked (2026-11-23) for Pan to store the data it needs, and maybe run the
analysis. The starting point was a design goodlux worked out with Gemini (a
separate service with SQLite tables). This spec keeps that design's
algorithms and puts its data where Pan keeps everything else. Every name
marked *proposed* is goodlux's to choose; every `pan.ttl` change is his to
rule.

**Author:** w4r3z

**Related:**
- `Soul/Exploration/pan-personal-edges.md` (w4r3z's soul): a person *says*
  what an edge is, after Google's Agile Deliberation.
- `2026_11_23_PAN_SEARCH_INSIDE_SPARQL_SPEC.md` (this folder): search inside
  a query, where a taste score becomes a search condition.

## 1. The idea in one paragraph

A person swipes through their pictures: like, dislike, skip. They say
nothing, and nothing is asked. From those swipes Pan learns what this person
finds good, which is the *punctum*: Barthes' word for the detail that pierces
one particular viewer. Taste moves, so newer swipes count for more, and Pan
can show which kinds of picture are rising in the person's favour and which
are fading. Each round of swipes uses pictures Pan picks to sharpen the line
fastest. The generator can read what the rising kinds have in common in
their prompts and lean the next batch that way.

The two ideas meet. Punctum is the edge learned without words. Personal edges
in the Agile Deliberation style are edges learned with words. Both store the
same kind of judgement, so section 3 is written to serve both.

## 2. What Pan already has, against the Gemini tables

| Gemini's table and column | What Pan has today |
|---|---|
| `images.image_id`, `file_path` | `pan:Image`, `pan:id`, `pan:mediaPath` |
| `images.generated_at` | `pan:mediaCreatedDate` (when the producer made it); `pan:createdDate` (when it reached Pan); both `xsd:dateTime` |
| `images.render_prompt`, `negative_prompt`, `model_meta` | `pan:renderRequestInformation` and `pan:renderRequestDate`, as the producer (copia) sent them |
| `images.vlm_caption` | the caption records (`pan:captionData`), with `pan:enrichmentModel` and `pan:producedDate` |
| `embeddings.joint_vec` | **already there:** `qwen3-vl-embedding-2b`, 2,048 numbers, made from the pixels *and* the captions plus the render request together, in one vector, with an HNSW index |
| `embeddings.img_vec`, `txt_vec` | not there (see 4.1) |
| `feedback_events` | **not there.** `pan:rating` (0 to 5) and `pan:isRejected` hold only the latest value, with no date and no history |
| `taste_clusters` | not there |

So the ingest half of the Gemini design is already built. What is missing is
the record of judgements over time, and the analysis.

## 3. The data Pan must start keeping: judgements

### 3.1 A judgement is an event, never an edit

Each swipe is a record of its own, appended and never changed or deleted.
That is the one rule everything later depends on. The probe weights by age,
the trend analysis compares windows of time, and a taste that moved can only
be seen if the old judgements are still there.

A judgement records (*proposed* names):

| Property | Value | Why it is needed |
|---|---|---|
| `a pan:Judgement` | the class | |
| `pan:id` | its own id, as every Pan record has | |
| `pan:relatedToId` | the picture judged | which picture |
| `pan:judgementOf` | the edge it is about: `<pan/Edge/punctum>` by default | so "good", "funny", "don't want" stay apart |
| `pan:judgement` | `"like"`, `"dislike"` or `"skip"`, a closed list | the label. A word list rather than +1/−1, so a reader of the graph can read it |
| `pan:author` | who judged: a user name, or name-on-substrate | a shared store holds several people's tastes; equivalent to `subtexture:author` |
| `pan:judgedDate` | `xsd:dateTime`, with the zone | Gemini's `rated_at`. The picture's own date is already on the picture |
| `pan:dwellMilliseconds` | `xsd:integer`, optional | how long the picture was on screen before the swipe; a free, unspoken signal |
| `pan:shownBecause` | `"boundary"`, `"confirm"`, `"explore"` or `"browse"`, optional | why Pan showed it (section 5.3); without it, the queue's own choices would bias every later analysis |

Where it is stored follows the rule for every Pan record: a file beside the
store (`judgement/YYYY/MM/DD/<id>.nq`, one file per day per person, appended)
and the same statements in the graph. The files are the source; the graph
can be rebuilt from them. A judgement is about a picture, not part of it, so
nothing is written into the picture's XMP. A picture moved to the trash takes
its judgements with it, and a restore brings them back.

### 3.2 An edge

`pan:Edge` (*proposed*): something a person judges pictures against.
- `pan:id`, for example `<pan/Edge/punctum>`.
- `subtexture:title` ("Punctum", "Funny").
- `pan:author`: whose edge it is.
- For a worded edge, later: its written definition, with versions. Not
  needed for Punctum, and not specified here.

One edge, `punctum`, exists in each store from the start, so the swipe view
works before anyone has made an edge.

### 3.3 What is already stored, and what is not done to it

`pan:rating` and `pan:isRejected` stay exactly as they are. They are a
person's current verdict, and the rest of the stack reads them.

Should existing ratings and rejects become the first judgements? They have
no date, so they cannot be placed in time. Section 8 lists that as a
question; nothing is converted without a yes.

### 3.4 What is derived, and where it lives

These are rebuilt from the judgements and the vectors, and could be thrown
away and recomputed at any time:

| Output | Where | Why there |
|---|---|---|
| The probe (the trained weights) | a file per edge per person: `punctum/<edge>/<author>/probe-<date>.bin`, plus a small record naming it, its date, and how many judgements it learned from | 2,048 weights is a file, not facts |
| A score for every picture | **not in the graph.** A side file of picture key and score, beside the probe | a score per picture per retrain is 233,000 statements every 10 swipes; the graph would be rewriting itself all day |
| Taste clusters | records: `pan:TasteCluster` (*proposed*) with its centroid as a `.npy` file, its velocity, its top prompt words, the edge, the person, `pan:producedDate` | few, small, and worth querying ("what is waxing for me") |

A score still has to be usable in a query, for example "the 9 nearest this
picture that I would like". That goes through the in-query search spec:
the score file is read by pand at query time, the way an HNSW index is,
rather than stored as facts.

## 4. The analysis (if Pan runs it)

Everything here can run inside pand, in Rust, with no separate service, no
Python, and no server to install. That keeps Pan installable on its own.

### 4.1 The vectors

Start with the joint vector Pan already has. It already carries pixels and
words together.

Gemini's design mixes a pixels-only vector and a words-only vector with a
weight (0.65 pixels), so words do not drown out light, grain and
composition. That is worth testing, and costs two more embedding passes
over each store (same model, one with no text, one with no image). Do it
only if the joint vector's probe measurably misses visual taste. This is
the first measurement in section 7.

### 4.2 The probe: who likes what

- **Start simple:** logistic regression on the 2,048 numbers, with weight
  decay. It is a few hundred lines of Rust, trains in milliseconds on a few
  thousand judgements, and scores the whole store in well under a second
  (233,000 × 2,048 multiply-adds, about 0.5 billion). A small two-layer
  network is the next step if the simple one is not good enough.
- **Weights by age:** each judgement counts
  `exp(−ln2 × age / half-life)`, with a 21-day half-life to start (setting
  per edge). Gemini's extra boost for judgements of freshly made pictures is
  a second, optional term, to try after the first works.
- **Like against dislike only.** Skips are kept, but are not taught as
  either.
- **Retrain** after every 10 judgements, in the background, never blocking
  the swipe.
- **One probe per edge per person.** Two people sharing a store never train
  each other's taste.

### 4.3 What to show next: the swipe queue

20 pictures at a time, each tagged with why it was chosen
(`pan:shownBecause`):
- **12, boundary:** unjudged pictures the probe is least sure about (score
  between 0.38 and 0.62). These sharpen the line fastest.
- **4, confirm:** unjudged pictures the probe is most sure the person will
  like. They keep the session rewarding, and check that the probe is right.
- **4, explore:** pictures far from everything judged so far, so taste is
  not boxed into what has already been seen.
- **No near-twins in one batch:** each pick is penalised by its closeness to
  pictures already picked (Gemini's γ = 0.4).

Until the probe has enough to go on (say 30 judgements), the whole batch is
explore.

### 4.4 Rising and fading kinds of picture

Taste has several peaks at once; one person can like dark empty
architecture *and* bright close-up flowers. So:
1. Cluster the liked pictures' vectors. Clustering is offline work, done once
   a day per person, not on every swipe.
2. For each cluster, compare its share of likes in the last week (7-day
   half-life) against its share over two months (60-day half-life).
3. Well above its long share means **waxing**; well below means **waning**
   (Gemini: ±25%).

The result is the `pan:TasteCluster` records, which are queryable, with
several of each cluster's pictures as examples.

### 4.5 What the rising clusters have in common

For each waxing cluster, the words and phrases in its pictures' render
requests and captions are compared against the disliked pictures', using
smoothed log-odds. That surfaces the words that set the cluster apart, rather
than the words every prompt has. This is stored on the cluster record.

**Where Pan stops:** steering the next generation batch belongs to the
generator (copia), not to Pan. Pan answers two questions for it:
- "What is rising for this person?" — the clusters and their words.
- "How would this person score a picture like this?" — the probe, run on a
  vector the generator sends.

Gemini's pre-render gate, scoring a prompt before it is rendered, needs a
words-only probe. It waits on the vector test in 4.1.

## 5. The routes (*proposed*)

Under the store, like every store route:

| Route | Does |
|---|---|
| `GET /pan/{org}/{store}/punctum/queue?edge=punctum&n=20` | the next pictures to judge, each with why and its current score |
| `POST /pan/{org}/{store}/judgements` | records one or more judgements; the author comes from the caller's token, and a body field may name the substrate |
| `GET /pan/{org}/{store}/punctum/taste?edge=punctum` | the person's clusters: waxing, steady, waning, with example pictures and words |
| `POST /pan/{org}/{store}/punctum/score` | scores given picture ids, or a vector the caller sends, for one person's edge |

The swipe view itself (left dislike, right like, down skip) belongs in
subtexture-ui.

## 6. What this spec deliberately does not do

- No SQLite or DuckDB beside the graph. Pan has one store per soul, and its
  files are the source.
- No separate Python service.
- No change to `pan:rating` or `pan:isRejected`.
- No scores written as facts.
- No steering of generation inside Pan.
- No conversion of existing ratings into judgements without a yes.

## 7. Order of work, and what to measure first

1. **Judgements alone:** the class, the file, the route, and a bare swipe
   view. From that day on, Pan is storing the data. It is worth doing even if
   nothing else is built, because taste over time cannot be recovered later.
2. **The probe and the queue** on the joint vector. Measure it on held-back
   judgements: how often it predicts the swipe, and how that changes with the
   number of judgements and with the half-life.
3. **The vector test (4.1):** joint vector against pixels-only and words-only,
   on the same judgements. Decide from the numbers.
4. **Clusters and words (4.4, 4.5),** once there are a few weeks of
   judgements to see a trend in.
5. **Scores as a search condition,** through the in-query search spec.

## 8. Decisions for goodlux

1. **Names:** `pan:Judgement`, `pan:judgementOf`, `pan:judgement` with
   like / dislike / skip, `pan:judgedDate`, `pan:dwellMilliseconds`,
   `pan:shownBecause`, `pan:Edge`, `pan:TasteCluster`, and `pan:author`.
   All of them go into `pan.ttl`.
2. **Old ratings and rejects:** leave them out of the judgements (the
   default), or turn each into one judgement dated when the conversion runs,
   marked as converted.
3. **Does Pan run the analysis, or only store the data?** Running it in pand
   (section 4) keeps it in one installable program. Storing only would leave
   the probe and clusters to another service.
4. **Dwell time:** store it, which means the swipe view must report it.
