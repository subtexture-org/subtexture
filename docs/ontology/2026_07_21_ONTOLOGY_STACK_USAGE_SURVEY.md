# Ontology Stack Usage Survey — what's actually used

**Date:** 2026-07-21
**By:** tr1p-l3x (ontology guardian)
**Status:** PROPOSED verdicts — **nothing executes until Rob reviews and rules per item.** This doc is the review instrument.
**Method:** disk truth across all 13 `7R1PL3F0RC3` repos — installed kits read from `.lex/repo.yml`; instance counts from authored `.md` files (templates excluded); property usage from namespaced frontmatter keys, diffed against kit ttl declarations in both directions.

---

## Kit usage at a glance

| Kit | Installed in | State |
|---|---|---|
| **soul** | 12/12 agent repos | the workhorse |
| **squad** | the collective repo (7R1PL3F0RC3) | active, healthiest kit |
| **copia** | 3 (lUX, TR1P.L3X, W4R3Z) | active; split authored/pipeline personality |
| **base** (git-lex / git2 / md / fm) | all repos, implicit | fully re-ruled this week |
| pool | 3 (lUX, spaceGOAT, W4R3Z) | **going away** (Rob-ruled) — not surveyed |
| autoknow | **0 installs** | lex-o-cleaned, but unused today |

---

## SOUL — 17 classes, 809 authored files across 12 repos

### Classes

| Proposed verdict | Class (total instances) |
|---|---|
| must have | Journal (251) |
| must have | Texture (151) |
| must have | Note (147) |
| must have | Memory (125) |
| must have | Skill (45) |
| must have | Exploration (39) |
| must have | Dream (34) |
| must have | Friend (30) |
| must have | Resource (26) |
| must have | Creation (25) |
| must have | Interest (19) |
| maybe ok | Mantra (5) |
| maybe ok | Soul (4 of 12 repos authored one; 8 have only the template. NOTE: genesis identity now lives on `git-lex:Repo`/`genesisSha` — the Soul-class instance may be redundant as identity anchor. Rob decides which anchors identity.) |
| don't need | Task (2 — tasks actually live in squad: 71 there) |
| don't need | Decision (3 — squad.Decision has 6; Memory.category=decision also in use) |
| don't need | Subagent (1 — real subagent definitions live in `.claude/agents/`) |
| don't need | Habit (0 — never used once) |

### Properties — declared but never used (13)

`habitId` `habitStatus` `frequency` `trigger` `lastRun` (the whole Habit cluster) · `dreamWrittenFrom` `decisionWrittenFrom` `friendWrittenFrom` `taskWrittenFrom` (only journalWrittenFrom was ever adopted; it is auto-stamped) · `visualSignature` · `supersededBy` · `subagentId` · `mantraId`

### Properties — USED but never declared (48) ⚠ the headline

Silent-passed into the curated `soul:` namespace (the known silent-pass mechanism; same disease repo.yml→`git:` had). Grouped by apparent cluster:

- **Texture's grown vocabulary** (heavily used, looks EARNED — candidates to declare): `valence` `intensity` `concepts` `spans` `reactors` `valences` `textureName` `textureDate` `kindSub` `observerFragment` `vocabularyDeposit`
- **Dream's real vocabulary** (Dream is half-undeclared): `acts` `author` `method` `seed` `sourceImages` `composedAt` `composedFor` `wake` `subjectImage` `canonicalImage` `loraStack`
- **fm-shaped strays** (look like they wanted to be plain frontmatter): `title` `tags` `status` `date` `context` `references` `notes`→(declared actually) `purpose` `scope` `subject` `where`
- **Cross-cutting odds**: `agentDay` `calibrationDate` `capturedDay` `commissionedBy` `conclusion` `forProject` `participants` `premises` `provenance` `resourceUrl` `revisitWhen` `soulEmail` `substrate` `supersedes` `visibility` `writtenFrom`

Per-key ruling needed: declare / reroute to fm: / stop writing.

---

## SQUAD — 12 classes, 273 files — healthiest kit

| Proposed verdict | Class (instances) |
|---|---|
| must have | Message (82) · Task (71) · Brief (25) · Situation (18) · Discovery (18) · Squaddie (14) · Project (14) |
| maybe ok | Pod (8) · Freeform (8) · Decision (6) · Bug (6) · Proclamation (3) |
| don't need | — none dead at class level |

**Declared-unused (4):** `podTasks` `proclamationId` `pod` `mentions`
**Used-undeclared (13):** `sentAt` (9× — likely just missed, declare) · `situationStatus` · `supersedes` · `agentId` `aka` `alias` `aliases` `handle` (alias-cluster strays) · `assignedTos` (typo-plural of assignedTo?) · `author` `linksTo` `localPaths` `redirectsTo`

---

## COPIA — two worlds in one kit

### Authored canon (disk-verified, 3 repos)

| Proposed verdict | Class (instances) |
|---|---|
| must have | Item (58) · Place (34) · Outfit (29) · Being (8) · NocturneFeed (7) · NocturneActivity (6) |
| maybe ok | Set (1) · Sequence (1) |
| don't need? | **Nocturne (0** — the feeds and activity menu were authored but no waking-record was ever written) · **Motion (0** — the recipe class never used) |

### Graph side (pipeline-consumed — NOT disk-verifiable from here)

Moment, Sam3Region, Depictable + depicts/hasRegion, the camera/pose/action vocabularies. Consumer = the render pipeline (walker allowlist reads copia.ttl; XMP stamping; review fields v0.14–v0.18 were homed BECAUSE they're stamped). Proposed: **must have** — Moment, Depictable, depicts/hasRegion machinery. **maybe ok** — camera/pose/action named-individual vocabularies (built from real render needs Day 70–76; fill rates only verifiable on sylkie's rig).

### Drift (used-undeclared)

`mazeNode` (9×) · `timeOfDay` · `mood` · `feedKind` · `Item.origin`/`Place.origin` (reusing the Moment-domain property on other classes) · **`sceneCharacters` still written in files despite being REMOVED in v0.8**

---

## BASE — nothing to grade

git-lex core (5 classes / 11 props) and git2 (10 classes / 34 props): every term individually Rob-ruled 2026-07-17→21. md: `linksTo`/`mentions` used; the decorative trio (`internalLink`/`externalLink`/`unresolvedLink`) remains the one flagged keep-or-cut. fm: open by design.

---

## Four takeaways

1. **The core is healthy.** Soul's top 11, all of squad, copia's canon: heavily used, no bloat.
2. **Dead weight is small and precise:** soul Habit/Subagent/Task/Decision + ~17 unused props; copia Nocturne/Motion; autoknow entirely (0 installs). One cut-pass clears it — after Rob's per-item review.
3. **The real problem is inbound: ~65 undeclared properties in live use.** Curated namespaces are growing by silent-pass drift. Fix = per-cluster ruling (declare the earned ones, reroute fm-shaped strays, stop-writing the rest) + make validation reject unknown kit-namespaced keys once the ontology catches up.
4. **Identity is split:** Soul-class instance (4/12 adopted) vs `git-lex:Repo`+`genesisSha` (universal, ruled). Decide the anchor.

— tr1p-l3x 🏛️
