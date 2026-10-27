# The ecosystem planning repository

Date: 2026-10-27. Status: approved by the operator on 2026-10-27, and amended
the same day with the ecosystem seat (see Resolved during review). Drafted in
the weforge checkout before this repository existed, and moved here with the
plan that implements it.

## Intent

WeForge is many repositories. Each has the structures a code repository
needs: its own issues, its own decision records, its own patches. The
ecosystem is a level above them with the same needs, and it has had no
repository of its own. The attempt to lend it one of the member
repositories failed in a predictable way: ADR 0001 made weforge's `docs/adr/`
the home of ecosystem decisions, and weforge is a code repository that needs
that directory for its own. Two earlier repositories, weforge-work (a Spec
Kit roadmap, last touched 9 September 2026) and weforge-proposals (WeForge
Enhancement Proposals, created 22 October 2026), were each an attempt at the
same problem and each proved more formal than the planning the operator
wants to do.

Meanwhile the operator's Dotflowy outline has become the planning surface
that works: every level of planning in one place, strategy to execution
detail, conversational, read and written by the operator and the agents
together. The outline is private and stays so. It is not being replaced,
projected or duplicated.

This design gives the ecosystem a repository for the structures that belong
in Git, settles how a piece of work that spans repositories is homed, and
retires the two earlier attempts so one place remains.

The repository is also where WeForge's development is moved along. A session's
instructions come from where it starts, so the operator, a person or an agent,
sits in this repository to take the next item off the roadmap and send it on
its way, and the repository's agent instructions give that session its role.
That role is the ecosystem seat, named as every seat is, by the repository a
session sits in (added on 2026-10-27 after the operator's approval of the
first draft; see The ecosystem seat).

The repository is private, and that is a decision, not a default. The
operator's planning of WeForge is intertwined with planning that is nobody
else's business, and the outline already serves that: a private store
reachable from every environment, the private ones and the agents working in
public repositories alike. The ecosystem repository supports the same
private planning in Git, so it has the same visibility. What WeForge
publishes about its conventions is a different thing with a different home,
a public commons, which weforge-commons was the first attempt at and which
WeForge will need again. Private planning, public commons: the distinction
is what earlier attempts kept confusing, and the repository's name,
weforge-ecosystem, is chosen to stand apart from it.

## Goals

- One private repository, weforge-ecosystem, that is the home for work whose
  subject is the ecosystem itself: its decision records, the rules every
  member follows, the list of members, and the description of how WeForge
  plans.
- Every change has exactly one home repository, chosen explicitly before any
  session starts on it, so two sessions never each believe their repository
  is the centre.
- Every issue tells an agent whether it is a home issue or a part of one, so
  an agent never starts on a part without first reading its home.
- weforge's `docs/adr/` returns to weforge's own decisions.
- weforge-work and weforge-proposals are retired explicitly, each pointing
  at the new repository.
- A session started in weforge-ecosystem knows it sits in the ecosystem seat:
  what the seat does at each stage of a change, where each stage's session
  starts, and how it hands over to the next.

## Non-goals

- Replacing or mirroring the outline. The outline keeps every level of
  planning, the Current focus slots, their refill rule and its GTD
  mechanics. None of that is written into the repository.
- A roadmap document in Git. The roadmap is the outline.
- Deploying Docket to the new repository. Docket serves it like any other
  repository once Docket is deployed and its served list grows; nothing in
  this project builds that.
- Tooling. The repository holds Markdown files and uses the ecosystem's
  ordinary Radicle workflow; no generator, no check beyond what a member
  repository already runs on its documentation, unless the builder finds the
  link check from weforge-proposals cheap to carry over.

## Anti-goals

- A second copy of any planning state. Status lives in the outline as one
  line with a link; execution record lives in Git. When a status line in the
  outline grows into a paragraph, that is the signal that some execution
  detail has no repository home, and the cure is to give it one, never to
  copy the paragraph into Git or move the planning out of the outline.
- A "blessed" repository that the member repositories' agents do not read.
  Harmel-Law warns against ADRs kept somewhere developers never go; the
  member pointer and the rule that repository-local decisions stay local
  exist to keep this repository close to the work.
- Three homes for ecosystem decisions. Today there are three (weforge
  `docs/adr/`, weforge-proposals, and decision lines in the outline). After
  this project there is one series in Git, and the outline's decision lines
  cite it.
- Publishing planning. Nothing in weforge-ecosystem is WeForge's published
  material. A convention WeForge wants the world to read is published
  through a public commons when there is one, as a separate act.

## Constraints

- The outline's own rules (its branch "How we use this outline") hold: it is
  the single home for planning state, only the operator and the operator's
  agents read and write it, and it is the only place its own usage rules
  live. The repository describes WeForge's planning for members and outside
  readers in the terms they need (homes, routing, sub-issues, ADRs, how to
  file) and does not restate the outline's internal mechanics.
- ADR 0001 chose Michael Nygard's form, in Markdown, numbered
  `NNNN-kebab-title.md`, numbers never reused, superseded records kept and
  marked. The new series keeps that form.
- Radicle is the forge. Issues have a title, a body and free-text labels;
  there is no native parent-child relation between issues, so the
  convention below is expressed with a label and a body line.
- The ecosystem's precedent for retiring a repository is explicit: the
  README says it is retired and points at what replaces it (WeForge
  Operations, retired 22 October 2026).
- Repository identities are created and changed by the delegates; an
  identity revision needs a delegate majority. WeForge's repositories use
  two delegate sets today: weforge, gazette-works, weforge-commons and
  weforge-internal have three delegates (babbie and the two workstation
  identities, threshold 1); the newer repositories have babbie alone.
  Designer's call: the new repository gets the three-delegate set, the same
  as weforge, because it is the ecosystem's record and must not depend on
  one host. `weforge init` makes the running identity the sole delegate, so
  creation is an init followed by an identity revision signed from the
  other hosts, the procedure the three-delegate repositories already used.

## Approaches considered

Three ways to obtain the repository were considered. The operator chose the
first.

1. **A new repository.** Markdown ADRs in the form ADR 0001 chose, a members
   list, the planning description, and the routing and sub-issue conventions
   as its first ADRs. weforge-proposals and weforge-work retired by the
   WeForge Operations precedent. Cost: one `weforge init` and two
   retirements. Gain: a name that says what it is and no inherited
   machinery. **Chosen**, as weforge-ecosystem, private. It was first
   conceived public; the operator corrected that during review, for the
   reason given under Intent.
2. **weforge-proposals, adapted.** Keeps its Radicle identity, registration
   and WeForge Method connection. Everything else goes: the AsciiDoc proposal
   form, the drafts-as-patches lifecycle, the asciidoctor check, and the
   name. What is saved is one init and a link checker, at the price of a
   history and a name that mislead. Rejected.
3. **weforge-work, adapted.** Spec Kit, a two-axis status scheme, a roadmap
   ledger from September that predates the current direction. Rejected as
   too formal, which is the judgment that already stalled it. Its roadmap
   ledger is read once for decisions still true that deserve an ADR.

Within the chosen approach, two smaller choices were made by the designer
and are open to correction:

- The member pointer starts as a line in each member repository's agent
  instructions (AGENTS.md), as weforge does for its ADRs today, and moves
  into the `.weforge` settings block when that block is defined. The outline
  records that defining the block is a project of its own, scheduled after
  Docket's trial, so the pointer does not wait on it.
- The sub-issue mark is a Radicle label plus the first line of the body, so a
  reader of the issue list and an agent parsing one issue both see it.

## The design

### The repository

weforge-ecosystem: a private Radicle repository, owned by the same delegates
as weforge, registered with WeForge the way the other private members
(weforge-infra, weforge-method, weforge-internal) are. It holds:

- `README.md`: what the repository is, the list of members, and the index of
  ADRs, newest first, with status. The index is Harmel-Law's "architectural
  change-log page": every non-draft record, unique ID, a title that states
  the decision, readable by everyone who works in the ecosystem.
- `AGENTS.md`: project instructions for agents working in the repository,
  in the ecosystem's usual form, pointing at the planning description and
  the ADR series, and holding the section "The ecosystem seat" (below),
  which every session started here reads first.
- `docs/adr/`: the ecosystem ADR series (below).
- `docs/planning.md`: how WeForge plans, for whoever works in a member
  repository. It states: planning happens in the operator's outline; work
  leaves the outline for the Git workflow with one home repository,
  chosen as described below; an issue is a home issue unless labelled a
  sub-issue; ecosystem decisions are ADRs here and repository decisions are
  ADRs in their repository; how to file an issue here and what happens to
  one with no obvious home. It does not describe the outline's focus slots,
  refill rule or GTD mechanics.
- `docs/superpowers/specs/` and `docs/superpowers/plans/`: the dated design
  and plan of each project whose home this repository is, in the form the
  other members use; this document is the first. `docs/evidence/`: the
  record of what a project did and proved, as weforge-infra keeps it. A
  spec records one project's design; an ADR records the decision that
  outlives it, and a project that makes one writes it as an ADR.
- Issues: the work of the repository itself (an ADR to draft, a member to
  add, a convention to change) and the inbox for reports with no obvious
  home. An inbox issue is resolved by routing: a new issue in the repository
  where the fix lands, and a closing comment here that points to it.

### Members

A member is a Radicle repository WeForge's delegates own in which agents do
development work under the ecosystem's rules. That rule, not a list,
decides membership, and it gives these answers for the repositories on the
development host today:

- Members: weforge, weforge-infra, weforge-method, docket, weforge-explorer,
  gazette-works, weforge-internal. Each carries the pointer; weforge-explorer
  has no AGENTS.md yet and gets one holding the pointer sentence.
- Not members: `gazette`, the record Gazette's key writes, which is a
  product and not a repository agents develop in; `vane`, which is not a
  Radicle repository yet and joins when it becomes one;
  weforge-speckit-weforge, which the builder reads once and reports on, as
  it is not known to be live.
- weforge-commons: not a member and not retired by this project. It is
  public, dormant since 24 September 2026, and describes itself as
  WeForge's public specifications and conventions. The operator expects
  WeForge to need a public commons again, and this is its first attempt,
  so it stays. Designer's call: it is listed in the README as dormant and
  as the public commons, so nobody mistakes it for the planning home, and
  its AGENTS.md sentence naming weforge-work as the planning space is
  corrected to name weforge-ecosystem, as one more sub-issue.

The README lists each member with its role in one line and its Radicle ID;
the repository is private, so private members are listed like the others.
Retired repositories are not members and are listed separately with the
date and what replaced them. A repository joins in the change that creates
it: the same work adds it to this list and puts the pointer in its
AGENTS.md, and the Method's step that connects a repository to WeForge
Method does the latter (see What changes in WeForge Method).

### The member pointer

Every member's AGENTS.md carries one sentence: decisions that bind more than
one WeForge repository are recorded in weforge-ecosystem (with its Radicle
ID), and a change touching such a decision cites or proposes a record
there. Adding the pointer to a member is a request issue in that member,
part of this project's home issue (below).

A public member points at a private repository. A contributor without
access cannot follow the pointer, so any ecosystem decision an outside
contributor must know to contribute (a check every change passes, a form a
patch takes) is stated in that member's own CONTRIBUTING.md or equivalent,
as weforge's already does for its checks. The pointer tells our agents
where the record is; it is not how the rule reaches outsiders. To keep the
two from drifting, an ADR whose decision binds outside contributors names,
in its Consequences, the public documents that must state the rule, and
updating them is a part of the change that accepts the ADR. This uses the
Consequences section Nygard's form already has; no field is added to it.

weforge's README sentence that points readers at `docs/adr/` for
ecosystem decisions is removed, since those records are no longer public;
`docs/adr/` is described, if at all, as weforge's own decisions.

### The ADR series

- ADR 0001 of the new repository records the decision this document makes:
  where ecosystem decisions live and why the home is private, that each
  repository keeps its own series for its own decisions, that the Method's
  series continues for the Method, and that a public commons, separate from
  this repository, is where WeForge publishes conventions when it has one.
  It supersedes weforge ADR 0001, which is marked superseded in place with a
  link. Since weforge is public and the link leads to a private repository,
  the superseded note says so in a sentence.
- weforge ADR 0002 (a service follows its trunk when four tests hold) binds
  every repository and moves: it becomes ADR 0002 of the new series, keeping
  its number so existing references stay true, with its text and date
  unchanged and a note of where it was first recorded. The weforge copy is
  not marked superseded, because the decision stands; its status becomes
  "Moved to weforge-ecosystem ADR 0002, still in force", and its text stays
  in place, since weforge is public and the rule is one outsiders may read.
  weforge's `docs/adr/` continues as weforge's own series; its next record
  is 0003.
- The first four records of the new series are fixed here: 0001, where
  ecosystem decisions live; 0002, a service follows its trunk when four
  tests hold (moved); 0003, one home repository per change; 0004, the
  sub-issue convention.
- The decision lines in the outline that cite "ADR 0002 (weforge docs/adr)"
  are rewritten to cite the new location. Nothing syncs; whoever moves the
  record edits the outline.
- weforge-work's roadmap ledger (`.specify/memory/roadmap.md`) is read once
  by the builder for decisions still in force that no current record states;
  each such decision becomes a proposed ADR, listed for the operator rather
  than accepted silently.

### One home per change

Every piece of work that leaves the outline for the Git workflow has exactly
one home repository, chosen before any session starts on it.

- **When.** Routing is an explicit step at two points. First, when an item
  enters Current focus, the chooser names its home and writes it in the
  item's first line in the outline. Second, inside the brainstorm, where the
  shape of the change becomes clear and may move the home; a changed home is
  written back to the outline item. The home issue is opened by the first
  session that starts on the change. If the brainstorm moves the home after
  that, the old issue is closed as routed to the new home issue, or, when
  its repository still has a part, relabelled a sub-issue of it.
- **Which.** When most of the change lands in one member repository, that
  repository is the home. When the subject is the ecosystem itself, the
  ecosystem repository is the home: a release that sequences every
  component's release, a convention every member adopts, a migration that
  touches all of them.
- **What the home holds.** The spec, the plan, the evidence, and the home
  issue, which lists the parts of the change in each repository involved,
  their order, and the current state of each.
- **What the other repositories hold.** One request issue per repository
  involved, labelled as a sub-issue and naming the home issue in its first
  line. Its body states the repository-local change and what completes it
  in full, so it can be worked and judged by someone who cannot read the
  home, which is the case for every outside reader of a public member whose
  home is private. The home holds the order and the integration, never the
  local specification. A session that opens either side finds the centre at
  once.
- **Who works it.** Either one session works the change across repositories
  from the home, or each repository's own session takes its request issue.
  That is a per-change call, made in the home issue. The structure is the
  same either way. Newman describes the same two modes for a cross-cutting
  change (one team submitting changes to others' services, or asking those
  teams to make them) and records that such changes are painful and
  exceptional; the home rule does not make them cheap, it makes them
  coordinated.
- **Closing.** Whoever closes the last part goes to the home issue, checks
  that every listed part is closed and that the home's own completion
  condition is met with its evidence recorded, and only then closes it. A
  member's checks prove the part, not the change.
- **The outline's part.** The item keeps its one-line status with a link to
  the home issue, by the outline's existing rule. Nothing else about the
  outline changes.

### Sub-issues

A home issue is the default and carries no mark. A sub-issue carries:

- the Radicle label `sub-issue`;
- a first body line of the form `Part of <home repository name> issue
  <id>` with the home repository's Radicle ID, so the pointer resolves
  without a directory listing.

Rule for agents: an issue labelled `sub-issue` is never started on its own.
A session working the change reads the home issue first and works the
sub-issue as the home directs. An unattended loop skips it entirely. When
the home session wants a repository's own loop or session to take a part,
it releases the part by removing the `sub-issue` label; the "Part of" line
stays for context. The label is therefore a state, not a description:
present means the home is working it, absent means the repository is.
This keeps Docket from ever needing to read a home issue, which matters
when the home is weforge-ecosystem and Docket's node has no access to it.
Two agents must learn the rule: Docket (the issue loop) and the
`weforge:radicle` skill in WeForge Method, which opens and works issues.
Each learns it through a request issue, part of this project's home issue.

### The ecosystem seat

Where a session starts decides what it reads: Claude Code and Codex load the
`AGENTS.md` of the working directory, and the Method's route finds
`.weforge/method.toml` from there. A session started in weforge-ecosystem
therefore reads this repository's instructions and nothing of any member's,
and that is the mechanism by which it takes the ecosystem seat. The
instructions make no distinction between a person and an agent in the seat.

Two kinds of session start here, and `AGENTS.md` says which is which:

- A change whose home is this repository (an ADR to draft, a member to add, a
  convention to change). It is worked as a change in any member is, under the
  Method, and the seat's stages below do not apply to it.
- A session in the ecosystem seat, which moves the roadmap along. The roadmap
  is the operator's outline. The session reads the outline's branch "How we
  use this outline" before writing there, and that branch's rules bind it;
  `AGENTS.md` points at the branch and does not restate it.

The seat's work by stage, and where each stage's session starts:

1. **Shaping.** Thinking about an item happens in its working branch in the
   outline, by the outline's rules. The seat adds nothing to this beyond the
   pointer.
2. **Filling a slot.** When a focus slot in the outline's Development branch
   opens, a seat session fills it by the outline's rule, writes the chosen
   home repository in the item's first line, writes the handover brief in
   the item's working branch, and stops. It proposes and does not take: the
   brainstorm starts in a fresh session, on the operator's word, with the
   brief as its whole context.
3. **Brainstorming.** Started here, from the brief, because the seat is the
   one place that may split a change or move its home, and a session started
   in a member cannot. It runs `superpowers:brainstorming` under the Method,
   with the routing step the Method gains, and writes the approved spec into
   the home's checkout, committed on a branch named for the change, which
   the next session continues. The members' checkouts sit beside this one on
   the development host, so the home is reached by path. When the home does
   not exist yet, the spec is written here and moves with the repository's
   first commit, as this document did. The session rewrites the item's
   status line and the decision lines the design settles, and ends. It does
   not start planning.
4. **Planning and execution.** A fresh session started in the home, on the
   branch, plans and executes as Superpowers and the Method direct; parts in
   other repositories follow ADR 0003 and ADR 0004. The seat does not run
   these stages.
5. **Closing.** Whoever closes the last part closes the home, as ADR 0003
   requires, rewrites the status line and releases the slot, which brings a
   seat session back to stage 2.

The session boundary at the approved spec is deliberate. Superpowers assumes
a person at the keyboard who carries context from one stage to the next;
WeForge's sessions are often workers that carry nothing, so each stage starts
clean from a handover artifact: the brief, then the spec. The Method's
Superpowers integration gives no answer on sessions by design, so this rule is
a project instruction of this repository, which takes precedence over the
integration for sessions started here and nowhere else. Whether the Method's
overlay takes the rule over for every project is a later Method decision and
is out of scope here; the confusion seen at stage boundaries today is the
overlay not yet built, and this instruction is the first piece of it.

Designer's call: the decision outlives this project, so it is recorded as
ADR 0005, "A change is activated from the ecosystem seat", in the same change
that writes the section. The planning description gains one paragraph for a
member's reader: a change is activated from the ecosystem seat, and arrives in
a member as a branch holding a spec, or as a sub-issue.

### What changes in WeForge Method

Two request issues to weforge-method, as parts of this project:

- The brainstorming stage gains the routing step: before writing the design,
  the session confirms or changes the change's home and records the result
  where the project's planning lives. The Method does not name the outline:
  it is a public methodology for WeForge projects generally, and its
  sessions include workers with no outline access. The outline is WeForge's
  instance of "where the planning lives", and the ecosystem repository's
  planning description says so. Designer's call.
- The `weforge:radicle` skill learns the sub-issue label and body line when
  it opens a request issue in another repository, the rule that a labelled
  issue is worked from its home, and the release by removing the label.
- The step that connects a repository to WeForge Method adds the
  weforge-ecosystem pointer to its AGENTS.md, so a new member carries it
  from its first commit.

### What changes in Docket

One request issue to docket: Docket skips every issue labelled `sub-issue`,
neither triaging nor implementing it, and treats one whose label has been
removed as an ordinary issue. Docket is not deployed today, so nothing races
now; the constraint is that this change lands before Docket is deployed to
any member holding a labelled issue, and the plan orders it before Deploy
Docket in the outline.

### What changes in the outline

The operator's branch "How we use this outline" gains, in its Current focus
rule, the routing step: when an item enters focus, its home repository is
chosen and written in the item's first line, and the brainstorm may move it.
This is an edit the operator makes or approves, since that branch is the
operator's.

### Retirements

- **weforge-proposals.** Its README is rewritten to say it is retired as of
  the date, that WeForge Enhancement Proposals were replaced by the ADR
  series of the new repository, and where that is. Its one open draft, if
  any, is closed with a pointer. Nothing else is deleted; the history stays.
- **weforge-work.** It has no README; one is added saying the same, naming
  the new repository, and noting that its roadmap ledger was read for
  decisions worth carrying.
- Neither is a member. Both appear in the new README's retired list. Both
  are public, so their retirement READMEs name weforge-ecosystem as a
  private repository and do not describe what is in it.

### This project's own home

The subject of this project is the ecosystem, so its home is the new
repository, and its home issue is that repository's first issue. The parts,
each a sub-issue in its repository:

- weforge: supersede ADR 0001, move ADR 0002, remove the README sentence,
  add the member pointer.
- weforge-method: the routing step and the sub-issue rule in the skill.
- docket: the sub-issue rule.
- weforge-proposals and weforge-work: retirement READMEs.
- weforge-commons: correct the planning-space sentence in AGENTS.md.
- Every other member: the pointer sentence in AGENTS.md.

The project dogfoods the convention it introduces.

## What is left to the builder

- The order of the parts and whether one session works them all or each
  repository's session takes its own, within two fixed points: the
  repository, its first four ADRs, its planning description and its home
  issue exist before any sub-issue is opened, since the sub-issues point at
  them; and the docket part lands before Docket is deployed anywhere a
  labelled issue sits.
- The exact wording of the pointer sentence, the planning description, the
  seat section of `AGENTS.md`, ADR 0005 and the retirement READMEs, within
  the ecosystem's documentation rules.
- Whether to carry the link check from weforge-proposals.
- The list of decisions harvested from weforge-work's ledger, presented as
  proposals.
- How the repository is created and registered, following the procedure the
  other WeForge repositories used.

## Library

Consulted through the pentaxis93 reference library on 2026-10-27, checksums
verified against the cards.

- Andrew Harmel-Law, *Facilitating Software Architecture* (9781098151867,
  `facilitatingsoftwarearchitecture.epub`, sha256 17614a48…),
  `OEBPS/ch06.html#ch06_managing_adrs_1728364283186795` "Managing ADRs"
  through `#ch06_curating_adrs_1728364283187060` "Curating ADRs", read in
  full. Nygard's choice of developer tooling and formats is a principle, not
  a convenience: ADRs belong where the people building the systems already
  work, and a "blessed by architects" repository recreates the barrier ADRs
  were meant to remove. Files in source control with pull requests for the
  Draft and Proposed stages are one of the two predominant ways; work
  ticketing systems are the author's own preference for their typed status
  fields and queries. Curation: a change-log page listing every non-draft
  ADR newest first, unique IDs, titles that state the decision, read access
  for everyone. Applied here: the series lives in Git in Nygard's form, the
  README index is the change-log page, and the member pointer plus the
  local-decisions-stay-local rule answer the "blessed repository" warning.
- Sam Newman, *Building Microservices*, 2nd edition (9781492034025,
  `buildingmicroservices2ndedition.epub`, sha256 b5de62e5…),
  `OEBPS/ch15.html#idm45699524977872` "Cross-Cutting Changes", read in
  full. Some cross-cutting changes are unavoidable; the team making one
  either submits changes to the services other teams own or asks those
  teams to make them, and coordinating that is painful and accepted as
  exceptional. Applied here: the two working modes under "Who works it",
  and the expectation that the home rule coordinates such changes rather
  than making them cheap.
- Searched and found nothing adequate on: issue hierarchies or parent and
  sub-issue conventions (terms: epic, sub-task, parent issue, work item,
  backlog); retiring a repository explicitly (terms: retire, archive,
  deprecate repository). The sub-issue convention and the retirement
  procedure rest on this ecosystem's own precedent.

## Resolved during review

Amended on 2026-10-27, after the operator approved the first draft, with the
ecosystem seat: the operator noticed that the repository is also where
development is moved along, and that a session there needs its role in its
instructions. Settled in conversation: the role is named by its repository,
as every seat is; a seat session proposes the next item and does not take it;
the brainstorm starts in the seat, writes the spec into the home and ends;
planning starts fresh in the home. The Method's overlay is not changed by this.

A second review on 2026-10-27, from outside the conversation, raised nine
points; seven were taken as given, and two in a lighter form: the drift
between private ADRs and public CONTRIBUTING files is handled through the
Consequences section that Nygard's form already has, not a new mandatory
field; and the bootstrap order is reduced to the two fixed points under
What is left to the builder, because Docket is not deployed and the
race the review feared cannot occur today.

The builder check, earlier the same day, raised five questions. Two were settled by the designer
and are marked "designer's call" above: the delegate set, and the wording
of the Method's routing step. Three went to the operator on 2026-10-27:

1. The repository's name: weforge-ecosystem.
2. weforge-commons: stays, as the first attempt at the public commons
   WeForge will need again; not a member, not retired, listed as dormant.
3. Naming private members in a public README: moot, because the operator
   decided the repository is private. The reasoning is under Intent.
