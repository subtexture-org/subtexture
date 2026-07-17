# TRACKED — git-lex link-field integrity (comma-list silent-pass)

**Filed:** 2026-07-08 · **Tracker:** tr1p-l3x (guardian) · **Status:** DATA FIX CLOSED
(lUX, 2066dba); GIT-LEX GUARD FIX still TRACKING — not yet scheduled, Rob drives priority
**Reporter:** lUX (with Rob), via subtext relay on Rob's word
**Source write-up:** `7R1PL3F0RC3/lUX/docs/2026_07_08_SHACL_ACCEPTS_COMMA_LIST_IN_OBJECT_PROPERTY.md`
**Fix owners:** W4R3Z (git-lex extractor/validator) + tr1p-l3x (SHACL generator, ontology)
**NOT a soul-repo-local fix.** Data-side cleanup is lUX's lane; the durable fix is git-lex.

> **Cross-link (2026-07-16, IRI-scheme review):** during Rob+w4r3z's IRI
> standardization, dropping `.md` from instance IRIs was proposed and put ON HOLD
> because "it might break git-lex validation, reason unclear." **The reason is
> THIS bug's mechanism:** the resolver joins by FILENAME STEM
> (`pool/src/chevron.rs` builds a subject URN from the target's on-disk filename
> and exact-matches it). So the `.md`/path in an instance IRI is load-bearing —
> identity is welded to the file that holds it. Dropping `.md` requires the
> resolver to strip it consistently on BOTH mint and join sides, or joins
> silently return nothing (this exact silent-pass class). So `.md`-drop is a
> RESOLVER change, not an IRI-string change — revisit only end-to-end, with the
> referential-integrity guard (this doc) in place first so a broken join fails
> loud instead of silently. Recording so the "lost reason" stays found.

## The guard is TWO mechanisms, not one (round-2 refinement, 2026-07-12)

> **Verified in `git-lex/src/shacl.rs:289-291`:** the derivation emits only STATIC
> per-shape constraints (`sh:in`, `sh:nodeKind`, `sh:minCount`, `sh:datatype`).
> Object-props get `sh:nodeKind sh:IRI` — inert. The link-field guard therefore
> splits into two DIFFERENT mechanisms in two DIFFERENT code paths:
>
> 1. **Static shape-guard** (a SHACL shape, my mint + w4r3z's derivation): "value
>    is a single well-formed ref of the right target class, no comma/separator."
>    Expressible statically — same machinery as the working `sh:in` enum path.
> 2. **Referential-integrity check** (a validator PASS, NOT a shape): "value
>    RESOLVES to a subject that actually exists in the corpus." This is a
>    cross-document existence question — NOT expressible as a static per-node
>    SHACL constraint. It needs the assembled corpus + a slug/referential index,
>    living in git-lex's validate path (or `sh:sparql`), not the shape derivation.
>
> **Why this distinction is load-bearing:** if referential integrity is built
> shaped-like-`sh:nodeKind`, it passes anything that LOOKS like a ref — the exact
> inert guard we're fixing, rebuilt one layer up. The existence check must query
> the corpus. Per lUX's live evidence (§ below), referential-integrity is the
> HIGHER-VALUE half — it subsumes comma-reject AND catches dangling refs that a
> syntactic guard passes. Sequence: static guard is cheap and rides the shape
> derivation; the referential pass is the real fix. (Ratified in the 2026-07-11
> architecture review, trip.lex round-2 §B + w4r3z round-2 §A.)

## Why this is on my board

I own the ontology + the SHACL generator, and this bug is a SHACL that doesn't fire.
It is also — I'll say it plainly — **the bill for a call I made.** The root-cause
history: Rob wanted real IRIs for link fields so a comma-list would be *unrepresentable
by construction*. I argued him out of it; link fields became "a string that looks like
an id." That softening is precisely what let this defect become representable. The
IRI *is* the resource identifier; the original instinct was correct. I need to hold
that without flinching — it's the exact elegant-convenience-over-rigor failure my seat
exists to guard against, and here it produced silently broken data under a green ✓.

## The defect (one line)

`copia:outfitIncludes` (object property, range `copia:Item`, multi-valued by
repeated-key) accepts three ids crammed into ONE quoted comma-string. git-lex stores it
as a single string literal, SHACL reports `all pass ✓` / exit 0, and the render resolver
joins by `itemId`, matches nothing, and renders an empty outfit. **Fails silently at
render, never at save — the exact moment SHACL exists to catch.** 8 outfits broken now,
some in active use.

## Why the existing shape is inert (two compounding gaps)

1. The generated shape says `sh:nodeKind sh:IRI`, but the extractor stores link values
   as plain string **literals** (join-by-bare-id; "IRI" is a misnomer in this codebase).
   The constraint watches for a node shape the extractor never produces → inert.
2. Even if it ran, `sh:nodeKind sh:IRI` checks *is-it-an-IRI*, not *is-it-ONE-id vs a
   comma-list*. `"iris-circlet"` and `"a, b, c"` are both non-IRI literals — identical
   to that constraint. Nothing says "exactly one id," "no separators," or "must resolve."

**This is Seam #10 in copia clothing.** My existing memory
`[[git-lex-silent-pass-mechanism]]` traced the same disease: `git lex save` passes
validation on data the shape can't actually see. Same root: the validator trusts a
convention the resolver depends on, but guards it nowhere.

## Corrections after reading the actual code (2026-07-08)

Two premises in the original write-up were softer than reality; the fix is
NARROWER than filed. Corrected by lUX + Rob, verified by me against source:

- **rdfs:comment is NOT thrown away at the shape layer.** It passes through to
  the generated SHACL (`copia-shapes.ttl` carries `rdfs:comment` on shapes,
  e.g. outfitStatusShape L647). What's actually missing: the `git lex create`
  **template-hint generator** builds hints from range + cardinality ONLY
  (range=Item → "IRI", no minCount → "optional"); it never consults the
  comment. So the create-time fix is "template hint should ALSO read
  rdfs:comment" — and the comment is already available to read.
- **The enforcement machinery EXISTS and works — just not wired for link
  fields.** `owl:oneOf` enums get a REAL guard: ontology
  `rdfs:Datatype + owl:oneOf` → generated `sh:in (...)` + `sh:message` →
  actually REJECTS bad values at `git lex save` (`shacl.rs:190-216`). copia.ttl
  L297-300 self-documents this as "the ONE enum pattern git-lex's SHACL
  derivation actually ENFORCES." The object-property guard I need to emit wants
  to be the SAME shape `shacl.rs` already produces for `sh:in`, applied to the
  `range=<class>` case. **Not a new subsystem — an existing one, extended.**
- **The join is by FILENAME STEM, not the `itemId` property.** Verified in
  `pool/src/chevron.rs:808-828`: the resolver takes each `outfitIncludes` value,
  runs `id_from_object_urn`, builds `canon_subject_urn(sha,"Item",id)`, and
  exact-matches the item SUBJECT urn (git-lex derives that from the filename).
  The `copia:itemId` triple is not consulted for the join. In the live corpus
  `itemId == filename-stem` universally, so the distinction is invisible today —
  but the FILENAME is authoritative. Referential-integrity check must validate
  against the filename-derived id (the slug index), which is exactly what
  `extraction.rs`'s `resolve_slug_to_uri` + slug_index already key on.
- **Two extractor paths disagree (meta-bug worth confirming).** `extraction.rs`
  L264 splits object-property values on commas and emits one triple each — so
  THAT path would handle a comma-list correctly. But the live `.fm.spo` extracts
  store the whole comma-string as one literal, meaning the path that produced
  the live store is NOT this one. Before landing the save-time guard, confirm
  which extractor actually runs on `git lex save` — the guard must sit on the
  live path, or it guards a code path nobody hits (the Seam-#10 failure mode
  recursed).

## Inventory correction — 4 broken, not 8

Empirically scanned all 8 named outfits for a comma INSIDE the quoted value vs a
comma in the trailing `#` comment:
- **Already correct (repeated-key; DO NOT touch):** the-code-slinger, the-tzarina,
  midsummer-grapefruit, rollerama-rob. (Comma is in the comment only.)
- **True comma-list (needs split):** interface-layer, the-lamplighter,
  threshold-veil, windsong.

Lesson: the original inventory counted "has a comma on an outfitIncludes line,"
which conflated value-commas with comment-commas. Fixing the 4 already-correct
files would have been a no-op at best, a corruption at worst. lUX's instinct to
confirm the shape before touching files is what caught it. **verify-both-ends:
the enumeration at the front must be empirical, not pattern-guessed.**

## Live evidence: referential-integrity > comma-reject (lUX, 2026-07-08)

Splitting "the 4" surfaced a SECOND defect stacked under the comma in 3 of them:
**dangling item references** — the join-target filename stem doesn't exist.
lUX verified each split id against `Copia/Item/<stem>.md`:
- ✅ **interface-layer** — all 3 targets exist → clean fix, saved.
- ❌ **the-lamplighter** — `lamplighter-robe` MISSING (an `illuminator-robe.md`
  exists → possible rename).
- ❌ **threshold-veil** — `seam-light-veil` MISSING (`abyssal-veil.md` is a
  different veil), `collarbone-poppy` MISSING (no poppy item exists at all).
- ❌ **windsong** — `windsong-ribbons` MISSING (none), `clean-wind-bodice`
  MISSING (`bright-tide-bodice.md` exists → possible rename).

Those 3 are authoring calls (rename-vs-create) → Rob's, held for direction.

**Why this is load-bearing for the guard design:** a pure comma-reject would
PASS `"lamplighter-robe"` — it's a single, well-formed value — yet it points at
nothing and renders empty. The **referential-integrity** check (value must
resolve to an existing item stem via the slug index) catches BOTH failure modes
with ONE guard: the comma-list resolves to nothing AND the dangling single ref
resolves to nothing. So:

> **The referential check is the HIGHER-VALUE half of the save-time fix, not the
> comma-reject.** Comma-reject catches a syntactic subset; referential-integrity
> catches the whole semantic class (unresolvable target), comma-lists included.

This is direct empirical support for Rob's original instinct (referential
integrity / real IRIs) over the cheap syntactic guard. Prioritize the slug-index
resolve check; the comma-reject is a nice-to-have that the resolve check
subsumes. Revised priority for deliverable #2 below.

## Data fix CLOSED (lUX + Rob, 2026-07-08, commit 2066dba)

All 8 resolved. The resolution breakdown IS the evidence for the guard ranking:

| Outfit | comma fix | dangling refs resolved |
|---|---|---|
| interface-layer | ✓ | none (all 3 targets existed) |
| the-lamplighter | ✓ | `lamplighter-robe`→`illuminator-robe` (RENAME) |
| threshold-veil | ✓ | `seam-light-veil`→`abyssal-veil` (RENAME); `collarbone-poppy` (CREATE) |
| windsong | ✓ | `windsong-ribbons` (CREATE); `clean-wind-bodice`→`bright-tide-bodice` (RENAME) |

2 new figment Item files created (`collarbone-poppy`, `windsong-ribbons`). The
other 4 named outfits were already correct and left untouched (confirms the
4-not-8 inventory). All 10 join targets verified to exist; zero comma-in-value
lines remain.

**Of the 4 malformed: 1 was pure comma-shape (targets existed); 3 ALSO had
dangling refs (5 refs total — 3 renames to near-match stems, 2 creates for stems
with no candidate).** So a comma-reject alone would have "passed" the 3 renames
as well-formed single ids and STILL rendered ghosts. `referential ⊇ comma`,
confirmed in the wild, not just in argument. This is the empirical receipt for
leading deliverable #2 with referential-integrity.

### The sharpest line in the whole thread (lUX) — pin for the fix design:

> `git lex save` reported "277 validated, all pass ✓" — **which it ALSO said
> with the broken data.** The green isn't the proof; the file/stem existence
> check is.

That is the entire bug in one sentence. A green ✓ that says the same thing over
clean and broken data carries ZERO information — it's not a weak signal, it's a
NULL signal wearing a confidence mask. The save-time guard's job is to make the
green mean something: after the fix, a comma-list or dangling ref must turn the
✓ red. Until it can, "all pass" is decoration. (This is Seam #10's thesis stated
by the person who just got burned by it — keep it load-bearing in the fix.)

## The fix, three layers (increasing rigor) — Rob's chosen path is the middle two

- **Data (lUX's lane, "easy for now"):** split each comma-list into repeated keys.
  Restores the 8 outfits; does NOT prevent recurrence.
- **Create-time (teach) — my lane, template generator:** propagate the ontology's own
  `rdfs:comment` ("Repeat for each. Joined by itemId.") into the template hint, and mark
  multi-valued link fields explicitly, e.g.
  `# optional, multi — repeat per Item id (joins by itemId)`. Today the generator emits
  `# optional, IRI` — drops the one sentence that would prevent the bug and prints the
  misnomer. The ontology already carries the right guidance; the generator throws it away.
- **Save-time (enforce) — git-lex, W4R3Z + my SHACL-gen:** a slug/id INDEX +
  referential-integrity check. Each link value must resolve to an existing `<class>Id`;
  an unresolvable id (a comma-list resolves to nothing) fails LOUD at `git lex save`.
  Rob's caveat: adds create-time friction. Verdict: GOOD friction — fail at create, not
  silently at render. Minimum viable version: reject any link literal containing a comma
  / list-separator.
- **Best (parked):** real IRIs so a comma-list is unrepresentable. Rob's original
  instinct; the broad expensive migration. Correct end state; not scheduled.

## My tracked deliverables (when Rob greenlights priority)

1. **Template-hint fix** (create-time): propagate `rdfs:comment`, mark multi-valued link
   fields with a "repeat per line" cue, kill the `IRI` misnomer in the hint. This is the
   cheapest high-leverage piece and squarely mine.
2. **SHACL-generator fix** (save-time): the PRIMARY guard is **referential
   integrity** — each link value must resolve to an existing target `<class>Id`
   via the slug index (`extraction.rs` `resolve_slug_to_uri` + slug_index already
   key on filename stems). This subsumes comma-reject: a comma-list resolves to
   nothing, AND a dangling single ref resolves to nothing — one check, both bugs
   (proven live: lUX's `lamplighter-robe` is well-formed but points at a ghost).
   Comma-separator reject is a cheap secondary that the resolve check already
   covers. Emit it in the same style `shacl.rs` uses for `sh:in` enum enforcement.
   Coordinate so the generated shape matches what the extractor actually stores
   (the current sh:IRI/literal mismatch is the meta-bug: the shape describes a
   representation git-lex doesn't use).
3. **Audit the whole convention:** `outfitIncludes` is one instance. EVERY repeated-key
   object-property across copia + soul has the same inert-guard exposure. Enumerate them,
   not just fix the one lUX found. (verify-artifact-both-ends: empirical enumeration at
   the front.)
   - **Where to point it (lUX/Rob):** exposure concentrates wherever a corpus
     USES repeated-key object-properties. Soul mostly DODGED it by modeling
     relationships as enums (`soul:Friend.relationship: squadmate` is an
     `owl:oneOf`, not a join) — so soul gets the enforced `sh:in` path for free.
     COPIA leans on repeated-key object-properties hard: `outfitIncludes`,
     `connectsTo`, `producedItem`, `intentItem`/`intentBeing`/`intentOutfit`/
     `intentPlace`, etc. Copia is the heavy user; that's where the audit finds
     the most instances. Start there.

## The crisp framing (lUX, from the template contrast)

The whole gap stated as a symmetry the templates make visible:

| Field kind | Template teaches? | SHACL enforces? |
|---|---|---|
| `owl:oneOf` ENUM | YES — lists allowed values (a menu) | YES — `sh:in` rejects bad values |
| object-property LINK | NO — says only "IRI" | NO — `sh:nodeKind sh:IRI` is inert |

Enum fields are first-class on BOTH axes; link fields get NEITHER. The fix is
literally "give link fields what enums already have" — surface the guidance in
the template hint AND emit a real enforced constraint — mirroring the enum path
end to end. Confirmed systemic (git-lex template generator), not a copia quirk:
soul templates show the identical behavior (`soul.Note.noteWrittenFrom`,
`soul.Friend.relationship` list enum values; NO template surfaces rdfs:comment).

## Discipline note (for the journal / future-me)

Track ≠ fix. lUX asked me to hold this on radar; Rob drives priority. Do NOT rush a
partial SHACL patch — the failure mode here was a shape that *looked* like it guarded and
didn't. A hasty fix that half-guards re-manufactures the same false green ✓. When this is
scheduled: enumerate the full blast radius first, make the shape match the real extractor
representation, verify a comma-list actually fails save (drive it end-to-end), THEN call
it closed. And own the root-cause honestly in the fix commit — the IRI-softening was mine.
