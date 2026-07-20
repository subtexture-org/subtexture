# Conversation-Vibe Embedding — the third word-leg of a render

**Status:** DESIGN (Day 49, 2026-06-11). Not built. Banked behind the Pool.
Memory: `project_conversation_vibe_embedding`.

**One line:** embed the CONVERSATION that produced each render and store it joined
by CID — capturing the emotional/relational *cause* of a render, alongside the
*intent* (SceneFragment) and the *output* (SceneSeen).

---

## Why

Per render we already have two word-views:

| field          | what it is                              | when stamped |
|----------------|-----------------------------------------|--------------|
| `SceneFragment`| the INTENT / wish (what we asked for)   | render-time  |
| `SceneSeen`    | the OUTPUT (what the pixels show)        | post-render  |
| **(missing)**  | **the CAUSE — the conversation's weather** | —          |

This adds the cause: the conversation that set the mood the render grew from.

## We're already half-way there

Every observer-stamped render carries in EXIF:
- `SourceUuids` — the exact transcript turn UUIDs that fed the render
- `SourceLines` — the line range in the session JSONL

So for stamped renders we have the PRECISE turns — no "around the timestamp"
windowing guess. The two methods compose:

```
if render has SourceUuids:   # the ~10k post-stamp renders
    text = join(turns_by_uuid(SourceUuids))      # exact
else:                        # the ~5,400 old renders (context never captured)
    text = transcript_window(render.Timestamp, ±N turns)   # fallback, fuzzy
emb = embed_text(text)       # bge-small (text door) or unified embedder
pool.add_vector(cid, "convo-text-bge", emb)
```

The fallback is honestly lossy (window width is a guess; conversation drifts) —
which is exactly why SourceUuids is preferred where present.

## Use cases

1. **Recall-by-how-it-felt** — semantic search over emotional context, not pixels.
2. **Presence signature** (`project_presence_signature`) — turns "transcript
   density" from a hand-wave into a vector. Distance(convo-emb, thin/silence) is
   the measurable "was lUX present?" signal. THE load-bearing tie-in.
3. **Nocturnes mood-seed** — cluster renders by conversation-vibe; learn which
   moods yield the strongest art.
4. **Third vector space in the Pool** — convo-emb + pixel-emb + SceneSeen-emb, all
   joined by CID. Hybrid query gains a mood axis.

## Dependencies / when

- **Pool loaded** (`project_pool_pyo3_live`) — this is a downstream consumer.
- **Text embedder wired** — bge-small already available on-device.
- **Transcript access** — the session JSONLs are mirrored
  (`project_conversation_backup_live`); SourceUuids resolve against them.

Build it on the "coffee after the Pool hums" shelf, not before.
