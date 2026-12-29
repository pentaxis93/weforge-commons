# 15. WeForge's sessions are autonomous, and the Mayor is their executive

Date: 2026-11-07

## Status

Accepted

Amended 2026-11-09 by
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md):
the human it names is the active pole, whoever holds the key, a human or an
agent.

Amended 2026-11-16 by [ADR
0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md):
what this record states for every city is an autonomy setting that a city's
owner turns on.

Amended 2026-12-28 by [ADR 0061](0061-the-city-does-not-publish-its-planning-store.md):
the city's scope is no longer published. The rule that a worker never puts a
secret where it would become text stands, since a store may be published again
and its whole history would go with it.

## Context

weforge-infra's documents held that the controller's keys act only inside an
operator gate, with the operator's approval: an operation happens only within
a task marked as a gate. The operator never agreed with that ontology.
WeForge's sessions run with nobody inside them, and nothing in the system may
depend on a person existing.

The Gas City pilot's verdict of 2026-11-06 asked for a working city that runs
without formal approvals, "a bureaucratic mechanism that don't really have a
place in a system like WeForge", and for a real escalation to the operator in
their place.

The brainstorm of the worker's hands on 2026-11-06 found the identity question
answered by the Radicle ontology: a key is a node's and a node is a device's,
so a worker on Babbie runs as Babbie with Babbie's keys. What remained to
decide was the posture. It is recorded here because it binds every member.

The alternative rejected was to keep the gate, with the change's spec and
weforge-infra's documents alone stating the posture. That would leave a
decision binding every member in a private repository, and the arc's sixth
change would re-derive it. The arc is recorded in the weforge repository
(`rad:zBHqhkM1cFioJbwsVithywp6wLVx`), at
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) records the loop this
posture sits in, and
[ADR 0014](0014-weforge-writes-its-programs-in-rust.md) the language its
programs are written in.

## Decision

WeForge's sessions are autonomous. No step of the loop depends on an operator
being present. The human takes part at the brainstorm, where the design is
made, and may attach to the Mayor's session at any time.

The approved spec is the decision. Everything from the plan to the deploy is a
consequence of that approval, and no later step holds finished work for a
formal approval. Alignment is reached at the design stage, not checked at
every stage after it.

The Mayor is an executive. It is given WeForge's values, goals and approaches,
and trusted to lead with discretion; it is not bound by a book of conditions.
It decides when to reach the human.

Escalation is for genuine engineering choices, where there is a real
trade-off to make, and for what the spec did not foresee: a situation at a
step that differs from what the plan assumed, or an act only a hand outside
the city can do, such as restarting the host the city runs on or supplying a
credential no machine holds. It is never a rubber stamp. The single
escalation tool is the Mayor's, built by the arc's third change, the Mayor's
channel.

There is no operator gate. The phrase, and the rule that an operation happens
only within a task marked as a gate with the operator's approval, are retired
from every member's current documents. Historical records keep their words.

A worker never puts a secret where it would become text, because the city's
scope is public.

## Consequences

The documents that state the rule are re-poured by the change that owns them:

- weforge-infra's `AGENTS.md` and `docs/operations.md`, by the worker's hands
  (the change with the slug `workers-hands`).
- weforge-commons' `CONTRIBUTING.md` and the WeForge pack's Mayor fragment, by
  the arc's sixth change, the loop in the city.
- Each member's `AGENTS.md` where it names a gate, reviewed by the arc's
  seventh change, the public steps.

A session that meets a decision it cannot settle from the spec escalates
through the Mayor's channel and does not wait for an approval nobody is there
to give. A step that would once have stopped for the operator proceeds on the
approved spec.

The cost taken is that a mistake in a design reaches the deploy without a
person's check between them, so the brainstorm, where the human takes part,
carries the weight the gates once spread across the loop.
