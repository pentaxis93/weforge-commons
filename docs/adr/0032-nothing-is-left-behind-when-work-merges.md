# 32. Nothing is left behind when work merges

Date: 2026-11-16

## Status

Proposed

Amends [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md):
the ship ends with the close.

Amends
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md):
the forge contract gains the verbs `delete-ref` and `branches`.

Amended 2026-11-20 by
[ADR 0034](0034-a-build-ends-at-its-reviewed-proposal-where-its-owner-merges-and-the-forge-is-the-record-of-the-owner-s-verdict.md):
at an owner's merge the close proves a commit merged by the merged head's
descent from it, and keeps by a ref what the merge does not hold.

Amended 2026-12-28 by the change `clear-program`, under the operator's decision
of 2026-12-27 that whoever finishes a piece of work clears it away, and that the
operator's work is safe the whole time. The program is `weforge-clear`, which
takes the place of `weforge-close` and is run on its ender's word that the
piece is done, set down or given up, not by the confirming of a merge alone:
publish clears a part it built, a hand its own piece as its last act, and the
Mayor a hand whose work another merged, a part that did not publish and a
feature. Nothing looks over the city afterwards for leftovers. A commit has
landed where the default branch holds it, or where the proposal the work went
through merged with a head that holds it, or where each commit the default
branch lacks stands on it under another number, the same change to the byte by
the same author at the same second, with no merge among them; a build's task
lands through its delivery. `weforge-close` stays installed until the builds
started before this change have ended. ADR 73 of weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`) records the program.

## Context

When work merged in WeForge's city, what it had used to get there stayed.
Read on the city's host on 2026-11-12, the day after a part had merged:

- A rig held the five item worktrees of that part, a delivery worktree and
  branch that a rebuilt publish had renamed and kept, seven untracked report
  files in its checkout, and the part's convoy, still open with its close
  reason already written on it. Another rig held four item worktrees, two
  kept delivery worktrees with their branches, fourteen untracked reports, a
  folder of loose reports and a checkout eight commits behind the forge.
- Hands whose work had merged were still there as worktrees and branches,
  three in one rig alone. Where a hand's worktree had been removed by hand,
  its directory had come back holding one file that Gas City writes.
- The node's namespace on the forge held 45 branches whose work was on
  `main`, across five repositories. Nobody had ever removed one.

None of this was anyone's neglect. The Mayor had removed what each feature's
build left, by hand, since the pilot, and had closed a session, removed a
worktree and deleted a branch after every hand's merge. The cost was named
in the arc's first verdict: a city that leaves "a mess to clean up at the
end of every work unit". The operator's bar for the feature `clean-close` is
that cleaning up is a property of the system and not the Mayor's habit,
whoever did the work.

[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) gives the ship the
moment when a part's patch merges: it closes the issues the part's beads
answer and closes the part. It says nothing of what the work itself left on
the machine and on the forge. [ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
puts every forge operation of the loop behind one contract, and the contract
has verbs to propose, merge and delete a patch but none that removes a
branch by itself or lists the branches a caller could remove. A step that
removes a merged feature's branches has to go through the contract, so the
contract needs both.

The courses declined:

- *A sweep on a timer, by age or by name.* It would remove work on a guess,
  and a session someone is working in looks the same from outside as one
  that has finished.
- *The removal left to whoever merges, by habit.* This is the course that
  produced the leftovers above.
- *A separate step a person or the Mayor remembers to run.* It is the same
  habit with a name.

## Decision

The step that confirms a merge removes what the work left: a dispatched
part's, or a hand's, in every repository a session works in. It runs when the
merge is confirmed, with no one asked to remember it.

It removes only what it can prove merged or empty. It lists what it leaves
and why, so that what stayed is visible to a check and not to a careful
reader of `git worktree list`. A close that fails does not fail the merge,
which stands; the failure is recorded and the listing shows what stayed.

Work that will never merge is removed only on a decision recorded on the
work's bead. No timer, name or age decides that work is finished, and no
unmerged commit is deleted without that decision.

In the WeForge pack the step is the program `weforge-close`. For a dispatched
part, publish's pointers run it after the merge is confirmed; for a hand,
whoever merges the hand's work runs it. The ship therefore ends with the
close.

The forge contract of
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md),
with the verbs of
[ADR 0023](0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md),
gains two verbs:

- `delete-ref` removes one ref under a lease: the caller names the commit it
  expects the ref to point at, and the removal is refused when the ref has
  moved.
- `branches` lists the branches a caller could remove.

Every read and every removal on a forge goes through the contract; the close
has no second path to the forge.

The record binds the pack's step and the contract's verbs. How the program
finds what a build left, and its flags, are the pack's and are recorded in
its own series. Merging a hand's branch is not decided here: the forms by
which a hand's work is proposed and merged are the forge adapter's, and this
record adds their last step.

## Consequences

After a dispatched part merges, its rig holds nothing of the build, and after
a hand's work merges, nothing of the hand remains: no session, worktree,
directory, local branch or branch on the forge. A later feature that leaves
something behind when it merges is a defect of its close, found by the
listing.

Each forge adapter implements the two verbs behind the contract, as it
implements the rest.

[CONTRIBUTING.md](../../CONTRIBUTING.md) names the close in its account of the
ship, and a member's own documents say the rule to the contributors they
bind. Updating them is part of the feature that accepts this record.

The cost taken is a program that removes things, held to the rule that it
removes only what it can prove, and a decision to be recorded on the bead
for every piece of work that is given up.
