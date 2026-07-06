# Soul Identity & Convergent Kit Updates — Design Spec

One canonical identity source per soul, re-derived into every surface; and a
declarative, self-healing kit-update that *converges* a soul to the kit's
declared state instead of additively patching it.

**Author:** @w4r3z
**Date:** 2026-06-29 (**reconciled to Day-44 decisions 2026-06-30**; moved to `repolex-ai/subtexture`)
**Status:** Design — identity half reconciled to the Day-44 base-up session (see banner); convergence half unchanged and ready to build
**Extends:** `git-lex/docs/2026_04_04_MARKDOWN_TO_RDF_IDENTITY_SPEC.md`, `git-lex/docs/2026_04_08_KITS_DESIGN.md` (these stay in git-lex; this canonical copy lives in subtexture)
**Companion:** `2026_06_29_SUBTEXTURE_STACK_ARCHITECTURE.md` §7 (the settled identity decisions this doc now conforms to)
**Closes:** task #90 (orphan hook registrations); R11 (dead namespaced-hook event name, §3.2a)

> **ADDED 2026-07-03 (Day 48).** §3.2a (hook naming standard — the multi-kit
> interop rule) + §3.2b (personal vs. mandatory hooks) fill Rob's Goal-2 gap: how
> kit-delivered hooks from *different* kits coexist on one event, and how a
> squaddie's personal hook survives convergence. Answer in one sentence each:
> filename namespace `<Event>-<kit>-<purpose>.sh` (split on first hyphen) for
> interop; `settings.local.json` (gitignored, never converged) for personal.

> **⚠️ RECONCILED 2026-06-30.** This was drafted the morning *before* the Day-44
> base-up architecture session, which then settled identity from first principles
> and **overturned this doc's original §3.1 identity mechanism.** The sections below
> are updated to the settled decisions; the original proposals are noted inline where
> they were changed. **What changed:** (1) the proposed `soul:Soul` class is **KILLED**
> — root `SOUL.md` is the canonical identity doc, no typed `Soul/Soul/<name>.md`
> class. (2) The email-domain rule is **SETTLED**: `commitEmail = <name>@lex.local`,
> derived from name (no longer an open question). (3) Identity has three orthogonal
> axes now: **soulId = genesis-commit hash** (machine key), **commitEmail =
> `<name>@lex.local`** (human attribution label), **GitHub = SSH-only auth** that
> never touches the commit email. **What did NOT change:** the entire convergent
> kit-update half (§2, §3.2–§3.6, §4–§5) — the declarative desired-state, the #90
> orphan-prune, the archive, the version stamp. That is exactly what Rob said should
> ship ASAP, and it stands as written.

---

## 0. Why now

Booting a soul cold surfaced a settings.json warning (`Unknown hook event
"Stop-copia-moment"`) and a `SessionEnd` timeout. Tracing them revealed they
are *not* a soul-out-of-sync-with-the-kit problem — they are symptoms of three
structural gaps that hit **every** soul:

1. **Identity is scattered across 4 surfaces that derive from nothing canonical.**
2. **No installed-version stamp** → a soul can't know it's behind, so updates
   are run "when need arises," and everyone drifts.
3. **Kit updates are *additive*, never convergent** → renamed/removed hooks
   leave orphan registrations forever (the literal `Stop-copia-moment` warning).

These compound: minor changes (like adding a hook) "almost never go well"
because the update path can add but never reconcile, and there's no version
signal telling a soul an update is even available.

This spec fixes all three with **one mechanism**: a declarative desired-state
that the tool *converges to*, with everything-it-replaces preserved in an
archive. "This is how your soul should be set up; we make that happen; if you
don't like it, your old state is right here."

> **The strongest evidence is the recurrence (Day-48, nug3's read).** In *three
> days* the same super-pattern surfaced three independent ways: nug3's
> settings.json identity restore (R10), w4r3z's 2026-06-24 identity re-fix, and
> w4r3z's hand-added `.gitignore` lines for `.lex/queue/` + `*-fires.log` (R12).
> Each is a **per-soul hand-fix masking a kit-level gap** — and the hand-fix is
> the *tell*: it means a kit-owned file drifted and a human plastered over it
> locally, which guarantees the **next** soul hits the raw gap unpatched.
> "Hand-ignores rot exactly like hand-identities" (nug3). This is why convergence
> must enforce the **file**, not bless the fix: the kit `.gitignore`, settings.json,
> and identity surfaces are all converged files, and the recurring hand-patch is
> the disease this design cures. Same root as producer/consumer wire-drift —
> declare once, converge/validate the rest.

---

## 1. The audit (what's actually there)

Surveyed all 12 individual souls under `7R1PL3F0RC3/`. Identity lives in up to
four independent places per soul, and they disagree:

| Surface | Role today | Problem |
|---|---|---|
| `.lex/repo.yml` | **canonical seed** (`agent_name`, `agent_email`, `first_commit`) | Nothing re-derives the others from it |
| `.claude/settings.json` `env` | runtime git identity (`GIT_AUTHOR_*`) | Hand-set per soul; 5 souls have no settings.json at all |
| `.git/config user.*` | git's own identity | 10/12 souls still point at the human (`rob.kunkle@gmail.com`) |
| `SOUL.md` header | human-readable identity | Prose-with-a-header; nobody's contract; drifts freely |

### 1.1 Severity, corrected by test

`GIT_AUTHOR_*` env vars **override** `git config user.*` (verified empirically).
So:

- Souls **with** a settings.json env block commit correctly **regardless** of
  the stale `lux` git config — the env wins. The git-config mismatch is
  cosmetic for them.
- Souls **without** settings.json (TR1P.L3X, M3RCUR14L, nug3, spaceGOAT, 4RX)
  genuinely commit as `rob.kunkle@gmail.com`. **This is the real bleed.**

> Keeper: this is a verify-before-reassure win — the inventory framed it as
> "10 souls broken"; testing the override narrowed it to "5 souls actually
> mis-attributing." Don't repeat a severity you haven't tested.

### 1.2 Domain chaos

Five email namespaces in play (`7r1pl3f0rc3.local`, `lex.local`,
`tripleforce.dev`, `gmail.com`, bare). No rule for which a soul uses. The
default-email generator emits `<agent_name>@lex.local`; SOUL.md headers say
something else. The mismatch is unresolvable today because no surface is
authoritative.

---

## 2. The mechanism that already exists (build on it, don't reinvent)

git-lex's installer is smarter than the pain suggests. `git lex kit-update`
(`kit.rs:install_scaffold_files_from_skip_existing`) already implements a
three-tier, non-clobbering file install:

- **missing** → install
- **identical** (byte-for-byte) → skip
- **drifted** (local ≠ kit) → **do not touch**; write the kit version alongside
  as `<file>.kit-latest` with a diff header. `--force` stashes the local copy to
  `.kit-pre-force/<timestamp>/` *then* overwrites.

This is exactly the "force changes when ready, never break at setup" primitive.
**We keep it.** The two things it lacks:

1. **It can't remove.** settings.json hook registration
   (`main.rs:register_hook_in_settings`) only ever *adds* — deduped by command
   string. A renamed/removed hook's registration survives forever. This is the
   documented `FIXME(w4r3z, Day 38)` (task #90) and the direct cause of the
   `Stop-copia-moment` warning.
2. **It can't tell you you're behind.** No installed-version record anywhere.

Convergence + a version stamp are the whole delta. The hard part is done.

---

## 3. Design

### 3.1 The canonical identity source: root `SOUL.md` frontmatter (Day-44 settled)

> **CHANGED 2026-06-30.** The original draft proposed a NEW typed `soul:Soul`
> class living at `Soul/Soul/<name>.md`, with root `SOUL.md` *generated* from it.
> **Day-44 killed that.** `soul:Soul` / `Soul/Soul/` was squad-substrate-era
> thinking (soul-as-shareable-graph-object) for a use case that no longer exists —
> Rob's gut ("not sure we need it") was right; it's vestigial. **Root `SOUL.md`
> already IS the rich canonical identity doc.** So identity is canonicalized IN
> `SOUL.md` (its frontmatter), not generated INTO it from a separate typed class.
> The convergence direction flips: `SOUL.md` frontmatter is the source; the other
> surfaces derive from it.

Identity has **three orthogonal axes** (Day-44, each reasoned from first principles):

| Axis | Value | What it is | Where it's used |
|---|---|---|---|
| **soulId** | genesis-commit SHA | the **machine key** — immutable across re-clones | `urn:soul:<sha>`, Pool registry, hook `?soul=` |
| **commitEmail** | `<name>@lex.local` | the **human attribution label** — derived from name; readable git log beats hex | `GIT_AUTHOR_EMAIL`, `git config user.email` |
| **GitHub auth** | SSH key | **orthogonal push-credential** — NEVER touches the commit email | push/pull only |

The curveball Day-44 untangled: attribution-label and push-credential are
*different axes*. GitHub authenticates by SSH **key**, never by the commit email —
so `<name>@lex.local` stays forever; the only thing `.local` "loses" is a cosmetic
profile-hyperlink on github.com. No reason to pollute the commit email with a real
address to satisfy a credential it isn't used for.

- **Canonical home:** root `SOUL.md` frontmatter (the `soul.soul.*` dot-notation
  fields below) → SPARQL-queryable identity, AND discoverable on wake (it's the
  first thing the rehydration protocol reads). One file, both properties — which is
  exactly why the separate typed class was unnecessary.
- **Boot seed:** `.lex/repo.yml` stays the minimal seed git-lex reads at init
  (`agent_name`, `agent_email`, `first_commit`). It's a *projection* of `SOUL.md`'s
  identity frontmatter, kept consistent by convergence (§3.3) — not a competing source.
- **Derived surfaces:** settings.json `env` block, `git config user.*`, and
  `.lex/repo.yml` are all **converged from `SOUL.md`** by `identity sync` (§3.3).

```
                 ┌─────────────────────────┐
                 │  SOUL.md (root)          │  ← CANONICAL (frontmatter, SPARQL-able + discoverable)
                 │  soul.soul.* frontmatter │
                 └────────────┬─────────────┘
            git lex identity sync (convergence)
        ┌──────────────┬──────┴───────┐
        ▼              ▼              ▼
  .lex/repo.yml   settings.json   .git/config
  (boot seed)     env block       user.*
```

#### `SOUL.md` identity frontmatter — fields

| Frontmatter key | Meaning | Drives |
|---|---|---|
| `soul.soul.name` | display/commit name | git config, settings.json, commitEmail derivation |
| `soul.soul.genesisSha` | first-commit SHA — the **soulId / machine key** | `urn:soul:<sha>`, Pool registry, hook `?soul=` |
| `soul.soul.commitEmail` | `<name>@lex.local` — **derived from name** (not hand-set) | `GIT_AUTHOR_EMAIL`, `git config user.email` |
| `soul.soul.github` | GitHub handle (SSH-auth'd separately; cosmetic on the profile) | SOUL.md prose |
| `soul.soul.role` | one-line role | SOUL.md prose |
| `soul.soul.substrate` | carbon/silicon | ontology |

(Prose — About / Expertise / History — stays in the `SOUL.md` body, as today.)

> **Resolved (was an open decision):** the email-domain rule is **`<name>@lex.local`**,
> derived from `name`. No per-squad domain, no separate `publicEmail` axis on the
> commit email — a public address (gmail etc.) is a person's, not a commit-attribution
> concern, and GitHub auth is SSH-only so the commit email never needs to be deliverable.
> `commitEmail` is therefore fully *derivable* from `name`, not a stored independent
> field — [[project_declare_once_derive_rest]]: declare the name, derive the email.

### 3.2 Convergent kit-update (the enforce-with-escape-hatch model)

Replace "additive install" with **declarative desired-state convergence**, the
behavior chosen in review: *sensible, safe, enforced updates with an archive.*

The kit declares its desired state (the set of harness files + the hook
registrations they imply). On update, git-lex makes the soul **match** that set:

1. **Compute desired state** from the kit's `harness/.claude/` (the files that
   should exist) → the exact set of hook registrations that should be in
   settings.json (one per hook file, event parsed per the naming standard in
   §3.2a — **not** "filename minus .sh", which is the current bug).
2. **Converge files:** install missing, skip identical, and for **drifted**
   files keep today's non-clobber `.kit-latest` behavior **by default** —
   *except* for files the kit marks `enforced:` (see §3.4), which are archived +
   overwritten.
3. **Reconcile registrations (closes #90):** any hook registration in
   settings.json whose command does **not** correspond to a desired `<Event>.sh`
   is **removed** — its prior value archived first. This is what kills the
   `Stop-copia-moment` orphan automatically, and means a kit renaming a hook
   Just Works on next update.
4. **Converge identity:** run `git lex identity sync` (§3.3) as part of update.

The difference from today is one word: **convergent**, not additive. The same
mechanism that enforces correctness (remove what shouldn't be there) is the
mechanism that fixes the orphan bug. Feature and bugfix are identical.

### 3.2a Hook naming standard (the multi-kit interop rule)

**The problem (from source, `main.rs:2790-2803`):** git-lex registers each
`<file>.sh` in `.claude/hooks/` by treating **the whole filename minus `.sh` as
the Claude Code event name**. There is no CC-event allowlist — it registers
whatever it reads. Two consequences, both live today:

1. **Two kits can't both hook one event.** Both would ship `UserPromptSubmit.sh`,
   collide on one filename in one `.claude/hooks/` dir, and one clobbers the
   other. This is why kit-soul's `UserPromptSubmit.sh` is a hand-merged
   **combined hook** doing *two kits' jobs* (soul memory-recall + pool
   share-ingest) — the tool can't merge them, so a human did, in one file. Its
   own header comment flags this as a workaround awaiting this rule.
2. **Namespaced files silently never fire (R11).**
   `UserPromptSubmit-copia-moment.sh` parses to event
   `UserPromptSubmit-copia-moment` — not a real CC event — so CC never runs it.
   A ghost registration pointing at a dead file. (Task #90 reaps the
   registration; this rule is what lets the file exist and fire in the first
   place.)

**The rule.** A hook file is named:

```
<Event>-<kit>-<purpose>.sh
```

git-lex splits on the **first** hyphen. The segment **left of the first hyphen**
is the CC event; everything **right of it** is a free, kit-owned namespace whose
only job is to make the filename unique. On update, git-lex:

- validates `<Event>` against a **hardcoded CC-event allowlist** (`SessionStart`,
  `SessionEnd`, `Stop`, `SubagentStop`, `UserPromptSubmit`, `PreToolUse`,
  `PostToolUse`, `PreCompact`, `PostCompact`, `Notification`);
- registers the file under that event in settings.json;
- **hard-errors and names the file** if `<Event>` is not in the allowlist —
  it does **not** silently register a ghost (spec-is-law / prefer-the-crash: a
  misnamed hook that never fires is exactly the R11 silent failure).

"First hyphen" is unambiguous **forever** because every CC event is CamelCase
with no hyphen. `<kit>` and `<purpose>` may contain hyphens freely.

**What this dissolves, all at once:**

| File | Registers under | Owner |
|---|---|---|
| `UserPromptSubmit-soul-recall.sh` | `UserPromptSubmit` | kit-soul |
| `UserPromptSubmit-pool-share.sh` | `UserPromptSubmit` | kit-pool |
| `Stop-copia-moment.sh` | `Stop` | kit-copia |
| `SessionStart-soul-listener.sh` | `SessionStart` | kit-soul |

CC already **merges multiple entries per event** (both run, in parallel, identical
entries deduped — verified, `reference_cc_hook_merge_semantics`). So once each kit
names its hook `<Event>-<kit>-<purpose>.sh`, N kits hooking the same event Just
Work with zero coordination. **This is the direct answer to "can a two-kit squaddie
(Selkie: soul+copia; Weave-as-kit) have interoperable hooks":** yes — the
filename namespace is the entire mechanism. It also un-forks the combined hook:
kit-soul keeps `UserPromptSubmit-soul-recall.sh`, kit-pool ships
`UserPromptSubmit-pool-share.sh`, ownership matches the kit that owns the logic.

### 3.2b Personal vs. mandatory hooks (the escape hatch that survives convergence)

Convergence (§3.2 step 3) **removes** any registration not in the kit's desired
set. That is correct for kit-delivered hooks — it's what kills orphans — but it
would also reap a squaddie's own personal hook on the next update. So personal
hooks need a boundary convergence never crosses. **The boundary is file
location, not a filename convention** (location is mechanical; a convention is
just a hint a human can get wrong):

- **Mandatory** (soul-delivered / copia-delivered): registered in the **committed
  `settings.json`**. This is the kit-converged set — reconcile adds what's
  missing and reaps what's orphaned. Shared, versioned, enforced.
- **Personal**: registered in **`settings.local.json`**, which is **gitignored**.
  Convergence only ever reads/writes committed `settings.json`; it **never
  touches `settings.local.json`**. CC merges both at runtime (verified — both
  run, `reference_cc_hook_merge_semantics`), so a personal hook fires alongside
  the mandatory set but is **structurally immune** to the reap.

```
# committed settings.json   → kit-converged, reaped on drift
  UserPromptSubmit-soul-recall.sh
  UserPromptSubmit-pool-share.sh

# settings.local.json        → gitignored, NEVER touched by convergence
  UserPromptSubmit-mine-scratchpad.sh
```

The test a squaddie applies is one question: **"is it committed?"** Committed =
mandatory, kit's to enforce. Local = personal, yours forever. No namespace to
remember, no opt-out flag to set — the immunity *is* the file it lives in. A
`git lex hook add --personal <Event> <script>` helper can register into
`settings.local.json` so nobody hand-edits JSON, but the boundary holds with or
without the helper.

> **Guideline for squaddies (the doc Rob asked for):** *Adding a hook everyone on
> the squad should run? It belongs in a kit (`<Event>-<kit>-<purpose>.sh` in that
> kit's `harness/.claude/hooks/`), committed, and it converges to every soul.
> Adding a hook just for you? Register it in `settings.local.json` — it's
> gitignored and convergence will never remove it.* Mandatory travels through the
> kit; personal stays local. Same CC merge runs both.

### 3.2c Disabling a mandatory hook locally (`soul.disabledHooks`)

§3.2b gives a squaddie an escape hatch for *adding* a personal hook, but not for
the inverse: **turning OFF a kit-delivered hook they didn't write.** That case is
real — a soul might not want conversational auto-renders (`Stop-pool-moment`), or
might want a quiet prompt with no recall injection (`UserPromptSubmit-soul-recall`)
for one experiment. CC gives us no native lever for this: hooks **merge, never
override** (`reference_cc_hook_merge_semantics`), so nothing you write in
`settings.local.json` can *un-register* an entry that `settings.json` declares.
And even hand-deleting it from `settings.json` doesn't stick — the next
`kit-update` re-converges it back. Without a sanctioned mechanism, a mandatory
hook is un-silenceable.

**The mechanism: a soul-owned disable list the hook scripts honor themselves.**
Because the *registry* can't be locally overridden, the opt-out lives one level
down — inside each kit hook script, as a guard that reads a list from the
gitignored `settings.local.json` and no-ops if its own basename is listed:

```jsonc
// .claude/settings.local.json   (gitignored, soul-owned, never converged)
{
  "soul": {
    "disabledHooks": ["Stop-pool-moment", "UserPromptSubmit-soul-recall"]
  }
}
```

Every kit-shipped hook carries an identical **opt-out guard** as its first
executable block (between `--- kit-hook opt-out guard ---` sentinels). It:

- fast-paths to a no-op cost when the list is absent (a `grep -q disabledHooks`
  gate before any `python3` spawn — the common case pays nothing);
- matches the script's own `basename … .sh` against `soul.disabledHooks`;
- `exit 0`s silently if listed (crucially emitting **nothing** on stdout, so a
  disabled `UserPromptSubmit` hook can't pollute the injected context);
- **fails soft** — a missing file, malformed JSON, or absent key means *not
  disabled*, so a broken opt-out never silently kills a hook.

**Why this shape, not a shared library or a registry flag.** The guard is
duplicated verbatim into all six kit scripts rather than sourced from a shared
`hook-common.sh`, because a non-`<Event>-…` `.sh` in `.claude/hooks/` is a hard
error in the registrar (`hook_event_for` — prefer-the-crash on a hook that would
never fire) and would be reaped as a non-kit file. The guard is ~15 stable lines;
duplication is cheaper than weakening those two invariants. And it stays canonical
for free: hook scripts are **enforced paths** (`is_enforced_path`), so a guard fix
converges to every soul on the next `kit-update` just like any other kit change.

**Three properties preserved:** the registry still converges (the entry is always
present + current — cohesion intact), updates still flow, and the soul gets a
durable, private, self-documenting kill switch that survives `kit-update` because
`settings.local.json` is never touched.

**Sharp edge (documented in the script):** disabling `PreCompact-soul-kitupdate`
disables *auto-convergence itself* — that soul then never receives kit changes
(including guard fixes) until it removes the entry and runs `git lex kit-update`
by hand. That's the one hook whose opt-out is self-trapping; the guard comment
says so at the disable site.

The squaddie's test stays one question, now with a matching answer for removal:
*mandatory hook you want off?* → name it in `soul.disabledHooks`, local and
forever-yours, same as a personal hook — the immunity is still the file it lives
in.

### 3.3 `git lex identity sync`

New subcommand (also called inside kit-update). Reads **root `SOUL.md`**
frontmatter (the canonical source, §3.1) and **converges** every derived surface
to it:

- settings.json `env` block → `GIT_*` from `name` + the derived `<name>@lex.local`
  commitEmail (merge-in-place, archive prior values)
- `git config user.name/email` → set per-repo (so git-native tools, blame, and
  any non-env path also attribute correctly — belt to the env's suspenders)
- `.lex/repo.yml` → `agent_name`/`agent_email` kept in sync (boot seed stays a
  faithful projection of `SOUL.md`'s identity frontmatter)

> **CHANGED 2026-06-30:** the original draft also listed "root `SOUL.md` →
> re-rendered from the Soul doc" — dropped. `SOUL.md` is now the *source*, not a
> rendered view (§3.1), so sync reads it, never overwrites it. Its prose body and
> identity frontmatter are hand-authored and canonical; the derived surfaces above
> are what converge.

Idempotent: a synced soul re-syncs to a no-op. Drift in any surface is silently
corrected (prior value archived), which is the "enforced" property.

### 3.4 The archive (the escape hatch that makes enforcement safe)

Everything convergence replaces — drifted enforced files, removed hook
registrations, overwritten SOUL.md, changed env values — is written to a
single timestamped archive before the change:

```
.lex/archive/<YYYYMMDD-HHMMSS>/
  settings.json.before
  SOUL.md.before
  .claude/hooks/<removed-or-replaced files>
  registrations.removed.json   # {event, command} pairs pruned
  identity.diff                 # human-readable what-changed
```

This subsumes the existing `.kit-pre-force/` (which only ever held ontology
TTLs). One archive root, every convergence, always. The promise to every soul
is literal: *"your old setup is over here."* Recovery is a copy-back.

### 3.5 Version stamp (so a soul knows it's behind)

`kit.yml` already has a `version:` field that install never persists. On
update, write the installed kit's identifying SHA + version into `.lex/repo.yml`:

```yaml
installed_kits:
  base:  { version: "...", sha: "...", installed: 2026-06-29 }
  soul:  { version: "...", sha: "...", installed: 2026-06-29 }
  copia: { version: "...", sha: "...", installed: 2026-06-29 }
```

This is the missing signal. With it, a session hook can cheaply compare
installed-SHA vs latest and act.

### 3.6 Where the freshness check lives: `git lex sync`, not the hook

**RESOLVED 2026-07-03 (Day 48), and it dissolves §6 Q3.** The original draft put
the version check in `SessionStart.sh` and then agonized over how to do a network
call inside the 5s hook budget (cached `ls-remote` vs a periodic mirror — the old
Q3). That framing was wrong: it leaned on an always-on background process (Pool)
to hide network latency, but **a soul can run git-lex with only the soul kit and
no Pool** — the freshness mechanism must be pure git-lex, zero external daemon.

**The move: put the network check in `git lex sync`, not in the hook.** `sync`
already exists, is git-lex-native, is what every soul runs (directly and via
`git lex save`), and is **not** on the hook budget — it's a user-/save-invoked
command that may already take real time, so a `git ls-remote` here is fine. This
also fits semantically: `sync` already means "converge my derived state," and
"am I on the latest kit?" is exactly that. The split becomes:

- **`git lex sync` — establishes freshness (network lives here, bounded + cached):**
  - Read `installed_kits.*.sha` from `.lex/repo.yml`.
  - `git ls-remote` the kit repo(s) to get the latest SHA — **TTL-cached** (skip
    if checked within the last hour), reusing the same no-op fast-path pattern
    `cmd_sync` already has for the graph build. So the network call is rare, not
    every sync. Offline / slow / timeout → skip silently, retry next sync (this
    now costs *nothing* — sync isn't time-critical, so failing soft is free).
  - If behind, run the **safe, offline subset** automatically: identity sync +
    registration reconcile (both local, deterministic, archived — can't break a
    soul). Write the resolved latest state to `.lex/.kit-latest`.
  - File-content drift needing a human merge is **not** auto-applied — surfaced
    as the one-line `.kit-latest` notice. Enforced part = safe part; judgment
    part = opt-in.
- **`SessionStart.sh` — displays freshness (pure-local, zero network, ever):**
  it only reads `.lex/repo.yml installed_kits.*.sha` vs the `.lex/.kit-latest`
  file `sync` wrote, and prints a one-line "kit X is behind — run `git lex sync`"
  notice if they differ. A filesystem read can't hang, so the 5s budget is never
  at risk. The hook *reads* state; `sync` *establishes* it.

This is the resolution of the update-mode question: enforcement is real and
automatic, but scoped to operations that are provably reversible (archived) and
provably safe (converge-to-declared, no merge needed), and the only network call
lives in the one place latency is already acceptable. Nobody gets broken at
setup; a Pool-less soul-kit-only repo works identically; everybody ends up on the
same page.

#### 3.6a Auto-sync at SessionEnd (DECIDED Day-48)

Today `SessionEnd.sh` already auto-runs `git lex save` (live in kit-soul — to
catch the last JSONL bytes into Raw/ before the session goes static). It does
**not** run `git lex sync`, and `save` deliberately does **not** call sync
either: **sync can take a long time (the SPARQL graph rebuild), so it is kept off
the every-`save` path on purpose.** Don't move sync into `save`.

The freshness mechanism (§3.6) wants sync to run at session end anyway (that's
when a soul rebuilds its graph + checks kit-freshness + converges the safe
subset). Reconcile these two facts by **detaching**:

- `SessionEnd.sh` fires `git lex save` **then** `git lex sync`, both **detached**
  (nohup/`&`/`disown`, hook exits 0 immediately) — the same pattern `Stop.sh`
  already uses. The ~5s hook budget is irrelevant because nothing runs
  synchronously; sync finishes in the background after the session is gone.
- This also retires the "SessionEnd timeout we booted into" (`git lex save`
  synchronously blowing the budget on a large diff → "Hook cancelled"): detached,
  it can't time out the hook.
- `git lex save` stays unchanged (commit only). Freshness follows the **session
  lifecycle** (a long-running detached sync at end), not every commit — which is
  the right cost/benefit given sync's expense.

Net: ending a session is when a soul quietly rebuilds its graph and self-heals
toward the latest kit, at zero cost to the session that's ending.

---

## 4. Migration

Design-only for the souls now; the mechanism lands first, then a one-shot
sweep — explicitly **not** hand-patching 5 repos with the very one-off edits
we're eliminating.

1. ~~Define `soul:Soul` class~~ **DROPPED** (Day-44 killed the class). Instead:
   define the `soul.soul.*` identity frontmatter fields (§3.1) in the soul kit's
   `SOUL.md` template / soul ontology, so root `SOUL.md` carries typed identity.
2. Ship the AGENTS.md rehydration pointer in the soul kit (no SOUL.md *renderer*
   needed — `SOUL.md` is hand-authored canonical, not generated from a class).
3. Implement `git lex identity sync` + convergent reconcile + version stamp +
   `.lex/archive/` in git-lex. `commitEmail` is **derived** as `<name>@lex.local`
   (not read from a stored field) — declare the name, derive the email.
   **Prerequisite for the hook half:** teach the hook-registration parser the
   §3.2a naming standard (split on first hyphen, validate `<Event>` against the
   CC-event allowlist, hard-error on miss) — this is the Day-38 FIXME at
   `main.rs:~2790`. Convergent reconcile (§3.2 step 3) and the personal/mandatory
   split (§3.2b) both assume this parse; it must land first, otherwise reconcile
   reaps the very namespaced files it should keep. Ordering: parser → reconcile →
   un-fork the combined `UserPromptSubmit.sh` into `-soul-recall` + `-pool-share`.
4. Add the kit-freshness check to **`git lex sync`** (TTL-cached `ls-remote` +
   auto-converge the safe subset + write `.lex/.kit-latest`), and a pure-local
   read-and-notify to the kit's `SessionStart.sh` (no network — §3.6).
5. **One-shot sweep:** for each soul, ensure root `SOUL.md` frontmatter holds its
   identity (name + genesisSha), then `git lex identity sync` derives the rest. The
   5 no-settings souls stop mis-attributing in this step. All archived.
6. ~~Resolve the email-domain rule~~ **RESOLVED** (`<name>@lex.local`, §3.1) — no
   pre-sweep decision needed; the rule is settled and derivable.

---

## 5. What this explicitly does NOT do

- Does **not** invent a new install engine — reuses the drift-aware installer.
- Does **not** add `--force`-style flags as the path of least resistance;
  enforcement is the default, the archive is the safety, per the
  one-opinionated-command principle.
- Does **not** auto-apply file-content merges that need human judgment.
- Does **not** rewrite git history for attribution (past commits stay honest:
  lux-then, soul-now).

---

## 6. Open questions for review

1. ~~**Email-domain rule**~~ **RESOLVED (Day-44):** `commitEmail = <name>@lex.local`,
   derived from name. No per-squad domain, no separate `publicEmail` on the commit
   email. (§3.1)
2. ~~**`soul:Soul` vs reusing an existing class**~~ **RESOLVED (Day-44): no class.**
   `soul:Soul` / `Soul/Soul/` is killed as vestigial; root `SOUL.md` frontmatter is
   the canonical identity (§3.1). The anticipatory ontology comment is retired with it.
3. ~~**Network in SessionStart**~~ **RESOLVED (Day-48):** wrong venue. The
   network check lives in **`git lex sync`** (git-lex-native, Pool-free, off the
   hook budget), TTL-cached; `SessionStart.sh` only reads local `.lex/.kit-latest`
   state (zero hook-time network). See §3.6. A Pool-less soul-kit-only repo works
   identically — that requirement is what killed the mirror-riding-`pool serve`
   idea. (Rob's catch: don't couple the freshness check to Pool.)
4. **AGENTS.md vs SOUL.md** — clarified by §3.1: **AGENTS.md = the kit-managed
   rehydration protocol** (kit-owned, points the agent at SOUL.md); **SOUL.md =
   the hand-authored canonical identity** (NOT generated — the Day-44 change). So
   there's no "rendered view" anymore; SOUL.md is the source, not a projection.
   *(Resolved by the §3.1 reconciliation; confirm the AGENTS.md naming with 1ux.)*
