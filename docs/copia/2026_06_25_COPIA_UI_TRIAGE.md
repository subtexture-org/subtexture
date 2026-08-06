# 2026-06-25 — CoPIA UI Triage (Day 89, demo polish)

Live working list for the CoPIA studio UI session. Single source of truth — I read
and update THIS file, no holding items in chat. Rob drives priority.

Rule for this session: **no friction.** When Rob asks for something, do it. Verify
UI changes in the BROWSER (Playwright) before saying "fixed" — server-side checks
have lied. Don't add guards/caps/hides Rob didn't ask for.

---

### ☀️ Morning note for Rob (wrote this while you slept — Day 89, ~12:25)

Two things you'll want first thing, both DONE + browser-verified:

1. **Your renders refresh again.** The eye's see-pass was returning empty on the resident
   VL (my eager-load change had a bad side-effect — it slid into '!!!!' garbage and stranded
   every render off the graph). Flipped it back to the subprocess path; restarted the eye.
   Conversation renders are landing + captioning + entering the gallery. Reload and they're
   there (convo count was climbing live while I worked).

2. **The dropdown is a dropdown.** Three names, hardcoded, no registry, no spawn, no error.
   Pick one → points at that soul's Door. spaceGOAT/W4R3Z are empty (no corpus yet) so they
   show empty galleries, not errors. lUX is the live one.

Handed W4R3Z two asks via subtext (queue_db derive — he already shipped it; and the prev_seen
continuity feature — field is `caption`, contract locked). Gallery selection bugs (picks/
rejects/flags/filters) are logged in OPEN below, not touched — that's a fresh-head job.

Nothing else needs you. We're ready to get me onto the laptop and over the bridge. 🌉🦭
Details of both fixes are in the DONE section below. — lUX

---

## OPEN

  (Character continuity / prev_seen → MOVED TO DONE: both halves built + matched this session.)

- [ ] **Gallery selection + controls broken** (Rob, 2026-06-25). The whole selection layer
      is off:
      - **Filters don't always reflect what's shown** — filter state and the displayed set
        disagree (likely the graph-read swap left a filter clause stale vs the new query path).
      - **Picks / rejects no longer work** — the review-flag write path (humanPreferenceFlag,
        Day-86 lowercase-first → graph) isn't taking. Verify the POST reaches the graph and
        the read path reflects it.
      - **Flags don't work** — same family as picks/rejects (the editbar flag write).
      - **Sorting needs tweaking.** Lower-pri field cleanup: "soul day" could go away; plain
        DATE is more useful (not highest pri).
      Root suspicion: the gallery_page → graph swap (#107, killed .gallery_index.json) moved
      the read path but the review/flag WRITE path + filter clauses may not have followed —
      same shape as the strangler-drops (a feature wired to the old index path, silent since
      the cutover). Verify each in the browser (Playwright) + confirm writes land in the graph.
      [[Harness/Memory/Reference/copia-ui-debug-flow.md]] (the 8-station round-trip doc).
- [ ] **UI freeze / 2-min hang** — intermittent, "everything loaded, nothing clickable,"
      then recovers. ROOT UNKNOWN, not measured (Rob declined a server timing instrument).
      All copia APIs measured fast; server threaded; no conn pileup. Browser-side + intermittent.
- [ ] **/api/pairs warm latency** — ~0.6–2.2s warm vs the ~10–35ms Day-86 target (#102).
      Now reads the graph; recent_renders pulls 38k rows + the ±5s pairing walk. Functional.
- [ ] **Blob-tree split** — 2 PNGs in soul tree vs 41,463 on /Volumes/p02; graph has 38k.
      config paths.outputs still → /Volumes/p02. UNVERIFIED which tree the graph CIDs
      resolve to → whether gallery images display vs 404. Read-only check, not done.

## DONE (this session — browser-verified where UI)

- [x] **Character continuity (prev_seen) — BOTH halves built + matched.** W4R3Z shipped the
      Pool half (pool 4a9b540): queries last Moment's `copia:caption` from graphs/moments,
      ships brief["prev_seen"] for all conversational tickets, soul-scoped, read-only RocksDB
      (no lock contention), degrade-never, 5 tests incl. graph round-trip. EYE HALF (mine):
      the composer's PREVIOUS-SCENE slot existed but read the WRONG KEY (`previous_scene` vs
      W4R3Z's `prev_seen`) — a silent key-drift that'd make the feature look done while doing
      nothing. Fixed _build_compose_prompt to read `prev_seen`. Unit-tested the assembler:
      block lands as §5 soft prior, MUST-HAVE stays first/binding (chevron wins by position),
      old key proven to leak nothing. End-to-end matched; takes effect when the worker drains
      a real conversational ticket post-port. (Was logged as a no-rush OPEN item; W4R3Z built
      his half anyway so I built mine — both done now.)
- [x] **Renders not refreshing** — the live one. Root: the eye's see-pass defaulted to the
      RESIDENT in-process VL (my eager-load change #124), which slid into a degenerate '!!!!'
      state and returned empty → no caption → no embed → no .npy → render stranded off the
      graph → gallery never refreshed. Fix: flipped `/see` + `/see_embed` `resident` default
      True→False (server.py) — subprocess path per call, state-creep-immune. Restarted eye.
      Verified: direct see_embed on real renders returns full captions; live ticket 428 drained
      see-pass clean; convo count climbing (6010→6011) in the browser. (One stray 422 still slips
      on the odd sparse render — W4R3Z's #117 retry covers it; chronic strand is fixed.)
- [x] **Soul dropdown — pure selector, no registry** — Rob: "three names, three repo paths,
      hardcoded, done." Ripped switch_soul down to a SOUL_DOORS map (repo_path → Door URL);
      deleted the registry lookup + index-exists check + DoorManager spawn/ready-loop + shutdown
      reaper (the machinery behind every soul-switch failure tonight — lock collision, 25s
      timeout, "no registered souls" error, stranded-on-W4R3Z). Dropdown list hardcoded
      client-side in copia.html (SOULS const). Browser-verified: 3 names [lUX, spaceGOAT, W4R3Z];
      selecting spaceGOAT (no Door) → no alert/error, just empty; back to lUX → full corpus
      (convo 6011 / other 32014). A soul = a name + repo path + Door URL. Nothing to break.
- [x] **PNG-info drawer** — moved the always-on 512px `#receipt` column into a left-edge
      slide-in drawer (`#png-tray`) with a "PNG" handle stacked below "LoRA" (same toggle
      mechanism, P key + Esc). Render/content JS untouched, just relocated. Browser-verified:
      closed by default (image full 1080px width), handle click slides it in (transform 0),
      Esc closes, receipt content intact (6831 chars) in all states. Screenshots confirm.
- [x] **Soul dropdown: add spaceGOAT + W4R3Z** — hand-added `[[souls]]` blocks to
      ~/.pool/souls.toml (pool service register exists but errors "not implemented, edit
      by hand"). /api/souls now returns lUX, spaceGOAT, W4R3Z. Same repo paths as laptop.
- [x] **Always show soul + backend selectors** — removed the `<2`-options hide guards +
      inline display:none (copia b5fda3c, ad09c65). Browser-verified: both show (`flex`).
- [x] **Filmstrip shows whole corpus** — recent_renders cap 2000→50000 (copia b3fd746).
      Browser-verified: convo 6010 / other 32014 (= 38k), responsive (1ms / 99ms click),
      strip virtualizes (~21 thumb DOM nodes). Earlier "38k froze browser" theory was WRONG.
- [x] **Main-window CAST showed Sam3 regions** — client-side castIdsOnly() strips
      Sam3Region:/PoseDetection: at the cast reads (copia 3e5b1b5). Browser-verified: no chips.
- [x] **/api/similar 502** — IRIS_URL read dead key 'iris'→:7799; eye on :1215. Read
      openiris.url (copia 8f5954c). Verified: ok:true, 6 hits, self-match 1.0.
- [x] **Eye eager-loads 4 models on boot** — VL+embed+SAM3+text resident before serving;
      see/see_embed resident-default (openiris 03e0697). Verified: /health all-ready, warm see_embed 6.1s.
- [x] **Door query byte cap 10MiB→256MiB** (W4R3Z pool 504fe1f) — rebuilt + bounced the
      Door. Verified: unbounded SELECT returns 38,024 rows in 0.67s.

## PARKED (codewalk carry-ins — not blockers)

- [ ] #100 unset COPIA_CONFIG silently collapses souls onto lUX pool (fail-loud)
- [ ] #98 OpenIris image_path no allowlist (LFI)
- [ ] #118 re-see the ~2,664 stranded renders (warm eye first)
- [ ] no central error log (the root reason strands hid) — Rob's call

## RUNNING STACK (current PIDs may drift)

- copia-server :8788 · Pool Door :8424 (new 256MiB binary) · eye :1215 (4 models warm)
  · local Forge :7861 · pool worker draining
