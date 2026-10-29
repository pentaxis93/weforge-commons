# 5. A change is designed from weforge-ecosystem

Date: 2026-10-27

## Status

Accepted

## Context

A session's instructions come from where it starts. Claude Code and Codex load
the `AGENTS.md` of the working directory, and WeForge Method's route finds the
project's `.weforge/method.toml` from there. A session started in a member
repository reads that member's instructions and none of the ecosystem's; a
session started here reads this repository's and none of any member's.

Under [ADR 0003](0003-one-home-repository-per-change.md), the brainstorm
settles a change's home as part of its design: that is where the shape of a
change becomes clear, and where the change may be split across repositories or
its home moved. A session started in a member cannot do either, because it
sees only that member. The brainstorm must therefore start in a place from
which every member can be reached and any of them can be chosen as the home.

Superpowers, the workflow WeForge Method builds on, assumes that one session
carries its context from one stage of a change to the next, from the
brainstorm through planning to execution. WeForge's sessions are often workers
that carry nothing between stages. The Method's Superpowers integration gives
no answer on sessions and leaves them to Superpowers' default, so the question
of where each stage's session starts and what it is handed has to be answered
somewhere else.

## Decision

A change on the roadmap is designed from weforge-ecosystem: sessions started
there fill its focus slots and brainstorm the items that fill them.

A session that fills an open focus slot writes a handover brief in the item's
working branch, and the home repository in the item's first line when the home
is known, and stops. It proposes the next change, and
the operator decides when its brainstorm starts.

The brainstorm starts in weforge-ecosystem, in a fresh session, from the
brief. It settles the home as part of the design and writes the approved spec
into the home's checkout, committed on a branch named for the change; when the
home does not exist yet, it writes the spec here, and the spec moves with the
home's first commit. It rewrites the item's status line and the decision lines
the design settles, and ends without starting planning.

Planning and execution start fresh in the home, on that branch, as Superpowers
and the Method direct. Parts in other repositories follow ADR 0003 and
[ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md).

The session boundary at the approved spec is a project instruction of
weforge-ecosystem. It applies to sessions started here only, and for those
sessions it takes precedence over the Method's Superpowers integration.

## Consequences

Each stage starts clean from a handover artifact, the brief and then the spec,
so every stage has in hand the context it needs.

The instructions live in this repository's [AGENTS.md](../../AGENTS.md), in
its section "Sessions started here". They apply alike to a person and to an
agent.

The Method's Superpowers integration is unchanged. Taking the session rule
into it, for every project that works under the Method, is a later Method
decision.

A member's reader learns from [CONTRIBUTING.md](../../CONTRIBUTING.md) that a change
arrives in a member as a branch holding a spec, or as a sub-issue.
