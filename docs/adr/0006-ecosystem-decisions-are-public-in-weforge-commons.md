# 6. Ecosystem decisions are public, in weforge-commons

Date: 2026-10-28

## Status

Accepted

Amended 2026-10-29 by [ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md): a contributor's own planning is outside WeForge.

Amended 2026-10-31 by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): the sub-issue rule it says CONTRIBUTING.md states publicly retired with ADR 0004.

Amended 2026-12-23 by [ADR 0055](0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md): the home holds the spec and the plan while the change is open, and the evidence stays.

Amended 2026-12-30 by
[ADR 0062](0062-a-delivery-s-report-is-the-account-in-its-proposal.md):
a delivery's report is the account in its proposal, so the home holds no
evidence file.

## Context

[ADR 0001](0001-ecosystem-decisions-live-in-weforge-ecosystem.md) made this
repository, then weforge-ecosystem, the home of the decisions that bind more
than one WeForge repository, and made it private. Its reason was that the
operator's planning of WeForge is intertwined with planning that is nobody
else's business. It saw what that meant for a public member, whose pointer
names a repository outside contributors cannot read, and answered it for rules
an outsider must obey: the public documents of a member were to restate them.

On 2026-10-28 the Gazette's front page reported the result. Four public WeForge
projects, weforge, weforge-explorer, docket and gazette-works, direct their
coding agents to a private repository for the decisions that bind them;
neither a contribution guide nor the agents' instructions explains a public
route to amend that record or to request access to it, and the public copy of
the auto-update rule names its private copy as authoritative. The report is
accurate. ADR 0001's answer was also only half built: two of the four public
members have no `CONTRIBUTING.md`, and one of the public documents
[ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md) names, the Method's
`weforge:radicle` skill, lives in weforge-method, which is private.

The reason for the privacy no longer holds. How any contributor orders their
own work is their own and outside WeForge. What this repository holds is what
the members share: the decision records, the list of members, the description
of how WeForge plans, and the specs, plans and evidence of changes whose
subject is the ecosystem. An audit on 2026-10-28, before this change, of every
tracked file and of `main`'s history found no credential, address, hostname or
infrastructure detail. The one private fact is the Radicle ID of
weforge-internal in the members list, which is an identifier and opens
nothing, and it stays. Everything else a repository's storage holds publishes
with it too, every issue, patch and review, so the audit is repeated over all
of it immediately before the repository is made public, and a closed issue
that quoted private planning was deleted first.

Published work on architecture decisions supports opening the record; what the
reference library gave is kept privately in
`pentaxis93-library: citations/weforge-commons/0006-ecosystem-decisions-are-public-in-weforge-commons.md`.
Transparency around decisions is what lets anyone influence the many small
decisions by which a system drifts, and trust is built by watching decision
power exercised in the open; ADRs are immutable, superseded rather than
rewritten, and together tell the system's story, missteps included (library
record, 1). Architecture information should be findable where a reader would
look, from one authoritative source that copies link to and contribute to
(library record, 2). weforge's public copy of ADR 0002 links to a source nobody
outside can read, which is the defect the Gazette found. A public record needs
a route: its owners stay the owners, anyone else proposes a change for them to
accept, and the owners take on the cost of gatekeeping, which suits a record
whose form has settled (library record, 3). These passages support the choice;
the operator's reason is that the privacy had no purpose left.

Two decisions were taken, each from three alternatives.

Where the public record lives:

- **Make this repository public.** The record, its reasoning and the route to
  propose a change become readable in one step, under the ID every member
  already cites. It costs an identity revision, this record, and a change of
  wording in every pointer. This was chosen.
- **Keep this repository private and publish the decisions in a public
  commons.** The planning home stays private, but every record has two copies,
  which is the confusion of a public copy naming a private one as
  authoritative, and the route to propose a change still ends in a private
  repository.
- **Keep this repository private and finish ADR 0001's mitigation**, a
  `CONTRIBUTING.md` in every public member stating each binding rule and a
  route to propose a change. It is the smallest change, and the critique stands
  as written.

Which repository becomes WeForge Commons:

- **This one, renamed weforge-commons and made public.** It keeps the ID that
  the members' `AGENTS.md`, weforge's two Status notes, the Method's ADR 0014,
  the sub-issue convention and the live home issues already cite. The old
  weforge-commons, a dormant first attempt at a public commons from September
  2026, retires as weforge-commons-attic by the precedent of
  weforge-work-attic. This was chosen.
- **The old weforge-commons, emptied and refilled.** It keeps that
  repository's ID, but inherits a history and a name that mislead, the reason
  ADR 0001 declined to adapt weforge-proposals, and every citation of the
  current ID would change.
- **Both names kept**, this repository public as weforge-ecosystem and the old
  Commons dormant. It is the cheapest, and leaves two public repositories
  claiming to be what WeForge shares.

## Decision

This record supersedes ADR 0001 in two of its parts, the repository's name and
its privacy. The rest of ADR 0001 stands: decisions are recorded in Nygard's
form in `docs/adr/` here, each repository keeps its own series, and WeForge
Method's series continues. ADR 0001 sent a convention WeForge publishes for
outside use to a public commons separate from this repository; this repository
is now a public commons, and whether such a convention lives here or in a home
of its own is decided when one exists.

The ecosystem's planning repository is public and is named weforge-commons,
WeForge Commons. It holds what the members share and anyone may read: the
decision records that bind more than one repository, the list of members, the
description of how WeForge plans, and the spec, plan and evidence of each
change whose home it is.

The private work of running WeForge stays in weforge-internal, and a
contributor's own planning stays theirs. The Commons is where a thing goes
once it is everyone's.

A decision is proposed by the ordinary route: an issue here, or a patch that
adds a record. Anyone may open either; the delegates accept.

Every member's `AGENTS.md` carries the sentence:

> Decisions that bind more than one WeForge repository are recorded in
> weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository;
> a change that touches such a decision cites the record there or proposes
> one.

A member's public documents state the rules its own contributors follow,
because a contributor reads the member, and link the record here. The record
is the source; the member's document is where the reader looks. The sub-issue
rule of ADR 0004 is stated publicly in [CONTRIBUTING.md](../../CONTRIBUTING.md), in
"Home issues and sub-issues".

A reference to the record gives its reader a way to reach it: the Radicle ID,
and in a document a contributor reads, the clone command
`rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` and the Explorer page
<https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY>,
because a bare ID resolves only for someone who already knows WeForge's seed.

This repository is a change's home when the change's subject is what the
members share: a convention every member adopts, a release that sequences
them, a migration across them, as
[ADR 0003](0003-one-home-repository-per-change.md) says. A change whose
substance is private infrastructure or the private work of running WeForge has
its home in weforge-infra or weforge-internal, even when it touches more than
one repository, and its spec, plan and evidence stay there. A spec staged on a
branch here while its home does not exist yet, as
[ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md) allows, is for
a public home.

## Consequences

The repository's identity is revised to the name weforge-commons and public
visibility, registered with WeForge's seed, and seeded by the delegates' nodes.
Its README, `AGENTS.md` and `CONTRIBUTING.md` describe it as WeForge Commons,
public, with the route to propose a decision.

The old weforge-commons is renamed weforge-commons-attic, the attic's README
and `AGENTS.md` say it is retired and point here, its open patches are
archived, and its one open issue is refiled in weforge-method.

The pointer sentence above replaces the old one in the `AGENTS.md` of weforge,
weforge-method, docket, weforge-explorer, gazette-works, weforge-infra and
weforge-internal, and in the Method's `loader/README.md` and
`methodologies/superpowers/README.md`, which give it to a member when it
connects. weforge's ADR 0001 and ADR 0002 Status notes name weforge-commons as
a public repository. The four public members with a contributor's document,
weforge and weforge-explorer in their `CONTRIBUTING.md` and docket and
gazette-works in their `README.md`, say where the shared decisions are
recorded, how to reach them and that anyone may propose one. The retirement
notices of weforge-proposals and weforge-work-attic name weforge-commons,
public.

ADRs 0001 to 0005 and the Method's ADR 0014 keep the name weforge-ecosystem
and the word private as the history they are. The name in their titles and
text, ADR 0005's title included, now refers to weforge-commons.
