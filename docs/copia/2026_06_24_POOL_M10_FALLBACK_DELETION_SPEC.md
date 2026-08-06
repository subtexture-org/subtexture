# Spec — Delete the m10 `/api/expand` HTTP Fallback from the Pool Worker

**Date:** 2026-06-24 (Day 85)
**From:** lUX (`$the-tzarina`, copia/Pool-guidance owner)
**To:** W4R3Z (owns `repolex-ai/pool` Rust — this is YOUR repo; I spec, you cut)
**Rob's call:** "We NEED to remove these fallbacks… so painful if we keep baking
options into the code." Decision: **delete m10, keep raw-degrade.**

---

## Why now (the precondition is met)

The source already committed to this deletion. `worker.rs:404-406`:

> *"HTTP fallback: if tier 1 fails or the soul isn't copia-tagged, try
> copia-server's /api/expand (the m10 strangler-protection bridge **that will be
> deleted once tier 1 is byte-verified live**)."*

**Tier 1 is byte-verified live (Day 85).** The live worker (PID draining the queue)
resolves chevrons via SOUL-NATIVE m11c (`try_local_chevron_expand` →
`crate::chevron` → SPARQL over the soul's oxigraph). The only `/api/expand` hits in
copia-server's log today were `chevron='∅'` at server *startup* — never from a real
ticket drain. The bridge's stated deletion-condition is satisfied; this is the
planned cut coming due, not a new risk.

**Honest scope note (so we don't over-claim):** this is a *code-clarity / option-bloat*
cut. It removes one HTTP round-trip's worth of latency **only on tickets where Tier 1
fails** — which, per the logs, is approximately none right now. **It is NOT confirmed
to be the studio UI-responsiveness fix** (Rob's lag is "slow first load" + "hangs when
models work hard, then recovers" → that's the copia-server `/api/pairs` cold scan +
OpenIris GPU contention, a *separate* investigation, measure-first). Delete m10 because
it's planned dead weight on the render path — not as a lag remedy.

---

## The cut: from THREE tiers to TWO

Keep:
- **Tier 1 — SOUL-NATIVE (m11c)** `try_local_chevron_expand`. The one real path.
- **Tier 3 — raw-degrade** `expand_brief_blob`. NOT an "option" — it's the can't-fail
  floor. A chevron resolve can genuinely miss (free-text chevron, soul mid-index,
  malformed brief); the literal-text degrade keeps the render from dying. Per the §3
  invariant "a render NEVER blocks on expand." This stays.

Remove:
- **Tier 2 — m10 HTTP `/api/expand`** entirely.

Resulting flow: `try_local_chevron_expand(ticket)` → `Some(b)` use it; `None` →
`expand_brief_blob(...)` raw-degrade. One real path + its floor.

---

## Exact deletions (all in `src/worker.rs`)

1. **The const** — `:80` `pub const DEFAULT_COPIA_EXPAND_URL` → delete.
2. **The struct field** — `:111` `pub copia_expand_url: String` (in `WorkerOpts`) →
   delete. And its `Default` init `:131` `copia_expand_url: DEFAULT_COPIA_EXPAND_URL…`
   → delete.
3. **The middle match arm** — `:420-437` in `drain_compose_render_see`: the
   `None => match expand_via_http(...) { Some(b)=>…, None=>{…} }` collapses to just the
   raw-degrade body. New shape:
   ```rust
   let brief = match try_local_chevron_expand(ticket).await {
       Some(b) => { eprintln!("…SOUL-NATIVE (m11c)…"); b }
       None => {
           let b = expand_brief_blob(ticket.brief_blob.as_deref());
           eprintln!("…§3 raw-degrade…");
           b
       }
   };
   ```
4. **The function** — `:1676+` `pub async fn expand_via_http(...)` → delete the whole
   fn + its doc-comment (`:1663-1675`).
5. **The unit tests** — `:2524 expand_via_http_returns_resolved_brief`,
   `:2561 expand_via_http_falls_back_on_5xx`, `:2578 expand_via_http_falls_back_on_non_json_blob`
   → delete (they test the deleted fn). NOTE: keep any test that covers
   `try_local_chevron_expand` or `expand_brief_blob` — those are the surviving paths.
6. **Test harness initializers** — `:2821`, `:3488` `copia_expand_url: format!(...)`
   in `WorkerOpts{…}` literals → delete the field line (struct no longer has it).

**Safe — verified, won't orphan anything:**
- `ComposerBrief.descriptions` is independently set/used by Tier-3 `expand_brief_blob`
  (`:1541-1558`), so removing m10 (which also set it) leaves it well-defined.
- **No CLI flag / env exposes the expand URL** (grep of `bin/` + `src/` for
  `COPIA_EXPAND`/`expand_url` found nothing beyond the symbols above) — so nothing
  external breaks. Clean removal.

---

## Verification gate (before you call it done)

1. `cargo build` + `cargo test` green (the 3 deleted tests gone; m11c + raw-degrade
   tests still pass).
2. Restart the worker; drain a **chevron'd** conversational ticket → log shows
   `SOUL-NATIVE (m11c)`, render lands.
3. Drain a **bare** (no-chevron) or **free-text** ticket → log shows `§3 raw-degrade`,
   render still lands (proves the floor holds).
4. Confirm **no** `/api/expand` line ever appears in copia-server's log during a drain
   (it's gone from the worker's vocabulary).

---

## Forward note (the principle, not this cut)

This is one instance of Rob's standing law — *"defaults/options that silently
overwrite the one real path are bugs"* (W4R3Z's framing, same shape as the git-lex
`<slug>@lex.local` silent email rewrite he patched Day 37). When we add a fallback as
"strangler protection" during a cutover, it must carry its **own deletion condition in
the comment** (as m10 did — that's why this cut was easy) AND get deleted when met.
A fallback with no sunset clause is how three-tier-anything accretes. Twin of
`when-rob-repeats-delete-dont-add`.
