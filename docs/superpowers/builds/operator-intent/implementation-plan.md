---
schema: gc.build.plan.v1
workflow:
  id: operator-intent-2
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
      hash: sha256:a2ad8d33043b32aba055b3cf888f983e8f1985e435338dcbdad9226633770daf
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons implementation plan: the record re-poured and retitled (operator-intent, part 2)

## Summary

1 task. Its bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-16-operator-intent.md` (weforge-method), Part 2.

## Current System

ADR 0028 is Accepted, indexed in the README's Decisions table, and linked from CONTRIBUTING's paragraph after the loop. Its title says that the Mayor's word reaches the operator through the liaison; its decision says that the liaison carries the operator's word, that the operator's words are on the bead before the mail, and that the operator's answer is written in their words. ADRs 0007 and 0013 carry dated lines of amendment and correction in their Status. The checks under `checks/` hold each record's name, first line, sections, date and status, the README's table, and every relative link.

## Proposed Implementation

1. Task 2.1 (R1, R2): the record renamed and re-poured, `README.md`, `CONTRIBUTING.md`; commit `Re-pour and retitle ADR 0028: the operator's intent and decisions cross through the liaison, and the Mayor's proposals reach the operator through it`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Non-Goals

No new record; no change to ADRs 0013 and 0027 or any other record, to the members list, or to any passage of CONTRIBUTING but the link.

## Verification

Task 2.1: `cargo test`, and `git grep -n "mayor-s-word-reaches"` prints only lines under `docs/superpowers/`. Preflight: `cargo test`, the repository's checks as its `AGENTS.md` names them.
