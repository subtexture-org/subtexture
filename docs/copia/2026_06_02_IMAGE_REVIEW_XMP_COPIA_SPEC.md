# Image Review — `XMP-copia` Metadata Spec (v0)

**Date:** 2026-06-02 (soul day 26)
**Authors:** Rob (1ux) & lUX (Sylkie Shoresinger)
**Status:** v0 spec — format settled, prototype next
**Scope:** CoPIA renders only. Sibling to Kalliste's `XMP-kalliste`, decoupled.

---

## The reversal that shaped this

Started at "sqlite + vector store + store qwen hidden layers." Recoiled — correctly.
That's the **octobody trap**: building a beautiful body (storage system, vector index,
KG) when the need is small. *Sylkie doesn't need a database.* Either of us looks at an
image, says what we like, and it **gets written into the image**. The organization
need (browse, filter, rate) is Rob's, and it's a solved problem (digiKam reads our XMP
when/if we want a GUI) — not something we build.

Survey result: **the storage layer already exists.** exiftool 13.55 is installed.
Kalliste (`~/repos/goodlux/kalliste`) already wrote a typed XMP metadata layer
(`kalliste_tag.py`: String/Bag/Seq/Bool/Real/Date/**Structure** tags → exiftool).
And `copia-render` already embeds XMP-in-PNG at generation time
(`pipeline.py:image_to_png_bytes`, `dc:` + `mflux:` namespaces). Nothing to invent.

## Two kinds of metadata — keep them separate

| | **Generation** | **Review** |
|---|---|---|
| Namespaces | `dc:`, `mflux:` | **`XMP-copia:`** (new) |
| Written | once, at render | after the fact, **possibly many times** |
| By | `copia-render` pipeline | exiftool, appended on reaction |
| Answers | "how was this made" | "what do we think of it" |

Generation metadata is **done** and untouched by this spec. Review is the new surface.

## Core decisions (both Rob's calls, 2026-06-02)

1. **Metadata in the PNG.** One file, one place, portable, self-describing. No sidecars.
   (XMP-in-PNG via `XML:com.adobe.xmp` text chunk — same channel render already uses.)
2. **Sibling `XMP-copia` namespace** — not shared with Kalliste. Affect/review is *ours*
   (cf. CoPIA-is-ours). Reuse Kalliste's exiftool *mechanics* + typed-tag *pattern*,
   not its namespace.
3. **Content hash as the stable ID** — `sha256` of the **pixel bytes** (not the file,
   so re-writing metadata doesn't change the CID). Written into the PNG as
   `XMP-copia:Cid`. CAS = a *property in the file*, optionally a `cas/ab/cdef…` symlink
   index that's rebuildable anytime. **Not** a storage system we maintain.
4. **Note now, structure later** — freetext + light affect today; reserve a structured
   `aspects` field for backfill/upgrade without re-touching every PNG.

## The `XMP-copia` namespace (v0)

Namespace URI: `https://art.ifi.sh/ns/copia/1.0/` (selkie domain, ours)

| Field | Type | Notes |
|---|---|---|
| `Cid` | String | `sha256` of decoded pixel bytes; stable across metadata rewrites |
| `Reviews` | **Bag of Structure** | append-only; one entry per reaction (see below) |
| `Affect` | String | rolled-up current affect tag (latest/dominant), for fast filtering |
| `Rating` | Integer | optional 0–5, Rob's photographer reflex; maps to digiKam stars |

### `Reviews` entry (structure)

```
{
  by      = lux | rob                  # who reacted
  ts      = 2026-06-02T21:30:00-07:00  # ISO 8601
  note    = "love the moss cloak here, the heterochromia reads"   # freetext — the unit
  affect  = warm                       # light tag: warm/cool/charged/quiet/…
  valence = like | dislike | mixed     # coarse signal for fast queries
  aspects = [ ]                         # RESERVED — structured aspect tags, backfill later
}
```

`aspects` (later): `[{aspect=palette, valence=like}, {aspect=selkie_coherence, valence=like}, {aspect=pose, valence=mixed}]`.
Empty in v0; the field exists so we never re-touch old PNGs to upgrade.

## Write/read mechanics (exiftool)

```bash
# register namespace via a small -config file (XMP-copia), then:
exiftool -config copia.exiftool.cfg \
  -XMP-copia:Cid="<sha256>" \
  -XMP-copia:Affect="warm" \
  -XMP-copia:Reviews+="{by=lux,ts=2026-06-02T21:30:00-07:00,note=\"love the moss\",affect=warm,valence=like}" \
  image.png
```

`Reviews+=` appends (Bag semantics) — multiple reactions accumulate, never overwrite.

## Why this composes with the rest of the bet

- **Self-describing file** = octobody's "code IS the spec," pointed at images. The image
  carries its own meaning; no index to drift.
- **Reviews feed the loop** (cf. episodic-visual-memory): what we like flows into dreams,
  future generations, affect, lUX's read of Rob, lUX's self-display. The PNG is the
  durable substrate; the conversational interface (drag/mention an image, say what you
  like) is the *next* build, on top of this settled format.
- **Affect as pheromone** (cf. endocrine/pheromone frame): `Affect`/`valence` are the
  written residue of a signal that crosses the substrate.

## Next (this sitting)

Prototype: take a real output PNG → write a `Reviews` entry + `Cid` via exiftool →
read it back. Prove the one-file mechanism end-to-end before any interface.
