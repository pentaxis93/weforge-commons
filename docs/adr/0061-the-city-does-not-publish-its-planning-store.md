# 61. The city does not publish its planning store

Date: 2026-12-28

## Status

Accepted

Amends
[ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md),
[ADR 0013](0013-weforge-s-work-runs-on-its-beads.md),
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md),
and
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md).

## Context

[ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) made WeForge's Beads
store public on 2026-10-31, because it was the planning of an open-source
distribution. WeForge is now the operator's private city, as
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md)
decides, so nobody is left to publish it for. On 2026-12-28 the operator
decided that the city stops publishing it.

## Decision

**The city does not publish its planning store: neither its beads nor their
comments.**

The code, the sites, the documents, these decision records, and the Gazette stay
public.

The rules on what a bead, a comment, or a mail may say stand. A store may be
published again one day, and its whole history would go with it.

The private copies stay, on the city's host and in its nightly backup.

## Consequences

The city's scope is taken out of the publishing setting of
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md),
and the store's ref, `refs/dolt/data`, leaves the city's node and the seed, both
for the city's repository and for this one, which carried the store's history up
to 2026-11-02. The setting itself and its default stand, so publishing again is
a choice its owner makes there.

The copy off the city's host is the nightly backup's, and may be up to a day
old.

Stopping does not recall what was published. Other nodes replicated the city's
repository while it carried the store, and what one of them or a clone still
holds is beyond the city's reach. The JSONL export of the store's history up to
2026-11-02 also stays in this repository's history, which is not rewritten;
[CONTRIBUTING.md](../../CONTRIBUTING.md) says how to read it.
