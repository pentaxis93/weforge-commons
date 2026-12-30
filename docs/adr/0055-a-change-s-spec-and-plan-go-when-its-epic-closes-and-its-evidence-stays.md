# 55. A change's spec and plan go when its epic closes, and its evidence stays

Date: 2026-12-23

## Status

Accepted

Amends [ADR 0003](0003-one-home-repository-per-change.md),
[ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md) and
[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): the home holds the spec
and the plan while the change is open.

Amended 2026-12-30 by
[ADR 0062](0062-a-delivery-s-report-is-the-account-in-its-proposal.md): a
delivery's report is the account in its proposal, no report file is committed,
and the reports already committed go, save what is still read.

## Context

Those records say that a change's home holds its spec, its plan and its
evidence, and none says for how long. Nothing removed a spec or a plan, so on
2026-12-23 they were about 280,000 lines across WeForge's repositories, more than
all the Rust its programs are written in. A search of a repository goes through
them, and finds plans that the code has since left behind.

A file deleted from `main` stays in its history. Some finished plans still held
the only copy of a procedure in use, which was found when a model of another
family read the first of them that were to go.

## Decision

A change's spec and plan stand in the change's home while the change's own epic
is open, and are deleted when that epic closes. The close of a part's epic
deletes nothing. The plan here includes the requirements, plan and tasks a
build keeps under `docs/superpowers/builds/`.

What a later reader still needs moves first, to a guide or beside the code it
concerns. A document that stays and refers to a deleted spec or plan names a
commit that holds it.

The evidence stays, the build's final report with it.

## Consequences

The Mayor, who closes the change's epic, sees that its spec and plan are
deleted. [CONTRIBUTING.md](../../CONTRIBUTING.md) says so at the epic's close.

A finished design is read from the history. A search of the tree no longer
finds it.
