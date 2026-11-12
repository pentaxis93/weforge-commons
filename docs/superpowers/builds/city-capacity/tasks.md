---
schema: gc.build.decomposition.v1
workflow:
  id: city-capacity-6
  formula: superpowers-build-from-convoy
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
      hash: sha256:03d3049d8fff1aff3cbe17a2bf44ddf5f285fb1a1ca3cc29b6f078a1c2a69105
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons decomposition: the record and CONTRIBUTING (city-capacity, part 6)

## Summary

One part, `weforge-commons: the record and CONTRIBUTING (city-capacity)`, of 2 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; the second item's worktree starts at the first's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 2 tasks in plan order, made by the Mayor at the sling over the tasks the plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 6.1 | The record accepted, and ADR 0013 amended. |
| R2 | covered | 6.2 | CONTRIBUTING. |
