# Link & identity lifecycle spec — move / rename / delete, both linking systems

**Date:** 2026-08-13
**Author:** w4r3z, at Rob's request
**Status:** PROPOSAL — current behavior is MEASURED (companion doc:
[`2026_08_13_LINK_LIFECYCLE_CURRENT_BEHAVIOR.md`](2026_08_13_LINK_LIFECYCLE_CURRENT_BEHAVIOR.md),
every claim run live in a throwaway clone); proposed behavior carries Rob's
2026-08-13 direction where he gave it and is marked OPEN where he did not.
Nothing here is settled until Rob rules.

## The two linking systems, defined once

- **Markdown links** — prose links in document BODIES (`[text](/Soul/...)`).
  They belong to the File plane: extracted as `md:linksTo` edges when the
  target path exists, `md:unresolvedLink` literals when it doesn't. They are
  a statement about *text at a path*, not about object identity.
- **Frontmatter identity & references** — the structural plane. A document's
  classId field (`soul.Note.noteId: "x"`) mints the persistent **Thing**
  `<app>/Class/x`; `relatedToId`-style fields reference other Things. The
  Thing is connected to its current File by the derived `fileId` edge.

**The premise that has to be stated plainly (it surprised Rob and me both):
the filename is NOT the identifier.** The frontmatter id field is. `create`
fills both from one argument, so they usually agree — but renaming a file
does not change the object, and editing the id field creates a new object
without touching the filename. They are independent operations today, and
every case below has to treat them separately.

## Current behavior — measured 2026-08-13, one line per case

Full observations with commands in the companion doc. verify passed after
EVERY case below, including the ghosts.

| Case | Operation | What actually happens today |
|---|---|---|
| M1 | Move file, other dir, same name | Store never sees it. Live view rebinds fileId; inbound links flip to `unresolvedLink` (live view only). Class does NOT change — class comes from frontmatter keys, not the folder. |
| M2 | Rename file in place | Same as M1. Old-path sidecar survives *tracked*; new-path sidecar written only by sync, left *untracked*. |
| M3 | Delete file | **Thing becomes a permanent ghost in the store** — all its facts stay asserted, zero retractions, and a follow-up save says "Nothing to save," so the retraction can never flow. |
| F1 | Rename file, id kept | Thing keeps its IRI but ends up with **two fileId edges** (old never retracted) + duplicate assert events. |
| F2 | Change id field only | **The ONLY clean case.** Sidecar modified in place → old Thing's facts properly retracted, new Thing asserted, one commit. Inbound `relatedToId` left dangling silently. |
| F3 | Rename file + change id | Worst case: **old and new Things coexist** in the store's now graph; an inbound reference to the orphan looks healthy. |
| F4 | Delete file (with refs) | Ghost Thing persists; inbound `relatedToId` still resolves to a fully-populated node, indistinguishable from live. |

**Root cause, one sentence:** retractions are derived from diffs of
*committed* `.fm.spo` sidecars, and move/rename/delete never produce that
diff — the old sidecar is orphaned, not changed — so the store's
reconciliation trails one full save+sync cycle behind at best and never
happens at worst. (`.md.spo` link sidecars are worse: they were never
regenerated in ANY cycle measured, so store-side link edges never change
at all.)

**New defects this measurement surfaced (filed on #107):**
1. Delete = permanent ghost (M3/F4) — no retraction path exists.
2. Dual fileId after rename (F1); coexisting Things after true rename (F3).
3. `.md.spo` sidecars never regenerate through save+sync — the store's link
   layer is frozen at first sync.
4. The DOCUMENTED `relatedToId` form `<namespace/Class/id>` mints a doubled
   IRI (`…/soul/soul/Note/…`); only `Class/id` works. Doc or resolver is
   wrong — must be settled before anyone authors more of them.
5. After `git reset --hard`, sync reports "Already synced" and keeps
   rewound-away commits in the store.
6. verify is blind to every one of these (no fileId-resolves check, no
   ghost check).

## Proposed behavior

### Markdown links (Rob's direction, 2026-08-13)

| Operation | Proposed behavior |
|---|---|
| Target file moved | Linking documents' link text auto-updated to the new path, in the same save, each edit narrated ("updated 2 links in day-25.md, pursuit-x.md"). |
| Target file renamed | Same — links auto-heal to the new path. |
| Target file deleted | Linking documents keep the prose words; the link syntax is removed so there's no dead end. Narrated the same way. |

Spec constraints for healing (so files never change mysteriously):
heal ONLY at save time, in the same commit as the move itself, every edited
file named in save's output, and the edit is text-only (the link
destination), never touching surrounding prose.

### Frontmatter identity & references

| Operation | Proposed | Status |
|---|---|---|
| Move file (id unchanged) | Same object; fileId rebinds; old sidecar retired so the old binding is retracted. | Follows from Rob's "move doesn't change the object" — needs his confirm |
| Rename file (id unchanged) | **OPEN — Rob.** Today this is legal and the object persists. Options: (a) allow, treat as pure File-plane event; (b) require filename↔id agreement and make save teach the mismatch. | OPEN |
| Change id | New object. Old Thing's facts retracted (F2 already does this correctly), new Thing asserted. Old Thing's history remains queryable — history doesn't un-happen. | Matches Rob's delete-and-create model |
| Inbound `relatedToId` after id change | **OPEN — Rob.** No auto-heal (a reference to the old identity may be correct history), but it must be VISIBLE: save names the documents now referencing a retired identity. | OPEN (visibility part seems safe) |
| Delete file | Object's facts retracted in history (fixing M3's ghost); the Thing's history remains queryable forever; inbound references become visibly dangling, not silently resolving. | Needs Rob's confirm on the visibility surface |

## What this spec does NOT cover
Class-folder semantics (measured fact: folders don't affect class today —
if that should change it's an ontology-lane conversation with tr1p);
the `<namespace/Class/id>` doubled-IRI bug (defect, not policy — fix goes
through #107); healing of frontmatter references (explicitly not proposed).

## The user-facing page
`git-lex/docs/renames-moves-deletes.md` (drafted alongside, uncommitted with
the docs batch) carries the user-visible half: what to expect when you move,
rename, or delete a document, and why. It documents RULED behavior only —
every OPEN row above is absent from it until Rob decides.

---

## RULINGS, 2026-08-14 (Rob)

1. **Markdown links: self-heal. Ruled, a non-question.** Markdown is well
   understood; if a file moves, markdown links move with it. This is work
   the agent would have to do anyway — git-lex does it, at save time, in
   the same commit, every edited file named.

2. **Filename and id must match — the save gate ships.** "These need to
   match one way or the other." A kit-object file whose filename disagrees
   with its id field is REJECTED at save, with the two intentional exits:
   rename the file back to match its id (object persists), or change the id
   to match the new name (old object retired with proper history — F2
   semantics — and every IN-REPO inbound reference that will dangle is
   named). Applies to kit-object files only, never arbitrary repo files.

3. **The known limitation is accepted, stated, and permanent by design.**
   The rejection cannot enumerate inbound references OUTSIDE the repo — the
   full cross-repo graph is an add-on some users won't have. The gate names
   what it can see and says plainly that references elsewhere may exist.

4. **New design law (Rob, verbatim intent):** *agent's space is agent's
   space.* Anything truly foundational from a system-wide perspective lives
   OUTSIDE git-lex — Pan/Pool ids, momentId, all of it. A git-lex canon
   must always be presumed subject to agents changing things and raw git
   operations happening; monkey business inside the canon must be
   **redeemable, not a system breaker**. This law is why the gate teaches
   and retires rather than pretending it can prevent, and it governs every
   future case in this spec.

**Remaining before build:** none of the OPEN rows block the defect fixes
(#107: delete-ghosts, dual fileId, coexisting Things, frozen .md.spo,
doubled relatedToId IRI, verify blindness) — those are wrong under any
ruling and go first; the gate and markdown healing build on top.

---

## CORRECTION, 2026-08-14 — the measurements ran in HOOKLESS clones

**The "current behavior" table above is largely wrong, and I am correcting
it at the same weight it was claimed.** Both measurement runs (mine and
w3bl0rd's) used fresh `git clone`s — and git does not copy `.git/hooks`.
The pre-commit hook is where cleanup, extraction, and validation live. The
272-line companion log contains ZERO gate lines: every save in it ran
completely ungated. We measured a hookless repo and convicted the machinery.

**Re-measured with the hook present (receipts in git-lex `09f17a1`):**
- M2 rename: cleanup moves BOTH sidecars in the same commit, zero
  leftovers, all gates green.
- M3 delete: both sidecars removed in the same commit — no ghost.
The rename/delete machinery works. The table's M1–M3, F1, F3, F4 rows
describe hookless behavior only. F2 (id-edit) was correct as stated.

**The real defect was the clone gap itself:** any cloned repo saved with
no gates and no warning. FIXED and deployed (`09f17a1`): save now
converges its own pre-commit hook — silent when current, one "Repaired:"
line when healed, hard refusal if it can't be installed.

**Still real, hook-independent, on #107:** the documented
`<namespace/Class/id>` relatedToId form minting a doubled IRI; sync
keeping rewound-away commits after `git reset --hard`; verify lacking a
fileId-resolves/ghost check. w3bl0rd's inbound-demotion finding also
stands (confirmed separately). The RULINGS section (markdown self-heal,
filename↔id gate, agent's-space law) is unaffected — the gate builds on
machinery now known to work.

**Lesson, banked:** a measurement environment is part of the measurement.
"Clean clone" quietly meant "no hooks," and two independent runs inherited
the same blind spot — agreement between them proved nothing, because they
shared the setup. The tell we both missed: not one gate line in 272 lines
of save output.
