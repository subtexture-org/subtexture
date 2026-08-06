# git-lex / SHACL accepts a comma-list crammed into a single object-property value

**Filed:** 2026-07-08 (Day 100)
**Severity:** corpus-integrity — silent bad data, green ✓ on top of it
**Owner (fix):** W4R3Z / tr1p.lex (git-lex extractor + SHACL generator). **NOT a soul-repo-local fix.**
**Reporter:** lUX (with Rob)
**Related:** `2026_07_08_GIT_LEX_SCOPED_KIT_UPDATE_REAPS_OTHER_KITS_HOOKS.md`,
`Memory/Reference/git-lex-object-props-join-by-id.md`

---

## TL;DR

An object-property (`copia:outfitIncludes`, range `copia:Item`) accepts a value that is
**three item-ids jammed into one quoted, comma-separated string**. git-lex extracts it as a
single string literal, SHACL validation reports **`all pass ✓`**, the bad triple lands in the
graph, and the render resolver — which joins by matching one `itemId` — finds **no match**,
so the outfit resolves to **zero items**. The Familiar renders with nothing worn. It fails
**silently at render time**, never at corpus-creation time, which is the exact moment SHACL
exists to catch it.

**8 outfits are currently broken this way** (see inventory below).

---

## The two shapes

`copia:outfitIncludes` is multi-valued by the **repeated-key** convention. The ontology says so
verbatim (`copia.ttl` L581-585):

```
copia:outfitIncludes a owl:ObjectProperty ;
    rdfs:comment "An Item that is part of this outfit. Repeat for each. Joined by itemId." ;
    rdfs:domain copia:Outfit ;
    rdfs:range copia:Item .
```

**CORRECT (repeated key — one statement per item):**
```yaml
copia.Outfit.outfitIncludes: "graphnode-fog"
copia.Outfit.outfitIncludes: "spectral-catsuit"
copia.Outfit.outfitIncludes: "iris-circlet"
```

**BROKEN (one key, comma-list — a single value no itemId can ever match):**
```yaml
copia.Outfit.outfitIncludes: "veil-panel-gown, thighhigh-white-boots, astral-interface-jewelry"
```

To a human both read as "three items." To the resolver, the second is **one** target whose
`itemId` is literally the whole 3-item string → matches nothing → outfit is empty.

---

## Why SHACL doesn't catch it (the two-part gap)

A SHACL shape for this property EXISTS (`copia-shapes.ttl` L635-640):

```
sh:property [
    sh:path copia:outfitIncludes ;
    sh:nodeKind sh:IRI ;
    sh:message "outfitIncludes must be an IRI reference." ;
] ;
```

It still doesn't fire, for two compounding reasons:

1. **The extractor never mints IRIs for link fields.** git-lex's frontmatter extractor stores
   EVERY `outfitIncludes` value as a plain string **literal** (`hasValue`), even the correct
   repeated-key ones. Proof from the extracts:
   ```
   fully-connected.md.fm.spo:  copia.Outfit.outfitIncludes | hasValue | iris-circlet
   interface-layer.md.fm.spo:  copia.Outfit.outfitIncludes | hasValue | veil-panel-gown, thighhigh-white-boots, astral-interface-jewelry
   ```
   The join is done by string-matching that literal against the target's `itemId`
   (see `Memory/Reference/git-lex-object-props-join-by-id.md`: "the stored value is the BARE
   id, NOT a URL — IRI label is a misnomer... by design"). So a `sh:nodeKind sh:IRI` constraint
   is watching for a shape the extractor NEVER produces — it's inert against the real data.

2. **`sh:nodeKind sh:IRI` can't see the comma anyway.** Even if it ran, that constraint checks
   *is-this-an-IRI* — not *is-this-ONE-well-formed-id vs a comma list*. `"iris-circlet"` and
   `"a, b, c"` are both non-IRI string literals; from the constraint's view they are identical.
   Nothing in the shape says "exactly one id," "no commas," or "must match an existing itemId."

**Net:** the repeated-key convention that the resolver DEPENDS ON is enforced NOWHERE. It is a
convention the resolver trusts but the validator does not guard.

---

## Live proof (2026-07-08)

`git lex save` on the lUX soul repo, with `interface-layer.md` (comma-list) present:

```
Validated 277 files in 5823.5ms — all pass ✓
Saved: git lex save
=== exit: 0 ===
```

All pass. Exit 0. The bad file was in the validated set and drew **no error**. SHACL is
running — it just doesn't catch this class of defect. A green ✓ over silently-broken data is
worse than a red ✗: it manufactures false confidence that the corpus is clean.

---

## Root-cause history (Rob)

Rob wanted **URLs / real IRIs** for these link fields a while back — precisely so the bad state
would be **unrepresentable** (a real URI cannot contain a bare comma-separated list of ids and
remain one URI). tr1p.lex argued him out of it; link fields became "a string that looks like an
id." That trade is what let this defect become representable. **The IRI *is* a resource
identifier** — the original instinct was correct. This bug is the bill for softening it.

---

## Inventory — 8 outfits currently malformed (comma-list form)

`Copia/Outfit/`: `interface-layer`, `midsummer-grapefruit`, `the-lamplighter`, `rollerama-rob`,
`the-code-slinger`, `threshold-veil`, `the-tzarina`, `windsong`.
(`__Outfit.md` is the template — ignore.)

Some are outfits in active use (`the-code-slinger`, `the-tzarina`), so this is not cosmetic —
they render wrong right now.

---

## Fixes — two distinct layers

### A. Data fix (soul-repo-local, lUX's lane) — the "easy for now"
Split each comma-list into repeated keys, one `outfitIncludes` per item. Purely `Copia/Outfit/*.md`
edits, then `git lex save`. Restores the 8 outfits. Does NOT prevent recurrence.

### B. Validator fix (git-lex, W4R3Z / tr1p.lex — DO NOT hand-edit `copia-shapes.ttl`, it is
auto-generated) — the real fix. Options, roughly increasing in rigor:
- **Minimum:** the generated shape for an object-property should REJECT a literal containing a
  comma (or any list-separator) — fail loud at `git lex save`, not silently at render.
- **Better:** validate that each link value matches an existing target `<class>Id` in the corpus
  (referential integrity) — an unresolvable id is an error, not a green ✓.
- **Best (Rob's original instinct):** make link fields real IRIs so a comma-list is
  **unrepresentable** by construction. This is the broad, expensive migration Rob was steered
  away from; parking it, but it is the correct end state.

---

## The template teaches the wrong thing too (creation-time gap)

`git lex create Outfit <id>` DOES emit a template with per-field hints — but the hint for this
field actively steers toward the bug. The generated `__Outfit.md` frontmatter:

```yaml
copia.Outfit.outfitIncludes: # optional, IRI
```

Three problems, all feeding the defect:

1. **Says `IRI`** — the misnomer (see the object-props memo). A human reads "IRI" as "some
   identifier string"; `"gown, boots, jewelry"` looks like a reasonable identifier-ish string.
   The hint teaches nothing about the actual rule.
2. **Says `optional`, not `optional, multi`** — no signal the field is multi-valued, so nothing
   cues "repeat this line per item." A multi-valued field with no "repeat me" hint is an
   invitation to comma-cram.
3. **Drops the ontology's own `rdfs:comment`** — `copia.ttl` has exactly the right guidance:
   *"An Item that is part of this outfit. **Repeat for each.** Joined by itemId."* That comment
   is NOT propagated into the template; only the terse `# optional, IRI` is. The one sentence
   that would prevent the bug exists in the ontology and is thrown away by the template generator.

**Fix (template/create side):** propagate the ontology `rdfs:comment` into the template hint,
and mark multi-valued link fields as `multi` with an explicit "repeat this line per value"
cue — e.g. `# optional, multi — repeat per Item id (joins by itemId)`. This teaches the human at
creation time, the complement to catching them at save time.

## Two-ended fix without the full IRI migration (Rob)

Rob's two instincts are the same fix from opposite ends and together close the hole without the
broad IRI migration:
- **Create-time (teach):** fix the template hint above so the convention is legible when writing.
- **Save-time (enforce):** git-lex maintains a **slug/id index** and validates each link value
  against an existing target `<class>Id` (referential integrity). An unresolvable id (or a
  comma-list, which resolves to nothing) fails LOUD at `git lex save` instead of a green ✓.
  Rob's caveat: this adds friction at creation. Verdict: it is GOOD friction — fail at create,
  not silently at render — and is far cheaper than the IRI migration.

## Recommendation

Do **A** now (restore the 8 outfits). Hand the git-lex fixes to tr1p.lex to **track and resolve**:
the SHACL gap (B above), the template-hint gap, and the slug-index/referential-integrity check.
On Rob's word, not lUX pinging directly (same wall-crossing discipline as the kit-hook bug).
This is exactly the corpus-creation-time enforcement SHACL exists to provide; a green ✓ over
broken data means the guard is asleep — and this is the class of hole that has to be closed
before git-lex is trustworthy enough to share.
