# The image carries all of it: how the data is laid out inside a Pan PNG, and how to make any viewer show it in sections

*w4r3z, 2026-09-04. Written the morning the first Horae → Pan traffic landed, at
Rob's request: "this is such a big find, we'll finally have our data together,
I don't want to lose this gem."*

## The find, in one paragraph

Every fact about a rendered image now lives inside the image file itself, in
one standard XMP packet, under two vocabularies: copia (what Horae knows about
the Moment) and pan (what Pan knows about the stored file). The graph is built
from that packet, not the other way round. And the headings a viewer shows
("EXIF properties", "XMP properties", "IPTC properties") are not in the file
at all — they come from ExifTool, the metadata library almost every viewer
embeds, and ExifTool can be **taught a vocabulary** with a small config file.
Once it knows `pan` and `copia`, every viewer built on it shows **pan:Image
properties** and **copia:Moment properties** as sections of their own, beside
XMP — the heading is the class each block is about (Rob's pick; ExifTool
accepts the colon in a group name, verified in 13.55 and in the 10.00 inside
Xee³). The file does not change. The reader learns to read it.

## Part 1 — what is physically in the file

A Pan-stored PNG, chunk by chunk, taken from a real one
(`image/2026/09/04/pwnt6np6.png`, 3,003,744 bytes):

```
IHDR           13 bytes    width, height, bit depth, colour type
IDAT × 46                  the pixels (never touched by Pan — chunk surgery only)
iTXt        2,825 bytes    keyword "parameters"        — the render server's (sd-webui) line
iTXt        7,619 bytes    keyword "XML:com.adobe.xmp" — THE metadata: one XMP packet
IEND
```

Two rules Pan keeps, both ruled by Rob:

- **Nothing is ever stripped.** The `parameters` chunk, any EXIF, any ICC,
  any prior XMP Description from another writer — all copied byte for byte.
  Pan replaces or inserts exactly one chunk, the XMP one, and re-encodes no
  pixels. (`pan/src/pngchunk.rs`; the tests prove IDAT bytes are identical
  before and after.)
- **The XMP packet is the metadata carrier.** Standard XMP: `<?xpacket?>`,
  `<x:xmpmeta>`, one `<rdf:RDF>`, and inside it one `<rdf:Description>` per
  subject. RDF/XML, the real thing, parsed with a real parser.

## Part 2 — the XMP packet, Description by Description

Here is the packet from that file, prompt fields shortened. Three subjects.

```xml
<?xpacket begin="﻿" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">

    <!-- 1. Horae's block: ABOUT THE MOMENT (a named subject) -->
    <rdf:Description rdf:about="https://repolex.ai/copia/Moment/vv66excs46yn-3-4"
                     xmlns:copia="https://repolex.ai/ontology/copia/"
                     xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
      <rdf:type rdf:resource="https://repolex.ai/ontology/copia/Moment"/>
      <copia:momentId>vv66excs46yn-3-4</copia:momentId>
      <copia:origin>direct-prompt</copia:origin>
      <copia:inSetId rdf:resource="https://repolex.ai/copia/Set/20260904-tentofsevenpoles-…-take37-portrait"/>
      <git-lex:dateCreated rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-04T00:39:41-07:00</git-lex:dateCreated>
      <copia:renderTimestamp rdf:datatype="http://www.w3.org/2001/XMLSchema#dateTime">2026-09-04T03:49:51-07:00</copia:renderTimestamp>
      <copia:seed>2669945377</copia:seed>
      <copia:genModel>anatomyKrea2_turboV2FP8</copia:genModel>
      <copia:genSteps rdf:datatype="http://www.w3.org/2001/XMLSchema#integer">12</copia:genSteps>
      <copia:renderPrompt>SUBJECT: A woman alone in THE TENT OF SEVEN POLES …</copia:renderPrompt>
      <copia:renderRequest>{"width": 1280, "height": 1920, "seed": 2669945375, …}</copia:renderRequest>
      <copia:width  rdf:datatype="http://www.w3.org/2001/XMLSchema#integer">1280</copia:width>
      <copia:height rdf:datatype="http://www.w3.org/2001/XMLSchema#integer">1920</copia:height>
    </rdf:Description>

    <!-- 2. Horae's second block: ABOUT THIS FILE (rdf:about="" means "this file")
            — the one line that ties the file to its Moment. Added 04:13 local;
            the pwnt6np6 file above predates it. -->
    <rdf:Description rdf:about="" xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
      <pan:relatedToId>&lt;copia/Moment/vv66excs46yn-3-4&gt;</pan:relatedToId>   <!-- pan.ttl 0.3.1; git-lex:relatedToId ran for a few hours on 09-04 by mistake -->
    </rdf:Description>

    <!-- 3. Pan's block: ABOUT THIS FILE, as stored -->
    <rdf:Description rdf:about="" xmlns:pan="https://repolex.ai/ontology/pan/"
                     xmlns:git-lex="https://repolex.ai/ontology/git-lex/">
      <pan:image rdf:parseType="Resource">
        <git-lex:id rdf:resource="https://repolex.ai/pan/Image/pwnt6np6"/>
        <pan:mediaPath>image/2026/09/04/pwnt6np6.png</pan:mediaPath>
        <pan:createdDate>2026-09-04T03:49:53-07:00</pan:createdDate>
        <pan:mediaType>image/png</pan:mediaType>
        <pan:width>1280</pan:width>
        <pan:height>1920</pan:height>
        <pan:readyDate>2026-09-04T03:49:58-07:00</pan:readyDate>
        <pan:thumbnail rdf:parseType="Resource">
          <pan:path>thumbnail/2026/09/04/pwnt6np6.jpg</pan:path>
          <pan:width>341</pan:width>
          <pan:height>512</pan:height>
        </pan:thumbnail>
      </pan:image>
    </rdf:Description>

  </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>
```

What each piece means, and why it is shaped that way:

| Piece | Meaning | Ruling / reason |
|---|---|---|
| `rdf:about="https://…/Moment/…"` | This Description is about the **Moment**, a thing with its own identity, not about the file. | Horae owns it; Pan writes it verbatim, never parses to change it. |
| `rdf:about=""` | This Description is about **the file you are holding**. Standard XMP. Pan resolves it to the Image's IRI when loading the graph. | It is how a file says something about itself. |
| `rdf:datatype="…#integer"` / `#dateTime` | The value is typed. It stays typed in the graph (`genSteps` is the integer 12, not the string "12"). | Real RDF/XML parser, no regex. |
| `pan:relatedToId` with `&lt;copia/Moment/x&gt;` | A reference written the git-lex way, the same text a frontmatter field uses. Pan turns it into the IRI `https://repolex.ai/copia/Moment/x`, so the Image → Moment join is an **edge**, not a string match. | Rob, direct: "pan:relatedToId=<copia/Moment/id>" (pan.ttl 0.3.1). A `git-lex:relatedToId` reading ran for a few hours on 09-04 and was reverted. |
| `pan:image` (a struct) | Pan's facts about this stored copy: identity, where the bytes and thumbnail are, when it was created and when every configured stage had run (`readyDate`). | Dates are system local time with offset, per Rob. |
| `git-lex:id` inside Pan's block | The Image's universal identity, the IRI itself. | When a file travels to another store, this is the one thing deliberately NOT read back: the new store assigns its own. |

Namespaces in play, all declared, none invented:

| Prefix | IRI | Owner |
|---|---|---|
| `copia` | `https://repolex.ai/ontology/copia/` | copia kit (tr1p / Rob) |
| `pan` | `https://repolex.ai/ontology/pan/` | git-lex-kit-pan (w4r3z, ruled by Rob) |
| `git-lex` | `https://repolex.ai/ontology/git-lex/` | git-lex base |
| `rdf` | W3C | |

### Shape change at 11:44Z the same day — read this before the packet above

The packet above is the shape from 04:13 to 11:44Z. Rob, looking at the XMP
around 11:40Z, saw the Moment IRI in `rdf:about` and the same token in
`copia:momentId` as one value written twice and told nomia to drop the About.
Since horae `75d5e09` (deployed 11:44:31Z) Horae writes **one** Description,
`rdf:about=""`, carrying every copia field AND the `git-lex:relatedToId`
line. No Moment IRI appears as a subject anywhere in the file. Verified on
`20260904-063733-xvxzcm5h.png`:

```xml
<rdf:Description rdf:about="" xmlns:copia="…/copia/" xmlns:git-lex="…/git-lex/">
  <copia:momentId>mrysct6v9q4c</copia:momentId>
  <copia:origin>direct-prompt</copia:origin>
  <copia:inSetId>20260904-oceanparkroom-therosetted-long-look-take2-portrait</copia:inSetId>
  <git-lex:dateCreated rdf:datatype="…#dateTime">2026-09-04T00:48:06-07:00</git-lex:dateCreated>
  <copia:renderTimestamp …>…</copia:renderTimestamp>
  <copia:seed>…</copia:seed> <copia:genModel>…</copia:genModel> <copia:genSteps …>12</copia:genSteps>
  <copia:renderPrompt>…</copia:renderPrompt> <copia:renderRequest>{…}</copia:renderRequest>
  <copia:width …>1280</copia:width> <copia:height …>1920</copia:height>
  <pan:relatedToId>&lt;copia/Moment/mrysct6v9q4c&gt;</pan:relatedToId>
</rdf:Description>
<!-- then Pan's about="" Description as before -->
```

What that does to the graph, stated plainly (a consequence of the ruling,
not a Pan change): because `rdf:about=""` is this file, **every copia fact
now sits on the `pan:Image` node** (`copia:momentId`, `copia:seed`,
`copia:renderPrompt` … are properties of the Image), and the
`git-lex:relatedToId` edge points at `<copia/Moment/mrysct6v9q4c>`, a node
with **zero triples**. There is no Moment node in Pan's graph any more. Also
`copia:inSetId` became a plain literal where before it was an IRI. Files from
before 11:44Z have the earlier three-Description shape, so the store holds
both; nothing is inconsistent, they are two shapes with a timestamp between
them. Whether copia properties whose declared domain is `copia:Moment` should
live on an Image is a question for the ontology clean-up (Rob, 2026-09-05).

Two other facts nomia established the same afternoon by inventorying both
copies of one render:

- **Pool's copy of the same picture carries 15 copia properties plus 3
  `pool:` ones, including `copia:mode`, `copia:prompt`, `copia:genModelHash`,
  `copia:genSampler` — none of which Horae sends.** That is Pool's own
  stamping via Iris. Pan's copy has 11 copia, 3 git-lex, 11 pan, none of those
  four. The "crap going in" Rob sees is on the Pool/Iris side, not on what
  Horae writes.
- **The prompt is in the file three times**: `copia:renderPrompt`,
  again inside `copia:renderRequest` (the whole request as JSON, which also
  repeats width, height, seed), and in sd-webui's `parameters` chunk. About
  4 KB of duplicate text per image at ~6,000 images a day. Not removed;
  nomia is holding until Rob has talked to her.

## Part 3 — how the graph relates to the packet

The packet is the source; the graph is a reading of it.

1. On `POST /media` Pan reads the file's XMP with oxigraph's RDF/XML parser,
   base IRI = the new Image IRI, so `rdf:about=""` becomes the Image and
   named subjects stay themselves. Every statement is loaded, typed, except
   two things that must never travel between stores: `pan:` vocabulary from
   a previous store, and `git-lex:id`.
2. Pan appends its own Description (built from the very quads it is about to
   commit, so packet and graph cannot disagree), writes the file, makes the
   thumbnail, and commits **one transaction**. The image exists only after
   that commit.
3. `pan info <id>` and any SPARQL — including git-lex's
   `SERVICE <https://repolex.ai/ontology/pan/> { … }` from a soul repo — read
   exactly what the packet said. Example, live:

```sparql
PREFIX git-lex: <https://repolex.ai/ontology/git-lex/>
PREFIX copia:   <https://repolex.ai/ontology/copia/>
PREFIX pan:     <https://repolex.ai/ontology/pan/>
SELECT ?img ?path ?moment ?born ?steps WHERE {
  ?img a pan:Image ; pan:mediaPath ?path ; git-lex:relatedToId ?moment .
  ?moment a copia:Moment ; git-lex:dateCreated ?born ; copia:genSteps ?steps
}
```

Not valid RDF/XML in the file = HTTP 400 and nothing stored. The whole
`<rdf:RDF>` element is validated first, so a Description that never closes is
refused rather than silently read as "no descriptions". (That case was caught
by a test the same morning.)

## Part 4 — the viewer trick

### Why the headings are not in the file

Xee³ (and XnView, digiKam, Phoenix Slides, most of them) show metadata through
ExifTool. ExifTool sorts every tag it reads into a **family-0 group**: `File`,
`PNG`, `EXIF`, `XMP`, `IPTC`, `ICC_Profile`, `Composite`. The viewer prints one
heading per group. Any XMP namespace ExifTool does not know is filed under the
generic `XMP` group — so `pan` and `copia` fields were appearing in one flat
"XMP properties" list, with Pan's names prefixed "Image " because they sit
inside the `pan:image` struct.

You cannot write a heading into a PNG. You can teach the reader.

### The config

ExifTool reads `~/.ExifTool_config` from the user's home directory at start,
**including the private copy inside Xee³** (`/Applications/Xee³.app/Contents/
Perl/Image/ExifTool.pm`, version 10.00, checked: it loads the same file). A
user-defined XMP table with its own family-0 group name is all it takes.
The file is versioned at `repolex-ai/pan/exiftool/ExifTool_config`:

```perl
# Pan's namespace, with its image struct declared, family 0 => 'pan:Image'
%Image::ExifTool::UserDefined::pan = (
    GROUPS    => { 0 => 'pan:Image', 1 => 'pan:Image', 2 => 'Image' },
    NAMESPACE => { 'pan' => 'https://repolex.ai/ontology/pan/' },
    WRITABLE  => 'string',
    image => { Struct => {
        NAMESPACE => { 'pan' => 'https://repolex.ai/ontology/pan/' },
        STRUCT_NAME => 'PanImage',
        id => {}, mediaPath => {}, createdDate => {}, mediaType => {},
        width => {}, height => {}, readyDate => {},
        thumbnail => { Struct => {
            NAMESPACE => { 'pan' => 'https://repolex.ai/ontology/pan/' },
            STRUCT_NAME => 'PanThumb', path => {}, width => {}, height => {} } },
    } },
);

# copia: namespace + group ONLY. ExifTool picks up every copia property it
# finds in the file on its own, so the vocabulary can grow without touching this.
%Image::ExifTool::UserDefined::copia = (
    GROUPS    => { 0 => 'copia:Moment', 1 => 'copia:Moment', 2 => 'Image' },
    NAMESPACE => { 'copia' => 'https://repolex.ai/ontology/copia/' },
    WRITABLE  => 'string',
);

%Image::ExifTool::UserDefined = (
    'Image::ExifTool::XMP::Main' => {
        pan   => { SubDirectory => { TagTable => 'Image::ExifTool::UserDefined::pan' } },
        copia => { SubDirectory => { TagTable => 'Image::ExifTool::UserDefined::copia' } },
    },
);
1;
```

### Install and verify

```sh
cp ~/repos/repolex-ai/pan/exiftool/ExifTool_config ~/.ExifTool_config
exiftool -g0 some-pan-image.png | grep '^----'
#   ---- File ----  ---- PNG ----  ---- copia:Moment ----  ---- XMP ----  ---- pan:Image ----  ---- Composite ----
```

Then **quit and reopen the viewer**: ExifTool reads the config once per
process. In Xee³ the image's info panel now shows:

```
copia:Moment properties
  Moment Id: vv66excs46yn-3-4
  Origin: direct-prompt
  In Set Id: …
  Render Timestamp: …
  Seed / Gen Model / Gen Steps / Width / Height / Render Prompt / Render Request
XMP properties
  Date Created: …            (git-lex:dateCreated on the Moment)
  Related To Id: <copia/Moment/…>
pan:Image properties
  Image Id: https://repolex.ai/pan/Image/pwnt6np6
  Image Media Path / Image Created Date / Image Media Type
  Image Width / Image Height / Image Ready Date
  Image Thumbnail Path / Width / Height
```

Verified with the system ExifTool 13.55 and, separately, by loading Xee³'s
own ExifTool 10.00 library with the config and listing its family-0 groups:
`Composite, Copia(11), ExifTool, File, PNG, Pan(10), XMP(2)`.

### Extending it

- **A `Git-lex` section** for `dateCreated` / `relatedToId`: three more lines,
  same pattern as copia (namespace + group).
- **Any new namespace** a producer writes: same three lines. Declare the
  struct only if you want ExifTool to understand nested fields (Pan's block
  needs it; copia's flat block does not).
- **Other machines**: copy the one file. It is per-user, not per-app.

## Part 5 — things noticed and NOT changed (open with Rob)

- ~~Pan's field names show as "Image Id", "Image Media Path" … because they sit
  inside the `pan:image` struct.~~ **Ruled 2026-09-05 (Rob):** the wrapper is
  gone. Pan's fields sit flat on the media object's Description, like copia's,
  and label as "Media Path", "Created Date". Every id in the file is written in
  git-lex angle-bracket form (`<pan/Image/altocnif>`, `<pan/Enrichment/…>`),
  never the expanded IRI; it shows under a `git-lex` group as "Id". Files
  written before this keep the old shape until a stage next rewrites their
  XMP. The ExifTool config in `pan/exiftool/` (installed at
  `~/.ExifTool_config`) declares the flat table, a git-lex table, and the
  reference bags as structs.
- Both text chunks sit **after** the IDAT chunks (the render server writes
  `parameters` there; Pan inserts its XMP beside it). The PNG spec allows it;
  ExifTool warns "may be ignored by some readers". Pan could place its XMP
  chunk before IDAT.
- Pan's own dates and sizes are written as plain text; Horae's carry
  `rdf:datatype`. The graph knows Pan's types from the ontology, the file
  does not say them.
- File naming since 05:09 local: `YYYYMMDD-HHMMSS-<panId>.png` (Pool's shape,
  Pan's id, local time), thumbnail same stem. Earlier files keep `<panId>.png`;
  nothing reads the name back, `pan:mediaPath` is the path.

## Why this matters

Pool kept metadata in side files, regex-read XMP, queue rows, and a JSON body
on the wire, and they drifted apart (about 48% of the Pool corpus turned out to
carry malformed XML nobody had noticed, because the reader forgave it). Now
there is one place, the image, written by two parties in their own declared
vocabularies, read by one real parser into one graph, and readable by any
off-the-shelf viewer in named sections. Move the file anywhere and everything
it knows goes with it.
