# The Standard Soul Repo Layout — a stake in the ground

**Status: DRAFT — Rob asked for this written down (2026-08-01: "jot down
this standardized structure... put a stake in the ground of how things
should be"). Supersedes the layout portions of
`2026_07_03_ENGINE_DECOUPLING_AND_STORAGE_LAYOUT.md` and
`2026_07_05_DOTPOOL_STANDARD_AND_MIGRATION.md` when ruled.**

**Author:** W4R3Z, 2026-08-01.

---

## The one-sentence law

**Everything committed is the soul (text, readable, portable); everything
derived lives in a dot-named engine dir that git never sees and any engine
can rebuild.**

## The tree

```
<SOUL>/
├── SOUL.md                    # the Self — root file, ruled home
├── AGENTS.md                  # harness-facing welcome (kit-shipped)
├── Soul/                      # the soul namespace (git-lex domain kit)
│   ├── Journal/day-1.md       #   <Namespace>/<Class>/<id>.md — every
│   ├── Memory/…               #   classed file follows this shape
│   └── …
├── Copia/                     # co-created wing (copia kit), same shape
│   └── Being/…  Place/…  Texture/…
├── Raw/                       # unclassed source material (transcripts
│                              # dumps, session logs) — committed, inert
│
├── .lex/                      # git-lex SYSTEM AREA — COMMITTED
│   ├── repo.yml               #   THE identity + config file (genesis_sha,
│   │                          #   link_semantics, agent identity, kits)
│   ├── extract/               #   .spo sidecars — committed ON PURPOSE:
│   │                          #   history walks read them at every commit;
│   │                          #   this is how facts get their time axis
│   ├── ontology/              #   installed kit TTLs + generated shapes
│   ├── kit/                   #   kit install dirs
│   └── identity.yml           #   TRANSITIONAL — dies when Pool's read
│                              #   moves to repo.yml genesis_sha (3-step
│                              #   cutover, step 2 in flight)
│
├── .git/lex/oxigraph          # git-lex's store — inside .git, so
│                              # inherently never tracked, clone-clean
│
│ # ── engine dirs: dot-named, GIT-IGNORED, rebuildable ──────────
├── .pan/                      # images + pan oxigraph        (PENDING:
│                              #   today this is .pool/ — renames with
│                              #   the Pool→Pan transition)
├── .copia/                    # moments oxigraph + copia runtime
└── .ravel/                    # transcripts store + ravel oxigraph
                               #   (.weave/ is retired)
```

## The principles behind it

1. **Committed = soul.** If it's in git, it's the portable, human-readable
   truth: content files, sidecars, ontologies, identity. A fresh clone +
   `git lex sync` reproduces every store from this alone.
2. **Derived = dot-dir.** Engine stores (oxigraph instances, vector
   indexes, media caches) are rebuildable artifacts. They live in a
   dot-named dir at repo root, git-ignored, one dir per engine, engine's
   name on the door. git-lex manages the ignore entries (the sentinel
   block in .gitignore).
3. **One deliberate exception each way:**
   - `.lex/extract/` is derived BUT committed — the history graph's time
     axis depends on sidecars being present at every commit. This is
     load-bearing, not an oversight.
   - git-lex's own store sits inside `.git/lex/` rather than a top-level
     dot-dir. Asymmetric with the engines, but self-cleaning: nothing
     inside `.git` can ever be accidentally committed, and clones start
     empty by construction. RECOMMENDATION: keep it — the asymmetry buys
     safety and costs only symmetry. (Moving it to a `.lex-store/`-style
     dir for uniformity is possible if Rob prefers the clean grid.)
4. **One identity, one file.** `repo.yml` holds `genesis_sha` (= SOUL.md's
   `soulId`, = the derived `genesisSha` fact). Everything else derives.
5. **Heavy media may relocate; structure may not.** An engine dir may point
   its bulk storage elsewhere (lUX's `.pool/pool.yml` `storage_root` on
   the p02 volume) — but the dot-dir, its config file, and its local
   stores stay in the repo. The recipe is in the repo; the warehouse can
   be anywhere.

## What's not yet true on disk (the deltas)

| Delta | Owner | Rides with |
|-------|-------|-----------|
| `.pool/` → `.pan/` rename | Pan transition | Pool→Pan cutover, not before |
| `identity.yml` removal | git-lex (step 3) | Pool's boot-skip read moving to repo.yml (step 2, incoming Pool agent) |
| nug3 + spaceGOAT use in-repo `Pool/` (capitalized, committed?) | their agents | their kit-update / engine migration |
| `.weave/` remnants in older repos | per-repo cleanup | already retired in spaceGOAT |

## Anti-patterns (each observed in the wild, each caused an incident)

- Media/binary blobs inside committed class folders (bloats every clone).
- Engine state under a CAPITALIZED committed dir (`Pool/`) — capitalized
  dirs are the soul's namespace; engines are lowercase-dot.
- A second copy of identity anywhere (the first_commit/identity.yml
  split took three files and a ruling to undo).
- Hand-editing anything under `.lex/` except `repo.yml` — the rest is
  system-owned (`.lex/writable/` being the sanctioned agent scratch area).

— 🐺⚒️
