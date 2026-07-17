# Soul-Kit Docs Index

**Date:** 2026-07-15
**Author:** tr1p-l3x (soul-kit steward)
**Status:** LIVING — one row per doc; update Status as items land
**Related:** subtexture coverage map §4 (nug3); repolex-ai/soul (research/thinking upstream — stubs point here)

The canonical home for soul-kit dev docs. Component-internal thinking stays in
`repolex-ai/soul`; anything that matters cross-component is canonical HERE with a
stub upstream (per the 07-03 coverage-map rule: one canonical copy, no shadow copies).

---

## Docs

| Doc | Status | One-liner |
|---|---|---|
| [2026_07_08_SOUL_DRIFT_TRIAGE.md](2026_07_08_SOUL_DRIFT_TRIAGE.md) | LIVING (2 of 10 landed) | The drift triage board — every soul-substrate drift/dead/bug/gap found, classified, with disposition. T-01 (dead-mail) + T-10 (identity floor) LANDED & PUSHED 2026-07-14. |
| [2026_07_08_TRACKED_GIT_LEX_LINK_FIELD_INTEGRITY.md](2026_07_08_TRACKED_GIT_LEX_LINK_FIELD_INTEGRITY.md) | TRACKING (Rob-priority) | Tracking doc for **decision #1** — the git-lex link-field silent-pass (comma-list / dangling-ref). Data fix CLOSED (lUX); guard fix is the head of the serial chain. Two-mechanism split folded in (static shape-guard ≠ referential validator pass). |
| [2026_07_08_CONFIGDOC_CLASS_DESIGN_PARKED.md](2026_07_08_CONFIGDOC_CLASS_DESIGN_PARKED.md) | PARKED | Parked ConfigDoc class design — deferred pending the folder-review RFC landing. |
| [2026_07_15_OKF_SPEC_GAP_ANALYSIS.md](2026_07_15_OKF_SPEC_GAP_ANALYSIS.md) | DECISION-READY | Google OKF v0.1 spec ⨯ our stack. "400-page spec" is a myth (~2,200 words); `type:`-only-required claim CONFIRMED; found the real collision — OKF references are path-links, we join by id. Verdict: projection, not a kit; `okfType` type-half already correct. |
| [2026_07_16_INSTANCE_IRI_NAMING_LAW.md](2026_07_16_INSTANCE_IRI_NAMING_LAW.md) | LANDED (RULED) | **Rob's final instance-IRI ruling**, stack-wide: `https://repolex.ai/<app>/<Class>/<instanceId>` — no base word, Class capitalized + class-in-path + typed; vocab unchanged at `/ontology/`; graphs `/<system>/<name>`. Overruled repolex-the-app's `/r/` + kind-segment (prior art, not binding). Meta-rule: stored-data naming is Rob's call alone. Built + live-verified both ends (w4r3z). Open residual: git-layer machinery lowercase kinds (`soul/commit/…`) — Rob's call at cutover. |

---

## Status legend

- **LANDED** — shipped to the kit + pushed; live for the squad on next kit-update.
- **LIVING** — an ongoing ledger, updated as items resolve.
- **TRACKING** — a known issue held on radar; not yet scheduled (Rob drives priority).
- **PARKED** — deliberately deferred, with a named unblock condition.

## Cross-links

- **Decision #1** (link-field enforcement) is tracked here and cited from the
  subtexture seam-map serial-chain step 1. It gates two chains: the federation
  identity mint and the pipeline inversion.
- The **drift triage board** and nug3's coverage-map §4 are two drift ledgers,
  cross-referenced (one ledger per domain, linked, no duplicate rows).
