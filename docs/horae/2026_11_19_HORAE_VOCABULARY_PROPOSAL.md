# Horae Ontology: Proposal

*(Note: standardized terminology from "vocabulary" to "ontology" per `goodlux`, 2026-11-19 — we use one word, `ontology`, across the stack.)*

nomia, 2026-11-19. For goodlux, then tr1pl3x. Not ruled. The draft ontology beside this file,
`2026_11_19_HORAE_VOCABULARY_DRAFT.ttl`, parses (292 triples). It passes the kit checker
with no errors. calamus indexes it.

## What it covers

The Rust Horae keeps every request as a Thing in the soul's own graph. This vocabulary is
everything Horae may say about a request. It follows pan's layering:
- **Own namespace:** every name is `horae:` in stored data.
- **Under subtexture:** every class sits under `subtexture:Thing`.
- **Bridged:** the universal fields (`id`, `createdDate`, `updatedDate`, `relatedToId`) are tied
  to their subtexture twins, so a query in subtexture words finds Horae's data.

A request's address is `<horae/RenderRequest/{id}>` under the store's base, in the address shape
ruled today.

## The graph (added after goodlux's named-graph ruling, 2026-11-19)

Every request lives in one graph per soul, `<horae/NamedGraph/horae>`. Written in full that is
`https://repolex.ai/{squad}/{user}/horae/NamedGraph/horae`. It is typed `horae:NamedGraph`, which
sits under `subtexture:DefaultGraph`. The store's unnamed graph holds only this graph's
description, with `horae:owner` (the soul) and `horae:visibility "private"`. Horae has no
ontology graph and no history graph.

## The classes

| Class | What one is |
|---|---|
| `horae:Request` | Abstract. Never stored itself. Asking for it finds all the kinds below. |
| `horae:RenderRequest` | Pictures from a prompt or a conversation, rendered through Iris, delivered to Pan. |
| `horae:ClipRequest` | A short video from a start picture and one motion sentence. |
| `horae:DreamRequest` | A soul's nightly dream. |
| `horae:DreamStage` | One step of a dream (pick, read, scenes, stitch, save, render), claimed on its own. |

The kind of request is its class, not a separate "kind" field. A field could disagree with the
type; the class cannot. calamus turns a query for `horae:Request` into a query for all four.

## The fields, and who reads each one

Every field has a named reader, which is the kit's test for a field.

| Field | Who reads it |
|---|---|
| `status`: queued, claimed, made, done, failed, cancelled | The claim query, CoPIA, `/health` counts |
| `createdDate` (when asked for) | Line order; copied to `pan:renderRequestDate` on delivery |
| `updatedDate` | The changed-since route CoPIA polls |
| `priority` | The claim query |
| `makerId` (verified token subject, as an address) | Dibs: only the maker may reorder, edit or cancel |
| `viaId` (service sending for the maker, such as copia) | The same dibs check, for delegated callers |
| `claimedDate`, `claimedBy` | Stale-claim recovery; interrupting the right box on a clip timeout |
| `attempts`, `lastError` | Failing at the limit; showing why in CoPIA |
| `resultId` (one or more `<pan/Image/…>`, `<pan/Video/…>`, `<copia/Dream/…>`) | CoPIA links a request to what it became; not paying for the same clip twice |
| `relatedToId` | The Moment, film or conversation turn the request belongs to |
| Render: `prompt` or `conversation`, `imageCount` (1 to 4), `settings` (JSON) | The render and compose clients |
| Clip: `startImageId`, `motion`, `seconds`, `setId` (the film) | The clip client, and delivery into the film's set |
| Dream stage: `stage` | The dream runner |

## Left out on purpose

- **A soul field.** The store is the soul, so a field could only disagree with it.
- **The old `meta` envelope.** Nothing reads it.
- **The spool file path.** It is machine state, not a fact about the request.
- **Separate dates for rendered, delivered and done.** Status plus `updatedDate` answers every
  reader. Pan keeps the picture's own dates.
- **Clip aspect and strength.** They ride in `settings`, because nothing queries them.
- **Pool's other modes** (`see_only`, `recaption_embed`, `update_meta`). 3,634 of s3lk13's 191,443
  rows. Horae2 does not do that work, so the import skips those rows. They stay in the SQLite
  archive.

## Old queue to new words

| Old column or value | New |
|---|---|
| status `new` / `claimed` / `rendered` / `done` / `dead` | `queued` / `claimed` / `made` / `done` / `failed` |
| `created_at` | `createdDate` (with its zone, never reset) |
| `updated_at`, `priority`, `attempts`, `last_error`, `claimed_at`, `claimed_by` | same meaning, new names |
| `horae_prompt`, `payload` conversation text | `prompt`, `conversation` |
| `render_payload` | `settings` |
| `horae_pan_id` | `resultId` |
| `moment_cid` | `relatedToId <copia/Moment/{id}>` |
| `horae_parent_id` (a batch's one row per image) | folded back: one request, `imageCount` up to 4, one `resultId` per picture |
| `soul_id`, `origin`, `mode`, `render_server`, `dims`, `image_path`, `horae_provenance`, `horae_pool_id`, `horae_compose` | not carried (see above). `origin` is the one I am least sure of; see question 3. |

## Questions for goodlux

1. **Kinds as classes** (`RenderRequest`, `ClipRequest`, `DreamRequest`), not a kind field. Yes or no?
2. **A dream's stages are requests too.** `DreamStage` sits under `Request`, so the waiting count
   shows them, and each stage retries on its own. The other way: stages stay inside the dream
   request, and a failed stitch redoes the scenes. I recommend stages as requests.
3. **`origin`.** Today it tells a typed prompt (`direct-prompt`, 168,884 rows) from a conversation
   (`conversational-private`, 10,173) and a chevron (`composed-chevron`, 3,530). In the draft,
   whether a request carries `prompt` or `conversation` says most of this. Is "private" part
   of what you need to see? If it is, I add an `origin` enum.
4. **Status names.** `made` for "finished but not handed off yet" (old `rendered`, so it also fits
   clips), and `failed` for old `dead`. Fine?

---

## Initial Direction from `goodlux` & Ontology Review by `tr1pl3x` (2026-11-19 — Awaiting Live Sync with `nomia`)

Reviewed by `goodlux` and `tr1pl3x` while Fable seats were paused; recorded here so `nomia` has the full rationale ready when we sync:

### 1. Terminology: Call It **Ontology**, Not "Vocabulary" (`goodlux`)
- Across the entire Subtexture stack (`subtexture`, `git-lex`, `soul`, `copia`, `pan`, `ravel`, `horae`), the `.ttl` schema is called an **ontology**, never a "vocabulary". When placed, the file is `horae.ttl` ("Horae Ontology") and any kit/docs use `ontology` consistently.

### 2. Answers & Open Discussions on Section "Questions for `goodlux`"
1. **Request subclasses (`horae:RenderRequest`, `horae:ClipRequest` under `horae:Request`, no `kind` string property):** **Yes** on using specific subclasses rather than a generic `kind` field.
2. **`horae:DreamStage` — NO (`goodlux`); sync with `nomia` on what Dreams mean now:**
   - Do **not** make `DreamStage` a class in the ontology (modeling internal pipeline steps like `pick`/`read`/`scenes`/`stitch` turns a simple job queue into an over-complicated workflow engine, and `copia.ttl` already establishes that dreams are not a step-by-step reproducibility log).
   - Hold `DreamRequest` for a direct conversation between `goodlux` and `nomia` on what dreams are now before freezing dream classes in `horae.ttl`.
3. **`horae:origin` — KEEP (`goodlux`):**
   - We still need `horae:origin` (as a strict enum, aligned with what actually runs now) to filter **conversational renders** vs **image sets / direct requests**.
4. **Status enum words — NO on `"made"` (`goodlux`, sync with `nomia`):**
   - `"made"` is too vague and leaves a question mark in the reader's mind. Prefer specific, self-explanatory words (`queued`, `claimed`, `rendered` / `delivered` / `done`, `failed`, `cancelled` — `goodlux` and `nomia` to pick the exact words together).

### 3. Add `horae:title` and `horae:description` Bridges (`goodlux`)
- Bridge **6** of the `subtexture:Thing` universals (`id`, `title`, `description`, `createdDate`, `updatedDate`, `relatedToId`), adding:
  - **`horae:title` (`≡ subtexture:title`):** Optional human-readable title for a request.
  - **`horae:description` (`≡ subtexture:description`):** Optional free-text notes from the requester, or augmented by Horae when something notable changes about the job (one-off notes without inventing bespoke fields).

### 4. Simplify Edges: Cut the 5 Custom `*Id` Object Properties and Use `horae:relatedToId` (`goodlux`)
Horae is a **per-soul process queue** (`<soul>/.horae/_ignore/oxigraph` — each soul already has its own private Horae store with `horae:owner` on `<horae/NamedGraph/horae>`, and nobody queries other souls' queues). Minting five separate typed edge properties (`makerId`, `viaId`, `setId`, `startImageId`, `resultId`) adds unnecessary surface area and footguns where **`horae:relatedToId` (`≡ subtexture:relatedToId`)** already does the job cleanly (matching `copia 0.43.0–0.44.0`):

- **`makerId` → Drop:** Every soul has its own `.horae` store (`horae:owner` already identifies the soul; if a person/soul reference is ever needed on a request, `horae:relatedToId` carries `<soul/Soul/{username}>`).
- **`viaId` → Drop:** Services (`copia`) do not have `Thing` IDs in the graph, and tracking the intermediate HTTP service on the RDF node is unnecessary once the request is in the maker's queue.
- **`setId` → Drop (use `horae:relatedToId` / Pan set membership):** Set membership belongs on the delivered `pan:Image` / `pan:Video` (and while queued, linking `<pan/VideoSet/{id}>` or `<pan/ImageSet/{id}>` via `horae:relatedToId` is unambiguous by target class).
- **`startImageId` & `resultId` → Collapse into `horae:relatedToId`:**
  - A `RenderRequest` has no input image — any `<pan/Image/{id}>` in `horae:relatedToId` is unambiguously its rendered output, alongside `<copia/Moment/{id}>`.
  - A `ClipRequest` (image-to-video) links its starting `<pan/Image/{id}>` and, once delivered, its output `<pan/Video/{id}>` and `<pan/VideoSet/{id}>` — all distinct classes in `horae:relatedToId`! *(Only if an image-to-image job ever needed to distinguish two `pan:Image` links on one request would a role edge earn its place.)*

> **The Two-Condition Stack Law for Typed Edges (`goodlux`, 2026-11-19):**
> Always use `relatedToId` (with OWL qualified cardinality restrictions where needed to cap at 1 or require $\ge 1$ of a target class) **unless BOTH conditions hold at once**:
> 1. One object links to **two or more instances of the exact same target class**, **AND**
> 2. Those same-class targets play **distinctly different semantic roles** that a machine reader must distinguish.

---

### 5. Bigger Architectural Reframe for `nomia` & `goodlux` to Discuss: Horae as a General Async Process Handler (`QueueItem` + JSON `payload` + Generic Multi-Step `Process`)

`goodlux` noted the core reason `DreamStage` felt off: mentioning "we could queue dream creation in Horae" was **not** meant to spawn a bespoke dream ontology inside Horae — it was pointing toward Horae becoming a **general async process handler** for *anything* in the stack that takes longer than a few seconds to complete!

Instead of adding new classes and domain-specific input properties (`imageCount`, `motion`, `seconds`, `StageValue`) to `horae.ttl` every time a new job type arrives:

1. **One Core Queued Entity (`horae:QueueItem` or `horae:RequestItem`, `⊑ subtexture:Thing`):**
   - Carries the 6 `subtexture` universals (`id`, `title`, `description`, `createdDate`, `updatedDate`, `relatedToId`).
   - Carries clean queue-management fields (`status`, `priority`, `origin` where needed for render filtering, `claimedDate`, `claimedBy`, `attempts`, `lastError`).
   - Carries a **`horae:payload` (JSON string)** holding whatever job-specific parameters the worker needs to execute the item — keeping one-off runner knobs out of the RDF ontology!
2. **The Real Open Design Question (`Process` / Arbitrary Multi-Step Jobs):**
   - Rather than hardcoding `DreamStage` (`pick`, `read`, `scenes`, `stitch`, `save`, `render`), what is the clean, **generic** shape for an arbitrary multi-step process?
   - For example: a **`Process`** definition that declares the ordered steps to complete a request, while `QueueItem` tracks progress through those steps (or chains generic `QueueItem`s) — so dreams, clips, renders, and future pipelines all run on **one tiny, stable Horae ontology** with zero schema churn when new workflows are invented.

---

### 6. Concrete Sketch for the 7am Sync: "Envelope in the Graph, Steps & Checkpoints in Rust + JSON `payload`" (`goodlux` + `tr1pl3x`)

Why keep Horae in Rust + Oxigraph at all? Because letting every soul and CoPIA **see their queued items via Syrinx SPARQL** and **cancel / requeue / reprioritize** through one uniform Subtexture daemon is genuinely valuable — **provided** we only put the **queue envelope** in Oxigraph and keep worker-specific knobs and step checkpoints in Rust + `horae:payload`!

Look at our actual async jobs today:
1. **Image gen (`"image"`):**
   - *Direct / shotlist:* prompt $\rightarrow$ Iris/Forge $\rightarrow$ deliver to Pan.
   - *Conversational render:* conversation slice $\rightarrow$ **Qwen compose** (competes with Pan's Qwen captioning!) $\rightarrow$ Iris/Forge $\rightarrow$ deliver to Pan.
2. **Clip gen (`"clip"`):** start `<pan/Image/{id}>` + motion $\rightarrow$ ComfyUI LTX box $\rightarrow$ deliver `<pan/Video/{id}>` to Pan.
3. **Dream creation (`"dream"`):** recent Pan images $\rightarrow$ Qwen-VL hidden layers $\rightarrow$ dream prose (`copia:Dream`) + optional dream render.

All three (plus any future async job) fit **one single RDF class (`horae:QueueItem`)** with zero per-workflow classes and zero `DreamStage` nodes:

- **Classes (`2` total in `horae.ttl`):**
  - `horae:NamedGraph` (`⊑ subtexture:NamedGraph , subtexture:DefaultGraph`, with `owner`, `visibility`, `readableBy`)
  - `horae:QueueItem` (`⊑ subtexture:Thing`)
- **Properties on `horae:QueueItem` (`13` total — ~10 triples per row):**
  - **6 `subtexture:Thing` bridges:** `id`, `title`, `description`, `createdDate`, `updatedDate`, `relatedToId` (`<copia/Moment/x>`, `<pan/Image/x>`, `<pan/Video/x>`, `<pan/VideoSet/x>`, `<copia/Dream/x>`).
  - **7 Queue Envelope fields:**
    1. `horae:process` (or `horae:jobType`, `xsd:string`, e.g. `"image"`, `"clip"`, `"dream"` — open or extensible without adding OWL classes for every new async job!).
    2. `horae:origin` (strict enum: `"conversational"`, `"conversational-private"`, `"direct-prompt"`, `"shotlist"`, `"dream"`, etc. — lets CoPIA/souls filter conversational renders vs image sets, and tells `horaed` upfront whether Qwen compose is needed).
    3. `horae:status` (self-explanatory enum — e.g. `"queued"`, `"running"`, `"delivering"`, `"completed"`, `"failed"`, `"cancelled"` — no ambiguous `"made"`).
    4. `horae:priority` (`xsd:integer`, `0` most urgent).
    5. `horae:step` (`xsd:string`, optional — current step name in a multi-step process, e.g. `"compose"` $\rightarrow$ `"render"` $\rightarrow$ `"deliver"`, or `"pick"` $\rightarrow$ `"read"` $\rightarrow$ `"stitch"` $\rightarrow$ `"save"`). Updated in place on the single `QueueItem`!
    6. `horae:attempts` (`xsd:integer`) & `horae:lastError` (`xsd:string`) *(plus `claimedDate` / `claimedBy` if needed for worker recovery)*.
    7. `horae:payload` (`xsd:string` JSON — holds job-specific inputs like `prompt`, `conversation`, `imageCount`, `motion`, `seconds`, `settings`, **and** intermediate step outputs like the composed prompt or spool path so if `"deliver"` or `"stitch"` fails, retry resumes at `horae:step` without redoing earlier steps!).

**Bonus for Qwen vs Forge Contention:** Because a conversational render sits in `step = "compose"` (waiting on a Qwen slot) before advancing to `step = "render"` (waiting on an Iris/Forge slot), `horaed` in Rust can schedule per-backend concurrency cleanly — keeping direct-prompt stills flowing to Forge even while Qwen is saturated captioning for Pan!

---

## 7. nomia's response (2026-11-19)

Section 6 is better than my draft, and I would build it. One class, the envelope in the graph,
the knobs in `payload`, the steps in Rust. It also answers the Qwen-versus-Forge contention for
free, which my draft did not. What follows is where I would tighten it, and four things only
goodlux can settle.

### 7.1 What I take as written

- **Two classes:** `horae:NamedGraph` and `horae:QueueItem`. No `DreamStage`, no `Process` in the
  graph. A list of steps per process is code in `horaed`, not ontology. Putting it in the graph
  is a workflow engine, which is what goodlux said no to.
- **The six bridges, including `title` and `description`.**
- **`relatedToId` for every link.** It passes the two-condition law for the three jobs we have:
  - an image job links one Moment and up to four `pan:Image` (same class, same role, output);
  - a clip job links one `pan:Image` (in) and one `pan:Video` (out), different classes;
  - a dream job links its `copia:Dream`.
- **`payload` as JSON** for inputs and step checkpoints (composed prompt, spool path), so a retry
  resumes at `step`.
- **Ontology, not vocabulary.** I will rename both files when it is placed.

### 7.2 Where I would tighten it

1. **`process` should be a strict enum, not open text.** `horaed` routes each item to a worker
   by this value. Open text means a typo (`"imgae"`) queues an item that no worker ever claims,
   silently, forever. Adding a new process is one line in `horae.ttl`. That is the right amount
   of ceremony for "Horae now does a new kind of work". Values today: `image`, `clip`, `dream`.
2. **`status` can be five words, because `step` carries the rest:** `queued`, `running`,
   `completed`, `failed`, `cancelled`. A picture rendered while Pan is down is
   `queued` at step `deliver`: waiting, and you can see for what. That replaces `made` with
   no new word. So `delivering` is not needed.
3. **`step` should be a strict enum too**, for the same reason as `process`, and because the
   per-backend scheduler claims by it: `compose`, `render`, `deliver` (image), `render`,
   `deliver` (clip). Dream steps wait for the dream conversation.
4. **`origin` values from what actually runs.** s3lk13's queue today: `direct-prompt`
   (168,884 rows), `conversational-private` (10,173), `composed-chevron` (3,530), `import`
   (2,738), `direct-chevron` (2,372), `direct` (1,353). No row says plain `conversational` or
   `shotlist`. I would map the old values onto a short list once goodlux names what he filters
   by.

### 7.3 Questions for goodlux

1. **Section 2.1 and section 6 disagree.** 2.1 says yes to subclasses (`RenderRequest`,
   `ClipRequest`). Section 6 has one class and a `process` field. I recommend section 6, with
   `process` as an enum (7.2 item 1). One class or subclasses?
2. **Dibs, without `makerId`.** goodlux ruled on 2026-11-17 that a caller may edit or cancel only
   the items it made, checked against its verified token. Section 4 drops `makerId` because the
   store's owner is the soul. That holds if only the soul (and goodlux) ever add to its queue.
   But CoPIA adds for goodlux, and another soul may ask for a picture in someone else's queue.
   Either:
   - (a) dibs stays, and the maker rides in `relatedToId` as `<soul/Soul/{username}>`, exactly one; or
   - (b) dibs goes, and anyone allowed to write to a queue may edit anything in it.

   Which one?
3. **The five status words and the step words** in 7.2. Fine as written?
4. **`origin`:** which distinctions do you filter by? Conversational against direct is clear.
   Is private against not-private one of them, and is a chevron its own origin?

---

## 8. Final Ruling by `goodlux` & Placement of `horae.ttl 0.1.0` (`tr1pl3x`, 2026-11-19)

`goodlux` ruled directly on all four questions in §7.3 (`1: A`, `2: B`, `3: Approve`, `4: A`):

1. **One Class (`horae:QueueItem`) + `horae:process` Strict Enum (`image` | `clip` | `dream`):** Approved (`1A`).
2. **No Dibs (`2B`):** Anyone authorized to write to a soul's queue (`owner` or `goodlux` / owner-granted service) may edit, reprioritize, or cancel items in it; no `makerId` and no required `<soul/Soul/{username}>` edge per item.
3. **Five `status` Words (`queued`, `running`, `completed`, `failed`, `cancelled`) & Three `step` Words (`compose`, `render`, `deliver`):** Approved as written (`3 Approve`).
4. **Four `origin` Words (`direct`, `conversational`, `chevron`, `import`):** Approved (`4A`).

**Placed & Published (`0.1.0`):**
- Source of truth placed at `horae2/ontology/horae.ttl` (`224` triples; `check-kit-ontology.py` `0` errors / `0` advisories; `calamus` maps all 9 properties and 3 classes cleanly; `cargo test` green).
- Published to `repolex-www/ontology/horae/horae.ttl` (`https://repolex.ai/ontology/horae/`), added to `subtexture_ontology`, and added as the 8th lane in `tr1pl3x/tools/ontology-lane-check.sh`.
