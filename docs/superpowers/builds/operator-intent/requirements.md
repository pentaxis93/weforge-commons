---
schema: gc.build.requirements.v1
workflow:
  id: operator-intent-2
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

# weforge-commons requirements: the record re-poured and retitled (operator-intent, part 2)

## Problem Statement

The change `operator-intent`, homed in weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), re-pours WeForge's live text around the two things that cross from the operator to the city, the operator's intent and the operator's decisions, and retires "the operator's word": a session that read it treated everything the operator said as text to pass on. This repository's record `docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-word-reaches-the-operator-through-it.md`, Accepted, says that the liaison carries the operator's word and records it in their words, and its title uses the same sense. This part re-pours that record whole in place, retitles it and renames its file, adds one dated line to its Status, and follows the new title and file name in the README's row and CONTRIBUTING's link. The spec is weforge-method's `docs/superpowers/specs/2026-11-16-operator-intent-design.md`; the plan is weforge-method's `docs/superpowers/plans/2026-11-16-operator-intent.md`, Part 2, whose one task section stands by itself.

## W6H

Who: the city's Superpowers implementer. What: the record, `README.md`'s Decisions row and `CONTRIBUTING.md`'s link. Why: so that every member reads that the liaison carries the operator's intent and records the operator's decisions with their reasons. Where: this repository's records, README and CONTRIBUTING. When: beside weforge-method's part 1. How: as the one task says.

## User Stories

As a session in any WeForge repository, I read in this repository's record that the liaison carries what the operator means to the Mayor and records what the operator decides, with the reason, on the bead it concerns.

## Technical Stories

As this repository's checks, I find the record under its new name, its first line numbered and titled, its four sections in order, its Status first word Accepted, and the README's row and every link naming the file that exists.

## Behavior Requirements

- R1: The record that the operator's conversation with the factory is the liaison's is re-poured whole in place, retitled so that the Mayor's proposals reach the operator through the liaison, its file renamed to match, and its Status carries one dated line of the amendment.
- R2: The README's row and CONTRIBUTING's link follow the new title and file name, and weforge-commons' checks pass.

## Example Mapping

Given `docs/adr/`, then `0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md` exists, its first line is `# 28. The operator's conversation with the factory is the liaison's, and the Mayor's proposals reach the operator through it`, its Status opens `Accepted` and holds one line beginning `Amended` that names the change `operator-intent`, and the old file does not exist. Given `git grep -n "mayor-s-word-reaches"`, then it prints only lines under `docs/superpowers/`. Given ADRs 0013 and 0027, then they are unchanged.

## Acceptance Criteria

R1 and R2 hold; `cargo test` passes.

## Out Of Scope

weforge-method's part and the city's; a new decision record; any change to ADRs 0013, 0027 or any other record; past specs, plans, builds and evidence, the build record of `liaison-agent` that cites the old path among them.

## Open Questions

None.
