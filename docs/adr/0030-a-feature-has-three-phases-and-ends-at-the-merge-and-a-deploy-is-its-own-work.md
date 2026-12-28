# 30. A feature has three phases and ends at the merge, and a deploy is its own work

Date: 2026-11-16

## Status

Accepted

Amends [ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md):
the deploy phase goes.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release of the factory is planned for others to install, so nothing is
decided of what one holds or of an adopter's deploys. The three phases and this
city's rule for a deploy stand.

## Context

[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
gives a unit of work a phase bead for each of brainstorm, plan and build,
"and for deploy where the plan names one", which the Mayor closes when the
parts' deploy tasks are closed. The WeForge pack carried that phase to every
city: its Mayor was told of four phases, and its capacity card had a row for
the fourth.

The build of Gas City's `gascity` pack, which the factory's build is made
from, has no deployment. It ends at `publish`, a pushed branch and an opened
pull request. The deploy phase is WeForge's addition, and what it describes
is true of one city: a merge that must then be made to run on Babbie, by a
restart from a workstation.

The operator asked on 2026-11-16 that what is theirs alone be kept out of
the release, and named automatic deployment as what "could really hurt
naive users". Three courses were weighed for the product:

- *No deploy in the product.* Chosen.
- *An empty, optional deploy phase, as the pack had it.* The release would
  name deploys and carry no rule for them, so an adopter's plan could write
  deploy tasks that run with no caution.
- *The phase with a cautious deploy policy.* Deployment would become
  something the release designs, tests and supports.

For WeForge's own city two were weighed:

- *A deploy is its own piece of work.* Chosen.
- *A deploy is the fourth stage of a feature, in that city alone.* "Done"
  would mean "running", and the product would have to let a city add a
  stage, a public surface built for one city.

A deploy already behaves as work of its own. On 2026-11-13 one restart of
Babbie carried two features' work.

## Decision

A feature has three phases: brainstorm, plan and build. It is done when
every one of its parts is merged, in every city. No phase follows the build,
and the factory a release holds has no word for a deploy.

A deploy is the act of making merged work run on a machine. It is not a
feature and not a phase of one. A city that deploys keeps its deploys as
work of its own.

In WeForge's city a deploy is a task in the city's scope, labelled `deploy`,
which the Mayor files when merged work needs a machine to change. It names
by slug the features whose work it carries, and one deploy may carry
several. The Mayor runs it on demand, by the operator's standing decision of
2026-11-16 on deploys. The rule for a deploy is among that city's own facts
for the Mayor.

A feature is closed against its completion condition, as ADR 0026 decides.
Where that condition asks that something run on a machine, the work is a
part of the feature.

## Consequences

ADR 0026's layers lose the deploy's phase bead and the row that closes it.
The rest of that record stands.

The WeForge pack's Mayor reads of three phases, and its capacity card shows
three stages. CONTRIBUTING describes the loop without a deploy.

The deploy phase beads that are open in WeForge's city when this record is
accepted are closed by the Mayor, each with a reason that names this record.

A feature can be closed while its work runs nowhere yet. What waits for a
deploy is read in the Mayor's briefing, as items of their own, and no longer
as a stage of each feature on the card.

An adopter who deploys what their factory builds does so by their own
means, outside the factory.
