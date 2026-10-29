# Project instructions

weforge-commons, WeForge Commons, is the public planning home of the WeForge
ecosystem, the Radicle repositories in which WeForge's agents develop under
shared rules. It holds the decision records that bind more than one of those
repositories, in [docs/adr/](docs/adr/); the list of members, in
[README.md](README.md); the conventions a contributor follows, in
[CONTRIBUTING.md](CONTRIBUTING.md); and the instructions, below, by which a
change is designed from here. Each project whose home is this repository keeps
its spec and plan in `docs/superpowers/specs/` and `docs/superpowers/plans/`
and its evidence in `docs/evidence/`, on `main`. A change here is good when a
session in any member repository can find the rule that binds it.

Decisions that bind more than one WeForge repository are recorded in
weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a
change that touches such a decision cites the record there or proposes one.

Checks: python3 checks/check.py

Delivery: Radicle patches to main. A change is done once its patch is merged to main.

## Sessions started here

Where a session starts decides what it reads. Claude Code and Codex load the
`AGENTS.md` of the working directory, and WeForge Method's route finds
`.weforge/method.toml` from there. A session started in this repository
therefore reads these instructions and none of any member's. The members'
checkouts sit beside this one on the development host, so a session started
here reaches every member by path. That is why a change is designed here: its
home is part of its design, and only a session that can reach every member can
split a change or choose any of them as its home. A session in a member works
a change already placed there; when that change turns out to reach other
repositories, the session takes it back here, where its home and its parts are
settled.

The roadmap is the operator's outline. Before writing anything there, read the
outline's branch "How we use this outline". Its rules bind every session
started here, and these instructions do not restate them.

Tell what a session started here does by what its request asks:

- **Fill an open focus slot.** When a focus slot in the outline's Development
  branch opens, the session fills it by the outline's rule. The request names
  no item, because choosing the item is the session's work. The session writes
  the handover brief in the item's working branch, and the item's home
  repository in its first line when the home is known, then stops. It proposes
  the next change and leaves the start to the operator: the brainstorm begins
  in a fresh session, on the operator's word, with the brief as its whole
  context.
- **Brainstorm an item from its handover brief.** The session runs
  `superpowers:brainstorming` under the Method, from the brief, and settles
  the home as part of the design. It writes the home in the item's first
  line, if it is not there yet or has changed, and the approved spec confirms
  it. The session writes the approved spec into the home's checkout and
  commits it on a branch named for the change. When the home does not exist
  yet, it writes the spec here, and the spec moves with the home's first
  commit. It rewrites the item's status line and the decision
  lines the design settles, and ends without starting planning.
- **Work a change whose home is this repository.** Any other request is such a
  change, such as an ADR to draft, a member to add or a convention to change.
  Work it under the Method as a change in any member is worked. Planning and
  executing a roadmap item whose home is this repository is such a change,
  started in a fresh session on the spec's branch.

The other work on a change happens as follows:

- Shaping an item happens in its working branch in the outline, by the
  outline's rules.
- Planning and execution happen in a fresh session started in the home, on the
  spec's branch, as Superpowers and the Method direct. Parts in other
  repositories follow
  [ADR 0003](docs/adr/0003-one-home-repository-per-change.md), one home
  repository per change, and
  [ADR 0004](docs/adr/0004-a-sub-issue-is-worked-from-its-home.md), the
  sub-issue convention.
- Whoever closes a change's last part closes the home issue, as
  [ADR 0003](docs/adr/0003-one-home-repository-per-change.md) requires. When
  it can reach the outline, it also rewrites the item's status line and
  releases its focus slot. Otherwise the closed home issue is the signal: the
  next session started here that finds it closed rewrites the status line and
  releases the slot.

A brainstorm ends at the approved spec, and planning starts in a fresh
session, on purpose. Superpowers assumes that one session carries its context
from one stage to the next, while WeForge's sessions often carry nothing
between them, so each stage starts clean from a handover artifact: the brief,
then the spec. The Method's Superpowers integration gives no answer on
sessions and leaves them to Superpowers' default, so this rule is a project
instruction of this repository. It takes precedence over the integration for
sessions started here only.
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md)
records the decision.

## WeForge Method

This project works under WeForge Method. Before acting on a request, use the
`weforge:method` skill (`/weforge:method` in Claude Code, `$weforge:method` in
Codex) and follow what it gives you.
