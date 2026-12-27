# 47. The WeForge ecosystem has no front door, and WeForge does not aim at mass adoption

Date: 2026-12-21

## Status

Accepted

Supersedes, with
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md),
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md).
Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md),
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md),
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md),
and
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md).

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
no graduate is invited into the ecosystem, and no one else is. Only the
operator's code is on it, and only the operator's repositories are
registered. No client's city is hosted. The rest stands.

## Context

[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
made a light install, from the site, the factory's front door: the way a
person who had not met WeForge would first try it. The factory release was
to open that door to anyone, after a public opening and a launch had each
passed their gates.
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
had registration follow a private start, and
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
named the Hub, a shared home for projects, among WeForge's offers. The Hub's
registry accepts a repository from any delegate who signs for it.

On 2026-12-21 the operator decided that WeForge is a public forge with no
front door, now or later, and that it no longer aims at mass adoption. It is recorded
here because it binds every member that addresses a newcomer: the factory,
the Hub's code, the site, and the public documents of each.

## Decision

The WeForge ecosystem, WeForge's public seed and the repositories on it, is
public to read and is joined by invitation alone.

Until Second Wind's first clients graduate, only the operator's code is on
it. A graduate may then be invited to join. A client who is not invited, or
who does not join, keeps their factory building to GitHub, unconnected to
the ecosystem, as
[ADR 0046](0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md)
decides.

No open door is intended later. WeForge does not aim at mass adoption.

A front door needs what an invited graduate does not: an install that works on a
stranger's machine, registration open to anyone, and support for setups that
WeForge did not make. Every factory in the ecosystem belongs to the operator
or to an invited graduate, and WeForge stands each one up itself on WeForge's
hosting, as
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
decides.

## Consequences

ADR 0019 is superseded, with ADR 0045. WeForge offers no light install for
strangers, from the site or elsewhere.

What other records built on that light install and the factory release falls
with them: ADR 0020's release proof from the site, ADR 0025's install by a
person on their own machine, what ADR 0033 requires of the light install,
and the forms ADR 0041 gives the light install on a person's own machine.
Each carries an amendment line, and ADR 0045 says what takes their place.

Registration on the seed is not offered to outsiders. It is open only to the
repositories of the operator and, later, of an invited graduate. ADR 0017's registration after a private start is
registration of that kind, and
[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
still makes registration the act that makes a repository WeForge's. The
registry's open path, where any delegate's signature adds a repository,
contradicts this record until a change in the Hub's code closes it.

ADR 0024's Hub is the ecosystem's shared home, joined by invitation.

The checks that a public opening and a launch were to pass are retired.
Those that still serve WeForge's own machines go on, and what hosting a
client's city needs goes with the hosting work under ADR 0045.

WeForge's site, its members' READMEs, and the documents that invite a stranger
to install the factory or to register a repository are brought level with
this record by a change of their own. Until then this record holds over
them. Dated specs, plans, and evidence are records of their day and keep their
words.

The cost taken is that the ecosystem grows only as fast as invited graduates
join it, and a person who finds WeForge on their own can read it but cannot
join it.
