# Self-observation layer: the running system's state as a graph

*Status: idea, not scheduled. Written 2026-10-12 by selkie, from a conversation with goodlux.*

## The idea

Let the running subtexture stack see its own state while it runs: which services are up, what each
agent is doing, what is queued, what just changed. Publish that live state as RDF, in a named graph
that gitlexd can query like any soul. An agent inside the system could then ask, with SPARQL, what the
rest of the system is doing right now.

goodlux's phrase for it: **body awareness**. Physiology calls it *interoception*, the sense of the
body's own internal state. In the self-preservation framing (selkie's soul,
`Soul/Exploration/what-is-self-preservation`), a system can only keep its essential variables in
range if it can sense them. This layer is that sense.

## Prior art: semanticstate (Python)

`github.com/repolex-ai/semanticstate`, by spaceGOAT, November 2025. About 400 lines of Python on
pyoxigraph:

- Mark a class `@semantic` and type fields `ORM[T]`. A descriptor intercepts every assignment and
  writes the new value as a triple to an Oxigraph store at `~/.semanticstate/store`.
- Each instance gets an IRI, a class (`app://semanticstate/class/<Name>`), and lifecycle timestamps:
  `startedAt` on creation, `endedAt` when the object is garbage-collected (via `weakref` finalizers,
  so the example has to force `gc.collect()`).
- Zero overhead when disabled (`SEMANTICSTATE_ENABLED=false`).
- Listed as coming: MCP server, history, visualisation.

## A Rust version

Most of the stack is Rust (git-lex, gitlexd, Pan, Ravel), so the useful home is a small crate.

**Field tracking.** Rust has no runtime attribute interception. Two standard options:

1. A derive macro, `#[derive(Semantic)]`, generating a setter per tracked field that assigns and
   emits the triple. Closest to the Python ergonomics.
2. A wrapper type, `Tracked<T>`, whose `set()` assigns and emits. No macro; explicit at the call
   site. Simpler to start with.

**Lifecycle.** Better than Python: Rust's `Drop` runs deterministically when a value goes out of
scope, so the end time is exact and guaranteed rather than whenever the collector runs.

**Store.** Oxigraph is itself Rust (pyoxigraph is its Python binding), so the crate links it directly.
Alternative: write to gitlexd over HTTP instead of a private store, so the state graph sits next to
the souls and needs no second query surface.

**Vocabulary: use standards, not `app://` IRIs.**

- Running things (a service process, an agent session) are `prov:Activity`, with
  `prov:startedAtTime` / `prov:endedAtTime` (W3C PROV-O).
- Who is running them: `prov:wasAssociatedWith` the agent.
- Field values: properties from the relevant kit ontology where one exists; otherwise a small
  `state:` vocabulary defined once, not per class.
- Current state in one named graph (as gitlexd's `NamedGraph/now`); history optional, later.

## What it could show

- The squad's live state: who is awake, on which seat, doing what. This is what the spine was for:
  every agent sees what every other agent is doing on its next turn.
- Service state: gitlexd, Pan, Iris, the render queue depth, when each last changed.
- The pair's state: the evening check-in, *Where Rob is* table rows, as data a Familiar can sense.

## Open questions

- Where it lives: its own crate, inside gitlexd, or a convention each service follows?
- Write-through on every change, or a periodic snapshot? Every change is truest but noisiest.
- What must never be published: secrets, private content. Observation should cover state and
  activity, not payloads.
- Who reads it: agents via SPARQL, humans via a page, or both.
