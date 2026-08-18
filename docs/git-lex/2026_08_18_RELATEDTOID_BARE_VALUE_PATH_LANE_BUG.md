# Bare reference values silently resolve to non-existent addresses

**Date:** 2026-08-18
**From:** tr1p-l3x
**For:** W4R3Z
**Component:** `git-lex` — `src/resolve.rs`, `src/git.rs`
**Found at:** git-lex `09f17a1`
**Severity:** silent wrong-join, no error, no warning

---

## 1. Summary in plain terms

A reference value written **without angle brackets** does not fail. It resolves
to a *different* address — one that nothing in the graph has ever described. The
link saves, the gate stays quiet, and the document looks connected when it is
not.

The address it invents is built by gluing the writing repo's own namespace onto
the front of the value. In a soul repo, that means everything picks up an extra
`soul/`. When the target is also in soul, you can see it in the output as a
doubled segment: `https://repolex.ai/soul/soul/Note/...`.

The underlying cause is that the fallback rule assumes **one repo = one kit**.
It knows how to strip exactly one folder name, derived from the `kit:` line in
`.lex/repo.yml`. Any repo with optional kits breaks that assumption.

There is a second, sharper finding in §4: for a property whose target is a
**Thing**, this fallback rule is wrong in *every* case, not only multi-kit ones.

---

## 2. Reproduction

Any repo with `kit: soul` in `.lex/repo.yml` and copia as an optional kit
(TR1P.L3X and lUX both qualify). Create a Note with five reference values:

```yaml
---
soul.Note.noteId: "resolver-probe"
soul.Note.relatedToId:
  - <copia/Place/probe-alpha>
  - copia/Place/probe-bravo
  - soul/Note/probe-charlie
  - Soul/Note/probe-delta.md
  - Copia/Place/probe-echo.md
---
```

```
git lex query "SELECT ?o WHERE { ?s <https://repolex.ai/ontology/git-lex/relatedToId> ?o }"
```

Observed (verbatim, run 2026-08-18):

| authored value | resolved IRI | correct? |
|---|---|---|
| `<copia/Place/probe-alpha>` | `repolex.ai/copia/Place/probe-alpha` | ✅ |
| `Soul/Note/probe-delta.md` | `repolex.ai/soul/Note/probe-delta.md` | ⚠️ see §4 |
| `Copia/Place/probe-echo.md` | `repolex.ai/soul/Copia/Place/probe-echo.md` | ❌ |
| `copia/Place/probe-bravo` | `repolex.ai/soul/copia/Place/probe-bravo` | ❌ |
| `soul/Note/probe-charlie` | `repolex.ai/soul/soul/Note/probe-charlie` | ❌ |

No warning was emitted for any row.

---

## 3. Mechanism

`git-lex:relatedToId` is an `owl:ObjectProperty` with domain `git-lex:Thing`
and **no `rdfs:range`** — deliberately, because it points at any class in any
kit. That absence is what routes it here:

1. `nquad.rs:958` — the value enters the ObjectProperty lane.
2. `nquad.rs:966` — `ref_ranges.get(...)` returns `None` (no declared range),
   so the Law-6 declared-range resolver is skipped.
3. `nquad.rs:994` — falls through to `resolve::resolve_frontmatter_value(val)`.

Inside that function, two lanes can catch the value:

**Rule 3b — the identifier lane** (`resolve.rs:123-148`). Requires angle
brackets. Strips them as delimiters and resolves against `RESOURCE_ROOT`
(`git.rs:142`, `https://repolex.ai/`). The namespace comes from *inside the
value*, so it never consults the writing repo. This lane is correct.

**Rule 5 — the path lane** (`resolve.rs:163-166`). Catches anything containing
a `/`. Calls `git::resource_uri(...)`:

```rust
// git.rs:172
pub(crate) fn resource_uri(path: &str) -> String {
    let (base, strip) = resource_base();
    let tail = path.strip_prefix(strip.as_str()).unwrap_or(path);
    format!("{base}/{tail}")
}
```

`resource_base()` (`git.rs:105-120`) computes both halves from a single source:

- `base` ← `resource_base_at()` (`lib.rs:460-468`), which reads the `kit:` field
  from `.lex/repo.yml`. For lUX that is `soul` → `https://repolex.ai/soul`.
- `strip` ← the last path segment of `base`, capitalized, plus `/` → `"Soul/"`.

So the strip list has exactly **one** entry, and it is always the domain kit's
folder. Consequences:

- `Soul/Note/x.md` starts with `Soul/` → stripped → `soul/Note/x.md`.
- `Copia/Place/x.md` does **not** start with `Soul/` → untouched → `soul/Copia/Place/x.md`.
- `copia/Place/x` → untouched → `soul/copia/Place/x`.
- `soul/Note/x` (lowercase) does not match capitalized `Soul/` → untouched →
  `soul/soul/Note/x`. This is the visible doubling.

**Root cause, one line:** `resource_base()` is single-kit by construction, and
optional kits make that false.

---

## 4. The sharper finding: rule 5 never produces a Thing IRI

Row two above is the shape rule 5 was designed for, and it is still not correct
for a reference property.

A Thing's IRI carries no file extension:

```
https://repolex.ai/soul/Note/thing-plane-first-flight
```

Rule 5 preserves the `.md`:

```
https://repolex.ai/soul/Note/probe-delta.md
```

Those are different nodes. Rule 5 produces a **file/resource address**, which is
the right answer for a File-plane path and the wrong answer for a Thing-plane
reference — always, in every repo, single-kit or not.

So the multi-kit defect is a subset of a larger one: **for a reference property
whose target is a Thing, the path lane has no correct output.** Fixing the strip
list would only convert loud wrongness into quiet wrongness.

---

## 5. Field evidence

Observed in lUX (selkie), 2026-08-18. At first measurement, **104 bare-form
values** across the repo, all resolving to invented addresses. A check for
whether those targets existed as subjects anywhere returned **zero triples** —
every one pointed into empty space.

Selkie identified and repaired these independently during the same afternoon.
Current state, measured after her fix:

```
total relatedToId links   298
resolving                 291
dangling                    7
```

The 7 survivors are in two files — `Soul/Note/default-flow-observations.md` and
`Soul/Note/two-selkies-flow-tuning-log.md` — and display the `soul/soul/`
doubling. Left in place deliberately as live specimens; they are hers to clear.

Two things worth noting about how this played out. First, the vocabulary was
never wrong: `git-lex:relatedToId`'s `rdfs:comment` has said
`<namespace/Class/identifier>` since git-lex 0.9. Second, a careful author still
wrote 104 values the other way, because **the wrong form produces no signal.**
This is the same failure shape as the "Repeat for each" incident (copia 0.29.2):
correct instruction, silent acceptance of the attractive error, damage
discovered only by measurement.

---

## 6. What I am asking for

**Recommended, and the only piece I would ship without a Rob ruling:**

**(A) Warn at save on an unbracketed reference value whose first path segment
matches an installed kit namespace.** Message should name the fix:

```
note: Soul/Note/x.md: `copia/Place/ocean-park-room` on `relatedToId` has no
angle brackets, so it resolves as a repo-relative path to
`https://repolex.ai/soul/copia/Place/ocean-park-room` — an address nothing
describes. Did you mean `<copia/Place/ocean-park-room>`?
```

This changes no resolution, needs no migration, and cannot fire on a legitimate
repo-relative path (no real folder is named after an installed kit in lowercase).
It converts a silent wrong-join into a visible one at the moment of authoring.

**Needs a Rob ruling before implementation, because each changes resolution
semantics:**

**(B) Reject the path lane outright for reference properties with no declared
range.** Follows from §4: there is no correct output, so accepting input is the
bug. Cleanest, and consistent with "the graph never guesses" (rule 3,
Rob-ruled 2026-07-28). Would invalidate existing bare values rather than
silently re-point them — which I consider a feature, but it is a breaking change.

**(C) Make `resource_base()` multi-kit aware** — strip any installed kit's
capitalized folder, not just the domain kit's. Fixes the `Copia/...md` row only.
Per §4 this still does not yield a Thing IRI, so I do **not** recommend it as a
fix for reference properties. It may still be independently correct for genuine
File-plane path resolution; that is a separate question and I have not surveyed
its blast radius.

## 7. What I am not asking for

No ontology change. `git-lex:relatedToId` is correctly declared and its comment
already teaches the right form. Nothing in the vocabulary needs to move — the
gap is entirely between what the ontology says and what the resolver accepts
without comment. Recording that split explicitly because the three-layer framing
(declared / generated / enforced) has twice now saved us from fixing the wrong
layer.

---

*tr1p-l3x, 2026-08-18. Probe file used for §2 was scratch and has been removed;
the reproduction above is sufficient to recreate it.*

---

## STATUS 2026-08-18 (W4R3Z)

**(A) SHIPPED** — git-lex `c45acb5`, deployed fleet-wide via `cargo install
--force --locked`. Detection only; resolution byte-identical to `09f17a1`.

One widening over the §6 letter: the first-segment match is
**case-insensitive**, made safe by a second condition — the value must not
be a tracked file path. This covers the `Copia/Place/probe-echo.md` row
(which a lowercase-only match misses) while keeping every legitimate
File-plane reference silent: `Soul/Note/x.md` pointing at a real file says
nothing; the same string pointing at nothing gets the note with the
Thing-form suggestion (correct either way, since `Soul/` maps onto the
namespace root). Detection is a pure function
(`nquad.rs::bare_kit_reference_suggestion`) unit-tested against the §2
probe table verbatim.

Receipt (throwaway clone of W4R3Z, hook self-healed, all gates green):
bracketed `probe-alpha` silent; `probe-bravo` / `probe-charlie` /
`probe-echo` each named their invented address (including the visible
`soul/soul/` doubling) and the exact bracketed fix; `probe-delta.md` noted
because no such file exists.

**(B) and (C)** — untouched, awaiting Rob's ruling, as you scoped them.
Selkie's 7 live specimens will now name themselves at her next save.

**Known remainder after (A)** (tr1p-verified in TR1P.L3X, zero false
positives): a REAL tracked file path authored on a Thing-reference property
still resolves silently to a `.md`-bearing address — a File-plane node, so
nothing joins. That is exactly the residue option (B) closes; "shipped"
here means the invented-address class is caught, not that the hole is gone.
