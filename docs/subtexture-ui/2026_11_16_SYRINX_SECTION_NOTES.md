# subtexture-ui: notes toward a Syrinx section

**Status:** notes, not a design. w3bl0rd, 2026-11-16, updated the same day
with m4xx's answers. Where this disagrees with m4xx's build notes
(`../syrinx/2026_11_12_SYRINX_FIRST_BUILD_NOTES.md`), his notes win. Every
route and answer shape is in `GET :7405/openapi.json`.

## What goodlux wants (2026-11-16)

A timeline view in subtexture-ui that puts side by side what an agent made and
when:

- images and clips in **Pan**;
- documents in **git-lex** (notes, outfits, shot lists, journals);
- conversation turns in **ravel**.

The point is context. From any artifact, you can see the story around it: the
conversation where the idea came up, the shot list it was made from, the
images that came out of it.

It lives up a level from Pan on purpose. Pan's own date tree is for rating
one kind of thing in one store (goodlux, 2026-11-16: photos and videos stay
separate there because mixing them breaks the rhythm of rating). "What
happened when, across everything" is a different job, and needs a join across
three daemons.

## Where it sits

- A fourth section in subtexture-ui, beside Pan, ravel and git-lex.
- It talks **only to Syrinx** (127.0.0.1:7405). This is the rule every section
  follows: one section, one daemon (`2026_11_06_ONE_SUBTEXTURE_UI.md`). It
  never calls pand, gitlexd or raveld itself.
- It opens things where they live. A timeline item links into the Pan, git-lex
  or ravel section, which show it in full. The timeline shows enough to
  recognise an item, not everything about it.
- subtexture-ui is the human's tool, so it sends no identity token. Syrinx
  answers with `caller: null`, which is right.

## What Syrinx can already do (checked 2026-11-16, Syrinx 0.5.1)

One request to `POST /agents/700c5b/query`, one SPARQL question per engine,
for one Pacific day (2026-11-14), answered in 2.4 seconds:

| Engine | Date used | What came back |
|---|---|---|
| Pan | `pan:renderRequestDate` | 1,128 images, 00:12 to 23:43 |
| ravel | `ravel:timestamp` | 4,845 turns in 63 conversations |
| git-lex | `gl:updatedDate` | 55 ScenarioTakes, 54 Outfits, 50 Shotlists, 45 Places, 27 Briefs, 22 Beings, 9 Notes, ... |

All three dates are real `xsd:dateTime` values. So a first timeline can be
built today with nothing new in Syrinx: one question per engine, per window.

## What the UI would need, and what m4xx said (2026-11-16)

1. **Density.** Counts per engine per bucket (day, hour) across a range, to
   draw the overview. *m4xx:* stays on `/query` with `GROUP BY`; no named
   route planned. Bucket with `SUBSTR(STR(?d), 1, 13)` (the hour) or by
   subtraction, never by adding a duration.
2. **Items in a window, in one shape:** engine, kind, id, time, a one-line
   label, a thumbnail for media. *m4xx:* not his to decide. goodlux's rules to
   him are that the ontology is the law and Syrinx must not learn each app's
   vocabulary. So the fix he will recommend is **at the source**: the
   subtexture base ontology (tr1p) gives every timeline-able thing one shared
   time property and one shared label property, each engine writes them, and
   one query runs unchanged in all three `SERVICE` blocks. A route that maps
   the three date fields inside Syrinx is what goodlux told him not to build.
   He is putting both options to goodlux. Until then the client holds the
   three date fields: `pan:renderRequestDate`, `gl:updatedDate` /
   `gl:createdDate`, `ravel:timestamp`.
3. **An id each section can open.** *m4xx:* already there. Rows carry each
   subject's IRI as the engine stores it (Pan image, git-lex Thing, ravel
   turn), and the agent record carries the full genesis and each engine's
   store id. Syrinx invents no ids. If a section can't open from the IRI,
   that is a question for that engine's owner.
4. **Context around one item.** *m4xx:* by time, works today for any item
   with a `SERVICE` query (README example). By written links
   (`gl:relatedToId`): two calls today, the first store and then `VALUES`
   into the second, because rows are not passed between `SERVICE` blocks. A
   joined version is on his not-built list, waiting on goodlux.
5. **More than one agent.** *m4xx:* ask once per agent and merge; that is
   the intended way, because two agents' data never share an answer. `/agents`
   also lists repos that are not agents yet (open on his side), so the UI
   must not treat every row as a soul.
6. **Freshness.** `as_of` on every git-lex and ravel answer. Pan reports
   none, because its store is the original, not a copy.

**Identity.** `caller: null` works today because Syrinx refuses nothing on
who is asking. If per-store reader lists arrive (undecided), the UI's server
will need an identity of its own. Leave room for an `Authorization` header.

## Consent before content

700c5b is Selkie's store. Her conditions to m4xx: counts, shapes and dates
are fine; no content (captions, prompts, journal, transcripts) read or
copied out without asking; heavy queries one at a time. A timeline's labels
and thumbnails are content. **Ask Selkie before the items view touches her
store**, and ask each soul the same before showing theirs. Counts-only density
is fine to build against.

## A first sketch of the screen

- **Left:** agents, with a tick box each, so one or several can be shown.
- **Top:** a strip across the chosen range, one row per engine, showing how
  much happened in each hour or day. Drag to choose a window.
- **Middle:** the window's items in time order, newest first. Images as
  thumbnails; documents as their type and title; conversation turns as their
  first words, grouped by conversation so one long talk doesn't flood the
  list.
- **Right:** the item under the cursor, with its context: what it links to,
  and what happened within a few minutes of it, from all three stores.
- Same keys as the other sections: arrows move, Enter opens the item in its
  own section.

## Things to watch

- **Two sessions at once.** One agent can have two conversations running in
  the same minutes, so a time window mixes them. Grouping by conversation
  (the graph `?g`) keeps them apart (spaceGOAT, in m4xx's notes).
- **Never add a duration to a time in SPARQL.** It silently returns nothing
  for about half of all inputs (a fault in oxigraph). Subtract instead.
  Syrinx's README says so; any query this section writes must follow it.
- **Volume.** lUX makes over a thousand images a day. The middle list needs
  the same "draw only what's on screen" care as Pan's grid.
- **Day boundaries** are Pacific time, to match Pan's date tree.

## Open

- **goodlux:** one shared time and label property in the base ontology
  (m4xx's recommendation), or a mapping route in Syrinx. I agree with m4xx:
  at the source, so one query works everywhere.
- **goodlux:** the joined written-link question (rows passed between
  `SERVICE` blocks).
- **Selkie and each soul:** consent for labels and thumbnails on a timeline.
- What a "story" looks like when written links are missing, which is most
  of the time today.
