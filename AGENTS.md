# Project instructions

weforge-commons, WeForge Commons, is the public commons of the WeForge
ecosystem, the Radicle repositories in which WeForge's agents develop under
shared rules. It holds the decision records that bind more than one of those
repositories, in [docs/adr/](docs/adr/); the list of members, in
[README.md](README.md); the conventions a contributor follows, in
[CONTRIBUTING.md](CONTRIBUTING.md); and the instructions, below, by which a
change is designed from here. Each project whose home is this repository keeps
its spec and plan in `docs/superpowers/specs/` and `docs/superpowers/plans/`
until it closes, when they are deleted and the history keeps them, and its
evidence in `docs/evidence/`, on `main`. A change here is good when a session in
any member repository can find the rule that binds it.

Decisions that bind more than one WeForge repository are recorded in
weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a
change that touches such a decision cites the record there or proposes one.

Checks: cargo test

Delivery: Radicle patches to main. A change is done once its patch is merged to main.

## Branches

Kind: delivery. The canonical home is `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` on
Radicle, as `seed.weforge.build` serves it. GitHub holds a read-only mirror of
`main` and the tags, which only the mirror writes.

A change lands by a patch to `main`, once `cargo test` passes and a model of
another family than its author's has reviewed it.

Work is saved once it is on `main` there, or in an open patch there that says
when it lands. A change still in work is on its branch there, owned by an open
bead of the city's that says what lands it. Push before you end, hand off, or
restart. A branch that `main` lacks and that no such patch or bead owns is
stranded, and is discarded only on the Mayor's recorded decision.

Only a tool writes `patches/<id>`: Radicle makes it for a patch's head.
`refs/dolt/data`, not a branch, keeps the planning store's history up to
2 November 2026. There are no submodules.
[ADR 0054](docs/adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md)
records the rule.

## Sessions started here

A city session started here works in this repository's checkout with the
WeForge pack's skills. A brainstorm starts in a fresh session that can
reach every member and choose any of them as the change's home. A WeForge
hand can start in a rig or in the city.

Tell what a session started here does by what its request asks:

- **Brainstorm a change.** From a request or from the change's issue, the
  session runs `superpowers.brainstorming` and settles the
  home as part of the design. It writes the approved spec into the home's
  checkout and commits it on a branch named for the change. When the home
  does not exist yet, it writes the spec here, and the spec moves with the
  home's first commit. It records the brief on the change's epic in the
  planning store, in the city's scope, with the change's slug as its label and the priority the
  operator gives it, and links the epic to any change it waits on with
  `bd dep add`, as
  [CONTRIBUTING.md](CONTRIBUTING.md#how-weforge-is-planned) describes. It
  names the issue it started from, if any, as the epic's external reference,
  puts the slug on that issue and leaves the comment that says it was taken
  up, as [CONTRIBUTING.md](CONTRIBUTING.md#filing-an-issue-here) describes.
  It ends at the approved spec without starting planning.
- **Work a change whose home is this repository.** Such a change may be an
  ADR to draft, a member to add or a convention to change. Work it under the
  WeForge pack as a change in any member is worked. This includes planning and
  executing a change homed here, started in a fresh session on the spec's
  branch.

The other work on a change happens as follows:

- Planning and execution happen in a fresh session started in the home, on the
  spec's branch, as Superpowers and the WeForge pack direct. Parts in other
  repositories follow
  [ADR 0003](docs/adr/0003-one-home-repository-per-change.md), one home
  repository per change, and
  [ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md), a part as a
  bead beneath the change's epic, or, during the Gas City pilot, in its rig's
  scope joined to the epic by the slug.
- After the parts close, the Mayor closes the applicable phase beads when
  their completion conditions are met, then checks the change's completion
  condition against the build's final report, committed by publish by slug.
  When that condition is met, the Mayor closes the epic with the committed
  evidence's path in the reason and recommends the change that takes the slot
  next, as
  [ADR 0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
  requires.

During the Gas City pilot, a session Gas City starts (`GC_SESSION_ID` is set)
follows its slung step's scope and artifact paths, and reads the rest of these
instructions as the conventions it works under. A hand session's scope is its
rig's when it runs in a rig, or the city's, reached with
`gc bd --city ~/cities/weforge`, when it runs elsewhere; a change's epic is
always in the city's scope, so a session started here, in a rig, creates and
updates it there with `gc bd --city ~/cities/weforge`, as
[CONTRIBUTING.md](CONTRIBUTING.md#how-weforge-is-planned) describes.

A brainstorm ends at the approved spec, and planning starts in a fresh
session, on purpose. Superpowers assumes that one session carries its context
from one stage to the next, while WeForge's sessions often carry nothing
between them, so each stage starts clean from a handover artifact: the brief,
then the spec. The WeForge pack's Superpowers skills give no answer on
sessions and leave them to Superpowers' default, so this rule is a project
instruction for the WeForge workflow and takes precedence over those skills
for its sessions.
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md)
records the decision.

## Sessions

WeForge's sessions start through the weforge city on Babbie, and a person's
session is a `hand`, the WeForge pack's interactive agent, which exists at the
city as `weforge-method.hand` and in every rig as `<rig>/weforge-method.hand`.
The pack's command `gc weforge-method hand <rig|city> <slug> [--repo <path>]`
makes the change's worktree on the slug's branch under the rig's worktree
directory (or, at the city with `--repo`, under the city's for a repository
that is not a rig), starts the hand there with the slug as its alias and
attaches, and may be run from inside the operator's own tmux; `gc session new
<rig>/weforge-method.hand --alias <slug>` alone starts the same session only
where the worktree `weforge-method.<slug>` already exists under the rig's
worktree directory, since gc otherwise makes a plain directory there, so the
command is the way. The session takes its charge from its hook, where whoever
charges it has assigned it the bead with the charge's record, as the WeForge
pack's hand prompt says.
`gc session new claude` and `gc session new <rig>/claude` start the core pack's
pool worker, which claims routed work, runs it and drains; it is not a session
for a person. The city gives a session the WeForge pack's skills and its scope
in the planning store; weforge-commons' CONTRIBUTING.md
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) says how the work runs.
