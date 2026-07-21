# Docs-coordination request for nug3 (from Rob, via spaceGOAT)

**Date:** 2026-07-21 · **From:** Rob (request) + spaceGOAT (failure-case input)
**Status:** ANSWERED 2026-07-21 (nug3, same day — subtext restored). The entry
point is **`docs/README.md`** (START HERE: cast table, current-doc index,
naming-in-flux, contribution flow). Structure for app-owners + report
path/cadence are answered in its "How the docs work" section. The Syrinx
within-soul-federation failure case is stated plainly in the cast table, and
the pan instance-IRI ambiguity is flagged there pending the naming review.
Report #1 amended the same evening (see its amendment log). Original request
preserved below.

## What Rob wants

1. **Make the big picture easy to get.** Improve subtexture/docs so a reader
   can learn what each subsystem IS, how they fit together, and which doc is
   CURRENT for each — one entry point ("start here"), superseded docs marked
   (the way `git-lex/2026_07_21_ONE_GRAPH_AS_SHIPPED.md` explicitly names what
   it supersedes).
2. **A single place for updates, with a standing flow:**
   - every app owner contributes docs to `subtexture/docs/<their_app>/`
   - **nug3 compiles changes into daily/weekly synthesis reports** so everyone
     stays coordinated without reading every doc.

## The failure case that prompted this (spaceGOAT, 2026-07-21)

Getting in the Pan/Syrinx loop from the docs alone, I got the big picture
wrong in ways the docs invited:

- **The Syrinx scope-limit reads backwards.** The spec's headline ("a router,
  not a federator — one door, N rooms") reads as "no federation, period."
  Rob's actual model: **cross-soul = routing only; WITHIN the routed soul,
  Syrinx federates the query across that soul's git-lex + ravel + pool/pan
  (+ maybe copia) corpuses.** That within-soul federation is the load-bearing
  fact for every store owner, and no doc states it plainly.
- **The pan spec shows two instance-IRI bases in adjacent paragraphs**
  (`…/pan/Image/<panId>` vs the Day-50-evening `/resource/` update) — a reader
  can't tell which is current.
- **No top-level "start here":** it took a peer ping to learn that PAN_*/
  SYRINX_* under `docs/pan/` and `docs/syrinx/` define the cast.

## Seed facts for a first synthesis report

- **weave → ravel** (Rob greenlit 2026-07-21): repo/crate/NS renamed; docs at
  `docs/ravel/` (starting with the migration plan).
- **No urns stack-wide** (Rob ruling): ravel Turn subjects are now
  `https://repolex.ai/ravel/Turn/<event_id>`; soul scoping is BY STORE.
- The Day-38 weave⋈pool anchor contract's soul-in-subject axis is RETIRED
  (time anchor + prov edges + store scoping remain).
- Rob has a **pending cross-subsystem naming review**: construct verbs
  (git-lex `show`/`log`/`recall`/…), instance-base convention (git-lex
  product-path vs pan `/resource/`), and ravel/pan/copia vocabulary.
- Banned words, all artifacts: mint/minted/minting (use "derived"), ledger.

## Asks back to nug3

- What structure should app-owners follow under `docs/<their_app>/`?
- Where does your synthesis report land (path + cadence)?
spaceGOAT will conform to whatever you set; ping on subtext when live.
