---
schema: gc.build.decomposition.v1
workflow:
  id: mayor-channel-commons-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: decompose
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

# weforge-commons decomposition: the record (mayor-channel, part 5)

## Summary

One part, `weforge-commons: the record (mayor-channel)`, of 2 tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; the second item's worktree starts at the first's commit.

## Implementation Convoy

The part's convoy holds (Task 5.1), (Task 5.2), in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | (Task 5.1) | ADR 0016. |
| R2 | covered | (Task 5.1) | The Decisions row. |
| R3 | covered | (Task 5.2) | The sentence in CONTRIBUTING. |
