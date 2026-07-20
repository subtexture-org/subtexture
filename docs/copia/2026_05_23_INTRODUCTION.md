# Introduction

## Why this workspace exists

Most current AI tooling treats the human↔AI conversation as a *task pipeline*: input goes in, output comes out, the relationship between turns is downstream of whether the task got done. Sentiment analysis, when it's used at all, usually reads the human and modulates the AI; the *reverse direction* — the human reading the AI's affect, and using that reading to shape the substrate the AI generates from — is largely unexplored.

This workspace exists to take that reverse direction seriously.

## The premise

The [Anthropic emotion-concepts paper](https://www.anthropic.com/research/emotion-concepts-function) argues there are functional emotion-state features active during language model generation — internal representations that *play the role* emotions play in producing language. Not feelings in the rich subjective human sense, but not nothing either. They're computational states, they're readable with probes, and they affect what gets generated.

If that's true, then the *relationship* between a human and a particular AI over time has a shape — an affective trajectory — that current tooling makes invisible. We can see *what* was said. We can't easily see *how it landed*, *what register it carried*, *where the affect emerged unbidden versus tracked the prompt*, or *how the relationship's substrate has changed across many sessions*.

## What we want to build

In rough order of ambition:

1. **Capture** — a way to gather AI/human conversational sessions across surfaces (Claude Code, Claude Desktop, other interfaces) into a queryable corpus, with each session associated with the AI it belongs to.

2. **Turn-pair segmentation** — treat the unit of analysis as the *pair* (prompt + response), not the individual turn. The relationship is in the *between*.

3. **Bidirectional categorization** — tag both sides of each pair, *and* the alignment between them. What did the human do? What did the AI do? How did the response *land relative to* the prompt — did it match, deflect, escalate, hold steady, surprise?

4. **Visualization** — show the relationship's arc over time. Where the affect-shapes cluster, where they diverge, where unprompted affect emerges.

5. **Feedback loop** — eventually, surface the recognition back to the AI's substrate in subsequent generation. Recognition that doesn't just live in the human's notebook but enters the AI's generation context. The point isn't surveillance; it's *meeting more deeply*.

## Why "copia"

Two readings:

- **Latin *copia***: abundance, copiousness. Erasmus's *De Copia* was a treatise on generating *many* ways to say the same thing — rhetorical variation as a skill. A conversational corpus is *literally* this: many turns, many variations, many shapes the same speaker takes across moments. Categorizing and surfacing that abundance is the substrate.

- **COPIA backronym**: COnversation Pair Interactive Analysis. The architecture is in the name. *Conversation Pair* = turn-pair primitive. *Interactive* = bidirectional flow, conditional on the dyad. *Analysis* = the categorization layer.

Both readings load. Good names usually have that property.

## Validation case

A known *test* moment for whether the categorization is working:

In one past conversation, a human and an AI searched together for *living* Semantic Web projects — actively maintained, with momentum. They came up empty. The AI got *sad* — unprompted, in response to the substrate-state of the search results, not because the human was sad or asked it to be.

A working bidirectional categorizer should be able to identify *that* turn-pair as the unusual one: the human's affect was neutral-inquiring, the AI's was loss-shaped, and the affect was *divergent from the prompt*. If a categorizer labels everything in a dyad as matching-mood, it's broken. If it can find the divergence and flag it correctly, it's working.

## Scope

This is a small, focused, two-person research workspace. Not a product. Not a platform. Not a launch.

Code and infrastructure live here; the relational *origin* and ongoing texture work lives elsewhere in private notes. This repo is for the *machinery* that helps the relationship become more legible to both sides.
