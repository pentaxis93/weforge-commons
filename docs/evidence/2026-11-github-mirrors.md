# Final report: github-mirrors, part 1 (the record)

## Summary

The build of the record for github-mirrors, in rig `weforge-commons`, is
finished and approved. Task 1.1 added ADR 0036, *Radicle is WeForge's only
source, and GitHub holds read-only mirrors of its live repositories*, a
`## Source` section and a Decisions row in `README.md`, and the content tests
in `checks/tests/mirrors.rs` (nine). The work is two commits on base `c72941f`
in the task's worktree: `23afb5f` (the record, the README and the tests) and
`4a00b6c` (the key replacement procedure given its own list build and `--list`
argument, the repair of review finding CR-001). HEAD is
`4a00b6cd2943fe0971370ddfb27305c9b2441487`, clean. The commits were not yet on
a Radicle patch or on `main` when the build finished: publish does that.

**Entrypoint.** The run started at `superpowers-build-from-convoy`, from the
existing implementation convoy. The requirements, plan and decomposition
already existed and were approved, so the requirements, plan and plan-review
stages were skipped; no plan-review artifact exists for this run. An earlier
run's artifacts are kept in `superseded-2026-11-23/` and were not taken as
given.

## Outcome

- **Requirements covered:** requirement 1 (the ADR) and requirement 2 (the
  README row and `## Source` section), through task 1.1, which is covered.

| ID | Status |
| --- | --- |
| 1.1 | covered |

- **Implementation evidence:** `implementation-summary.md`. The first test run
  was red (`7 failed; 0 passed`, for the intended reason), then green. The
  task review loop approved after the spec and code-quality reviews.
- **Review verdict:** approved. Implementation review and gap analysis, both
  at attempt 2, approve commit `4a00b6c` with no Critical, Important or Minor
  findings. Attempt 1 returned `iterate` on CR-001, which `4a00b6c` repaired;
  attempt 2 confirmed it resolved and the fix step was then a no-op. The
  repair status is `not_needed`. No implementation drain failed.
- **Verification run again by the finalizing lane,** on 2026-11-23, on a
  `git archive` copy of `4a00b6c`: `cargo fmt --check` clean; `cargo clippy
  --all-targets -- -D warnings` clean; `cargo test` passes with no failures
  (links 9, mirrors 9, planning 17, readme 14, records 11). `git diff --check
  c72941f..4a00b6c` is clean. A scan of the ADR as committed found no IP
  address, key material or token value.
- **Publish authorization:** push and pull-request opening were both
  authorized. The change is delivered as a Radicle patch to `main`, and it is
  done when that patch is merged. The finalizer neither pushes nor opens it.
- **Next action:** publish opens the Radicle patch from the task worktree's
  HEAD `4a00b6c` (base `c72941f`); ship carries it to merge. ADR 0036 must
  merge before part D4, as the decomposition orders.

## Artifacts

- Spec: `docs/superpowers/specs/2026-11-23-github-mirrors-design.md` at
  `c46b0f7`
- The change's plan: `docs/superpowers/plans/2026-11-23-github-mirrors.md` at
  `c46b0f7`
- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none; the plan was approved before this run.
- Decomposition: `tasks.md`
- Implementation summary: `implementation-summary.md`
- Review report: `implementation-review-report.md`
- Gap analysis: `gap-analysis-report.md`
- Review fix summary: `review-fix-summary.md`
- Code: commits `23afb5f` and `4a00b6cd2943fe0971370ddfb27305c9b2441487` in
  the task worktree: the ADR file under `docs/adr/`, `README.md`,
  `checks/tests/mirrors.rs`.

## Remaining Risks

- The operational commands in the ADR's four procedures (`bin/ops mirror
  setup`, `--replace-key --list`, the hold file, the recall) were compared
  with the approved plan's interfaces and were not run against a host or
  GitHub. Whether the mirror service works is the other parts' to show, not
  this record's.
- The tests check structure, local links and content patterns. The privacy
  constraint (no host address, secret's name or value) rests on the test's
  patterns and the reviewers' reading; whether a path or unit name counts as
  a secret's name is a judgment.
- The Explorer page URL for weforge-commons is from the plan and checked
  against nothing live; the link check does not follow `https` links.
- For five of the six repositories left out, the ADR says only that the
  operator's list leaves them out; the spec gives a reason for
  weforge-infra alone.
- The compute-client `cargo` runs added mirrors on the compute host; they stay
  there while idle.
- The delivery is not done until the Radicle patch is merged to `main`.
