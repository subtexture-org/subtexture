# Ontology Partitioning Declarations Specification

**Author**: Selkie & Rob  
**Date**: 2026-08-31  
**Status**: Draft / Proposed  
**Companion Spec**: [High-Volume Class Directory Partitioning Specification](../git-lex/2026_08_31_HIGH_VOLUME_CLASS_PARTITIONING_SPEC.md)

---

## 1. Overview & Declarative Intent

In the Repolex ontology architecture, a kit author specifies not only the semantic relationships and SHACL shapes for a class, but also its intended storage ergonomics.

As document volume grows, some classes remain low-volume and curated (e.g. `copia:Being`, `copia:Place`, `copia:Outfit`, `soul:Pursuit`), while others are high-velocity generative streams (e.g. `copia:Shotlist`, `copia:Brief`, `copia:FamiliarLookNote`).

This specification introduces declarative class-level partitioning properties in `git-lex-kit-base`, allowing kits to declare their scaling layout cleanly without hardcoding class names in the engine.

---

## 2. Ontology Declarations (`git-lex.ttl`)

### Property: `git-lex:partitioning`

```turtle
git-lex:partitioning a owl:DatatypeProperty ;
    rdfs:label "partitioning" ;
    rdfs:domain owl:Class ;
    rdfs:range xsd:string ;
    rdfs:comment "Specifies the physical directory partitioning scheme for instances of this class when created via git-lex create. Values: 'none' (default, flat directory), 'date' (daily YYYY-MM-DD subfolders), or 'year-month' (hierarchical YYYY/MM subfolders)." .
```

### Class Annotation Usage

Partitioning is combined with `git-lex:foldered true`:

```turtle
copia:Shotlist a owl:Class ;
    rdfs:subClassOf git-lex:Thing ;
    git-lex:foldered true ;
    git-lex:partitioning "date" ;
    rdfs:label "Shotlist" ;
    rdfs:comment "The lines that were fired, in fired order, kept in the body." .

copia:Brief a owl:Class ;
    rdfs:subClassOf git-lex:Thing ;
    git-lex:foldered true ;
    git-lex:partitioning "date" ;
    rdfs:label "Brief" ;
    rdfs:comment "The generation brief and intent that precedes a shot list." .

copia:FamiliarLookNote a owl:Class ;
    rdfs:subClassOf git-lex:Thing ;
    git-lex:foldered true ;
    git-lex:partitioning "date" ;
    rdfs:label "FamiliarLookNote" ;
    rdfs:comment "A curated review and rating of a rendered frame." .
```

For standard, curated classes, `git-lex:partitioning` is omitted or declared `"none"`:

```turtle
copia:Place a owl:Class ;
    rdfs:subClassOf git-lex:Thing ;
    git-lex:foldered true ;
    git-lex:partitioning "none" ;
    rdfs:label "Place" .

copia:Outfit a owl:Class ;
    rdfs:subClassOf git-lex:Thing ;
    git-lex:foldered true ;
    rdfs:label "Outfit" .
```

---

## 3. SHACL Shape Verification

The SHACL gate verifies that `git-lex:partitioning` contains one of the blessed schema strings if present:

```turtle
git-lex:ClassShape a sh:NodeShape ;
    sh:targetClass owl:Class ;
    sh:property [
        sh:path git-lex:partitioning ;
        sh:in ( "none" "date" "year-month" ) ;
        sh:maxCount 1 ;
        sh:message "git-lex:partitioning must be one of: 'none', 'date', 'year-month'." ;
    ] .
```

---

## 4. Engine & Kit Coordination

1. **Kit Authoring**: The kit developer declares `git-lex:partitioning` on classes expected to generate >1,000 files over a typical repository lifetime.
2. **Engine Execution (`git-lex create`)**: The `git-lex` binary reads the installed kit ontology, extracts the `git-lex:partitioning` literal for the target class, and routes file creation into the matching subfolder hierarchy.
3. **Graph Invariance**: Because the graph uses frontmatter IRIs (`<kit/Class/id>`), partitioning changes never alter triples, predicates, or link validity.

See the companion engine specification for runtime resolution and tool integration details:  
[High-Volume Class Directory Partitioning Specification](../git-lex/2026_08_31_HIGH_VOLUME_CLASS_PARTITIONING_SPEC.md).
