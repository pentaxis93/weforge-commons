# 18. The adopter is the active pole, and what crosses to it is a record first

Date: 2026-11-09

## Status

Accepted

Amended 2026-11-16 by [ADR
0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md):
the settings this record places in `city.toml` are in
`weforge.toml`, and the proposal deadline among them has no default.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no adopter is planned, so the active pole is the operator. The pair, and what
crosses it being a record first, stand for the operator's city.

## Context

The records call the one who runs WeForge the operator, and
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
calls them the human, who takes part at the brainstorm and may attach to the
Mayor's session.
[ADR 0016](0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
has the Mayor send the operator a proposal, which the Mayor's channel carries
to the operator's phone.
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
delivers the factory to adopters, and an adopter may be a person or an agent.

Some of what passes between the factory and the one it serves exists only as a
pane: attaching to the Mayor's session, or brainstorming in a hand. An exchange
that exists only in the pane reaches only whoever watches it, and the store
holds no record of it that another form can carry.

The operator decided it on 2026-11-09, in the strategy session `on-ramp`,
beside ADR 0017. It is recorded here because it binds the Mayor's instructions
and every member's account of whom the factory serves.

The decision rules out two shapes: a factory whose rules depend on whether a
person or an agent holds the key, and a second face, such as a chat or a web
page, that runs a workflow of its own past the approved spec.

## Decision

WeForge serves a pair: an active pole that brings the what, and the factory's
agents that hold the how. The active pole is whoever holds the key, a human or
an agent, and no rule of the factory depends on which. In WeForge's own city
the active pole is the operator; in an adopter's city it is the adopter.

Intent, proposals, status and finished work each cross between the active pole
and the factory as a record in the store. Each is then carried in the form the
active pole takes in. The Mayor addresses a key.

What differs between a human and an agent as the active pole, beyond the form
they take in, is a handful of the city's settings: a proposal's deadline,
spending limits and how tokens are paid. They belong in `city.toml`, the
adopter's one customization point.

## Consequences

ADR 0016's proposal gains carriers beside the phone without changing its
record. Its deadline becomes a setting of `city.toml`. Where ADRs 0015 and 0016 name the human or the
operator, they mean the active pole.

The Mayor's instructions name no kind of operator. The WeForge pack's Mayor
fragment is re-poured by the change that owns it.

A crossing that exists only as a pane, such as attaching to the Mayor or
brainstorming in a hand, gains a record in the store, carried to the active
pole as any other record is.

A second face is a carrier and a rendering, never a second workflow past the
approved spec.

The cost taken is that every crossing is written as a record before it is
carried, where a pane once sufficed.
