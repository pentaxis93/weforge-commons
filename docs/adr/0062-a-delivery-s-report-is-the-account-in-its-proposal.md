# 62. A delivery's report is the account in its proposal

Date: 2026-12-30

## Status

Accepted

Amends
[ADR 0003](0003-one-home-repository-per-change.md),
[ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md),
[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md),
[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md),
and
[ADR 0055](0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md):
no report file is committed, those already committed go, save what is still
read, and a change's epic is closed on its merged proposals.

## Context

[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
has each build commit its final report as the change's evidence, and
[ADR 0055](0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md)
keeps it. Hardly anyone opens those reports, and they are among the largest
things the repositories hold. What a reader needs of a delivery is short, and
its readers, the reviewer, whoever merges, and whoever later asks why a commit
stands, all have the proposal.

On 2026-12-24 the liaison decided, open to the operator's correction, that the
account in the proposal is that report, on the condition that a check keeping
store IDs and private matter out of a proposal's text comes first. Its reason:
less is better, where what is cut protects nothing that something else does not
already protect.

## Decision

**A delivery's report is the account in its proposal: the result, how it was
checked and by whom, what may still go wrong, and how to go back. No report file
is committed.** The factory refuses to send the forge a proposal or a review
whose text names a store ID.

Reports already committed go, each repository's by its own patch. A report
that a guide, a compliance record, a test, or a program still reads stays, or
the text that refers to it names a commit that holds it.

A change's epic is closed on its merged proposals.

## Consequences

A fact a delivery would have written only in its report is written in its
proposal or nowhere. A proposal is public wherever its repository is and cannot
be taken back once sent, so its writer puts nothing private in it; the factory's
check knows store IDs and no other private matter.
