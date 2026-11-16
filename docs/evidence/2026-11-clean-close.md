# Final report: the record and CONTRIBUTING (clean-close, part 6)

## Summary

The build is complete and approved for publish. Two stacked commits in the
weforge-commons rig deliver both requirements: `d32de02` (task 6.1) adds
ADR 0032, *Nothing is left behind when work merges*, with the `Amended` lines
on ADR 0013 and ADR 0020 and the README row; `e8ca930` (task 6.2) adds the two
sentences to step 5 of CONTRIBUTING.md, with two tests in
`checks/tests/planning.rs`. The diff `f542fba..e8ca930` is 6 files, 158
insertions and 2 deletions. Both review lanes approved with no required
finding, and no repair was needed.

Entrypoint: this run started from `superpowers-build-from-convoy`
(`build-from-convoy`), with the implementation convoy already existing. The
upstream stages that produce the requirements, the plan and the decomposition
were therefore skipped, because their approved artifacts already existed
(`requirements.md`, `implementation-plan.md`, `tasks.md`). No plan review was
recorded for this run, so there is no plan-review path.

## Outcome

- Status: approved. Review verdict: approved. Repair status: `not_needed`.
  Implementation drain outcome: `pass`.
- R1 covered by task 6.1 (commit `d32de02`): ADR 0032 is at the next free
  number, in the series' form, with every clause the task names, and ADR 0013
  and ADR 0020 each carry the `Amended 2026-11-16` line.
- R2 covered by task 6.2 (commit `e8ca930`): CONTRIBUTING's ship step gains
  the two sentences and the link to ADR 0032, and nothing else in the file
  changes.
- Verification, rerun by this lane on a `git archive e8ca930` copy with
  `cargo test` (the repository's check): links 9, planning 17, readme 14,
  records 11, unit tests 0, doc-tests 0, all passed. The review lanes also
  ran `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`,
  both clean.
- Publish authorization: the build carried authorization to push and to open
  a proposal. This lane pushes nothing and opens nothing; the publish stage
  does.
- Next action: run the publish stage for the rig, which proposes the
  Radicle patch to `main`, merges it and runs `weforge-close`.

## Coverage

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Artifacts

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none recorded for this run.
- Decomposition: `tasks.md`
- Implementation convoy: the two task beads for tasks 6.1 and 6.2.
- Implementation evidence: `implementation-summary-6-1.md` and
  `implementation-summary-6-2.md`, with `task-review-summary-6-*.md`,
  `spec-compliance-review-6-*.md` and `code-quality-review-6-*.md`, all in
  the build directory.
- Review: `implementation-review-report.md` and `gap-analysis-report.md`
  (both approve), `code-review-context.md`, and `review-fix-summary.md` (a
  no-op pass), in the same directory.
- Commits: `d32de02c7b5c4ad388dae7004bb4e16c0316cb8f` and
  `e8ca93083820f45b3d98f16221926f4fc7a00d38`.

## Remaining Risks

- The two commits are on no branch. They sit as detached heads in the item
  worktrees of tasks 6.1 and 6.2, stacked on `f542fba`, so publish must take
  `e8ca930` as its patch head; a publish that starts from the rig's `main`
  would deliver nothing.
- M-1: ADR 0032 is Proposed while ADR 0013 and ADR 0020, both Accepted, carry
  its `Amended` line. Task 6.1 directs it. Whoever accepts or withdraws 0032
  keeps the two lines in step with its status.
- M-2: the new second sentence of CONTRIBUTING step 5 partly restates the
  step's existing "Otherwise the part closes" rule. The task gives the
  sentence word for word; merging the two belongs to a later edit.
- M-3: the record says "the forge adapter's" where the requirements say "the
  GitHub adapter's"; for a cross-repository record this holds.
- Some added lines pass 80 columns because of long relative links, as in
  existing records.
- The part's completion condition, that on the machine the build left
  nothing, is read after publish and `weforge-close` run. It is not a
  property of this diff. The item worktrees and the compute mirrors the test
  runs left are still present before publish.
