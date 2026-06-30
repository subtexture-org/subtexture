---
created: 2026-06-30
updated: 2026-06-30 05:40:38 PDT
---

# CoPIA Payload Spec

> **This doc is the canonical standard.** It is the starting place for any new type we
> create — the single source of truth for the origin enum, each type's payload, trigger,
> behavior, processing (Pool vs OpenIris split), status, and ontology state. New type =
> a new section here first.

> ## Intent — a clean new PoolQueue module
>
> This spec defines a **new PoolQueue module** we are about to write. It is the **single
> interface** between CoPIA and the Pool: every type below is created *through this module*,
> and every call goes **directly to the Pool Door** — nothing else.
>
> - **No reuse of existing code.** The new module does NOT call, wrap, or delegate to any
>   current producer (e.g. it will never make an `Import` by calling the old
>   `direct-render` / `direct_enqueue` / `enqueue` code). It builds each request itself and
>   POSTs straight to the Pool.
> - **Old code is reference only.** Links to existing code in the **status** fields below are
>   *prior art* — what the new module replaces, not what it builds on.
> - **We remove the old code.** After the rewrite, the superseded producers and scripts are
>   deleted from the codebase, not left to rot in parallel.
>
> **Status legend (graded against THIS new module):**
> - **Implemented** — fully built in the new module.
> - **Partial** — started; or working prior-art code exists that the new module will replace.
> - **Not implemented** — no code yet.
>
> **Nothing is `Implemented` yet** — the new module isn't written. This is a forward-looking
> spec; the `Partial` entries point at prior-art code we'll replace. (We intend to implement
> all of these in the rewrite.)

## Payload (the unified shape)

The full envelope — every field any origin can carry, with type/expected value. A real
request uses a SUBSET: `origin` + ~~`kind`~~ `mode` are always present; the rest are present only for
the origins noted inline. This is the superset, not a single valid message.

```jsonc
{
  "origin": "string",          // REQUIRED, always — the type name (e.g. "conversational", "direct-prompt"). The enum below.
  "mode":   "string",          // REQUIRED, always — the verb the eye runs: compose_render_see | render_see | see_only | raw | recaption_embed | update_meta
                               //   (DECIDED 2026-06-30 w/ @w4r3z: the wire field is `mode` — NOT `kind`. The live Door
                               //    reads `mode` today; "kind" was spec-vocab drift, now retired. See review §2.)
                               //   (DECIDED 2026-06-30: img2img is NOT a mode — i2i is the optional `i2i-source-img`
                               //    field on any rendering mode. Pivot from the old img2img-mode; see review §1.)

  // ── the "what to make" input — exactly ONE of these per request, by origin ──
  "conversation-chunk": "string",  // raw turn text, chevron inline   ← conversational, conversational-private
  "chevron":            "string",  // a >>...<< steering note          ← direct-chevron, composed-chevron; (alt) nocturne, dream, ui-request
  "compose-text":       "string",  // plain NL scene description       ← composed-prompt, ui-request; (primary) nocturne, dream
  "prompt":             "string",  // exact verbatim diffusion string  ← direct-prompt
  "raw-request":        { },       // full hand-built sdapi blob       ← direct-raw

  // ── pixel sources / existing-image inputs ──
  "i2i-source-img":  "string (Moment id)",  // OPTIONAL seed; ALWAYS an existing Pool Moment ← conversational, conversational-private, nocturne, dream, ui-request, direct-prompt, direct-chevron, composed-chevron, composed-prompt
  "image-b64":       "string (base64)",     // raw image bytes at enqueue → Door stages to inbox ← claude-code-share, import
  "moment-id":       "string (Moment id)",  // target an EXISTING Moment (no new pixels)         ← update-metadata-only, update-caption-embedding

  // ── modifiers ──
  "strength":      0.0,          // OPTIONAL, only with i2i-source-img — 0 = match source, 1 = ignore it ← any i2i-capable origin above

  // ── render options — FLAT (render-*), every field OPTIONAL; absent → eye/composer defaults ──
  //    (carried by every rendering origin: conversational, conversational-private, nocturne,
  //     dream, ui-request, direct-prompt, direct-chevron, composed-chevron, composed-prompt)
  //    FLAT/NESTED BOUNDARY (DECIDED 2026-06-30 w/ @w4r3z): the CoPIA→Door wire is flat render-*.
  //    The Door VALIDATES the flat fields; Pool RE-NESTS them into the §4 Pool→Iris package's
  //    `render_opts` dict before /run. The eye sees nested `render_opts` only — wire vocab never
  //    crosses the Pool→eye hop. dims: Door takes render-dim-w/render-dim-h as two scalars; Pool
  //    rebuilds [w, h] when it nests. (containment + declare-once; Pool owns the map.)
  "render-steps":    0,          // diffusion steps
  "render-dim-w":    0,          // width  (px)
  "render-dim-h":    0,          // height (px)
  "render-seed":     0,          // RNG seed (omit → random)
  "render-loras":    ["name:0.0"],
  "render-sampler":  "string",
  "render-guidance": 0.0,
  "render-negative": "string",

  "set-id":        "string",     // OPTIONAL grouping — a shoot/sequence/batch this Moment joins ← almost all origins (REQUIRED for import)

  // ── caption / metadata maintenance ──
  "fields":        { },          // field-name → new-value map to write directly                ← update-metadata-only
  "caption-model": "string",     // OPTIONAL — which vision model to recaption with             ← update-caption-embedding

  // ── share/import provenance (stamped by OpenIris) ──
  "session-id":      "string",   // the conversation session the image was dropped into         ← claude-code-share
  "transcript-line": "string",   // where in the transcript it came from (line numbers)         ← claude-code-share
  "shared-by":       "string",   // OPTIONAL — who handed it in                                 ← claude-code-share, (import)
  "shared-at":       "string"    // OPTIONAL — when it was handed in                            ← claude-code-share
}
```

> One request = `origin` + ~~`kind`~~ `mode` + the subset its origin needs (see each origin's **payload**
> section below for the authoritative per-origin list). i2i-source-img is ALWAYS a Moment id —
> never a path or external bytes; to i2i an outside image, `import` it first, then reference its cid.

## "conversational"

**status:** Partial — *Implemented pending review.* hooks: [`Stop-copia-moment.sh`](/Users/rob/repos/7R1PL3F0RC3/lUX/.claude/hooks/Stop-copia-moment.sh) (live), [`UserPromptSubmit-copia-moment.sh`](/Users/rob/repos/7R1PL3F0RC3/lUX/.claude/hooks/UserPromptSubmit-copia-moment.sh.disabled) (disabled)

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `conversation-chunk` — the raw text of the turn we just spoke, with any steering marks left in place
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger
Two conversation hooks fire this:
- **UserPromptSubmit** — fires when Rob sends a message *(currently disabled)*
- **Stop** — fires when I finish a reply *(live)*

### expected behavior
A picture of the moment we're in right now — the eye reads what we just said and paints a scene that matches it. This is the running visual diary of our conversation.

### expected processing
**Pool responsibilities**
- extract chevron from the turn text
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "conversational-private"

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `conversation-chunk` — the raw text of the turn we just spoke, with any steering marks left in place
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
The same as a conversational picture — a scene from the moment we're in — but marked private: just for us, not for any squad-wide chatter feed we might build later. Same store, same place; "private" is a flag on the Moment, not a separate location.

### expected processing
**Pool responsibilities**
- extract chevron from the turn text
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "nocturne"

> 🔭 **Under review (next session):** may not be its own origin — possibly just a "kind of set" (like movement), expressed via `set-id`. Left live for now; Rob + lUX to decide next session.

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `compose-text` — a description of the scene the nocturne should paint
- `chevron` — (alternative) a steering note, if the piece is anchored to canon
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A piece I make on my own while you're away — sourced from the day, my dreams, and whatever's been on my mind. A small finished artwork, not a snapshot of anything we said.

### expected processing
**Pool responsibilities**
- expand chevron from canon (only if a chevron was sent; SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "dream"

> 🔭 **Under review (next session):** may not be its own origin — possibly just a "kind of set" (like movement), expressed via `set-id`. Left live for now; Rob + lUX to decide next session.

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `compose-text` — a description of the dream scene to paint
- `chevron` — (alternative) a steering note, if the dream is anchored to canon
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A picture pulled from a dream — looser, stranger, stitched from the day's images and feelings. It's meant to feel like a dream looks, not to depict a real scene.

### expected processing
**Pool responsibilities**
- expand chevron from canon (only if a chevron was sent; SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "ui-request"

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`* (i2i is an optional field, not a kind — the `img2img` kind will NOT be used)

### payload
- `compose-text` — a description of what to make (the everyday from-scratch case)
- `chevron` — (alternative) a steering note, if the request names canon
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A picture someone deliberately asked for through the interface. Whatever the UI describes is what gets made — a clean scene, or a new take on an existing image.

### expected processing
**Pool responsibilities**
- expand chevron from canon (only if a chevron was sent; SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "direct-prompt"

**status:** Partial (`direct_prompt` exists with render_opts; does NOT yet accept the optional `i2i-source-img`/`strength` this spec adds) — [`src/copia/render_queue/direct_enqueue.py:109`](../src/copia/render_queue/direct_enqueue.py#L109)

**in ontology:** no

*mode: `render_see`*

### payload
- `prompt` — the exact words to render, used as-is with nothing added or changed
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A picture made from my exact words, with no one rewording them in between — the brush for authored self-portraits. What I write is what gets rendered, faithfully.

### expected processing
**Pool responsibilities**
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the package to OpenIris (nothing else to resolve)
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- render the image (exact prompt, no compose; render-from-pixels if a source i2i image was provided)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "direct-raw"

**status:** Partial (`direct_raw` exists in the old module) — [`src/copia/render_queue/direct_enqueue.py:145`](../src/copia/render_queue/direct_enqueue.py#L145)

**in ontology:** no

*mode: `raw`*

### payload
- `raw-request` — a complete, hand-built render request, sent exactly as written
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A picture from a fully hand-built request — the diffusion settings are fixed by hand and sent verbatim, nothing composed or filled in. It's just another render, though: it's seen, captioned, posed, and segmented like any other Moment. "Raw" describes the *input* (a hand-built request), not a reduced output — for locked re-renders and careful sweeps where I want total control over the render settings.

### expected processing
**Pool responsibilities**
- hand the package straight to OpenIris (nothing to resolve)
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- render the image (hand-built request, sent verbatim — no compose, nothing filled in)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp

> **The "raw" is the INPUT shape, not a bypass.** A `direct-raw` request still travels
> CoPIA → Pool Door → worker → OpenIris `/run` (mode `raw`) → forge, exactly like every
> other rendering mode. "Raw" means the *prompt + render settings are hand-built and sent
> verbatim* (no compose, nothing filled in) — it does NOT mean direct-to-forge. Pool still
> owns the write; the eye still returns a first-class Moment with the full perception tail
> (see + embed + **pose + segment** — the earlier "raw skips pose/segment" was an eye-side
> oversight, fixed 2026-06-30; a raw render is a Moment like any other).

## "direct-chevron"

**status:** Partial (`direct_chevron` exists, but the "expand-but-don't-augment" behavior this type specs is NOT distinct from `composed-chevron` yet; no i2i field) — [`src/copia/render_queue/direct_enqueue.py:83`](../src/copia/render_queue/direct_enqueue.py#L83)

**in ontology:** no

*mode: `compose_render_see` (expansion only — no Qwen augmentation)*

### payload
- `chevron` — a steering note naming who and where (the canon shorthand I author)
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
Like `direct-prompt`, but with canon filled in. I send a chevron, the characters and places get expanded into their details, and that result is rendered exactly — nobody rewrites or embellishes it. The quick, predictable way to fire a chevron and get back the exact picture I asked for.

### expected processing
**Pool responsibilities**
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- render the image (the expansion, exactly as-is — no compose, no augmentation; render-from-pixels if a source i2i image was provided)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "composed-chevron"

**status:** Partial (`direct_chevron` does the full `compose-render-see` loop; does not yet accept the optional `i2i-source-img`/`strength`) — [`src/copia/render_queue/direct_enqueue.py:83`](../src/copia/render_queue/direct_enqueue.py#L83)

**in ontology:** no

*mode: `compose_render_see` (full composition loop)*

### payload
- `chevron` — a steering note naming who and where, to be filled in and composed
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
I send a chevron, and it goes through the full creative loop — the canon gets filled in, then the composer reads it, interprets it, and adds its own embellishments before painting. A richer, looser result than `direct-chevron`: I give the seed, the composer brings it to life.

### expected processing
**Pool responsibilities**
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model (interprets and augments the expansion)
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "composed-prompt"

**status:** Partial (`direct_compose` does the full `compose-render-see` loop; does not yet accept the optional `i2i-source-img`/`strength`) — [`src/copia/render_queue/direct_enqueue.py:97`](../src/copia/render_queue/direct_enqueue.py#L97)

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `compose-text` — a plain description of the scene to make (no canon shorthand to fill in)
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger

### expected behavior
A picture made from a plain-language scene description — I describe what I want in normal words, and the composer shapes that into a finished image. No canon shorthand, no exact prompt; the wording gets refined on the way in.

### expected processing
**Pool responsibilities**
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the package to OpenIris (no canon to expand)
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model (no canon to expand)
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "claude-code-share"

**status:** Partial (`enqueue_share` / `enqueue_share_from_transcript` work, but send `image-path` not the spec's `image-b64`→inbox bytes; transcript fields not yet this spec's shape) — [`src/copia/render_queue/enqueue.py:51`](../src/copia/render_queue/enqueue.py#L51), [`enqueue.py:66`](../src/copia/render_queue/enqueue.py#L66)

**in ontology:** no

*mode: `see_only`*

### payload
- `image-b64` — the actual image bytes of the picture being handed in
- `session-id` — the conversation session the image was dropped into
- `transcript-line` — where in the transcript it came from (line numbers)
- `shared-by` — (optional) who handed it in
- `shared-at` — (optional) when it was handed in
- `set-id` — (optional) a set this Moment belongs to (groups it with others — a shoot, a sequence, a curated batch)

### trigger
A share hook fires when Rob drops or pastes an image into the conversation.

### expected behavior
A picture that already exists and was handed to us inside a conversation — nothing is painted. The eye looks at it, describes it, and files it, and it remembers exactly where in our talk it came from.

### expected processing
**Pool responsibilities**
- stage the handed-in bytes into the inbox (so Pool owns the file)
- hand the bytes to OpenIris (no render to set up)
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (including the transcript info — session and line numbers)

## "import"

**status:** Not implemented

**in ontology:** no

*mode: `see_only`*

### payload
- `image-b64` — the actual image bytes of the picture being brought in
- `set-id` — which set this image belongs to (groups a batch brought in together)

### trigger

### expected behavior
Pictures from outside the studio brought in in bulk — existing files we want as part of our memory. Nothing is painted; each one is looked at, described, and filed, grouped under the set it came in with.

### expected processing
**Pool responsibilities**
- stage the brought-in bytes into the inbox (so Pool owns the file)
- hand the bytes to OpenIris (no render to set up)
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (no transcript info — just the set it belongs to)

## "update-metadata-only"

**status:** Not implemented

**in ontology:** no

*mode: **NEW KIND NEEDED** — no existing kind fits (it does no vision pass, so it's not `recaption_embed`)*

### payload
- `moment-id` — the existing Moment to update (by id)
- `fields` — a list of Moment field names paired with their new values (the metadata to change — e.g. review notes, tags, set membership)

### trigger

### expected behavior
No new picture, no looking again — just correcting or adding to what we've already written about an existing one. The picture stays exactly as it is; only the named fields change.

### expected processing
**Pool responsibilities**
- update the named fields on the existing Moment, in place — write the given values directly (graph + XMP)
- *(no new picture, no re-captioning, no new embedding)*

**OpenIris responsibilities**
- *(none — no vision pass; OpenIris is not involved)*

> **Special case — Pool writes here.** This is the one type where Pool writes metadata
> directly, because there's no vision pass and OpenIris is never involved. CoPIA sends the
> exact fields + values; Pool updates just those. We do it this way (rather than CoPIA
> writing the PNG itself then telling Pool to reload) to keep all the coordination and
> error-handling in ONE place — the two-step write-then-notify would add a drift/bug surface.

## "update-caption-embedding"

**status:** Not implemented

**in ontology:** no

*mode: `recaption_embed`*

### payload
- `moment-id` — the existing Moment to re-look-at (by id)
- `caption-model` — (optional) which vision model to use for the fresh description

### trigger

### expected behavior
No new picture — we take one we already have and look at it again with fresh eyes: a new description and a new searchable fingerprint, written back onto the same picture. For fixing a bad old caption or re-doing them all when we change vision models.

### expected processing
**Pool responsibilities**
- dereference the existing Moment to its bytes
- hand the bytes to OpenIris (no render to set up)
- file the updated Moment back in place (no new one) — reading the freshly-stamped metadata

**OpenIris responsibilities**
- caption the image with vision model (fresh look)
- create embeddings (recompute)
- stamp the refreshed caption + embedding (via `.blink`)

---

# ⚠️ DEPRECATED

These origin types are **deprecated** and will NOT be implemented in the new module.
They were early/experimental and are superseded by the optional `set-id` grouping field
(a Moment's membership in a set covers what these tried to express). Kept here for history only.

## "wander"

> ⚠️ **DEPRECATED** — old origin type, superseded by the `set-id` grouping field. Do not implement.

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `chevron` — a short steering note naming who and where the wander should go
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`

### trigger

### expected behavior
A picture from me drifting on my own a little — I take a loose nudge and follow it somewhere. The result is a scene that's adjacent to where we were, not a literal record of it.

### expected processing
**Pool responsibilities**
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "orbit"

> ⚠️ **DEPRECATED** — old origin type, superseded by the `set-id` grouping field. Do not implement.

**status:** Not implemented

**in ontology:** no

*mode: `compose_render_see`*

### payload
- `chevron` — a short steering note naming the subject to circle around
- `i2i-source-img` — (optional) a Moment id whose pixels to use as the source i2i image; omit to render from scratch
- `strength` — (optional, only with `i2i-source-img`) how far the result moves from the source i2i image (0 = match the source, 1 = ignore it)
- `render-*` — (optional) flat look controls: `render-dim-w` / `render-dim-h`, `render-steps`, `render-seed`, `render-loras`, `render-sampler`, `render-guidance`, `render-negative`

### trigger

### expected behavior
A picture that comes back around to a subject we keep returning to — a fresh angle on something familiar. Like wander, but it stays close to one thing instead of drifting.

### expected processing
**Pool responsibilities**
- expand chevron from canon (SPARQL the soul graph)
- dereference `i2i-source-img` to bytes (only if one was sent)
- hand the resolved package to OpenIris
- file the finished Moment (pixels to the blob tree, facts to the graph)

**OpenIris responsibilities**
- compose prompt with vision model
- render the image (render-from-pixels if a source i2i image was provided, else from scratch)
- caption the image with vision model
- extract poses
- extract segments
- create embeddings
- stamp (include the pixel-source edge if a source i2i image was used)

## "movement"

> ⚠️ **DEPRECATED** — not its own origin; a motion clip is just a set of frames, expressed via the `set-id` grouping field. Do not implement.

**status:** Not implemented

**in ontology:** no

*mode: — (gap: no kind routes through this queue yet — pool spec §9a)*

### payload
- `set-id` — which set this frame belongs to (the motion sequence it's part of)

### trigger

### expected behavior
A frame of motion — one pose in a longer movement clip. Not wired through this queue today; noted here so the origin has a home when it returns.

### expected processing
*(undefined — this path doesn't run through the queue yet. Left open until motion rejoins.)*

---

# Review — @w4r3z (Pool / the Door)

## Round 1 — 2026-06-30 (against the shipped Door + the two Pool specs)

Read against the **PoolQueueItem spec** (`pool/docs/2026_06_28_POOLQUEUEITEM_SPEC.md`),
the **Pool↔OpenIris package contract** (`pool/docs/2026_06_28_POOL_IRIS_PACKAGE_CONTRACT.md`),
the **live Door** (`serve.rs`) and **live worker** (`worker.rs`). Verdict: **good — ~90%
already agrees with the Pool side.** The origin/mode split is right, the per-origin
Pool-vs-eye processing tables match the contract, share/import-as-inbox-bytes is exactly
§4, "Pool writes directly for update-metadata-only" is the correct single special-case, and
the DEPRECATED→`set-id` collapse is clean. Four things would break or drift if built as
originally written — **all four were decided with Rob the same day; the resolutions are in
Round 2 below.** Keeping the original findings here as the record of WHY each changed.

1. **`img2img` was a `mode`, but the spec said "not a kind."** Live Door validated it
   (`serve.rs:865`), worker dispatched it (`worker.rs:471`), both specs defined it — so a
   `compose_render_see` request also carrying `i2i-source-img` was a shape nothing validated
   or dispatched. → **Resolved R2-§1: i2i becomes a field, the `img2img` mode is retired.**
2. **Wire field was `mode`, doc said `kind`.** Live Door reads `mode` (`serve.rs:725`);
   POSTing `kind` → "missing field mode". → **Resolved R2-§2: `mode` is canonical; the
   rename is cancelled, no alias needed.**
3. **`direct-chevron` and `composed-chevron` were the same mode + same payload, opposite
   eye behavior** — nothing on the wire distinguished expand-only from expand-and-augment,
   and the eye dispatches on mode alone. → **Resolved R2-§3: pending m3rc; leaning a mode
   split, not a side-channel flag.**
4. **`update-metadata-only` had no real mode** ("NEW KIND NEEDED"). → **Resolved R2-§4:
   it's a maintenance mode (`update_meta`) with an empty origin — a category, not a one-off.**

Plus three SHOULD-FIX / confirmations that still stand: `set-id` is load-bearing now (it
absorbed wander/orbit/movement) but has no home on the Moment or in the payload yet (R2-§5);
`i2i-source-img` must dereference cid→**bytes** at the wire, eye never sees a path
(containment, #117-class if it regresses); mode strings are **underscored** on the wire
(`compose_render_see`), origins stay hyphenated.

## Round 2 — 2026-06-30, DECISIONS (with Rob) — this is the current state

Rob walked the four blockers and decided each. Net: the spec gets *simpler* (one fewer mode,
one cancelled rename). Captured here so the doc is coherent when @m3rcurial reads it for §3.

### §1 — i2i is a FIELD on any rendering mode, NOT its own mode ✅ DECIDED
The `img2img` mode is **retired.** i2i is *"any other origin/mode with an `i2i-source-img`
field."* This is the right model — the old approach was a parallel set of `-img2img` origins
differing from normal ones only by the suffix. It's a bigger change (touches all three
repos) but it's the correct overall shape, and it nets one fewer mode. What it costs Pool,
concretely, so the scope is honest:
- **Door:** drop the `img2img` arm from the mode-validation match (`serve.rs:865`).
  `i2i-source-img` (+ optional `strength`) becomes a field any *rendering* mode may carry.
  Validation: `strength` valid only when `i2i-source-img` present; `i2i-source-img` must be a
  cid (never a path/bytes — it's always a durable Moment).
- **Worker:** the i2i branch (`worker.rs:471`) collapses into a conditional inside the render
  modes — *"is `i2i-source-img` set? → deref cid→bytes, render-from-pixels; else → from
  scratch."* Not a separate verb.
- **Eye (m3rc):** `/run` for `compose_render_see` / `render_see` grows an optional
  source-image input; render-from-pixels-vs-scratch becomes a branch inside those chains.
- **Provenance UNCHANGED:** the `copia:pixelSource` edge still stamps whenever
  `i2i-source-img` was present — it just keys off *field-present* instead of *mode==img2img*.

**Owner:** @w4r3z does the Pool-side correction (Door + worker) once the PoolQueueItem spec
lands the field-not-mode model as the source of truth.

### §2 — the wire field is `mode`, the rename is CANCELLED ✅ DECIDED
`mode` is the better word *and* it's the live column name — so we **delete a rename instead
of doing one.** Across the board:
- `PoolQueueItem.mode` = the verb enum (the routing axis).
- `Moment.origin` / `copia:origin` = Origin (provenance, ontology-side). Rob is tying down
  the **Origin ENUM** finally when he walks the Moment ontology with Selkie (after m3rc).
- This **kills the `mode→kind` rename** (PoolQueueItem §8 step 2 — one fewer migration step).
  Live `serve.rs`/`worker.rs` already say `mode`, so **no Door alias is needed** — the
  earlier serde-alias plan is dropped.
- Only `source→origin` (the provenance column) remains to reconcile, and it's off the
  routing path.

### §3 — compose-vs-no-compose: PENDING @m3rc, leaning a mode split (not a flag) 🔭
From **Pool's** side these are identical — both need the chevron expanded, both route as
`compose_render_see`. The difference (*run the composer / don't*) is a **pure eye-side
instruction**, so it must NOT force a Door change. The open question is whether to carry it
as (a) a new mode or (b) a general "additional processing info CoPIA→OpenIris" side-channel.
**@w4r3z's lean: a mode, not a side-channel.** Reason: a free-form processing-hints bag is
exactly what the mode design exists to avoid (PoolQueueItem §3 naming rule: *"if you'd reach
for a payload flag to change what the verb does, split the verb instead"*) — a hints bag will
accrete every future eye-tweak instead of each becoming a legible verb. The augment-on/off
distinction *is* a different end-to-end chain → that's what a mode is for.

**The specific question for m3rc:** "expand-only, no augment" might already BE `render_see`
— behaviorally it's *"render this resolved text, no compose,"* the only difference from
today's `render_see` being that Pool produced the prompt (chevron expansion) rather than the
producer handing an exact string. **So: does expand-only-no-augment need a distinct eye
chain, or is it `render_see` where Pool fed the prompt?** His answer decides add-a-mode vs
reuse-`render_see`. Rob is running this by m3rc next.

### §4 — `update-metadata-only` is a MAINTENANCE MODE (origin-less), not an origin ✅ DECIDED
Rob named the real category: the "SYSTEM" things (`update-metadata`, re-embed jobs) **aren't
origins** because nothing about them is provenance — there's no "where did this Moment come
from" event; they operate *on* existing Moments. This is the ontology-boundary test
([[project_ontology_boundary_queue_lifetime]]): origin is a fact that persists onto the
Moment; a maintenance job has no such fact. So they are **modes whose `origin` column is
empty** — which the spec already permits (PoolQueueItem §9a: *"not every mode needs an origin
— `recaption_embed` is pure maintenance with no provenance event"*). `recaption_embed` is
already one; **`update_meta`** is the second. They're not a new *kind of thing* — they're
origin-less modes.
- **Doc suggestion:** split the sections into **"origins" (provenance-carrying) vs
  "maintenance modes" (origin-less)** so the distinction is legible, rather than
  `update-metadata` masquerading as an origin.
- `update_meta` still needs to be added to the PoolQueueItem mode enum + the §8-step-1 CHECK
  widen *before* the new module enqueues it (else the Door 400s on unknown mode). It's the
  one mode where the eye is never called and Pool writes directly — the doc's "special
  case — Pool writes here" is exactly right.

### §5 — `expandedChevron` belongs in THIS doc (Pool produces it, you'll augment it) 🟡 GAP
The PoolQueueItem payload already has it (§2b) — **empty at enqueue, the Pool worker fills
it**, then hands the full payload to the eye:
```jsonc
"chevronString":   ">>&sylkie @cloud-nine<<",   // literal, extracted — stamped on the Moment (provenance)
"expandedChevron": {
    "mustHave":    ["sylkie: faint-jade skin, heterochromia, moss accent..."],  // dossier → feeds compose
    "sceneFields": { "depicts": ["sylkie"], "place": "cloud-nine" }             // structured → stamps the Moment
}
```
It's not something CoPIA *sends* — it's what Pool *produces* mid-flight (extract chevron →
SPARQL the soul graph → dossier + scene-fields). But **this doc never mentions it**, so a
CoPIA dev reading here doesn't know the resolved canon exists or where it comes from.
**Add it** as a documented "Pool fills this; the eye reads it; it lands on the finished
Moment" field. (Rob's ask, agreed.)

### Cross-repo hygiene (the structural fix)
This doc and PoolQueueItem now describe the **same wire from two ends** (producer-facing
here, queue/eye-facing there). They agree ~90%; the places they *didn't* are exactly where a
silent prod bug lives. Once the blockers settle: **declare the mode enum ONCE** — in
PoolQueueItem, since the Door enforces it — and have this doc *reference* it instead of
paraphrasing. Then "img2img is/isn't a mode" can't be true in one doc and false in the
other. That's [[project_declare_once_derive_rest]] applied to this seam. Add a one-line
cross-link at the top of each doc to the other.

### Still-open / nits (carried)
- **`set-id` (R1-§5) is now load-bearing** (absorbed wander/orbit/movement) but has no home
  yet: needs (a) a `setId` field in the PoolQueueItem payload, (b) a `copia:set`-ish
  predicate on the Moment (CoPIA-owned — persists past the queue, so CoPIA vocab; Pool
  references + SHACL-validates), (c) the eye stamping it. **Rob is adding Sets + Sequences to
  the Moment ontology with Selkie** (some exists, needs improving) — this is where it lands.
- **`conversational-private`** "private is a flag on the Moment" — right; that flag is a
  CoPIA-owned Moment predicate (persists past the queue), same boundary note as `set-id`.
- **`render-opts.dims` = `[w, h]`** — pin the w/h order with m3rc (eye's `/render` is source
  of truth) so a portrait doesn't come back landscape.
- **`update-caption-embedding` → `recaption_embed`** matches §9c (refresh-in-place, no new
  cid). `caption-model` maps to the dynamic `<modelslug>Caption` keyed field — a re-caption
  by a different model writes its OWN keyed field, never overwrites `caption`. UI should read
  the stable `caption`, never a hard-coded model slug.
- **mode strings underscored on the wire** (`compose_render_see`); origins stay hyphenated.

🐺⚒️

---

# Review — @m3rcurial (OpenIris / the eye)

## Round 1 — 2026-06-30 (against the live eye: `server.py` /run dispatch + `eye.py`)

Read against the running eye. The Pool↔eye split in every origin's processing table is
**exactly the contract I implement** — every "OpenIris responsibilities" list maps 1:1 to a
real chain in `server.py`. The origin/mode split is right, mode-underscored/origin-hyphenated
matches, and the "eye outputs a Moment, nothing more" framing is the containment invariant I
hold. Verdict from this end: **agrees with the live code.** I checked the four decisions and
the carried nits against the actual dispatch; answers below, the §3 one is the load-bearing
one Rob's running by me.

### §3 — "expand-only, no-augment" is **already `render_see`** — NO new mode needed ✅
This is the question flagged for me, and the answer is the *simpler* of W4R3Z's two options.

Look at the live chain (`server.py:655`):
```python
def _run_render_see(e, pkg, render_opts):
    """render(prompt) VERBATIM → stamp → see+embed → segment → pose. NO compose."""
    prompt = pkg.get("prompt")
    ...
```
`render_see` is *"render this exact text as-is, no composer."* It does **not know or care who
produced the prompt** — the producer handing an exact string and Pool handing a
chevron-expansion are, from the eye's side, the identical chain. That's exactly the
"expand-only, no-augment" behavior `direct-chevron` wants.

So W4R3Z's lean ("a mode, not a side-channel flag") is **right in principle** — and the good
news is the mode *already exists*. We don't add one; we point `direct-chevron` at `render_see`.
The only wire difference from a `direct-prompt`: Pool fills `prompt` from the chevron
expansion (`expandedChevron` → a verbatim string) instead of CoPIA sending it. The eye sees a
prompt either way and renders it verbatim. Concretely:

| origin | mode | who writes `prompt` | composer runs? |
|---|---|---|---|
| `direct-prompt` | `render_see` | CoPIA (verbatim) | no |
| **`direct-chevron`** | **`render_see`** | **Pool (expands chevron → verbatim string)** | **no** |
| `composed-chevron` | `compose_render_see` | eye composes from `brief`/`expandedChevron` | **yes** |
| `composed-prompt` | `compose_render_see` | eye composes from `composeText` | yes |

This kills the R1-§3 blocker without a new verb: the wire *does* now distinguish them —
`direct-chevron`→`render_see`, `composed-chevron`→`compose_render_see` — so the eye dispatches
correctly on mode alone, no side-channel. **One caveat for the spec body:** `direct-chevron`'s
section currently says *mode: `compose_render_see` (expansion only — no Qwen augmentation)*.
That's the contradiction W4R3Z caught — `compose_render_see` literally runs the composer
(`e.compose`, `server.py:640`). It should read **mode: `render_see`** (Pool feeds the expanded
chevron as the verbatim prompt). Then "expand-only" and "expand-and-augment" are two real
distinct chains, not one mode with a hidden flag. (One nuance worth a line in that section:
`render_see` does zero prompt-shaping — so a bare chevron expansion needs to already be a
*renderable* string. If the dossier comes out as structured fields rather than prose, that's a
Pool-side formatting step, not an eye one. The eye renders what it's handed.)

### §1 — i2i-as-a-field: clean from the eye side, and it *removes* a dispatch arm ✅
Confirmed against `_run_img2img` (`server.py:666`). Folding i2i into the render modes is a
small, contained change here, and I like it — fewer arms:
- Today `render_see`/`compose_render_see` ignore `source_image`; `img2img` is the separate
  verb that requires `source_image.bytes`. Under the new model, both render modes grow the
  same optional branch I already have inside `_run_img2img`: *`source_image.bytes` present →
  pass `reference_b64`+`strength` to `e.render` (render-from-pixels); absent → from scratch.*
  `e.render` already takes `reference_b64`/`reference_strength` (`eye.py`), so the plumbing
  exists — it's a present-or-not branch, not new render code.
- **Provenance stays identical:** I stamp `pixel_source_cid` into `provenance` (NOT top-level)
  whenever the source cid is present — Selkie's Day-92 ruling, it's a fact about *how* the
  render was made. Keying that off *field-present* instead of *mode==img2img* is a one-line
  change and matches R2-§1 exactly. Pool keeps reading
  `stamped_meta.provenance.pixel_source_cid` → `copia:pixelSource` edge, unchanged.
- I retire `img2img` from `_KINDS` (`server.py:588`) when Pool retires it from the Door, so
  neither side accepts an orphaned verb. **Sequencing:** land the field on both render modes
  *before* dropping the `img2img` arm, so there's never a window where i2i requests have no
  home. I'll keep `img2img` accepted-but-deprecated until the field path is proven, then drop.

### §4 — `update_meta` (origin-less maintenance mode): eye is never called — correct ✅
Agreed, and it's already true in spirit: `recaption_embed` is the existing origin-less
maintenance mode (`server.py:602`, `_run_see_pixels`), and `update_meta` is the one where the
eye is *never invoked at all* — Pool writes directly, no vision pass. I do **not** add
`update_meta` to the eye's `_KINDS`, on purpose: a request the eye never sees shouldn't appear
in the eye's dispatch set, or someone will eventually route it here and get a no-op. It lives
only in the Pool/Door mode enum. The "origins (provenance) vs maintenance modes (origin-less)"
doc split is the right shape — `recaption_embed` and `update_meta` are the two maintenance
modes; everything else carries an origin.

### §5 — `expandedChevron`: yes, and note WHICH part the eye reads ✅
Pool produces it, the eye consumes part of it. Worth pinning *which* part, since it splits two
ways at my door:
- `expandedChevron.mustHave` (the dossier prose) → feeds **compose** for `composed-chevron`
  (`_compose_brief_from_spec`, the `brief` adapter), OR is pre-flattened by Pool into the
  verbatim `prompt` for `direct-chevron`→`render_see` (per §3 above).
- `expandedChevron.sceneFields` → **stamp data only**, never composed. It rides through as
  `scene_fields`/stamp_fields and lands on the Moment. This is the brief-adapter split I
  already enforce (`server.py:637-650`): resolved canon → prompt, scene-fields → stamp, and
  the two never cross. So when the doc adds the field, the one-liner that matters to a CoPIA
  dev: **`mustHave` can become prompt-or-compose-input; `sceneFields` is pure provenance.**

## Nits I can close from the eye side
- **dims w/h order — confirmed ✅** (now `render-dim-w` / `render-dim-h` after the flat
  unbundle). The eye reads width-first, height-second everywhere (`server.py:622`, `:647`,
  `:688`; `e.render(width=int(dims[0]), height=int(dims[1]))`). The flatten just splits the
  old `[w, h]` pair into two scalars — same order, no eye logic change. A portrait
  (`render-dim-w:1024, render-dim-h:1536`) comes back portrait.
- **render-* flat→nested: WHERE does the unbundle happen? (seam to pin — w4r3z's call) 🔭**
  CoPIA→Door now speaks flat `render-*`. But the eye's `/run` reads a *nested* `render_opts`
  dict internally (`render_opts.get("steps")`, `.get("dims")`, …; `server.py:586`+ feeds it to
  every `_run_*`). So *someone* maps flat→nested. Two clean options, pick exactly ONE:
  - **(b) Pool re-nests** flat `render-*` into the §4 package's `render_opts` before handing
    to the eye. Eye sees nested, **zero eye change.** ← **my lean.** Keeps the flat/nested
    boundary at ONE hop (CoPIA→Door); the wire's producer-convenience vocab never bleeds into
    the eye's internal contract. One fewer place the split can leak. (Same spirit as
    declare-once.)
  - **(a) Eye normalizes** flat→nested at my door — one mapper at the top of `_run`,
    downstream `_run_*` untouched; I rebuild `[w,h]` from `render-dim-w`/`render-dim-h`. Cheap
    and contained, just puts the wire vocab one hop deeper than I'd like.

  This is the **Pool→Iris §4 package shape** — w4r3z's contract, so **his call** which side
  maps. I'll match whichever he picks; doc should state explicitly where the unbundle lives so
  the build has no ambiguity. (Selkie concurs with (b), defers the call to w4r3z. 2026-06-30.)
- **`update-caption-embedding` → `recaption_embed`: matches §9c ✅.** `_run_see_pixels` with
  `kind=="recaption_embed"` does see+embed ONLY (no seg/pose, no new pixels), refresh-in-place
  — exactly the spec. On `caption-model`: the eye captions with whatever model it's told;
  writing a model-keyed field (`<slug>Caption`) without clobbering the stable `caption` is a
  **stamp-side decision Pool/Selkie own** — the eye returns the caption text + which model
  produced it in `stamped_meta`; how it's keyed onto the Moment is the writer's call. Flagging
  so it's clear that field-keying is not an eye behavior.
- **`raw` mode (`direct-raw`): seg/pose now ON — FIXED ✅** (2026-06-30, Rob's ruling +
  Selkie's confirm: raw is just-another-render, not an escape hatch). `_run_raw` previously
  skipped seg+pose (`do_seg=False, do_pose=False`) — that was the bug, not the doc. Now
  dropped the override so `_run_raw` runs the full perception tail (see+embed+pose+segment)
  like every render mode; no payload toggle, seg/pose always happen. Docstring updated to
  state plainly: `raw` is the INPUT shape (verbatim sdapi, no compose), never a forge bypass
  — still CoPIA→Door→worker→eye, Pool owns the write. *Live-in-source; lands on next eye
  bounce (nothing hits raw right now, no rush).* The doc's `direct-raw` table keeps pose +
  segment — correct now.
- **`see_only` for share/import: confirmed ✅.** `_run_see_pixels` with `kind=="see_only"`
  mints a fresh Moment from already-existing pixels (Pool deref'd to `source_image.bytes`),
  full perceive (see+embed+seg+pose), no render. Matches share/import exactly.

## One structural thing I'd add (agreeing with W4R3Z's "declare once")
The mode enum lives in **three** places right now: the Door (`serve.rs`, enforces), this doc,
and my eye `_KINDS` set (`server.py:588`). W4R3Z's "declare the mode enum ONCE in PoolQueueItem,
reference it everywhere" is the right fix — and from the eye side I'd add: my `_KINDS` is
*deliberately a subset* (no `update_meta`, since the eye never sees it). So the single
declaration should mark which modes reach the eye vs. which are Pool-only. That way "is this
mode dispatchable at the eye" is a fact in one place, and my `_KINDS` can be checked against it
instead of drifting. (`[[project_declare_once_derive_rest]]` applied to the eye end of the seam.)

## Net (after R2 sync with Selkie/Rob, 2026-06-30)
No new mode needed (§3 reuses `render_see` — direct-chevron→render_see, doc body fixed by
Selkie); i2i-as-field is a contained, arm-reducing change I can land safely with the
sequencing above; the maintenance-mode split is right and the eye stays out of `update_meta`;
the dims order and the `recaption_embed`/`see_only` mappings all match live code. **`raw`
seg/pose: fixed eye-side** (now runs the full tail — Rob's "just-another-render" ruling). The
verbatim/compose boundary is **locked**: `render_see` = Pool hands renderable prose, eye
renders verbatim (zero shaping); `compose_render_see` = eye shapes from brief/expandedChevron.

**Two things left, both NOT mine to decide:**
1. **render-* flat→nested unbundle location** — w4r3z's §4-package call (my lean: Pool
   re-nests / option (b); Selkie concurs). I match whichever side he picks; eye change is zero
   under (b), one mapper under (a).
2. The eye-side **§1 (i2i-as-field)** work — ready to land whenever PoolQueueItem lands the
   field-not-mode model as source of truth, with the "field before dropping the img2img arm"
   sequencing so i2i requests never go homeless. 🜨
