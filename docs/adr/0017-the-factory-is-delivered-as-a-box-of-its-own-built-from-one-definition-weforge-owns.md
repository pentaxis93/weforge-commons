# 17. The factory is delivered as a box of its own, built from one definition WeForge owns

Date: 2026-11-09

## Status

Accepted

Amended 2026-11-11 by
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md):
a person first installs the factory into their own account, with an uninstall
that leaves the machine as it was, and the box is the form of a factory that
runs day and night.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md):
the box has one home, WeForge's hosting, where each of Second Wind's clients
has a city on a machine of its own, one city to a machine, in an account of
its own, and the operator's factory runs the same way; the factory is not
installed on a client's machine. The one definition stands.

Amended 2026-12-21 by
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the ecosystem is joined by invitation alone, and registration on the seed is
not offered to outsiders.

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
the operator's factory runs on Babbie, which is WeForge's hosting, and
moves to no other machine.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
the box runs on Babbie for the operator's one city. No client has a city, and
no one is invited into the ecosystem.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release is planned for others to install, so no box is built for an
adopter and no installable release is cut. The one definition stands, for the
operator's city.

[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
carries out its consequences.

## Context

WeForge's factory is the city, its agents and the tools they run with. It has
been built for Babbie alone, by pentaxis93-nix-config, the Nix configuration of
the operator's machines, which is the operator's own repository and not
WeForge's, as the [README](../../README.md#not-members) records. The city on
Babbie is recreated by steps written for that host. Nothing has said how the
factory reaches someone who adopts WeForge.

The operator decided it on 2026-11-09, in the strategy session `on-ramp`, on
how WeForge is delivered to someone who adopts it. It is recorded here because
it binds every member the factory is built from and the repository that builds
it.

The factory's workers run unattended with their permission prompts off, as
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
makes them autonomous, and a worker holds whatever its account holds. On a
person's own account that is the person's keys, tokens and files.

One definition consumed by WeForge's machines and by adopters cannot drift. Two
would: an adopter would run a factory that none of WeForge's machines runs.

The session declined installing into the adopter's own account, by pinned
downloads into `~/.local`, as the first build. It is the lightest and the
quickest, but the agents would hold everything the person has, and it would be
a second packaging path beside the definition. It stays possible later for an
adopter who knowingly accepts that risk.

## Decision

WeForge's factory is installed as a self-contained environment with its own
keys: a guest on the adopter's machine, or the same environment on a server. It
is never installed into the adopter's own account by default.

The environment is built from one definition that WeForge maintains, and
WeForge's own machines consume the same definition.

The adopter's project is cloned into the box, so the box is private by
construction. Use is private until the adopter publishes. Removing WeForge is
deleting the box.

For an agent as adopter, the machine it runs on is already a box of its own,
and the same definition is applied to it in place.

## Consequences

What builds Babbie's factory moves from pentaxis93-nix-config to a home
WeForge owns, chosen by the change that moves it. Babbie becomes that
definition plus the operator's own additions.

The city's recreation steps become interim. They stand until the definition
builds the city.

`weforge init`'s registration becomes a step that follows a private start.
Registration remains the act that makes a repository WeForge's, as
[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
decides.

A release of WeForge is a release of the definition's whole pinned set.

The costs taken are more to build, a slower first run, a virtual machine layer
on macOS and Windows, and an adopter who attaches to the box rather than having
the factory beside their editor.
