---
schema: gc.build.requirements.v1
workflow:
  id: workers-hands-commons-1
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

# weforge-commons requirements: the record (workers-hands, part 1)

## Problem Statement

The change `workers-hands`, the second of the city upgrade, retires the operator gate from WeForge and states the posture that replaces it: WeForge's sessions are autonomous, the approved spec is the decision, the Mayor is an executive that escalates genuine choices and what only a hand outside the city can do, and a worker never puts a secret where it becomes text. A decision that binds more than one WeForge repository is an ADR here, in Nygard's form, numbered without a gap, indexed in the README newest first. The next free number is 0015. This repository's `AGENTS.md` also tells a person to start a session with `gc session new claude`, which starts the core pack's pool worker; the change gives the city a session for a person, the WeForge pack's `hand`, and the Sessions section must name it. The change's plan is weforge-infra's `docs/superpowers/plans/2026-11-06-workers-hands.md` (private; its Part 1 briefs are the tasks' descriptions, complete in themselves).

## W6H

Who: a Sonnet 5.5 implementer per task, from the bead's brief. What: ADR 0015, its README row, the Sessions section. Why: so every member can cite the posture, and so the arc's later changes write the members' text against a record that exists. Where: `docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md`, `README.md`, `AGENTS.md`. When: first of the change's parts. How: as the task briefs say; checked by `cargo test`.

## User Stories

As a session in any member, I find the rule that binds me by citing weforge-commons ADR 0015, and I read in this repository's Sessions section how a person's session starts.

## Technical Stories

As the Mayor, I sling this part through `build-from-convoy` and publish merges it through the forge as Babbie after `cargo test` passes on the assembled tree.

## Behavior Requirements

- R1: `docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md` exists, first line `# 15. WeForge's sessions are autonomous, and the Mayor is their executive`, a `Date:` line before `## Status`, status `Accepted`, the four sections in order, its Decision the five points of the posture and its Consequences naming the documents that must state the rule and the change that re-pours each, as the task's brief gives them; no model, version or bead ID named.
- R2: `README.md`'s Decisions table lists 0015 first, linking the record, with status `Accepted`.
- R3: `AGENTS.md`'s `## Sessions` section names the hand (`weforge-method.hand` at the city, `<rig>/weforge-method.hand` in a rig, the command `gc weforge-method hand <rig|city> <slug> [--repo <path>]`, the charge as the first message) and says that `gc session new claude` starts the core pack's pool worker, which claims routed work and drains; the CONTRIBUTING sentence and repository ID stay; nothing else in the file changes.

## Example Mapping

Given the record and the row, `cargo test` passes `records_are_numbered_from_0001_without_gap_or_repeat`, `every_record_is_dated_before_its_status`, `the_decisions_table_lists_every_record_newest_first` and `each_decisions_row_says_the_records_status`. Given the Sessions section, a reader finds `weforge-method.hand` and the command in it and is told what `claude` starts.

## Acceptance Criteria

R1 to R3 hold and `cargo test` passes from the repository root.

## Out Of Scope

`CONTRIBUTING.md` and the pack's Mayor fragment, which the arc's sixth change re-pours; the members list; any other record.

## Open Questions

None.
