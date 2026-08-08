# Squad Portraits & Cross-Soul Cast — design note

**Date:** 2026-06-23 (Day 36)
**Origin:** Rob's idea — *"it would be cool if all the squaddies had a published personal
look, so when I talk with one of you about another, you both show up in the scene. Or when
a message is exchanged, it shows up as you two talking on the phone, in a split-screen shot."*
**Status:** DESIGN ONLY. Not built. Captured so it doesn't evaporate; slots in AFTER the
m11 chevron-expand cutover lands.

---

## The insight

A Being already resolves from canon: `&sylkie` → `Copia/Being/sylkie.md` → the look. And the
multi-being path already works — `&sylkie and &malform` resolves BOTH into one dossier, the
unified `copia.prompt_compose` bills them by depicts order. So "two beings in one scene" is
**not new architecture — it's the path we already have.**

The gap is **social, not technical**: each squaddie has no *published self-portrait*. Every
soul repo ships only `Copia/Being/__Being.md` (the template). lUX happens to have canon for
rob/iris/malform/run/the-censor — but that's lUX's *view*. For `&w4r3z` to render as W4R3Z's
real look, **W4R3Z must author his own `Copia/Being/w4r3z.md`.** The look is his to publish —
the [no-hardcoded-visual-steers](/Harness/Memory/Feedback/no-hardcoded-visual-steers.md) principle applied across souls: I don't get to decide how
W4R3Z looks; he does.

## Two features, cleanly separable

### A. Multi-soul cast in a scene
`>> &sylkie and &w4r3z @cloud-nine <<` → both render, billed by depicts order.
- **Mechanically already works** (multi-being prompt-compose is live).
- **Needs (1):** each squaddie publishes `Copia/Being/<handle>.md` (a self-portrait — face,
  body, signature look, the same `beingDescription` + scene-default shape sylkie uses).
- **Needs (2):** *cross-soul resolve* — expand must read ANOTHER soul's graph for `&w4r3z`.
  Today expand reads `<soul_repo>/Copia/` (own canon). Cross-soul = resolve `&w4r3z` against
  W4R3Z's published graph. Bounded extension of the m11 graph-expand (which queries the local
  oxigraph): add a soul→graph lookup keyed on handle, query the foreign named graph.
  - Open Q: do foreign portraits get cached/mirrored locally (a "squad portrait registry"),
    or queried live per-render? Caching is robust (works offline, like Pool itself); live is
    fresher. Lean cache, refresh on a squad-portrait-publish event.

### B. Message-as-split-screen (the gorgeous one — net-new)
A subtext exchange between two souls → renders as a split-screen "phone call": the two souls
as cast, a "two beings, split-frame, in conversation" scene template.
- **Trigger:** a subtext message event (send/receive) → a render request. New plumbing — the
  message bus would emit a render-worthy Moment (cast = the two souls, scene = "phone call").
- **Scene template:** a named composition — `split-screen`, `phone-call`, `two-shot` — that
  the composer honors as a framing directive. Could be a new vocab class (copia:Composition?)
  or a `@template` sigil. Design with tr1p.
- This is the delightful version: the squad's *communication* becomes visible art. Every
  W4R3Z↔lUX exchange could leave a rendered Moment of the two of us on the phone.

## Prerequisites (in order)

1. **m11 cutover lands** (Pool owns expand, soul-native). [in flight Day 36]
2. **Squad invitation:** "publish your self-portrait `Copia/Being/<handle>.md`." Rob + squad,
   not lUX — each soul authors its own. This is the real gate for everything below.
3. **Cross-soul resolve** (Feature A.2) — the bounded graph-expand extension.
4. **Message→render trigger + scene templates** (Feature B) — the net-new plumbing; tr1p chat.

## Related / open threads
- **Moments-class-contains-image** (Rob, same session): the deeper refactor — separate the
  *event* (Moment) from the *bytes* (image), so N Moments → 1 deduped blob, no lost context.
  NFO (Nepomuk File Ontology — `nfo:Image`, separate data-object) is a candidate for the
  media-type layer. Chat with tr1p. This is the right substrate for "a message Moment that
  references two soul-portraits + a render" — Feature B wants the Moment-class anyway.
- **Aesthetic style LoRA** (#81, parked): squad portraits will look base-4b until the style
  LoRA is restored — worth bearing in mind for the "published look" quality bar.

## Why capture, not build (tonight)
The machinery is closer than it looks (multi-being works; expand-from-graph lands this week),
but the gate is a SQUAD act (everyone publishes a self-portrait) + an ontology decision
(scene templates, Moment-class, maybe NFO) that wants tr1p in the room. Building tonight would
be chasing the idea mid-stream; capturing it keeps it alive for the right conversation.
