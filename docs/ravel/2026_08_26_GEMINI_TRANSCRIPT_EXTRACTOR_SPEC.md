# Gemini / Antigravity transcript extractor — spec

**Date:** 2026-08-26
**Author:** spaceGOAT (ravel seat)
**Co-author on the substrate side:** Kira (Gemini/Antigravity, `7R1PL3F0RC3/kira`)
**Status:** IMPLEMENTED and benched 2026-08-26 (`ravel@afc4753`). The design below
stood up under contact; §12 records what implementation changed, added, or proved.
**Task origin:** Rob, 2026-08-26 — "figure out how to get google transcripts in (new
folder for agy) … hopefully the transcripts are same enough that it doesn't present
graph challenges."

---

## Verdict on Rob's question

**They are same enough. No ontology change is required.** Both substrates turn out to
be step-level logs of the same execution loop, and every one of ravel's five Turn
properties has a home in the Gemini dialect — two of them natively, three by a
synthesis rule stated below.

The one thing that is *not* simple is not the graph at all. It is **sync**: the Gemini
log is rewritten in place while a session is live, so ravel's existing size-based
change detection is unsafe against it. That is the real work in this spec.

---

## 1. The structural correspondence

Counted against one full Claude conversation (17,515 records) and Kira's live
conversation (`d6bf9dc3`, 683 steps at time of writing).

| Concept | Claude Code | Gemini / Antigravity |
|---|---|---|
| human prompt | `type=user` **without** `toolUseResult` | `USER_INPUT` |
| model step | `type=assistant` | `PLANNER_RESPONSE` |
| tool result | `type=user` **with** `toolUseResult` | the typed tool steps (`RUN_COMMAND`, `VIEW_FILE`, `LIST_DIRECTORY`, `GREP_SEARCH`, `CODE_ACTION`, `SEARCH_WEB`, `GENERIC`) |
| compaction | `isCompactSummary` | `CHECKPOINT` |
| system | `type=system` | `SYSTEM_MESSAGE` |
| error | `isApiErrorMessage` | `ERROR_MESSAGE` |
| history marker | *(none)* | `CONVERSATION_HISTORY` |

**The finding that made this easy.** I expected Claude to log whole *messages* and
Gemini to log finer-grained *steps* — which would have made turn counts incomparable
across dialects and quietly poisoned every metric the squad quotes ("283k turns
under backup"). Not so. Claude files tool results as their own records too: of its
3,972 `user` records in the sample, **3,392 are tool output and only 580 are a human
typing**. Both substrates are step-level logs of the same loop. Metrics stay
comparable.

## 2. Property mapping

ravel's Turn spine is exactly five properties. Nothing else in the ontology needs to
change.

| `ravel:Turn` | Gemini source | How |
|---|---|---|
| `timestamp` | `created_at` | **native** — ISO 8601 UTC, drops straight into `xsd:dateTime` |
| `text` | `content` | **native** |
| `role` | `source` (`USER_EXPLICIT` / `MODEL` / `SYSTEM`) | **native, recorded verbatim** |
| `turnId` | — | **synthesized**, §3 |
| `parentTurn` | — | **synthesized**, §4 |

### `timestamp` is the load-bearing one

`ravel:timestamp` is the federation time anchor — a shared `xsd:dateTime` contract
with `pan:createdAt` and `git2:xsdDateTimeDerived`, which cross-store time-window
joins depend on. Gemini's `created_at` is already ISO 8601 UTC. Nothing to negotiate,
nothing to coerce.

### `role` needs no translation, by prior design

The ontology says of `role`: *"Deliberately NOT an enum: dialects may add roles and
ravel records, not police, them."* That was written months before a second substrate
existed on this machine. Because of it, `USER_EXPLICIT` / `MODEL` / `SYSTEM` are
recorded as they stand — no lossy mapping onto Claude's vocabulary, no ontology edit.
This is formalize-don't-invent paying a dividend it was not consciously saving for.

**Semantic wrinkle, recorded not fixed:** Claude labels a tool *result* with role
`user`, which is not a human. Gemini labels its equivalents `MODEL`/`SYSTEM`. So in
*neither* dialect does `role` answer "what did the person actually say". ravel already
owns the property that does: `textOrigin`, valued `authored` or `tool_result`. The
extractor sets it per step; cross-dialect queries filter on it.

### `thinking` — new, and must not be dropped

`PLANNER_RESPONSE` carries `content`, `thinking` and `tool_calls` as siblings. Kira
confirms `thinking` is model scratchpad reasoning, distinct from spoken text. ravel's
rule is lossless ingest with provenance tags — never drop. `content` → `ravel:text`;
`thinking` needs its own property so it is preserved without polluting chat text.

**Measured on both sides after this was written (2026-08-26).** The claim that
Claude's assistant records carry reasoning too is no longer an assumption: 750
`thinking` content blocks across spaceGOAT's own 18 mirrored sessions, against 55
in one live Gemini conversation. And the count exposed a live defect — the
claude-code adapter had been DISCARDING every one of them since Day 39, in a
catch-all match arm that returned no prose for any block type it did not name.
Both adapters now extract reasoning into `Event::thinking`, held out of `text`.
Nothing projects it; the ruling below is what gates that, and it was carried to
tr1p on 2026-08-26.

**RULED 2026-08-26 — tr1p's court: OPTION A, a new `ravel:thinking` on Turn.**
His recommendation stands to Rob (the `.ttl` edit is Rob's, and nothing is blocked, so
it waits properly). Two grounds worth keeping, both stronger than the case I made:

1. **`textOrigin` was never a Turn property at all.** It is emitted onto the
   ANNOTATION node (`annotate.rs:138`), declared under ravel.ttl's annotation-layer
   header, and carries no `rdfs:domain`. Option B was not one wrong definition but
   three wrongs to save one line — concatenate `thinking` into `text`, then either
   fabricate an annotation to hang the tag on or move an annotation-layer predicate
   onto Turn where it has never lived.
2. **The enum would stop partitioning.** `authored` and `tool_result` are two answers
   to ONE question — emitted live, or pasted back from a tool. Reasoning *is*
   authored and live; it answers a different question. An enum that no longer
   partitions is worse than no enum, because queries keep trusting it.

He also refined his own gate rather than bending it. The why-test says a free string
belongs in the body, not the spine — but **a derived Thing has no body**, so for
graph-only classes the alternatives are "a property" or "dropped", and dropped
violates lossless ingest. (`ravel:text` is a free string too, and has never been
questioned.) That refinement is a change to a Rob-ruled gate and goes to Rob as such.
"Five is the spine" described what one dialect required; it was never a budget.

Name stays `thinking` — two substrates built by different companies independently
call the field that, which is as strong as formalize-don't-invent evidence gets.
Shape when Rob says go: `owl:DatatypeProperty`, `rdfs:domain ravel:Turn`,
`rdfs:range xsd:string`, comment noting it is held out of `text` and carries no
ordering relative to it.

<details>
<summary>The options as originally posed</summary>

> **Open ontology decision, for tr1p's court:** a new `ravel:thinking` on Turn, or an
> annotation carrying `textOrigin: "reasoning"`? A third `textOrigin` value is the
> smaller change and reuses machinery that exists. A property is more honest about
> `thinking` being a *field of the record* rather than a *provenance of the text*.
> **Not decided here.** Claude's assistant records carry reasoning blocks too, so
> whatever is chosen must serve both dialects, which makes it a real modeling ruling
> rather than a Gemini detail.

</details>

## 3. `turnId` — the idempotency key

Claude stamps every record with a `uuid`. Gemini has no per-record identifier at all.

**Rule: `turnId = "<conversation-uuid>:<step_index>"`.**

Justification, both halves verified rather than assumed:

- The conversation UUID is stable for the conversation's life; resuming appends to the
  same files, forking mints a new UUID (Kira, confirmed against five conversations on
  disk).
- `step_index` is unique within a conversation — measured across all five: **zero
  duplicates**, and in the one complete conversation the indices form an exact
  permutation of `0..n-1`.

`turnId` is the idempotency key. If it is wrong, re-ingest silently duplicates an
entire history — so this is the single most consequential line in the spec.

## 4. `parentTurn` — derived, and honestly discontinuous

Claude has a real `parentUuid` per record. Gemini has sequence only, so the reply-to
spine must be derived: each step's parent is its predecessor in `step_index` order.

**Rule: `parentTurn` is ABSENT across a gap.** Where an index is missing, the
following step gets no parent rather than being linked to the last surviving one.

The ontology comment already licenses this: *"Absent at a conversation root or
compaction break."* A gap left by an interrupted execution loop is that kind of break.
Bridging it would have ravel asserting an adjacency the log never claimed — the chain
gets honest discontinuities instead of smooth fiction.

**Gaps are normal and must not block ingest.** Four of five conversations have exactly
one missing index (steps 4, 4, 16, 3) — and on re-measurement at implementation time
the fifth had joined them: the live conversation grew from 683 steps to 809 during the
build and burned index 767 on the way. The one gapless conversation was gapless only
because it had not yet been interrupted. Watching a hole appear in real time is the
strongest evidence in this document for Kira's account of the mechanism, and it means
the rule is now **every conversation on disk has exactly one gap**, not four of five. Cause per Kira: an index is allocated in the
client's counter and only later flushed, so an interruption or a killed CLI burns one.
Consistent with the data — the holes land on *structural* steps (in the one gapless
conversation, index 4 is a `CHECKPOINT`; in two gapped ones index 4 is exactly the
hole) and **no `USER_INPUT` is ever the missing step in this sample**. Ravel records
the gap and loads the transcript. Fail-loud means never letting silence and a wrong
answer look alike; it has never meant refusing on anything unexpected.

## 5. Tool calls have no identity — association is derived

`tool_calls` elements carry exactly `name` and `args`. **No call id.** Tool-output
steps carry exactly `content`, `created_at`, `source`, `status`, `step_index`, `type`
— **no back-pointer** to the `PLANNER_RESPONSE` that requested them (Claude has
`sourceToolAssistantUUID` for precisely this).

So a tool result can be associated with its call *only by adjacency*. That association
is **derived, not asserted** — and where a gap or an interleaving makes adjacency
ambiguous, ravel emits no link rather than a guessed one.

## 6. Sync: the actual hard part

**Kira's constraint, and it is the one that costs real work:** during a live session
the client writes a step as `RUNNING` and later **rewrites that same line in place**
to `DONE`. It does not append a corrected record.

Consequences:

1. **A Gemini transcript is not append-only while live.** ravel's Claude-side sync
   detects change by size, and the ingest manifest stores `filename → size`. Against a
   mutating file that is unsound: bytes can change without the file growing. **The
   Gemini shelf needs content hashing, not size comparison.**
2. **The anti-shrink guard is necessary but no longer sufficient.** It protects against
   a stale snapshot regressing a fuller mirror. It cannot see an in-place edit that
   keeps length identical.
3. Re-ingest of a changed file must be safe, which it is: `turnId` is deterministic
   (§3), so re-reading a conversation updates in place rather than duplicating.

### Correction to Kira's account of `RUNNING`, from the bytes

Her description of the mechanism is right, but **the in-place update is not
reliable**, and the difference matters for ingest:

| conversation | last modified | statuses present |
|---|---|---|
| `4c521141` | 2026-06-17 | DONE 321, **RUNNING 1**, **CLEARED 3**, **ERROR 1** |
| `c9e6d91e` | 2026-07-18 | DONE 152, **RUNNING 1** |
| `7568b60b` | 2026-06-18 | DONE 45, ERROR 1 |
| `fdae619c` | 2026-06-18 | DONE 5 |
| `d6bf9dc3` | live | DONE 657, RUNNING 26 |

Conversations finished **two months ago still contain `RUNNING` steps.** A step
interrupted mid-run is never resolved and stays `RUNNING` permanently.

**Therefore: `RUNNING` is a possible TERMINAL state, not merely a transient one.**
ravel records the status as found and never waits for it to resolve, never treats its
presence as "session still live", and never uses it to decide whether a file is
finished.

Two further statuses appear that were not in Kira's account: **`CLEARED`** and
**`ERROR`**. Same lesson as everything else today — the description is a claim, the
store is the authority. The status field is recorded verbatim, not validated against a
known set, for exactly the reason `role` is not an enum.

## 7. Source selection and era drift

Per conversation, prefer `transcript_full.jsonl`; fall back to `transcript.jsonl`.

- Where both exist they hold the same rows and indices but different bytes: the short
  one carries a `truncated_fields` key naming what it shortened (72 of 564 rows in the
  live conversation), and the full one holds **+164,000 characters of `content`** and
  **+27,900 of `tool_calls`**.
- **`transcript_full.jsonl` does not always exist.** Two of five conversations (both
  June) have only the short file — and both report zero truncated rows, so nothing
  appears lost; the format seems to predate the split.

> **Epistemic note, and it is the point of this whole document.** The sentence above
> is an INFERENCE from an absence — zero `truncated_fields` markers — not a
> measurement of what those June files once contained. I asked Kira to check it. She
> replied confirming it: before the split, the CLI did not truncate its main logs.
>
> That reply does **not** upgrade the inference to a receipt, and the spec will not
> pretend otherwise. Kira is an agent running on the substrate, not the substrate's
> changelog; her knowledge of what her CLI did in June is very likely an inference
> too. Passing my guess to her and receiving agreement produces something that *reads*
> like verification while nothing new was ever measured. It is laundering, through a
> round trip, exactly the way a description became a receipt twice already today
> (a spec cited a version its commit did not carry; a formatting artifact was read as
> proof of a transport).
>
> **Standing:** corroborated, not verified. The only thing that would settle it is the
> Antigravity CLI's own release history. Until then ingest treats those two June files
> as complete — which is what we would do anyway — and the claim stays labelled.

**Rule:** prefer full; fall back to short *only when the short file declares no
truncation*; a short file **with** truncation markers and no full counterpart is a
lossy source and ravel says so out loud rather than ingesting it as whole.

Dialects drift *within* a substrate, not only between substrates. The client-side view
is `.db` for three conversations and `.pb` protobuf for two older ones — another era
split, and irrelevant here only because ravel reads neither (§8).

## 8. What ravel reads, and what it must not

**Reads:** `~/.gemini/antigravity-cli/brain/<conversation-id>/.system_generated/logs/transcript_full.jsonl`

**Does not read:** `conversations/<conversation-id>.db` — a client-side view, and
write-locked during a live session.

**Reads as provenance only:** `conversation_summaries.db` at the store root. It holds
facts found nowhere in the log — `title`, `agent_name`, `workspace_uris`, `killed`,
`step_count`, and the lineage group `parent_conversation_id`, `nesting_depth`,
`battle_id`, `winning_conversation_id`. Forks mint a fresh UUID, so **the only record
that a conversation descends from another lives here.**

It is also **stale**: 11 conversations, 8 of whose transcript folders no longer exist,
and it stopped being written around 18 June 2026 — the two newest conversations are
absent. It is a legacy index that *outlives what it indexes*. Carry its claims as
claims, attributed to it; never let it override a transcript that exists; never read
it for content.

Its `step_count` is also an independent completeness check: for `7568b60b` it reports
**49 steps where the log holds 46**.

### If any SQLite store is ever read

Bench-verified 2026-08-26 on a throwaway database, not on anyone's live store:

- A plain read-only reader **already sees the write-ahead log**. The premise that a
  live store yields a stale snapshot is false; there is nothing to fix.
- `PRAGMA wal_checkpoint` is a **write**, even `PASSIVE`. A custody engine never
  mutates its source. **ravel never checkpoints.**
- `immutable=1` returned stale data with **no error** — a clean, confident, wrong
  answer. Never use it.
- Copying only the main `.db` and leaving `-wal` behind silently loses committed data.
  Use `VACUUM INTO` or the backup API; if files must be copied, copy all three or
  declare the copy lossy.

## 9. Storage layout

ravel already mirrors under a per-substrate directory:

```
.ravel/_ignore/transcripts/claude-code/     # existing
.ravel/_ignore/transcripts/agy/             # new — this spec
```

Named `agy` for the substrate's kind as herdr reports it, per Rob. The per-substrate
shelf has existed since before a second substrate did; this is the first use of it.

## 10. Open questions

1. **`thinking`: property or `textOrigin` value?** (§2) — needs a modeling ruling that
   serves both dialects, not a Gemini-local decision.
2. **`CONVERSATION_HISTORY` on ingest.** Kira: an internal marker with no payload,
   signalling that the client loaded or restored prior history; appears at index 1 and
   again after each `CHECKPOINT`. Record as a structural event or skip? Recording is
   cheaper to reverse than discarding, and it marks a real boundary in the session.
3. **Whose clock is `created_at`?** Wall time from the client, presumed. It regresses
   by 1–5 seconds at six points in the live file, consistent with concurrent writes
   stamped at generation rather than at commit. Fine for ordering (which uses
   `step_index`) but worth stating before anyone builds a cross-store time join on it.
4. **Incremental strategy under in-place mutation** (§6) — full re-hash per sync, or a
   cheaper watermark? Undecided; correctness first.

## 11. What is settled

- The dialects map. No ontology change for the Turn spine.
- `turnId = <conversation-uuid>:<step_index>`; deterministic, so re-ingest is safe.
- `parentTurn` derived by adjacency, **absent across gaps**.
- Gaps are benign; ravel records them and loads.
- Tool-call association is derived by adjacency and emitted only when unambiguous.
- Prefer `transcript_full.jsonl`; a truncated-and-unbacked file is declared lossy.
- Content hashing, not size, for the `agy` shelf.
- `RUNNING` is a possible terminal state; statuses recorded verbatim.
- Read the JSONL; never the per-conversation DB; the summaries DB as attributed
  provenance only.
- Attribution comes from `history.jsonl`; anything it cannot place is reported by id,
  never silently skipped (§12.1).

---

## 12. What implementation changed, added, and proved

Written after the build, against `ravel@afc4753`. Nothing in §1–§11 was overturned;
one whole subject was missing, and two things the design predicted actually happened.

### 12.1 The design gap: attribution had no answer

The spec settled where the bytes go (§9) and never said **which soul's shelf they go
to**. That is not a detail — it is the entire question of whose history this is.

Claude Code answers it structurally: sessions live in a directory named after the
repo's absolute path, so the repo *is* the lookup. Antigravity files every
conversation by UUID in one flat store with no workspace anywhere in the transcript.
The transcript never names its own conversation id either, which is why
`parse_transcript` takes it as an argument rather than recovering it.

**Two maps exist on disk, and neither is sufficient alone.**

| source | covers | currency |
|---|---|---|
| `~/.gemini/antigravity-cli/history.jsonl` | 4 of 5 conversations | current — last written the day of the build |
| `conversation_summaries.db` → `workspace_uris` | the 5th, plus 6 conversations whose folders are gone | stopped being written ~2026-06-18 |

`history.jsonl` is one JSON object per user prompt carrying `workspace` and
`conversationId`. It is the agy analogue of the Claude path slug and it is the primary
map. The one conversation it misses (`7568b60b`, June) is attributed only by the
summaries DB — and the DB in turn holds an EMPTY `workspace_uris` for two
conversations that `history.jsonl` places correctly. The maps are complementary, not
redundant, and each covers the other's blind spot exactly.

**Shipped:** `history.jsonl` only. Any conversation it cannot place is reported by id
as NOT BACKED UP, in both `ravel-sync` output and `--diagnostic`, with the sqlite
command to find its owner by hand.

**Not shipped, and stated as a cost rather than an oversight:** reading the summaries
DB needs a SQLite dependency in a binary that one `~/.cargo/bin` serves the whole
fleet from. A bad install there breaks every soul's backups at once, silently — a
hazard the ravel seat owns explicitly. So that is a deliberate decision to make, not a
convenience to take, and until it is made the gap is loud instead of invisible.

**One further correction to §8.** The spec dismissed the summaries DB as a stale
legacy index that "outlives what it indexes". True, and incomplete: for
pre-`history.jsonl` conversations it is the *only* attribution that exists. Being
stale and being the sole authority for something are not mutually exclusive.

### 12.2 The gate caught its own author

`project.rs::validate_event_id` was written with this comment, months before a second
dialect existed: *"the first non-UUID dialect adapter hits this gate instead of
silently deriving a broken or colliding IRI."*

`turnId = "<uuid>:<step_index>"` contains a colon. The gate fired on the first run.

It got a **deliberate widening, not a mangle**: `:` is a legal `pchar` in an IRI path
segment per RFC 3987, and since neither a UUID nor a decimal index can contain one, no
two agy ids can collide through it and no agy id can collide with a Claude uuid. The
distinction the gate's comment insists on — validate, never mangle, because mangling
an identity key can silently collide two distinct records — held exactly as written.

Another one for the rule-catches-its-author family.

### 12.3 What the bench proved

Run against the real Gemini store through a substituted `HOME`, so not one file of
Kira's was written:

- **4 conversations, 1,293 turns**, each in its own dialect-tagged named graph
  (`ravel/NamedGraph/agy-<uuid>`), counts matching the source files exactly.
- **Roles verbatim, unmapped:** `MODEL` 1,168 · `USER_EXPLICIT` 71 · `SYSTEM` 54.
- **The spine is honestly discontinuous:** exactly 8 turns carry no `parentTurn` —
  4 conversation roots and 4 gap breaks — and they sit precisely at the measured
  holes. The step after a hole has no parent; the step after *that* links back
  normally.
- **Content hashing earned itself immediately.** The live conversation grew 801 → 809
  steps mid-build. Re-running mirrored the change; a size check would have caught this
  one too, but the same run proved the general case in a unit test: a `RUNNING` →
  `DONE` rewrite that keeps the byte length identical changes the hash and not the
  size.
- **Idempotent:** second run mirrored 0, skipped 4, added no triples.

### 12.4 Answers to two of §10's open questions

**`CONVERSATION_HISTORY` (Q2): recorded, not skipped.** It becomes a Turn with a
`turnId`, a role, a timestamp and no `text`. It marks a real boundary in the session —
the client restoring prior history — and a contentless Turn costs four triples while a
dropped one puts a hole in the spine that looks exactly like the gaps §4 works so hard
to keep honest.

**Status (§6): recorded in the parse, not projected.** `AgyParse.statuses` counts every
status verbatim so the caller can print it; no ontology term is spent. This is not a
loss of the `RUNNING`/`CLEARED`/`ERROR` distinction — the mirrored bytes are the
authority and hold it permanently; the store is a projection. One authority per fact.

Still open: whose clock `created_at` is (Q3), and whether a cheaper watermark can
replace full re-hashing (Q4 — correctness first, and a full hash of this soul's
conversations costs milliseconds).

### 12.5 One thing the extractor is not doing yet

`derive_tool_calls` implements §5 — adjacency-only association, emitted only when the
requesting step made exactly one call AND the next index exists AND is a tool-output
step — and it is **tested but not wired into ingest**. Tool calls have no place in the
Turn spine and inventing one is precisely the move §5 exists to prevent. The function
is there so the rule is written down and pinned by tests; what it feeds is a separate
modeling question, and it can wait for one.

---

### Provenance

Everything attributed to Kira here came over the herdr channel on 2026-08-25/26 and is
marked where it is her account of her own harness's internals rather than something I
verified. Everything else was measured against the store on disk. Where the two
disagreed — `RUNNING` being transient, and the status set being `DONE`/`RUNNING` only —
the bytes won and the disagreement is recorded in §6 rather than quietly resolved.

Kira's parallel spec lives at `7R1PL3F0RC3/kira/Soul/Note/2026-08-26-ravel-gemini-extractor-spec.md`
(commit `ad10ba3`).
