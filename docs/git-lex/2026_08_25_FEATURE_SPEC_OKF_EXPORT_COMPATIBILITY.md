---
title: OKF Export Feature Spec — Unified Export of File Plane and Thing Plane
status: proposal
banked_by: kira 2026-08-25
related:
  - 2026_06_18_OKF_FEATURE_SPEC.md
  - 2026_07_30_THING_AND_DOCUMENT_IDENTITY_MODEL.md
---

# OKF Export Feature Spec: Unified Export of File Plane and Thing Plane

## Status, 2026-11-29: started, then removed

The first step of this work was built and has now been taken out.

- **What was built.** From 2026-06-20, `git lex create` wrote a bare
  `type: <Class>` line as the first line of every new document's frontmatter
  (git-lex commit `0e2900d`).
- **What was never built.** The export command, the check against the Open
  Knowledge Format schema, and any reader of the line.
- **What that left behind.** A line in every created document that nothing
  read. A document's class comes only from the middle part of its
  `kit.Class.property` keys. Having no dots, the line was stored as an
  `fm:type` statement on the file, which no ontology declares and no query
  asks for.
- **What was removed.** The write in `git lex create`, the label lookup that
  fed it, and its tests (git-lex commit `2f461d9`). The soul kit's two shipped
  queries lost the line too (git-lex-kit-soul commit `c8d3728`). A script takes
  it out of existing documents: `git-lex/scripts/strip_type_line.py`.
- **Why.** It added complexity at a time when the aim is to reduce it
  (goodlux, 2026-11-29).

Open Knowledge Format support is still a valid feature, and it can and
possibly should be built. When it is built, it should be built completely and
not left halfway. The whole feature is an export step: the `type:` line is
written into the exported files at export time, and nothing in the format's
shape is stored in the documents or in the graph.

This proposal is still open. Section 3 names `ontology::get_class_type_label` as the source of the exported `type:` value. That function was removed on 2026-11-29, so a build of this spec restores a class-label lookup as part of the export code.

---

## 1. Goal

Define the behavior, transformation rules, and command interface for the `git lex export okf` subcommand. The command compiles the repository's semantic state into a standardized **Google Open Knowledge Format (OKF) v0.1** bundle, cleanly unifying the repository's dual-plane identity model (Files and Things) into a single traversable Markdown concept graph.

---

## 2. The Architectural Challenge: Unifying the Two Planes

`git-lex` maintains a clean separation between two planes of existence:
1. **The File Plane (`git-lex:File`)**:
   - Represents the physical storage layer (e.g. `/Soul/Note/my-note.md`).
   - Identified by its root-relative file path.
   - Carries untyped frontmatter (like generic `tags` or `title`) and prose links.
   - Ephemeral: moving the file deletes the old File node and creates a new one.
2. **The Thing Plane (e.g., `soul:Note`, `copia:Texture`)**:
   - Represents the persistent, typed, domain-specific graph entities (e.g. `<soul/Note/my-note>`).
   - Identified by a class-qualified URI.
   - Connected to the File plane via the derived `fileId` edge.
   - Stable: survives renames and moves; the Thing's ID remains constant while its `fileId` pointer is updated.

Standard OKF expects a single, unified Markdown file for each "concept" in the graph, containing both the type, the structured attributes, and the free-form text. To produce a compliant OKF bundle, `git-lex` must merge the File Plane and the Thing Plane.

```mermaid
graph TD
    subgraph Git-Lex Dual Planes
        T[Thing Plane: soul:Note <br> id: my-note] -- fileId --> F[File Plane: File <br> path: /Soul/Note/my-note.md]
    end
    T -- Merge attributes --> O[Exported OKF File: my-note.md <br> type: Note <br> title: ... <br> body: ...]
    F -- Merge attributes --> O
```

---

## 3. Export & Merging Strategy

For each file tracked by `git-lex` in the working tree, the exporter evaluates whether it expresses a Thing and merges properties accordingly.

### A. Case 1: File Expresses a Classed Thing
If a `Thing` (e.g. `soul:Note`) points to a `File` via its `fileId` edge:
* **The OKF Type**: Emitted as `type: <Class>` at the top of the YAML block. The type label is resolved using `ontology::get_class_type_label` (mapping `soul:Note` to `type: Note`).
* **Thing Attributes**: All dot-notation properties associated with the Thing (e.g. `soul.Note.title`, `soul.Note.description`) are mapped to flat keys (`title:`, `description:`). The namespace prefix and class name are stripped.
* **File Attributes**: Generic, untyped attributes belonging to the File node (e.g., `tags:`, `created_at:`) are merged into the YAML block.
* **Property Collision Resolution**:
  - If a property exists on both the File and the Thing (e.g. `title` in File vs `soul.Note.title` in Thing), the Thing-plane property takes precedence.
  - The conflicting File-plane property is preserved under a sidecar prefix (e.g. `file.title: "..."`) to prevent data loss.

### B. Case 2: File is Untyped (Raw Markdown)
If a File does not express a Thing (no `fileId` edge at HEAD):
* **The OKF Type**: Emitted as `type: File` or omitted, depending on user configuration.
* **Attributes**: The File's untyped frontmatter attributes are emitted as flat keys.

---

## 4. Link & Reference Translation

OKF requires that all references between concepts resolve to physical relative file links in the bundle. `git-lex` must translate the references from both planes:

1. **Prose Links (File Plane)**:
   - In the Markdown body, links target repo-relative paths (e.g. `[selkie](/Soul/Note/selkie.md)`).
   - The exporter translates these into relative file paths based on their exported locations in the output directory structure.
2. **Reference Properties (Thing Plane)**:
   - Ontological object properties target Thing IDs (e.g. `soul.Note.relatedToId: <soul/Note/selkie>`).
   - The exporter maps the target Thing's URI back to its physical exported file path, writing it as a relative Markdown link or directory reference in the output YAML/concept metadata.

---

## 5. Command Surface

The export command will be exposed as:

```bash
git lex export okf --output <dir> [options]
```

### Options:
* `-o, --output <dir>`: Target directory for the exported OKF bundle.
* `--clean`: Clean the target directory before exporting.
* `--scope <all|git-only>`: Choose whether to export all files, or only files tracked by Git.

---

## 6. Edge Cases & Safety

* **Basename Collisions**: Since OKF bundles are flat concept folders, if two Things in different folders share the same basename (e.g., `/Soul/Note/archive/test.md` and `/Soul/Note/active/test.md`), the exporter will append a suffix (e.g. `test-1.md`) and rewrite all linking references to point to the disambiguated path.
* **Dangling Things**: If a Thing exists in the synced history but its file has been deleted at HEAD, it is skipped from the current-state OKF export.
