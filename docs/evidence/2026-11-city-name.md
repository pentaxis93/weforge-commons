# Final Report: city-name, the record (weforge-commons)

## Summary

This run implemented Part 1 of the `city-name` change in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`): the record of the operator's decision that
the city is its operator's and is named `pentaxis93`, and the amendments that
carry it into the two records that name the city. The review is approved, no
repair was needed, and the build result can go to publish.

**Entrypoint.** The run started at `superpowers-build-from-convoy`
(`build-from-convoy`'s continuation), from the existing implementation convoy
for the part (`weforge-commons: the record (city-name)`). It did not start from
requirements, planning or decomposition.

**Skipped upstream stages.** Requirements, plan and decomposition were skipped
because their approved artifacts already existed: `requirements.md`,
`implementation-plan.md` and `tasks.md` in the artifact root. No plan-review
artifact exists, so the plan-review stage was skipped with none to cite.

## Outcome

| Item | Value |
| --- | --- |
| Requirements | `requirements.md` in the build's artifact root |
| Plan | `implementation-plan.md` in the build's artifact root |
| Plan review | none; not available for this continuation |
| Decomposition | `tasks.md` in the build's artifact root |
| Implementation convoy | two tasks, Task 1.1 and Task 1.2, both closed |
| Reviewed stack | `1d4f4eb..7da720dde0ba624c932e14a6c3ece827f3837d4b`, in Task 1.2's worktree; five files, 283 insertions, no deletions |
| Review verdict | approved (`gc.build.code_review_status=approved`, 2026-11-29T21:24:39Z) |
| Repair status | `not_needed` (`gc.build.repair_status`); the fix lane was a no-op |
| Publish authorization | `push=true`, `open_pr=true` on the root; the finalizer publishes nothing |

What the stack delivers:

- Requirement 1: `docs/adr/0039-the-city-is-its-operator-s-and-is-named-for-them.md`,
  Accepted, 2026-11-29. It records one city per operator, the name `pentaxis93`,
  the planning store's database and prefix staying `wf`, the city's repository
  taking the name `pentaxis93-city` on Radicle and GitHub with its Radicle ID
  unchanged, and the machine keeping the name `weforge` for the one reason that it
  runs WeForge, the factory. Whether the city's repository remains a member is left
  undecided.
- Requirement 2: an amendment line under the Status of ADR 0024 and of ADR 0036,
  each naming ADR 0039 and what it changes, with their first Status words
  (`Proposed`, `Accepted`) and their bodies unchanged, ADR 0036's `weforge-city`
  among them; and the README's Decisions table gains the 0039 row at its head.
- A pinning check, `checks/tests/city_name.rs`, covers the record and the two
  amendments.

Coverage of the approved requirements:

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |

Verification evidence:

- This lane re-ran the suite on a `git archive` copy of the full SHA
  `7da720dde0ba624c932e14a6c3ece827f3837d4b`, after confirming the worktree's
  `HEAD` was that SHA: `cargo test --no-fail-fast` passed with 77 tests and 0
  failures (`city_name` 8, `hub_release` 9, `links` 9, `mirrors` 9, `planning` 17,
  `readme` 14, `records` 11; the library's unit and doc tests hold none).
- The implementation review and the gap analysis each ran `cargo test` in the task
  worktree with the same counts, and the gap analysis also ran
  `cargo fmt --check`, `cargo clippy --all-targets` and `git diff --check`, all
  clean. This lane did not rerun fmt or clippy.
- The task reviews (spec compliance and code quality) approved Task 1.2 without
  findings, and no implementation drain failed.

Next action: the publish stage opens one Radicle patch to `main` carrying both
commits (`4bea310` and `7da720d`) and, under the plan's delivery rule, merges it.
The part is done once that patch is merged to `main`.

## Artifacts

| Artifact | File |
| --- | --- |
| Requirements | `requirements.md` |
| Implementation plan | `implementation-plan.md` |
| Decomposition | `tasks.md` |
| Implementation summary, Task 1.1 | `implementation-summary.md` |
| Implementation summary, Task 1.2 | `implementation-summary-*.md` for Task 1.2 |
| Code review context | `code-review-context.md` |
| Implementation review report | `implementation-review-report.md` |
| Gap analysis report | `gap-analysis-report.md` |
| Review fix summary | `review-fix-summary.md` |
| Task reviews | spec-compliance and code-quality reviews and a summary, one set for each of the two tasks |
| This report | `final-report.md` |

All files are in the build's artifact root.

## Remaining Risks

- Delivery is not done. No patch has been pushed or opened, and nothing here
  claims it; the requirement that the patch merge to `main` belongs to publish.
- The two commits must go to `main` together in one patch: Task 1.1's commit
  `4bea310` alone is red on the `readme` index check
  (`the_decisions_table_lists_every_record_newest_first`) until Task 1.2's row
  lands. The plan asked for one commit and the build made two, which leaves the
  delivered tree the same, provided publish keeps them in one patch.
- The commits are local to the task worktree (a detached `HEAD`), so publish
  must take them from there.
- ADR 0036's body still names `weforge-city`, which `checks/tests/mirrors.rs`
  reads; that is intended and left as it is, since the record says the mirror
  names change by amendment only.
- The compute-client `cargo` added a mirror tree on the compute host for this
  lane's run, for the `git archive` copy; the local copy was removed.
- The operational rename, the notebook and harness-memory moves and the
  documents that name the city belong to later parts of `city-name` and are not
  covered here.
