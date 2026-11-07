---
schema: gc.build.plan.v1
workflow:
  id: mayor-channel-commons-1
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
      hash: sha256:f8edd845b2ea61dd268ca9eb9adb1b8fed0933a357d581e2eeeaa0ba18240065
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-commons implementation plan: the record (mayor-channel, part 5)

## Summary

Two tasks in order: ADR 0016 with its index row; the sentence in CONTRIBUTING. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md` (weforge-method), Part 5.

## Current System

The records run 0001 to 0015 in `docs/adr/`, 0015 being the sessions' posture; `README.md`'s Decisions table lists them newest first with their status; `checks/` (`cargo test` at the root) requires `NNNN-kebab-title.md`, numbering without a gap, a `Date:` before `## Status`, the four sections in order and the table in step; `checks/tests/planning.rs` pins phrases of CONTRIBUTING's planning section, and the links test walks every relative link.

## Proposed Implementation

1. Task 5.1 (R1, R2): the ADR and the row; commit `Record that a decision needing the operator passes by lazy consensus`.
2. Task 5.2 (R3): the sentence; commit `Point CONTRIBUTING at the lazy-consensus record`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |

## Non-Goals

No other change to CONTRIBUTING, AGENTS.md or any record.

## Verification

`cargo test` at the root after each task; it is the preflight's check.
