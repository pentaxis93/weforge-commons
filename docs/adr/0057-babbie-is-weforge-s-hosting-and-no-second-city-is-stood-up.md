# 57. Babbie is WeForge's hosting, and no second city is stood up

Date: 2026-12-25

## Status

Accepted

Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md),
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md),
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md),
and
[ADR 0046](0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md).

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
WeForge hosts no factory for anyone else, so its hosting is not kept for
Second Wind's clients either. The rest stands.

## Context

[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
made the next milestone a private city: a second city of the operator's own,
stood up by hand on hosting apart from Babbie, the machine their city
`weforge` runs on. Their main factory was to move onto that hosting once it
worked.

On 2026-12-25 the operator decided that no second city is stood up: "This city
already is my own, and it already runs on its own small server. And it already
builds to my private repositories. And a GitHub adapter is on the way." Later
that day they decided what the hosting is: "Babbie is WeForge's hosting." They
also made the GitHub adapter working in this city the next milestone, since
supporting GitHub is a real need.

## Decision

**Babbie is WeForge's hosting.** The operator has one city, and it runs on
Babbie with all their projects. There is no other hosting for it to move to,
and Babbie does not go away. No second city is stood up beside it.

**The next milestone is the GitHub adapter working in this city.** It is
reached when a change this city made is merged as a pull request in one of the
operator's private GitHub repositories.

Each of the following three points is the liaison's reading, open to the
operator's correction.

- Hosting stays something for Second Wind's clients, one city to each client,
  with no personal accounts in a city. No client's city is planned.
- The qualities the operator asked of the hosting, that it looks after itself,
  contains trouble, loses almost nothing, and feels as good as before or
  better, are wanted of Babbie, and nothing waits on them.
- The key that administers WeForge's other machines gets a small separate
  place, out of the city's reach, so that a session gone wrong cannot reach
  those machines.

## Consequences

What ADR 0045 decides of a client's city stands. The path such a city takes
stays untried until a client is near, which is the cost taken.

Where an earlier record leaves work to the private city, the work is this
city's.
