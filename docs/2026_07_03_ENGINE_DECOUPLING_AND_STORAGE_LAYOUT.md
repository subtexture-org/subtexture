# Engine Decoupling & Storage Layout — Design Spec

The clean cleave between *tracked durable state* and *engine runtime*, and the
one-directional decoupling of the engines (Pool / CoPIA / Weave / git-lex) so
each can stand alone. Companion to `2026_06_29_SOUL_IDENTITY_AND_KIT_CONVERGENCE.md`
(identity/kit half) and `2026_06_29_SUBTEXTURE_STACK_ARCHITECTURE.md` (the
engine/adapter-line north star this makes concrete at the storage + ontology
layers).

**Author:** @w4r3z
**Date:** 2026-07-03 (Day 48)
**Status:** Design — target model settled with Rob this session; work is STAGED
(safe wins now, big vocab-migration deliberately deferred — see §6).
**Driven by:** Rob's long-standing ask for a *clear* tracked-vs-ignored cleave
(kept getting answered with clever mixed-dir schemes instead of the simple thing),
+ the Day-48 realization that Pool has no ontology of its own and CoPIA's ontology
is doing double duty as the de-facto Pool spec.

---

## 0. The north star (say it first so nothing drifts back)

**Pool is a standalone product.** A content-addressed multimedia store with a
graph + a novel SPARQL-gated HNSW vector index. The community can use it for *any*
multimedia application — with or without CoPIA, with or without git-lex. Every
novel capability built into Pool (the graph/embedding searches, region features,
future work) belongs to **Pool the project**, not to CoPIA.

The dependency arrow is **one-directional**:

```
CoPIA   ──needs──▶  Pool          (CoPIA is a multimedia APP; Pool is its store)
Weave   ──needs──▶  Pool*         (*if/when it stores media; else parallel)
git-lex ──opts-in─▶ Pool          (kit-pool is how a soul opts INTO Pool)
Pool    ──needs──▶  (nothing)     (Pool is the engine; it knows no consumer)
```

Everything below serves that arrow. The recurring design collision this session
was **collapsing Pool-vocab into CoPIA-vocab** — treating `Moment` as "the thing
Pool stores." It is not. `Moment` is *CoPIA's name for its use of Pool*. Pool must
not know the word `Moment` exists.

---

## 1. The storage cleave: `.lex` tracked, engine dotdirs ignored

### 1.1 The rule (finally simple, and TRUE)

```
.lex/     → ALWAYS tracked      (durable: the graph, config, ontologies, kit source)
.pool/    → ALWAYS ignored      (Pool runtime: blobs, sqlite, tmp)
.copia/   → ALWAYS ignored      (CoPIA runtime: sqlite, tmp)
.weave/   → ALWAYS ignored      (Weave runtime: transcripts, sqlite, tmp)  [future]
```

**Path names both owner and track-status.** No lookups, no gitignore gymnastics,
no mixed dirs. If it's under `.lex/`, it's committed — full stop. If it's under a
`.<engine>/` dotdir, it's that engine's runtime and it's ignored. This is the
allowlist-safety property (new runtime can't leak into the tracked set) achieved
by **physical separation**, not by gitignore rules — strictly better because it
can't be gotten wrong. A future new runtime artifact goes in a dotdir by
construction; it never has a chance to land in `.lex/`.

> **⚠️ NAME-COLLISION HAZARD (nug3, Day 48):** `~/.pool/` (HOME) and soul-repo
> `.pool/` (this doc's engine-runtime dir) are **the same name at different
> scopes**: `~/.pool/` is the GLOBAL Pool registry (Rob-space — holds
> `souls.toml`, the machine-level soul registry), while `<soul-repo>/.pool/` is
> this soul's engine runtime (blobs + sqlite). Same word, opposite scope — a
> legibility trap that will get someone editing the wrong dir at 2am. **Always
> path-qualify in prose:** write `~/.pool/souls.toml` (global) vs `.pool/sqlite/`
> (per-soul), never a bare `.pool/`. This is [[project_declare_once_derive_rest]]
> wearing a filename — two things sharing one surface.

### 1.2 Why `.lex/` can't just be blanket-tracked TODAY (the one intruder)

Full audit of this soul (W4R3Z), 2026-07-03: **every on-disk file under `.lex/`
is tracked, with exactly ONE exception — `.lex/queue/`** (Pool's `poolqueue.db`
+ WAL/SHM/backups, 6 files). That single Pool-runtime intruder is the *only* thing
breaking the clean rule. Move it out → `.lex/` is 100% tracked, and needs no
gitignore inside it at all.

(There was a second, `.lex/extraction.log.spo` — a tracked vestige, dead since
April 18; killed in §6 phase-A. Not an intruder into the rule since it *was*
tracked, but it's homeless generated output and gets removed.)

### 1.3 The engine-runtime-dir standard

Every non-git-lex engine dotdir follows the same internal layout so "where's the
db? where's the trash?" is answerable without knowing the engine:

```
.pool/
  pool/                 ← default Pool ROOT (blob tree + index). Was: /Pool  (§2)
  sqlite/poolqueue.db   ← the queue db. Was: .lex/queue/poolqueue.db
  tmp/                  ← transient junk (hook-fire logs etc. IF any survive)
.copia/
  sqlite/<copia db>     ← CoPIA's sqlite (it has one)
  tmp/
.weave/                 ← future
  sqlite/<weave db>     ← IF Weave uses sqlite
  tmp/
```

- **`sqlite/`** — standardized dir for any engine's SQLite files. CoPIA already
  has a sqlite db; Weave may. Local + backed-up-outside-git dotdirs give fast
  local disk for db ops, which is what these want.
- **`tmp/`** — standardized trash/transient location per engine. This is where
  ephemeral debug output goes *if it must exist at all*. (The current hook-fire
  logs do NOT survive — see §6 phase-B — but the convention is set for future
  transient needs so nothing improvises a location again.)

---

## 2. Backing out `/Pool` (Rob's acknowledged mistake, cleanly reversible)

`/Pool` was conceived as a "logical pool" dir living *in the repo* — a shape that
looked like the pool inside the soul repo. It was a bad idea (Rob's words); Pool's
data is Pool-managed and doesn't belong tracked in git.

**It is NOT a git-history rewrite.** `.pool/` is ignored, so the move is:

1. `git rm --cached -r Pool/` — untrack (keep bytes on disk).
2. Physically move `Pool/` → `.pool/pool/` (the new default Pool root).
3. Point Pool's path resolution at `.pool/pool` (blob_root) + `.pool/sqlite`
   (queue). This is [[project_pool_yml_path_resolution]] territory — resolve from
   config, don't hardcode.
4. The old blobs' git history stays in past commits (harmless); going forward
   Pool data is untracked, Pool-managed, backed up outside git.

**Live-system caveat:** `.lex/queue/poolqueue.db` holds LIVE tickets (the running
worker has it open) and `Pool/` is ~361MB of real blobs. This is surgery on a
running system — daemon-stop / careful sequencing, its own step with a written
runbook. NOT a same-turn `mv`. Sequenced in §6 phase-D.

---

## 3. The engine ontology standard (`<engine>/ontology/<engine>/<engine>.ttl`)

### 3.1 The established pattern

Every repolex engine authors its ontology **in its own repo**, at
`<repo>/ontology/<engine>/<engine>.ttl`, namespace
`https://repolex.ai/ontology/<engine>#`, grounded in the engine's REAL data,
drafted → reviewed → carved. Confirmed live:

- `weave/ontology/weave/weave.ttl` (spaceGOAT, grounded in a 49,716-line
  transcript sample; trip.lex-reviewed → "carve-ready").
- `git-lex-kit-*/ontology/<kit>/<kit>.ttl` (the kit ontologies).

### 3.2 The gap: Pool has NO ontology

Verified 2026-07-03: **zero `.ttl` files in the Pool repo.** Pool's model is
encoded implicitly in Rust and *works* — which is exactly why the formal ontology
never got written ("didn't want to mess with just-works"). Meanwhile CoPIA's
`copia.ttl` became the *de-facto* Pool spec: it's saturated with Pool concepts
(cid, blob, region, vector, pixelSource, "Pool-side," "the Pool walker
enforces…"). CoPIA's ontology is authoring Pool's vocabulary from CoPIA's chair.
**That is the coupling debt.**

The timing to fix it is now, because **Weave** is about to become a second complex
graph-contributor. Two engines contributing graph data with no shared ontology
standard is where cohesiveness stops being nice-to-have. Formalize when the second
engine makes it structural — not before (Pool alone got by without it), not later
(Weave lands into chaos).

### 3.3 The fix: establish `pool/ontology/pool/pool.ttl`

Author Pool's own ontology in the Pool repo, weave-pattern, namespace
`https://repolex.ai/ontology/pool#`. Start MINIMAL — the genuinely-Pool-generic
core (the object, its cid, its blob) authored fresh. This is the **home**; it does
not yet pull anything out of copia.ttl (that's the deferred migration, §6 phase-F).

### 3.4 The kit convention: kits explain the data they use

`git-lex-kit-pool` republishes `pool.ttl` **by convention**, even though git-lex
never directly touches Pool's blob data. The principle: **a kit should explain the
data it uses, even data git-lex never reads.** It's convention now, load-bearing
later — because (a) the ontology is Pool's self-description, which makes Pool
usable out-of-the-box as a standalone, and (b) when Weave lands, the pattern is
uniform across all engines. Low priority, but the pattern-uniformity is the point.

### 3.5 (Later, low-pri) code-repo → kit ontology-publish tool

A tool that syncs `<engine>/ontology/<engine>/<engine>.ttl` from the engine's code
repo into its kit whenever it changes. Declare-once fix for the republish: Pool
authors `pool.ttl` ONCE in the Pool repo; the tool propagates it to kit-pool. No
hand-copy, no drift. Same disease/cure as [[project_declare_once_derive_rest]].
Deferred (§6 phase-G).

---

## 4. The Pool / CoPIA / OpenIris decoupling (the centerpiece)

### 4.1 Association by two independent ids — NOT a shared identity, NOT a directed edge

The clean join between a CoPIA Moment and its Pool object is **two independent
identifiers co-stamped on the same object**, from two independent namespaces:

```
pool:cid          ← Pool's identity for the object. Content-addressed. ALWAYS
                    present, for everything Pool stores.
copia:moment_id   ← CoPIA's identity for ITS thing. Soul-scoped. Present ONLY
                    when CoPIA is a consumer of that object.
```

Neither is defined in terms of the other. Pool does not reference `moment_id`;
CoPIA does not treat `cid` as the Moment's identity. They simply both stamp the
same file, each in its own vocabulary. **The association IS the co-presence of both
ids** — federation-by-shared-object, not a `hasPoolObject` predicate that one side
owns and points across the boundary.

**Why this is looser (better) than the alternatives considered and rejected:**

- ❌ *Shared identity* (Moment IS the Pool object, same cid-as-identity, CoPIA
  defines the storage concepts): the current tangle. Can't describe the Pool
  object without CoPIA's words; can't have a Pool object that isn't a Moment.
- ❌ *Directed edge* (`copia:hasPoolObject → pool:Object`, cid = Pool's identity,
  Moment references it): better, but STILL makes the Moment reach into Pool's
  identity space — the Moment's join depends on knowing the Pool object's
  cid-as-identity. (This was w4r3z's first proposal; Rob correctly rejected it as
  still-coupled.)
- ✅ *Two independent ids* (this design): neither side reaches into the other's
  identity space. Each stamps its own id; co-presence is the join. This is
  [[feedback_edges_over_nodes]] taken one step further — even the edge was too much
  ownership; the relationship is just *shared subject-hood*.

**Standalone cases this satisfies:**
- Video in Pool, not in CoPIA → object has `pool:cid`, no `copia:moment_id`. Valid. ✅
- A totally different app on Pool → `pool:cid` + `someapp:whatever_id`. CoPIA never
  enters. ✅

### 4.2 Pool's actual job description (the model-flipping correction)

Pool is **not** "a store that CoPIA stamps around." Pool's job is TWO things:

1. **Manage multimedia data** (the store: blobs, cids, the graph, the vector
   index, search).
2. **Update multimedia with application-specific data** (stamp the object with
   whatever *application ontology* it's handed — e.g. CoPIA's `moment_id`,
   `sceneNarrative`, `origin`).

So stamping application data onto multimedia is **Pool's generic capability**, not
a CoPIA special case. Pool is application-ontology-*aware* as a feature: it takes
an app ontology as INPUT/CONFIG, not as a code dependency. **Pool doesn't know
CoPIA; it knows how to carry an application ontology it's given.** That is the
decoupling, stated as a capability.

### 4.3 OpenIris's job

**Read the application ontology + the Pool ontology, and stamp appropriately.**
OpenIris is the bilingual stamper: it produces the generic `pool:` fields AND the
app-specific `copia:` fields, writing both onto the object. Pool persists what the
eye stamps and enforces BOTH ontologies as the gate (the allowlist boundary —
[[project_ontology_as_trust_boundary]]).

### 4.4 The sorting rule: "generic to multimedia → `pool:`"

The discriminator for where a term lives (sharper than the queue-lifetime test):

> **Would ANY multimedia app need this concept?** → it's generic → `pool:` (even
> if CoPIA is the only current user). Only genuinely CoPIA-*specific* semantics
> (soul-scoped episodic meaning: which conversation, sceneNarrative, the
> render-loop's origin-as-provenance) stay in `copia:`.

**Consequence (characterized now, MIGRATED later — §6 phase-F):** much of what's
currently in `copia.ttl` is generic Pool vocab wearing a copia label — region,
vector, embedding, cid/blob, likely the see/caption concepts. It accreted in copia
*by default* because there was no `pool.ttl` to receive it. So `copia.ttl` is
**bloated with homeless Pool vocab**, and after `pool.ttl` exists it gets much
smaller — reduced to the thin soul-facing layer + the `moment_id` stamp. This is a
real migration, DEFERRED: it only makes sense once the home (§3.3) exists, and
we're decoupling slowly (other things to break first).

### 4.5 Roles table (the corrected picture — anchor on this)

| | Owns | Identity | Job |
|---|---|---|---|
| **Pool** | `pool:` ontology (everything *generic* to multimedia: cid, blob, vector, region, caption…) | `pool:cid` | store multimedia + stamp it with any app ontology handed in + enforce both ontologies (the gate) |
| **CoPIA** | `copia:` ontology (Moment + soul-scoped episodic meaning ONLY) | `copia:moment_id` | one *consumer*; hands Pool its ontology; needs Pool |
| **OpenIris** | — | — | read app-ontology + pool-ontology, stamp appropriately |

---

## 5. `git-lex-kit-pool` (the kit that was overdue)

### 5.1 The pyramid

```
git-lex-kit-pool   ← OPTIONAL add-on. Pool's hooks (share + conversational-render)
                     live HERE. Republishes pool.ttl (§3.4). This kit is how a
                     git-lex soul opts INTO Pool. (Pool itself stands alone.)
git-lex-kit-copia  ← CoPIA's ontology (Moment). Depends on kit-pool present
                     (CoPIA needs Pool).
git-lex-kit-soul   ← the PRIMARY case: identity + memory-recall. No Pool, no CoPIA.
git-lex            ← the base.
```

### 5.2 Why kit-pool retroactively justifies the §3.2a hook work

The identity spec's §3.2a (hook naming standard) + §3.2b exist to un-fork the
combined `UserPromptSubmit.sh` (which currently does *two kits' jobs*: soul
memory-recall + pool share-ingest, hand-merged because git-lex can't merge two
kits' hooks). **kit-pool is the thing that RECEIVES the pool half:**

- `UserPromptSubmit-pool-share.sh` + `Stop-pool-moment.sh` (or
  `UserPromptSubmit-pool-moment.sh`) ship in **kit-pool**.
- kit-soul keeps only `UserPromptSubmit-soul-recall.sh` — genuinely soul-only,
  zero Pool dependency.
- A soul WITHOUT kit-pool has no share/conv hooks — correct, because those hooks
  are dead weight without Pool (they currently no-op-check for the copia repo on
  every prompt).

So the multi-kit-hook interop spec'd this morning is **not hypothetical** —
kit-pool is the first real second-kit-with-hooks, validating the §3.2a naming
standard on day one. The abstract design and the concrete need meet here.

### 5.3 `.lex/` config declares engine opt-ins

`.lex/` holds ALL configs, period — and the config manifest (`repo.yml` or a
dedicated file) declares which engines this soul uses: is it a soul repo? does it
use Pool? CoPIA? Weave? That manifest drives which kits' ontologies + hooks
install, and can enforce the kit dependency edge (copia → pool). Pure
declare-once: engine opt-in declared once, kit install derived. Ties to the
identity spec's convergent kit-update (§3.2 there).

---

## 6. Staged work (the discipline: full model above, phased execution here)

Smallest-blast-radius first. The big vocab-migration is DELIBERATELY deferred —
it only makes sense after `pool.ttl` exists, and we decouple slowly.

### Phase A — kill the vestige (NOW, safe, self-contained)
- [ ] `git rm .lex/extraction.log.spo` (dead since 2026-04-18; verified).
- [ ] Remove `compile_extraction_log` from git-lex `main.rs` + any call site;
      remove the stale "leftover" comment at `spo_events.rs:172`.

### Phase B — kill the fires-log leak (NOW, safe)
- [ ] Remove the `*-fires.log` writing from the kit-soul hooks
      (`UserPromptSubmit.sh` share-half, `Stop.sh`, `UserPromptSubmit-copia-moment.sh`).
      They're write-only debug (nothing reads them, all 4 repos verified), an
      unsanctioned leak Rob didn't ask for. Remove, don't just gitignore.
- [ ] `git rm --cached .claude/share-hook-fires.log` (it's tracked — R12 half).

### Phase C — establish the Pool ontology home (NOW, additive, no migration)
- [ ] Author `pool/ontology/pool/pool.ttl` — minimal generic core (object, cid,
      blob), weave-pattern, namespace `.../ontology/pool#`. Home only; pulls
      nothing out of copia yet.

### Phase D — the storage cleave + `/Pool` back-out (NEXT, live-system surgery)
- [x] **Default `pool_path` standardized → `<repo>/.pool`** (pool, Day 50). Made
      `pool_path` `#[serde(default)]`, derived at `Registry::load` from `repo_path`
      when omitted, mirroring the existing `queue_db` derive-or-override contract.
      An explicit `pool_path` still wins = the RELOCATION escape hatch (external
      drive for a soul with tons of multimedia — the Selkie case). This is the
      "did we ever enable the `.pool` default?" question, now answered: it was
      *designed but never built* (registration `cmd_register` is a Phase-4 stub, so
      every soul's `pool_path` was hand-authored → souls drifted onto the in-repo
      `Pool/`). The default now exists; the *live migration* of existing souls off
      `Pool/` is the remaining Phase-D surgery below.
- [ ] Root `.gitignore`: add `.pool/`, `.copia/`, `.weave/`.
- [ ] Pool path resolution → `.pool/pool` (blob_root) + `.pool/sqlite/poolqueue.db`.
- [ ] **Selkie (lUX) migration decision (OPEN — Rob's call, moves real image data):**
      her `souls.toml` has an explicit `pool_path = .../lUX/Pool` (the tangled
      in-repo dir causing the folder-audit warning). Options: (a) leave as-is
      (warning persists, harmless); (b) migrate `Pool/`→`.pool/` + re-walk;
      (c) relocate to an external drive (likely endgame — lots of test images).
      NOT to be done without explicit sign-off; it's a move-real-media op.
- [ ] Migrate: `git rm --cached -r Pool/`; move `Pool/`→`.pool/pool/`;
      move `.lex/queue/`→`.pool/sqlite/`. Daemon-stopped, runbook, sequenced.
      Live tickets in the queue db — care required.
- [ ] **ATOMIC with the queue move (nug3, Day 48):** repoint the `queue_db`
      pointers in `~/.pool/souls.toml` (the global registry) for all live soul
      entries → `.pool/sqlite/poolqueue.db`. This MUST happen in the SAME step as
      the `.lex/queue/`→`.pool/sqlite/` move — the registry points at the old
      path, so moving the db without repointing leaves the registry dangling.
      One migration, both changes. (Phase D OWNS this repoint so it can't be
      forgotten.)
- [ ] After: `.lex/` is 100% tracked; drop the now-pointless `.lex/.gitignore`
      `oxigraph/` line if the store isn't under `.lex/` anyway (it's at `.git/lex/`).

### Phase E — `git-lex-kit-pool` (DONE, Day 49–50)
- [x] New kit. Share + conversational-render hooks live in kit-pool,
      named per §3.2a (`UserPromptSubmit-pool-share.sh`, `Stop-pool-moment.sh`).
      Un-forked the combined hook. §3.2a parser landed (git-lex).
- [x] `pool.ttl` established (pool `48e4d9d`, §3.4).
- [x] pool opt-in: kit scoped `optional` (pool `0e31af2`) so `git lex kit-add
      pool` layers it onto a soul; `kit-add` now registers hooks in one step
      (git-lex, Day 50). Verified live on Selkie: soul + copia + pool, hooks fire.

### Phase F — the vocab migration (DEFERRED — "break it later")
- [ ] Pull region / vector / embedding / caption / see out of `copia.ttl` →
      `pool.ttl`. Slim copia to the soul-facing layer + `moment_id` stamp. The
      two-id association (§4.1) becomes the only join. **Big migration; only after
      Phase C's home exists; explicitly parked by Rob (Day 48).**

### Phase G — ontology-publish tool (DEFERRED, low-pri)
- [ ] code-repo → kit ontology sync (§3.5).

---

## 7. What this explicitly does NOT do

- Does **not** rewrite git history (the `/Pool` back-out is untrack-and-move, not
  filter-repo — history stays honest, going-forward is untracked).
- Does **not** do the vocab migration now (Phase F is deferred by design — home
  first, furniture later).
- Does **not** make Pool depend on CoPIA in any direction (the whole point).
- Does **not** invent per-engine gitignore rules — physical dotdir separation
  replaces them.

---

## 8. The through-line

This is the [[project_subtexture_stack_architecture]] engine/adapter line made
concrete at three layers at once: **storage** (`.lex` tracked vs `.<engine>/`
runtime), **ontology** (each engine authors its own, consumers reference by
co-stamped id), and **kits** (kit-pool as the opt-in adapter, kit-soul the primary
case). Pool becomes a real standalone product — its own ontology, its own runtime
dir, its own kit — and CoPIA becomes cleanly what it is: one consumer that hands
Pool an application ontology and shares a subject via two independent ids. The
recurring "collapse Pool into CoPIA" error is fixed by writing the model down:
**generic-to-multimedia → Pool; soul-scoped-episodic → CoPIA; the join is two ids
on one object.**
