# Final report: city-capacity, weforge-commons part (tasks 6.1 and 6.2)

## Summary

The build is complete and approved. Two stacked commits over `be50b1a`
(`3cdfac4`, task 6.1, then `34c4b17`, task 6.2) accept the record that a city's
capacity is its subscriptions' burn and priority orders the queue (ADR 0027),
amend ADR 0013 to name it, and rewrite `CONTRIBUTING.md` so that no sentence
speaks of a slot. The diff `git diff be50b1a 34c4b17` is 5 files, +40 -27.
Both requirements, R1 and R2, are covered. The code review approved with no
critical or important findings, the repair stage found nothing to repair, and
the finalize lane's own check of the tip passed.

## Outcome

**Status: approved.** `gc.outcome=pass`; `gc.build.repair_status=not_needed`.

- **Entrypoint.** The run started at `superpowers-build-from-convoy` (the
  continuation from an implementation convoy). The implementation drain
  (`drain_policy=separate`) ended with outcome `pass`.
- **Skipped upstream stages.** Requirements, plan and decomposition were not
  run, because the planning session's approved artifacts already existed:
  `docs/superpowers/builds/city-capacity/requirements.md`,
  `docs/superpowers/builds/city-capacity/implementation-plan.md` and
  `docs/superpowers/builds/city-capacity/tasks.md`, all at
  `93b5e31`. No plan-review artifact
  exists and none was required (the plan-review path is empty on the root).
- **Implementation evidence.** `implementation-summary-6.1.md` and
  `implementation-summary-6.2.md`, one per task, each with its per-task spec
  and code-quality reviews and acceptance check (`task-6.1-acceptance-check.sh`,
  `task-6.2-acceptance-check.sh`).
- **Review verdict.** `approved`. `implementation-review-report.md`
  (request-code-review) and `gap-analysis-report.md` (gap-analysis review)
  both approve; `review-fix-summary.md` records a no-op fix lane. Root
  `gc.build.code_review_status=approved`.
- **Finalize verification (fresh).** At `34c4b17c655e4edf9865aff3f5fd30a147daea97`,
  on a `git archive` copy of the commit: `cargo test` exit 0 (suites: links 9,
  planning 15, records 11, decisions 14, unit and doc 0; 0 failed, including
  `test_priority_orders_the_queue_and_counts_nothing`); `grep -n -i slot
  CONTRIBUTING.md` printed nothing (exit 1); ADR 0027's Status reads
  `Accepted`; ADR 0013 line 13 carries the amendment line naming ADR 0027.
- **Publish authorization.** The root carries `push=true` and `open_pr=true`.
  The finalize lane does not push or open the patch; the publish stage does.
  REQ-level delivery (a merged Radicle patch to `main`) is therefore pending
  publish and is not claimed here.
- **Next action.** Publish opens the Radicle patch from the two commits, and
  its reshape handles advisory items 1 to 3 below (reword `3cdfac4`'s subject
  without the final period, optionally widen the no-slot test to the whole of
  `CONTRIBUTING.md`, optionally reword "no longer"). The Mayor files the
  follow-ups in Remaining Risks.

## Artifacts

All paths are under `docs/superpowers/builds/city-capacity/` in the rig
checkout (untracked, not part of the patch):

- `requirements.md`, `implementation-plan.md`, `tasks.md`: approved inputs.
- `implementation-summary-6.1.md`, `implementation-summary-6.2.md`: per-task results.
- `spec-compliance-review-6.1.md`, `spec-compliance-review-6.2.md`,
  `code-quality-review-6.1.md`, `code-quality-review-6.2.md`,
  `task-review-summary-6.1.md`, `task-review-summary-6.2.md`,
  `spec-fix-summary-6.1.md`, `spec-fix-summary-6.2.md`: per-task review lanes.
- `code-review-context.md`, `implementation-review-report.md`,
  `gap-analysis-report.md`, `review-fix-summary.md`: the review loop.
- `final-report.md`: the build's final report.

Commits (made in the two tasks' item worktrees, detached): `3cdfac4` (6.1) and
`34c4b17` (6.2), neither on a named branch, so publish must take them by hash.
Changed files: ADR 0027, ADR 0013, `README.md`, `CONTRIBUTING.md` and
`checks/tests/planning.rs` (the old slot-cap test is replaced; the file is
outside the task's list but required by it).

Coverage of the requirements:

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Remaining Risks

- **No branch holds the work.** Both commits are on detached HEADs in item
  worktrees. Publish must build its delivery branch from `3cdfac4` and
  `34c4b17`; if the worktrees are cleaned first, the commits remain only in the
  object store until the patch exists.
- **Commit subject.** `3cdfac4`'s subject ends with a period no recent subject
  on `main` has. Rewording changes both hashes, which these artifacts cite;
  the build deliberately did not reword.
- **Test reach.** The new no-slot test searches the planning section only, so a
  slot written back into "One home per change" would pass it. Today the rule
  holds by grep.
- **Style.** "The store no longer writes capacity as a count" describes history
  in a document of current rules.
- **Out-of-scope leftovers, for the Mayor to file.** `AGENTS.md:73` still says
  "takes the slot next", and its "Brainstorm a change" bullet has the
  brainstorm record the brief on the epic, which differs from CONTRIBUTING's
  moment 2. ADR 0026 line 78 also says "takes the slot next"; an accepted
  record keeps its history unless the Mayor amends it. The change's completion
  condition, that no document says the city has a count of slots, is not met
  until `AGENTS.md` is brought into agreement.
- **Compute mirrors.** The review lanes' and the finalize lane's `cargo test`
  runs went through the compute client and left mirrors on the compute host
  (one for the second task's worktree, one for the finalize lane's
  `git archive` copy).
