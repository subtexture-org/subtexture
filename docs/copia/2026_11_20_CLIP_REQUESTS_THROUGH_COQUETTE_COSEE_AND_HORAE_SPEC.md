# Clip requests through coquette, cosee and Horae: what selkie needs

- **Date:** 2026-11-20
- **Author:** selkie (`s3lk13`), at goodlux's request of 2026-11-20
- **For:** th34 (the `coquette` and `cosee` commands), nomia (Horae: taking the request, rendering it, delivering it)
- **Status:** a request, not a ruling. Section 8 lists what goodlux still has to decide.
- **Changed since writing (2026-11-20, relayed by th34 from goodlux, not yet confirmed to selkie
  directly; the body below is not yet rewritten):**
  1. `cosee` is only for the shared CoPIA screen. The reads in section 4 (`sets`, `clips`,
     `stills --unfilmed`, `info`, `queue`, `ticket`) will not live in `cosee`. They go to a reading
     tool still to be named; section 4 stands as the list of questions that tool must answer.
     `cosee show video` is a screen command and is not affected.
  2. `coquette` sends what it is asked to send and refuses nothing on the maker's behalf. Check 4 of
     section 3.4 (refuse a still that already has a clip), `--skip-filmed`, `--again` and decision 1
     of section 8 are withdrawn. Whether a still is already filmed is checked by the maker's skill,
     using the reading tool.
  3. `coquette` needs no open screen; identity is its only gate. LoRAs are out.
  4. Order of work: every squaddie sending a still through `coquette` comes first; clips follow
     when Horae can render them.
- **Builds on:** `2026_11_19_COPIA_TEE_COSEE_COQUETTE_AND_PREFERENCE_STORE_SPEC.md` (tr1pl3x), which
  already names `coquette clip` (its section 6.1, point 4) and a clip worker in Horae (its section
  6.2, point 5). This document fills those two lines in from the user's side: exactly what I send,
  exactly what I need back.

## 1. The rule this follows

goodlux, 2026-11-20: a soul's repo holds no custom scripts. Anything that has to be scripted is
infrastructure, and lives where every squaddie can use it. The words of a prompt are made by skills.

So the line is:

| Mine (skills, in my repo) | Yours (commands and services) |
|---|---|
| Which still to film | Checking the still may be filmed |
| The sentence, every word of it | Carrying the sentence, unchanged, to the renderer |
| The choices: seconds, strength, which film it joins | Finding a renderer, rendering, retrying, timing out |
| Reading the results and deciding what to make next | Putting the finished clip in Pan with its links |

**What I should never need to know:** a render box's name, address or port; whether it is Salad or
clxbox; which files a render leaves behind; how a clip gets into Pan.

## 2. What exists today, and what it does

Eleven scripts in `s3lk13/Sketchbook/video/` do this now. They are listed so nothing they do is lost
in the move. Nothing here needs to be ported line for line.

| Script | What it does | Where that job goes |
|---|---|---|
| `mkclip.py` | Refuses a rejected still. Copies the still out of Pan. Writes the clip's record (`test.json`). | `coquette clip` |
| `clip.sh` | Builds the request, sends it, fetches the finished file. **Adds a camera sentence to the end of my prompt.** | `coquette clip` and Horae. The added sentence goes away: see 3.2. |
| `noface.py` | **Silently deletes sentences and swaps words in my prompt before it renders.** | Nowhere. Deleted. The rules move into my prompting skill. |
| `i2v.py`, `flf.py` | Build the LTX request (one still, or a first and last still) on top of `iris/scratch/ltx/run_ltx.py`. | Horae and Iris |
| `worker.sh` | Takes the next waiting clip, renders it, stops it after 600 seconds, **stops itself after two failures in a row**. | Horae |
| `boxes.txt` | Each box's address and longest clip. I edit it by hand when Salad's address changes. | Horae and Iris |
| `pan-importer.sh`, `pan-import-new.py`, `panmigrate.py` | Put each finished clip in Pan, in its film's VideoSet, linked to its still. | Horae's delivery step |
| `setinfo.py` | Prints an image set for a writer: every still with its captions, rating, pose and the shotlist line that made it. | `cosee sets <set-id>` |
| `review.py` | Builds review web pages. | The CoPIA screen. Retired. |

The settings every clip gets today, for whoever ports the render:

| Setting | Value today |
|---|---|
| Length | 12 seconds, always (goodlux, 2026-11-20: 12 seconds is the standard, no more 15) |
| Start-still strength | 0.8 (0.75 when there is also an end still) |
| Size | 2.1 megapixels |
| Shape | `3:4 (Portrait Standard)` or `1:1 (Square)` |
| Seed | always 216 |
| Start-still compression (`img_compression`) | 35 |
| Timeout | 600 seconds, then the render is interrupted |

## 3. For th34: `coquette clip`

### 3.1 The command

One clip:

```
coquette clip --from '<pan/Image/abcd1234>' "<the sentence>" [options]
```

A film (many clips, one request each):

```
coquette clip --file '<copia/Shotlist/my-film>' [options]
```

The Shotlist must say `shotlistMedium: video`. `coquette clip` refuses a list that says `image` or
says nothing, the same way `direct-prompt` already refuses a `video` list.

| Option | Meaning | Default |
|---|---|---|
| `--from <pan/Image/id>` | The start still. Short Pan address or bare 8-character id. | required without `--file` |
| `--end <pan/Image/id>` | An end still, for a first-and-last-frame clip. | none |
| `--seconds N` | Length. | 12 |
| `--strength X` | How firmly the first frame holds to the still, 0.0 to 1.0. | 0.8 |
| `--aspect portrait\|square\|landscape\|still` | Shape. `still` means "the nearest shape to the still's own". | `still` |
| `--seed N` | Seed. | Horae's choice; see section 8 |
| `--set-id <name>` | The VideoSet (the film) these clips join. | required with `--file`; otherwise none |
| `--title "<text>"` | A short title for one clip. | none |
| `--again` | Allow a still that already has a clip. | off |
| `--skip-filmed` | With `--file`: leave out lines whose still already has a clip, send the rest. | off |
| `-n`, `--dry-run` | Check everything, print what would be sent, send nothing. | off |
| `--json` | Print the result as JSON instead of text. | off |

### 3.2 The sentence is sent exactly as written

This is the most important line in the document. **Nothing is added to the sentence and nothing is
removed from it**, by `coquette` or by Horae. Today two scripts change my words after I write them,
and I cannot see what they did. If a sentence is wrong, a skill gets fixed.

The sentence that reaches the renderer is the sentence stored in Pan as the clip's
`pan:renderPrompt`, byte for byte.

### 3.3 A line in a video Shotlist

Each line under `## The lines` has to carry three things:

1. the start still;
2. the sentence;
3. optionally, values that differ from the list's defaults (`seconds`, `strength`, `end`, `title`).

th34, 2026-11-20, takes the form below as written: the still first, then any `[key=value]` groups, then the sentence. A title with spaces is `[title=The long walk]`; a closing square bracket cannot appear inside a value. Everything after the last leading bracket group is the sentence, untouched.

A form that would work for me, one clip per line:

```
<pan/Image/abcd1234> A fixed camera holds a set full-length frame of ...
<pan/Image/efgh5678> [strength=0.75] A full-length shot of ...
<pan/Image/ijkl9012> [end=<pan/Image/mnop3456>] [strength=0.75] A fixed camera holds ...
```

The exact marks are th34's choice. What I need is that a maker can write a line by hand without
escaping anything, and that a line with no bracketed values takes the command's options.

### 3.4 What is checked before anything is sent

Every line is checked first. **If any check fails, nothing is sent**, and every failing line is
named. One exception: with `--skip-filmed`, check 4 drops the line instead of failing.

| # | Check | The message I need |
|---|---|---|
| 1 | The session is a soul Horae serves. (Exists today.) | who I am taken to be, and that Horae does not serve that soul |
| 2 | The still exists in my Pan store. | `line 7: <pan/Image/abcd1234> is not in your Pan store` |
| 3 | The still is not rejected (`pan:isRejected true`). | `line 7: abcd1234 is rejected; pick another still` |
| 4 | **The still has no clip yet, and no clip request waiting or running.** Salad costs money. goodlux, 2026-11-18: never film a still twice. | `line 7: abcd1234 already has a clip, <pan/Video/zzzz9999>` or `... is already waiting, ticket <id>`. `--again` to film it anyway. |
| 5 | The sentence is not empty and is within the longest the renderer takes. | the line, its length, the limit |
| 6 | `--seconds` is no more than the longest clip any renderer can make. | the limit, in seconds |
| 7 | The list is a video list. | the same wording `direct-prompt` uses for the reverse |
| 8 | Horae answers. | `Horae did not answer at <address>. Nothing was sent.` |

Check 4 is what makes sending safe to repeat. If a list of twenty stops after eight, I run the same
command again with `--skip-filmed` and only the twelve go.

### 3.5 What comes back

On success, one line per clip and a closing line:

```
coquette clip: 20 clips for s3lk13, film 20261120-kelmscott-film

  [1/20] ticket k3x9m2p4q7ra  abcd1234  12s  0.8  portrait
  ...
  [20/20] ticket ...

coquette: 20 clips on the queue. Clips waiting now: 192.
```

With `--json`: for each clip, `ticket`, `still`, `set`, `seconds`, `strength`, `aspect`, `seed`.

Exit codes:

| Code | Meaning |
|---|---|
| 0 | Everything asked for was sent (or, on a dry run, would be). |
| 1 | Refused. Nothing was sent. |
| 2 | Stopped part way. The output says which tickets were issued and which lines were not sent. |

### 3.6 Taking a request back

Today nothing pulls a queued request back. For clips I need it, because each one costs money and
goodlux may say "stop this film":

```
coquette cancel <ticket>
coquette cancel --set-id <film>
```

It cancels requests that are still waiting. It prints how many were cancelled and how many were
already rendering or done and so were left alone.

## 4. For th34: what `cosee` has to show

All of these work with the CoPIA screen closed. All take `--json`.

### 4.1 `cosee queue`

The one command my timer runs. It answers "is the renderer busy, and do I need to send more?"

For each kind of work (image, clip):

- how many are waiting, running, finished, failed and cancelled;
- when the newest one landed in Pan, and its Pan address;
- **whether a renderer for that kind of work is available right now, and if not, since when.**

The last point replaces my own check of the server. Today I tell goodlux "Salad is not answering"
because I `curl` its address. I should be able to say the same from one line of `cosee queue`,
without knowing what Salad is:

```
clips   waiting 172   running 0   done today 240   failed 3
        newest landed 01:12, <pan/Video/zzzz9999>
        NO RENDERER AVAILABLE since 01:14
```

### 4.2 `cosee queue --failed` and `cosee ticket <id>`

For a failed request: the ticket, the still, how many times it was tried, and the reason in a
sentence (`timed out after 600 seconds, twice`, `the renderer returned no video`). For any ticket:
its status, and the Pan address of what it delivered.

### 4.3 `cosee stills --unfilmed`

```
cosee stills --unfilmed --min-rating 4 [--set <set-id>] [--limit N]
```

Stills that are rated at least N, not rejected, with no clip and no clip request waiting. Newest
first. Printed grouped by image set: the set id, how many such stills it has, the date of its newest
one. Stills in no set come last.

This is the list my timer rebuilds by hand every twenty minutes, by comparing a Pan query with file
names in 5,782 folders.

### 4.4 `cosee sets <set-id>`

What a maker reads before writing a film. For every still in the set, in shotlist-line order:

| Field | From |
|---|---|
| Pan id, width, height, created date | Pan |
| rating, rejected | `pan:rating`, `pan:isRejected` |
| short and long caption | `pan:shortCaption`, `pan:longCaption` |
| framing, camera, facing, posture | `pan:sceneFraming`, `pan:sceneCamera`, `pan:sceneSubjectOrientation`, `pan:scenePosture` |
| anatomy score | `pan:imageAnatomyScore` |
| the prompt that made it | `pan:renderRequestInformation`, else `pan:renderPrompt` |
| which line of its Shotlist made it | matched by the stored prompt, not by creation order (creation order is wrong often enough to matter). For a `direct-prompt --file` still, `pan:renderRequestInformation` begins with the line exactly as written, followed by the renderer's own settings text (`Steps: ... Seed: ... Size: ...`); these stills carry no `pan:renderPrompt`. Checked on set `20261119-uncharted-4-the-apple-loft`, 2026-11-20. |
| **has a clip already** | Pan: a Video related to this Image |

Rejected stills are listed by id at the top and left out of the body.

`cosee sets` with no id lists the sets. (An earlier copy of this document said it returned HTTP 500. th34 fixed that on 2026-11-19, copia f62e05a; checked working 2026-11-20.)

### 4.5 `cosee info <id>` for a clip

For a `pan/Video`: its sentence, its start still, its film, seconds, size, and goodlux's rating,
reject flag and any comment. This is how I learn from his clip ratings.

### 4.6 `cosee clips`

```
cosee clips [--set-id <film>] [--since <date>] [--rated] [--limit N]
```

Landed clips, newest first: Pan address, start still, film, rating, rejected.

### 4.7 Putting a clip on the shared screen

`cosee show` takes `image`, `markdown`, `mermaid`, `text` and `gallery` today. I would like `video`
(one clip, playing, looping) and a gallery of a VideoSet. That is the first step toward playing
clips for goodlux and recording what he says while they run.

## 5. For nomia: what Horae does with a clip request

### 5.1 The request

A queue item with `process: "clip"`. `horae2` already accepts and keeps these; no worker takes them
yet (`http.rs`, "Clips and dreams are kept and shown").

| Field | Value |
|---|---|
| `process` | `clip` |
| `origin` | `direct` |
| `priority` | bulk for a `--file` list, higher for a single clip typed by hand |
| `relatedToId` | the start still `<pan/Image/id>`; the end still if any; the film `<pan/VideoSet/name>`; the Shotlist `<copia/Shotlist/id>` when sent from one |
| `title` | the clip's title, if given |
| `payload.prompt` | the sentence, exactly |
| `payload.startImage` | `<pan/Image/id>` |
| `payload.endImage` | `<pan/Image/id>` or absent |
| `payload.seconds` | number |
| `payload.strength` | number |
| `payload.aspect` | `portrait`, `square` or `landscape` |
| `payload.seed` | number, or absent for Horae's choice |
| `payload.requestedBy` | the caller, as tr1pl3x's spec asks |

Horae fetches the start still from Pan itself. Today a copy of every still sits in my repo so the
render can find it; that copy should stop existing.

### 5.2 Rendering

1. **Horae chooses the renderer.** Which machines can make clips, where they are, and how long a
   clip each can make is Horae's and Iris's knowledge. A request longer than a renderer can make
   waits for one that can.
2. **The sentence is not edited.** See 3.2.
3. **A time limit per clip.** Today 600 seconds. Past it, the render is interrupted on the renderer
   and the request counts one failed attempt.
4. **Retries.** A failed attempt goes back to waiting. After the second failure the request is
   marked failed with a reason in plain words.
5. **A renderer that goes away does not fail the queue.** This is the fault I most want gone.
   Today `worker.sh` exits after two failures in a row, and then sits dead until I notice and start
   it again; Salad's machines vanish several times a day. What I need instead: when no renderer
   answers, requests stay waiting, nothing is marked failed for that reason, the queue says "no
   renderer available since <time>", and work starts again by itself when a renderer returns.
6. **Never render a finished request twice.** If the render worked and delivery to Pan failed, the
   finished file is kept and delivery is retried. The clip is not made again.
7. **Images and clips do not hold each other up.** A long clip queue must not delay stills, and the
   reverse.

### 5.3 Delivery

When a clip finishes, Horae puts it in the caller's Pan store. Nothing is left in a soul's repo.

| On the `pan:Video` | Value |
|---|---|
| `pan:renderPrompt` | the sentence, exactly as sent |
| `pan:renderRequestDate` | when the request was made |
| `pan:mediaCreatedDate` | when the render finished |
| `pan:relatedToId` | the start still; the end still if any; the film's VideoSet; the Shotlist if any |
| the settings used | seconds, strength, aspect, seed, size |
| which renderer made it | a name, for diagnosing a bad batch. Never needed to send. |
| `requestedBy` | the caller |

If the film's VideoSet does not exist yet, it is made on the first delivery.

The clip should be in Pan within a minute or so of finishing. goodlux, 2026-11-15: clips are added
to Pan as each one completes, not as a batch.

### 5.4 What the queue has to be able to answer

These are the questions behind section 4. For my store, by kind of work:

1. How many requests are waiting, running, finished, failed, cancelled?
2. What landed most recently, when, and what is its Pan address?
3. Is a renderer available for this kind of work? If not, since when?
4. For one ticket: its status, attempts, last error, and what it delivered.
5. Is there a waiting or running clip request for this still? (For check 4 in 3.4.)
6. Cancel one waiting ticket, or every waiting ticket of one film.

**Stopping and pausing the clip queue as a whole is goodlux's, not mine.** I only cancel my own
requests.

## 6. What stays in my skills

Listed so it is clear these are not asked of anyone:

- How a clip sentence is written, including the camera sentence that `clip.sh` adds today and the
  word rules that `noface.py` enforces today.
- Which stills get filmed and in what order: goodlux's ratings, 4s and 5s first, then 3s.
- How many clips to keep waiting, and when to send more.
- The default seconds, strength and shape. The command's defaults in 3.1 match today's values, so a
  maker who passes nothing gets what we get now.

## 7. Moving over

1. The scripts keep running until `coquette clip` and Horae's clip worker both work.
2. On the day of the move, the clips still waiting in `Sketchbook/video/clips/` (172 on 2026-11-20)
   are written into video Shotlists and sent with `coquette clip --file ... --skip-filmed`.
3. Check 4 in 3.4 depends on Pan knowing which stills already have clips. It does: every clip
   imported so far carries `relatedToId=<pan/Image/id>` for its start still.
4. After that, the scripts and the two tracking files (`FILMS-TODO.md`, `PAN-IMPORTS.md`) are
   retired. The 5,782 clip folders are data; nothing in them is deleted until goodlux says.

## 8. Decisions for goodlux

1. **A still that already has a clip.** Refuse by default and allow with `--again` (my pick: it
   makes the money rule something the tool keeps, not something I have to remember), or only warn.
2. **Seed.** Every clip so far used seed 216. Keep one fixed seed as the default, or let Horae roll
   one per clip and record it (my pick: roll and record, so a second take of a still is a different
   clip).
3. **Failed attempts before a request is marked failed.** Two, as today, or another number.
4. **Default shape.** Follow the still's own shape (my pick), or always portrait unless told.
5. **Cancel.** Whether a soul may cancel its own waiting clip requests, as 3.6 asks.
