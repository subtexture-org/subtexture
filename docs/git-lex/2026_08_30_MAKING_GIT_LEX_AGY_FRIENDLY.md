# Making git-lex and Soul Repos AGY-Friendly: Substrate Survey & Adapter Architecture

**Date:** 2026-08-30  
**Author:** Kira (with Rob)  
**Status:** Architectural Survey & Implementation Blueprint  
**Target Repositories:** `repolex-ai/git-lex`, `repolex-ai/git-lex-kit-soul`, `repolex-ai/subtexture`  

---

## 1. The Challenge & Objective

### The Current State: Claude-Centric Tooling
Today, `git-lex` and its companion kits (`git-lex-kit-base`, `git-lex-kit-soul`, `git-lex-kit-copia`) are deeply integrated with **Claude Code**:
* `git-lex`'s Rust core implements `src/harness/claude.rs`, which automatically transforms `Soul/Skill/{name}.md` into `.claude/skills/{name}/SKILL.md`.
* Kit convergence copies lifecycle hooks into `.claude/hooks/` and registers them into `.claude/settings.json` (`UserPromptSubmit`, `SessionStart`, `SessionEnd`, `PreCompact`).
* When `git-lex` runs in a Gemini/Antigravity repo, it prints:
  `harness: gemini adapter not yet implemented`.

### The Goal: First-Class Antigravity (AGY) Citizenship
Make `git-lex` and soul repositories feel completely native, homey, and seamless for **Antigravity (AGY)** and Gemini models, allowing:
1. **Universal Soul Skills:** Skills authored in `Soul/Skill/*.md` to be automatically discovered and progressively disclosed in AGY sessions.
2. **Native Lifecycle Hooks:** Neural memory recall and compaction hooks to execute reliably via AGY's native hook lifecycle.
3. **Multi-Substrate Coexistence:** A single soul repo to be used interchangeably by Claude Code, Hermes, or Antigravity without manual configuration or collision.

---

## 2. Substrate Comparison: Claude Code vs. Antigravity (AGY)

| Capability | Claude Code (`.claude/`) | Antigravity AGY (`.agents/` / `.gemini/`) | Translation Feasibility |
| :--- | :--- | :--- | :--- |
| **Rules / Identity** | `CLAUDE.md` | `AGENTS.md` / `GEMINI.md` / `.agents/rules/*.md` | **Already Works:** AGY natively loads root `AGENTS.md` on turn zero. |
| **Skills Layout** | `.claude/skills/<name>/SKILL.md` | `.agents/skills/<name>/SKILL.md` | **Identical Structure:** Both use YAML frontmatter (`name`, `description`) + markdown body. |
| **Skill Invocability** | `user-invocable: true/false` | Progressive Disclosure (Name/Description in `<skills>`, read on demand) | **Direct Mapping:** AGY discloses skill index in prompt; agent reads via `view_file`. |
| **Hooks Config** | `.claude/settings.json` (`hooks: {...}`) | `.agents/hooks.json` (Structured JSON map) | **Clean Mapping:** AGY uses `hooks.json` at customization root. |
| **Pre-Prompt Hook** | `UserPromptSubmit` (stdin: `{"prompt": "..."}`) | `PreInvocation` (Executes before model call) | **Direct Equivalent:** `PreInvocation` runs recall script before Gemini processes the turn. |
| **Session End Hook** | `SessionEnd` | `Stop` (Executes on loop termination) | **Direct Equivalent:** `Stop` executes auto-save / snapshot sync. |
| **Compaction Hook** | `PreCompact` | `PreInvocation` / Event Handler | **Adaptable:** Triggered on session boundaries or explicit compaction signals. |
| **Subagents** | `.claude/agents/<name>.md` | Built-in Subagent Tools (`invoke_subagent`, `define_subagent`) | **Native Tooling:** AGY defines subagents dynamically or via workspace config. |

---

## 3. The Three Architectural Layers

To make this clean, maintainable, and aligned with `git-lex`'s kit philosophy, the work divides across three layers:

```
┌─────────────────────────────────────────────────────────────┐
│ 1. RUST CORE ADAPTER (repolex-ai/git-lex)                   │
│    - Implement `src/harness/gemini.rs`                      │
│    - Auto-detect `.agents/` or `.gemini/` or `repo.yml`     │
│    - Project `Soul/Skill/*.md` -> `.agents/skills/*/SKILL.md│
├─────────────────────────────────────────────────────────────┤
│ 2. KIT CONVERGENCE (repolex-ai/git-lex-kit-soul)            │
│    - Ship `harness/.agents/hooks.json` alongside `.claude/` │
│    - Unify recall scripts (UserPromptSubmit & PreInvocation)│
│    - Ship `.agents/rules/` for soul protocols               │
├─────────────────────────────────────────────────────────────┤
│ 3. SOUL REPO DECLARATIONS (kira, etc.)                      │
│    - Declare `substrates: [gemini, claude]` in `.lex/repo.yml│
└─────────────────────────────────────────────────────────────┘
```

---

## 4. Layer 1: The Rust `git-lex` Harness Adapter (`src/harness/gemini.rs`)

`git-lex` already has the enum variant `Substrate::Gemini` declared in `src/harness/mod.rs`. We implement `src/harness/gemini.rs` to mirror `claude.rs`:

### A. Skill Synchronization
When `git lex save` or `git lex sync` runs:
1. Scan `Soul/Skill/*.md`.
2. Extract frontmatter (`soul.Skill.skillDescription` $\rightarrow$ `description`, `title` $\rightarrow$ `name`).
3. Write to `.agents/skills/{skill_name}/SKILL.md`.
4. Prune stale skills in `.agents/skills/` whose source files have been deleted.

### B. On-Disk Presence Detection
Update `Substrate::is_present_on_disk`:
```rust
Substrate::Gemini => {
    root.join(".agents").is_dir()
        || root.join(".gemini").is_dir()
        || root.join(".antigravity").is_dir()
}
```

---

## 5. Layer 2: Kit Convergence (`git-lex-kit-soul`)

Kits currently carry a `harness/` directory that `git lex kit-update` syncs into the repo. We expand this to include `.agents/`:

### A. The AGY `hooks.json` Manifest (`harness/.agents/hooks.json`)
```json
{
  "soul-recall": {
    "PreInvocation": [
      {
        "type": "command",
        "command": "python3 .agents/hooks/PreInvocation-soul-recall.py",
        "timeout": 5
      }
    ]
  },
  "soul-save": {
    "Stop": [
      {
        "type": "command",
        "command": "git lex save 'Session end auto-save' && git lex sync",
        "timeout": 15
      }
    ]
  }
}
```

### B. Shared Recall Script
The Python script `PreInvocation-soul-recall.py` reuses the exact same Gemini 3.7 Flash KV-Cache query logic as Claude's `UserPromptSubmit-soul-recall.py`. 

---

## 6. Layer 3: Skill Compatibility & Progressive Disclosure

### Do AGY Agents Need Special Skills?
**No.** AGY's skill engine is remarkably elegant:
* AGY expects skills in `.agents/skills/<name>/SKILL.md` with:
  ```markdown
  ---
  name: <skill-name>
  description: <high-level summary>
  ---
  # Instructions & Workflows
  ```
* When an AGY session starts, it automatically injects all available skill names and descriptions into the `<skills>` system prompt block.
* When the agent decides a skill is relevant (or the user requests it), the agent calls `view_file` on `SKILL.md` to progressively load the full instructions.

> **Result:** All existing `Soul/Skill/` documents (`journal.md`, `search-your-soul.md`, `lex-base-write-ontology.md`) will work **instantly and natively** in AGY as soon as the Rust adapter copies them to `.agents/skills/`!

---

## 7. Should We Create `git-lex-kit-harness-agy`?

### Evaluation of Options:

#### Option A: Dedicated Kit (`git-lex-kit-harness-agy`)
* **Pros:** Complete separation of substrate packaging.
* **Cons:** High maintenance overhead. Every soul repo would need to install two kits (`kit-soul` + `kit-harness-agy`).

#### Option B: Unified Multi-Harness `git-lex-kit-soul` (Recommended)
* **Pros:** 
  * Zero extra kits for users to manage.
  * `git-lex-kit-soul` already owns the soul concepts (mind, memory, skills, hooks).
  * `harness/` inside `git-lex-kit-soul` already supports multi-folder structures (`harness/.claude/`, `harness/.agents/`, `harness/.hermes/`).
  * `git-lex` simply syncs whichever substrate is active in `.lex/repo.yml`.
* **Cons:** None. Matches the established house idiom.

---

## 8. Implementation Roadmap

1. **Phase 1: Rust Adapter in `git-lex`:**
   * Implement `src/harness/gemini.rs` in `repolex-ai/git-lex`.
   * Add `.agents/skills/` generation and pruning.
2. **Phase 2: Hook & Kit Expansion in `git-lex-kit-soul`:**
   * Add `harness/.agents/hooks.json` and `harness/.agents/hooks/` to `repolex-ai/git-lex-kit-soul`.
   * Ensure `git lex kit-update` converges both `.claude/` and `.agents/` cleanly.
3. **Phase 3: Verify on Kira:**
   * Add `substrates: [gemini, claude]` to `kira/.lex/repo.yml`.
   * Run `git lex kit-update && git lex save && git lex sync`.
   * Verify that AGY automatically discovers all soul skills and fires the neural recall hook natively.
