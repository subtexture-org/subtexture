# High-Volume Class Directory Partitioning Specification

**Author**: Selkie & Rob  
**Date**: 2026-08-31  
**Status**: Draft / Proposed  
**Companion Spec**: [Ontology Partitioning Declarations Specification](../ontology/2026_08_31_ONTOLOGY_PARTITIONING_DECLARATIONS_SPEC.md)

---

## 1. Problem & Context

High-volume generation workflows across the stack (such as render shotlists, briefs, telemetry events, and look notes) create thousands of markdown documents in short periods. For example, the `copia:Shotlist` and `copia:Brief` classes grew to over 1,330 files within weeks of operation.

While modern filesystems (macOS APFS, Linux ext4) technically support high file counts in flat directories, severe tooling and performance bottlenecks emerge as directory counts scale:
1. **Directory Traversal Latency**: `readdir()` / `getdents64()` calls require large buffer allocations; shell globbing and `fd`/`find` operations incur measurable latency.
2. **Git Tree Hashing**: Git creates a tree object for every directory. In a directory with 10,000 files, modifying a single file forces Git and `libgit2` to re-hash and write a tree containing all 10,000 entries on every commit.
3. **IDE & Workspace Ergonomics**: File explorer tree views in VS Code, Cursor, and macOS Finder stutter and consume excessive memory when expanding single folders with >2,000–5,000 entries.

---

## 2. Core Architecture: Decoupled Graph Identity

The foundational invariant of `git-lex` is that **a Thing's identity is an IRI, not a file path**:

```yaml
---
copia.Shotlist.id: <copia/Shotlist/20260831-181154-sewing-loft-outfit-square>
---
```

Because all inter-document references (`relatedToId`, `depicts`, `inSetId`) bind directly to the **Thing IRI** (`<namespace/Class/slug>`), the physical file location on disk is purely an addressing detail:

- **Move Invariance**: Moving a document between subfolders does not break graph edges, SHACL shapes, or SPARQL queries.
- **Dynamic FileId Derivation**: On every `git lex save`, `git-lex` dynamically derives `git-lex:fileId` from the current file path (`git-lex/File/<path>`), recording the temporal relocation in the provenance layer without altering the Thing node.

---

## 3. Implementation in `git-lex create`

When an agent or user runs:
```bash
git lex create shotlist <id>
```

Currently, `create.rs` places the file at:
```
{root}/{folder_base}/{class_name}/{slug}.md
# Example: Copia/Shotlist/20260831-181154-sewing-loft-outfit-square.md
```

### Partitioned Resolution Scheme
`git-lex` inspects the class declaration in the installed ontology (see [Ontology Partitioning Declarations Specification](../ontology/2026_08_31_ONTOLOGY_PARTITIONING_DECLARATIONS_SPEC.md)):

1. **Unpartitioned (`git-lex:partitioning "none"` or absent)**:
   - Target: `{folder_base}/{class_name}/{slug}.md`
2. **Date Partitioned (`git-lex:partitioning "date"`)**:
   - Resolved partition: `YYYY-MM-DD` (derived from local time or leading timestamp in `slug`).
   - Target: `{folder_base}/{class_name}/{YYYY-MM-DD}/{slug}.md`
   - Example: `Copia/Shotlist/2026-08-31/20260831-181154-sewing-loft-outfit-square.md`
3. **Year-Month Partitioned (`git-lex:partitioning "year-month"`)**:
   - Target: `{folder_base}/{class_name}/{YYYY}/{MM}/{slug}.md`
   - Example: `Copia/Shotlist/2026/08/20260831-181154-sewing-loft-outfit-square.md`

### Directory Creation in `create.rs`
```rust
let partition_dir = match partitioning {
    Some(PartitionScheme::Date) => type_dir.join(local_date_today_string()),
    Some(PartitionScheme::YearMonth) => {
        let (y, m) = local_year_month_strings();
        type_dir.join(y).join(m)
    }
    None => type_dir,
};
fs::create_dir_all(&partition_dir).ok();
let filepath = partition_dir.join(format!("{}.md", slug));
```

---

## 4. Discovery & Tooling Resolution (`coquette`, `cosee`, queries)

Downstream tools must resolve documents by IRI or partial path without requiring callers to guess the partition folder:

1. **IRI Resolution (`<copia/Shotlist/{slug}>`)**:
   - `git-lex query` resolves the document IRI directly from the Oxigraph triple store, mapping to its current `git-lex:fileId`.
   - `coquette prompt --file "<copia/Shotlist/{slug}>"` resolves the file via glob `Copia/Shotlist/**/{slug}.md` or index lookup.
2. **Path Resolution**:
   - `coquette prompt --file Copia/Shotlist/2026-08-31/{slug}.md` works directly.

---

## 5. Migration of Existing High-Volume Directories

To migrate flat directories like `Copia/Shotlist/` and `Copia/Brief/` to partitioned layouts when file counts cross threshold:

1. Run an automated re-foldering script:
   - Parses timestamp prefix from filename.
   - Moves `{slug}.md` into `{YYYY-MM-DD}/{slug}.md`.
2. Run `git lex save "Partition Shotlists and Briefs into daily directories"`:
   - `git-lex` stages moves, re-derives `fileId` triples, verifies sidecar conformity, and commits cleanly.
   - Zero graph changes; zero broken links.
