# 16. A decision that needs the operator is a proposal that passes by lazy consensus

Date: 2026-11-07

## Status

Accepted

Amended 2026-11-09 by
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md):
the operator is the active pole, a human or an agent; the proposal is a record
in the store, carried in the form the active pole takes in; and its deadline
becomes a setting of `city.toml`.

Amended 2026-11-16 by [ADR
0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md):
what this record states for every city is an autonomy setting that a city's
owner turns on.

Amended 2026-12-22 by
[ADR 0053](0053-what-the-city-puts-to-the-operator-holds-whenever-it-is-read.md):
that record extends the form of a proposal, and a bare veto holds from the
moment it is given, with its reason sought separately.

## Context

[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
set the posture: WeForge's sessions are autonomous, the approved spec is the
decision, and the Mayor escalates genuine engineering choices and what a hand
outside the city must do. It left the escalation's lifecycle open: what
qualifies, what a proposal says, how long it waits and what happens when no
one answers. Every session that meets a decision it cannot settle needs that
answer, so it binds every member.

The operator's first instinct was a default that proceeds after a long wait.
Their discomfort with it was that an absence could end in a return to a state
they did not expect, and that a stall was no better.

The brainstorm of the change `mayor-channel` on 2026-11-07 weighed the
alternatives, and rejected each as needing more control than the city yet has:

- One-way and two-way doors, with no default through a one-way door.
- Preparing the default up to the door, with the open patch as the waiting
  room.

It chose Apache's lazy consensus, as the Apache Software Foundation practises
it: a proposal passes when no one objects within 72 hours, and an objection
carries its reason. It is chosen alone and always on, with its whole
lifecycle.

[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) records the loop this
sits in. The arc is recorded in the weforge repository
(`rad:zBHqhkM1cFioJbwsVithywp6wLVx`), at
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

## Decision

Every session escalates through the Mayor. The Mayor resolves what it can, and
for a decision that is the operator's it sends one proposal.

Three doors qualify, and nothing else:

- A real trade-off the spec did not settle, whose wrong answer is costly to
  undo, such as a design direction, a merge that changes a public contract or
  a deploy. It is not a choice a spec, plan or record already answers, or one
  the Mayor can try and reverse.
- A situation the plan did not foresee that stops a change, and that the
  Mayor cannot clear after doing what the documents allow.
- An act only a hand outside the city can do.

These are not escalations: an approval of any kind, progress, a parked build
the Mayor can resume, a gate's question, and anything a briefing covers.

A proposal states what the Mayor intends to do, the options with their
trade-offs, why the default, and the deadline: "unless you object by
\<time\>, I proceed".

The window is 72 hours. The Mayor may shorten it to no less than 24 hours,
with a reason, and never lengthens it. Within the window the operator may:

- +1, and the Mayor proceeds at once.
- Choose another option.
- −1 with a reason: a veto says why and, where it can, what instead.
- Ask for more time, which moves the deadline.

The operator sets how long the city waits on their silence, as
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
records. A unilateral extension would keep the city waiting beyond the
time the operator gave it. The operator can extend their own deadline by
asking for more time.

The Mayor's channel sends a reminder at two thirds of the window. Silence at
the deadline is consent: the Mayor proceeds and records that the proposal
passed. Work the proposal does not block never waits on it.

The exception is a proposal that waits on an act only a hand can do. Silence
never passes it; its reminder repeats every 72 hours until the hand acts.

A proposal is never a formal approval and never a rubber stamp.

## Consequences

The Mayor's channel carries the decision: the WeForge pack's escalation tool,
its watchdog and its record, and `weforge-method`'s ADR 0021. The pack's Mayor
fragment states it. This repository's `CONTRIBUTING.md` points to it, and its
rewrite is the arc's sixth change, the loop in the city.

A session never waits for an approval nobody is there to give.

The cost taken is that a decision can pass while the operator is away for
three days. The floor of 24 hours, the reminder and the exception bound it.
