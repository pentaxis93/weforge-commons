# 1. Ecosystem decisions live in weforge-ecosystem

Date: 2026-10-27

## Status

Superseded by [ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md) on 2026-10-28.

## Context

WeForge is many repositories: the `weforge` command and the seed's programs,
the infrastructure that declares every machine, WeForge Method, and the agent
services, each in a repository of its own. Each has what a code repository
needs: its own issues, its own decision records, its own patches. Some
decisions bind more than one of them at once, such as how a service reaches
its machine or what every repository must do before a change merges. Those
decisions need the same structures one level up, and the ecosystem has had no
repository to hold them.

weforge ADR 0001 lent it one. It made `docs/adr/` of weforge, the repository
of the `weforge` command, the home of ecosystem decisions. That failed in a
predictable way: weforge is a code repository and needs that directory for
its own decisions, and a reader of weforge met records about the whole
ecosystem mixed with records about one program.

Two earlier repositories were attempts at the same problem. weforge-work held
a Spec Kit roadmap with a two-axis status scheme, and weforge-proposals held
WeForge Enhancement Proposals, written in AsciiDoc and drafted as patches.
Each proved more formal than the planning the operator does, and each
stalled.

The planning that works happens in the operator's outline: every level of
planning in one place, from strategy to execution detail, read and written by
the operator and the agents together. The outline is private and stays so, and
it holds the planning. Git holds each change's execution record, and a session
in a member finds there what its work needs. What the ecosystem needs in Git
beyond that record is narrow: the decision records that bind its repositories,
the list of members, and the conventions by which work spans them. Because that
material supports the same private planning, it needs the same visibility. The
operator's planning of WeForge is intertwined with planning that is nobody
else's business.

What WeForge publishes about its conventions is a different thing. A public
commons serves outside readers and contributors; weforge-commons was the first
attempt at one, and WeForge will need one again. Earlier attempts kept
confusing private planning with a public commons, and the two need separate
homes.

Three ways to obtain the planning repository were considered:

- **A new repository**, holding Markdown decision records in the form weforge
  ADR 0001 chose, the members list and the conventions for work that spans
  repositories, with weforge-work and weforge-proposals retired. It costs one
  repository creation and two retirements, and gains a name that says what it
  is and no inherited machinery. It was first conceived as public; it is
  private for the reason above.
- **weforge-proposals, adapted.** It would keep its Radicle identity, its
  registration and its connection to WeForge Method. Everything else would go:
  the AsciiDoc proposal form, the drafts-as-patches lifecycle, the asciidoctor
  check and the name. That saves one creation and a link checker at the price
  of a history and a name that mislead.
- **weforge-work, adapted.** Its Spec Kit machinery, two-axis status scheme
  and a roadmap ledger from September 2026 that predates the current
  direction are too formal, which is the judgment that already stalled it.

Michael Nygard's Architecture Decision Records (2011) are the established
open-source form for such records, and both weforge ADR 0001 and WeForge
Method already use it: a title, status, context, decision and consequences,
with the date that adr-tools adds, and rejected alternatives in the context
where a reader tempted to reopen the decision will look.

## Decision

The ecosystem's planning repository is a new one, weforge-ecosystem.

Decisions that bind more than one WeForge repository are recorded as ADRs in
`docs/adr/` of this repository, in Nygard's form, as Markdown files named
`NNNN-kebab-title.md`, numbered in sequence and never reused; a superseded
record stays, marked superseded, with a link to the record that replaces it.

The repository is private, because the operator's planning of WeForge is
intertwined with planning that is nobody else's business.

Each repository keeps its own ADR series for decisions contained in it, and
WeForge Method's series continues for decisions about the Method.

A convention WeForge publishes goes to a public commons, separate from this
repository, when there is one.

This record supersedes weforge ADR 0001 (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`,
`docs/adr/0001-record-ecosystem-decisions.md`).

## Consequences

A member repository that makes a choice touching an ecosystem decision cites
the record here, and a design that departs from one proposes a new record
here first. Every member's `AGENTS.md` carries the same sentence pointing its
sessions here:

> Decisions that bind more than one WeForge repository are recorded in
> weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private
> repository; a change that touches such a decision cites the record there or
> proposes one.

A public member therefore points at a repository its outside contributors
cannot read, and the pointer cannot be how a rule reaches them. An ADR whose
decision binds outside contributors, such as a check every change passes or a
form a patch takes, names in its Consequences the public documents that must
state the rule, such as a member's `CONTRIBUTING.md`, and updating them is a
part of the change that accepts the ADR.

weforge ADR 0001 is marked superseded in place, with a note that the record
replacing it is in a private repository. weforge's `docs/adr/` continues as
weforge's own series.

The [README](../../README.md) indexes the records here in a table that lists
every record, newest first, with its status.
