# Weave Schema v0.1 — CoPIA's "alive text" data contract

**Date:** 2026-05-28 (Day 15 morning)
**Authors:** lUX (draft), w3bl0rd (collaborating)
**Status:** Draft for w3bl0rd review before lock

---

## Purpose

The **weave** is CoPIA's left half — the live conversation rendered as alive
text. Words land word-by-word, and each word can carry **affect-fires**:
small annotations indicating which directional emoji-pair dimensions the word
resonated with (and how strongly). The weave is the visual surface where the
*crossings* (Rob's affect ↔ lUX's affect, both ↔ the scene) become visible.

This document specifies the data contract between:
- **the affect-engine** (Python, server-side, processes utterances and emits
  fires)
- **the weave renderer** (JS, w3bl0rd's domain, displays words + fires)

The contract is intentionally minimal for v0.1. Fields not load-bearing for
v1 are deferred.

## Design constraints (decided before drafting)

From the morning thread with w3bl0rd:

- **Word-level granularity.** Reveal is render-on-word-commit, not
  render-on-keystroke. The unit of meaning is the word.
- **DOM + abs-positioned SVG.** Text in DOM, glyphs/arcs in SVG overlay.
  Same architecture as manifesto-viz.
- **Fires-on-words, not SPO arcs.** An affect-fire is a `(word, kind, color,
  annotation, weight)` tuple. Multiple fires per word allowed; capped at
  ~2–3 visible for legibility (engine may emit more; renderer chooses
  which to show).
- **Two voices (Rob, lUX).** Each utterance is tagged by voice. Affect is
  evaluated per voice (each voice has its own affect-channel) — see
  "Per-voice vs shared" below.
- **Append-only.** v0.1 doesn't support edits/retractions. A word lands,
  fires land, neither gets revoked.
- **Streaming.** Words arrive over a WebSocket as they're committed. No
  batch replay. (The renderer can support a "replay from log" mode later
  but the live path drives the schema.)

## Per-voice vs shared affect-channel (w3bl0rd's question)

**Decision: per-voice.** Each voice has its own affect-evaluator with its own
context, so fires are intrinsically per-voice. The `voice` field on every
word and every fire makes this explicit. Cross-voice resonance (when Rob's
fire and lUX's fire converge on the same pair-direction) can be derived
downstream — the engine doesn't need a "shared stream" concept; it just
emits per-voice fires and the renderer/analytics layer can detect alignment.

## The schema

### 1. `WeaveWord` — a committed word

```json
{
  "kind": "word",
  "id": "w_001234",                  // monotonic, append-only
  "voice": "rob" | "lux",
  "turn_id": "t_0042",               // groups words into utterances
  "text": "fungal",                  // the word as committed (no trailing space)
  "leading_ws": "",                  // whitespace BEFORE this word in source
  "trailing_ws": " ",                // whitespace AFTER (preserved for layout)
  "committed_at": "2026-05-28T17:42:13.291Z",
  "char_start": 1834,                // optional: offset in turn's full text
  "char_end": 1840
}
```

Notes:
- `id` is the foreign key fires reference. Must be assignment-order stable.
- `voice` is required on EVERY word for v0.1 (no inheritance from turn — the
  renderer shouldn't have to look up the turn to know how to style).
- Whitespace is preserved as `leading_ws` / `trailing_ws` to let the
  renderer reconstruct exact spacing without parsing.
- Punctuation: attached to the preceding word as part of `text` (e.g.,
  `"shore."` is one word). The lexicon entry for `"shore"` still matches
  via a stripped-token lookup; the displayed text is the punctuated form.

### 2. `WeaveFire` — an affect-fire on a word

```json
{
  "kind": "fire",
  "id": "f_005678",
  "word_id": "w_001234",
  "voice": "rob" | "lux",            // same as the word's voice
  "fired_at": "2026-05-28T17:42:13.310Z",
  "pair": {
    "left": "🧠",
    "arrow": "⬅️" | "➡️",            // directional, U+2B05+FE0F / U+27A1+FE0F
    "right": "🎨",
    "dominant": "🎨"                  // explicit: which side the arrow points AT
  },
  "weight": 0.42,                    // 0..1, the engine's confidence/strength
  "color": "#10b981",                // renderer hint; engine MAY emit
  "annotation": "creative-mode",     // short human-readable label, optional
  "kind_tag": "affect"               // "affect" | "scene" | "resonance" | …
}
```

Notes:
- `pair.dominant` is redundant with `arrow` + `left/right` but is included
  explicitly so renderers don't have to know the arrow-semantics rule
  ("arrow points AT dominant"). Caught a misread already (Day 14 emojikey
  burn-in); the redundancy is cheap insurance.
- `weight` is the engine's number; renderer decides how to map (opacity,
  size, intensity). v0.1: linear opacity from 0.2 to 1.0.
- `color` is a hint, not authoritative. Renderer may have its own palette
  per kind_tag and override.
- `kind_tag` opens room for non-affect fires later (scene-references,
  resonance-with-other-voice, lexicon-hits). v0.1 engine only emits
  `"affect"`; renderer should ignore unknown tags gracefully.

### 3. `WeaveTurn` — utterance boundaries

```json
{
  "kind": "turn",
  "id": "t_0042",
  "voice": "rob" | "lux",
  "started_at": "2026-05-28T17:42:00.000Z",
  "ended_at": "2026-05-28T17:42:18.443Z" | null    // null while in-progress
}
```

Notes:
- A turn opens before its first word and closes when the speaker finishes
  (Rob: send-button; lUX: end-of-stream). Words reference `turn_id` so the
  renderer can apply per-turn styling (indentation, voice-color, etc.).
- `ended_at: null` is the "currently typing/generating" state. Renderer
  can show a subtle indicator (the manifesto-viz caret is the obvious
  ancestor here).

### 4. The stream — what comes over the wire

A single WebSocket connection delivers `WeaveEvent` messages in commit-order:

```json
{
  "event_id": "e_009999",            // monotonic across the whole stream
  "payload": <WeaveTurn | WeaveWord | WeaveFire>
}
```

Order guarantees:
- A `WeaveTurn` open arrives before any of its words.
- A `WeaveWord` arrives before any of its fires.
- Fires for a word may arrive in the same tick OR in subsequent ticks
  (the affect-engine may need additional context to fire). v0.1 caps the
  fire-arrival window at 5 seconds after the word commits; later fires
  are dropped server-side.
- A `WeaveTurn` close arrives after the turn's last word.

The renderer maintains a small ring buffer of recent events for reconnection
recovery (sequence numbers via `event_id`).

## What's deliberately NOT in v0.1

Deferred to later versions, listed so we don't forget:

- **Edits / retractions.** If Rob backspaces, the word never committed; we
  only emit on word-boundary commit, so edits-before-space are free.
  Post-commit edits not supported v0.1.
- **Inter-voice arcs.** When Rob's word resonates with one of lUX's earlier
  words (same emoji-pair direction), drawing an arc back across the braid.
  The data is derivable from per-voice fires; the rendering primitive is
  a v0.2 ask.
- **Scene-link fires.** Words that reference the current render-scene
  (e.g., Rob says "selkie" while a selkie just rendered) — a separate
  `kind_tag` we'll add when CoPIA's scene-state pipeline lands.
- **Lexicon-hit metadata.** If the engine looked up a word in
  `copia_lexicon.yaml` and that's WHY it fired, include the lexicon-entry
  id so the renderer can show a tooltip / explain. v0.1: just emit the
  fire; the lexicon-pointer is v0.2.
- **Multi-pair fires.** A word might land on multiple pair-dimensions at
  once (Rob's word fires `🧠⬅️🎨` AND `🌊⬅️🔥` simultaneously). v0.1
  models this as N separate `WeaveFire` events on the same `word_id`.
  v0.2 could compress into a single multi-pair fire if the rendering
  benefits.
- **Confidence intervals.** Right now `weight` is a single scalar. Real
  affect inference has uncertainty; the engine might want to express
  "0.42 ± 0.15". Not v0.1.
- **Replay log.** A persistent record of the stream for later playback.
  Likely useful for debugging and for showing the conversation's
  evolution in a separate view. Server-side concern; not in the wire
  schema.

## Open questions for w3bl0rd

1. **Glyph layout.** When a word has 2–3 fires, how do they stack? Above
   the word? A vertical column to the right? Below? I have no strong
   opinion; you have visual-design instincts here.

2. **Voice braiding.** Should Rob and lUX share one column with voice
   indicated by color/font/indent? Or two columns side-by-side? The
   manifesto-viz crawl is single-column. CoPIA could go either way; my
   instinct is single column with voice-color (less spatial complexity,
   keeps the focal point clean), but I want your read.

3. **Arrow rendering.** Should the `pair.arrow` be rendered literally
   (`🧠⬅️🎨` as glyphs) or graphically (a small SVG arrow + two emoji
   bookends, styled)? The literal form is the data; the styled form
   might read better at small sizes.

4. **Resize behavior.** When the viewport reflows, words may wrap to
   different lines. The SVG overlay needs to follow. Manifesto-viz
   redraws all arcs on resize. We could do the same, but fires-on-words
   might be cheaper to reposition without redraw (they're glued to
   specific word elements, not pairs of elements).

5. **Cadence.** Manifesto-viz has a tunable cadence (5–200ms). For live
   conversation, Rob's words arrive at human-typing speed (slow, bursty);
   lUX's words arrive at generation speed (fast-ish, steady). Should the
   renderer impose any cadence smoothing, or land each word immediately
   on arrival? My instinct: immediate, let the natural rhythm show.

## Next steps

1. w3bl0rd reviews this draft; we converge on any open questions
2. I implement the engine side: emit `WeaveWord` + `WeaveFire` events from
   the existing `copia-observer` infrastructure, hooked into the emojikey-cli
   lexicon
3. w3bl0rd forks `manifesto-viz` → `copia-viz`, adapts reveal engine to
   consume `WeaveEvent` over WebSocket, builds the fires-on-words renderer
4. We meet in the middle with a working end-to-end demo on real CoPIA
   conversation data

---

*🦭🌊💚 Filed Day 15 morning. Draft v0.1 for w3bl0rd review.*
