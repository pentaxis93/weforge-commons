# 45. WeForge hosts a factory for each of Second Wind's clients, and the operator's factory runs on the same hosting

Date: 2026-12-21

## Status

Superseded by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md)
on 2026-12-26: WeForge is the operator's one private city and hosts no
factory for anyone else.

Supersedes, with
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md),
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md).
Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md),
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md),
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md),
and
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md).

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
Babbie is WeForge's hosting. The private city is not stood up, and the
operator's factory moves to no other machine. The next milestone is the GitHub
adapter working in the operator's city. What this record decides of a client's
city stands.

## Context

[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
delivered the factory as a box of its own, a guest on the adopter's machine
or the same environment on a server, built from one definition that WeForge
maintains and its own machines consume.
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
made a light install in the adopter's own account the way in, and left the
box as the home of a factory that runs day and night, on the adopter's
server or on WeForge's.
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
named three offers: the factory, which a person installs; Cloud, a factory
WeForge runs for someone; and the Hub.
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md)
gave the light install two forms on a person's own machine.

On 2026-12-20 the operator parked the hosted service, and no work served it.
On 2026-12-21 they decided that hosting returns, for Second Wind's clients
specifically, and that the route's next milestone is a private city: a city
stood up by hand from the definition's template on WeForge's hosting,
building to GitHub, for a named person. The first is a city of the
operator's own, and it proves the hosted path before the operator's main
factory moves onto it. It is recorded here because it binds the factory's
repository, the repository that declares WeForge's hosts, and every member
the factory is built from.

Two other milestones were weighed and declined. Keeping the factory release
without its parts for strangers would not exercise a hosted city at all.
Setting no milestone until a client is near would leave the path a client's
city takes untried until a client needs it.

## Decision

A factory that WeForge serves runs on WeForge's hosting. Each of Second
Wind's clients has a city of their own there, on a machine of its own and in
an account of its own on that machine, made from the definition's template
and run under the client's own policies.

One city runs to a machine, and a virtual machine counts as a machine. The
operator decided this layout on 2026-11-18, in the change `factory-machine`,
because Gas City runs several cities on one machine but does not yet keep
them apart: one city's processes can act under another's name, settings meant
for one city reach every city on the machine, and all of them share one set
of resource limits. A change to the layout is the operator's.

The first cities are stood up by hand, before any part of standing one up is
made a product.

Once a hosted city works, the operator's own factory runs on the same
hosting, as a city made the same way, on a machine of its own. There is one
factory, not two: the city WeForge runs every day takes the path a client's
city takes, so every day of WeForge's own work tests that path.

Apart from the operator's own, WeForge hosts a factory only for Second Wind's
clients.

## Consequences

ADR 0017's box has one home, WeForge's hosting, and the factory is not
installed as a guest on a client's machine. Its one definition, consumed by
WeForge's machines and by every hosted city, stands, and a release of WeForge
is still a release of the definition's whole pinned set.

ADR 0019 is superseded. Its light install goes under ADR 0047, and the
always-on box it kept becomes the hosted city of this record.

ADR 0024's Cloud is this hosting, for Second Wind's clients. The factory is
not an offer a person installs.

With ADR 0047, the release's proof from the site that
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
set is replaced by this record's milestone: a city stood up by hand from the
definition's template on WeForge's hosting delivers a change to one of the
operator's own GitHub repositories as a merged pull request, and the
operator's main city runs there.

The forms ADR 0041 gives the light install on a person's own machine are not
built. The decisions of ADR 0041 that bear only on a person's own machine no
longer bind: Nix installed where it is absent, Linux as the only supported
system, an uninstall that leaves the machine as it was, and the disclosure of
an administrator's rule in the person's account, with the numbered points that
read the two forms. What it decides of a city's own account, with no
administrator's right for its workers, holds for every hosted city. The GitHub
path that its last consequence left to the next release is the private city's,
with the account that holds ADR 0033's GitHub App key. One Radicle identity
and the upgrade's verification are not decided here, and stand until a change
of their own.

Two clients' cities never share a machine, so the machine is the boundary
between clients. Within its machine, a city's account keeps its workers to
what the account holds, with no administrator's right, so the boundary that
ADR 0041's separate account drew around a person's credentials is drawn here
around the machine's own.

A hosted city is made from the definition's template, as
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
decides, so the template comes before the first hosted city. ADR 0025's
definition is installed in a city's account on WeForge's hosting, one city
to a machine, and not by a person on their own machine. Once a hosted city
works, the operator's factory is installed the same way, not by a path of
its own.

ADR 0033's GitHub App, which a factory's owner registers and installs,
stands for a hosted city that builds to GitHub. What ADR 0033 requires of the
light install falls with ADR 0019.

What a paid hosted service needs is settled with the hosting work before a
client's city is stood up. That includes unattended agents on a client's
subscription and secrets kept for a client.

The cost taken is that WeForge runs and keeps every client's city on its own
hosting, a machine to each, at least a virtual one, and every client depends
on that hosting staying up.
