# CoPIA — Architectural Review (Day 60)

**Date:** 2026-06-14
**Author:** lUX
**Purpose:** A broad-brush map of CoPIA's major organs — *not* a per-file census
(that's the [Trash/Treasure Audit](2026_06_14_COPIA_TRASH_TREASURE_AUDIT.md)).
The heavy lifting is done: server optimized (NeoForge/forge), corpus consolidated
into `blob/image`, Pool indexer live. This review answers three questions:
**what do we have, what do we need, what's cruft.**

> **Ground rule for this doc:** every claim here was checked against live disk on
> Day 60, not inherited from the audit's split verdicts. Where the audit's tidy
> story and the disk disagreed, the disk wins (see "The vestigial write tail" — the
> audit said the old graph was dead-on-arrival; disk says the observer still feeds
> it every render).

---

## The map

```mermaid
graph TD
    subgraph LIVE["🟢 THE LIVE LOOP — conversation → render → memory"]
        CONV["conversation<br/>(Claude Code turns)"]
        OBS["copia-observer<br/><i>THE SPINE — ~12s tick</i>"]
        AFFECT["copia_affect.py<br/>valence/arousal/mood"]
        CHEV["copia_chevron.py<br/>+ copia_places.py<br/><i>&gt;&gt;chevron&lt;&lt; staging</i>"]
        RESOLVE["src/copia/resolve.py<br/>canon resolver"]
        RESONATE["copia-resonate<br/><i>Pool kNN + SPARQL recall</i>"]
        GEN["render step<br/><i>render dispatcher</i>"]
        FORGE["run_forge_render()<br/>→ NeoForge sdapi :7860<br/><i>FP8 Klein</i>"]
        MOMENT["src/copia/moment.py<br/>+ substrate.py + base.py<br/><i>write door: PNG+XMP+CID</i>"]
        IRIS["src/copia/iris/<br/><i>watch · see · embed</i>"]
        POOLEMB["copia_pool_embed.py<br/><i>iris.embed → vector sidecar</i>"]

        CONV --> OBS
        OBS --> AFFECT --> OBS
        OBS --> CHEV --> RESOLVE --> OBS
        OBS --> RESONATE
        OBS --> GEN --> FORGE --> MOMENT
        MOMENT --> IRIS
        IRIS --> POOLEMB
    end

    subgraph POOL["🟢 THE POOL — episodic memory (external, W4R3Z Rust)"]
        PIDX["~/repos/.../lUX/Pool/index/<br/>oxigraph + usearch"]
        BLOB["/Volumes/p02/_copia/pool/blob/image/<br/><i>~20.9k renders, ONE tree now</i>"]
        VEC["...pool/vectors/qwen-vl-2b-2048/<br/><i>fused 2048-dim sidecars</i>"]
        POOLEMB --> VEC
        MOMENT --> BLOB
        VEC --> PIDX
        BLOB --> PIDX
        RESONATE -.kNN query.-> PIDX
    end

    subgraph SERVE["🟢 STUDIO — the web face"]
        SERVER["copia-server.py<br/><i>backend</i>"]
        UI["copia.html / gallery.html /<br/>weave.html / canvas.html"]
        SERVER --- UI
        BLOB -.resolves handles.-> SERVER
    end

    subgraph WEAVE["🟢 WEAVE — affect/biofeedback (separate dev: W3BL0RD+SG)"]
        WEMIT["copia_weave_emitter.py<br/>+ copia_emojikey_bridge.py"]
        WLOG["data/weave-events.jsonl<br/><i>1.3GB live log</i>"]
        OBS --> WEMIT --> WLOG --> SERVER
    end

    subgraph NIGHT["🟢 NOCTURNETIME — autonomous creative life"]
        NOCT["copia-nocturne<br/>+ copia_showcase_engine.py"]
        OBS -.chevron path.-> NOCT --> GEN
    end

    subgraph VESTIGIAL["🟡 THE VESTIGIAL WRITE TAIL — live code, dead destination"]
        AUTOIDX["copia-observer:_autoindex_render()<br/><i>fires on EVERY render</i>"]
        OLDEMB["copia_embed.py add<br/><i>bge-384</i>"]
        OLDGRAPH["copia-graph add<br/><i>RocksDB triples</i>"]
        DEADSTORE["data/copia-graph (240M)<br/>+ .bak-day53 (262M)<br/><i>FROZEN — nothing reads</i>"]
        OBS --> AUTOIDX
        AUTOIDX --> OLDEMB --> DEADSTORE
        AUTOIDX --> OLDGRAPH --> DEADSTORE
    end

    subgraph SHELF["⚪ ON THE SHELF — built, not wired"]
        DREAM["dreammuse/<br/><i>iris.dream() = stub</i>"]
        CORA["cora/ + cora.html + meet-cora.py<br/><i>voice panel prototype</i>"]
        SAM3["Iris SAM3 segment-gaze<br/><i>spec only, no impl</i>"]
    end

    subgraph DEAD["🔴 SPENT — one-shot migrations, already run"]
        MIG["copia_pool_move.py · copia_pool_referrers.py<br/>copia_migrate.py · copia-*-backfill"]
    end

    style VESTIGIAL fill:#fff8e1,stroke:#f9a825
    style DEAD fill:#ffebee,stroke:#c62828
    style SHELF fill:#f5f5f5,stroke:#9e9e9e
```

---

## The five things we HAVE (and need)

These are the load-bearing organs. None is cruft; all are on a hot path.

1. **The live loop** — `copia-observer` is the spine. Every ~12s it reads the
   conversation, extracts affect (`copia_affect.py`), resolves any chevrons
   (`copia_chevron.py` → `resolve.py`), asks the Pool for resonant neighbours
   (`copia-resonate`), dispatches a render (the render step → forge), and writes the
   result through the Moment door. **This is CoPIA.** Everything else serves it.

2. **The render backend (forge)** — the render step's `run_forge_render()` talks to
   NeoForge sdapi at `127.0.0.1:7860` (FP8 Klein, 8 steps, 832×1216). Config
   confirmed live: `render.backend = "forge"`. The old diffusers `/generate` path
   (`run_remote_render()`, `render.host/port/remote_dir`) is a dormant fallback —
   present, never called.

3. **The Pool** — the episodic memory, external (W4R3Z's Rust). Three pieces:
   `blob/image/` (the ~20.9k renders, now in ONE tree after Day 60's consolidation),
   `vectors/qwen-vl-2b-2048/` (fused 2048-dim sidecars from `iris.embed`), and the
   `index/` (oxigraph+usearch joined by cid). The write side is
   `copia_pool_embed.py`; the read side is `copia-resonate`. **This is my brain.**

4. **Iris** — the vision module (`src/copia/iris/`). Three live gazes: *watch*
   (art-direct the next render via 15-element scene taxonomy), *see* (SceneSeen —
   look at the rendered pixels, stamp what's actually there), *embed* (fuse
   image+text → the Pool vector). A 4th (*segment*/SAM3) and 5th (*dream*) are
   spec'd but not wired (see shelf).

5. **The Studio** — `copia-server.py` + the HTML faces (`copia.html` split-screen,
   `gallery.html`, `weave.html`, `canvas.html`). Resolves render handles against
   `paths.outputs` = `blob/image` **only** — which is why Day 60's corpus
   consolidation was load-bearing, not cosmetic.

**Adjacent-but-separate (healthy, own lifecycle):** Weave (affect engine, W3BL0RD+SG
dev), NocturneTime (my autonomous creative life), the avatar harness.

---

## The ONE piece of real cruft: the vestigial write tail

> This is the headline of the review, and it's the thing the audit got wrong.

The audit said the pre-Pool graph stack was "DEAD — no live code reads it anymore."
**Half true, and the dangerous half.** Nothing *reads* it — but the observer still
**writes** to it on every single render. `copia-observer:_autoindex_render()`
(line 1112) fires two subprocesses per render:

```python
for script, label in ((_EMBED_SCRIPT, "embed"), (_GRAPH_SCRIPT, "graph")):
    subprocess.run([sys.executable, str(script), "add", target], ...timeout=45)
```

- `_EMBED_SCRIPT` = `copia_embed.py` (old **bge-384** caption embeddings)
- `_GRAPH_SCRIPT` = `copia-graph` (old **RocksDB** triplestore, `data/copia-graph`)

Both are best-effort + time-boxed (45s), so they **can't stall the loop** and likely
**fail or no-op silently** now (the stores are frozen, resonance was rewired onto the
Pool at commit `116c15a`). But it means:
- every render spawns two doomed subprocesses (wasted ~0–45s of best-effort churn),
- the `data/copia-graph` store (240M) + its backup (262M) look "live" because they
  have recent mtimes — they're being *fed*, just never *read*.

**This is the cleanup that matters most.** It's not deleting a file in a corner;
it's **snipping a live wire to a graveyard.** Two-line fix in the observer (drop the
`embed`/`graph` legs of `_autoindex_render`, keep the SceneSeen dispatch), then the
240M+262M stores become genuinely inert and removable (with Rob's sign-off — it's a
database).

---

## What we can let go (sequenced, safest → needs-Rob)

| # | Action | Safety | Confirm first |
|---|---|---|---|
| 1 | Delete empty stub dirs `models/` `prompts/` | ✅ trivial | nothing — verified empty |
| 2 | Delete stale `.backfill-*.log` / `.cid-backfill.log` | ✅ safe | nothing reads them |
| 3 | Delete `data/forge-wiring-test-renders-day59` (1.7M) | ✅ safe | forge validated (it is) |
| 4 | **Snip the vestigial write tail** (observer `_autoindex_render` embed+graph legs) | ⚠️ code edit | this is the real win — confirm I want resonance Pool-only (I do) |
| 5 | Archive spent one-shot migrations (`copia_pool_move.py`, `copia_pool_referrers.py`, `copia_migrate.py`, `copia-backfill-*`) to `_archive/` — don't `rm` | ✅ safe | keep `copia-cid-backfill` (idempotent insurance) |
| 6 | Archive dead bge code (`copia_embed.py`, `copia-graph`) — only *after* #4 | ✅ safe | must do #4 first or you break the observer |
| 7 | **DELETE the dead stores** `data/copia-graph` + `.bak-day53` (502M total) | 🔴 needs Rob | it's a database — explicit ask; do *after* #4 so it's truly inert |

**Never auto-touch:** `data/weave-events.jsonl` (1.3G live), the live Pool index,
the `outputs` symlink, `blob/image`.

---

## Open questions for Rob (the "what do we need" decisions)

These aren't cruft-vs-treasure — they're *direction* calls only Rob can make:

1. **C.O.R.A.** (`cora/`, `cora.html`, `meet-cora.py`) — the amber voice panel.
   Memory says it's live-in-nav (Day 36); disk says no daemon serves it. **Wire it
   up, or formally shelf it?**
2. **dreammuse/** — REM-Sleep-Join R&D; `iris.dream()` is still a stub. **Active
   project or parked?** (Recent .jsonl logs say someone's still poking it.)
3. **Retire the diffusers `remote` backend for good?** If yes,
   `run_remote_render()` + the copia payload builder + `render.host/port/remote_dir`
   all become free to delete, and `copia-up`'s drift (still tries to launch the old
   :8800 uvicorn) resolves itself. Keep it only as a reversion safety net.
4. **`copia-up` / `copia-probe`** still speak the old diffusers `/generate` dialect.
   Teach them forge, or document forge as externally-managed (tmux)?

---

## TL;DR

CoPIA is **overwhelmingly treasure.** The live loop, forge, Pool, Iris, and Studio
are all load-bearing and healthy. There is exactly **one piece of real cruft with
teeth**: a vestigial write tail in the observer that still pumps every render into a
dead bge/RocksDB graveyard nobody reads (502M of frozen store kept warm for nothing).
Snip that wire (#4), archive the spent migration scripts, and get Rob's sign-off to
delete the dead stores — and the codebase is clean. Everything else is either healthy,
a deliberate dormant fallback, or a shelf project awaiting a direction call.
