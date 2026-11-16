---
schema: gc.build.decomposition.v1
workflow:
  id: operator-intent-2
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
      hash: sha256:a2ad8d33043b32aba055b3cf888f983e8f1985e435338dcbdad9226633770daf
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-commons decomposition: the record re-poured and retitled (operator-intent, part 2)

## Summary

One part, `Part 2: weforge-commons, the record re-poured and retitled`, of 1 task.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing the item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`.

## Implementation Convoy

The part's convoy holds its 1 task, made by the Mayor at the sling over the task this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 2.1 | The record re-poured and retitled. |
| R2 | covered | 2.1 | The record re-poured and retitled. |
