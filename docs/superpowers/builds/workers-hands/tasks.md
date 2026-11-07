---
schema: gc.build.decomposition.v1
workflow:
  id: workers-hands-commons-1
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
      hash: sha256:ffea2aa4292db1d0b62897575d06ace56fd546ff724b96153061b4f5633f06bd
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-commons decomposition: the record (workers-hands, part 1)

## Summary

One part, `weforge-commons: the record (workers-hands)`, of two tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; the second item's worktree starts at the first's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds wc-qwon.1 then wc-qwon.2.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wc-qwon.1 | Write ADR 0015. |
| R2 | covered | wc-qwon.1 | Add its row to the README's Decisions table. |
| R3 | covered | wc-qwon.2 | Rewrite `AGENTS.md`'s Sessions section. |
