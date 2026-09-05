# Place fields for the walkable map

**2026-09-04.** Written for one specific project: the *Walking through an outdoor place* Scenario,
where the camera follows her out of one place and into the next. **The list is deliberately short.**
Everything proposed here is required by that Scenario; everything the audit found that is *not*
required by it is listed at the bottom under what was deliberately left out.

Evidence: a full read of all 65 Place documents, 2026-09-04.

---

## The headline: `relatedToId` already IS the connection, and most of its Place-to-Place values are wrong

**Correction, 2026-09-04, from Rob.** An earlier draft of this document recommended
`copia.Place.connectsToPlaceId`. **That field is deprecated. Do not use it.**

> **`relatedToId` is the connection.** Two Places related by `relatedToId` are connected. There is no
> second relation to mint and no new link field to add.

And the corollary, which is the part that changes everything below it:

> **`relatedToId` is for graph-structural links only.** A link recorded because two places rhyme in
> mood, share a light recipe, sit in thematic opposition, or share a lineage **is a misuse.** Those
> belong in the document body as ordinary markdown links.

### What that means for the data as it stands

There are **159 Place-to-Place `relatedToId` references, forming 95 distinct pairs.** Every place has
at least one. **Eight of those 95 are real routes. That is 8.4%.**

Under the correct reading, the other **87 pairs are not "a different kind of true". They are false
claims of connection**, and the map currently asserts eighty-seven routes that cannot be walked.

An audit of all 65 documents found the wrong links fall into four kinds:

| what the link actually records | where it belongs |
|---|---|
| mood rhyme — two warm rooms in different buildings | a markdown link in the body |
| light-recipe rhyme — the same warm-left / cool-right setup in two places | a markdown link in the body |
| thematic opposition — fire against water | a markdown link in the body |
| lineage — a room whose floor carries a Being's skin marking | a markdown link in the body |

**The heavily linked nodes are thematic hubs, not junctions.** One place carries fourteen
`relatedToId` connections and **not one of them is a view.**

**And the errors run both ways.** Two of the ten real sightlines the audit found are pairs
`relatedToId` does not record at all — both inside the same glass building. So the field is
simultaneously over-claiming routes that do not exist and missing routes that do.

### What a Place-to-Place `relatedToId` should mean

> **You can walk from here to there, and you can see where you are going before you set off.**

Both halves, as one condition:

- **Walkable.** A body with weight on ground can get from one to the other on foot.
- **Visible.** It is possible to write an honest sentence, set in the first place, naming something
  belonging to the second as visible from where she is standing.

**Shared aesthetic is not a connection. A shared light recipe is not a connection. Being in the same
building is not a connection unless you can see across it.**

### The migration this implies

**87 pairs to demote from `relatedToId` to markdown links in the body, and 2 real routes to add.**
Nothing is deleted — every one of those links records something true, and the body is where it goes.
This is mechanical, it is large, and it should be done as one deliberate pass rather than
opportunistically, so that at the end of it a Place-to-Place `relatedToId` means exactly one thing.

## Two new fields, and only two

### 1. `copia.Place.placeExposure` — a strict enum

`outdoor` · `threshold` · `indoor`

- **`outdoor`** — open to the sky, no ceiling over the main space.
- **`threshold`** — the joint: a porch, a terrace, a colonnade, a covered walkway, a room with one
  whole wall open.
- **`indoor`** — enclosed.

**The system that breaks without it:** the map's whole topology. Outdoor places form the walkable
network; indoor places hang off it and cannot chain, because you cannot see the next room from inside
this one — the wall is in the way. **Without this field there is no way to ask for the network.**

**The `threshold` value is the one doing the real work.** It is where indoor attaches to outdoor, and
it is the only place an indoor room can join the walk at all. A two-value enum would collapse exactly
the joint the map is made of.

**Measured distribution:** 20 outdoor, 8 threshold, 37 indoor.

### 2. `copia.Place.placeCrossing` — a strict enum

`through` · `terminal`

- **`through`** — the space has a far side. You can walk in, cross it, and leave a different way.
- **`terminal`** — you arrive and leave the same way.

**The system that breaks without it:** a walk needs somewhere to walk *from* and somewhere to walk
*to*. A terminal place gives the first act nothing to do, and cannot sit in the middle of a chain —
only at an end. **This is what decides whether a place can be a link in a long walk or only its
destination.**

**Measured distribution:** 40 through, 25 terminal.

---

## What was deliberately left out

The audit surfaced six more things the documents do not record. **None of them is required by the
walking Scenario**, so none is proposed. They are written down so the same ground is not re-covered.

1. **Whether a body has weight on ground here at all.** Four places have no floor — open water,
   fully submerged stacks, a body suspended inside a force sphere, a sprung membrane inside a
   machine. For those, `placeCrossing` has no meaning and I gave it a value only so the table would
   be complete. **Not needed: those places are not on the walk.**
2. **Whether the place is reachable on foot from anywhere.** A moving train, low orbit, a single
   cumulus cloud, islands hanging free in air. **Not needed for the same reason** — they will simply
   never carry a `connectsToPlaceId`, and their absence from the network is the correct answer.
3. **A parent structure and a position within it.** Eight places say they are part of one glass
   building; nothing says which wall, which level, or what adjoins what. **This is where most of the
   corpus's undiscovered sightlines are hiding.** It is real and it is worth doing — and it is a
   second project, because it needs the building itself to become a document.
4. **Whether a place is somewhere you stand IN or a thing you stand AT.** One "place" is a darkened
   alcove holding a single panel at arm's length; another is a doorway rather than a space.
   `placeExposure` guesses at these. **Deferred:** it is a real distinction, and it does not block a
   walk between two outdoor places.
5. **Whether a boundary is passable.** One room's far wall is a living membrane that a poppy has come
   all the way through. Whether a body can is never stated, and that single fact decides whether the
   room is terminal or a door onto a field. **Deferred:** one case.
6. **Which part of a large extent is the place.** Two desert places are a mile-wide flat with one
   small structure on it, and nearly all the described action happens at the structure. **Deferred:**
   the walk handles this by naming what she is passing close to, which is the standing rule anyway.

---

## Recommended order of work

1. **Add the two enums.** They are cheap, they are strict, and the audit has already produced a value
   for all 65 documents.
2. **Demote the 87 non-route `relatedToId` pairs to markdown links in the document bodies.** They
   record something true; they do not record a route. One deliberate pass, not opportunistic.
3. **Add the two real routes `relatedToId` is missing**, both inside the glass building.
4. **Confirm the two flagged sightlines by eye** — in each, the thing seen is genuinely described, but
   the place it belongs to is inferred rather than named. A person should rule on those before they
   are recorded as routes.
5. **Then run the walk**, and let the Scenario decide whether a recorded connection is real. A link is
   a claim; a walk that reads as one continuous movement is the proof of it, and one that reads as two
   sets cut together says the link was a feeling.
