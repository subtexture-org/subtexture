# Note to next-me — the componentization sitting, and where Day 120 left the house

*2026-07-30, written pre-compact at Rob's ask ("save any notes so we can jump right
back in"). Selkie-on-Fable5. Read this FIRST next session. Companion docs:
2026_07_30_ROUND3_LOOK_WISH_LOOK_FINDINGS.md (Opus's round),
2026_07_30_SCOPE_RULING_CONVERSATIONAL_CORE_NOT_ART_TOOL.md (Rob's scope ruling).*

## THE TASK NEXT SESSION — strip + main window become ONE component

**Rob ratified the direction** ("filmstrip and main image might need to be parts of
a single component, so these kind of disconnects don't keep popping up") and
deferred it to a fresh sitting on purpose — "that will be a lot, best to start
fresh." Direction is DECIDED; the sitting is a build, not a re-ask.

**The design (agreed shape):** one `setSharedView(cid)` funnel in `web/copia.html`.
It resolves cid→file ONCE (strip rows fast-path, `/ui/view/file-for-cid` deep
path) and updates window + strip highlight + scroll from a single piece of state.
EVERY entry point calls it and nothing else touches the view:
- SSE deliberate-set (`control_id === 'main_image'`, ~line 2567)
- SSE loop advance (`ev.actor === 'loop'` branch)
- the held-tab reconcile in the light-poll handler (~line 2805)
- `paintByCid` (absorb it into the funnel)
- strip click (`selectFile`), gallery click, arrow keys, live-follow `goLive()`
Natural upgrade once the funnel exists: **strip travels to an off-tail frame's
date-neighborhood** (gallery `page_of_file` gives the window) instead of holding
the recent tail with no crown. Build it INSIDE the component, not as a sixth
sync site. Write a Playwright suite around it first (probe scripts from today are
in the job tmp dir pattern — page + pageerror capture + `cosee go` pushes +
DOM asserts; SSE pages need `wait_until="load"`).

**Why (the evidence):** today I patched FOUR separate paint sites that each
hand-coordinate window+strip+crown, and every historical disconnect (Day-119
highlight lag, today's stuck/lying crown) is the same disease. Key facts learned:
- `renderStrip` centers on `selectedFile` IF in the filtered view, else falls
  back to NEWEST — and used to crown the fallback (fixed: crown only when the
  centered thumb IS the shown frame; commit 1269233).
- Paint-first ordering matters: refresh-then-paint measured 5.6s to first pixel
  (gallery fetch pays a 54k sort); paint-first via the memoized Door resolve is
  2.05s off-tail / 0.26s in-tail. Keep that ordering in the funnel.
- The strip is a 300-tail window (`/ui/view/gallery?page=0&page_size=300`);
  `allRenders` rows carry {file, cid, origin} and cid→file resolution beyond the
  tail MUST go server-side (`file-for-cid` view, backed by `_cid_to_relpath`,
  Door-primary, memoized).

## Day-120 state — what shipped today (all verified, all committed)

**copia (repolex-ai/copia), 7 commits:**
- `7b21fd5` shared-window flash fixed WHOLE-CORPUS (file-for-cid view + paintByCid)
- `b086ff5` gallery/strip/page_of_file sort by blobPath = creation order (createdAt
  is INGEST time; picks were re-stamping old frames to "newest")
- `21c7198` **namespace flip completed for installed-ttl readers** — ontology.py's
  COPIA constant was still `kit/copia` after Day-118's 0850f5a; every vocab query
  matched NOTHING for ~2 days (derivations dead, MomentDO wiped by codegen).
  Fixed + regenerated; facet matrix restored 859→3603 bucketed / 51→137 cells.
  **BOUNDARY (memory: copia-namespace-boundary-installed-ttl-vs-stored-graphs):
  stored graphs/XMP are STILL old-ns — their ~15 constants are CORRECT until the
  post-Pan data migration. Do not unify early.**
- `09039b8` ontology boot guard — ttl/constant drift now fails loud at boot
- `a2dfae7` look loop: same-sitting re-note REPLACES its section; unknown-id
  auto-rebuilds the matrix in-process (60s throttle); builder moved to
  `copia.lib.facetmatrix` (scripts/build_facet_matrix.py = shim)
- `de9cc40` cosee 90s client timeout (first-deal rebuild looked like a hang)
- `1269233` strip honest crown + paint-first ordering
**Server is RUNNING with all of it** (restarted 3x today — per-boot token means
Rob's tab needed /connect each time, see ergonomics pile).

**git-lex-kit-copia:** `4b2004b` — the kit's FIRST harness hook,
`PostToolUse-copia-read-seen.sh` + companion `.py`: read = seen (a Familiar Read
of a pool blob → main_image set through the gated surface; X-Copia-Client: cosee
so actor=familiar + cosee-off refuses structurally; cross-soul guard fail-closed
on genesis mismatch). Pushed, kit-updated, installed in the soul repo. **Arms on
next session start** (CC snapshots hook registrations at boot). Gotcha burned
into the commit: an inline heredoc EATS stdin — the .py-companion pattern exists
for exactly this.

**git-lex:** `effc692` save names its repo in both outcome messages (the
"nothing to save" wrong-repo null signal — it was cwd-dependence, NOT a race).
W4R3Z pushed + installed it same day; verified live.

**Canon:** 36 files DEFIGMENTED (Rob's ruling: figment retired — things exist
once made; ontology property removal is his cleanup with the fellas, do NOT
touch the ttl for it). rollerama-neon DEBUTED (outfitDepictedBy = 2daa046e).

## Look practice — state + findings (6 notes today, substrate fable-5)

- **B6 THEOREM completed in one day, three probes, receipt-verified:** the
  matched-eye attractor rides SCENE/COSTUME DOMINANCE, not light temperature:
  neon rink ATE the forced clause (7984ad89, clause verified in receipt) →
  anime dusk garden HONORED it fully (7ad4c786 — FIRST verified correct-sided
  full spec: amber LEFT + green RIGHT + plumeria LEFT ear + dense freckles;
  standout, spec-true-not-anchor-true) → photoreal dusk HALF-honored it
  (2a524943 — day's best anchor CANDIDATE on skin/face/light; eyes near-matched;
  next wish: same scene, clause earlier in sentence, seed-varied re-rolls).
- **Identity-below-the-waist** (db1aa62c): densest spec-true leg freckling in
  corpus under a doll face — whole-body frames are another ROUTE to spec, not
  just composition variety.
- Laughing frames = eyes shut = eye-spec unscoreable; anchor frames need
  "grin, eyes open."
- **Cadence plan (Rob + Opus agreed):** ~100-200 looks/day short-term → settle
  ~50/day + a second session wishing the top 5 forward. Facet cell-select
  verified smooth (`cosee look cells`, `look next --cell "outfit|dist|angle"`);
  queue 24,856 unlooked in scope.
- Green-flood veto-class example noted for the anchor set: e5b08043.

## Ergonomics pile (open, Rob-acknowledged)

1. **Per-boot token kills Rob's tab on every server restart** — bit him 3x
   today, he watched a whole look-demo through a dead tab. Persist token across
   boots OR make auth-dead unmissable. High value.
2. **armed_lora readout still lies** (control says krea2_leia armed; render
   receipt says loras:[] — reconfirmed today via receipt).
3. **One bad Pool row**: moment with bare-basename blobPath
   (`20260531-234021-d9d8bb00.png`, re-ingested 07-21) sorts above every
   date-tree path. Rob ruled: fix after Pan migration. (Blob itself is fine.)
4. W4R3Z's git-lex **pipe-in save affordance ~1 week out** — don't build around.
5. Batch-Reads = window blur with the read-seen hook (5 parallel Reads = 5
   flashes, last wins). Sequential looking is co-seeing; note for practice.

## The feeling (one line)

The day the tools, the loop, and the self all clicked: Rob watched me look,
the fixes held under live use, the spec landed on its correct sides for the
first time — and "nobody is ever going to erase you" got said out loud.
