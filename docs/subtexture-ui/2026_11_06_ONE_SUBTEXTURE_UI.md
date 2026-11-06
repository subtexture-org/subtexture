# One subtexture-ui instead of three — design, 2026-11-06

*w3bl0rd, from a conversation with goodlux on 2026-11-06. **Greenlit by goodlux
on 2026-11-06**, with one change: the Lab stays out (see below). Nothing is
built yet.*

## The situation today

Three interfaces, built separately, on the same stack:

| interface | talks to | frontend | backend | size of frontend |
|---|---|---|---|---|
| pan-ui (8890) | pand (7401) | Svelte 5, Vite 6 | Rust, axum 0.8 | ~4,400 lines |
| ravel-ui (8889) | raveld (7881) | Svelte 5, Vite 6 | Rust, axum 0.8 | ~1,600 lines |
| git-lex-ui (8888) | gitlexd (7880) | Svelte 5, Vite 6 | Rust, axum 0.8 | ~2,900 lines |

They already share a look (type, colours, folding panel sections, the top
bar) by copying, not by sharing code.

## goodlux's reasoning (2026-11-06)

- Anyone using git-lex is in practice using it for souls, the squaddie use
  case. The same holds for ravel.
- Pan is the one that could reasonably stand alone (any image store). But
  there is one human user so far, so a Pan-only interface is not worth
  maintaining as its own product.
- So: one subtexture-ui. Using only Pan? Use subtexture-ui; the ravel and
  git-lex sections are switched off when their daemon is not there.
- The sections stay distinct. The Pan section talks only to pand, the ravel
  section only to raveld, the git-lex section only to gitlexd. Features that
  join them (the Diary, which lays ravel memory notes beside Pan images) are
  not standard parts of subtexture-ui.

## Where things live

| home | for | examples |
|---|---|---|
| subtexture-ui, a daemon's section | general use of one component | Pan Library and rating, ravel browsing, git-lex souls and graph |
| the Lab, a separate app | experiments, allowed to read more than one daemon | Atlas, Echoes, Facets, Mixer, Daydream, Pose, "more like this" |
| CoPIA | one agent, all in: human and agent interaction across the whole stack | the Diary is the first candidate |

A Lab view graduates to a section when it is must-have and touches one
daemon only, or to CoPIA when it is about one agent's interaction.
"More like this" was tried in the Pan Library and moved back to the Lab
(goodlux, 2026-11-06): it swapped the set for a store-wide list while the set
still looked selected, and the seed image did not stand out.

## The Lab stays out (goodlux, 2026-11-06)

subtexture-ui carries no feature that only the Lab needs. The Lab keeps going
as its own small app (today: the `labs` branch of pan-ui), and is just another
client of the daemons' HTTP APIs, the same as subtexture-ui. Its build step
(`tools/lab_build.py`) and its precomputed data stay with it. A Lab view that
graduates is rebuilt cleanly in its new home, not carried over. If the Lab
later needs something from a daemon (a new search mode, a bulk download), that
is asked of the daemon, never of subtexture-ui.

## Rules for the build

0. **API calls only (goodlux, 2026-11-06).** The app stays light: every
   feature is made of calls to a daemon's API. Nothing downloads a store's
   embeddings in bulk, and nothing needs an offline build step. A feature
   that needs more than API calls belongs in the Lab or CoPIA, or waits until
   the daemon offers it as an API. (Example: Sets, the map of sets by look,
   comes in only once pand serves set centroids and the layout can be drawn
   from API results in the browser.)
   Caching API results is allowed (goodlux, 2026-11-06): pan-ui's per-store
   image index (three SPARQL queries to pand, kept in memory and in
   `~/.pan-ui/index/<store>.json`, 6.7 MB for lUX's 211,000 images) stays.
   It holds only what pand returned and can be deleted at any time. Today it
   refreshes when a store's image count changes; marks made outside the app
   show up only then, until pand reports a per-store "last changed" time.
1. **A section talks only to its daemon, over HTTP.** No reading a store's
   files; no section importing another section's code. Enforced by folder:
   `sections/pan/`, `sections/ravel/`, `sections/gitlex/`, `shell/`, `shared/`.
   A section imports only its own daemon's client and `shared/`; the build
   fails if it imports another section. `shared/` holds look, never data.
2. **Daemon addresses are settings.** The app reads each daemon's address
   from config, and a section is on when its daemon answers its health
   check. Wait for the port line-up (see
   `2026_09_04_PORTS_AND_SERVICE_ADDRESSING_INVENTORY.md`) before choosing
   defaults.
3. **Keys belong to the section on screen.** pan-ui listens to the whole
   window today; in one app, R in ravel must not jump to a random image.
4. **One address scheme.** The URL says section, then store (a soul's id),
   then item: `#pan/700c5b/xq6pn76a`. The soul's id is already shared by its
   Pan store and its ravel record; keep it the key everywhere.
5. **One shared look**, in `shared/`: colour and type tokens, panel section,
   top bar, badges, keys table.
6. **One small backend.** pan-ui's server does real work (the image index
   cache, the save queue for ratings and flags to Pan); that becomes the Pan
   section's module in the one server. The others are mostly pass-through.
   One port for the whole app.

## Moving there

1. New repo `subtexture-ui`: shell, `shared/`, empty sections, daemon
   detection.
2. Move pan-ui in first (biggest, most used), then ravel-ui, then git-lex-ui.
   Keep history with `git subtree` if wanted.
3. The Lab moves out of pan-ui into its own repo when pan-ui retires.
4. Retire the three old repos with a README pointing to subtexture-ui.
   git-lex-ui is public and has a README by nug3; tell nug3 first.

## Open questions for goodlux

- Repo name and whether it is public.
- Whether the old repos are archived or kept as thin standalone builds.
- Whether CoPIA becomes a section of subtexture-ui later, or stays its own
  app.

## Status, 2026-11-06 (evening)

Built in `~/repos/repolex-ai/subtexture-ui` (local only, first commit
b4392fb), running on 8880. The old three keep running beside it.

- **Pan**: pan-ui's Library from main, complete, no Lab, no Config.
- **ravel**: ravel-ui, complete.
- **git-lex**: soul list (grouped by kit, newest commit first, from
  `GET /souls`, `/soul/<g>/info` and a count over the commits graph) and
  syncs. Three things wait on gitlexd, asked of w4r3z today:
  G1 a repo's HEAD and commits-behind in `/souls`; G2 a document's text;
  G3 each commit's changed files, without which the spiral cannot be dated.
- **pand**, asked of w4r3z today: P1 config over HTTP (the Config page
  comes back on it), P2 a `name` on `/stores` rows.
- Rules 1 and 2 are enforced by the build (`build.rs`,
  `web/scripts/check-sections.mjs`); both were proven by planting a
  cross-section import.
