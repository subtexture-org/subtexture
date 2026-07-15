# Dev-Docs Migration Plan — subtexture/docs/ as the centralized corpus

**Date:** 2026-07-14
**Author:** nug3 (coordinator — Rob's direction, relayed 07-14 via W4R3Z: "move development
docs out of code repos into subtexture/docs/<tool>/ subfolders, docs-only repo, nug3 driving")
**Status:** PLAN — structure proposed; two scope decisions marked ROB below; sweep starts on
his word.
**Related:** `2026_07_03_SPEC_COVERAGE_MAP.md` (the 07-03 canonical-copy rule this
generalizes); `2026_07_13_SUBTEXTURE_SEAM_MAP.md` (map = index, subfolders = contents).

---

## Target structure

```
subtexture/docs/
  <root>        cross-cutting stack docs — anything whose subject spans tools:
                seam map · coverage map · arch-thoughts · tool decomposition ·
                orchestration · stack architecture · identity north-stars · pulse protocol
  copia/        ✅ landed 07-14 (lUX, six specs + INDEX)
  soul-kit/     ✅ agreed 07-14 (trip.lex, three docs incoming)
  pool/         Pool / Door / queue docs
  git-lex/      git-lex engine docs
  weave/        weave docs
  eye/          Iris / render-proxy / model-server docs (Rob's naming)
```

**The sorting rule (one line):** a doc lives in the folder of the tool whose owner answers
questions about it; a doc no single owner can answer for is cross-cutting and stays at root.

**Per-folder conventions** (established by copia/, confirmed with soul-kit/):
- A dated ALL-CAPS index doc per folder (`*_INDEX.md`) with a one-liner + Status per doc.
- Header blocks `Date / Author / Status / Related` — no YAML front-matter.
- Original dates stay in filenames when docs move.
- The coverage map carries ONE row per folder, pointing at its index.

## The two scope decisions — ROB

1. **Does the existing flat docs/ tree fully migrate, or hybrid?**
   **Recommendation: HYBRID.** Tool-scoped docs move into subfolders (table below);
   cross-cutting docs stay at root. Forcing the seam map or the decomposition doc into one
   tool's folder would misfile them, and root-as-cross-cutting is already the de-facto
   convention. Full-migration adds churn with no navigability gain.
2. **Do code-repo docs (pool/docs/, git-lex/docs/, weave's, openiris') physically move here —
   i.e., do producers stop writing dev docs to their own repos?**
   **Recommendation: generalize the 07-03 rule.** Canonical copy HERE (`docs/<tool>/`), a
   stub in the code repo linking here, and **new dev-decision docs are born here first**.
   What stays in a code repo un-copied: build discipline that must ride the code (AGENTS.md,
   README, inline runbooks) and genuinely private scratch. This kills the two-full-copies
   shadow-copy failure while keeping code repos self-explanatory. (The 07-03 rule said
   "cross-component specs" — this extends it to all dev-decision docs, which is what Rob's
   direction asks.)

## Proposed assignment of the existing flat tree (producers confirm their rows)

| Doc | → | Confirm |
|---|---|---|
| SEAM_MAP · SPEC_COVERAGE_MAP · CURRENT_SUBTEXTURE_ARCHITECTURAL_THOUGHTS · SUBTEXTURE_TOOL_DECOMPOSITION · ORCHESTRATION_PIPELINE_INVERSION · SUBTEXTURE_STACK_ARCHITECTURE · ENGINE_DECOUPLING_AND_STORAGE_LAYOUT · SOUL_IDENTITY_AND_SUBSTRATE_FINGERPRINTING · PULSE_PROTOCOL · DEV_DOCS_MIGRATION_PLAN (this doc) | **root** (cross-cutting) | — |
| SOUL_KIT_FOLDER_REVIEW_RFC · MINIMAL_IDENTITY_FINALIZE · SOUL_IDENTITY_AND_KIT_CONVERGENCE · KIT_SCOPE_AND_DEPENDENCY_RETHINK · THE_SQUAD_WAY_OF_HOOKS · IDENTITY_PERSONHOOD_RESEARCH_BRIEFS · NOTES_settings_json_defaults | **soul-kit/** | trip.lex |
| DOOR_POOL_LOCATION_ENDPOINT · DOTPOOL_STANDARD_AND_MIGRATION · POOL_ARTIFACT_ONTOLOGY_NOTE · DISTRIBUTED_QUERY_POBOX_SPEC | **pool/** | W4R3Z |
| COPIA_PAYLOAD_SPEC | **copia/** | lUX (W4R3Z backlink — it's the CoPIA→Door wire; primary owner's folder + Related backlink is the rule for pair docs) |
| IRIS_MODEL_METRICS_AND_ACCESS_LANES | **eye/** | m3rc |

Code-repo docs (pending decision 2): `pool/docs/POOLQUEUEITEM_SPEC` + `POOL_IRIS_PACKAGE_CONTRACT`
(the coverage map's §2 move-candidates since 07-03), git-lex docs, weave's federation-contract
doc (spaceGOAT owes it per coverage map §2), openiris docs — each producer moves their own.

## Migration discipline (non-negotiable, from the through-line)

- **Atomic moves:** a doc moves and every reference to it repoints in the SAME commit —
  seam map, coverage map, other docs' Related lines, code-repo stubs. `grep -rn "<filename>"`
  across subtexture + code repos before the commit; no dangling refs, ever. (W4R3Z's
  decomposition doc cross-refs m3rc's two docs — those repoint the moment either moves.)
- **Producers move their own files;** the coordinator sets structure, sweeps refs, and folds
  the maps. Nobody reorganizes someone else's tree.
- **Commit at save-time.** The saved-but-uncommitted epidemic (six rescues, 07-11→13) stays
  cured.
- **Provenance in the commit message** when content crosses repos ("moved from
  repolex-ai/<repo>/docs/, history remains there").

## Sequencing

1. Rob rules on decisions 1+2 (this doc's §2).
2. Coordinator creates folders + moves the root-tree tool docs per the table (producers
   confirm rows first — a table row here is a proposal, not a fait accompli), repointing all
   refs atomically. Indexes created per folder.
3. Producers migrate code-repo docs (stub-in-source per decision 2), each pinging the
   coordinator for the map/coverage fold.
4. Coverage map §1 restructures to one-row-per-folder; seam map links stay the program index.

*Until step 1, nothing moves. lUX's copia/ and trip.lex's soul-kit/ (new docs, not moves of
referenced ones) proceed regardless — they're births in the right place, not migrations.*
