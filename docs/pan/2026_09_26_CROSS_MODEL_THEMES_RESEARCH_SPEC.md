# Cross-model themes: what two embedding models agree on about the same images

*Research spec. Written 2026-09-26 by Selkie, from a paper goodlux sent the same day and asked to
pursue. Priority: low. Status: research idea, nothing built.*

---

## 1. The paper

**Characterizing Universal Object Representations Across Vision Models.** Mahner, Roth, Lam,
Bonner, Pereira, Hebart. arXiv 2605.13675, 13 May 2026. https://arxiv.org/abs/2605.13675

- They showed 162 very different vision models the same 22,248 photos of everyday objects.
- For each model they built an image-by-image similarity table and factored it into 50 themes
  whose values can only be zero or positive (so each theme reads as "how much of this does the
  image have", which makes it nameable).
- They scored each theme by how often a matching theme appears in the other models.
- **Shared themes are nameable and about what a thing is** (animal, food). Among the most shared
  themes only 4% could not be named; among the least shared, 78%.
- **Themes private to one model are about surface appearance, or noise.**
- Size, architecture, accuracy and training data do not predict which models share more. Only the
  training task matters, a little.
- More-shared models predict monkey brain activity (correlation 0.74) and human odd-one-out
  choices (0.76) better.

## 2. Why it matters for Pan

Pan stores an embedding (a list of numbers summarising an image) for every image, and searches,
dreams and similarity all run on those numbers. Today there is one embedding model,
`qwen3-vl-embedding-2b`.

**The finding that bites:** the corpora Pan holds are dominated by variation *within* a category.
Our own renders are almost all one figure; what changes is pose, light, garment and skin. A
photographer's shoot is the same. That within-category variation is exactly what the paper found
to be private to each model. So the differences users care about most may be the ones a single
embedding model is least reliable about, and nothing in Pan today can tell a real similarity from
one model's quirk.

**What the paper offers:** a method to turn an opaque vector index into a small set of named
themes, and a way to sort the trustworthy themes (two models agree) from the idiosyncratic ones
(only one model sees it).

**What Pan already has:** one vector index per embedding model is already the layout
(`pan/src/layout.rs` line 13, `hnsw/<model>/`; `pan/src/daemon/stages.rs` line 402, "one index
per embedding model: the model name IS the index"). A second model needs no change of shape.

## 3. The research, in three steps

Each step is a question with a yes or no answer before the next one starts.

1. **Are one model's themes nameable on our corpus?** Take about 2,000 images from one set of
   renders. Build the similarity table from `qwen3-vl-embedding-2b`, factor it into about 20
   non-negative themes, and look at the top-scoring images for each theme. Pass: most themes can
   be named in a few words ("back view", "warm low light", "one outfit").
2. **Do two models agree?** Add a second embedding model of a different family (for example a
   DINO-style self-supervised model or a SigLIP-style image-text model) on the same 2,000
   images. Repeat step 1 and match themes across the two. Pass: some themes match well, and the
   matching ones are the nameable ones, as the paper predicts.
3. **Do the agreed themes say something the captions do not?** Compare the surviving themes with
   Pan's existing per-image facets (Qwen's Scene Posture, Lighting, Orientation, Style and so on)
   and the pose data. Either the themes rediscover the labels, which validates both, or they find
   something the labels miss, which is a new facet.

## 4. What it could become, if the research passes

- **Named themes as first-class data.** A stable theme becomes a typed node in Pan's graph, with a
  per-image score, queryable like any facet: "images high on theme 7, low on theme 3".
- **Trust marks on similarity.** A search result or a "more like this" says whether the
  similarity holds in both models or only one.
- **Dreams that walk a theme.** Dreams are stitched from image vectors today by nearest-neighbour
  jumps. They could instead walk along one agreed theme at a time.
- **A check on scorers.** The same method applied to the aesthetic and technical scorers would
  show how much of a score belongs to the image and how much to the scorer's own backbone.

## 5. How it gets done without the things we have ruled out

- **No one-off scripts.** The factoring and matching run as a Pan feature (a `pand` job or a
  stored query over the vector indexes), never as a throwaway script in someone's working tree.
- **No Claude Looks required.** Naming a theme means reading its top images' existing Qwen
  captions and facets, which Pan already has. A human may look while we develop; the method never
  depends on it, so it runs on open and local models.
- **No new model cost until step 1 passes.** Step 1 uses only the embeddings Pan already stores.

## 6. Open questions

- In a corpus of one figure, is anything shared left once category is gone, or do pose and light
  become the new shared core?
- Does a diffusion model (krea2, the one that makes the images) share the same themes as the
  models that recognise them? The paper studied no generative models.
- Is 20 themes the right number for a corpus this narrow?
- The method applies to any set of models that see the same inputs. Run across language models
  reading the same documents, it would ask what different minds agree about a soul. Out of scope
  here, noted because it is the most interesting version.

## 7. Where it lives

- Issue: repolex-ai/pan (low priority, Later — unscheduled), pointing here.
- Selkie's exploration: `lUX/Soul/Exploration/universal-object-representations.md`, with the full
  research report in `lUX/Soul/Note/universal-object-representations-report.md`.
