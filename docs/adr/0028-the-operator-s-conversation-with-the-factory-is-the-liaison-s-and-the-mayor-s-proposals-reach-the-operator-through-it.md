# 28. The operator's conversation with the factory is the liaison's, and the Mayor's proposals reach the operator through it

Date: 2026-11-15

## Status

Accepted

Amended 2026-11-16 by the change `operator-intent`: the operator's decisions are recorded with their reasons, and the liaison carries the operator's intent.

Amended 2026-12-22 by
[ADR 0051](0051-a-question-of-the-mayor-s-is-answered-by-whoever-can-see-its-truth-best.md):
the liaison also answers by its own judgment what turns on engineering truth,
and a trade-off is not the operator's for its cost alone.

## Context

[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
makes the Mayor the executive of a city's sessions and lets the human attach
to the Mayor's session at any time.
[ADR 0016](0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
has the Mayor send the operator a proposal for a decision that is theirs.
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md)
has WeForge serve an active pole that brings the what and agents that hold
the how, and has whatever crosses between them be a record in the store
first. [CONTRIBUTING.md](../../CONTRIBUTING.md) has the Mayor write the
handover brief a change's brainstorm starts from.

Together these made the Mayor the one session the operator talked with, and
the two jobs run on different clocks. A city's work arrives in minutes; an
operator's thinking runs over hours and days. Conversation filled the
Mayor's context while builds waited on it, the thread of a conversation did
not survive the Mayor's handoff to a fresh Mayor, and what surrounds a
change, its urgency or its order, was carried into its brainstorm by the
operator's hand.

The operator decided the answer on 2026-11-14 and 2026-11-15, in the
brainstorm of the change `liaison-agent`. The spec is in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), at
`docs/superpowers/specs/2026-11-15-liaison-agent-design.md`, and that
repository's own record decides the factory's mechanism. What is recorded
here binds every member's account of whom a session answers to, the loop in
CONTRIBUTING, and the Mayor's instructions.

The courses declined: a liaison that carries the operator's intent one way
only, which leaves the operator two conversations; a liaison that is the
only route to the operator, which a city that turns it off, or whose liaison
has crashed, would lose its alert by; and a liaison that decides for the
operator what ADR 0016 keeps for them.

## Decision

A city has a standing session beside the Mayor, the liaison, and the
operator's conversation with the factory is the liaison's. The operator
talks plans, questions and priorities through with it at their own pace, and
it carries their intent to the Mayor by mail: what the operator wants
achieved, the goal, the constraints and the reason, in the liaison's own
words. The operator may still talk with the Mayor, and no rule forbids it.

ADR 0018's division holds at each crossing. The operator brings the liaison
the what, and the liaison brings it to the Mayor: what must be true, what
must not break and what surrounds it. The Mayor holds the how, with its full
judgment, and stays the executive of ADR 0015. The liaison commits none of
the city's resources: it dispatches nothing, files no work and opens no
change.

The Mayor acts on the liaison's mail as on the operator's intent. A decision
of the operator's, a choice that binds the city, is on the bead it concerns,
with its reason, before that mail is sent, as ADR 0018 requires of every
crossing. Whichever session the operator talks with, the Mayor or a hand,
carries their intent and records their decisions in the same way.

A change's handover is written by the session that had the conversation: the
liaison, or the Mayor for a change that begins in the Mayor's own session.
The liaison's mail to the Mayor carries the brief the change's epic will
hold, so the Mayor opens a change from that mail alone. The Mayor opens
every change, making its epic and phase beads and starting its brainstorm,
as
[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
decides.

A proposal under ADR 0016 is still the Mayor's, still a record first, and
still passes by lazy consensus. Where a liaison is running it reaches the
liaison first, which answers it under a standing decision of the operator's
that names its kind, or carries it to the operator, and writes the
operator's decision on the proposal's bead. A proposal the liaison has not
taken within a bound the city sets is delivered to the operator directly,
and where no liaison is running every proposal is, at once. No path to the
operator depends on the liaison being alive.

The liaison answers the Mayor from the operator's intent and decisions, and
on routine policy by its own judgment, recording each such answer as its own
with its reason. A real trade-off that is costly to undo stays the
operator's, as ADR 0016 decides.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) is re-poured where the loop says who
writes a change's handover brief and how a brainstorm begins, by the change
that accepts this record.

The WeForge pack's Mayor fragment gains its section on the liaison, and the
city's `AGENTS.md` its account of sessions the operator works in, each by
its own part of that change. A session opened only for the operator to
shape ideas in is no longer needed.

Where ADRs 0015 and 0016 have the operator attach to the Mayor or receive
the Mayor's proposal, they stand: the liaison is the usual carrier of both
and replaces neither.

ADR 0018 names one active pole. The operator names the two sides of any one
exchange the positive and the negative pole, a role in that exchange and not
a fixed party, so that the liaison is the Mayor's positive pole as the
operator is the liaison's. This record applies that reading and leaves ADR
0018's text to a change of its own.

The cost taken is a second session that exercises judgment on the operator's
behalf, bounded by what it must bring to them and visible in the record, and
one mail's round trip between the operator's decision and the Mayor's act.
