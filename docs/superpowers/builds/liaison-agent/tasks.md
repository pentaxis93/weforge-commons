---
schema: gc.build.decomposition.v1
workflow:
  id: liaison-agent-3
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
      hash: sha256:6502537da83c80cf08edba1cdaadc57f77621a88c5f704ede7919ad86c2e29d7
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons decomposition: the record and CONTRIBUTING (liaison-agent, part 3)

## Summary

One part, `weforge-commons: the record and CONTRIBUTING (liaison-agent)`, of 2 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 2 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 3.1 | The record accepted. |
| R2 | covered | 3.2 | CONTRIBUTING. |
