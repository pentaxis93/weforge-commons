# 27. A city's capacity is its subscriptions' burn, and priority orders the queue

Date: 2026-11-12

## Status

Accepted

Amends [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md).

Amended 2026-12-24: an allowance is a stock to spend until its reset, and pace
no longer decides. The Mayor no longer steers each allowance to a target at its
reset, and the operator sets no target. Work goes where there is room, and no
account runs dry while another that could do the work has some left. The WeForge
pack holds the rule.

## Context

[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) writes the operator's
capacity into the planning store as priority: P1 means a change is in a focus
slot, and the number of slots, two then and three since 7 November 2026, is
the capacity. [CONTRIBUTING.md](../../CONTRIBUTING.md) states the same under
"Priority is capacity".

The count was a substitute for something nobody could read. Since the Gas
City pilot the Mayor, not the operator, holds the work in flight, and what
limits it is how much of each model subscription's weekly allowance is left,
together with what the development host can build at once. Changes differ
too much in size for a count to follow that. On 12 November 2026 the city's
scope held six epics at P1, the operator's own record said both "three
projects" and "there is no fixed count of slots", and the operator paced one
subscription by hand.

The operator decided the answer on 2026-11-12, in the brainstorm of the
change `city-capacity`, reversing their own decision of 7 November on the
count, because a count had only ever stood in for a plan made from the burn
the subscriptions actually show. The spec is
weforge-method's (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`)
`docs/superpowers/specs/2026-11-12-city-capacity-design.md`. It is recorded
here because the priority table binds every repository whose work is planned
in the store.

Three ways were weighed:

- *A count the operator sets*, as before: simple, and wrong whenever changes
  differ in size, so capacity idles or an allowance overruns.
- *A ceiling the operator sets, with the Mayor free beneath it*: a guard
  against the Mayor taking on more than it can coordinate, at the cost of a
  number to keep in every place the count was kept. Declined while the
  host's own limit is tighter.
- *No count; the Mayor sets how much runs from the burn*: chosen.

## Decision

The store no longer writes capacity as a count. A city's capacity is each of
its subscriptions' allowance over its window, and what its host can build at
once. The Mayor sets how many changes are being planned, built and deployed,
and how hard each is pushed, so that each allowance is used to the city's
target at its reset and none is exceeded. The operator sets the target and
the subscriptions.

A change's place in its life is read from its phase beads, not from its
priority. The Mayor makes a change's epic and phase beads when the change's
handover brief is written, so a change that waits for its brainstorm is
already a record.

Priority orders the queue and nothing else:

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting everything | The operator, or a session at once, saying so |
| P1 | On the route to the next milestone | The Mayor, by the route the operator set |
| P2 | Beside the route | The Mayor, or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

Among the changes that wait for the city, the Mayor takes the lowest number
first. P1 has no limit. Every bead under an epic still carries the epic's
priority.

The operator opens a brainstorm; the Mayor does not call for one. Every
brainstorm opens through the Mayor, which may decline one for want of
allowance and says when there will be some. In the
[city-capacity design](https://weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE/tree/docs/superpowers/specs/2026-11-12-city-capacity-design.md),
the person or agent that shapes the project begins the brainstorm and the
other receives it. For WeForge, the operator shapes the project. An envoy
starts from the operator's principles. In an agent-led project, that agent
would initiate its brainstorms.

## Consequences

ADR 0013's sentence that the operator's capacity is its focus slots, its
priority table, and its sentence that a slot's being open is the operator's
word no longer hold; this record's table replaces them.

[CONTRIBUTING.md](../../CONTRIBUTING.md)'s "Priority is capacity" is
rewritten to this record, and its loop names the handover brief as the
moment a change's epic is made. Both are a part of the change that accepts
this record.

How a city reads its allowances, shows them and steers by them is the
WeForge pack's, recorded in weforge-method's own series.

The cost taken is that how much runs at once is no longer a number anyone
can read off a document. It is read from the Mayor's briefing, which shows
the changes in flight and each allowance's burn.
