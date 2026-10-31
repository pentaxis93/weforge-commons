# 7. WeForge's work is planned in its issues

Date: 2026-10-29

## Status

Superseded by [ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) on 2026-10-31.

Amended 2026-10-29 by [ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md): the short name is the change's slug, which ADR 0008 defines and extends.

## Context

ADRs 0001 and 0006 placed WeForge's planning in the operator's own planning
record, outside WeForge, and this repository's public documents described how
it worked. ADR 0005 defined sessions started here by that record. The record
orders one contributor's work; it is not the project's plan.

The operator requires that nothing public point at their private life or
their private tools. WeForge is an open source project, and its work belongs
in its issues, where anyone can read it, take it up or propose work of their
own. How a contributor orders their own work is their own affair.

The repository's ADRs follow Nygard's form. Andrew Harmel-Law, in
*Facilitating Software Architecture*, "The ADR Lifecycle"
(`facilitatingsoftwarearchitecture.epub`, sha256 `17614a48…`,
`OEBPS/ch06.html#ch06_the_adr_lifecycle_1728364283186533`), describes ADRs as
immutable: a later decision supersedes an earlier one and links back to it.
ADR 0006 cites this principle. Removing references to the operator's own
planning requires a limited departure from it while preserving the decisions
and their reasoning.

## Decision

WeForge's work is planned in its issues, as
[CONTRIBUTING.md](../../CONTRIBUTING.md) describes. Each member's issues hold
its work, and weforge-commons' issues hold work that spans members or concerns
the ecosystem itself. Anyone may pick up an issue, open one or send a patch,
in whatever order they choose. Git holds each change's record: its issues,
spec, plan, patches and evidence.

A change's brief is its home issue's body. Before a brainstorm, the issue
states the problem or request and what would complete it, so a fresh session
can brainstorm from it alone. When the brainstorm ends, the session records
the home, the parts in each repository and their order, the completion
condition, and the spec's path on its branch in the home. It updates the
existing home issue or opens one when the brainstorm began from a direct
request. Until the spec becomes public with the change's patch, the brief
stands on its own.

A change has a short name, two or three words in kebab case chosen when its
issue is opened or, at the latest, in the brainstorm. The name is its branch
name, the stem of its spec's and plan's filenames after the date, and a label
on its home issue, so that the same name identifies the change in Git and
Radicle. ADR 0008 names it the slug and says where else it appears.

WeForge's public documents describe the work in its issues and leave each
contributor's own planning to them.

ADR 0005's decisions stand: a change is designed from weforge-commons, and
the brainstorm ends at the approved spec, with planning and execution
starting in a fresh session in the home on the spec's branch. ADR 0006's
decision that ecosystem decisions are public, in weforge-commons, also
stands. This record replaces their statements about the operator's planning.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) holds the conventions a contributor
needs, including planning in issues, the home issue's brief and the short
name. This repository's [AGENTS.md](../../AGENTS.md) describes sessions that
brainstorm a change from a request or its issue, and sessions that work a
change whose home is this repository. The brainstorm records its brief in
the home issue and ends at the approved spec.

[ADR 0001](0001-ecosystem-decisions-live-in-weforge-ecosystem.md),
[ADR 0003](0003-one-home-repository-per-change.md),
[ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md) and
[ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md) are
amended in place. Immutability protects the record of a decision; the
sentences being replaced described where the operator kept their own notes,
which was never a decision of this repository's. Each amended record carries
a dated note naming this ADR. The records and their reasoning stay, and
ADR 0001 remains superseded.

Earlier specs, plans and evidence here, and the descriptions of this
repository's issues and patches, lose their references to the operator's
planning record and stay as records. The same removal is made in
pentaxis93-nix-config and weforge-docket under sub-issues of the home issue.
The operator's own records take over what the public documents drop. Earlier
revisions remain in Git and Radicle history.
