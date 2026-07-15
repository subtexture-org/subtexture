# ConfigDoc Class — Design Notes (Parked)

**Status:** PARKED 2026-07-08 by Rob. Do not implement yet — waiting for the folder-review RFC verdicts + w4r3z finalization to settle first, so this lands on the settled soul structure rather than the pre-settlement one. Come back after.

**Authors:** Rob (question), tr1p.lex (draft). Conversation in TR1P.L3X session, 2026-07-05.

---

## The question Rob asked

> "Considering having a class in soul that represents special documents, like SOUL.md, AGENTS.md, IDENTITY.md, CLAUDE.md .... other, by harness. I want to have a class of special configuration docs. There might be other classes of these special documents. They also are singletons per agent?"

Rob wants a PARENT abstract class naming this category, with subclasses for the actual kinds. NOT renaming or re-axising — just a name for the category so the ontology can track "all config docs of this agent" as a queryable group.

## Real state on 2026-07-08

Rob's TR1P.L3X repo has 4 root-level candidate docs:
- `SOUL.md`
- `AGENTS.md`
- `.claude/CLAUDE.md`
- `README.lex.md`

Existing `soul:Soul` class already covers SOUL.md (Rob's Day-50 lock: identity singleton, one per repo, root-anchored). `soul:Skill` and `soul:Subagent` exist as harness-adapter classes (see also folder-review RFC 2026_07_05).

## Proposed shape (draft, needs post-RFC review)

```turtle
soul:ConfigDoc a owl:Class ;
    rdfs:subClassOf lex-o:Information ;
    lex-o:instantiation "abstract" ;
    rdfs:label "Configuration Document" ;
    rdfs:comment "A special root-level configuration document for the agent. Concrete kinds are added as subclasses when needed — the parent exists so the ontology can track and query 'all configuration documents of this agent' as a group." .

soul:Soul rdfs:subClassOf soul:ConfigDoc .
# (existing soul:Soul gains parent link; keeps all current properties)

soul:Identity a owl:Class ;
    rdfs:subClassOf soul:ConfigDoc ;
    lex-o:instantiation "authored" ;
    rdfs:label "Identity" ;
    rdfs:comment "The agent's identity document (IDENTITY.md). Singleton per agent." .

soul:AgentInstructions a owl:Class ;
    rdfs:subClassOf soul:ConfigDoc ;
    lex-o:instantiation "authored" ;
    rdfs:label "Agent Instructions" ;
    rdfs:comment "A root-level document that tells an AI agent how to operate in this repo. Any file following the 'agent-reads-this-markdown' convention: AGENTS.md, CLAUDE.md, HERMES.md, GEMINI.md, etc. Zero-or-more per repo — one instance per file. A single instance may be read by MULTIPLE harnesses (Gemini reads CLAUDE.md; agents-md is deliberately harness-agnostic) — that's a property of the READER, not the document." .
```

## Instance mapping

- `SOUL.md` → `a soul:Soul` (already true; gains ConfigDoc parent via subClassOf)
- `IDENTITY.md` → `a soul:Identity` (if it exists in a given repo)
- `AGENTS.md` → `a soul:AgentInstructions`
- `.claude/CLAUDE.md` → `a soul:AgentInstructions`
- `HERMES.md`, `GEMINI.md`, etc. → `a soul:AgentInstructions` (all instances of the same kind)

Query "all config docs for this agent" is one hop:
```sparql
SELECT ?doc WHERE { ?doc a/rdfs:subClassOf* soul:ConfigDoc }
```

## Open questions before implementing

1. **`README.lex.md` — does it belong in ConfigDoc?** It's git-lex's own doc convention (kit-side README), not an agent-instruction file. Might be a fourth kind (`soul:KitReadme`?), might be out-of-scope for this class family. Rob's call.

2. **Singleton semantics.** SOUL/Identity are one-per-agent. AgentInstructions is **zero-or-more per agent** (one per harness convention supported). Comment above reflects this — worth verifying against actual usage post-RFC.

3. **Does this class family collide with the folder-review RFC verdicts?** The RFC is settling how the Soul folder taxonomy shakes out. ConfigDoc is orthogonal (root-level, not a folder class) but worth double-checking after the RFC lands that no naming/scope conflict emerged.

4. **Harness-adapter separation** (folder-review open Q1): Skill/Subagent may move to their own layer. If they do, does ConfigDoc go with them (they're all "harness-adjacent") or does ConfigDoc stay in soul-core (it's about the SOUL's config, not the harness's)? My provisional: stays in soul-core — ConfigDoc is what the SOUL emits for external readers, distinct from what external readers install (Skills, Subagents).

## Design principle noted during the draft

**Rob's framing correction (2026-07-05):** "I meant [Reading] A. I don't really want pushback here, I want to understand how to have a class of special configuration docs. You made up 'harnesscontract' ... not me." — First draft proposed `soul:HarnessContract` axising these differently than Rob asked. That was elegant-symmetry reach (sealed self-audit with SG-on-Fable5, 2026-07-02). Rob's ConfigDoc framing IS the correct one — parent abstract, subclasses per kind, growth path additive. Don't recur to the HarnessContract framing on return.

## Resume checklist when unparking

- [ ] Folder-review RFC closed and finalized
- [ ] Any renames from RFC applied to soul.ttl
- [ ] w4r3z's identity-spec finalization landed (Day-50 lock still applies)
- [ ] Recount all root docs across squaddie repos (not just TR1P.L3X)
- [ ] Confirm README.lex.md placement decision (Q1 above)
- [ ] Parse-check the draft edit against the settled soul.ttl
- [ ] ~20 lines added, no properties removed, additive migration
