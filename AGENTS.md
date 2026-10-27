# Project instructions

weforge-ecosystem is the planning home of the WeForge ecosystem, the Radicle
repositories in which WeForge's agents develop under shared rules. It holds the
decision records that bind more than one of those repositories, in
[docs/adr/](docs/adr/); the list of members, in [README.md](README.md); how
WeForge plans, in [docs/planning.md](docs/planning.md); and the ecosystem seat,
from which a change is activated, described below. Each project whose home is
this repository keeps its spec and plan in `docs/superpowers/specs/` and
`docs/superpowers/plans/` and its evidence in `docs/evidence/`, on `main`. A
change here is good when a session in any member repository can find the rule
that binds it.

Decisions that bind more than one WeForge repository are recorded in
weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository; a
change that touches such a decision cites the record there or proposes one.

Checks: python3 checks/check.py

Delivery: Radicle patches to main. A change is done once its patch is merged to main.

## The ecosystem seat

Where a session starts decides what it reads. Claude Code and Codex load the
`AGENTS.md` of the working directory, and WeForge Method's route finds
`.weforge/method.toml` from there. A session started in this repository
therefore reads these instructions and nothing of any member's, and so it sits
in the ecosystem seat.

Two kinds of session start here. Tell them apart by what the request asks the
session to do:

- A request to fill an open focus slot, or to brainstorm an item from its
  handover brief, is a seat session. It moves the roadmap along by stage 2 or
  stage 3 below. A request to fill a slot names no item, because choosing the
  item is that stage's work.
- Any other request is a change whose home is this repository, such as an ADR
  to draft, a member to add or a convention to change. Work it under the
  Method as a change in any member is worked. Planning and executing a roadmap
  item whose home is this repository is such a change: it is stage 4 below,
  started in its home, which the seat does not run.

The roadmap is the operator's outline. Before writing anything there, read the
outline's branch "How we use this outline". Its rules bind a seat session, and
these instructions do not restate them.

The seat's work runs in five stages. Each says where its work happens and what
it hands to the next:

1. **Shaping.** Thinking about an item happens in the item's working branch in
   the outline, by the outline's rules. The seat adds nothing to this stage.
   It hands over the shaped item.
2. **Filling a slot.** When a focus slot in the outline's Development branch
   opens, a session started here fills it by the outline's rule. It writes the
   chosen home repository in the item's first line and the handover brief in
   the item's working branch, then stops. It proposes and does not take: the
   brainstorm starts in a fresh session, on the operator's word, with the brief
   as its whole context. It hands over the brief.
3. **Brainstorming.** A session started here, from the brief, runs
   `superpowers:brainstorming` under the Method. It starts here because the
   seat is the one place that may split a change or move its home, and a
   session started in a member cannot. The members' checkouts sit beside this
   one on the development host, so the home is reached by path: the session
   writes the approved spec into the home's checkout and commits it on a
   branch named for the change. When the home does not exist yet, it writes
   the spec here, and the spec moves with the home's first commit. It
   rewrites the item's status line and the decision lines the design settles,
   and ends without starting planning. It hands over the spec on its branch.
4. **Planning and execution.** A fresh session started in the home, on that
   branch, plans and executes as Superpowers and the Method direct. Parts in
   other repositories follow
   [ADR 0003](docs/adr/0003-one-home-repository-per-change.md), one home
   repository per change, and
   [ADR 0004](docs/adr/0004-a-sub-issue-is-worked-from-its-home.md), the
   sub-issue convention. The seat does not run this stage. It hands over the
   merged parts.
5. **Closing.** Whoever closes the last part closes the home, as
   [ADR 0003](docs/adr/0003-one-home-repository-per-change.md) requires,
   rewrites the item's status line and releases the slot. The open slot brings
   a seat session back to stage 2.

The session boundary at the approved spec is deliberate. Superpowers assumes
that one session carries its context from one stage to the next, while
WeForge's sessions often carry nothing between them, so each stage starts clean
from a handover artifact: the brief, then the spec. The Method's Superpowers
integration gives no rule on sessions, so this rule is a project instruction of
this repository. It takes precedence over the integration for sessions started
here and nowhere else.
[ADR 0005](docs/adr/0005-a-change-is-activated-from-the-ecosystem-seat.md)
records the decision.

## WeForge Method

This project works under WeForge Method. Before acting on a request, use the
`weforge:method` skill (`/weforge:method` in Claude Code, `$weforge:method` in
Codex) and follow what it gives you.
