---
schema: gc.build.requirements.v1
workflow:
  id: liaison-agent-3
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

# weforge-commons requirements: the record and CONTRIBUTING (liaison-agent, part 3)

## Problem Statement

The change `liaison-agent`, homed in weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), gives every WeForge city a standing session, the liaison, that the operator talks with, which carries their word to the Mayor, writes a change's handover, and takes the Mayor's proposals first where it runs. The record of what binds every member, `docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-word-reaches-the-operator-through-it.md`, is on `main` as Proposed. `CONTRIBUTING.md`'s loop still has the Mayor write every handover brief. This part accepts the record and re-pours CONTRIBUTING where the loop says who writes the handover and how a decision reaches the operator. The spec is weforge-method's `docs/superpowers/specs/2026-11-15-liaison-agent-design.md`; the plan is weforge-method's `docs/superpowers/plans/2026-11-15-liaison-agent.md`, Part 3, whose two task sections stand by themselves.

## W6H

Who: the city's Superpowers implementer per task. What: the record, `README.md`'s index row and `CONTRIBUTING.md`. Why: so that every member reads who writes a change's handover and through whom the Mayor's word reaches the operator. Where: this repository's records and CONTRIBUTING. When: beside weforge-method's parts 1 and 2. How: as the two tasks say, in one chain.

## User Stories

As a session in any WeForge repository, I read in CONTRIBUTING that a change's handover brief is written by the session that had the conversation, the liaison or the Mayor, and that the Mayor opens the change from the liaison's mail.

## Technical Stories

As the record's reader, I find it Accepted, and ADRs 0015, 0016 and 0018 unchanged.

## Behavior Requirements

- R1: The record that the operator's conversation with the factory is the liaison's, and that the Mayor's word reaches the operator through it, is Accepted, and its README row says so.
- R2: CONTRIBUTING's loop says that a change's handover brief is written by the session that had the conversation, the liaison or the Mayor, that the liaison's mail carries the brief from which the Mayor opens the change, and that a decision that needs the operator reaches them as the Mayor's proposal through the liaison where one runs.

## Example Mapping

Given the record, then its Status is Accepted and its README row says Accepted. Given `CONTRIBUTING.md`, then moment 2 names the liaison as the writer of a handover brief and `grep -n "which the Mayor writes" CONTRIBUTING.md` prints nothing.

## Acceptance Criteria

R1 and R2 hold; `cargo test` passes.

## Out Of Scope

weforge-method's parts, the city's files and the private pack; any change to ADRs 0015, 0016 or 0018, whose re-pour in positive and negative poles is a change of its own.

## Open Questions

None.
