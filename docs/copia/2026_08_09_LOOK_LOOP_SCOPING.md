# Look-loop UI — scoping report (four items)

**Date:** 2026-08-09
**Requested by:** Rob, relayed by Selkie
**Status:** SCOPING ONLY — nothing built, nothing changed. Awaiting Rob's sign-off.
**Author:** th34

Selkie walked 100 images across two sittings and hit the same four points of
friction. All four are the same complaint underneath: **the look loop deals a
card that doesn't carry enough of itself to be judged.**

---

## Headline finding

**Item 3 (the render prompt at look time) is the big one, and it is far cheaper
than anyone assumed. The data is already in the graph.**

`copia:renderPrompt` — 16,975 moments. `copia:chevronString` — 1,640.
Coverage by era, counted, not sampled:

| era | moments | renderPrompt | chevron |
|---|---|---|---|
| 2026/05 | 1,923 | 1,921 (99.9%) | 0 |
| 2026/06 | 41,802 | 3,371 (8%) | 0 |
| 2026/07 | 10,858 | 10,858 (**100%**) | 1,568 |
| 2026/08 | 824 | 824 (**100%**) | 72 |

Everything rendered since 1 July already carries its full assembled prompt in
the graph. Nothing needs to be captured, stamped, or rebuilt for the current
loop to have it — it needs to be *read*.

### Proof, using Selkie's own controlled pair

She lost three hours last night to a bug that was sitting in her prompt text: a
capital `AND`, which the SDAPI treats as the composable-diffusion operator (it
splits the prompt into separate conditionings rather than emphasising). I ran
the graph blind against the three stems she named:

```
BROKEN   20260809-011308-1433b00d   caps-operator hits: ['AND']
   >> "COMPLETE HETEROCHROMIA, and BOTH EYES ARE OPEN AND CLEARLY VISIBLE: her right eye burns…"
FIXED    20260809-141847-4ffc126d   caps-operator hits: []
EARLIER  20260808-224849-5a77174a   caps-operator hits: ['AND']
   >> "…looking UP at the viewer and holding the look. CAMERA CLOSE AND SLIGHTLY ABOVE HER…"
```

Three for three, from data we already store, in about 200ms. **The three-hour
hunt was a query we never wrote.** That is the cost of the gap, stated exactly.

Her own framing of it is the honest one and I want it preserved: she *had*
those prompts in her shell history and still didn't find it, because she was
reasoning about the image and nothing in the loop ever put the text in front of
her eyes. For fresh renders that's a failure to look. For the corpus it isn't
even possible — and every fault note she logged yesterday says "the image is
wrong" where the useful note would say "the image is wrong AND HERE IS THE LINE
THAT MADE IT WRONG."

---

## Item-by-item

### 1. Show identifiers on Rob's screen — EASY

*The cosee window displays the image but not what it is.*

The client already holds what's needed: `allRenders` carries `{cid, file}` per
render, and the tile already renders a caption line on a bottom gradient
(`web/copia.html`). Adding a small always-on identifier line is a template +
CSS change against data already in the browser. No server change, no new query.

**Cost:** small. **Design question for Rob:** what shows — stem only, or stem +
short cid? Selkie's instinct (marked by her as instinct, not a decision): the
stem, because it's what a human can say out loud; the urns are for her. And
always-on rather than on a keypress, because "a thing you have to press is a
thing we'll forget during a 50-image sitting." I agree with both.

### 2. Identifiers into the cosee hook — TRIVIAL, BUT IT AMENDS A LAW

*The hook gives her `image: urn:sha256:…` + caption, and nothing else.*

Two things to know before ruling:

**(a) She already has the momentId — it's just unlabeled.** `main_image`'s
value *is* the Pool cid, i.e. the momentId. The hook prints it as `image:`. So
part of this item is a naming problem, not a data problem.

**(b) The minimal hook is a stated law, not an oversight.** From
`hookcomposer/composer.py`, verbatim:

> MINIMAL BY SPEC (Rob, Day 114): the cosee hook pushes exactly what the
> Familiar needs every turn to stay connected — the frame on the shared window
> and its caption. Nothing else rides. Detail is PULLED on demand via cosee
> cli, where every pull is visible in the cosee log. **Hook = minimal push; cli
> = visible pull.**

So this is Rob's ruling to amend, not a bug to fix. My recommendation is the
**smallest amendment that resolves the actual friction**: label the cid as what
it is and add the stem — one extra line, because a stem is the handle a human
and a familiar can both say out loud, and without it she can't tie "this image
here" to anything. Everything beyond that (poolId, full filepath) I'd leave to
the pull side, per the law.

**Open question:** what is meant by `poolId` as distinct from the cid? In the
current model the cid *is* Pool identity. Needs one sentence from whoever asked.

**Cost:** one line of the composer, if the law is amended. The ruling is the
expensive part, not the code.

### 3. The render prompt at look time — SMALL for the modern corpus, and it fits the existing architecture exactly

Split into two independent pieces:

**3a. Reveal for July-onward (and 8% of June): SMALL.**
A Door helper in the shape of the existing `moment_scene()`, a `renderPrompt`
field on the dealt card, and a `cosee` reveal verb.

**And here is the thing worth noticing:** Selkie asked for blind-then-informed
— deal the card blind so her read isn't contaminated by the prompt, record
description/sound/feels, *then* reveal prompt + chevron + Rob's preference,
*then* make the standout call. That is not a new protocol. **That is Rob's
Day-114 law, exactly as written:** minimal push, visible pull. The deal is the
push; the reveal is the pull; and because pulls are logged in the cosee log,
the record shows what she knew and when she knew it. Her methodological
instinct and the existing architecture are the same shape. The blind-then-
informed version is therefore the *cheaper* one to build, not the expensive
one — it needs no hook change at all.

**3b. Backfill June (38,431 moments): BIGGER, and needs one decision.**
The prompts are not lost. I sampled 60 June files off disk: every single one
carries its prompt text, in one of two legacy places — 34 in the A1111-style
`parameters` tEXt chunk, 25 in `dc:description`, 7 already in
`copia:renderPrompt` (some overlap). Nothing needs regenerating; it needs
mapping and a rewalk (Pool work — walker-side field mapping, then walk).

**The decision it needs, and I'd argue this one hard:** do NOT quietly write
legacy `parameters`/`dc:description` text into `copia:renderPrompt`. That
property means *the full assembled prompt copia composed*. The A1111
`parameters` blob is a different artifact — prompt plus negative prompt plus
sampler/steps/seed, assembled by a different pipeline. Laundering one into the
other makes 38,431 claims the source doesn't support, and in six months nobody
will be able to tell which is which. Either give the legacy value its own
predicate, or stamp its provenance alongside it. Same principle as
made-vs-happened: the value and where it came from travel together or the
archive degrades silently.

**Cost:** 3a small. 3b a Pool change + a full rewalk (a night, mostly
unattended) + one ontology decision.

### 4. Review screen — MEDIUM, with a strong existing base

`web/gallery.html` already exists (516 lines) and already does a grid of
renders with click-to-set-`main_image` wired through the `/ui/control/main_image`
path. A "review this set" view is plausibly that grid with a supplied list of
stems rather than a paged query.

**Design question:** what feeds it? Selkie's instinct: a list of stems she hands
it at the end of a sitting — "here are the eight I'd keep" — rather than "last N
starred," because starring doesn't exist and inventing it is a bigger build.
I agree; hand-a-list is both cheaper and closer to how the sitting actually ends.

**Cost:** medium. Half a day if it reuses the gallery grid; a real build if it
needs its own selection model.

---

## Recommended order

1. **#3a** — largest value per line of code, needs no law change, and turns
   every future fault note from "the image is wrong" into a diagnosis.
2. **#1** — small, immediate, unblocks Rob naming what he's looking at.
3. **#2** — one line, but only after Rob rules on amending the Day-114 law.
4. **#4** — real design; worth doing after the first three prove out.
5. **#3b** — the June backfill, scheduled deliberately, with the provenance
   decision made first.

## Loose ends noticed while scoping

- One moment has a malformed `blobPath` (grouped as `2026080` rather than a
  date directory). One row out of 55,313; noting it, not chasing it.
- `chevronString` exists for only 1,640 moments, all July-onward. If the
  originating chevron matters at look time, that's a much thinner seam than
  renderPrompt and should be scoped separately rather than assumed.

---

# Rob's rulings — 2026-08-09

## Identifiers: all three, always, above the image

**Ruled.** momentId, pool cid, filename — all three visible above the current
frame, so nothing requires opening the PNGInfo panel. The order is a hierarchy,
not a list: momentId is what everything gets specced against going forward, the
cid is what actually identifies a moment today, the filename is vestigial but is
what's really in use.

**Measured:** `copia:momentId` appears **zero** times across 55,456 moments. Not
sparse — absent. The graph today is the XMP riding on the images, and the XMP
has never carried a momentId.

**Ruled:** show the row anyway, hardcoded `n/a` is fine, "I just want SOMETHING
there to say: this is the way it is supposed to be."

**Why that's right, recorded so it survives:** an empty labelled slot keeps the
gap visible. Leave the row off and the filename silently becomes the identifier
by default — everyone builds against it, everyone says it out loud, and in three
months the vestigial thing is load-bearing and nobody remembers deciding it.

**One open transitional idea, and my recommendation against it.** Rob floated
stamping a momentId into the XMP by copying the pool cid into it — deliberately
duplicated — as a bridge, while noting it may be unnecessary. My argument
against: the moment that value is written, `momentId` means two different things
(a real identifier, and a copy of a different identifier wearing its name) and
nothing on the outside can tell which one you're holding. When real momentIds
arrive, 55,000 moments already claim to have one. That is the same failure as
writing legacy `parameters` text into `renderPrompt`, and the same failure as an
unmarked generated frame in a family archive: **a value that has lost the story
of where it came from.** An honest `n/a` on screen costs nothing and lies about
nothing. If a bridge value is needed later, it should carry its own predicate or
its own provenance, never borrow a name it hasn't earned.

Future direction (blocked on capacity, not design): momentId becomes a copia
graph thing, with each moment linked to a panId.

## Review: a list panel, not links, not a review page

**Ruled.** No `copia://` scheme — "that's just a thing users would have to do
that sucks," and correct: it's per-machine setup that fails silently for anyone
who skipped it. No browser links either, since her messages arrive in a terminal
and every click strands a tab.

**The shape instead:** Selkie sends a list *into the UI* with a cosee command;
the panel renders the items; clicking one puts that image on the shared window.
Zero tabs, zero OS setup, entirely inside the app we already run.

**One architectural note:** it should be a NEW panel rather than an addition to
the cosee panel. The cosee panel is byte-identical to the hook text by explicit
design — one string built once, handed to both the familiar's turn and the UI,
"nothing to trust, only to read." A clickable list is not that string, and
putting it there would quietly break the guarantee that the two surfaces show the
same thing. Separate panel, guarantee intact.

**The principle behind it, in Rob's words, worth keeping:**

> "Light functional UI, mostly controlled via familiar, with full visibility to
> what the familiar is seeing and doing via cosee UI panel updates."

## Look-time payload: the three named fields, for now

**Ruled.** Intent prompt (chevron, when used) · post-render caption (qwen) ·
render prompt (what actually reached the diffusion model). Same content into the
cosee panel — which is free, since the composer already builds one string for
both destinations.

**Partly overruled, correctly.** I called the region/pose data junk when arguing
against shipping the whole 16 KB XMP. Rob's counter: sam3 and pose data are a
*text-only representation of what is in the image*, which is exactly what you'd
want before paying for an image read — and a costly image read arguably wants
the XMP anyway. That's a better reason than my objection was. Deferred only
because those features are currently unreliable, not because the idea is wrong.
Revisit when sam3 is healthy.

**Coverage warning:** chevron exists for 1,640 moments, all July-onward. The
intent-prompt row will be blank most of the time — correctly, since it's only
present when a chevron was used.

## Still open

The Day-114 minimal-hook ruling. The list panel and the on-screen identifiers
don't resolve Selkie's original friction: she receives a bare unlabelled cid each
turn and cannot tie "this image here" to a filename anyone can say out loud.
Smallest amendment that fixes it: label the identifier, add the filename, leave
everything else to visible pulls.

---

## Deferred, deliberately: "how do I know when my render landed?"

**Found the same day, not built.** `coquette` hands back a ticket id and nothing
in copia can ever ask about that ticket again — `PoolQueue` has one method that
matters, `enqueue`. Throw, no catch. So a Familiar wanting to see her own output
improvises a shell loop over the blob directory, which is unnamed, unlogged,
invisible in the cosee panel, and different every time it's written.

Two possible shapes were costed:

1. `cosee watch [--for N]` — copia-only, subscribes to the SSE control stream the
   server already broadcasts on. Genuinely push; no polling anywhere.
2. `coquette wait <ticket>` — ticket-exact, but needs a Door endpoint for queue-row
   state. **Rob: not building this in Pool.**

The real difference between them: counting renders can only ever time out, so a
wedged render server looks exactly like a slow one. Ticket state can say *failed*.
Same shape as everything else this week — the failure was never the absence, it
was the silence.

**Rob's call, 2026-08-09: wait until it becomes an issue again.** It surfaced on a
day Iris went unhealthy mid-session, and the render server has been flakier
historically than it has been lately, so the friction may have been bad timing
rather than a standing gap. Revisit on recurrence, with this note as the prior.

**Interim discipline (th34's, no code required): no polling loops.** Fire, do
something else, and check once with a single command when the answer is actually
needed. A loop that watches a directory is a worse version of looking.

---

## Correction carried forward, at Selkie's request

Capital `AND` and `BREAK` are the **confirmed** SDAPI operators. Ordinary
capitalisation elsewhere is **unmeasured** — Rob pushed back on turning "don't
shout" into a rule nobody has tested, and she asked that her own first draft not
propagate. Recorded here so it doesn't.
