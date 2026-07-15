# CoPIA client / server / backend — the route architecture

_Filed 2026-07-13 (Day 103 · Rob + lUX). This is the terminology-and-boundaries doc
Rob asked for after we kept blurring "is CoPIA a client or a server." It firms up: what
the three roles are, what the route namespaces are for, and the trust-boundary law that
keeps us from slapping on endpoints that quietly become open doors. Written BEFORE moving
code, so the law is on paper first and future-us (and future users, whom we won't be
sitting next to) can't drift off it._

---

## 1. The three roles (say them once, never blur again)

CoPIA is **a server that ships its own client.** Not an anti-pattern — it's what Jupyter,
Plex, Syncthing, and git-web all are. The confusion was vocabulary, not structure. Fixed:

| role | what it is | direction |
|------|-----------|-----------|
| **CoPIA server** | the authoritative Python process. Owns the **controls** (the truth), runs **HookComposer / the tee**, serves **views**. One server per Familiar. | authoritative to clients; a **client** to its backends |
| **client** | anything that speaks the routes: the **browser UI** (`copia.html` + JS), the **`cosee` CLI**, and **the Familiar** (reads the hook, which is the tee's output). **None is privileged.** | speaks the route contract |
| **backend** | what the server is itself a client *of*: the **Door** today; N backends tomorrow (switchable, ~like Lightroom loading a different catalog). | the server calls out to these |

> **Naming in flight (2026-07-13):** the "Pool Door" is being pulled out of Pool into its
> own thing — think **Subtexture Door** — a *unified query interface* over Soul + Pool +
> Weave (+ maybe Copia facts). This makes the vocabulary cleaner, not messier: CoPIA, the
> CLI, and the Familiar are all clients of **one Door**, which is itself a client of N
> stores. It also raises the stakes on the "Door serves results, not paths" discipline
> below — a unified Door over four substrates absolutely cannot leak file paths; it speaks
> query-in, results-out. This doc says "the Door" throughout; read it as the Subtexture Door
> once that move lands.

```
   clients  ──HTTP──▶  CoPIA server  ──▶  backends
  (browser,            (controls =         (Pool Door
   cosee CLI,           truth, tee,          today; N
   Familiar)            views)               tomorrow)
        the contract          authoritative        it's a client here
```

**The unlock:** the routes are NOT "serving ourselves." There is more than one client
(browser, CLI, Familiar) and they must all agree on ONE truth. That is *why* the HTTP
contract exists even on one machine — not accidental self-service.

**The inversion we already rejected (keep it rejected):** CoPIA acting as an *endpoint/
plugin of some other app* inverts who's authoritative. The server is a client to its
**backends**, never a plugin of a peer. Rob killed that; it stays killed.

---

## 2. Two registries, three routes (the whole surface)

Truth and renderings each get ONE generic route backed by a registry. Adding an item is a
**declaration**, never a new endpoint. This is the anti-maintenance-nightmare move: the
registry IS the routing table.

| route | backed by | what it is |
|-------|-----------|-----------|
| `GET/POST /api/control/<id>` | **control registry** (`src/copia/controls/`) | the **truth** — dials & pointers, `get()` / `set(value, actor)`, actor-checked server-side |
| `GET /api/view/<id>` | **view registry** | **read-only renderings** built *from* controls + backend queries. Holds no state. |
| _(the hook / tee)_ | **HookComposer** | the same collected data, teed to Familiar (`hook_text`) + panel (`panel_html`), byte-identical |

- **Add a control** → one declaration in `controls/*.py`. Zero endpoint code. The generic
  handler looks it up by id, checks actor against `ACTORS`, calls `get`/`set`.
- **Add a view** → one registered function. Zero endpoint code.
- **The URL id IS the control id** — `/api/control/co_seeing`. There is no place to invent
  a mismatched name, so names can't drift by construction. ("Names match the controls" is
  satisfied *structurally*, not by discipline.)

**Why `/api/pairs` was rotten (the emblem):** it was a *bespoke-named* endpoint holding
its own snapshot of render/armed state — a second source of truth that drifted from the
control. Under the generic-route rule that class of bug is **unwritable**: you don't get to
author a bespoke reader. Rob's rage-delete of it was correct.

---

## 3. `/ui/` vs `/api/` — the trust boundary made visible

Localhost is **NOT** an authorization boundary. Any process or agent on the machine can hit
`127.0.0.1:<port>`. So the namespace split isn't cosmetic — it's the trust boundary drawn
where you can see it. Split on **"does this route expose a contract, or serve this browser's
pixels":**

- **`/api/`** — the **stable, public-ish contract.** The routes you'd put in Swagger:
  controls (get/set truth), views (read-only renderings), the hook/tee. **Any** client
  speaks these, so they're built to that standard: **actor-checked, validated, no assumption
  about who's calling.**
- **`/ui/`** — **server-to-its-own-browser plumbing.** Static assets (`copia.html`,
  `weave.html`), no-store page delivery, watchdog/reload machinery. Serves the **pixels**,
  not the **truth**. A `/ui/` route is **read-only and truth-free** — it must never mutate a
  control. If a `/ui/` route is tempted to write state, it's mis-filed; it belongs at
  `/api/control/`.

**The co-steering "aren't these the same?" resolution:** they're never the same *route*, but
a widget uses **both**. The co-steer *truth* lives at `/api/control/<id>` (the contract every
client speaks). The co-steer *widget* (HTML/JS that draws the slider) is served from `/ui/`
(plumbing). **The pixels come from `/ui/`; the truth flows through `/api/`.** It feels like one
thing because you experience one widget — but it's plumbing driving a contract, and keeping
them in separate namespaces is what stops "it's just the UI" from smuggling in truth-mutation.

### The law (one line)

> **`/api/` is the contract (any client, actor-checked, validated). `/ui/` is this-browser
> plumbing (static, read-only, truth-free). Truth only ever moves through `/api/control/`.**

**The bonus — the audit becomes trivial.** "Are we leaving doors open?" → "list every `/api/`
route; confirm each is a **control** (actor-checked) or a **view** (read-only). Anything that
is neither is a bug, visible at a glance." The namespace IS the classifier; bespoke holes
can't hide.

### One honest exception, named so it isn't hand-waved

`pairsee` is a *slightly* special view: it renders the **tee panel** so panel and hook stay
byte-identical, so its body calls `_composer.fire()` (shares the single renderer) rather than
hand-assembling. That's fine and it *belongs* as a view — it's read-only, holds no truth — but
the reason it's allowed is visible: it reuses the tee, it doesn't fork it.

---

## 4. Current state vs. this target (no fiction)

What's **already true** (verified 2026-07-13):
- One process, bound to **`127.0.0.1`** (`server.py` `HOST = "127.0.0.1"`), a
  `BaseHTTPRequestHandler` that serves both static UI files and `/api/...` routes.
- Controls carry `bind/get/set` on the base `Control` (each expresses its own value).
- `pairsee` view exists (`GET /api/pairsee`, calls `_composer.fire()`).
- A **single-tier preview cache** already exists: `THUMB_MAX = 384`, `?thumb=1`, `.thumbs/`,
  lazy-generate + backfill (see `2026_07_04_THUMBNAIL_SIZES.md`).

What's **the target, not yet built** (the migration):
- Generic `GET/POST /api/control/<id>` backbone (today controls have bind/get/set but no
  generic route in front of the whole registry).
- `GET /api/view/<id>` registry; move `pairsee` onto it as the first registered view.
- `/ui/` namespace for static/plumbing (today static is the flat fall-through handler).
- Migrate live widgets onto the two doors (each widget names one control or one view).

**Binding policy (forward direction):** **design remote-capable, deploy localhost-intimate.**
The clean route contract already makes a remote UI *possible* — preserve that (widgets go
through routes, never reach into server internals). But keep the bind at `127.0.0.1` because
CoPIA is **intimate infrastructure** (one human, one Familiar). Binding `0.0.0.0` turns a
private crucible into a network service and *that's* when the auth / actor-over-the-wire /
who-is-this-client conversation must happen. Not before there's a real reason.

**The 1:1 is the thesis, not a limitation.** `actor` on `set()` and the Human/CoSteer/AI
taxonomy *encode* "one human, one Familiar." Two humans or two Familiars on one server is a
different product; build the crucible excellently before smearing it multi-tenant.

---

## 5. The performance marker (Lightroom)

The bar, made falsifiable: **can CoPIA move through a corpus as fast as Lightroom moves
through a catalog?** The transferable architecture (not the GUI):
- **The fast browse path never decodes the original.** Browse reads a **pre-rendered preview
  cache**; the full render is only decoded on demand (loupe / 1:1). We have tier-1 (384px
  thumbs); a mid-tier for the loupe is the gap.
- **Views query the backend; they never carry the corpus.** A filmstrip view holds a
  *cursor/selection* (a control) and the frames stream from the Door as **cached thumbnails**
  — never N full renders baked into a payload. This is how the pattern survives 1M photos.

Detailed Lightroom/darktable/digiKam findings (caching, UI framework, darktable integration,
the HTML/JS ceiling) live in a separate research report filed the same day — see the dated
research doc. The load-bearing verdict: **HTML/JS is sufficient for browse-and-steer to
Lightroom's bar IF the server builds the preview cache; darkroom-grade develop (true 1:1 on
huge files, color-managed wide-gamut editing, masking) is where we integrate darktable rather
than reimplement it.**

---

## 6. Storage & cache decisions (from the darktable research)

### CoPIA reaches Pool ONLY through the Door — never Pool's filesystem

The smell to avoid: the fast path assuming **local file paths into Pool**. The moment Pool is
remote/cloud, a path is meaningless. So the discipline (already in the memory: *"the Door
abstracts the path; never scan for it"*):

> **The Door serves bytes/results, not paths.** CoPIA asks *"give me the preview for cid X at
> size S"*; the Door answers with **bytes** (or a signed URL it vends). CoPIA never opens a
> file in Pool's storage and never knows if Pool is a local dir, an S3 bucket, or a machine
> across the country. Storage location is Pool's private business, behind the Door.

**Preview generation belongs at the Door, next to the storage** (not at CoPIA pulling full
renders across the wire to thumbnail them — that's the one thing Lightroom is built to *never*
do). This answers the cloud/web-product/multi-agent question with a straight face: previews are
made where the bytes are and vended out; nothing full-res crosses the wire to browse. The
cloud variant is free — the Door can vend a **short-lived signed URL** so the browser fetches
the preview straight from a CDN and neither CoPIA nor the Door proxies bytes. Bytes-or-URL is
one method behind the Door; we don't need the URL path now but the architecture admits it.

CoPIA's own preview cache (today: `.thumbs/`, 384px) is **legitimate and stays** even in the
cloud case — it's CoPIA being a good *client* (a hot local cache of what the Door vended), not
CoPIA reaching around the Door. Same cache, correct owner.

### Lift darktable's cache *pattern* — do NOT share its cache

Tempting idea, rejected for a concrete reason (verified from source): darktable's cache is
**content-addressed by SHA1 of the library path**, and its catalog **dies on an existing lock**
(PID files, "terminates immediately"). Sharing darktable's actual cache would couple us to its
key scheme *and* its exclusive lock — CoPIA couldn't read a preview while darktable held the
catalog, and vice versa. That re-creates the `/api/pairs` mistake at the storage layer: two
owners, one store, guaranteed drift/contention.

**So: lift the blueprint, own the building.** Copy the *design* — mip-JPEG pyramid on disk,
hash-addressed, per-level dirs, plus the in-RAM `memory.collected_images` rowid-windowed
collection query (that's how darktable virtualizes 1M rows: SQLite does the windowing, not a JS
array). Keep our own store. Then if we later run `darktable-cli` as a per-image render worker
(PNG is first-class input for it), the two caches coexist peacefully instead of fighting a lock.

### `synchronous=OFF` — allowed for rebuildable, WAL for the only-copy

darktable runs `PRAGMA synchronous=OFF` / `journal_mode=MEMORY` because its DB is a **pure
rebuildable cache** of on-disk images+XMP. They didn't pick that for fun — there's likely a
real night/day speed difference. The honest rule is **not** a blanket ban:

> **`synchronous=OFF` (+ friends) is fine for the parts that are a rebuildable cache of Pool**
> (the preview index — lose it, regenerate from the Door). **Use WAL for anything that is the
> only copy** — **Punctum** (CoPIA's own preference/review data), which is NOT reconstructable
> from Pool.

Concretely this points at a split: the cache-y store reckless-and-fast; the Punctum store
durable. Two DBs, or two attached DBs on one connection — the durability setting follows *"is
this the only copy?"*, not a reflex. All *image* data lives in Pool; CoPIA's durable surface is
just Punctum.
