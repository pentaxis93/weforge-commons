# 13. WeForge's work runs on its beads

Date: 2026-10-31

## Status

Accepted

Supersedes [ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md). Amends [ADR 0003](0003-one-home-repository-per-change.md), [ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md), [ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md), [ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md) and [ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) in place.

Corrected 2026-11-01, while its change was still open: a part closes at the merge that leaves no task open beneath it, or with its last task.

Amended 2026-11-12 by [ADR 0027](0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md):
priority orders the queue and no longer counts slots.

Amended 2026-11-14 by [ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md):
the arc layer, the phase beads with their checkpoints, who closes what, and
the arc's conventions.

Amended 2026-11-16 by [ADR 0032](0032-nothing-is-left-behind-when-work-merges.md):
the ship ends with the close, which removes what the work left.

Amended 2026-12-23 by [ADR 0055](0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md): the home holds the spec and the plan while the change is open, and the evidence stays.

Amended 2026-12-27 by
[ADR 0060](0060-a-project-s-issues-are-worked-through-the-forge-contract.md):
the factory labels an issue with the slug on Radicle alone.

Amended 2026-12-28 by [ADR 0061](0061-the-city-does-not-publish-its-planning-store.md):
the city no longer publishes its planning store, so what this record's
Consequences say of a reader following a change's beads in this repository's
public export no longer holds.

Amended 2026-12-30 by
[ADR 0062](0062-a-delivery-s-report-is-the-account-in-its-proposal.md):
a delivery's report is the account in its proposal, so the home holds no
evidence file.

## Context

[ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) built WeForge's
Beads store, and WeForge Method gave its stages three answers to go with it:
the brainstorm records a change's brief on an epic, planning decomposes the
approved plan into beads, and execution claims and closes them. Those answers
left the rest of a change's life unowned. Nothing said how a session finds its
work when it starts, what happens to a part's bead when its patch merges, who
closes an epic, what a session is told by `bd prime` at its start, or how the
operator's intent reaches the beads.

The store's first day showed each gap. Three parts merged and their beads
stayed open, because no stage owned the moment of the merge. Every session
read Beads' default start-up text, which tells it that the repository has no
remote and that it must not push, when WeForge's sessions deliver by pushing
Radicle patches. The operator's two focus slots, the operator's whole capacity
for planned work, lived only in the operator's own record, which no session
reads. And each change still kept a home issue and sub-issues beside its epic,
so the parts, their order and their state were written in two places.

The operator asked for the loop to be completed: "the bead is essential; that
is the actual execution unit. The issues and the [operator's own record] above that exist only
to make sure that the correct beads get created." And: "We have to lower the
friction of these transactions, these transition points."

Gas City, the orchestration platform whose work store is Beads, has the shape
this store was built to be adopted into. Its documentation and its Superpowers
pack, read on 2026-10-31, show work pulled rather than pushed, with the claim
as a session's first act; priority as the only order, in Gas City and in
Beads; plain task beads joined by `blocks` edges, with epics for tracking; the
agent that did the work closing its bead, and the container closed separately;
and a plan decomposed into task beads that a worker drains one claim at a
time, closing each with the commit in the reason. Neither tool has a
milestone or a focus concept of its own.

The decision rests on these readings, each read in full and kept privately in
`pentaxis93-library: citations/weforge-commons/0013-weforge-s-work-runs-on-its-beads.md`:

- The two slots are a limit on work in progress, and the small sessions beside
  them are the unplanned work (library record, 1).
- The home issue is a second copy of the epic's state, and copies kept apart
  lead to friction and lost information (library record, 2).
- One authoritative source per piece of information avoids many places to find
  the same information, and a contribution made elsewhere links to it. An issue
  is such a contribution; the bead is the record and links back to it (library
  record, 3).

## Decision

WeForge's beads are its whole planning surface. Work reaches them through two
doors: the operator's own record, where intent forms and is handed to a
session as a slug, and the repositories' issues, where anyone who is not one of
WeForge's sessions reports a problem or asks for work. Everything that is work
is a bead. WeForge's sessions file their own work as beads, so the home issue
and the sub-issue retire.

A bead that answers an issue names it as its external reference, and the
session that takes the issue leaves one comment on it saying the issue is
taken up under the change's slug and closes when the work lands. The issue
stays open until the work that answers it is merged, and then closes as
solved. An issue answered by a decision or a comment closes at once. Open
therefore keeps one meaning: not yet answered.

The operator's capacity is two focus slots, and the store writes it as
priority:

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting the slots | The operator, or a session at once, saying so |
| P1 | In a focus slot; at most two changes | The session that fills the slot, at the operator's word |
| P2 | Planned and next when a slot opens | The brainstorm, or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

Every bead under an epic carries the epic's priority, so the store's ready
list reads in slot order. A slot may be held by work outside this store, so
whether a slot is open is the operator's word, not a count of P1 epics.

A change's epic is its home record. Beneath it, one part per repository the
change lands in, the home included, is an epic of its own labelled
`member:<repository>`; it holds that repository's tasks and is what the
change's patches to that repository deliver, and its description states in full what the part changes there and
what completes it. Parts are epics because they are containers rather than
work to claim, and a ready list filtered with `--exclude-type epic` leaves
every container out while keeping their tasks. The ship resolves the issues a
part's beads answer when its patch merges, and closes the part at the merge
that leaves no task open beneath it, since Beads refuses to close a bead with
open children; when the last task is work no patch delivers, whoever closes
that task closes the part. The ship ends with the close: the step that
confirms the merge removes what the work left, as [ADR 0032](0032-nothing-is-left-behind-when-work-merges.md)
decides.
Whoever closes the last part closes the change's epic, after checking its
completion condition against the recorded evidence, and recommends the next
change for the slot by the dependencies between epics. The route from one
change to the next lives in those dependencies and in each epic's completion
condition.

Each store holds one lane's changes. WeForge's store holds WeForge's changes,
including their parts that land in repositories that are not members. A bead
lives in the store of the change it belongs to, not of the repository it lands
in.

The loop's moments live as standing answers in WeForge Method's Superpowers
integration, one per stage, and in this store's own start-up text,
`.beads/PRIME.md`, which `bd prime` prints to every session in place of Beads'
default. Sessions perform them by following those answers; a script for one
moment can be added when evidence shows the moment skipped.

[ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md) is superseded whole:
its marks, the `sub-issue` label and the "Part of" line, and the release of a
part by removing the label belong to the sub-issue, which retires.

[ADR 0003](0003-one-home-repository-per-change.md) is amended in place. These
of its sentences stand: every piece of work that leaves planning has exactly
one home repository, which the brainstorm settles as part of the change's
design; "The home is the repository where most of the change lands," with its
examples of the ecosystem's own changes homed here; the home holds the spec,
the plan and the evidence; and a member's checks prove the part, not the
change. These are replaced: the home written in the home issue; the home issue
listing the parts, their order and their state, which the epic and its parts
now hold; one request issue in each other repository, which is now a part
there; a part's local specification living in its request issue, which now
lives in the part's description; whoever closes the last part going to the home issue, who now closes
the epic; and the second and third paragraphs of its Consequences, about
finding a change's centre through its issues and moving a home issue.

[ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md) is amended in the
places it lists for a slug: the label and the `Slug:` line on the home issue
and on every sub-issue go with those issues. The slug labels the change's
epic, each of its parts and each issue the change answers, and the rest of
ADR 0008 stands.

[ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md) names
CONTRIBUTING.md's section on sub-issues as where the sub-issue rule is stated
publicly; that section retires with the rule, and the rest of ADR 0006 stands.

## Consequences

A session started with nothing told to it finds its work in the store's ready
list and proposes; a session told a slug finds the change's epic and needs
nothing else. A transition, a task done, a part merged or an epic closed, is a
moment owned by the stage in which it happens, and each comes to the operator
as one answer with a recommendation in front of it.

[CONTRIBUTING.md](../../CONTRIBUTING.md), this repository's
[AGENTS.md](../../AGENTS.md), `.beads/PRIME.md` and WeForge Method's
Superpowers integration say the rule. The `weforge:radicle` skill in WeForge
Method loses its sub-issue rule. Docket's `docs/operations.md` describes how
its loop treats a sub-issue; updating it belongs to the change that deploys
Docket's guest.

The home issues and sub-issues of the changes in flight are carried into their
beads, with each retired issue kept as the external reference of the bead that
took its place, and closed with a comment naming the change's slug.

A reader of a public member whose home is private, who before read the
sub-issue, now reads the change's beads in this repository's public export.
