# 46. A factory reaches each forge through an adapter, and the Radicle adapter builds to the WeForge ecosystem alone

Date: 2026-12-21

## Status

Accepted

Amends
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md).

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
the private city's milestone is replaced by the GitHub adapter working in
the operator's city, on Babbie.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
no client has a factory. The GitHub adapter builds under the operator's own
policy, and each adapter lands work where this record says.

## Context

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
has the factory deliver a project's work to the forge the project names,
GitHub or Radicle, through the pack's forge contract, with each forge an
adapter behind it. It set the factory release's proof as the operator
installing the factory from the site on a machine that is not Babbie and
delivering a change to one of their own GitHub repositories.
[ADR 0036](0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md)
keeps Radicle as WeForge's only source, with read-only mirrors on GitHub.

Neither says where on each forge a factory's work may land. A Radicle
adapter could be asked to serve any seed, network, or node a person sets up,
and the question whether WeForge keeps Radicle at all had been put to the
operator.

The operator decided on 2026-12-21, beside
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md).
It is recorded here because it binds the pack, its two adapters, every city's
configuration, and every member's account of how its work is delivered.

## Decision

Radicle stays WeForge's public forge, and the question of retiring it is
closed.

A factory is forge-agnostic. It reaches a forge through an adapter behind the
forge contract, and the adapter decides where the factory's work lands:

- **The GitHub adapter** builds to personal repositories on GitHub, public or
  private, under each factory's own policy.
- **The Radicle adapter** builds to the WeForge ecosystem: WeForge's public
  seed and the repositories that grow on it.

WeForge's Radicle support serves that ecosystem alone. A Radicle
configuration or deployment of any other kind, such as another seed, a
private network, or a node set up its own way, is not supported.

The reasons are technical. WeForge's public forge, and the ecosystem the
Gazette reports on, are made of Radicle, and GitHub cannot carry them. With
one adapter for each forge, the operator and each client set their own
policy for where their work lands. Holding Radicle to the one ecosystem
leaves its adapter one seed and one configuration to support.

## Consequences

ADR 0020's rules stand. A project names its forge, one per project, and every
forge operation goes through the contract. What this record adds is where
each adapter lands work. ADR 0020's release proof from the site is retired
with the factory release under ADR 0047, and the private city's milestone
under ADR 0045 takes its place: a city stood up by hand on WeForge's hosting
delivers a change to one of the operator's own GitHub repositories as a
merged pull request.

A hosted city builds through the adapter of the forge its project names:
GitHub for repositories on GitHub, a client's or the operator's, and Radicle
for the ecosystem's. The GitHub side
and the Radicle side are each a narrow set of acts under the one contract and
the one factory, so the factory does not grow two change loops.

No work builds toward Radicle setups outside the ecosystem.

A factory whose owner is not in the ecosystem builds to GitHub alone, as
ADR 0047 decides.

ADR 0036 is unchanged. Radicle is WeForge's only source, and its GitHub
mirrors stay read-only.

The cost taken is that a person who works on Radicle outside the WeForge
ecosystem has no factory support there.
