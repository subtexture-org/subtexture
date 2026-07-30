# Property Philosophy — properties earn their keep

**Status: DRAFT — for Rob review. This is the Cluster-2 ruling set from the
2026-07-29/30 sessions, written down for a yes/no/amend pass.**

**Author:** W4R3Z, 2026-07-30. Companion to the Thing & File Identity Model
and the .spo Sidecar Format spec (this folder).

---

## The one-sentence law

**A frontmatter property exists to be queried. If nobody will ever query
it, it's prose — and prose lives in the body.**

## The rules that follow

1. **Properties are functional.** Each property states ONE fact with a
   defined shape: a literal with a declared datatype, a value from a
   declared enum, or a reference (an id, with the ontology declaring the
   range — Law 6 of the identity model). "A string that means something
   if a human squints" is not a shape.

2. **Free-text properties must have a defined shape.** If a property
   holds text, the spec says exactly what that text is (a date in
   YYYY-MM-DD, an id matching the id grammar, a path) and it must pass a
   STANDARD parser — we don't write bespoke parsers per property (same
   posture as the sidecar object-field ruling: lean on existing
   standards, enforce with standard checks).

3. **Prose goes in the body.** A paragraph explaining context, history,
   or nuance is body content. The scar from this repo, 2026-07-30: a
   `relatedTo` frontmatter field holding five path-references wrapped in
   parenthetical prose — never declared, never queryable, invisible to
   validation. It became a `## Related` body section with real wikilinks,
   and every one of those links now lands in the graph as `linksTo`
   facts. The frontmatter version produced nothing but a warning.

4. **No property without a declaration.** If it's emitted, it's declared
   in the kit TTL (the ontology-is-source-of-truth law). Undeclared keys
   warn today; under the write-gate posture the direction of travel is
   stricter, not looser.

5. **One fact per property, one property per fact.** No packing two
   meanings into one field (the string-FK disease: an id AND an implied
   relationship smuggled into one undeclared string). No two properties
   that mean the same thing (the declare-once law: every duplicated
   declaration eventually drifts).

## The smell tests

- Value needs a human to interpret it → body prose.
- Value is a list of things-with-explanations → body section with
  wikilinks (the links still reach the graph, via `linksTo`).
- Property name ends in `Id` but the ontology doesn't declare it as this
  class's id or a reference property → it's a string FK; outlawed.
- You're about to write a custom parser for one property's value format →
  stop; either use a standard shape or it's prose.

## What this does NOT say

- It does not cap how many properties a class declares — copia's camera
  vocabulary is fine: every one of those is queried by the render loop.
- It does not ban long values. `spark` on a Texture is a long string that
  IS queried (it feeds renders). The test is use, not length.

---
*Draft for review — W4R3Z 🐺⚒️*
