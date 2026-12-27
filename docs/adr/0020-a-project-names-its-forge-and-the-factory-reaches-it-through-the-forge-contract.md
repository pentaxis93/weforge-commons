# 20. A project names its forge, and the factory reaches it through the forge contract

Date: 2026-11-11

## Status

Accepted

Amended 2026-11-11 by
[ADR 0021](0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md):
the project's committed `.weforge/config.toml` names its forge, and a rig's
configuration does not.

Amended 2026-11-11 by
[ADR 0023](0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md):
the contract has eight verbs, `review` and `reviews` joining the six, and a
review's record names itself as the factory's own, not a second person's
approval.

Amended 2026-11-16 by
[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md):
the contract has ten verbs, `delete-ref` and `branches` joining the eight;
`delete-ref` removes one ref under a lease, and `branches` lists the branches
a caller could remove.

Amended 2026-11-18 by
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md):
the contract has eleven verbs, `create-repository` joining the ten; it
makes a repository in the owner's account on GitHub through the factory's
App.

Amended 2026-12-21 by
[ADR 0046](0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md):
the adapter decides where a factory's work lands. The GitHub adapter builds
to personal repositories on GitHub, public or private, and the Radicle
adapter builds to the WeForge ecosystem alone.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the release's proof from the site is replaced by a city on WeForge's hosting
delivering a change to one of the operator's GitHub repositories as a merged
pull request.

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
the city of that milestone is the operator's own, on Babbie, and the
repository is a private one.

Amended 2026-12-27 by
[ADR 0060](0060-a-project-s-issues-are-worked-through-the-forge-contract.md):
the contract gains five verbs for a project's issues, `issues`, `issue`,
`open-issue`, `take-up-issue`, and `close-issue`, and `propose` names the
issues a proposal resolves.

## Context

Every WeForge repository is a Radicle repository, and the factory delivers its
work as Radicle patches. The WeForge pack already holds the loop's forge
operations behind one contract, the program `weforge-forge`, with six verbs:
`default-branch`, `state`, `propose`, `merge`, `delete` and `push-ref`. Radicle
is its only adapter.

The operator decided it on 2026-11-11, in the strategy session
`release-milestones`, beside
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md).
That session set the first release of the new WeForge: the factory, released
for a person to install and try. It is recorded here because it binds the
pack, every rig's configuration and every member's account of how its work is
delivered.

The release is for people whose work lives on GitHub. A factory that delivers
only to Radicle does not reach them. The operator said: "for the first
version of this, I think it's either GitHub or Radicle, and it should be
configurable."

The release is proven by the operator installing the factory from the site,
on a machine that is not Babbie, against one of their own GitHub
repositories; delivering a change there as a merged pull request; and
uninstalling.

Whether a project uses two forges at once is not decided here. It is the
Hub's first design question and stays open.

## Decision

The factory delivers a project's work to the forge the project names, GitHub
or Radicle, one per project.

Every forge operation of the loop goes through the pack's forge contract, the
program `weforge-forge` and its six verbs. Each forge is an adapter behind
it.

Checks that a forge runs are reported through the contract's `ci` state.

## Consequences

The pack gains a GitHub adapter beside the Radicle one.

A rig's configuration names its forge.

The documents that say delivery is by Radicle patches say it only of the
repositories that name Radicle. Each changes with the GitHub adapter's change,
not before; this repository's `CONTRIBUTING.md` is one of them.

The skills and orders that speak to Radicle directly either go through the
contract or are named as Radicle-only.

No WeForge repository moves forge because of this record.

The cost taken is a second adapter to keep beside the first, each held to the
one contract.
