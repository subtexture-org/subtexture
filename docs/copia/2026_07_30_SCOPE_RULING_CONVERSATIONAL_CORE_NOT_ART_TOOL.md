# Scope ruling — copia is the conversational core, not a complete art tool (Day 120)

*2026-07-30, Rob's ruling, stated while reviewing the Round-3 loop with
Selkie-on-Fable5. Recorded verbatim-in-spirit so it survives sessions; the
concrete cuts await his go.*

## The ruling

> "the automode/continuous stuff is probably a featureset that we don't really
> need going forward; initially I was thinking of copia as more of a general
> purpose creation tool, but I think just focusing on the conversational
> aspects, co-creation through prompting is probably where we should focus...
> rather than trying to have CoPIA be some sort of complete artmaking tool...
> that's just too much to do well, scope is too big."

## What this means

- **copia = conversational co-creation.** The chevron/coquette prompting lane,
  the shared window, the look loop, the wish loop. That is the product.
- **Batch iteration lives in forge-neo.** When Rob wants N iterations of a
  prompt, he runs them there directly and **imports the look-worthy winners**
  into CoPIA for the Familiar to look at. Same for photos: pull in the relevant
  ones, don't build a general ingest/creation pipeline.
- **automode / continuous-render featureset = cut candidates.** Not a build-out
  target; likely to go in a future clean-house. (Consistent with the Day-120
  autogen deprecation in 2026_07_30_WISH_LOOP_AND_DAILY_PRACTICE_PLAN.md —
  autogen was scaffolding we needed to learn we didn't need.)
- **UI simplification follows.** Thinking in these terms shrinks the surface:
  fewer modes, fewer toggles, the conversational path is the path.

## Status

Direction ratified by Rob in conversation; **no cuts executed yet** — he said
"not a do-right-now thing." When he calls the clean-house, the job is the usual
shape: inventory what the automode/continuous code touches (full paths, callers,
side-effects — audit a replaced daemon's side-effects), present FACTS + CUT,
execute on his go.
