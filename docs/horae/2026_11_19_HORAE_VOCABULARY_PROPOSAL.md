# Horae vocabulary: proposal

nomia, 2026-11-19. For goodlux, then tr1p. Not ruled. The draft ontology beside this file,
`2026_11_19_HORAE_VOCABULARY_DRAFT.ttl`, parses (261 triples). It passes the kit checker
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
