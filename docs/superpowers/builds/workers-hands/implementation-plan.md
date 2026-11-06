---
schema: gc.build.plan.v1
workflow:
  id: workers-hands-commons-1
  formula: build-from-convoy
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
      hash: sha256:ffea2aa4292db1d0b62897575d06ace56fd546ff724b96153061b4f5633f06bd
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-commons implementation plan: the record (workers-hands, part 1)

## Summary

Two tasks: the ADR with its index row, then the Sessions section. Each task's bead carries its complete brief from the change's plan (weforge-infra, `docs/superpowers/plans/2026-11-06-workers-hands.md`, Part 1).

## Current System

`docs/adr/` holds 0001 to 0014 in Nygard's form; `README.md`'s Decisions table lists them newest first with the status word of each record's `## Status`; `checks/` (the workspace's one crate; `cargo test` at the root) requires the numbering without a gap, a dated record with the four sections in order, and the table's agreement with the records. `AGENTS.md`'s `## Sessions` section, its last, says sessions start with `gc session new claude`.

## Proposed Implementation

1. Task 1.1 (R1, R2): write the record and add the row; `cargo test`; commit `Record that WeForge's sessions are autonomous and the Mayor is their executive`.
2. Task 1.2 (R3): rewrite the Sessions section; `cargo test`; commit `Name the hand session as the way a person's session starts`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |

## Non-Goals

No change to `CONTRIBUTING.md`, to the members list, to any other record or to the checks.

## Verification

`cargo test` passes from the repository root after each task; publish's preflight runs it on the assembled tree.
