# 25. The definition carries the packs and is installed in an account, and a city holds only its owner's choices

Date: 2026-11-13

## Status

Accepted

Amended 2026-12-12 by [ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md):
An upgrade verifies the release's signed statement.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the definition is installed in a city's account on WeForge's hosting, one
city to a machine, and not by a person on their own machine. Once a hosted
city works, the operator's factory is installed the same way, not by a path
of its own.

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
the operator's city is on WeForge's hosting already, on Babbie, and waits
for no other hosted city.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
the definition is installed for the operator's one city, on Babbie, and
for no one else's.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
the definition is not installed as a profile: it has no installable release,
upgrade command or release signature, and no city takes the packs by a path
into it. It stays the one flake that pins what the city runs, and the
city takes the packs by pin.

## Context

[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
has the factory built from one definition that WeForge maintains and its own
machines consume, and has a release of WeForge be a release of the
definition's whole pinned set.
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
gives the definition two forms from its first design, an account and a
machine. Neither says what the pinned set contains, how a city relates to
it, or which form WeForge's own machine takes.

The operator decided each on 2026-11-13 and 2026-11-16, in the two
brainstorms of the feature `factory-definition`. The spec is this
repository's `docs/superpowers/specs/2026-11-13-factory-definition-design.md`.
It is recorded here because it binds the factory's repository, the city, the
repository that declares WeForge's hosts and every city an adopter makes.

Until now a merge to the WeForge pack reached Babbie by two roads. Its
programs came through the operator's Nix configuration and a deploy that
restarts Babbie, from a workstation, on a proposal with a deadline. Its text
came through a pin in the city's `packs.lock`. The two could disagree, and
an order was being built to keep them level. The operator, of the restarts:
"that has been a major pain point since we've moved over to Metal 1, and
it's getting worse."

Gas City reads a pack imported from a plain path at every load, with no
lock entry and no copy, and resolves a relative path against the city. A
city may include files that carry agents, sessions, rigs, agent patches and
providers, which are added to its own; an included `[orders]` table
replaces the city's whole, and imports cannot be included. This was read in
Gas City's source at v1.5.1.

For each decision the other course was weighed and declined:

- *The pack stays a pinned import beside the definition.* Its text would
  move without an install, but two things could disagree and an adopter's
  install would be two fetches.
- *The template is copied once and is the adopter's from then on.* Every
  city, WeForge's among them, would keep the defaults of the day it was
  made.
- *Everyone follows releases,* or *everyone follows the head.* The first
  makes a release of every merge or has WeForge's city wait for its own
  fixes; the second gives adopters every experiment the day it is made.
- *An order of the WeForge pack upgrades the factory wherever a file names a
  branch to follow,* or *the factory looks for a release and tells its
  owner.* The first puts automatic upgrade in every adopter's factory, one
  line away from following an unreleased branch; the second has every
  adopter's machine call out on a schedule.
- *A fresh city needs Claude,* or *needs both subscriptions.* The operator
  chose either alone.

## Decision

The definition is one Nix flake in the factory's repository. Its pinned set
is the whole factory: Gas City, `bd`, Dolt, the harnesses, the tools they
call, both forges' tools, the packs and the packs' programs. A city imports
the packs from the installed definition by path. There is one lock, the
flake's.

The definition holds what a city needs to run and nothing a person would
have chosen for themselves. A person's account, keys, shell and logins are
never in it, and it writes nothing into a person's own harness
configuration. Everything an install places outside the Nix store is listed
in the definition, and an uninstall removes that list.

A city is made from the definition's template and holds only its owner's
choices. What WeForge decides for every city arrives by reference from the
installed definition and moves with an upgrade. The template names no path,
no secret, no forge and no provider, and a fresh city runs on either
subscription alone, with every optional integration off.

The definition is installed in an account as a Nix profile of its own. An
upgrade is one switch of that profile, for every city the account holds,
checked first in a scratch copy of each and made only when no build is in
flight in any. It changes no file in a city, and the previous generation
stays in the profile, so that it is undone by switching back.

A released factory upgrades at its owner's command and at no other time.
The definition ships the command, and no order, timer or check that runs it
or looks for a newer version. An upgrade to a release verifies the
signature of the release's tag before it switches.

WeForge's own city takes the definition in the account's form and follows
the head of the factory's `main`. An adopter takes a release when they
choose. A release is a tag on a revision that WeForge's own city has run;
the newest release is the supported one, and any older one upgrades to it.

## Consequences

[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)'s
consequences are carried out: what builds Babbie's factory leaves
pentaxis93-nix-config for the factory's repository, and the city's
recreation steps are replaced by the making of a city from the template.
Neither record's decision changes.

The city's `packs.lock` goes, and with it the order that kept the city's
pin level, its rewriting of the pin and its commit to the city's `main`.
Its check in a scratch copy, its route audit and its waiting task remain, in
the command that upgrades the factory.

A pack's text can no longer reach a city without an install. A change to
one sentence of a prompt is a new revision of the whole factory.

Gas City's import cache no longer keeps a pinned pack for a build that
started under it, so a switch waits for a moment when no build is in
flight, and a city that is never idle is given one by its Mayor holding
the next sling.

The pack's optional integrations are configured in a file of the city's
own, since the city's `[orders]` table belongs to the definition. The same
file holds the autonomy settings a city's owner turns on
([ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)).

The pack's README and its delivery document say how the factory reaches a
machine, and the city's README says how a city is made. Each changes with
the feature that builds the definition.

The path from one release to the next is one WeForge never walks itself, so
it is tested by machine when a release is cut.

The claim that a fresh city runs on Codex alone is made in public only once
a feature has been delivered that way.

The signature check of a release needs the release's key, so it is built
with the first release, and no release is cut without it.

The cost taken is a reliance on Gas City's import by path, which its own
guides use for local development, for every city; it is proven in a scratch
city before anything depends on it.
