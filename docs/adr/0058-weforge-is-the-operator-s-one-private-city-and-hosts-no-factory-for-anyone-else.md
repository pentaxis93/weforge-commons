# 58. WeForge is the operator's one private city, and hosts no factory for anyone else

Date: 2026-12-26

## Status

Accepted

Supersedes
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md).
Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md),
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md),
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md),
[ADR 0046](0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md),
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md),
and
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md).

## Context

[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
had WeForge host a factory for each of Second Wind's clients, with the
operator's factory on the same hosting.
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md)
let a client who graduated be invited into the ecosystem.
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md)
made Babbie the hosting and stood up no second city, and left standing what
ADR 0045 decides of a client's city.

On 2026-12-26 the operator decided that WeForge is the private city only, as
it was before: the operator's one city, on Babbie. It hosts no factory for
anyone else, and no graduates are invited. The reason is that the plan to
give others cities of their own was the only change away from the private
city, and that plan has ended.

It is recorded here because it binds the factory's repository, the
repository that declares WeForge's hosts, and every member that addresses a
newcomer.

## Decision

**WeForge is the operator's one private city, on Babbie.** It is the
operator's own software factory. It hosts no factory for anyone else, so no
client has a city. The hosted-service plan is parked, and no work serves it.

**No one is invited into the ecosystem.** WeForge is a public forge with no
front door, only the operator's code is on it, no open door is intended
later, and it does not aim at mass adoption.

What ADR 0045 recorded that did not rest on a client stands, for the
operator's city:

- One city runs to a machine, and a virtual machine counts as a machine. The
  operator decided this on 2026-11-18, because Gas City runs several cities
  on one machine but does not yet keep them apart. A change to this layout is
  the operator's.
- The city's account keeps its workers to what the account holds, with no
  administrator's right.

## Consequences

Nothing is built for a client: no client's city, no boundary between clients,
and nothing that a paid hosted service needs.

Where an earlier record or amendment speaks of a hosted city, that city is
the operator's, on Babbie. Where it speaks of a client or a graduate, there
is none.

What ADR 0045 and ADR 0047 took from earlier records stays taken:
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
remains superseded, and no light install is built.

Registration on the seed is open only to the operator's repositories. The
registry's open path, where any delegate's signature adds a repository, still
contradicts this until a change in the Hub's code closes it.

What ADR 0057 decides for Babbie and this city stands.
