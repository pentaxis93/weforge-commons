# 3. One home repository per change

Date: 2026-10-27

## Status

Accepted

## Context

Most WeForge changes land in one repository, and that repository holds
everything about them: the issue, the spec, the plan, the patches and the
evidence. Some changes land in several. A convention every member adopts, a
release that sequences every component, or a fix that needs a matching change
in a service and in the infrastructure that runs it touches more than one
repository, and each of those repositories has its own issues and its own
sessions working them.

Such a change has had no centre. Its design could sit in one repository and
its issues in others, and nothing said which of them the change belonged to.
Two sessions, each started in a different repository, could each believe that
its repository was the change's centre, plan the change from there, and
finish their own parts without anyone checking that the change as a whole was
done.

Sam Newman, *Building Microservices*, 2nd edition, "Cross-Cutting Changes",
describes the same situation between teams. Some changes cannot be kept inside
one service, and the team making one either submits changes to the services
other teams own or asks those teams to make them. Newman records that
coordinating such a change is painful and accepted as exceptional. A rule for
WeForge's cross-cutting changes cannot make them cheap; it can make them
coordinated, with one place that knows every part and its state.

## Decision

Every piece of work that leaves planning for the Git workflow has exactly one
home repository, chosen before any session starts on it.

Routing is an explicit step at two points. The first is when the item enters
the current focus of whoever plans: whoever chooses it names its home and
writes it where the planning lives, which for WeForge is the item's first line
in the operator's outline. The second is inside the brainstorm, where the shape
of the change becomes clear and may move the home. A changed home is written
back where the planning lives.

The home is the repository where most of the change lands. When the subject is
the ecosystem itself, the home is this repository: a release that sequences
every component's release, a convention every member adopts, a migration that
touches all of them.

The home holds the spec, the plan, the evidence and the home issue. The home
issue lists the parts of the change in each repository involved, their order,
and the current state of each. It holds the order and the integration, never a
part's local specification.

Each other repository involved holds one request issue, labelled a sub-issue
as [ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md) describes. Its body
states the repository-local change and what completes it in full, so that the
part can be worked and judged by someone who cannot read the home. That is the
case for every outside reader of a public member whose home is private.

Whether one session works every part from the home, or each repository's own
session takes its part, is decided per change in the home issue. The structure
is the same either way.

Whoever closes the last part goes to the home issue, checks that every listed
part is closed and that the home's own completion condition is met with its
evidence recorded, and only then closes the home.

## Consequences

A member's checks prove the part, not the change. A change spanning
repositories is finished only when its home is closed, and closing the home is
a step of its own with evidence behind it.

A session that opens either side of a change finds its centre at once: the
home issue lists every part, and every request issue names its home.

The home issue is opened by the first session that starts on the change, so
the brainstorm can move the home after the issue exists. The issue in the old
home is then closed as routed to the new home issue or, when its repository
still has a part of the change, relabelled a sub-issue of it.
