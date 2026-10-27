# 5. A change is activated from the ecosystem seat

Date: 2026-10-27

## Status

Accepted

## Context

A session's instructions come from where it starts. Claude Code and Codex load
the `AGENTS.md` of the working directory, and WeForge Method's route finds the
project's `.weforge/method.toml` from there. A session started in a member
repository reads that member's instructions and nothing of the ecosystem's; a
session started here reads this repository's and nothing of any member's.

Under [ADR 0003](0003-one-home-repository-per-change.md), routing happens
inside the brainstorm: that is where the shape of a change becomes clear, and
where the change may be split across repositories or its home moved. A
session started in a member cannot do either, because it sees only that
member. The brainstorm must therefore start in a place from which every member
can be reached and any of them can be chosen as the home.

Superpowers, the workflow WeForge Method builds on, assumes that one session
carries its context from one stage of a change to the next, from the
brainstorm through planning to execution. WeForge's sessions are often workers
that carry nothing between stages. The Method's Superpowers integration gives
no answer on sessions, by design, so the question of where each stage's
session starts and what it is handed has to be answered somewhere else.

## Decision

The role of a session started in weforge-ecosystem to move the roadmap along
is the ecosystem seat, named, as every seat is, by its repository.

A seat session fills an open focus slot in the roadmap. It writes the chosen
home repository in the item's first line and a handover brief in the item's
working branch, and stops. It proposes the next change and does not take it.

The brainstorm starts in the seat, in a fresh session, from the brief. It
writes the approved spec into the home's checkout, committed on a branch named
for the change; when the home does not exist yet, it writes the spec here, and
the spec moves with the home's first commit. It rewrites the item's status line
and the decision lines the design settles, and ends without starting planning.

Planning and execution start fresh in the home, on that branch, as Superpowers
and the Method direct. Parts in other repositories follow ADR 0003 and
[ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md).

The session boundary at the approved spec is a project instruction of
weforge-ecosystem. It applies to sessions started here and nowhere else, and
for those sessions it takes precedence over the Method's Superpowers
integration.

## Consequences

Each stage starts clean from a handover artifact, the brief and then the spec,
so no stage depends on context a session may not carry.

The instructions live in this repository's [AGENTS.md](../../AGENTS.md), in
its section "The ecosystem seat". They make no distinction between a person
and an agent in the seat.

The Method's Superpowers integration is unchanged. Taking the session rule
into it, for every project that works under the Method, is a later Method
decision.

A member's reader learns from [docs/planning.md](../planning.md) that a change
arrives in a member as a branch holding a spec, or as a sub-issue.
