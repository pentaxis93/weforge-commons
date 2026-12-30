# 26. A change runs as phase beads under its epic, and the store is built in layers

Date: 2026-11-14

## Status

Accepted

Amends [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) in place.

Amended 2026-11-16 by [ADR 0029](0029-the-unit-of-work-is-a-feature.md): the
unit of work it calls a change is a feature.

Amended 2026-11-16 by
[ADR 0030](0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md):
the deploy phase goes, so a feature has three phases and ends at the merge.

Amended 2026-12-11 by [ADR 0040](0040-a-piece-of-work-is-reviewed-by-a-model-of-another-family-than-its-author-s.md):
a spec's review before its approval is by a model of another family than its
author's, an ordinary step of the work.

Amended 2026-12-30 by
[ADR 0062](0062-a-delivery-s-report-is-the-account-in-its-proposal.md): a
delivery's report is the account in its proposal, no report file is committed,
and a change's epic is closed on its merged proposals.

## Context

The arc of the city upgrade, `gascity-adoption`, ran its changes as epics
with brainstorm, plan and build beneath each. That shape lived only in the
arc's record and the Mayor's memory. [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md)
stops at a change's epic and its parts: a session that starts while a change
is in its brainstorm finds nothing of that position in the store.

The change `loop-in-city` gives the store the layers the work already needs,
so each session can find where a change stands and what carries it forward.
The store must hold the phase, its deliverable and who closes it, as well as
the tasks that produce the change.

## Decision

The store is built in layers. Each layer's unit is one bead whose brief
orders the layer beneath it:

- An arc is an epic in the city's scope. It orders changes whose designs
  depend on what earlier changes find.
- A change is an epic with no parent, on which its arc depends. Its brief
  states what completes the change.
- Beneath the change's epic, a phase is a task for each of brainstorm, plan
  and build, and for deploy where the plan names one. Each carries the
  change's slug and `phase:<name>` as labels, and each is blocked by the
  phase before it.
- A part is an epic labelled with the change's slug and
  `member:<repository>`, in its rig's scope or the city's. Its brief states
  what changes in that repository and what completes the part.
- A task is a child of its part. The part's tasks form one chain of blocking
  edges. The build gives a part one stacked worktree with no join step, so each
  task starts from the preceding task's result. Independent work goes into
  separate parts that can run in parallel. See the [WeForge Method build
  guide](https://weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE/tree/README.md).

Whoever opens a change makes its epic and phase beads then. The phase beads
make its position visible from the opening, before it has a spec or parts
ready to build. Each phase closes on its deliverable:

| Phase | Closes when | Who closes it |
| --- | --- | --- |
| brainstorm | The spec is approved; its commit is the close reason | The brainstorm's session |
| plan | The approved plan is merged and every part's beads have been made from it | The Mayor, when the plan's review passes |
| build | Every part carrying the slug is closed in every scope | The Mayor |
| deploy | The parts' deploy tasks are closed | The Mayor |

The spec is approved once its review by a model of another family than its
author's has come back and each finding has been triaged. The operator approves a spec they
shape directly. The liaison approves an envoy brainstorm's spec on that
record. The Mayor approves the plan when its review passes. Nothing of a change is slung
while its plan bead is open. A checkpoint is a deliverable saved and approved
where it was made; it does not hold finished work for a later formal approval.

Four conventions govern how the layers are used:

- **Think in layers.** Give each unit a brief that orders the work beneath
  it, so the store carries the relationship between intent and execution.
- **Disaggregate when a design depends on findings.** A unit whose later
  part would be designed before an earlier part's findings exist is an arc;
  its parts are changes. Design each change when the findings it needs exist.
- **Completion is a run, not a list.** Carry the work through the steps that
  satisfy its completion condition. A list of prepared tasks does not prove
  that the change has reached that condition.
- **The loop writes the evidence.** A change's evidence is its build's final
  report, committed by publish by slug and named in the epic's close.

These closure responsibilities amend ADR 0013's account of who closes what
and replace its rule that whoever closes the last part closes the change's
epic. After the parts close, the Mayor closes the applicable phase beads,
then checks the change's completion condition against the build's final
report, committed by publish by slug. When that condition is met, the Mayor
closes the epic with the committed evidence's path in the reason and
recommends the change that takes the slot next. Part-close ownership and the
responsibilities for closing issues remain as CONTRIBUTING states them.

## Consequences

The store's ready list shows where each change stands, so the Mayor keeps
no state of its own. A session told a slug finds the change's phase with a
label search, including while the change is still in its brainstorm.

[CONTRIBUTING.md](../../CONTRIBUTING.md) states the loop with the phase beads,
so a contributor can find the deliverable and owner for each transition.
The phase records and the build's committed report carry that account across
sessions.
