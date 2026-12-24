# 34. A build stops at its reviewed proposal where its owner merges, and the forge is the record of the owner's merge

Date: 2026-11-20

## Status

Proposed

Amends
[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md):
at an owner's merge, a commit is proven merged by the merged head's descent
from it, and what the merge does not hold is kept by a ref.

Until 2026-12-24 this record also held that such a build ends in success and
its work waits as a state of its own, watched and answered by the factory. The
operator took that out on that day, for the reasons below.

## Context

[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
has a released factory stop at its reviewed proposal unless its owner turns
the merge on. Without that line in the city's `weforge.toml`, `weforge-forge
merge` refuses with `operator-merge`, and the merge is the owner's to make.

An owner merges as they please. They may push a commit to the proposal first,
merge over a check that has not passed, or squash or rebase it. The factory's
own merge is held to the tested commit with passing checks; applied to an
owner, that would be a condition on their act.

The design of the feature `owner-merge` in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), approved on 2026-11-17, went further.
The stop was a stage of its own: a record on the work, a patrol that read each
waiting proposal from its forge, closed the part at the owner's merge and
mailed the Mayor what the owner wrote, and rounds of further work the owner
asked for on the proposal. Its Radicle half was built.

The operator decided on 2026-12-24 to take the built part out, and scheduled
nothing in its place. Nobody uses it: the operator's own city merges for
itself, and no city whose owner merges is planned. Waste that is found is cut.
The other course was to keep it unused until a city needs it.

## Decision

**Where its owner merges, a build stops at its reviewed proposal and is resumed
by hand.** It reaches the refusal `operator-merge` only through the gates the
factory's own merge needs: the project's checks on the final tree, the build's
review, and the forge's checks passing or absent. The owner is therefore asked
to merge only what the factory would have merged itself. The stop is a park, as
any refusal is: the Mayor is mailed once, with the proposal that waits for the
owner's merge. Once the owner has merged, the Mayor resumes the step, which
finds the merge and finishes the part.

**The forge is the record of the owner's merge.** A proposal is merged when its
forge records it merged, and nothing else is asked: not its head, not its
checks, not how it was merged. Beside the merge the factory records whether it
is of what was tested. The difference is information and gates nothing.

On GitHub a merge commit, a rebase and a squash all read merged. On Radicle a
patch is merged when the default branch takes a revision of it. A rebase or a
squash pushed to the default branch alone is not recorded, and the owner
records it by pushing it to the patch as a revision.

**The factory replaces no commit it did not make.** An owner's commit on a
proposal stays, and the factory's own merge refuses a proposal whose head is no
longer the one it tested.

## Consequences

A build that stops for its owner reads as parked, though nothing failed, and
its last step needs the Mayor. That is the cost taken until a city whose owner
merges is planned. The factory reads nothing an owner writes on a proposal.

[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md)'s close proves, at
an owner's merge, that a commit is merged when the merged head is that commit
or descends from it, or the default branch holds it. Where an owner replaced
the proposal's history, so that neither holds the tested commit, the close
keeps that commit by a ref in the rig's repository, `refs/weforge/replaced/<part>`,
pushed nowhere, until a decision to give it up is recorded on the part. The
close removes nothing a session or an open task works in.

On Radicle, where the factory's node merges and an owner who is a delegate also
merges on their own line, the delegates' copies of the default branch diverge
and the canonical branch stops moving, after which the factory cannot confirm a
merge. The trial of `owner-merge` found it on the merge line's own path, and it
stands in weforge-method's scope.
