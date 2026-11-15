---
schema: gc.build.plan.v1
workflow:
  id: liaison-agent-3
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
      hash: sha256:6502537da83c80cf08edba1cdaadc57f77621a88c5f704ede7919ad86c2e29d7
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons implementation plan: the record and CONTRIBUTING (liaison-agent, part 3)

## Summary

2 tasks in one chain. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-15-liaison-agent.md` (weforge-method), Part 3.

## Current System

The record is on `main` as Proposed, indexed in the README. `CONTRIBUTING.md`'s loop has the Mayor make a change's epic and phase beads when it writes the handover brief, and its paragraph after the loop has a decision that needs the operator reach them as the Mayor's proposal.

## Proposed Implementation

1. Task 3.1 (R1): the record, `README.md`; commit `Accept the record that the operator's conversation with the factory is the liaison's`.
2. Task 3.2 (R2): `CONTRIBUTING.md`; commit `Say in CONTRIBUTING that the liaison writes a change's handover and carries the Mayor's proposals`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Non-Goals

No change to any other record, to the members list or to CONTRIBUTING's command forms.

## Verification

Task 3.1: `cargo test`. Task 3.2: `cargo test`, and `grep -n "which the Mayor writes" CONTRIBUTING.md` prints nothing. Preflight: `cargo test`, the repository's checks as its `AGENTS.md` names them.
