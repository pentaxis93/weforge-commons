# 24. WeForge's repositories are arranged by offer, and the factory is one repository

Date: 2026-11-13

## Status

Accepted

Amended 2026-11-29 by [ADR 0039](0039-the-city-is-its-operator-s-and-is-named-for-them.md):
the city is its operator's, and its repository takes the name
`pentaxis93-city`.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the factory is not an offer a person installs; Cloud is WeForge's hosting
for Second Wind's clients; and the Hub is the ecosystem's shared home,
joined by invitation. The arrangement of the repositories stands.

Amended 2026-12-22 by
[ADR 0049](0049-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md):
the `weforge` command moves into the factory's repository ahead of the first
run, and the repository's rename is a feature of its own.

Amended 2026-12-24 by
[ADR 0056](0056-the-weforge-command-stays-in-the-hub-s-repository.md),
which supersedes ADR 0049: the `weforge` command stays in the Hub's repository
and does not move. This is the liaison's answer, not a decision the operator
made: the reasons given for the move on 2026-12-05 have ended. The factory's
repository's rename remains a change of its own, and whether it is still wanted
is not decided there.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
there is no Cloud offer, and the Hub admits no one by invitation. The
arrangement of the repositories stands.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release of the factory is planned for others to install, so its repository
holds no definition to install one from and no template a city is made from.
It holds the packs, their programs and the flake that pins what the operator's
city runs.

## Context

WeForge has three offers since 10 November 2026: the factory, which a person
installs; Cloud, a factory WeForge runs for someone; and the Hub, a shared
home for projects. Its repositories were made before that, one decision at a
time, and no longer follow it.

The operator asked on 2026-11-13, in the brainstorm of the feature
`factory-definition`, that the whole set be surveyed and its structure
redesigned: "we have attic repositories, we have the functionality split in
several different ways, and I have the feeling that there's a way to
rationalize this and make it simpler and saner." It is recorded here because
it binds every member and the list in this repository's
[README](../../README.md).

The survey read every member, every retired repository and every other
checkout beside them on Babbie. What it found:

- The factory's parts are in four repositories. weforge-method holds the
  WeForge pack and its programs. pentaxis93-nix-config, the operator's own,
  holds Gas City, `bd`, Dolt, the harnesses and the supervisor. weforge-infra
  pins that configuration into Babbie. The city's repository holds the
  configuration a city runs on, mixed with WeForge's own paths and choices.
- Two repositories carry the name `weforge`. One is a member and holds the
  `weforge` command, the registry, the observatory and the seed's crates,
  which are the Hub's. The other is the city, which the members list does
  not name. Neither is the factory.
- gazette-craft, which Gazette's newsroom writes every day, is in no list.
  weforge-attic, which holds the only copy of the strategy text of July
  2026, and weforge-original-database-archive are in no list either.
- weforge-pages-proof, label-proof-1 and label-proof-2 are proofs whose own
  READMEs say they are removed afterwards. They were not.

Three homes for the factory were weighed:

- *The repository called weforge-method today:* chosen. It holds most of the
  factory already, and the city's work in flight is in it.
- *The repository called `weforge` today,* with weforge-method merged into
  it. The product's name and public ID would be kept, but the city's busiest
  repository would have to move first, ahead of the factory's release.
  Declined.
- *A new repository for the factory's definition alone.* One more
  repository, and every change to the pack would take two moves. Declined.

A Radicle repository's name is a label on an ID that does not change, as
this repository's own renaming from weforge-ecosystem showed, so the name
`weforge` can follow the factory.

## Decision

WeForge's repositories are arranged by offer, with one family for each, and
each thing has one home.

**The factory is one repository:** the one called weforge-method today. It
holds the packs, their programs, the definition from which the factory is
installed, as
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
decides, and the template a city is made from. The `weforge` command joins
it when the command becomes the factory's first run, and the repository
then takes the name `weforge`.

**The Hub's code** is the repository called `weforge` today, with the
registry, the observatory, the seed's crates and the interface contracts,
and weforge-explorer. The first takes the name `weforge-hub` ahead of the
factory's rename, so that the name `weforge` stands free for it.

**Operations** are weforge-infra, which declares WeForge's hosts;
weforge-internal; this repository; and WeForge's own city, whose repository
takes the name `weforge-city` and is a member.

**Clients** are gazette-works, gazette-craft and docket. gazette-craft is a
member.

pentaxis93-nix-config stays the operator's own and holds no part of the
factory. vane joins the members when it becomes a Radicle repository, as
now.

weforge-attic and weforge-original-database-archive are retired
repositories. weforge-pages-proof, label-proof-1 and label-proof-2 are
deleted.

## Consequences

The feature `factory-definition` carries out the factory's part: the
definition and the template are built in the factory's repository,
pentaxis93-nix-config loses the modules that built Babbie's factory, and
weforge-infra stops pinning the factory through it.

The city's repository and the Hub's code take their names with the feature
`github-mirrors`, which mirrors them to GitHub, so that each mirror is made
under its final name and no two repositories share a name on either forge.
The factory's repository takes `weforge` in a later feature, the one that
moves the `weforge` command. The README's tables name each repository as it
stands.

The README's members, retired and deleted lists change with the features
that carry each move out: the city and gazette-craft join the members,
weforge-attic and weforge-original-database-archive join the retired list,
and the three proofs join the deleted list when they are deleted.

A repository's Radicle ID does not change with its name, so a pin, a clone
address or a record that names an ID stays true. A document that names a
repository by its old name is brought level in the feature that renames it.

Whether the Hub's services ever join the factory's repository is not
decided here.

The cost taken is that the name `weforge` moves to another repository ID
for the fourth time, that until its rename the factory's repository carries
a name that describes one of its parts, and that from the Hub's rename to
the factory's the `weforge` command lives in a repository named for the
Hub.
