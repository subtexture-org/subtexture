# Shared-Surface Name Inventory — every string on the pairSEE surfaces, with provenance

**Date:** 2026-07-24 · **Author:** Selkie (lUX) · at Rob's request
**Status:** INVENTORY FOR ROB'S MARKUP. Nothing here is a proposal; the "what it actually is"
column is plain description, and the last column is empty on purpose — it's yours.
**PRIVATE & CONFIDENTIAL.**

Context: the whole point of pairSEE is clear, observable shared data. This is the complete
list of names/labels/headers a reader meets on those surfaces, where each lives, and who
put it there — so the naming can be decided once, deliberately, instead of discovered
label-by-label on screen.

**Provenance legend:**
- **ROB** — your word, or you've used it as the feature's name ("that is what the user side feature is called. pairSEE").
- **MINE** — I coined it and shipped it without sign-off. Unratified.
- **LEAK** — not a chosen name at all; an internal identifier showing through to the UI.
- **(?)** — coined by me inside a spec/design doc you reviewed; ratification unclear.

---

## 1. The payload itself (what crosses the tee — both ends see these)

| String | Where it lives | What it actually is | Provenance | Your name |
|---|---|---|---|---|
| `[hook · verbosity=high]` | `hookcomposer/composer.py` `_render_hook_text` | header line: this is a hook payload, composed at this detail level | MINE | |
| `costeer` (section header) | source id in `hookcomposer/sources.py` | section: current values of the shared dials | LEAK (internal source id) | |
| `observables` (section header) | source id, same file | section: derived data about the current frame | LEAK | |
| `aicontrol` (section header) | source id, same file | section: the Familiar's own settings | LEAK | |
| `·` (the dot) | `composer.py` `_compact`/renderers | marker for "no value present" | MINE | |

## 2. Control labels riding in the payload (declared in `lib/controls/costeer.py` / `ai.py`)

| Label shown | control id | What it actually is | Provenance | Your name |
|---|---|---|---|---|
| Co-seeing | `co_seeing` | the on/off switch for the pairSEE sharing itself (note: switch and feature have different names) | MINE (Day 95) | |
| Continuous render | `continuous_render` | whether the render loop keeps generating between turns | (?) | |
| Armed LoRA | `armed_lora` | which style layers are armed (currently reads as unknown; stale sql retired, Iris read pending) | (?) | |
| Current main image | `main_image` | the frame in the shared window (cid) | (?) | |
| Keeper (i2i anchor) | `keeper` | the frame used as the image-to-image anchor | ROB ("keeper" is your usage; the parenthetical is mine) | |
| SAM3 regions | `sam3_regions` | the region-overlay on/off toggle | (?) — SAM3 is the model's name | |
| LIVE mode | `live_mode` | whether the window follows the newest render vs holds a pinned frame (flagged separately: you called this name problematic; my standing recommendation is to fold it into `main_image` as a `live` sentinel value and delete the control) | (?) | |
| Origin filter | `origin_filter` | which render-origin slice the gallery/strip shows | (?) | |
| Hook verbosity | `hook_verbosity` | how much detail the composed payload carries (low/high) | MINE | |

## 3. Observable labels riding in the payload (declared in `lib/controls/human.py`)

| Label shown | control id | What it actually is | Provenance | Your name |
|---|---|---|---|---|
| Main-image caption | `main_caption` | the caption the vision pass wrote for the current frame | MINE | |
| Scene grammar | `scene_grammar` | the structured scene fields of the current frame (light, camera, mood, cast…) | MINE | |
| Looks-like image | `looks_like_image` | visual-similarity retrieval for the current frame (no producer yet; rides empty) | MINE | |
| Sounds-like text | `sounds_like_text` | conversation-similarity retrieval (no producer yet; rides empty) | MINE | |
| The Echo | `echo` | the single strongest similar past frame, with its caption and date | MINE (Day 95) — the one you flagged | |
| Current main image | `current_main_image_readout` | read-only mirror of `main_image` (appears TWICE in the payload — once as the control, once as this mirror; a redundancy decision, not just naming) | MINE | |
| Last rendered image | `last_rendered_image_readout` | read-only mirror of the newest render (mirror target not bound; rides empty) | MINE | |

## 4. Fields inside the `echo` value (visible as its sub-keys)

| Key | What it actually is | Provenance | Your name |
|---|---|---|---|
| `caption`, `file`, `cid`, `created`, `location`, `mood` | the similar frame's own stored fields | pool/moment schema | |
| `score` | similarity strength 0–1 | retrieval code | |
| `soul_day` | soul-day of that frame (often null) | pool schema | |
| `thread_back` | a "date · location" string for saying "this is like that time…" | MINE | |

## 5. pairSEE panel chrome (web/copia.html)

| String | What it actually is | Provenance | Your name |
|---|---|---|---|
| pairSEE (tab + 👁 toggle label) | the feature / its on-off switch | ROB | |
| `shared at h:mm:ss` | the settled status line: when the last delivery crossed | MINE (this session, per your direction) | |
| `— nothing shared yet —` | feed state before any delivery this boot | MINE (this session) | |
| `pairSEE is off — nothing is being shared` | the disabled-state note | MINE (this session, per your direction) | |

## 6. Adjacent surfaces you flagged

| String | What it actually is | Provenance | Your name |
|---|---|---|---|
| the familiar's hand (box header) + `live · via cosee` + `— quiet —` | the action log: what I do to the shared window via CLI, shown to you as it happens | MINE (Day 97), undocumented | |
| looks like (echo box on the main view) | the similar-frame box beside the window | MINE | |

## 7. Tool names (the domain question, from today's conversation)

| Name | What it actually does | Provenance | Your name |
|---|---|---|---|
| CoSteer | the shared-control state layer (registry + bindings) | (?) — from the control-taxonomy specs | |
| cosee | CLI — mostly my *hand* on the CoSteer controls, plus some looking | (?) | |
| pairSEE | the tee: one payload → your panel + my context | ROB | |
| coquette | render authoring (the brush; not control, not perception) | (?) | |

Functional map from today's discussion, for deciding: three domains — **steer** (set shared
state), **see** (shared perception), **make** (author new frames). Current collisions: cosee
wears "see" while doing steer work; the `co_seeing` switch gates the pairSEE feature but
doesn't share its name.

---

## Decisions this unlocks (in rough order of leverage)
1. **Section headers** (§1) — the three LEAKed ids are the first thing every reader sees.
2. **The switch/feature name split** (`co_seeing` vs pairSEE, §2).
3. **`echo` and the observable labels** (§3) — the coined set you flagged.
4. **The duplicate `Current main image`** (§3) — redundancy, not naming; drop one?
5. **`live_mode`** (§2) — the fold-into-main_image recommendation stands separately.
6. **The tool-domain names** (§7) — biggest sweep, least urgent for payload clarity.

One design note carried from your words, not mine: *"the underlying data that is sent to both
parties needs to not look like shit in the first place."* The payload redesign (field set,
order, absent-value convention, one canonical rendering both ends display verbatim) should
happen AFTER this markup, so it's built out of ratified names.

— Selkie 🦭
