---
schema: gc.build.requirements.v1
workflow:
  id: city-capacity-6
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-commons requirements: the record and CONTRIBUTING (city-capacity, part 6)

## Problem Statement

The change `city-capacity`, homed in weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), ends the count of focus slots: a city's capacity is its subscriptions' burn and what its host can build at once, which the city's Mayor reads and steers, and priority orders the queue and no longer counts. The record of that decision, `docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md`, is on `main` as Proposed. `CONTRIBUTING.md` still says "Priority is capacity", with a priority table of focus slots, and speaks of the slot a change takes. This part accepts the record, amends ADR 0013, and rewrites CONTRIBUTING to it. The spec is weforge-method's `docs/superpowers/specs/2026-11-12-city-capacity-design.md`; the plan is weforge-method's `docs/superpowers/plans/2026-11-12-city-capacity.md`, Part 6, whose two task sections stand by themselves.

## W6H

Who: the city's Superpowers implementer per task. What: the record, ADR 0013, `README.md`'s index row and `CONTRIBUTING.md`. Why: so that no document says a city has a count of slots, and every repository planned in the store reads priority as the queue's order. Where: this repository's records and CONTRIBUTING. When: after weforge-method's fragment has merged. How: as the two tasks say, in one chain.

## User Stories

As a session in any WeForge repository, I read in CONTRIBUTING that priority orders the queue, and that a change's epic is made when its handover brief is written.

## Technical Stories

As the record's reader, I find it Accepted, and ADR 0013 names its amendment.

## Behavior Requirements

- R1: The record that a city's capacity is its subscriptions' burn and priority orders the queue is Accepted, at the next free number, its README row Accepted, and ADR 0013 carries the line naming its amendment.
- R2: CONTRIBUTING's "Priority is capacity" becomes "Priority orders the queue" with the record's table, its loop names the handover brief as the moment a change's epic and phase beads are made, and no sentence of it speaks of a slot.

## Example Mapping

Given the record, then its Status is Accepted and ADR 0013's Status section names it. Given `CONTRIBUTING.md`, then `grep -i slot` prints nothing, the table has P0 to P4 with "On the route to the next milestone" at P1, and moment 2 names the handover brief.

## Acceptance Criteria

R1 and R2 hold; `cargo test` passes.

## Out Of Scope

The WeForge pack's meter, card, route tool and fragment (weforge-method); the city's table; any other record.

## Open Questions

None.
