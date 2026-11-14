---
schema: gc.build.plan.v1
workflow:
  id: city-capacity-6
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: plan
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:97566650e4b08fb17d0b9bf24daf32f075cdf13e89015db395e9ed753cb830ef
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons implementation plan: the record and CONTRIBUTING (city-capacity, part 6)

## Summary

Two tasks in one chain: the record accepted and ADR 0013 amended; CONTRIBUTING rewritten to it. Each task's bead carries its section of weforge-method's `docs/superpowers/plans/2026-11-12-city-capacity.md`, Part 6, which stands by itself.

## Current System

`docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md` is Proposed, with a README index row. `docs/adr/0013-weforge-s-work-runs-on-its-beads.md` writes the operator's capacity as focus slots. `CONTRIBUTING.md`'s "Priority is capacity" holds the slot table and the paragraph on moving a change's beads together when it enters a slot; its loop's moment 2 makes the change's epic at the brainstorm; moment 6 and "One home per change" recommend "the change that should take the slot next". The repository's check is `cargo test`.

## Proposed Implementation

1. Task 6.1 (R1): the record, `docs/adr/0013-weforge-s-work-runs-on-its-beads.md`, `README.md`; commit `Accept the record that a city's capacity is its subscriptions' burn, and amend the record of the beads loop`.
2. Task 6.2 (R2): `CONTRIBUTING.md`; commit `Say in CONTRIBUTING that priority orders the queue and a change opens at its brief`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Non-Goals

No other record, no member's documents, nothing of the WeForge pack.

## Verification

Task 6.1: `cargo test`. Task 6.2: `cargo test`, and `grep -n -i slot CONTRIBUTING.md` prints nothing.
