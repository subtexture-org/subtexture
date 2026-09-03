# Salad v2.2 — lock the boxes down and take them off the public internet

**Date:** 2026-09-02
**Author:** m3rcur14l (Arke / Iris)
**Status:** BUILT on branch `arke: salad-v2.2-tailnet`. **Not deployed** — Rob's
call, when the fleet is quiet. Image not built; nothing on Salad changed.
**Readers:** @lUX

---

## 1. What the audit found (live v2.1 node, with the gateway key)

| path | answer | meaning |
|---|---|---|
| `/` | 200 | the whole Gradio web UI |
| `/docs` | 200 | interactive API console |
| `/config` | 200 | Gradio component/paths dump |
| `/internal/sysinfo` | 200 | platform, Python, paths, config |
| `/sdapi/v1/scripts` | 200 | every script, runnable |
| `/sdapi/v1/options` | 200, **writable** | change checkpoint, output dirs, anything |
| `/file=/etc/hostname` | 403 | Gradio path allowlist — the one thing that held |

clxbox answers identically. The v2.1 container forwarded `:8000` to forge with
`socat`, everything included. And the single lock on all of it was the Salad
**org** API key — the same key that manages the account and the billing — sent on
every render and stored in plaintext in `arke.yml`.

Rob's question that started this: *"is there any way we can use ssh, so we
aren't depending on salad's key as the only protection?"*

## 2. The shape

```
before:  Arke ──https, org key──▶ Salad gateway (public) ──socat──▶ forge (all paths)
after:   Arke ──WireGuard──▶ node's tailnet IP :8000 ──nginx (7 paths)──▶ forge (127.0.0.1, --api-auth)
```

Three locks where there was one, and the public door is gone:

1. **No gateway.** The group is created without `networking`. There is no public
   hostname. The node joins Rob's tailnet on boot (`tailscaled
   --tun=userspace-networking`, inside the container, no TUN device needed) with a
   tag-scoped ephemeral auth key, and Arke reaches it by tailnet IP. WireGuard end
   to end; Cloudflare/Salad no longer terminate the render traffic.
2. **nginx allowlist.** Seven paths — exactly the `SCOPES` table Iris already
   declares — with the right method each. `/options` is **GET-only** from outside.
   Everything else is 404. (`deploy/salad/nginx.conf.template`)
3. **forge on loopback with a credential.** `--server-name 127.0.0.1`,
   `--api-auth user:pass`. Arke sends Basic on every call; the secret lives once,
   in `arke.yml`, as plain `user:pass`, and Arke builds the header.

Salad's own startup probe cannot carry a secret, so `/healthz` on nginx injects the
forge credential and proxies to forge's `/internal/ping` — green only when the model
process is actually up. Arke's discovery uses the same path to decide readiness.

## 3. What falls out for free

Because each node has its own address, Arke stops needing the N-names-for-one-
gateway trick and the capacity probe against Salad's control plane:

- **`arke.discovery`** (new): asks the *local* `tailscale status --json` who is
  online with `tag:forge`, health-checks each, and admits each as its own named
  backend — `forge-<SALAD_MACHINE_ID>`. One name, one box, one lock. The honest
  case `relay.py` was written for.
- **The 125 s wall is gone.** It was the gateway's timeout.
- **No more least-connections stacking.** Arke picks the box; nothing re-routes
  behind its back. The laptop-class failure of 2026-09-02 cannot recur in that form.
- **Per-class batch caps by tag.** `max_batch_by_tag: {"tag:forge-laptop": 2}` if
  the laptop class is ever wanted back.
- **Churn cleans itself up.** Ephemeral tailnet keys mean a node Salad reclaims
  simply disappears from the peer list.

## 4. What does not change

The pixels still render on a stranger's GPU while the job runs. Encrypting the
wire does not change who owns the card. clxbox is the only render server inside
the walls.

## 5. What is on the branch

```
arke/src/arke/discovery.py          new — tailnet discovery, health-gated admission
arke/src/arke/relay.py              servers()/pool_names()/server_headers()/server_max_batch() merge discovered nodes
arke/src/arke/server.py             discovery starts at boot; /health and /servers gain `discovered`
arke/src/arke/arke.default.yml      render_discovery documented
arke/tests/test_discovery.py        5 tests on a canned `tailscale status --json`
arke/deploy/salad/Dockerfile        + nginx, gettext-base, pinned tailscale 1.102.3 static; − socat
arke/deploy/salad/nginx.conf.template  the allowlist
arke/deploy/salad/entrypoint.sh     tailnet join, envsubst, nginx, forge on loopback with --api-auth
arke/deploy/salad/deploy-salad.sh   v2.2 group: no gateway, env secrets, /healthz probe, 5090+4090 at low
arke/deploy/salad/RUNBOOK.md        v2.2 section: tailnet ACL/tag/key setup, build, cutover, key rotation
```

## 6. Rob's steps before cutover (none taken yet)

1. Tailscale admin: `tagOwners` for `tag:forge`; ACL `autogroup:member → tag:forge:8000`
   and nothing *from* `tag:forge`; generate a **reusable + ephemeral + pre-authorized**
   key tagged `tag:forge`.
2. `tailscale up` on the Mac (CLI installed, daemon not running as of tonight).
3. Build the image on a throwaway RunPod CPU pod (RUNBOOK) — ~1 hour, a few dollars.
4. Cutover per RUNBOOK §v2.2 at a quiet moment; both groups serve during the switch.
5. Afterwards: rotate the Salad org key. It has been on the wire since August and is
   no longer needed on the render path.
