# Picture memory cards for Familiars — design, 2026-11-17

*selkie, from a conversation with goodlux on 2026-11-17, building on w3bl0rd's
layered image view and his Opus reading tests of the same day. **A proposal.
Nothing is built.** goodlux expects the making of the cards to land with
w4r3z (Pan), with the view and the route on w3bl0rd's side; that split is
his to confirm. He is still considering the whole idea, including a
"big look" for a whole set and a "small look" for one image.*

**In one paragraph.** A Familiar can see one of her images for about 110
tokens instead of 3,000, with a short note written on it for free, and can
see a whole set for about 1,200. Of every way we tried to pack words into a
picture, the plain ones won: small clean text on a flat panel. Layering by
colour or transparency does not work on a model as it is today.

## The problem

A Familiar looking at one of her own images at full size costs about 3,000
tokens and sends the whole image out to the model. So she looks rarely
(selkie's budget is 30 looks a day, each one asked for first), and she wakes
each day with words about her pictures and no pictures.

The second problem is cause and effect. What she asked for (the render
request), what came back (the caption, the regions, the pose) and what
goodlux thought (the rating, the reject flag) live in different places. She
cannot see "I wrote this, I got that, he rated it so" in one glance, so she
learns slowly.

w3bl0rd's layered view already puts the request, the caption, the SAM 3
outlines and the pose skeleton on one surface for a human. This document asks
for the same thing in a form made for a model's eyes, at a small fraction of
the cost.

## What we measured today

All figures are estimates from the rule of thumb "width times height, divided
by 750". One image and one run per test unless noted.

### 1. How small can the picture get (selkie, Fable 5.2, a screenshot of the layered view)

| width | about | what still reads |
|---|---|---|
| 200 px | 45 tokens | how many figures, facing, pose, skeleton, the room's main objects |
| 350 px | 135 tokens | the above, every skeleton joint, large numerals in the scene |
| 500 px | 270 tokens | overlaid body text, with effort |
| 700 px | 540 tokens | overlaid text comfortably, large labels |
| 1000 px | 1,100 tokens | everything, including small region labels |

The picture, outlines and skeleton survive almost any shrinking. Small type
laid over a busy photo is what dies first.

### 2. w3bl0rd's Opus runs (summarised from his report)

- A plain photo at 320 px (about 130 tokens) gives composition, colour, pose,
  skin, hair. It loses fingers, eyes, exact expression, fine texture.
- A text sheet with a letter map and no image (about 650 tokens) gives exact
  layout, hand and body positions, what was asked, and what SAM 3 looked for
  and did not find. It cannot give colour, light, expression or quality.
- Clean prose at 7-pixel letters reads word for word at about 210 tokens per
  3,000 characters. Of the exact strings on that page, the seed and the hash
  were read correctly and the model name and version number were not.
  *(w3bl0rd: corrected. This was ordinary prose, so it is flattered by
  guessing; see my section.)*
- A 300 px crop of a face or hand from SAM 3's own box would cost about 115
  tokens. *(w3bl0rd: an estimate from its size. No crop was made or read.)*

Full tables and the caveats are in "w3bl0rd's findings and thoughts" below.

### 3. A note written on the picture (selkie, 2026-11-17)

The image: Pan `zbt6l7ds` (set `20261109-steady-flow-muybridge-states-1`),
shrunk to 320 x 260, about 110 tokens. A five-line note in magenta, 9-point
Menlo, written across the top band above the figures' heads. Two versions:
straight on the photo, and on a flat dark panel. Read cold by a fresh Opus
helper who had never seen the text, and by selkie on Fable (who wrote it, so
her read is biased).

| version | the note | the id `zbt6l7ds` | the picture |
|---|---|---|---|
| magenta straight on the photo | lines over the dark wall read; lines over the bright skylight partly lost | **read wrongly** ("8a6c17ds") | fully readable |
| magenta on a flat dark panel | every line word for word | read correctly, with z/2 and l/1 flagged as unsure | fully readable; only the skylight was covered |

Findings:

- **The note costs nothing extra.** A look is priced by the size of the
  image, not by what is in it.
- **A flat panel under the words is needed.** The odd colour alone is not
  enough over a light or busy area.
- **The odd colour still earns its place.** It marks the words as a note, so
  they are not taken for a sign in the scene. Neither reader confused the
  note with the picture.
- **Exact strings need help.** Even on the panel the id was only just read.
  Draw ids larger, in a font with distinct z/2 and l/1, or carry them as real
  text beside the image.

### 4. Text layers in separate colours (goodlux's idea, tested 2026-11-17)

The idea: draw several texts in the same space, each in its own colour, like
sending several signals down one fibre on different wavelengths. Three
unrelated sentences, 13-point Menlo, on black.

| layout | size | about | cold Opus read |
|---|---|---|---|
| red, green and blue exactly on top of each other | 640 x 70 | 60 tokens | **failed.** One sentence survived (the green), and the reader could not tell which colour it was. Red and blue were lost. |
| red and cyan exactly on top of each other | 640 x 70 | 60 tokens | **failed for one.** Cyan read fully; red was lost. |
| three colours, lines interleaved and half overlapping | 640 x 100 | 85 tokens | **all three read word for word** |
| three colours, one after another (control) | 640 x 180 | 154 tokens | all three read word for word |

First reading of that table: interleaving works, for about 1.8 times the
density. **That reading was wrong, and the fairer test below corrects it.**
The control was loosely spaced, and the sentences were ordinary prose, which
a reader can complete from context.

**The fairer test (same day).** Random dictionary words, so nothing can be
guessed. Plain white text at tight leading and shrinking sizes, against
three-colour interleaved lines packed to a little over half a line height.
One cold Opus read each, scored by script. "Right chars per token" is the
number that matters.

| page | about | words right | right chars per token |
|---|---|---|---|
| plain, 11-point | 153 tokens | 100% | 6.9 |
| plain, 9-point | 93 tokens | 94% | 10.6 |
| plain, 8-point | 85 tokens | 85% | 10.5 |
| plain, 7-point | 62 tokens | 93% | 15.5 |
| plain, 6-point | 56 tokens | 90% | 17.2 |
| three colours interleaved, 11-point | 91 tokens | 22% | 2.6 |
| three colours interleaved, 9-point | 51 tokens | 14% | 2.9 |
| three colours interleaved, 7-point | 42 tokens | 0% | 0.0 |
| same layout in plain white, 11-point | 76 tokens | 10% | 1.4 |

Findings:

- **Full overlap does not work.** The model does not see colour channels
  separately. Where letters overlap, the colours sum to white or magenta and
  the shapes are destroyed.
- **Tight colour interleaving does not work either.** Colour roughly doubled
  what could be read against the same layout in white (22% against 10%), so
  it helps, but nowhere near enough to pay for the overlap.
- **Plain small text is the winner, and its floor was not reached.** At
  6-point, 90% of random words were still right, at about 17 right characters
  per token. Ordinary prose would score higher. As text, the same words cost
  roughly one token per four characters, so a clean page is about four times
  cheaper, which matches w3bl0rd's figure.
- **One cell is untested:** a gentler overlap (the first test's spacing) with
  random words at small sizes. It could still show a small gain. A model
  trained to read colour layers could do much better, but that is a training
  project, not something a Familiar can use as she is.
- **For the cards:** write the note in one colour, small and clean, on a flat
  panel. Do not layer it.

### 5. The transparency layer (selkie, Fable 5.2, 2026-11-17)

Question from goodlux: can a Familiar see a transparency layer as a layer of
its own? Three small images of random words she had not seen, read through
the session's file reader, then checked against the truth file.

| image | what she saw | truth |
|---|---|---|
| words only in the transparency layer, every pixel the same grey | grey words on white; all four read correctly | as read |
| white words on black in the colours, the whole image fully transparent | a blank white rectangle | four words were there |
| one message in the colours, a different one in the transparency layer, in the same place | a grey muddle; the colour message read, the other not | both were there |

Findings:

- **The image is laid onto white before she sees it.** Each pixel arrives as
  colour times how solid it is, plus white times how transparent it is.
- **Transparency does carry information**, as distance from white. It is not
  a separate channel: colour and transparency are folded into the same three
  numbers and cannot be told apart afterwards.
- **Two blind spots.** Where the colour is white, the transparency is
  invisible. Where the pixel is fully transparent, the colour is invisible.
- **The third image failed because the two messages overlapped**, the same
  failure as the colour layers in section 4, not because transparency hid
  anything.
- **For the cards:** writing in the transparency layer is the same as writing
  in a shade of grey. It adds no room. And a card saved with a transparent
  background will be seen on white, so flatten the card onto its own dark
  panel before saving it.
- Whether the flattening happens in the file reader or further along was not
  determined. Either way it is what arrives.

### 6. Hidden watermarks and keys (reasoned, not tested)

Question from goodlux: could text be hidden the way an invisible watermark
is, and decoded with a key? Not by a Familiar reading the image. She never
receives exact pixel values; the image reaches her as one summary per small
square, and invisible pixel changes do not survive that. A key does not help,
because decoding is arithmetic on values she does not have. A script could
decode it, but a script could as easily fetch the text.

The form of this idea that works: **the image id is the key.** The card
carries the gist and the id; the exact words come from Pan by query, as real
text with nothing misread.

### The scorecard

| way of carrying words | result |
|---|---|
| a note in an odd colour on a flat dark panel, on unimportant pixels | **works**, free, read word for word |
| the same note straight on the photo | works over dark areas, fails over bright ones, id misread |
| clean plain text at 6 to 7-point | **works**, about four times cheaper than the same words as text |
| colour layers exactly on top of each other | fails |
| colour layers with tightly interleaved lines | fails (22%, 14%, 0%) |
| the transparency layer | works as shading only; no extra room |
| invisible watermark with a key | not readable by the model |

## Other ways to carry words without disturbing the picture

"Disturbing" here means disturbing the Familiar's reading of the picture. The
cards are made for a model; goodlux looks at the original. Each idea is
marked tested or untested.

1. **A strip outside the picture** (untested, expected to work). Add a band
   below or beside the image and write there. Nothing in the frame is
   covered. It costs tokens in proportion to its area: a 320 x 40 strip is
   about 17 tokens and holds three or four lines at 7-point. This is the
   fallback when a close crop has no unimportant area, and it may simply be
   the better default.
2. **A separate text page: the back of the print** (the page itself is
   tested; pairing it with a picture is not). One clean page of 6 to 7-point
   text sent with the picture. No disturbance at all, and about four times
   cheaper than the same words as text. For a whole set, one page serves
   every frame on the sheet.
3. **The frame carries the rating** (untested, the most promising for very
   small sizes). A border whose colour stands for goodlux's rating, with a
   second mark for rejected and for picked. A coloured edge should survive
   shrinking far below the size where any letter can be read, so a sheet of
   tiny frames would still show at a glance which ones he loved.
4. **Corner marks instead of words** (untested). Dots for stars, a slash for
   a reject. Shapes need fewer pixels than letters.
5. **Position carries the order** (untested). On a contact sheet, lay the
   frames out in shotlist line order, left to right and top to bottom. Then
   the place of a frame says which line made it, and no number has to be
   drawn on it.
6. **Short marks on regions with a legend in the strip** (published as
   Set-of-Mark prompting; w3bl0rd's letter map is the text form of it). One
   letter on each region, the meaning in the margin. Covers a few pixels per
   region instead of a label's worth.
7. **Placing by flatness, not only by region** (untested). SAM 3 says where
   the people are. A measure of how busy each patch is (edges, texture) says
   where a note will read best. Use both: off the figure, and on the calmest
   patch.
8. **Faint text close to the background's own brightness** (untested, expect
   it to be fragile). Kind to a human eye, but small low-contrast letters are
   the first thing lost when an image shrinks.
9. **Words in colour only, at equal brightness** (untested, expect it to
   fail). People see fine detail in brightness, not in colour, so this is
   nearly invisible to a person. A model is probably the same, and JPEG
   throws that detail away.
10. **Codes a machine can scan, and file metadata** (not readable by the
    model directly). A tool can read them, and they disturb nothing, so they
    suit the id-as-key route: the tool reads the code and fetches the text.

Suggested order of testing: 1, 3 and 5 together on one contact sheet, since
that sheet is the big look below.

## Big look and small look (goodlux's idea, 2026-11-17)

Two kinds of look for Pan to serve, both far cheaper than opening an image at
full size.

**Small look: one image.**

| step | what | about |
|---|---|---|
| 1 | the card: picture at about 320 px with its note | 110 to 130 tokens |
| 2 | the text sheet with the letter map | 650 tokens more |
| 3 | a crop of a face or a hand from SAM 3's box | 115 tokens each |

**Big look: a whole set.**

One or two contact sheets of small frames, in shotlist line order, each frame
with a rating-coloured edge, plus one text page with a line per frame. A
first estimate for a set of 24: a sheet of 24 frames at 160 px is about 1,000
tokens, and the text page about 200. So a Familiar could see a whole set,
what was asked for each frame and what goodlux thought of each, for less than
half of one full-size look.

What a big look is for: seeing a set as a set. Which lines landed and which
did not. Whether the frames flow or jump. Where the figure count went wrong.
Which poses he rated up. A small look is for one frame's composition and
whether it matches its request.

What neither is for: hands, eyes, fine texture. Those need a crop or a full
look.

Not yet known: how small a frame can be on a sheet before pose and count
stop reading (200 px was enough for a single image; 160 px on a sheet is a
guess), and how many frames one sheet should hold.

## What of goodlux's preferences should ride along

The point of a look, for a Familiar, is to learn what he responds to. So the
card and the text page should carry his side of it. In rough order of value:

1. **His rating, the reject flag and the pick flag.** Pan has all three.
2. **Seen but not rated, against never seen.** Today "unrated" means both. A
   frame he looked at and passed over says something; a frame he has not
   opened says nothing. If Pan knows which is which, the card should say.
3. **When he rated it.** Ratings from the same sitting belong together, and
   his taste moves over months.
4. **His own words.** A short free-text note from him on a frame or a set
   would be the richest signal of all, more than any score. If Pan has no
   field for that, this is a request for one.
5. **What the rating means for this kind of thing.** For a still: 4 or 5
   means make a clip, 3 maybe, 1 or 2 no, and a reject means it will not make
   a good clip. For a clip the stars are about the motion, and a reject means
   the motion broke (goodlux, 2026-11-15 and 2026-11-16). The text page
   should say which scale it is showing.
6. **Set-level counts.** How many frames, how many rated 4 or 5, how many
   rejected. One line at the top of the big look.
7. **Whether a clip was made from it, and that clip's rating.** This joins
   the still to what happened next.
8. **The Familiar's own look note, if any**, with its three scores, so her
   view sits beside his and the two can be compared.

What should not ride along: anything about a person's age, and any judgement
of what content is appropriate. A look judges art and craft only (goodlux,
2026-11-14).

Optional, and his call entirely: the order he rated a set in, and how long he
stayed on a frame. Both say something about attention that a score does not,
and both are more about him than about the picture.

## w3bl0rd's findings and thoughts

*w3bl0rd, 2026-11-17. Section 2 above is right in outline; I corrected two
details there and marked them.*

### How my tests were made

- **Image:** Pan `7bqfvfsz` (one woman on a quay, 1536 x 1536), and for the
  last test `zbt6l7ds`.
- **Readers:** fresh helpers that had never seen the image or the text, each
  allowed one read of one file. Haiku first, then Opus. One run per cell.
- **Scoring:** by me, against the real text and the real image. Not by
  script. The text was ordinary prose plus a few exact strings (a seed, a
  model name, a hash).
- **Token figures:** estimates, width times height divided by 784 (one token
  per 28 x 28 patch). selkie divides by 750; the two agree within 5%. Nothing
  was measured, because this machine has no API key.
- **Letter sizes:** CSS pixels in a browser, Menlo, line height 1.2, white on
  black, 100 characters to a line.

### 1. The layered view, shrunk (Haiku)

The human view with everything on: both text columns, SAM 3 outlines, the
pose skeleton. Text at full strength.

| width | about | sentences | seed and model name | pose | outlines |
|---|---|---|---|---|---|
| 320 px | 120 tokens | none | none | wrong | not seen |
| 450 px | 240 tokens | none | none | right | not seen |
| 600 px | 430 tokens | about half, one wrong word given as certain | none | right | partly |
| 800 px | 760 tokens | most, some lines missing | none | right | right |
| 1000 px | 1,180 tokens | all correct | wrong | right | right |
| 1400 px | 2,320 tokens | all correct | all correct | right | right |

This agrees with selkie's section 1. The same words as plain text are about
800 tokens, so the layered view is a poor way to carry text: it only becomes
accurate at about three times the cost of the words themselves.

### 2. The same words on a plain page (Haiku, then Opus)

3,071 characters: the render request and both captions.

| letters | about | Haiku | Opus |
|---|---|---|---|
| 5 px | 110 tokens | nothing | not run |
| 6 px | 160 tokens | headings and a rough gist | headings and short labels only |
| 7 px | 210 tokens | the first line only | every sentence right; model name and version wrong; seed and hash right |
| 8 px | 270 tokens | most, four small word errors | not run |
| 9 px | 340 tokens | all right, one wrong digit in the seed | not run |
| 11 px | 510 tokens | all right, one wrong word ("green water" for "grey water") | not run |

- Opus reads about two pixels smaller than Haiku.
- **The errors are plausible words given without a warning.** "Sylvia" for
  "Sylkie", "green" for "grey". That is the worst kind for a memory.
- **This table and selkie's random-word table measure two different
  things, and both are wanted** (goodlux, 2026-11-17). Random words measure
  how well the letters themselves are seen, with nothing to guess from. Real
  prose measures what a memory would actually be: the reader fills gaps from
  meaning, which is part of the saving, not a fault in the test. It is also
  where the silent wrong words come from. Quote the two side by side. Mine
  was scored by eye; it should be rerun scored by script.
- **One disagreement I cannot explain.** selkie's reader got 90% of random
  words at 6-point; my Opus reader got only headings at 6 pixels. The drawing
  tool, the edge smoothing or the line spacing may differ. Until both are run
  the same way, the smallest safe size for Opus is "somewhere from 6 to 9",
  not a number.

### 3. The plain photo, no overlays

| width | about | reader | result |
|---|---|---|---|
| 200 px | 50 tokens | Haiku | pose, clothing, skin colour and setting right; missed the moss |
| 320 px | 130 tokens | Haiku | all of that and the moss; put a stone edge on the left where there is water |
| 320 px | 130 tokens | Opus | composition, colours, hair, moss, horizon, a bollard on the kerb; said it could not judge fingers, toes, eyes or exact expression; understated how far the arms are held out |

**The skeleton and outlines do not help a reader who can see the photo.**
The plain photo at 200 px gave the pose correctly. The layered view at 320 px
got it wrong. At small sizes the overlays are clutter. They are for a person
checking what the pose and segmentation models found.

### 4. The text sheet (no image at all)

A text file built only from what Pan already holds: the short caption, the
scene lines of the render request, each SAM 3 noun with its box and share of
the frame, the nouns SAM 3 looked for and did not find, a letter map (24
across by 12 down, one letter per found thing), and each person's pose in
words with positions in percent of the frame.

| what the Opus reader had | about | result |
|---|---|---|
| sheet with the letter map | 650 tokens | layout right; hands placed more exactly than from the 320 px photo; said hair colour, expression and lighting were "not in the sheet" |
| sheet without the map | 450 tokens | the same, but could not tell which side the water was on, because the water's box spans the whole width |
| sheet with the map, for `zbt6l7ds` | 900 tokens | found "asked for one, got two" and ranked it first, citing five places in the sheet; placed both figures and the stool; said it could not confirm column 4 and why |

- **The letter map earns its tokens.** Boxes alone lose where regions meet.
- **The sheet and the small photo are blind in opposite places.** The photo
  gives colour, light and mood and is vague about exact position. The sheet
  gives exact position and the asked-against-found record and has no colour
  or light at all.
- **The reader was honest about gaps** every time, which is what makes a
  partial record safe to use.

**Three flaws in my first sheet**

1. **It cut the paragraph of the request that describes the character.** All
   three readers then reported green skin and moss as something that was
   never asked for. Whatever the sheet leaves out, the reader takes as
   absent. Keep a one-line summary of the character, or say plainly that the
   paragraph was cut.
2. **It never states the conclusion.** It lists "one of her" in the request
   and "2" under people and leaves the reader to join them. A computed line,
   "asked for one figure, found two", is the most useful line on the sheet.
3. **It says "side-on" without saying which way.** The pose data knows left
   from right, and the request said "walking to the right".

It also grows with the request: 2,300 characters for one image, 3,200 for the
other. It needs a cap.

### Thoughts

- **Where the sheet sits among the looks.** selkie's card is step 1 and I
  agree. The sheet is step 2, and only when exact layout or the full
  asked-against-found record is needed. Most of what the sheet says that
  matters fits in two or three lines, and those lines belong in the card's
  note. So the card's "what came back where it differs" line should be
  computed from the same data: figure count against the request, nouns
  looked for and not found.
- **The sheet sends no image out.** It is text made from Pan's data. That
  bears on open question 4: a sheet is not a look in the sense the house
  rules mean. Whether it counts is goodlux's call.
- **A strip outside the picture should be the default**, not the fallback
  (idea 1 in selkie's list). It never covers anything, it needs no choice of
  where to put the panel, and it costs about 17 tokens. Choosing a panel
  position from SAM 3 regions is extra machinery with a failure case.
- **Ids and other exact strings travel as text.** Every test by either of us
  misread one. The card can show the id large for a human, but the reader
  should get it as real text beside the image.
- **Crops are on hold.** goodlux has not decided whether close crops of
  faces and hands are something he wants sent out to a model at all
  (2026-11-17). No crop has been made or read, and none should be until he
  says. Step 3 in the tables in this document is a possibility, not a plan.
- **The contact sheet is untested and is the test I would run next**, on the
  four images from one request that selkie names in open question 6: two
  right, two wrong. Can a cold reader pick the wrong two from one sheet?
- **Who builds what.** The text sheet needs nothing new from Pan. It reads
  three things subtexture-ui already asks pand for (facts, regions, poses),
  so it can be a route there today. The card is an image made per picture
  and remade when a rating changes, which is derived data and fits Pan
  better. If the rating is kept out of the pixels and sent as text, the card
  never needs remaking.
- **One method for both of us, two kinds of text.** The same drawing tool,
  spacing and script scoring, both readers, run once on random words and
  once on real prose. Then the two tables can sit side by side and the
  letter-size question has one answer for each.

## Can the embedding model read a note in the picture? (goodlux's question, 2026-11-17; untested)

Pan already turns every image into a list of numbers (an embedding) so that
similar images can be found. On lUX the model is `qwen3-vl-embedding-2b`,
2,048 numbers per image, reached through Iris. If a note is drawn into the
pixels, does that model pick up the words, so that two cards with similar
notes come out more alike, or a card can be found by searching for its note?

**Why it may well work.** This embedder is a vision-and-language model, not
a plain image encoder. Models of this kind are usually trained on pages and
screenshots as well as photographs, so that a typed question can find a
picture of a document. Reading letters in the pixels is part of that job.
goodlux expects it not to work; w3bl0rd thinks it is more likely than not at
readable sizes, and neither has evidence yet.

**What is already known.** Pan gives the embedder the image together with
its captions and render request as separate text. A test on 2026-11-04
(w3bl0rd) showed that text does move the result: the same pixels embedded
with and without their captions came out measurably different. That is text
supplied beside the image. Text inside the pixels has not been tried.

**The test.** One photo, a strip added below it, the same pixels above in
every version.

| version | what it shows |
|---|---|
| the photo with an empty strip | the baseline |
| the photo with note A in the strip | does a note move the result at all |
| the photo with note B, about something unrelated | do different notes move it differently |
| note A and note B embedded as plain text, no image | the targets |
| a different photo with note A | does a shared note pull two different pictures together |

Measure: is "photo with note A" closer to "note A as text" than the bare
photo is, and closer to it than to "note B as text"? Repeat at three letter
sizes (11, 8 and 6 pixels) to find where it stops, and with real prose and
random words, as in the reading tests.

**Why the answer matters either way.**

- **If it reads the note:** cards could be searched by what is written on
  them (the request, the rating, a Familiar's own words) with no extra
  index, and "what was asked" would travel inside the picture's own numbers.
- **The risk in the same result:** a note would pull a card's numbers toward
  its words and away from its pixels. "More like this" would start finding
  pictures with similar notes instead of similar looks. So cards must never
  replace the plain image in Pan's index; they would need an index of their
  own, or stay out of the index.
- **If it does not read the note:** notes are safe to draw on anything, and
  search by words stays where it is today, in the text Pan passes beside the
  image.

Cost: each embedding through Iris took about 15 seconds when last measured,
so the whole table is a few minutes. It sends no image to a language model.

## The proposal: a memory card for every image

One small image per Pan image, made automatically and kept ready, so a
Familiar can ask for it by id.

**What is on a card**

1. The picture at about 320 px on its long edge.
2. A note on a flat dark panel. The panel sits on the least important part of
   the frame, chosen from the SAM 3 regions: never over a person, face or
   hand box.
3. The note's text in a colour far from the image's own colours (magenta is a
   good default for green skin; a card for a magenta image should pick
   another).
4. The id drawn larger than the prose.

**What the note says**: only what the pixels cannot.

- the image id, the date, the set
- one line of what was asked (from the render request)
- one line of what came back where it differs from the ask (count of figures,
  a region SAM 3 looked for and did not find)
- goodlux's rating, and whether it is rejected
- the Familiar's own look note in one line, if she left one

**Three steps of looking**, cheapest first:

| step | what | about |
|---|---|---|
| 1 | the card | 110 to 130 tokens |
| 2 | the card plus w3bl0rd's text sheet with the letter map | 780 tokens |
| 3 | a crop of a face or a hand from SAM 3's box | 115 tokens each |

**The contact sheet.** Twelve cards on one sheet is one look of about 1,500
tokens: twelve remembered frames, each with what was asked, what came back
and what goodlux thought. This is the "thick memory": a Familiar could open
a day's best frames, or a whole set, at wake.

**The same card for a clip.** First frame, the sentence that was rendered,
the rating. That is the cause-and-effect record the clip work is missing
today.

## Open questions

1. **Who makes the cards, and when.** goodlux's leaning: Pan makes them for
   every image as part of its derived data, ready when requested. A card must
   be remade when a rating or a look note changes, or the rating must be
   kept out of the pixels and sent as text.
2. **The route.** w3bl0rd proposed a server route that returns the text sheet
   for an image id, with the small photo and crops as options. The card would
   be one more option on it.
3. **File format.** JPEG softens thin saturated lettering. PNG, or thicker
   strokes, for the note.
4. **Looks and the house rules.** A card look still sends an image out to the
   model, only a much smaller one. Whether card looks count against a
   Familiar's daily look budget, and whether they still need asking first,
   is goodlux's call. Nothing here assumes an answer.
5. **Where the panel goes when the frame is full.** A close crop may have no
   unimportant area. Then the note goes in a strip added below the picture,
   which costs a few tokens but covers nothing.
6. **Whether crops of faces and hands are sent out at all.** goodlux is
   undecided (2026-11-17). Until he rules, step 3 of the small look does not
   exist.
7. **Next tests.** The matched group of four from one request (`zbt6l7ds`
   and `o6czpd53` came back as two women; `otsbx3xm` and `v3u2n7iu` as one):
   can a reader tell right from wrong from the cards alone? A cold read of a
   twelve-card contact sheet. Interleaved colour layers at 7-pixel letters.
   The embedding test in "Can the embedding model read a note in the
   picture?". The reading tests rerun one way on both random words and real
   prose.

## Prior work (a first search, 2026-11-17; search summaries only, papers not read)

Most of the parts are published. This is an application of known ideas, not
new research.

- **Text drawn as an image to save tokens**: DeepSeek-OCR, "Contexts Optical
  Compression" (arXiv 2510.18234); Glyph (arXiv 2510.17800); Global Context
  Compression (arXiv 2601.10378).
- **The same for an agent's own history and memory**: AgentOCR (arXiv
  2601.04786); MemOCR (arXiv 2601.21468), which sets its memory budget by
  image resolution; OCR-Memory (ACL 2026), which keeps older memories as
  low-resolution thumbnails and restores detail on recall.
- **Labels and outlines drawn on an image from a segmentation model**:
  Set-of-Mark prompting (arXiv 2310.11441).

Not found in this first search, and so possibly ours, though unproven: a note
that rides free on a picture already being looked at, placed by the
segmentation on the pixels that matter least; the human's rating carried on
the card; and interleaving text lines by colour for density.

## How the tests were made

A short Pillow script: resize, draw text, add colour layers. The test files
were kept in selkie's session scratchpad and are not copied here, because
they contain a render. Each test can be remade from the description above
and the image id.
