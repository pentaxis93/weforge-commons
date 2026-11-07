---
schema: gc.build.requirements.v1
workflow:
  id: mayor-channel-commons-1
  formula: build-from-convoy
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

# weforge-commons requirements: the record (mayor-channel, part 5)

## Problem Statement

WeForge's sessions are autonomous and the Mayor escalates genuine choices and what a hand outside the city must do (ADR 0015), but how a decision that waits on the operator lives and ends is written nowhere. The change `mayor-channel` (weforge-method: the spec `docs/superpowers/specs/2026-11-07-mayor-channel-design.md` and the plan `docs/superpowers/plans/2026-11-07-mayor-channel.md`, Part 5, which carries both tasks' briefs) settles it as lazy consensus, Apache style, a rule that binds every session and the operator, so it is recorded here as ADR 0016, indexed in the README, and pointed to from CONTRIBUTING.

## W6H

Who: a Sonnet 5.5 implementer per task. What: `docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md`, `README.md`'s Decisions table, one sentence of `CONTRIBUTING.md`. Why: so that every session and the operator read one rule for what qualifies and how a proposal passes. Where: weforge-commons. When: first of the change's parts, or at any point. How: as the two briefs say.

## User Stories

As a session that meets a decision it cannot settle from the spec, I read in CONTRIBUTING and ADR 0016 that it goes to the Mayor, and which decisions reach the operator.

As the operator, I read that a proposal passes after 72 hours of silence, that a reminder comes at two thirds, that I may +1, choose, veto with a reason or ask for time, and that an act only a hand can do never passes by silence.

## Technical Stories

As a maintainer, `cargo test` checks the record's number, date, sections and index row, and the new link.

## Behavior Requirements

- R1: ADR 0016 exists in the repository's form, Accepted, its Decision the three doors, the proposal, the 72-hour window with its floor of 24, the operator's answers, the reminder, silence as consent, the exception for a proposal that waits, and that every session escalates through the Mayor; its Context the alternatives rejected and Apache's practice; its Consequences the pack's channel, the fragment, CONTRIBUTING and the arc's sixth change.
- R2: the README's Decisions table lists 0016 first, Accepted.
- R3: CONTRIBUTING gains one sentence after the loop's seven moments pointing to ADR 0016, and nothing else changes.

## Example Mapping

Given the tree, then `cargo test` passes `records_are_numbered_from_0001_without_gap_or_repeat` and `the_decisions_table_lists_every_record_newest_first`, and the links test resolves the new link.

## Acceptance Criteria

R1 to R3 hold at the merge; `cargo test` passes at the preflight.

## Out Of Scope

CONTRIBUTING's rewrite (the arc's sixth change); any other record; the pack.

## Open Questions

None.
