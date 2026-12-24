# 5. A brainstorm starts where it can reach every member

Date: 2026-10-27

## Status

Accepted

Amended 2026-10-29 by [ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md): the brainstorm starts from a request or an issue and records its brief in the home issue.

Amended 2026-10-31 by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): the brainstorm records the brief on the change's epic alone.

Amended 2026-11-16 by [ADR 0029](0029-the-unit-of-work-is-a-feature.md): the
unit of work it calls a change is a feature.

## Context

A change's home is part of its design under
[ADR 0003](0003-one-home-repository-per-change.md). A brainstorm may choose
any member as the home or split the work across members, so its starting
session needs to reach them all. Early member sessions saw only their own
repository. A WeForge hand can reach every member from a rig or from the city.

Superpowers, the workflow WeForge Method builds on, assumes that one session
carries its context from one stage of a change to the next, from the
brainstorm through planning to execution. WeForge's sessions are often workers
that carry nothing between stages. The Method's Superpowers integration gives
no answer on sessions and leaves them to Superpowers' default, so the question
of where each stage's session starts and what it is handed has to be answered
somewhere else.

## Decision

The brainstorm starts in a fresh session that can reach every member and
choose any of them as the change's home. It starts from a request or issue,
settles the home as part of the design and commits the approved spec to a
branch named for the change in the home's checkout. A spec for a new
public home can wait in weforge-commons until the home's first commit.
The brainstorm records the brief on the change's epic and ends at the
approved spec.

Planning and execution start fresh in the home, on that branch, as Superpowers
and the Method direct. Parts in other repositories follow ADR 0003 and
[ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md).

The session boundary is a WeForge project instruction for this workflow.
It takes precedence over the Method's Superpowers integration for these
sessions.

## Consequences

Each stage starts clean from its handover artifact. The brainstorm reads
the brief and the planner reads the approved spec, so the artifacts carry
the context between stages.

[AGENTS.md](../../AGENTS.md#sessions-started-here) carries the instruction for
people and agents.

The Method's Superpowers integration is unchanged. Taking the session rule
into it, for every project that works under the Method, is a later Method
decision.

A member's reader learns from [CONTRIBUTING.md](../../CONTRIBUTING.md) that a change
arrives in a member as a branch holding a spec, or as a sub-issue.
