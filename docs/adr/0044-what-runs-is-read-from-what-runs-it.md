# 44. What runs is read from what runs it

Date: 2026-12-22

## Status

Accepted

## Context

A merge and its running are two facts. Where the second was written down by
hand, in a status diary, a bead, or a mail, it went stale, and sessions acted
on lines that no longer held. A README said for weeks that a guest had not been
deployed which had been. A merged fix that did not run yet was found again as a
fault.

A revision written on a machine by whoever deploys would be a third fact beside
the two. A failed write, a rollback, or an activation by another hand leaves it
wrong.

## Decision

What is activated on a WeForge machine, guest, or factory carries the full
commit it was made from, as part of what is activated, so that an activation or
a rollback brings it along and nobody writes it.

Whoever wants to know what runs reads, there, the revision that asks for it,
and compares that with canonical `main`. The reading says which revision asks
for what runs. It does not say when that was activated, or that an activation
is over.

No current document, prompt, or instruction states what is deployed. A dated
record of a delivery, in an evidence file, a plan, or a bead, is history and
may. Where a place cannot be read yet, what proves a delivery is its record,
and a document may go on saying what runs there until it can be read.

## Consequences

- A deploy is done when its own outcome is recorded and the reading shows its
  commit, or one that contains it. Where the reading cannot answer, the check by
  hand that the project's delivery document gives is the second thing.
- A new kind of machine or service carries its revision before it is relied
  on. A service that follows its trunk by itself
  ([ADR 0002](0002-a-service-follows-its-trunk-when-four-tests-hold.md)) is told
  of by its own health check until it does.
- NixOS has a field of its own for this, `system.configurationRevision`. It is
  not used on WeForge's hosts, because its value enters the system itself: every
  commit would make a new system, even one that only edits a document. The
  revision lies beside the system in the profile that is activated.
- A document that states what is deployed is changed when it is found: a rule
  it holds goes to the guide it belongs to, an act still owed goes to the
  planning store, and what was done is left to its record.
