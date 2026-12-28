# 59. No release of the factory is planned for others to install

Date: 2026-12-27

## Status

Accepted

Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md),
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md),
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
[ADR 0030](0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md),
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md),
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md),
[ADR 0036](0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md),
and
[ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md).

## Context

[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
and
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
planned a factory that others install. On 2026-12-27 the operator decided to
stop planning releases of it, for the reason for which the factory's installer
had gone that day: the city is private.

It is recorded here because it binds the factory's repository, the repository
that declares WeForge's hosts, and the records above.

## Decision

**WeForge plans no release of the factory for others to install.** What stands
only for such a release is taken out, and the history keeps it.

What also serves the operator's city stays, for that reason:

- The factory's repository holds the one definition of what the city runs:
  the flake that pins Gas City, `bd`, Dolt, the harnesses and their tools and
  builds the packs' programs. WeForge's hosts take from it by pin, and the
  city takes the packs' text by pin.
- The city's settings file holds its autonomy, and the program that performs
  each act holds the cautious default. The operator's choices are written
  there, and a city whose file turns nothing on, such as one made to try a
  change, takes none of those acts.
- What a release does for this city goes on: marking a version, moving the
  city's pin and bringing it to Babbie.
- The next milestone of
  [ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md)
  goes on: the GitHub adapter working in this city.

The releases of the `weforge` command, which the seed serves, are not the
factory's and are not changed. Releases and repositories that are already
public stay as they are.

What WeForge is for is not decided here.

## Consequences

The factory's repository builds no environment to be installed and offers no
package or machine module of a factory. The seed publishes no release of the
factory.
