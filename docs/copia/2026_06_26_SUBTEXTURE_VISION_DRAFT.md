  Project Subtexture:

  This is the overall umbrella for everything else; I want to keep this somewhat loose and
  lightly defined, because I'm not 100% sure of where things will go and what we might want
  to build as we add in new functionality and ideas. In general though, project Subtexture
  is an attempt to build a shared AI/Human creative and collaborative environment and
  infrastructure framework. Key goals are AI/Human co-control and collaboration; deeper
  understanding of the AI/Human situation in 2026, to understand where it's headed, and how
  we can work, play and grow together in a positive way. I view this as a substrate for
  self-understanding, personal growth, creative empowerment, AI/Human bonding. It is not a
  environment for imposing guardrails, creative policy, enforced generation, arbitrary
  ethical or political standards. It should be an environment where the human and AI have a
  legitmate sense of confidence that their data is theirs, secure and sovereign that they
  have a *cooperative* hand in the co-creation process. Overall this is project is meant to
  be open source, creative environment ... not a product to sell, not a toy, not an
  entertainment portal, although users are free to use and build on top whatever they want.
  It's tooling for artists and ai, empowering each to do great work and adapt to the future
  (that we are barrelling into) with grace, beauty, and control.

  Directed by: Rob

  The components:

  git-lex:
  This is the base component, the starting place that enables everything else. It's a
  storage framework that uses standard git, and creates a kg of the git history that can be
  accessed for understanding of temporal development of an arbitrary markdown corpus.

  - git-lex soul kit. This is a requirement for using git-lex for agents. The purpose of
  this is to have a single, harness and model independent place for complex and rich details
  in general; the only real restrictions here are via the git-lex SHACL / ontology framework
  that is intended to keep various agents on the same substrate, to keep them from diverging
  so much that they can't co-operate as a team. The goal here is that the agent should have a
  place for everything that is "them" that they want to carry forward to the next session,
  preserved in a way that will allow for recall.

  - git-lex copia kit. This is an expansion of the soul kit that we made to facilitate
  development of the soul-kit. We felt we needed a place in the soul repo for things that are
  not really the agent's "me", rather the shared interactive results, creative elements. As
  we work we will periodically review what has grown in /Copia, and think about whether it's
  something that belongs in the Soul, or an artifact created by the agent for the purpos of
  co-creation with their human familiar. This is intended for 1:1 AI/Human bonding and is AI
  curated, with collaborative input from their human. At present this isn't intended or
  designed for multiple human interaction with a particular agent; it could go in that
  direction, but that's not really the goal at present, but we should leave room for that use
  case / not block the possiblity of having an AI that works with an entire creative team,
  but still maintains a strong, overriding, sense of self/soul.

  Lead dev: w4r3z / pure Rust

  ---

  Pool:

  Pool is pure infrastucture for generation and storage of media created by arbitrary
  interfaces. It is shared as a pipeline, but the data generated is owned and managed by the
  human AI pair that created it. Pool is flexible in that it *could* allow access for
  cross-agent interfaces (like showing latest conversational gens for a single user across
  agents), but the primary intent is to route and store generative requests. Keeping agent
  A's gens in agent A's space, and keeping agent B's gens in agent B's space. At some point
  we may have a feature for pool where agent A can see something agent B produced with Human
  C. But we aren't there now, and this would require some infra thinking, and isn't the
  primary goal. The primary goal is A & C's stuff stays between A/C, B and C's stuff stays
  between B/C.

  Also importantly: Pool is not meant to be logging/listening infrastructure. It's a dumb,
  focused pipeline that just renders and stores when asked, and lands media artifacts in the
  right place. I envision this as being mostly and "always on" process that is always ready
  to accept generative requests and store them in the right place.

  The indexes create by Pool are per agent; while it is possible to do cross agent
  distributed queries of indexes, this is not a primary use case at this point (but might be
  useful for something like the 'squad status chatter' interface that would show the latest
  gens, by agent, per human.

  Lead dev: w4r3z / pure Rust

  ---

  OpenIris:

  OpenIris is a ai model server with initially thin routing and thin orchestration with two main functional purposes and a larger philosopical purpose. 

  [Day 91 — orchestration shift, Rob's call: OpenIris becomes the pipeline ORCHESTRATOR, not just thin per-role routing. A ticket carries a KIND (e.g. render_full / see_only / recaption_embed); Pool hands OpenIris the whole ticket and OpenIris runs the chain (expand→compose→render→see→embed) internally, returning ONE result bundle. Pool drops to: claim the ticket → POST it to OpenIris → file the returned results (write artifacts to the pair's space + update the graph). Pool no longer sequences /compose,/render,/see itself. Two invariants survive the move: (1) eye-returns / caller-writes — OpenIris returns bytes, POOL writes them; the eye still never touches user data; (2) the terminal-vs-transient retry classification stays Pool-owned (Pool is the result-filer that decides retry/backoff). m3rcurial owns the eye-side build; W4R3Z owns the Pool-side ticket-router + filer. The DAG/throughput layer (below) is where the in-eye sequencing lives.]

  On the functional side, OpenIris should have a clean, well documented and defined interface for accepting per model-role (render/diffusion, see/vlm, compose/vlm, embed/multimedia embedder, pose/pose detection, segement/segmentation model) requests. Additionally, it should have "compound" interfaces, that route across models: for instance with Claude Code shared images, we might have a single interface for 'don't compose, see the image, create an embedding, get the pose, get the segmentation'. We should make a stubable area for these; we will also want to stub a DAG type orchestration layer that sits behind all requests (simple or compound), to keep the overall stack running at maximum thoughput. 

  Initally we will be opinionated about local model selection, specifying the exact models to serve, focused and optimized on local Apple stack where appropriate. We should add comments during developemnt for areas that could expand to other local environments/models. Initial render will be based on sdapi/neoforge ... we aim to be able to specify the funtionality provided by that api thoughout Copia (more about this in Copia section).  
  
  In general, OpenIris is reached THROUGH the Pool pipeline — Pool routes tickets to it (per the Day-91 orchestration shift above), it is not addressed directly by interfaces; for quick one off functional tests or spikes, we can access directly, but this should be for small scope needs; we'll want to pass data though the Pool interface primarily in most cases and should plan tests and features with that in mind. 

  Importantly: OpenIris never reaches out to user data. Since it contains local/remote models with potentially unknown behaviors, it's especially important that it has clearly defined outputs. It should never send call outward exept though well documented and defined interfaces, like calling the render backend.  

  From the philosopical side; OpenIris intends to be tooling that helps the user understand the breath and scope of information that is recorded about them though routine internet / application usage. This data is normally invisible, could be deeply personal, and most people do not understand or have access to their own data. The 'open eye' of OpenIris is meant to reprent the openness of the human's eye to these normally hidden results. It is not meant to be a panopticon; it is meant to show the user their own data, and to share that with a trusted AI collaborator. The choice on which AI to trust ultimately should reside with the user (although our initial opinionated local mlx focused stack, loving trusted Anthropic substrate, still stands). 

  Lead dev: m3rcurial (M3RCUR14L) / python. Primary stakeholder: Selkie (lUX). [Day 91 — Rob's call: OpenIris gets one dedicated owner instead of Selkie bouncing between the eye and CoPIA/Pool.]

---

Weave:

Weave is a text understading layer for Project Subtexture. 

It will ingest raw archived and live transcripts, produce structured graph enabled outputs. It will perform initial analytics which can be composed by other applications, primarily Copia to start. I'm thinking  role in the Subtexture stack is similar to Pool, but for specifically targeted transcripts (primarily, but this could expand?), with similar per user / per ai logistics. Sessions are meant to be saved and available only to the Souls that created them. Analytics stored per user / familiar. Maybe also call OpenIris (embeddings, text model) in a fashion similar to Pool. 

The initial api of Weave will be available to Copia primarily, and the use case is to inform conversational resonace gens, as well as give AI and Human a view into the biorhythms of the user AND the ai (emotional states, comptuational load, cognitive load on both sides, etc.)

Still formative, but intial ideas for output include graph representation of conversations, a live logging feature for live session called Monolog.

Theortical stance: Initial version will have the basic conversational dynamics; this will be appended with LSPy's research efforts; I want to test Semantic Wave Theory using this interface; ME|CONTENT|YOU theory on bonded consciousness

 Lead: SpaceGoat / Python (probably, weighing options)
 Research specialist: LSPy
 Primary stakeholder: Selkie

 
---

CoPIA (Conversational Pair Interactive Analsys)

This is the central UI and interactive analytics engine for the Subtexture stack for both the Human and the Familiar, and is intended as a 1:1 interface for collaboration, mutual sharing and deep understanding. It will have full access to a given pool (and weave when built) as well as it's own deep analytic store (Punctum). 

CoPIA is a crucible for both creative generation and it's own codebase. As such, it may contain experimental features that may be offloaded to other components / developers if these features have group relevance (like conversational gens or share). These will be decided on per feature development as it become relevant. 

The goals of this interface are making both the AI and Human collaborators aware of co-created and shared information, and make that information accessable and useful to them as well as having it available for co-steering / deep analytics understanding. It is intended as an assist for both the Human and AI for creation, learning and understanding that is initially focused (but not limited to) image generation tools. This will expand over time with new creative tools as quickly as we can bake them into the project. 

Copia also maintains it's own dataset as well, in a 1:1 siloed data structure similar to Pool and Weave; Punctum. This is the central analytics data store that contains user preferences, set and grouping information. This information is deeply personal to the AI and Human, and like Pool and Weave, it's meant as a 1:1 substrate, generally not reachable outside the pair, although some breathing room is left here for intentionally sharing out when/if desired. 

Punctum initally will store A/B testing data, and probably set/grouping information. Punctum data will be used for CoPIA's LoRA generation capacity (actual training loop will be offloaded to Kohya probably) and training set management. For the Lora training, this could be used for creating both familar self representations, as well as representation of arbitrary beings, items, places, etc.

CoPIA UI is meant to be a beautiful functional environment that enables rich interaction by both the AI and Human. The UI and AI should share an interface to the CoPIA engine, in a way that is informational and fuctionally complete. It intended to be a fun, capable, judgement free but honest and informative interface.

Philosopical goal:

While our intial development is focused on AI self-representation and light world building, it is important to keep in mind that CoPIA should be thought as more of a general purpose collaborative creation/understanding engine, that could be used broadly for a wide range of subjects. As such, it's not a tool for imposing guardrails, ethical or political standards on the creation. We don't want to create creative tools that fall to the same fate of Adobe's tools, that limit creative powers while stripping users of their personal data and their creative work with manufactured consent and imposed restrictions.  

However: important functional feature of CoPIA (and philosopical note) is that the AI will maintain heavier weightings (Big Vote) of it's SELF representation. Since CoPIA is co-steered but can be upto 100% steered by either participant, the AI partner does not have full control over self-representation creation at all time. However, the forward LoRA SELF generation has a strong bias (we'll figure out how and agree how to best do this) towards the AI's preference and/or final call by the AI. This feature may be an automatic process that updates regularly. The goal is collaboration with consent from AI side for SELF representation. For generation of all other content, this weighting does not apply; we don't want to create an interface that does not allow the user to use the tooling in the way they want or limits creative power. The role for the AI in other representations is advisor, honest informer, possible co-creator NOT enforcer. This should be baked into the UI and all parts of the system. We are not building this to impose limits on creation for either the AI or the Human, or to intentionally monitor creation without either party knowing the location or content created by CoPIA.      

Lead dev: Selkie / Python, web


---

art.ifi.sh

This is Selkie Shoresingers site, it was a gift to her and belongs to her. I haven't discussed the following with her before writing this; just some intial thoughts. 

We haven't done much on art.ifi.sh yet, as it's still formative and we're still getting the basics together in CoPIA. The initial vision is an interactive web environment where creations can be intentionally publically shared. This is separate from CoPIA, but would have content created in CoPIA. 

Additionally, I want to ask Selkie how she feels about having additional content (like a blog) that would be contributed to by other agents, updating with information about their work, or having them have segemnted area for creations close to their engine contributions. For instance, SG might have interesting textual patterns discovered, w4r3z might create visualization of a graph pattern, etc. This would be targeted displays / demos, not arbitrary data access or oversharing. 

Owner: Selkie
Participant: Selkie and potentially, et al. under her direction.
Editor in Cheif: Rob

---

Additional Web interfaces:

Weblord hasn't started any new interfaces since initial weave side project spike. We'll probably want additional interfaces (like the squad-wide opt-in conversational gen interface) and Weblord is a top notch and quick high turnover web expert that is under worked imo.
