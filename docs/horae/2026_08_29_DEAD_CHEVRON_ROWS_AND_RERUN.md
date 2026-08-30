# The 120 dead rows of 2026-08-29, and how to re-run them

Status: RECORD + RERUN RECIPE. Rob's instruction (2026-08-29, morning):
do **not** requeue anything now — the drained queue is wanted for m3rc's
batch-3 Salad tests. Keep track so the work can be re-run later.

Written by nomia. Nothing in this document has been executed.

---

## What died

120 queue rows in lUX's queue, all from one shotlist family fired at
01:02 local this morning. Five files, 24 shots each:

    .shotlists/20260829-010213-hothouse-lamplighter-outfit-portrait.md
    .shotlists/20260829-010213-hothouse-lamplighter-reveal-part1-portrait.md
    .shotlists/20260829-010213-hothouse-lamplighter-reveal-part2-portrait.md
    .shotlists/20260829-010213-hothouse-lamplighter-intimate-portrait.md
    .shotlists/20260829-010213-hothouse-lamplighter-bare-portrait.md

(paths relative to `/Users/rob/repos/7R1PL3F0RC3/lUX`)

Queue rows: ids **57656 – 57778** in
`/Users/rob/repos/7R1PL3F0RC3/lUX/.horae/sqlite/queue.db`, status `dead`,
`origin='direct-chevron'`, `mode='render_see'`.

Selector, if the rows themselves are ever needed:

    SELECT id, payload FROM requests
     WHERE status='dead' AND origin='direct-chevron'
       AND updated_at >= '2026-08-29T15';

Timeline (local time):

- 01:02:33 – 01:02:58 — all 120 enqueued, priority 2 (bulk lane).
- 01:02 – 08:44 — waiting, behind the rest of the bulk lane.
- 08:44:56 – 08:47:33 — claimed and killed, 120 of them, in 2m37s.

Every one died at claim-time validation with `attempts = 0`. **None of them
ever reached a GPU.** No render time was spent; the loss is the pictures,
not the compute.

## Why they died

`direct-chevron` sends `mode = render_see` with a `chevron` field and no
`prompt` field. That was Pool's contract — Pool expanded the chevron from the
soul graph into a verbatim prompt before rendering. Horae never had that
expansion on the `render_see` path; its only chevron handling lives in the
composing path (`compose_render_see`). So the row arrives with no prompt and
no way to make one, and claim-time validation fails it:

    claim-time validation: payload.prompt: render_see needs a prompt

Two doors disagree, and that is the actual defect:

- Pylai's enqueue door says `render_see requires: prompt or chevron`
  (`src/horae/pylai.py`, `validate_body`) — it **accepts** a chevron.
- The worker's claim-time check says `render_see needs a prompt`
  (`src/horae/poolqueue.py`, `validate`) — it **rejects** a chevron.

A row that can never run is accepted at the front and killed at the back,
hours later, after waiting its turn in the bulk lane.

## This is not new — today just made it visible

`direct-chevron` + `render_see` last succeeded on **2026-08-06 07:17**.
Since then every one has died. The daily counts:

    2026-08-06   1     2026-08-17   1
    2026-08-07   5     2026-08-22   2
    2026-08-11   4     2026-08-27  27
    2026-08-15   5     2026-08-28   1
                       2026-08-29 121

167 rows total. Before Horae took the drain the deaths came from the far
side, as `/run 422 Unprocessable Entity: render_see needs prompt` after 3
attempts; since 2026-08-27 they die instantly at claim time. Same cause,
faster failure. The trickle stayed invisible because hand-fired chevrons are
rare; a 120-frame shotlist run is what finally made it look like an event.

## The re-run: it does not have to wait for the fix

The five shotlist files are intact on disk, 24 shots each, and — checked —
they contain **no canon tokens** (`&being`, `@place`). The text is already
fully written prose. So chevron expansion had nothing to do for these frames;
the chevron lane was being used only out of habit.

That means the same 120 frames can be re-fired down the lane that works
today, with no loss of intent:

    coquette prompt --file .shotlists/20260829-010213-hothouse-lamplighter-outfit-portrait.md
    coquette prompt --file .shotlists/20260829-010213-hothouse-lamplighter-reveal-part1-portrait.md
    coquette prompt --file .shotlists/20260829-010213-hothouse-lamplighter-reveal-part2-portrait.md
    coquette prompt --file .shotlists/20260829-010213-hothouse-lamplighter-intimate-portrait.md
    coquette prompt --file .shotlists/20260829-010213-hothouse-lamplighter-bare-portrait.md

`coquette prompt` is `direct-prompt` + `render_see` + `prompt` — the exact
lane that rendered every other shotlist today without trouble. Run it from
lUX's repo root, and check the batch size against whatever m3rc's experiment
wants before firing (Rob is moving to batch 3 max).

What NOT to do:

- Do not re-fire with bare `coquette --file …`. That is the default burst,
  which is `direct-chevron`, which is the lane that is broken. It would die
  the same way.
- Do not re-fire with `--compose`. That routes to `composed-chevron` /
  `compose_render_see`, which hands the text to the composer to reword and
  embellish. Different pictures. The whole point of the direct lane is
  verbatim.
- Do not purge lUX's dead rows until this is re-run. The chevron text is the
  only copy that lives in the queue, and there is no reason to lose it early.

## The fix, when it is time

The faithful repair is to teach Horae to expand a chevron into a verbatim
prompt on the `render_see` path — restoring what Pool did: graph expansion,
no composer. The pieces already exist in
`horae/plugins/chevron/resolve.py` (`expand`, `git_lex_lookup`); today they
are only wired into the composing branch of `worker.py`.

Whatever is decided, the two doors must stop disagreeing — and **if only one
of the two validators can change, change the enqueue one.** That is not
symmetry for its own sake. Selkie supplied the piece that settles it: the
producer's ledger for this run reads *"432 images, zero errors."* The fork
that fired it checked what it could see, saw a clean enqueue, and reported
success — because the permissive enqueue validator told it the rows were
good. So the loose front door does not merely admit an unrunnable row; it
manufactures a confident success report for work that can never run, and
then the row is indistinguishable from a normally-waiting one for as long
as the bulk lane is deep. Here that was 7h42m with nobody attached.

Tightening the enqueue validator turns that into a refusal in about 200ms,
at the point of the mistake, with the caller still on the line to be told.
So: the enqueue door either does the expansion and stores a prompt, or it
refuses a chevron-only `render_see` on the spot with a named reason. It must
not keep accepting work the worker will certainly kill.

A second design target, from the same incident: **small constant losses hide
indefinitely.** One to five dead rows a day went unexamined for three weeks;
120 at once became an investigation within the hour. Any surfacing built for
this should be designed against that asymmetry — a rate that never trips a
human's attention is exactly the rate that accumulates. Selkie is building
the producer-side half for herself: a landing check that counts frames
actually on disk for a run's tickets some minutes after firing, against
frames promised. A fire-time success report needs a landing-time
confirmation or it is a guess.

Related: this is the same shape as the busy-versus-unschedulable distinction
in `2026_08_29_CAPABILITY_ROUTING_AND_THREE_CLOCKS_SPEC.md`. A job that can
never run should be refused where it is submitted, loudly, not accepted and
silently killed at the far end.
