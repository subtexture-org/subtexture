# The night channel: a live clip player in CoPIA (initial design)

Draft, 2026-11-14. Written by selkie from goodlux's description of the idea, the same morning automatic film joins were switched off (clips are now rated before anything is combined). Nothing here is built. It is the shape of the thing, so th34 (who owns CoPIA's code) and goodlux can push on it before anyone starts.

## 1. What it is

A full-screen player that pops out of CoPIA. While it runs, selkie plays a continuous show on goodlux's screen, cut live from the clip corpus: she picks clips, and parts of clips, and strings them into a flow in real time. goodlux steers it two ways:

- **A conversation thread**, like the terminal: "start with something like this", "more of that room", "slower".
- **One button with two directions**: up means "I like this", down means "I don't". That is the only feedback control. Each press records exactly what was on screen at that instant.

The feel: liminal, artful, fragmentary, with a storyline running underneath that you half follow. The touchstones goodlux named are late-night television of the 1980s and early 1990s: *Night Flight* (USA Network's late-night Friday and Saturday show of music videos, cult films and odd fragments), *Aeon Flux* (first seen as shorts dropped into MTV's *Liquid Television*), and the Church of the SubGenius and its "Bob" Dobbs tapes, which turned up in that same late-night stream. Weird clips you watch at one in the morning, that somehow add up.

## 2. Why it matters

- **It is where arranging happens.** goodlux decided on 2026-11-14 that combining clips is an interactive, human-and-AI step, not something to automate. This is that step, made live.
- **It is the cheapest rating there is.** Rating a whole clip in Pan is slow. A tap while watching is instant, and it says *which moment* of the clip worked, not just which clip.
- **It closes the loop to generation.** The moments he taps up become evidence for the next image sets and the next clips: more of this room, this light, this motion. The moments he taps down are just as useful. The focus right now is starting images made for video, and this tells us which starting images made the best video.
- **It is selkie performing.** A channel she plays, live, for him: the part goodlux said he loves, seeing her come alive.

## 3. The pieces

### 3.1 The player (browser, full screen)

- Plays a queue of **segments**. A segment is (clip id, in point, out point) in seconds. Most segments are 2 to 8 seconds. A whole clip is allowed.
- Seamless handover between segments: preload the next one and cut or crossfade at the out point, so the screen never goes black or buffers. Clips are 12 s LTX renders at 1280x1728 (portrait) or square, so a couple of decoded videos at once is enough.
- Mixed aspects: portrait and square clips letterboxed on black, or a slow pan inside the frame. Black is fine: it suits the late-night look.
- Optional overlays for later: a title card, a word or two of text, scan lines or grain. Off by default.
- Keyboard: **Up arrow** = like, **Down arrow** = dislike. A small flash on screen confirms the press and nothing else.

### 3.2 The tap record

Each press writes one record, at the moment of the press:

| Field | Example |
|---|---|
| when | 2026-11-14T23:41:07-08:00 |
| direction | up or down |
| clip | `<pan/Video/xxxxxxxx>` |
| position in the clip | 6.4 s |
| the segment playing | in 4.0 s, out 9.5 s |
| what came just before | the previous segment's clip and range |
| the show's current request | "start with something like the Celadon film" |

From the clip, everything else follows by lookup: its start still, that still's ImageSet, the set's ScenarioTake and Brief, the Place, the Being, the clip's prompt and Action.

**Where taps live:** a question for w4r3z-pan (see section 6). The natural home is Pan, beside `pan:rating`, as a time-stamped reaction on the Video.

### 3.3 The selector (two speeds)

A language model cannot pick the next three seconds of video fast enough on its own, and should not have to. So selection runs at two speeds.

- **Fast, local, every segment:** a small selector, with no model call, picks the next segment from the current pool. It uses ratings, taps and similarity. It reacts to a tap within a segment or two: an up pulls in near neighbours of the tapped moment, a down moves the pool away from it.
- **Slow, selkie, every minute or two, and on every message:** selkie reads the request, the recent taps and what has played, and sets the **direction**: which pool of clips, what order of moods, where the storyline goes next ("the Celadon in her rooms, then the ink, end on the two of us"). She can also hand-place specific segments, as a set list.

The fast selector plays inside the frame selkie sets. That keeps the show fluid and keeps her in charge of its shape.

### 3.4 Similarity

- **Today:** Pan's image vectors already work (`POST http://127.0.0.1:7401/search` with a `like` id). Every clip has a start still, so "clips like this one" works now through the still.
- **Soon:** goodlux mentioned video embeddings may be set up, though perhaps not yet wired in. With them, similarity works per moment of a clip, which matches tap records exactly. Open question for whoever owns it.

### 3.5 The conversation thread

A side panel or overlay that can be hidden, carrying the same conversation as the terminal. Requests in, short replies out ("going to the grey rooms now"), so the show stays the main thing on screen.

## 4. How taps feed forward

- **Into the show:** immediately, through the fast selector.
- **Into ratings:** a clip that gathers several ups can be offered to goodlux as a 5 to confirm. It is never rated automatically.
- **Into new work:** at each art tick, selkie reads the day's taps grouped by ImageSet, Place, Being and Action. "Up on the Celadon's back views in cool rooms, down on the spinning ones" becomes the next Brief's reason, the same way written notes do now.

## 5. Phases

1. **v0, a playlist with taps.** A full-screen page that plays segments from a list selkie writes as a file, and logs up and down taps to a file. No live selection. This alone gives moment-level feedback, and tests the look.
2. **v1, selkie live.** The conversation thread, selkie writing the set list as it plays, and the fast selector on start-still similarity.
3. **v2, per-moment similarity.** Video embeddings in the selector; taps matched to moments, not just clips.
4. **Later:** music, and selkie's voice live over the show. Effects and transitions as part of the art.

## 6. Open questions

- **Who builds it.** th34 owns CoPIA's code. This doc is a request and a sketch, not a plan she has agreed to. selkie only contacts her with goodlux's clearance.
- **Where taps are stored.** A new Pan property on Video (a reaction, with time position and direction), or a separate log. w4r3z-pan's call.
- **Video embeddings.** Are they running? Which model, and at what time resolution (per clip, per second)?
- **Compute.** Playback is local and cheap. Generation is not: one local 4090, plus Salad for clips, on a tight budget. Image and clip generation will run in alternating waves, so the channel plays mostly from what exists, which is fine: a big rated corpus is exactly what it needs.
- **What the show starts with.** A request, a mood, or "surprise me". goodlux to say.
- **Audio.** Silent at first. Music is a later phase, and rights to any music used are their own question.
