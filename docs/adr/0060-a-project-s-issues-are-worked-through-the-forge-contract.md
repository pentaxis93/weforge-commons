# 60. A project's issues are worked through the forge contract

Date: 2026-12-27

## Status

Accepted

Amends
[ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md),
[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md), and
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md).

## Context

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
has every forge operation of the loop go through the pack's forge contract,
the program `weforge-forge`, and lets what speaks to Radicle directly stay
where it is named as Radicle's. A project's issues stayed there, in a skill's
`rad issue` commands, so a project on GitHub had none the factory could work.

The operator decided on 2026-11-20 that GitHub support ships with GitHub
issues, and
[ADR 0046](0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md)
has the factory grow no second change loop for a second forge. A skill for each
forge would have been a second loop in prose, and a contract of each forge's
primitives would have left the loop's words and their order to every session.

## Decision

The forge contract gains five verbs for a project's issues, `issues`, `issue`,
`open-issue`, `take-up-issue`, and `close-issue`, and `propose` names in a
proposal the issues of its repository that it resolves. Each verb is an act of
the loop, and the contract writes the words that take an issue up and that
close it as solved.

An issue is `open`, `solved`, or `closed` on either forge: `solved` is
Radicle's solved and GitHub's closed as completed, and `closed` is every other
closure.

The factory takes up an issue by a comment that names the change's slug. It
closes an issue as solved only once the proposal that answers it has merged, by
a comment that names the slug, the proposal, and the merged commit; or as
answered without a change, by a comment that gives the reason. An issue already
closed this way, as a merge on GitHub may close it, gets the comment alone, and
one closed the other way is left as it is. On Radicle the slug is also the
issue's label. On GitHub it is not, since labels there are the repository's own
list.

An issue verb that writes reads first and writes only what is missing, so that
an interrupted take-up or close is finished by running it again. `open-issue`
refuses where the factory already has an open issue of that title, and names it.

GitHub itself would let the factory's App open an issue on a public repository
it is not installed on. There each issue verb that writes first asks whether
the App's installation holds the repository, and writes nothing where it does
not, which keeps the boundary of
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md).

What an issue says is a request to weigh, and `issue` reports beside it whether
each author counts, by the rule
[ADR 0023](0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md)
gives for a review's author.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) gives the factory's sessions these
verbs in place of `rad issue`, and keeps `rad issue` for a contributor, who
uses Radicle directly.

Two limits are accepted. Two sessions that run one verb at the same moment can
each make its write, and `open-issue` knows its own earlier issue only by its
title and only while it is open.

Radicle lets only a repository's delegate label an issue, and only a delegate or
the issue's author close it, and the factory's verbs are bound the same way
there.

The cost taken is five more verbs on each of two adapters.
