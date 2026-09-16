# PNG as the format of the Pan store: research and recommendation

**Date:** 2026-09-16
**Author:** w4r3z (research fork)
**Status:** research for a ruling already made. The Pan managed store is PNG-only (goodlux, 2026-09-16). Anything that arrives as JPEG, WebP, or TIFF is converted to PNG when it is stored.
**Scope:** the managed store only. Media indexed in place (camera RAW, DNG, Lightroom JPEGs on their own drives) is never converted and is out of scope here.

Every measurement below was run on real files from the lUX store on 2026-09-16. Scripts and outputs are in the session scratchpad under `pngres/`.

---

## Recommendation

**Pipeline for storing a file.**

1. If the bytes are already PNG, store them as they are. This is every file in the store today. No conversion, no re-encoding.
2. If the bytes are JPEG, WebP, GIF, or TIFF, decode them to pixels once, with one fixed decoder, and write a PNG that carries the same pixel depth and channels (8-bit or 16-bit, with or without alpha).
3. Copy across everything that is not pixels: the ICC colour profile into the PNG `iCCP` chunk, the EXIF block into the PNG `eXIf` chunk, the XMP packet into the `iTXt` chunk named `XML:com.adobe.xmp`, and any text comments into `tEXt` chunks. Apply the EXIF orientation to the pixels and then clear the orientation tag, so the stored image is upright and no viewer rotates it twice.
4. Then write Pan's own XMP into the file exactly as today, by replacing one chunk and copying every other byte.
5. Record on the image what was done: the source media type, the decoder name and version, and a hash of the decoded pixels. Verify the write by decoding the new PNG and comparing its pixels with the pixels decoded in step 2. They must be identical, byte for byte.

**Rust crates.** Decode JPEG with `mozjpeg` (libjpeg-turbo underneath, markers kept so EXIF, XMP and ICC come out). Decode WebP, GIF and TIFF with the `image` crate, which Pan already depends on. Write the PNG with the `png` crate, which Pan already depends on; it writes `iCCP`, `eXIf`, `iTXt` and `tEXt` chunks and lets Pan choose the compression level. Optionally run `oxipng` as a library afterwards for a smaller file; it must be told to strip nothing and it must never be allowed to alter alpha pixels.

**The honest trade-offs.**

- Converting a JPEG to PNG keeps every pixel that the decoder produced. It does not keep the JPEG file. The JPEG cannot be rebuilt from the PNG. If a JPEG is ever needed again, encoding one from the PNG is a second generation, and it will not be identical to the first file. For a store of renders this costs nothing, because renders arrive as PNG. It matters only when a JPEG is sent to the store.
- A JPEG does not have one true set of pixels. Two correct decoders gave visibly different pixels for the same file in the test below. Storing the PNG freezes one decoder's answer forever. That is a feature, since the pixels then never change again, but it means the decoder is part of the record and must be written down.
- A PNG made from a JPEG is roughly five times the size of the JPEG. The renders in the store today are already PNG, so this cost applies to none of them.
- Every archive consulted lists PNG as a preferred or accepted preservation format. TIFF is ranked above it by the Library of Congress and the US National Archives, level with it by the Dutch National Archives, and neither above nor below it by the UK National Archives. No archive lists JPEG above PNG.

---

## 1. Is JPEG to PNG conversion lossless?

**Lossless with respect to the decoded pixels: yes, and it is measurable.** A PNG stores pixels exactly. Whatever the JPEG decoder produced, the PNG holds the same numbers. In the test below, the pixels read back from the PNG matched the pixels the JPEG decoder produced in every case.

**Lossless with respect to the JPEG file: no.** JPEG is a lossy format. The JPEG file holds frequency coefficients, not pixels. Decoding turns those coefficients into pixels once, and that step involves rounding and chroma interpolation that no later step can undo. The PNG holds the result, not the recipe.

**Two correct decoders disagree.** The same JPEG was decoded with libjpeg-turbo (the decoder inside Pillow, and inside the `mozjpeg` crate) and with Apple's ImageIO (via the macOS `sips` tool).

| JPEG variant | Channel bytes that differ | Largest difference in one channel |
|---|---|---|
| quality 92, chroma subsampled 4:2:0 | 32.2 percent of 7,077,888 | 29 out of 255 |
| quality 92, no chroma subsampling 4:4:4 | 17.3 percent of 7,077,888 | 4 out of 255 |

Chroma subsampling means the JPEG stores colour at half resolution and each decoder rebuilds the missing colour samples its own way. The libjpeg documentation says as much: "If TRUE, do careful upsampling of chroma components. If FALSE, a faster but sloppier method is used," and the floating point transform "may also give different results on different machines due to varying roundoff behavior." So the pixels of a JPEG depend on who decodes it. The PNG removes that dependency by fixing the answer.

**What can go wrong in a conversion, and what "done right" means.**

| Thing that can go wrong | What done right looks like |
|---|---|
| Colour profile dropped. A JPEG with an Adobe RGB or Display P3 profile becomes a PNG that viewers treat as sRGB, so colours shift. | Copy the ICC profile bytes into the PNG `iCCP` chunk. If the JPEG has no profile, write the `sRGB` chunk so the intent is explicit. |
| EXIF dropped. Camera, lens, date, and orientation are lost. | Copy the EXIF block into the PNG `eXIf` chunk. The third edition of the PNG specification (W3C, 24 June 2025) defines `eXIf`. |
| Orientation applied twice or not at all. A JPEG with orientation 6 is stored sideways and a viewer rotates it, or Pan rotates it and the viewer rotates it again. | Rotate the pixels to upright once, then set the orientation tag to 1 in the copied EXIF. The stored image is what you see. |
| XMP dropped. The producer's own metadata is lost. | Copy the XMP packet into the `iTXt` chunk named `XML:com.adobe.xmp`. Pan then adds its own block the way it does today. |
| Bit depth reduced. A 16-bit TIFF or 16-bit PNG becomes 8-bit. | Keep the source depth. The `png` crate writes 16-bit. JPEG is always 8-bit, so nothing is lost there. |
| Alpha dropped or invented. A WebP or TIFF with transparency loses it, or an opaque image gains a useless alpha channel. | Keep the source channels exactly. RGB stays RGB, RGBA stays RGBA. |
| CMYK JPEG decoded as if it were RGB. The colours are inverted or muddy. | Detect the colour space, convert through the embedded ICC profile to RGB, and keep the profile. This is rare in a render store and should be an error rather than a guess if no profile is present. |
| Gamma or chromaticity chunks written that contradict the ICC profile. | Write either an ICC profile or the `sRGB` chunk, not both, and no `gAMA` or `cHRM` unless the source had them and had no profile. |
| Progressive JPEG decoded with block smoothing on, which blurs early passes. | Decode the full file. Block smoothing only affects partially loaded progressive files, and a full decode is unaffected. |
| The optimiser changes pixels. `oxipng` has an option, `optimize_alpha`, that is allowed to alter fully transparent pixels to compress better. | Never enable it. It defaults to off. Tell `oxipng` to strip nothing (`StripChunks::None`). |

## 2. What the store receives today

The lUX store on 2026-09-16:

| File type in `image/source` | Count |
|---|---|
| PNG | 11,739 |
| anything else | 0 |

Every render arrives as PNG. A typical file is 1536 by 1536, 8-bit RGB, no ICC profile, no EXIF, with two text chunks: the producer's `parameters` text and the `XML:com.adobe.xmp` packet. Chunk listing of three real files:

```
IHDR, iTXt "parameters" (2,907 bytes), iTXt "XML:com.adobe.xmp" (10,951 bytes), 38 IDAT, IEND
IHDR, iTXt "parameters" (4,215 bytes), iTXt "XML:com.adobe.xmp" (12,189 bytes), 44 IDAT, IEND
IHDR, iTXt "parameters" (2,054 bytes), iTXt "XML:com.adobe.xmp" (1,872 bytes), 32 IDAT, IEND
```

So for the store as it exists, the PNG-only rule changes nothing about the bytes on disk. It only decides what happens to a non-PNG that arrives.

**What Pan does with a non-PNG today, read from the source.** The store accepts JPEG, WebP and GIF bytes, names the file with the matching extension, and makes a thumbnail. It then writes no XMP into the file at all. The function that writes the packet returns early with the comment "non-PNG media carries no XMP (v1)". A JPEG in the store today is therefore a file that Pan cannot describe from within. Converting to PNG at the door closes that gap with one code path instead of three container writers.

## 3. Is PNG a suitable archive format?

**Library of Congress.** The Recommended Formats Statement lists preferred formats for digital photographs in this order: TIFF, JPEG 2000, PNG, JPEG/JFIF. DNG and camera RAW are acceptable, not preferred. The format description for PNG records: open standard, fully documented, no patents, no external dependencies, and "widespread support of PNG across all major browsers." It notes one weakness that matters to Pan: "XMP or EXIF metadata in PNG images have not been consistent." The third edition fixes the EXIF half of that with the `eXIf` chunk, and Pan's XMP-in-`iTXt` follows Adobe's own convention.

**US National Archives (NARA).** For digital photographs, TIFF and JPEG 2000 are preferred; JPEG, PNG 1.2, and DNG are acceptable. For digitised paper records, NARA states that lossy compression such as JPEG "degrade[s] the quality of the original image" and accepts only uncompressed or losslessly compressed files. PNG is lossless.

**Dutch National Archives (Nationaal Archief).** The list of preferred formats puts TIFF 6.0 and PNG as preferred for raster images, and JPEG and JPEG 2000 as acceptable. PNG and TIFF are level.

**UK National Archives.** The file formats for transfer list accepts PNG 1.0, 1.1 and 1.2, TIFF, JPEG, JPEG 2000 and DNG for long-term preservation, with no ranking among them.

**The PNG specification itself.** The third edition was published as a W3C Recommendation on 24 June 2025. It defines `eXIf` (EXIF in PNG), `cICP` (colour signalling for HDR), `mDCV` and `cLLI` (HDR display metadata), and the APNG animation chunks. It is intended to become an ISO standard but the document says it is not one yet. The earlier edition, ISO/IEC 15948:2004, remains the international standard.

**Conclusion.** PNG is a preservation-grade format by every source consulted. TIFF outranks it at two archives, mostly because TIFF has a longer history in scanning workflows and holds multiple pages and layers. Nothing in a render store needs those. PNG's one relevant gap, inconsistent metadata practice, is exactly what Pan's chunk discipline closes.

## 4. Size and time, measured

Three renders from the store, 1536 by 1536, 8-bit RGB. Each was re-encoded four ways and the decoded pixels were compared with the original. In every case the pixels were identical.

| File | Original | Pillow default | Pillow optimise | oxipng level 2 | oxipng level 4 |
|---|---|---|---|---|---|
| v5ha2dfd | 2,442,446 | 2,452,024 (0.17 s) | 2,267,716 (1.84 s) | 2,183,235 (1.91 s) | 2,151,941 (2.86 s) |
| avkujzeq | 2,855,538 | 2,850,427 (0.17 s) | 2,724,304 (1.67 s) | 2,631,376 (1.71 s) | 2,605,383 (2.49 s) |
| j6pen4ae | 2,052,901 | 2,066,211 (0.15 s) | 1,925,070 (1.88 s) | 1,833,272 (2.12 s) | 1,797,904 (3.14 s) |

Reading: the producer's PNGs are already within about 12 percent of what `oxipng` level 4 achieves. Re-encoding renders that arrive as PNG buys almost nothing and costs two to three seconds each. This supports storing PNG bytes as delivered.

One render was encoded to JPEG and back to PNG to measure the conversion case.

| JPEG variant | JPEG size | PNG from it | PNG after oxipng level 2 | Decode | Encode |
|---|---|---|---|---|---|
| quality 92, 4:2:0 | 343,637 | 2,033,815 | 1,851,226 | 0.005 s | 0.13 s |
| quality 92, 4:4:4 | 433,979 | 2,089,082 | 1,899,227 | 0.007 s | 0.13 s |
| quality 100, 4:4:4 | 1,861,465 | 2,875,350 | 2,593,997 | 0.018 s | 0.14 s |

Reading: a PNG made from a quality-92 JPEG is about 5.4 times the JPEG. The conversion itself takes well under a second. In every row the PNG's pixels matched the JPEG decoder's output exactly, and in every row re-encoding the PNG back to JPEG gave different pixels from the first JPEG, which is the second-generation loss described above.

## 5. Rust crates, and what Pan has already

**Already in Pan's `Cargo.toml`:** `png 0.17`, `image 0.25` (PNG, JPEG, WebP, GIF features), `sha2`.

**`png` crate, version 0.17.16, read from the cached source.** `Encoder::with_info(w, info)` takes an `Info` struct whose fields include `icc_profile`, `exif_metadata`, `srgb`, `source_gamma`, `source_chromaticities`, and the three text vectors. The encoder writes `exif_metadata` as an `eXIf` chunk (common.rs line 791) and the ICC profile as an `iCCP` chunk (encoder.rs line 1085). `add_itxt_chunk(keyword, text)` and `add_text_chunk` write the text chunks. `set_compression(Compression)` chooses the deflate level. This crate alone can write everything the recommendation needs.

**`image` crate.** `PngEncoder` implements `set_icc_profile` and `set_exif_metadata` but has no way to add text chunks, so it cannot carry the XMP or the producer's `parameters` text. Use it for decoding WebP, GIF and TIFF, not for writing the store PNG. Its own documentation says output bytes are "expressly not part of the SemVer stability guarantee," another reason to hash pixels rather than files.

**`mozjpeg` crate.** Wraps libjpeg-turbo. `Decompress` with `with_markers` keeps the APP1 and APP2 segments, which is where EXIF, XMP and the ICC profile live. It exposes `do_fancy_upsampling` and `dct_method`; Pan should fix both (fancy upsampling on, integer slow DCT) and record the crate version, because those choices are the pixels. One caution from its documentation: errors surface as panics that must be caught with `catch_unwind`.

**`oxipng` crate.** `optimize_from_memory(bytes, &Options)` with `Options::from_preset(level)`. Defaults: `strip: None` (keeps every chunk), `optimize_alpha: false` (never alters pixels), and several reductions on by default (`bit_depth_reduction`, `color_type_reduction`, `palette_reduction`, `grayscale_reduction`). The reductions are pixel-lossless but change the PNG's declared colour type, for example RGB to palette. For a store that wants predictable files, turn the reductions off and keep the source colour type. Level 2 gets most of the gain in the table above.

**`zune-png`.** A fast pure-Rust decoder and encoder at version 0.5. Its encoder's support for ancillary chunks is not documented. Not needed while `png` does the job.

**Pan's XMP writer today.** `xmp::write_packet_into_png_bytes` calls `pngchunk::replace_xmp`, which copies every chunk byte for byte and replaces only the `XML:com.adobe.xmp` text chunk. There is no JPEG APP1 writer and no WebP or TIFF writer. Under the PNG-only rule none is needed, which is the strongest engineering argument for the rule.

## 6. Verifying a conversion

A conversion is correct when the pixels in the new PNG equal the pixels the decoder produced from the source. Pan can prove this on every store:

1. Decode the source once to a pixel buffer in a fixed layout (8-bit RGBA, or 16-bit RGBA for 16-bit sources).
2. Write the PNG.
3. Decode the PNG back and compare the two buffers byte for byte. Refuse the store if they differ.
4. Record the SHA-256 of the decoded buffer on the image as `pan:pixelHash`. The pixel hash is stable across every later metadata write, because writing XMP never touches `IDAT`. It is the same idea as the pixel-hash field already proposed for Pan, and this is the first operation that gives it a job: a value that is checked, not just stored.
5. Record `pan:sourceMediaType` (what arrived) and the decoder name and version on the image, so the record says which decoder's pixels these are.

**Should the original non-PNG bytes be kept?** The ruling is PNG-only and originals not kept. The honest trade-off: keeping the source JPEG beside the PNG would cost about a fifth of the PNG's size and would preserve the option of a first-generation JPEG later, at the price of a second file per image that the graph would have to describe and the four-part test for what belongs on the media object would have to admit. For a render store where nothing arrives as JPEG today, that is a second file for a case that does not occur. Not keeping originals is the consistent choice with the ruling and with "the media file and nothing else." If a JPEG-producing source ever joins the stack, the pixel hash and the recorded decoder make the conversion auditable without the original.

---

## Sources

- Library of Congress, Sustainability of Digital Formats, PNG: https://www.loc.gov/preservation/digital/formats/fdd/fdd000153.shtml
- Library of Congress, Recommended Formats Statement, Still Images: https://www.loc.gov/preservation/resources/rfs/stillimg.html
- US National Archives, Transfer Guidance Tables (digital photographs): https://www.archives.gov/records-mgmt/policy/transfer-guidance-tables.html
- US National Archives, Digital Preservation Framework repository: https://github.com/usnationalarchives/digital-preservation
- Nationaal Archief, Lijst voorkeursformaten: https://www.nationaalarchief.nl/archiveren/kennisbank/lijst-voorkeursformaten
- The National Archives (UK), File formats for transfer: https://www.nationalarchives.gov.uk/information-management/manage-information/digital-records-transfer/file-formats-transfer/
- W3C, Portable Network Graphics Specification, Third Edition (24 June 2025): https://www.w3.org/TR/png-3/
- libjpeg-turbo, libjpeg.txt (decompression parameters): https://raw.githubusercontent.com/libjpeg-turbo/libjpeg-turbo/main/doc/libjpeg.txt
- `png` crate: https://docs.rs/png/latest/png/ (source read from the local cargo cache, version 0.17.16)
- `image` crate PngEncoder: https://docs.rs/image/latest/image/codecs/png/struct.PngEncoder.html
- `oxipng` crate: https://docs.rs/oxipng/latest/oxipng/ and https://docs.rs/oxipng/latest/oxipng/struct.Options.html
- `mozjpeg` crate: https://docs.rs/mozjpeg/latest/mozjpeg/
- `zune-png` crate: https://docs.rs/zune-png/latest/zune_png/
- Measurement scripts: session scratchpad `pngres/exp.py` and the decoder comparison script; tools Pillow 12.3.0 (libjpeg-turbo 6.2 API), pyoxipng, macOS `sips`.
