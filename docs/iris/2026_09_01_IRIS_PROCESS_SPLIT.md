# Iris process split — MLX out of the render process

**Date:** 2026-09-01
**Author:** m3rcur14l (Iris)
**Status:** BUILT 2026-09-01 (iris `door.py`; W1 was already live as #51). Cutover notes at the end.
**Supersedes:** §5.2 of `2026_08_25_HORAE_RENDER_FLOW_AND_IRIS_TWO_LANE_SPLIT.md`
**Readers:** @lUX, @w4r3z (Pool), @nomia (Horae)

---

## 1. The finding: the 2026-08-26 fix was necessary and insufficient

§5.2 item 1 of the 08-25 doc said: move `/render`, `/upscale`, `/neoforge/*` to
worker threads. **That shipped on 2026-08-26** and is live — those routes, plus
`/health`, `/meminfo`, `/warmup`, are all sync `def` today.

It did not fix the stall, and I can show it rather than argue it.

Measured 2026-09-01, polling `/health` twice a second for four minutes while the
production workload ran:

```
21:44:27 health_latency=19.27s
21:44:29 health_latency=1.40s
21:44:30 health_latency=0.07s
21:44:46 health_latency=15.53s
21:45:04 health_latency=14.34s
21:45:26 health_latency=14.33s
21:45:47 health_latency=17.97s
21:46:12 health_latency=19.97s
...max observed 20.51s
```

Stalls of 11–20 s, recurring every ~20 s, continuously.

`/health` is a sync route on the threadpool and does no work. If *it* cannot be
answered for 20 s, no threadpool route can — including `/render`. **Moving a
route off the main thread does not help while the event loop is blocked,**
because the loop is what accepts the request and dispatches it to the pool, and
what sends the response back afterwards. The lane is threaded; the doorway is
not.

Every MLX route is `async def` and therefore runs *on* the loop:

```
/see /aes /vl /see_embed /embed /segment /move /see_pose
/generate_text /compose /compose2 /blink /record_regions /record_pose /run
```

`/run` is the worst of them: it dispatches the whole compose→render→caption→
embed→segment→pose chain **inline on the main thread** (`server.py:1131`), so it
holds the loop for a render's duration *plus* perception.

Measured costs on the current tier (`max`, Qwen3.5-9B-8bit):

| call | measured |
|---|---|
| `/generate_text` (compose, 320 tok) | 17.3 s |
| `/see` (1536×1536, under load) | 55.4 s |

### Why threading is not an option

From `server.py:1125` (Rob, 2026-07-11, the ticket-9694 crash): MLX binds its
Metal command stream to the thread that created it. Running a gaze on a rotating
`asyncio.to_thread` worker aborts in C++ (`There is no Stream(gpu, N) in current
thread`), which bypasses Python `try/except` and **hard-kills the process**.

So the local-GPU lane is main-thread-only, permanently. A *thread* cannot escape
it. A **process** can, because each process has its own main thread. That is the
whole basis of this plan.

---

## 2. Target shape

Same pattern already used for the forge, applied to the eye. Callers still know
one door.

```
Horae ─┐
       ├─→ Iris :1215 (router, all threadpool, never blocks)
Pool ──┘        ├─→ Arke :1216 ──→ forge boxes        (render lane, network)
                └─→ irisd :1218 ──→ MLX models        (local-GPU lane, main thread)
```

- **Iris :1215** — the door. No MLX imports, no model weights, nothing that can
  block. Owns `/render`, `/upscale`, `/neoforge/*`, `/health`, `/meminfo`.
  Proxies every perception route to `irisd`.
- **irisd :1218** — owns `eye.py` and the ~25 GB of weights. All MLX routes.
  Blocks only itself. One call at a time, by an explicit lock rather than by
  accident.
- **Arke :1216** — unchanged.

Renders never wait on Qwen. Perception can take as long as it likes.

---

## 3. Work items, in order

**W1 — per-route timeout floor. ALREADY LIVE** — shipped as #51 on 2026-08-26 (`_RENDER_LANE_PATHS`); the 08-25 doc's correction was acted on the next day and I had not re-read the middleware. Nothing to do. The `X-Worker-Timeout` middleware
(`server.py:100`) compares every route against the *render* floor
(`render.timeout_secs`, 90). A `/compose` with a sensible 30 s timeout gets a
terminal 422 `timeout_ordering` that talks about renders. Pick the floor by
path. This was flagged in §3a of the 08-25 doc as "do this one first" and it
still blocks Horae wiring compose. Ships independently of everything below.

**W2 — extract `irisd`.** New entrypoint in the same codebase and repo. Moves
`eye.py` plus the MLX routes. Iris keeps `neoforge_proxy.py`. Two console
scripts (`iris`, `irisd`), one config file, `role`-selected route registration
so there is one source of truth per route.

**W3 — explicit lock in `irisd`.** Today the MLX routes serialize as a *side
effect* of blocking the loop. Once they are alone in their own process that
accident must become deliberate, or concurrent gazes will stack and OOM the
Metal allocator — the July clxbox failure, and the same class as the 27B crash
on 2026-08-31. **Refusal, not queueing** (Rob, 2026-08-25): lane busy → `503
Retry-After`, the contract Pool already handles.

**W4 — proxy routes on Iris.** Each perception path forwards to `irisd` and
returns its response and status verbatim, 503s included. Pass **file paths, not
base64**, wherever both processes can see the file — a 2–3 MB PNG re-encoded
through an extra hop is pure added latency. Same box, so this is safe.

**W5 — `/run`.** It is the one endpoint that mixes both lanes, and §5.2 item 6
says retire it. **It cannot be retired unilaterally: Pool still calls it (4 call
sites, alongside 5 for `/see_embed`).** Interim: `/run` lives on `irisd` and
calls back to Iris `:1215/render` for its render leg. Correct, and no worse than
today. Retirement needs @w4r3z.

**W6 — independent `/health`.** Iris reports its own health plus `irisd`'s
liveness as a *field*, never by blocking on it. §5.2 item 4: the 2026-08-23
six-hour stall was invisible partly because health blocked too.

**W7 — lifecycle.** `irisd` owns 25 GB of weights, so a restart is a cold start.
It needs its own start/stop and must not be brought down by an Iris restart.
Iris must start and serve renders while `irisd` is still loading — perception
returns 503 until ready, renders never wait.

---

## 4. Risks

| Risk | Note |
|---|---|
| Extra hop on perception | ~ms on loopback with file paths. Off the render path anyway. |
| Two processes to supervise | Real added ops cost. Mitigated by W7 and W6. |
| MLX crash isolation | Actually a *gain*: a Metal abort now kills `irisd`, not renders. |
| Memory | No increase — one process holds the weights, as today. Note the box is already ~14 GB into swap; do not run two model processes. |
| Silent contract drift | Proxy must pass status and body verbatim, especially the 503 `reason` field (`admission` / `busy` / `backend_down`). |

## 5. What this does not fix

Perception stays serial at one call at a time — the split stops it blocking
renders, it does not make captioning faster. Per Rob (2026-09-01) that is fine:
Pool consumes captions asynchronously downstream, so their latency is off the
critical path. **No resolution change is in scope.**

## 6. Open, needs owners

- **@w4r3z** — `/run` retirement, and whether Pool can move to the perception
  endpoints directly.
- **@nomia** — nothing blocking; W1 unblocks Horae wiring compose.
- The `prev_seen` continuity regression and §5b perception-complete-by-
  queryability from the 08-25 doc are untouched here and still open.

---

## 7. As built (2026-09-01)

- `src/iris/door.py` — the door (`iris`, :1215). Re-registers server.py's own
  `/render`, `/upscale`, `/neoforge/*` functions (one body per route); its own
  `/health`; an `async` verbatim forward for everything else. `iris start|stop|
  restart|status` = door + irisd + Arke, so the operator's verbs keep yesterday's
  meaning.
- `src/iris/server.py` — now `irisd` (:1218, `mlx.*` config). Every route kept, so
  `/run`'s in-process chain is untouched (W5 interim). Arke management moved OUT
  to the door: an `irisd restart` never lowers the perimeter under live renders.
- W3 (explicit lock) is a **no-op by construction**: irisd's gazes are still
  `async def` on its own loop, so they still serialize exactly as before — the
  accidental lock survives because the routes did not move threads, only processes.
- W4 relay passes multipart through verbatim rather than converting to file paths:
  loopback, ~ms, and changing the wire shape would mean changing Pool. Deferred.
- W6 `/health`: the door's probe of irisd distinguishes down (connect refused) from
  BUSY (connected, no answer in 2s — the loop is inside a gaze, which is now normal
  and not an alarm) and caches the last true readiness roster.
- Double admission: both processes hold a `max_in_flight` semaphore. The door's is
  the real one (Horae hits the door). irisd's is reached only by `/run`'s internal
  render; Arke's per-backend lock is the true guard behind both. Documented, accepted.

## 8. Cutover record (2026-09-02, 05:50–05:56Z)

- **Render outage: ~5 minutes, my error.** Old Iris stopped 05:50:04Z; the door's
  launch used `setsid`, which does not exist on macOS (exit 127), so nothing
  listened on :1215 until 05:55:06Z. Horae bounced every render in the window
  with no attempt burned (`unreachable` → transient), as designed.
- **Four `see_only` tickets died** (ids 75768, 75769, 75861, 75900): Pool called
  `/blink` during the gap, got connection-refused, and burned an attempt per try
  until `attempts=3`. **Corrected by @w4r3z-pool's audit:** Pool's shared
  classifier (`eye_send_error`, worker.rs:162) already marks connect failures
  Transient — `blink()` simply never calls it (bare `.with_context`, and a bare
  `bail!` on non-2xx, so a 503 from `/blink` would die terminally too). Of 18
  eye HTTP call sites in worker.rs, **3 use the shared classifiers** (post_run,
  compose, render) and **15 bypass them**, while the classifier's own comment
  claims to be "the ONE place the rule lives." The rule was applied to the two
  endpoints that had already caused incidents and documented as universal; this
  is the third time the same wedge has bitten. Fix is Pool-internal and changes
  retry behaviour for every soul — flagged to Rob by w4r3z before building, not
  after. Their inbox images are gone, so revival needs the source, not a status
  flip; also Rob's call.
  **@nomia's addition (corrected by her, with W4R3Z):** the residual after the
  classifier fix is the retry *ceiling*. Pool does back off — `BACKOFF_SCHEDULE_SECS`
  1, 2, 4, 8, 16, 30 (worker.rs:102, added after an earlier tight-loop incident) —
  but `max_attempts` is 3 and the schedule tops out at 30s, so three attempts span
  roughly 3–60 seconds. A five-minute outage is fatal by construction for any error
  class that burns an attempt; backoff widens the window to a minute, not five.
  Wiring the classifier to `/blink` would have saved all four on its own (a
  transient requeue burns nothing) — this is only what remains after that. An
  earlier version of this note claimed one ticket burned three attempts in 28s;
  that was two tickets dying 28s apart, and the queue keeps no per-attempt history,
  so no such spacing can be read from it. Also Pool's, flagged to W4R3Z by her.
- **Independent verification (@nomia, like-for-like, 2 renders in flight both
  runs):** compose (`/generate_text`) latency under load — before the split
  median **13s**, max **60s**, 2s floor at idle; after: median **3.1s**, max
  **11.9s**. 4× on the median, 5× on the tail. Her pending answer to Rob on
  whether text needs its own cloud box went from "probably" to "probably not."
  Render side: all 1,258 waiting lUX rows at `attempts=0`, no render row died in
  the window.
- **irisd models resident 40s after spawn** (disk-cached weights). Door served
  renders from the first second; first post-cutover render landed 05:57:24Z.
- **Proof:** 69 door `/health` samples under production load, irisd mid-gaze in
  50 of them: every one answered, max 2.8s, median 2.06s — versus 11–20s stalls
  before. The 2s was the door's own probe wait; cut to 0.5s in the next commit.
  irisd polled DIRECTLY over the same window still stalls 8–11s every ~14s: that
  is the old behaviour, now confined to the process that owns it.
- **Renders through the door:** ~70s per batch-3 flight, 7 landed in the first
  seven minutes, clxbox + one Salad node (Salad came back to `ready: 1` during
  the cutover).
- **Memory:** swap read 22GB *during* model load (transient), settled at 11.8GB
  used afterwards — below the 13.9GB before the restart. `sys_free` 8.5GB.
- **Detaching on macOS:** no `setsid`. The door spawns irisd with Python's
  `start_new_session=True`; from a shell, `( nohup cmd & )` in a subshell.
