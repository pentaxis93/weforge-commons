# commons-check-hardening Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans with superpowers:test-driven-development to implement each task. In this build each `### Task N` is one implementation bead, worked in a worktree of its own by the drained Superpowers development workflow, which supplies the procedure; the steps below give the content, the commands and what they print. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** weforge-commons' checks fail with a message that begins with the file's path and names the defect wherever they now panic, mislead or pass on malformed input; a decision record's `Date:` line must hold a date that exists; and the walk reads the files that the tree's own `.gitignore` files do not ignore, dot directories included. Each behaviour has a test, and the change arrives as one Radicle patch to `main` with its spec, plan and evidence.

**Architecture:** Each input is parsed once, by a function that returns the parsed value or a message (design A1), and a test fails on such a message through one trait, `OrFail`, which panics with it as written. `checks/src/lib.rs` holds the five shared parsers: reading a file, the walk, the tables, a record's number and the date rule. `decisions()` stays in `readme.rs` and `planning()` in `planning.rs`, and both take text. The walk is built on the `ignore` crate with `.gitignore` named as a custom ignore file (design B1), and the date rule is written by hand (design C1). Six tasks build one branch, `commons-check-hardening`, in order.

**Tech Stack:** Rust, edition 2024, toolchain 1.98.1 pinned by `rust-toolchain.toml`; the crates `regex` 1, `ignore` 0.4.34 (new; it brings `globset` 0.4.21 and `walkdir` 2.5.0) and, for tests, `tempfile` 3; Babbie's `cargo`, which is weforge-infra's compute client and runs each command in a mirror of the tree it is started in; git worktrees; delivery as a Radicle patch.

---

## Summary

The change's approved spec, the build's `requirements.md`, which Task 1 carries onto the branch as `docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`, sets eighteen requirements (REQ-001 to REQ-018) and nine acceptance criteria for the crate `weforge-commons-checks` under `checks/`, which `cargo test`, the repository's Checks line, runs. This plan meets them in six tasks, each one implementation bead, each leaving `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` passing:

1. **One function reads every file, and the branch carries the change's spec and plan.** `OrFail`, `relative()` and `read()` join `lib.rs`; `links.rs` reads through `read()`; the spec and this plan are copied onto the branch (REQ-001 to REQ-003, REQ-018).
2. **The walk follows the tree's `.gitignore` files.** `documents()` and `records()` take their files from one walk on the `ignore` crate and return a `Result` (REQ-012 to REQ-014).
3. **The planning section may come last.** `planning()` takes text, runs to the end of the file when no heading follows, and reports a missing section (REQ-011).
4. **The README's tables are regular, and the Decisions table is read once.** `tables()` fails on a block without its separator row and on a row with another number of cells than its header; `decisions()` returns only a valid Decisions table; the status test reports a record it cannot read (REQ-004 to REQ-007).
5. **The decision records.** `record_number()` and `is_date()` join `lib.rs`; the title's number cannot overflow; the record tests share `lib.rs`'s patterns (REQ-004, REQ-008 to REQ-010).
6. **The evidence.** Every input of the spec's "What fails today" is reproduced against the finished checks, the old and the new walk are compared on Babbie's checkout, and the evidence document records both (REQ-015, REQ-018).

Every test the tasks add asserts its whole message, or the part the checks write where the rest is the operating system's or a library's (REQ-016); the 26 tests the change found keep their names (REQ-017).

The code of Tasks 1 to 5 was built before this plan was written, in a scratch copy of `main` at `0ac1e18`, one cumulative state per task, through Babbie's `cargo` on the pinned toolchain. Each state passed the three gates, with 28, 33, 35, 45 and 49 tests. The thirteen reproductions of Task 6 and its comparison of the walks were run against the last state, and the outcomes Task 6 expects are the ones they showed. The code below is that code, with rustfmt's layout.

The build ran a second time, from the same approved design and spec, after its first run was stopped because the compute host's disk had filled. This plan is the one the first run approved, with additions for the second: Task 1 also rewrites the three passages of the spec's copy that speak from the build directory (point 12 under "Points this plan settles"), and the evidence says so and records the first run; "Sequencing" sets the first run's branch aside; and "Risks" names the compute host's disk.

The build's own stages are not tasks here. Plan review, decomposition, the drained implementation, code review, the finish of the branch and its publication as a Radicle patch are the workflow's own steps, and "Verification" says what they receive.

## Current System

The crate `weforge-commons-checks` (`checks/Cargo.toml`: edition 2024, `rust-version = "1.98"`, dependency `regex = "1"`, dev-dependency `tempfile = "3"`) is the workspace's one member. `checks/src/lib.rs` exports the patterns `LINK`, `FENCE`, `CODE`, `ADR_NAME`, `ADR_TITLE`, `ADR_DATE` and `RID`, the constants `NONE_YET`, `ADR_DIRECTORY` and `ADR_SECTIONS`, the type `Table`, and the functions `root()` (`CARGO_MANIFEST_DIR/..`), `documents()`, `records()`, `sections()`, `tables()`, `links()` and `first_word()`. `documents()` and `records()` share a private `walk()` that skips every directory whose name starts with `.` or is `target` or `worktrees`, and passes over the errors of `read_dir` without a word. `tables()` takes a section's lines and keeps a block of `|` lines as a table only when its second line is a separator, and zips each row with the header, so short rows lose columns and long rows lose cells.

The 26 tests are three in `checks/tests/links.rs`, four in `readme.rs`, six in `records.rs` and thirteen in `planning.rs`; their names are listed under "Constraints for every task". They read their files with `fs::read_to_string(…).unwrap()`. `records.rs` declares its own copies of `ADR_NAME`, `ADR_TITLE`, `ADR_DATE` and `ADR_SECTIONS` and spells out `docs/adr`; `readme.rs` declares its own `RID`. The test messages of `records.rs`, the status test's message and the order test's lists print absolute paths through `checks/..`.

On a scratch copy of `main`, these inputs give these results today (the spec's "What fails today"); the last column names the task that changes the outcome:

| Input | Today | Task |
| --- | --- | --- |
| The Decisions header without an `ADR` column | two tests panic with `no entry found for key` | 4 |
| A Decisions row linking a file that does not exist | the status test panics with an I/O error that names no file | 4 |
| A Decisions row linking a file with no `## Status` | `called Option::unwrap() on a None value` | 4 |
| A misnamed file in `docs/adr/` | the title and numbering tests panic on `unwrap` | 5 |
| A title number too large for `u32` | `ParseIntError { kind: PosOverflow }` | 5 |
| The planning section last in `CONTRIBUTING.md`, a valid layout | 12 planning tests panic on `unwrap` | 3 |
| A Markdown file that is not UTF-8 | an I/O error that names no file | 1, and 3 to 5 for the other reads |
| `Date: 2026-02-30` or `Date: 0000-11-03` in a record | passes | 5 |
| A broken link in `.github/guide.md` | passes, since the walk skips every dot directory | 2 |
| The Members table without its separator row | passes, since its rows go unchecked | 4 |
| A row with fewer cells than its header | fails with a misleading message | 4 |
| A row with more cells than its header | the extra cells are dropped | 4 |

The Checks line runs in three places: in a checkout, through Babbie's `cargo`, which mirrors the tree to the compute pool (leaving out the root's `target/` and every `.git` and `.jj`, rebuilding the root's `.git`, and copying ignored tool directories such as `.beads/`, `.gc/` and `.claude/`), and in the publish helper's delivery worktree. Clippy with `-D warnings` and `cargo fmt --check` pass on `main`.

The build drains one implementation bead per `### Task N`. Its worktree setup makes each bead's worktree at `worktrees/<bead>` under the rig's checkout, detached at `origin/main`, so a task does not see an earlier task's commit unless it fetches it; "Sequencing" says how the tasks share one branch. The rig's checkout itself, `/var/home/pentaxis93/src/weforge-commons`, stays on `main`, holds this build's artifacts untracked under `docs/superpowers/builds/commons-check-hardening/`, and is not edited by any task.

## Proposed Implementation

### Constraints for every task

- Work only in the task's worktree. Tasks 1 and 6 read from the rig's checkout, `/var/home/pentaxis93/src/weforge-commons`, and write nothing there.
- `cargo` is Babbie's compute client: it runs the command in a mirror of the worktree and copies edits back, `Cargo.lock` included. The first build after Task 2 fetches the `ignore` crate and the crates it brings.
- End every task with `cargo fmt`, then `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`, all passing.
- The 26 tests keep their names: in `links.rs`, `every_relative_link_resolves`, `documents_are_found_without_git` and `links_leave_out_code_spans_and_fences`; in `readme.rs`, `every_repository_row_carries_a_rad_id_or_none_yet`, `the_decisions_table_has_the_three_columns`, `the_decisions_table_lists_every_record_newest_first` and `each_decisions_row_says_the_records_status`; in `records.rs`, `every_record_is_named_nnnn_kebab_title_in_docs_adr`, `every_record_opens_with_its_number_and_title`, `every_record_has_the_four_sections_in_order`, `every_record_is_dated_before_its_status`, `every_record_has_a_status` and `records_are_numbered_from_0001_without_gap_or_repeat`; in `planning.rs`, the thirteen names that begin `test_`, those of the retired `test_planning.py`.
- A message the change writes or touches begins with the path it concerns, relative to the root, and a test that gets a message from a parsing function fails through `.or_fail()`, which panics with it as written. Where a test asserted with `assert_eq!` and its message changes, it asserts with `assert!` and prints the two values on `left:` and `right:` lines after the message, as `assert_eq!` did, so that the message still begins with the path.
- The check never calls git. Tests build temporary trees with `tempfile`; WeForge's hosts are Linux, so the walk's tests make symbolic links and set modes with `std::os::unix`.
- The change touches only `checks/src/lib.rs`, the four test files, `checks/Cargo.toml`, `Cargo.lock`, and the three documents that REQ-018 has the patch carry. The documents are files of the repository like its ADRs, written on the change's branch; the build's own artifacts stay in the build directory.
- A public text, that is, a document under `docs/` and a commit message, names the change by its slug and never by a bead ID (CONTRIBUTING.md, "A public record names a change by its slug, never by a bead ID").

### Sequencing

The tasks run in order, each in its own worktree, and build one branch, `commons-check-hardening`, which names the change (ADR 0008). No task checks the branch out, so that the next task's worktree can take it:

- Task 1 begins at `origin/main` and checks that the branch does not exist yet. Every later task begins by moving its worktree onto the branch, `git switch --detach commons-check-hardening`, and checks that `git log -1 --format=%s` prints the subject of the task before it.
- Every task ends with its commit and `git branch --force commons-check-hardening HEAD`, which points the branch at that commit.
- Each task's bead depends on the bead of the task before it, so the drain runs them one at a time. Two tasks run side by side would each move the branch and lose the other's commit.
- A task whose first step finds the branch already at its own commit subject was finished by an earlier attempt: it switches its worktree to the branch and resumes at its gates. A task that finds the branch neither at the subject of the task before it nor at its own stops and records a blocker, rather than redo an earlier task's work.
- The local branch `commons-check-hardening-run1` holds the first run's commits of Tasks 1 and 2; that run was stopped before Task 3 had built. It is not this branch: no task reads, moves or deletes it, and Task 1 begins at `origin/main` all the same.

The gates of Task N's final step print the counts below; the per-file counts are those of `links`, `planning`, `readme` and `records`:

| After task | Tests | Per file |
| --- | --- | --- |
| 1 | 28 | 5, 13, 4, 6 |
| 2 | 33 | 9, 13, 4, 7 |
| 3 | 35 | 9, 15, 4, 7 |
| 4 | 45 | 9, 15, 14, 7 |
| 5 | 49 | 9, 15, 14, 11 |
| 6 | 49 | 9, 15, 14, 11 |

### Points this plan settles

The spec's approval carried four advisory points to planning, and writing the plan raised the others. The spec's second approval, when the build ran again, carried point 12.

1. **The walk reads no ignore file above the root.** It names `.gitignore` as a custom ignore file with `git_ignore`, `git_exclude`, `git_global`, `parents` and `ignore` all off. Under that configuration the crate's `add_parents` returns at once, so the walk reads no file above the root and its result depends on the tree alone; with `git_ignore` on, the crate reads every `.gitignore` above the root, and a bad pattern there would fail every walk with a path outside the tree. The test of the ignore sources the walk must not apply puts `[z-a]` beside the `*.md` in the `.gitignore` above the root, so that a walk that read the file would fail.
2. **A walk error takes its path from the error.** The crate gives the path in a `WithPath` around the error: around a `WithDepth` for a directory it cannot read, and around a `WithLineNumber` for a bad pattern, several of which from one ignore file it gathers in a `Partial`. `walk_error()` looks through `WithDepth` and `Partial` for the first `WithPath`, writes its path relative to the root, then the error inside it, so a message begins `.gitignore:` or `docs/locked:` and does not repeat the absolute path. A path outside the root is written whole, and an error with no path is put on the root, written `.`; the stripping of the root is never unwrapped. Run in compute, the two errors read `.gitignore: line 1: error parsing glob '[z-a]': invalid range; 'z' > 'a'` and `docs/locked: IO error for operation on <the absolute path>: Permission denied (os error 13)`.
3. **Digits that are not ASCII.** `ADR_NAME`, `ADR_TITLE` and `ADR_DATE` keep `\d`, which matches any Unicode digit, since the rules keep their meaning; instead every parse is total. `record_number()` gives the naming message when the matched number does not parse, the title test compares parsed numbers so that a number that does not parse is a wrong first line, and `is_date()` takes ASCII digits only, splitting on `-` and never slicing the value by byte offsets. Tests pin a name and a date in Arabic-Indic digits.
4. **The status test checks that a record exists before it reads it.** `record_status()` tests `exists()` first, since `read()` would report a missing file with the operating system's error, not with REQ-007's message.
5. **Where the comparison runs.** Task 6 compares the walks on a copy of the rig's checkout, taken with `tar` at one moment, with the branch's crate laid over it, run through Babbie's `cargo`, so it walks the compute mirror of the copy, which keeps the tool directories. The evidence says so. A preview of that step, run while this plan was written, listed the same 50 documents with both walks.
6. **The `..` in the root.** The anchored pattern `.beads/*` and the present `.beads/README.md` show on Babbie's checkout that patterns match through `checks/..`. Beyond that one comparison, the `records()` test walks its tree from `docs/..`, so that an anchored pattern must match through a `..` on every run of `cargo test`.
7. **`tables()` takes the file and the section.** Its signature becomes `tables(file, heading, section)`, so that its message is whole, and the tests assert it as the spec quotes it. A one-line block is a table without its separator row, and the separator row's cells are counted.
8. **The Decisions row's name is its link text.** `LINK` gains a capture group for a link's text, and `decisions()` names a row by the text of its ADR cell's link, `0014` in `[0014](docs/adr/0014-x.md)`. `links()` keeps returning targets.
9. **The `ignore` version.** `checks/Cargo.toml` asks for `ignore = "0.4.34"`, the release whose source the spec read, and `Cargo.lock` must hold that version; tests pin the defaults the walk relies on, so a later release that changes one fails a test. At 0.4.34 the lock gains sixteen crates: `bstr`, `crossbeam-deque`, `crossbeam-epoch`, `crossbeam-utils`, `globset`, `ignore`, `log`, `proc-macro2`, `quote`, `same-file`, `serde_core`, `serde_derive`, `syn`, `unicode-ident`, `walkdir` and `winapi-util`.
10. **The spec on `main` carries no bead ID.** The approved requirements name beads by their IDs in six passages. Task 1 copies them without their front matter, as the spec says, and also replaces each such passage with one that names what the bead holds, since a public record names a change by its slug and never by a bead ID. No requirement changes. This plan names no bead in its body, so its copy needs no such edit.
11. **The unreadable directory.** The test sets the directory's mode to `000`, reads both walks, and restores the mode before it asserts anything, so that a failed assertion still leaves a tree that can be removed. Where the directory stays readable, as for root, it asserts nothing; compute runs the tests as an account other than root, which the preview confirmed.
12. **The spec on `main` speaks from `main`.** Three passages of the approved requirements speak from the build directory, where the artifact lies: the opening, which places the design candidate "beside this file" and says that no copy is on `main` yet; the first two sources under "Traceability", which name files in `brainstorming/` and leave their sha256 to the front matter; and "The spec's place on main", which explains why no copy is written there. On `main` all three would be false. Task 1 replaces them as it replaces the bead IDs, so that the copy says where the build's records stay and gives the two sources' sha256 itself. No requirement changes, and the artifact in the build directory stays as it is.

### Risks

- **A task built on the wrong base.** The drain makes each worktree at `origin/main`. A task that skipped its first step would build on `main` without the earlier tasks, and moving the branch would drop their commits. Each task's first step checks the branch's subject before any edit, and "Sequencing" says what a task does when it does not match.
- **The walk now enters `.beads/`.** The root's `.gitignore` ignores `.beads/*`, the directory's contents, so the walk enters `.beads/` and parses `.beads/.gitignore`, which `bd` writes. A pattern there that the crate cannot parse, or an unreadable `.beads/`, would fail every test that walks, in the rig's checkout and in its compute mirror. Today that file parses, and the preview of Task 6's comparison walked it.
- **A `.gitignore` that cannot be read is passed over.** The crate reports no error for it, so the walk would read what it would have left out; catching it would mean reading every `.gitignore` twice, which the spec leaves out of scope. This tree's two are readable UTF-8.
- **The build's own documents are walked.** On the rig's checkout, the untracked Markdown files under `docs/superpowers/builds/` are documents of the walk, and so are this plan's copy and the spec's copy on the branch. Neither this plan nor the evidence template holds a Markdown link outside code but the evidence's two links, which resolve; Task 6's gates read all three documents.
- **Library text changes.** An I/O error's or the crate's account of a bad pattern varies with the platform and the crate's version, so those tests assert the part the checks write, and `Cargo.lock` holds the version the tests were run against.
- **Two kinds of file go unread:** a file that git tracks although `.gitignore` ignores it, and a symbolic link to a document. The tree holds neither.
- **The unreadable directory needs an account other than root.** As root the test asserts nothing; the compute pool runs tests as another account, which the preview confirmed.
- **The compute host's disk.** Babbie's `cargo` keeps a mirror of each directory it runs in, about 350 MB, for 14 idle days, so every worktree and every scratch copy takes disk on the compute host; Task 6's Steps 3 and 4 alone build in fifteen scratch copies. The build's first run was stopped after that disk filled: its builds failed for want of space, and a task's review loop spent its attempts on failures that no change to the code could mend. A `cargo` command that fails for a reason outside the code, such as `No space left on device`, is a blocker for the task to record, not a failure to fix in the code.

### Task 1: One function reads every file, and the branch carries the change's spec and plan

**Files:**
- Create: `docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`
- Create: `docs/superpowers/plans/2026-11-05-commons-check-hardening.md`
- Modify: `checks/src/lib.rs` (its opening comment; `OrFail` after `Table`; `relative()` and `read()` after `root()`)
- Test: `checks/tests/links.rs`

**Requirements:** REQ-001, REQ-002 and REQ-003 for reading a file; REQ-016 for its two tests; REQ-018 for the spec and the plan. Acceptance criteria 1 and 9, and criterion 2 for the input "A Markdown file that is not UTF-8" in `links.rs`.

**Produces**, for every later task:

```rust
pub trait OrFail<T> { fn or_fail(self) -> T; } // for Result<T, String>
pub fn relative(root: &Path, path: &Path) -> String;
pub fn read(root: &Path, path: impl AsRef<Path>) -> Result<String, String>;
```

- [ ] **Step 1: Begin at `origin/main`, without the branch.**

```bash
git rev-parse --verify --quiet refs/heads/commons-check-hardening
git status --short
```

Expected: neither command prints anything. If the first prints a commit, see "Sequencing".

- [ ] **Step 2: Copy the spec and this plan onto the branch, without their front matter.**

```bash
BUILD=/var/home/pentaxis93/src/weforge-commons/docs/superpowers/builds/commons-check-hardening
SPEC=docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md
PLAN=docs/superpowers/plans/2026-11-05-commons-check-hardening.md
sed '1,/^---$/d' "$BUILD/requirements.md" | sed '1{/^$/d}' > "$SPEC"
sed '1,/^---$/d' "$BUILD/implementation-plan.md" | sed '1{/^$/d}' > "$PLAN"
head -n 3 "$SPEC"
head -n 1 "$PLAN"
grep -nE '\bw[cf]-[a-z0-9]+' "$SPEC" "$PLAN"
grep -niE 'beside this file|front matter gives|no copy is written there' "$SPEC"
```

Expected: the spec opens with `# commons-check-hardening: requirements for the hardened repository checks`, a blank line, and the line that begins `` Slug: `commons-check-hardening`. ``; the plan opens with `# commons-check-hardening Implementation Plan`; the first grep lists nine lines of the spec, 4, 5, 39, 40, 573, 643, 667, 682 and 683, and none of the plan; and the second lists four lines of the spec, 8, 14, 678 and 723.

Replace the six passages those lines hold, each shown unwrapped with its IDs as `<id>`, and wrap the edited lines as the paragraph around them is wrapped, at 79 columns:

1. In the header, line 3 onwards:

```text
Change: the epic `<id>` in the rig's scope (city epic `<id>`), built as its part `<id>` by the workflow `superpowers-build`, root `<id>`.
```

becomes

```text
Built as the change's one part by the workflow `superpowers-build`.
```

2. In "Problem Statement", the third paragraph:

```text
`<id>` carries those three. The review named two more minor findings that `<id>` did not carry:
```

becomes

```text
The bead that holds rust-shop's deferred findings for this repository carries those three. The review named two more minor findings that it did not carry:
```

3. In "Acceptance Criteria", item 8:

```text
8. The patch leaves the four passages that `<id>` names as they are ("Out Of Scope").
```

becomes

```text
8. The patch leaves the four passages that rust-shop's deferred findings name as they are ("Out Of Scope").
```

4. In "Out Of Scope", the first bullet's opening:

```text
- `<id>`'s four documentation findings stay on `<id>`:
```

becomes

```text
- rust-shop's four deferred documentation findings stay deferred:
```

5. In "Open Questions":

```text
The epic `<id>`, `<id>` and the Task 22 review settle the outcome,
```

becomes

```text
The change's epic, rust-shop's deferred findings and the Task 22 review settle the outcome,
```

6. In "Traceability", under "Sources", the third bullet:

```text
- The epic `<id>`, whose brief this change answers; its part `<id>`, done when merged; and `<id>`, whose documentation findings stay out of scope.
```

becomes

```text
- The change's epic, whose brief this change answers; its part, done when merged; and rust-shop's deferred findings, whose documentation findings stay out of scope.
```

Then replace the three passages that speak from the build directory, where the artifact lies, so that the copy is true on `main` (point 12 under "Points this plan settles"). The second grep found them: they are lines 7 to 14, 677 to 681 and 721 to 729 of the copy as `sed` made it, before the edits above moved them. Wrap them in the same way:

7. In the opening, the paragraph after the header:

```text
These are the change's requirements, written on 2026-11-05 from the approved design candidate, `brainstorming/design-candidate.md` beside this file. The Mayor approved that design at its gate at 08:59Z, as recommended (A1, B1 and C1), under the operator's preapproval of 05:52Z, and `brainstorming/design-approval-1.md` records the gate. The Mayor approved this spec at its gate at 11:25Z, under the same preapproval, and `brainstorming/spec-approval-2.md` records the gate. REQ-018 gives the spec its place on `main`, and "Traceability" says why no copy is written there yet.
```

becomes

```text
These are the change's requirements, written on 2026-11-05 from the approved design candidate. The Mayor approved that design at its gate at 08:59Z, as recommended (A1, B1 and C1), under the operator's preapproval of 05:52Z, and approved this spec at its gate at 11:25Z, under the same preapproval. At the gates of the build's second run, on 2026-11-06, the Mayor approved the same design and spec again, under the same preapproval. The design candidate, the records of the gates and the spec's reviews stay in the build's directory, the untracked `docs/superpowers/builds/commons-check-hardening/` of the repository's checkout on Babbie. This copy is the approved spec without its front matter, and REQ-018 gives it its place on `main`.
```

8. In "Traceability", under "Sources", the first two bullets:

```text
- The approved design candidate, `brainstorming/design-candidate.md`, from which each requirement is drawn. The front matter gives its sha256 and the IDs it accounts for.
- The design gate's record, `brainstorming/design-approval-1.md`, with the Mayor's approval under the operator's preapproval.
```

become

```text
- The approved design candidate, `brainstorming/design-candidate.md` in the build's directory, at sha256 `f09b03db3f8928a090cf7cf608bd426d2b1bda29e12243f6043751921f380fb6`, from which each requirement is drawn, REQ-001 to REQ-018.
- The design gate's record, `brainstorming/design-approval-1.md` in the build's directory, at sha256 `ab4ef41d6504646beaeee87628e3c338fb4b2b73300d684ae67ddc520c651d5a`, with the Mayor's approval under the operator's preapproval.
```

9. In "Traceability", the paragraph under "The spec's place on main":

```text
The stock location for this spec is `docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`, and REQ-018 puts it there through the change's patch. No copy is written there now, for two reasons. The checkout is on `main` and no branch exists for the change yet, so a copy would be an untracked file in a tracked directory of `main`'s working tree, outside the branch the change is delivered from. And the written-spec loop's review and feedback lanes edit only this artifact, so a copy taken before the spec gate could drift from it. The copy is made from the approved artifact, without its front matter, on the change's branch.
```

becomes

```text
The stock location for this spec is `docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`, and REQ-018 puts it there through the change's patch. This copy was made on the change's branch, after the spec gate, from the approved artifact in the build's directory, so that it could not drift from what the gate approved. It leaves out the artifact's front matter, and the passages that named a bead by its ID or spoke from the build's directory say the same from `main`. No requirement changed.
```

Then check both documents:

```bash
grep -nE '\bw[cf]-[a-z0-9]+' "$SPEC" "$PLAN"
grep -niE 'beside this file|front matter gives|no copy is written there' "$SPEC"
grep -c '^Slug: `commons-check-hardening`' "$SPEC"
```

Expected: the two greps print nothing, and the count is `1`.

- [ ] **Step 3: Write the failing tests.** Replace `checks/tests/links.rs` with:

```rust
use std::fs;
use weforge_commons_checks::{OrFail, documents, links, read, relative, root};

#[test]
fn every_relative_link_resolves() {
    let root = root();
    let mut count = 0;
    for path in documents(&root) {
        let text = read(&root, &path).or_fail();
        for target in links(&text) {
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let without_anchor = target
                .split_once('#')
                .map_or(target.as_str(), |(file, _)| file);
            let resolved = path.parent().unwrap_or(&root).join(without_anchor);
            assert!(
                resolved.exists(),
                "{}: missing {target}",
                relative(&root, &path)
            );
            count += 1;
        }
    }
    assert!(count > 0, "no documentation link was checked");
}

#[test]
fn documents_are_found_without_git() {
    let tree = tempfile::tempdir().unwrap();
    let base = tree.path();
    for name in [
        "README.md",
        "docs/guide.md",
        "target/skipped.md",
        ".beads/skipped.md",
    ] {
        let path = base.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "text\n").unwrap();
    }
    fs::write(base.join("notes.txt"), "text\n").unwrap();
    assert!(!base.join(".git").exists());
    assert_eq!(
        documents(base),
        vec![base.join("README.md"), base.join("docs/guide.md")]
    );
}

#[test]
fn links_leave_out_code_spans_and_fences() {
    let text = "[a](one.md) `[b](two.md)`\n```\n[c](three.md)\n```\n~~~\n[d](four.md)\n~~~\n[e](five.md#x)\n";
    assert_eq!(links(text), vec!["one.md", "five.md#x"]);
}

#[test]
fn a_file_that_is_not_utf8_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir_all(tree.path().join("docs")).unwrap();
    fs::write(tree.path().join("docs/notes.md"), [0xFF_u8]).unwrap();
    assert_eq!(
        read(tree.path(), "docs/notes.md"),
        Err("docs/notes.md: the file is not UTF-8 text".to_string())
    );
}

#[test]
fn a_file_that_cannot_be_read_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    let message = read(tree.path(), "docs/absent.md").expect_err("docs/absent.md does not exist");
    // What follows the path is the operating system's account of the error.
    assert!(
        message.starts_with("docs/absent.md: ") && message.len() > "docs/absent.md: ".len(),
        "{message}"
    );
}
```

- [ ] **Step 4: Run them, to see them fail.**

Run: `cargo test --test links`
Expected: the build fails with `error[E0432]: unresolved imports` for `weforge_commons_checks::OrFail`, `weforge_commons_checks::read` and `weforge_commons_checks::relative`.

- [ ] **Step 5: Write the implementation in `checks/src/lib.rs`.**

Replace the opening comment, the file's first three lines, with:

```rust
//! The repository check of weforge-commons: the decision records, the documentation links,
//! the README's tables and the planning conventions. It walks the tree from the crate's
//! parent directory and never calls git, so it runs wherever the tree is copied to.
//!
//! Each input is parsed once, by a function that returns the parsed value or a message that
//! begins with the path of the file it concerns, relative to the root, and names the defect. A
//! test fails with such a message through [`OrFail`].
```

After the line `pub type Table = (Vec<String>, Vec<BTreeMap<String, String>>);`, add:

```rust
/// How a test fails with a parsing function's message: it panics with the message as written.
/// `unwrap` would print `called Result::unwrap()` before the message, and a test that returned
/// the result would print it quoted and escaped, after `Error:`.
pub trait OrFail<T> {
    fn or_fail(self) -> T;
}

impl<T> OrFail<T> for Result<T, String> {
    #[track_caller]
    fn or_fail(self) -> T {
        match self {
            Ok(value) => value,
            Err(message) => panic!("{message}"),
        }
    }
}
```

After the function `root()`, add:

```rust
/// A path as a message writes it: relative to the root, `.` for the root itself, and whole when
/// it lies outside the root.
pub fn relative(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(inner) if inner.as_os_str().is_empty() => ".".to_string(),
        Ok(inner) => inner.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

/// The text of a file, given relative to the root or under it; or a message that begins with
/// its path relative to the root and goes on with the operating system's error, or says that
/// the file is not UTF-8 text.
pub fn read(root: &Path, path: impl AsRef<Path>) -> Result<String, String> {
    let path = root.join(path);
    let name = relative(root, &path);
    let bytes = fs::read(&path).map_err(|error| format!("{name}: {error}"))?;
    String::from_utf8(bytes).map_err(|_| format!("{name}: the file is not UTF-8 text"))
}
```

- [ ] **Step 6: Run the gates.**

```bash
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expected: `cargo fmt --check` prints nothing, clippy finishes without a warning, and `cargo test` reports `test result: ok.` for each file: 5 passed in `links`, 13 in `planning`, 4 in `readme`, 6 in `records`.

- [ ] **Step 7: Commit, and point the branch at the commit.**

```bash
git add checks/src/lib.rs checks/tests/links.rs docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md docs/superpowers/plans/2026-11-05-commons-check-hardening.md
git commit -m "Read every file through one function, and carry the change's spec and plan"
git branch --force commons-check-hardening HEAD
git log -1 --format=%s commons-check-hardening
```

Expected: the last command prints the commit's subject.

### Task 2: The walk follows the tree's .gitignore files

**Files:**
- Modify: `checks/Cargo.toml` (`[dependencies]`), and `Cargo.lock`, which `cargo` writes
- Modify: `checks/src/lib.rs` (the opening comment's first paragraph; `use ignore::WalkBuilder;`; `walk()`, `documents()` and `records()` replaced, `walk_error()` added)
- Test: `checks/tests/links.rs` (the whole file), `checks/tests/records.rs` (one import, `adrs()`, one new test), `checks/tests/readme.rs` (one import, the order test's call)

**Requirements:** REQ-012, REQ-013 and REQ-014; REQ-001 and REQ-003 for the walk's errors and its one parse; REQ-016 for the walk's five new tests; the input "A broken link in `.github/guide.md`". Acceptance criteria 4 and 6.

**Produces:**

```rust
pub fn documents(root: &Path) -> Result<Vec<PathBuf>, String>;
pub fn records(root: &Path) -> Result<Vec<PathBuf>, String>;
```

- [ ] **Step 1: Begin from the branch.**

```bash
git switch --detach commons-check-hardening
git log -1 --format=%s
```

Expected: `Read every file through one function, and carry the change's spec and plan`.

- [ ] **Step 2: Write the failing tests.** Replace `checks/tests/links.rs` with:

```rust
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use weforge_commons_checks::{OrFail, documents, links, read, records, relative, root};

/// A temporary tree holding the files, each with its text.
fn tree_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    tree
}

#[test]
fn every_relative_link_resolves() {
    let root = root();
    let mut count = 0;
    for path in documents(&root).or_fail() {
        let text = read(&root, &path).or_fail();
        for target in links(&text) {
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let without_anchor = target
                .split_once('#')
                .map_or(target.as_str(), |(file, _)| file);
            let resolved = path.parent().unwrap_or(&root).join(without_anchor);
            assert!(
                resolved.exists(),
                "{}: missing {target}",
                relative(&root, &path)
            );
            count += 1;
        }
    }
    assert!(count > 0, "no documentation link was checked");
}

#[test]
fn documents_are_found_without_git() {
    let tree = tree_with(&[
        (".gitignore", "target/\n.beads/\n"),
        ("README.md", "text\n"),
        ("docs/guide.md", "text\n"),
        ("target/skipped.md", "text\n"),
        (".beads/skipped.md", "text\n"),
        ("notes.txt", "text\n"),
    ]);
    let base = tree.path();
    assert!(!base.join(".git").exists());
    assert_eq!(
        documents(base),
        Ok(vec![base.join("README.md"), base.join("docs/guide.md")])
    );
}

#[test]
fn links_leave_out_code_spans_and_fences() {
    let text = "[a](one.md) `[b](two.md)`\n```\n[c](three.md)\n```\n~~~\n[d](four.md)\n~~~\n[e](five.md#x)\n";
    assert_eq!(links(text), vec!["one.md", "five.md#x"]);
}

#[test]
fn a_file_that_is_not_utf8_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir_all(tree.path().join("docs")).unwrap();
    fs::write(tree.path().join("docs/notes.md"), [0xFF_u8]).unwrap();
    assert_eq!(
        read(tree.path(), "docs/notes.md"),
        Err("docs/notes.md: the file is not UTF-8 text".to_string())
    );
}

#[test]
fn a_file_that_cannot_be_read_fails_with_its_path() {
    let tree = tempfile::tempdir().unwrap();
    let message = read(tree.path(), "docs/absent.md").expect_err("docs/absent.md does not exist");
    // What follows the path is the operating system's account of the error.
    assert!(
        message.starts_with("docs/absent.md: ") && message.len() > "docs/absent.md: ".len(),
        "{message}"
    );
}

#[test]
fn the_walk_follows_the_gitignore_files_of_the_tree() {
    let tree = tree_with(&[
        (".gitignore", "target/\n.beads/\n"),
        ("docs/.gitignore", "drafts/\n"),
        ("README.md", "text\n"),
        ("docs/guide.md", "text\n"),
        (".github/guide.md", "text\n"),
        (".git/skipped.md", "text\n"),
        ("docs/.git/skipped.md", "text\n"),
        ("target/skipped.md", "text\n"),
        (".beads/skipped.md", "text\n"),
        ("docs/drafts/skipped.md", "text\n"),
    ]);
    let base = tree.path();
    symlink("..", base.join("docs/loop")).unwrap();
    symlink("../README.md", base.join("docs/linked.md")).unwrap();
    assert_eq!(
        documents(base),
        Ok(vec![
            base.join(".github/guide.md"),
            base.join("README.md"),
            base.join("docs/guide.md"),
        ])
    );
}

#[test]
fn the_walk_applies_no_other_source_of_ignore_rules() {
    // Each source sits where it would take effect if the walk applied it. The `.gitignore`
    // above the root also holds `[z-a]`, which the crate cannot parse, so the walk fails if it
    // so much as reads that file.
    let outer = tree_with(&[
        (".gitignore", "*.md\n[z-a]\n"),
        ("tree/.git/info/exclude", "docs/guide.md\n"),
        ("tree/.ignore", "README.md\n"),
        ("tree/README.md", "text\n"),
        ("tree/docs/guide.md", "text\n"),
    ]);
    let base = outer.path().join("tree");
    assert_eq!(
        documents(&base),
        Ok(vec![base.join("README.md"), base.join("docs/guide.md")])
    );
}

#[test]
fn a_gitignore_the_walk_cannot_parse_fails_both_walks() {
    // `[z-a]` is a range that runs backwards, which the crate rejects. It would read a lone `[`
    // as itself, without an error.
    let tree = tree_with(&[(".gitignore", "[z-a]\n"), ("README.md", "text\n")]);
    for found in [documents(tree.path()), records(tree.path())] {
        let message = found.expect_err("the walk reports the pattern");
        assert!(message.starts_with(".gitignore: "), "{message}");
    }
}

#[test]
fn a_directory_the_walk_cannot_read_fails_both_walks() {
    let tree = tree_with(&[("README.md", "text\n"), ("docs/locked/guide.md", "text\n")]);
    let locked = tree.path().join("docs/locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // The mode binds every account but root. Where the directory stays readable the test cannot
    // make the error and asserts nothing; compute runs the tests as an account other than root.
    let readable = fs::read_dir(&locked).is_ok();
    let found = [documents(tree.path()), records(tree.path())];
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return;
    }
    for found in found {
        let message = found.expect_err("the walk reports the directory");
        assert!(message.starts_with("docs/locked: "), "{message}");
    }
}
```

In `checks/tests/records.rs`, replace `use weforge_commons_checks::{first_word, records, root, sections};` with `use weforge_commons_checks::{OrFail, first_word, records, root, sections};`, replace `let found = records(&root);` in `adrs()` with `let found = records(&root).or_fail();`, and add at the end of the file:

```rust
#[test]
fn records_are_the_files_under_docs_adr_that_the_walk_reads() {
    let tree = tempfile::tempdir().unwrap();
    for (name, text) in [
        (".gitignore", "docs/adr/drafts/\n"),
        ("docs/adr/0001-x.md", "text\n"),
        ("docs/adr/notes.txt", "text\n"),
        ("docs/adr/sub/0002-y.md", "text\n"),
        ("docs/adr/drafts/0003-z.md", "text\n"),
    ] {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // The root is reached through `docs/..`, as root() is through `checks/..`, so the root's
    // anchored pattern must match through that component.
    let root = tree.path().join("docs").join("..");
    assert_eq!(
        records(&root),
        Ok(vec![
            root.join("docs/adr/0001-x.md"),
            root.join("docs/adr/notes.txt"),
            root.join("docs/adr/sub/0002-y.md"),
        ])
    );
}
```

In `checks/tests/readme.rs`, replace `use weforge_commons_checks::{NONE_YET, first_word, links, records, root, sections, tables};` with:

```rust
use weforge_commons_checks::{
    NONE_YET, OrFail, first_word, links, records, root, sections, tables,
};
```

and in `the_decisions_table_lists_every_record_newest_first` replace `let mut expected = records(&root());` with `let mut expected = records(&root()).or_fail();`.

- [ ] **Step 3: Run them, to see them fail.**

Run: `cargo test`
Expected: the build fails. `cargo` stops at the first test file that does not compile, with errors such as ``error[E0599]: no method named `or_fail` found for struct `Vec<PathBuf>` in the current scope`` where a test calls `documents()` or `records()`, and ``error[E0277]: can't compare `Vec<PathBuf>` with `Result<Vec<PathBuf>, _>` `` where it compares their result with `Ok(…)`.

- [ ] **Step 4: Write the implementation.**

In `checks/Cargo.toml`, make the dependencies:

```toml
[dependencies]
ignore = "0.4.34"
regex = "1"
```

In `checks/src/lib.rs`, replace the opening comment's first paragraph, its first three lines, so that the comment reads:

```rust
//! The repository check of weforge-commons: the decision records, the documentation links,
//! the README's tables and the planning conventions.
//!
//! The check reads the files that the tree's own `.gitignore` files do not ignore, dot
//! directories included, so the rule for which files it reads lives in one place, the
//! `.gitignore` the repository already keeps for git, and the check carries no second list. It
//! reads them without calling git, walking the tree from the crate's parent directory, so it
//! runs wherever the tree is copied to.
//!
//! Each input is parsed once, by a function that returns the parsed value or a message that
//! begins with the path of the file it concerns, relative to the root, and names the defect. A
//! test fails with such a message through [`OrFail`].
```

Add `use ignore::WalkBuilder;` above `use regex::Regex;`. Then replace everything from `fn walk(directory: &Path, found: &mut Vec<PathBuf>, keep: &dyn Fn(&Path) -> bool) {` to the end of `records()`, the two functions' comments included, with:

```rust
/// Every file of the tree that its own `.gitignore` files do not ignore, sorted; or a message
/// that begins with the path of the first error the walk reports, relative to the root.
///
/// Each `.gitignore` applies to the directory that holds it and the directories below, as git
/// applies it, whether or not a `.git` directory is present. The walk names `.gitignore` as a
/// custom ignore file instead of reading it as git's, which would apply it only inside a
/// repository and would read the `.gitignore` of every directory above the root. No other
/// source of ignore rules applies: not `.ignore` files, `.git/info/exclude`, the user's global
/// excludes or any ignore file above the root. Hidden files and directories are read, but never
/// a directory named `.git`, and no symbolic link is followed or listed.
fn walk(root: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = WalkBuilder::new(root)
        .hidden(false)
        .parents(false)
        .ignore(false)
        .git_ignore(false)
        .git_global(false)
        .git_exclude(false)
        .add_custom_ignore_filename(".gitignore")
        .follow_links(false)
        .filter_entry(|entry| entry.file_name() != ".git")
        .build();
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| walk_error(root, &error))?;
        if let Some(error) = entry.error() {
            return Err(walk_error(root, error));
        }
        if entry.file_type().is_some_and(|kind| kind.is_file()) {
            found.push(entry.into_path());
        }
    }
    found.sort();
    Ok(found)
}

/// A walk error as a message: the path it concerns, relative to the root, then the error. The
/// crate gives the path in a `WithPath` around the error, which may hold a `WithDepth`, and puts
/// several errors of one ignore file in a `Partial`; an error with no path is put on the root.
fn walk_error(root: &Path, error: &ignore::Error) -> String {
    match error {
        ignore::Error::WithPath { path, err } => format!("{}: {err}", relative(root, path)),
        ignore::Error::WithDepth { err, .. } => walk_error(root, err),
        ignore::Error::Partial(errors) => match errors.first() {
            Some(first) => walk_error(root, first),
            None => format!("{}: {error}", relative(root, root)),
        },
        _ => format!("{}: {error}", relative(root, root)),
    }
}

/// Every Markdown document of the tree, sorted: each `*.md` file the walk reads. The walk reads
/// the files that the tree's own `.gitignore` files do not ignore, dot directories included, so
/// the rule for which documents are checked lives in the `.gitignore` the repository already
/// keeps for git, and the check carries no second list. It reads them without calling git, so
/// the check runs wherever the tree is copied to. It never enters `.git` and follows no
/// symbolic link.
pub fn documents(root: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(walk(root)?
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect())
}

/// The decision records, oldest first: every file the walk reads under `docs/adr/`, at any
/// depth, so that the naming test sees a misnamed or misplaced one.
pub fn records(root: &Path) -> Result<Vec<PathBuf>, String> {
    let directory = root.join(ADR_DIRECTORY);
    Ok(walk(root)?
        .into_iter()
        .filter(|path| path.starts_with(&directory))
        .collect())
}
```

- [ ] **Step 5: Run the gates, and check the lock.**

```bash
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
grep -A1 '^name = "ignore"$' Cargo.lock
```

Expected: `cargo fmt --check` prints nothing, clippy finishes without a warning, `cargo test` reports 9 passed in `links`, 13 in `planning`, 4 in `readme` and 7 in `records`, and the grep prints `version = "0.4.34"`. If it prints a later version, run `cargo update -p ignore --precise 0.4.34` and the gates again.

- [ ] **Step 6: Commit, and point the branch at the commit.**

```bash
git add checks/Cargo.toml Cargo.lock checks/src/lib.rs checks/tests/links.rs checks/tests/records.rs checks/tests/readme.rs
git commit -m "Walk the files that the tree's .gitignore files do not ignore"
git branch --force commons-check-hardening HEAD
git log -1 --format=%s commons-check-hardening
```

Expected: the last command prints the commit's subject.

### Task 3: The planning section may come last

**Files:**
- Test: `checks/tests/planning.rs` (the parse `planning()` lives in this test file)

**Requirements:** REQ-011; REQ-001 and REQ-003 for its message and its parse; REQ-002 for the read of `CONTRIBUTING.md`; REQ-016 for two tests. Acceptance criterion 2 for the input "The planning section last in `CONTRIBUTING.md`".

- [ ] **Step 1: Begin from the branch.**

```bash
git switch --detach commons-check-hardening
git log -1 --format=%s
```

Expected: `Walk the files that the tree's .gitignore files do not ignore`.

- [ ] **Step 2: Write the failing tests.** Add at the end of `checks/tests/planning.rs`:

```rust
#[test]
fn test_the_planning_section_may_come_last() {
    let middle = "# Contributing\n\n## How WeForge is planned\n\nbd ready\n\n## Next\n\nOther.\n";
    assert_eq!(
        planning(middle),
        Ok("## How WeForge is planned bd ready".to_string())
    );
    let last = "# Contributing\n\n## Earlier\n\nOther.\n\n## How WeForge is planned\n\nbd ready\n";
    assert_eq!(
        planning(last),
        Ok("## How WeForge is planned bd ready".to_string())
    );
}

#[test]
fn test_a_missing_planning_section_fails_with_its_message() {
    assert_eq!(
        planning("# Contributing\n\n## Other\n\nText.\n"),
        Err("CONTRIBUTING.md: the section '## How WeForge is planned' is missing".to_string())
    );
}
```

- [ ] **Step 3: Run them, to see them fail.**

Run: `cargo test --test planning`
Expected: the build fails with `error[E0061]: this function takes 0 arguments but 1 argument was supplied` at the three new calls of `planning`, and with ``error[E0277]: can't compare `String` with `Result<…>` `` where the tests compare its result.

- [ ] **Step 4: Write the implementation.** `planning()` takes text and returns the section or the message, `contributing()` reads through `read()`, and the twelve tests that read the section call `section()`. Replace `checks/tests/planning.rs` with:

```rust
//! Tests for CONTRIBUTING.md's planning conventions, which .beads/PRIME.md carried until the Gas City pilot.
use regex::Regex;
use weforge_commons_checks::{OrFail, read, root};

fn contributing() -> String {
    read(&root(), "CONTRIBUTING.md").or_fail()
}

/// The section 'How WeForge is planned' of the text, from its heading to the next line that
/// begins with `## `, or to the end of the text when none follows, its whitespace collapsed.
fn planning(text: &str) -> Result<String, String> {
    let start = text
        .find("## How WeForge is planned")
        .ok_or("CONTRIBUTING.md: the section '## How WeForge is planned' is missing")?;
    let section = &text[start..];
    let end = section[1..]
        .find("\n## ")
        .map_or(section.len(), |next| next + 1);
    Ok(section[..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" "))
}

/// The planning section of this repository's CONTRIBUTING.md.
fn section() -> String {
    planning(&contributing()).or_fail()
}

fn assert_in(needle: &str, haystack: &str) {
    assert!(haystack.contains(needle), "{needle:?} not found");
}

#[test]
fn test_the_planning_section_names_the_moments() {
    let text = section();
    for phrase in [
        "bd list --label <slug> -t epic --no-parent",
        "bd ready",
        "--exclude-type epic",
        "--claim",
        "bd close",
        "discovered-from",
        "bd sync",
        "P0",
        "P4",
        "slug",
    ] {
        assert_in(phrase, &text);
    }
}

#[test]
fn test_a_session_works_its_own_repository_s_part() {
    let text = section();
    assert_in("bd list --label <slug> --label member:<repository>", &text);
    assert_in("bd ready --parent <part> --exclude-type epic", &text);
}

#[test]
fn test_a_bead_that_answers_an_issue_names_it() {
    assert_in("--external-ref", &contributing());
}

#[test]
fn test_the_epic_is_written_in_the_city_s_scope() {
    assert_in(
        r#"gc bd --city ~/cities/weforge create "<title>" -t epic"#,
        &section(),
    );
}

/// An edge across scopes gates nothing, and a part in a rig has no parent to inherit the slug from.
#[test]
fn test_a_part_in_a_rig_carries_the_slug_without_a_parent() {
    assert_in(
        r#"bd create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<"#,
        &section(),
    );
}

#[test]
fn test_a_session_outside_a_rig_names_the_city() {
    assert_in("gc bd --city ~/cities/weforge", &section());
}

/// bd defaults a new bead to P2, which here means planned and next.
#[test]
fn test_every_create_command_gives_its_priority() {
    let creates = Regex::new(r#"`([^`]*\bcreate "[^`]*)`"#).unwrap();
    let priority = Regex::new(r"-p (<N>|\d)").unwrap();
    let text = section();
    let commands: Vec<&str> = creates
        .captures_iter(&text)
        .map(|c| c.get(1).unwrap().as_str())
        .collect();
    assert!(!commands.is_empty());
    for command in commands {
        assert!(priority.is_match(command), "{command}");
    }
}

#[test]
fn test_a_part_carries_its_own_specification() {
    let pattern = Regex::new(r#"-l member:<repository> -p <N> -d "<"#).unwrap();
    assert!(pattern.is_match(&section()));
}

/// bd list stops at 50 rows and -s open,in_progress skips blocked and deferred beads.
#[test]
fn test_the_priority_move_reaches_every_open_bead() {
    let text = section();
    assert_in("bd list --label <slug> -n 0 --json", &text);
    assert!(!text.contains("-s open,in_progress"));
}

#[test]
fn test_the_slot_cap_counts_changes_not_parts() {
    assert_in("at most two changes", &section());
}

#[test]
fn test_the_change_s_own_discovered_work_goes_beneath_its_part() {
    assert_in(
        r#"bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>"#,
        &section(),
    );
}

/// bd refuses to close a bead with open children, and a part's last task may be no patch.
#[test]
fn test_a_part_closes_with_its_last_task_after_its_patch_merges() {
    let text = section();
    assert_in(
        "once its patch has merged and the last task beneath it is closed",
        &text,
    );
    assert_in("whoever closes that task", &text);
}

/// A migrated epic carries retired issues that are closed already.
#[test]
fn test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers() {
    assert_in(
        "closes the issues the epic itself answers that are still open",
        &section(),
    );
}

#[test]
fn test_the_planning_section_may_come_last() {
    let middle = "# Contributing\n\n## How WeForge is planned\n\nbd ready\n\n## Next\n\nOther.\n";
    assert_eq!(
        planning(middle),
        Ok("## How WeForge is planned bd ready".to_string())
    );
    let last = "# Contributing\n\n## Earlier\n\nOther.\n\n## How WeForge is planned\n\nbd ready\n";
    assert_eq!(
        planning(last),
        Ok("## How WeForge is planned bd ready".to_string())
    );
}

#[test]
fn test_a_missing_planning_section_fails_with_its_message() {
    assert_eq!(
        planning("# Contributing\n\n## Other\n\nText.\n"),
        Err("CONTRIBUTING.md: the section '## How WeForge is planned' is missing".to_string())
    );
}
```

- [ ] **Step 5: Run the gates.**

```bash
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expected: `cargo fmt --check` prints nothing, clippy finishes without a warning, and `cargo test` reports 9 passed in `links`, 15 in `planning`, 4 in `readme` and 7 in `records`.

- [ ] **Step 6: Commit, and point the branch at the commit.**

```bash
git add checks/tests/planning.rs
git commit -m "Let the planning section come last in CONTRIBUTING.md"
git branch --force commons-check-hardening HEAD
git log -1 --format=%s commons-check-hardening
```

Expected: the last command prints the commit's subject.

### Task 4: The README's tables are regular, and the Decisions table is read once

**Files:**
- Modify: `checks/src/lib.rs` (`LINK`; `tables()` replaced, with the private `cells()` and `table()`; `links()`)
- Test: `checks/tests/readme.rs` (the whole file; `decisions()` and `record_status()` live in it)

**Requirements:** REQ-005, REQ-006 and REQ-007; REQ-004 for `RID`; REQ-001, REQ-002 and REQ-003 for `readme.rs` and `tables()`; REQ-016 for ten tests. Acceptance criteria 2 for the README's six inputs, and 7.

**Produces:**

```rust
pub static LINK: LazyLock<Regex>; // captures a link's text, then its target
pub fn tables(file: &str, heading: &str, section: &[String]) -> Result<Vec<Table>, String>;
```

- [ ] **Step 1: Begin from the branch.**

```bash
git switch --detach commons-check-hardening
git log -1 --format=%s
```

Expected: `Let the planning section come last in CONTRIBUTING.md`.

- [ ] **Step 2: Write the failing tests.** Replace `checks/tests/readme.rs` with:

```rust
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use weforge_commons_checks::{
    LINK, NONE_YET, OrFail, RID, first_word, links, read, records, relative, root, sections, tables,
};

/// A row of the Decisions table: the record's number, which is the link text of its ADR cell,
/// the record that cell links, relative to the root, and its Status cell.
#[derive(Debug, PartialEq)]
struct Decision {
    number: String,
    record: PathBuf,
    status: String,
}

fn readme() -> String {
    read(&root(), "README.md").or_fail()
}

/// The rows of the README's Decisions table, once its columns are ADR | Title | Status and each
/// ADR cell links one record; otherwise the message that names the rule the table breaks.
fn decisions(readme: &str) -> Result<Vec<Decision>, String> {
    let mut found = Vec::new();
    for (heading, lines) in sections(readme, "## ") {
        if heading == "Decisions" {
            found.extend(tables("README.md", &heading, &lines)?);
        }
    }
    let Some((columns, rows)) = found.into_iter().next() else {
        return Err("README.md: '## Decisions' has no table with a header separator".to_string());
    };
    if columns != ["ADR", "Title", "Status"] {
        return Err(
            "README.md: the '## Decisions' table has the columns ADR | Title | Status".to_string(),
        );
    }
    rows.iter()
        .map(|row| {
            let cell = row.get("ADR").map_or("", String::as_str);
            let targets = links(cell);
            let [target] = targets.as_slice() else {
                return Err(format!(
                    "README.md: Decisions row {cell:?} must link its record"
                ));
            };
            let number = LINK
                .captures(cell)
                .and_then(|link| link.get(1))
                .map_or(cell, |text| text.as_str());
            Ok(Decision {
                number: number.to_string(),
                record: PathBuf::from(target),
                status: row.get("Status").cloned().unwrap_or_default(),
            })
        })
        .collect()
}

/// The first word of the Status section of the record a Decisions row links; or the message
/// that the record does not exist or has no Status section. Existence is checked first, since
/// reading a missing record would fail with the operating system's error instead.
fn record_status(root: &Path, decision: &Decision) -> Result<String, String> {
    let row = format!(
        "README.md: '## Decisions' row {:?} links {}",
        decision.number,
        decision.record.display()
    );
    let path = root.join(&decision.record);
    if !path.exists() {
        return Err(format!("{row}, which does not exist"));
    }
    let text = read(root, &path)?;
    sections(&text, "## ")
        .iter()
        .find(|(heading, _)| heading == "Status")
        .map(|(_, lines)| first_word(lines))
        .ok_or_else(|| format!("{row}, which has no '## Status' section"))
}

#[test]
fn every_repository_row_carries_a_rad_id_or_none_yet() {
    let mut count = 0;
    for (heading, lines) in sections(&readme(), "## ") {
        for (columns, rows) in tables("README.md", &heading, &lines).or_fail() {
            if !columns.iter().any(|c| c == "RID") {
                continue;
            }
            for row in rows {
                let cell = row.get("RID").map(String::as_str).unwrap_or("");
                assert!(
                    cell == NONE_YET || RID.is_match(cell),
                    "README.md: '## {heading}' row {:?} carries no rad:z ID",
                    row[&columns[0]]
                );
                count += 1;
            }
        }
    }
    assert!(count > 0, "no repository row was checked");
}

#[test]
fn the_decisions_table_has_the_three_columns() {
    // decisions() returns the table only once its columns are ADR | Title | Status.
    decisions(&readme()).or_fail();
}

#[test]
fn the_decisions_table_lists_every_record_newest_first() {
    let root = root();
    let listed: Vec<PathBuf> = decisions(&readme())
        .or_fail()
        .into_iter()
        .map(|decision| root.join(decision.record))
        .collect();
    let mut expected = records(&root).or_fail();
    expected.reverse();
    let names = |paths: &[PathBuf]| {
        paths
            .iter()
            .map(|path| relative(&root, path))
            .collect::<Vec<_>>()
    };
    assert!(
        listed == expected,
        "README.md: the Decisions table must list every record in docs/adr, newest first\n  left: {:?}\n right: {:?}",
        names(&listed),
        names(&expected)
    );
}

#[test]
fn each_decisions_row_says_the_records_status() {
    let root = root();
    for decision in decisions(&readme()).or_fail() {
        let status = record_status(&root, &decision).or_fail();
        assert!(
            decision.status == status,
            "README.md: the Decisions row for {} disagrees with the record\n  left: {:?}\n right: {status:?}",
            decision.record.display(),
            decision.status
        );
    }
}

/// The lines of a section, as sections() gives them.
fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// A README whose Decisions table has the header and the one row.
fn readme_with(header: &str, row: &str) -> String {
    format!("# README\n\n## Decisions\n\n{header}\n| --- | --- | --- |\n{row}\n")
}

/// The one row of a Decisions table whose ADR cell is the cell.
fn decision(cell: &str) -> Decision {
    let readme = readme_with(
        "| ADR | Title | Status |",
        &format!("| {cell} | Title | Accepted |"),
    );
    decisions(&readme)
        .or_fail()
        .into_iter()
        .next()
        .expect("the table has one row")
}

#[test]
fn a_regular_table_is_read_as_its_columns_and_rows() {
    let found = tables(
        "README.md",
        "Not members",
        &lines("Text.\n\n| Repository | RID |\n| --- | --- |\n| vane | none yet |\n\nText.\n"),
    );
    let row: BTreeMap<String, String> = [("Repository", "vane"), ("RID", "none yet")]
        .into_iter()
        .map(|(column, cell)| (column.to_string(), cell.to_string()))
        .collect();
    assert_eq!(
        found,
        Ok(vec![(
            vec!["Repository".to_string(), "RID".to_string()],
            vec![row]
        )])
    );
}

#[test]
fn a_table_without_its_separator_row_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines("| Repository | RID |\n| weforge | none yet |\n")
        ),
        Err("README.md: '## Members' row \"Repository\" has no separator row under it".to_string())
    );
}

#[test]
fn a_block_of_one_line_fails_as_a_table_without_its_separator_row() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines("Text.\n\n| weforge |\n\nText.\n")
        ),
        Err("README.md: '## Members' row \"weforge\" has no separator row under it".to_string())
    );
}

#[test]
fn a_row_with_fewer_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Not members",
            &lines("| Repository | Role | RID |\n| --- | --- | --- |\n| vane |\n")
        ),
        Err(
            "README.md: '## Not members' row \"vane\" has 1 cell where the header has 3"
                .to_string()
        )
    );
}

#[test]
fn a_row_with_more_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines(
                "| Repository | Role | Visibility | RID |\n| --- | --- | --- | --- |\n| weforge | Programs | public | none yet | extra |\n"
            )
        ),
        Err(
            "README.md: '## Members' row \"weforge\" has 5 cells where the header has 4"
                .to_string()
        )
    );
}

#[test]
fn a_separator_row_with_fewer_cells_than_its_header_fails() {
    assert_eq!(
        tables(
            "README.md",
            "Members",
            &lines(
                "| Repository | Role | Visibility | RID |\n| --- | --- | --- |\n| weforge | Programs | public | none yet |\n"
            )
        ),
        Err("README.md: '## Members' row \"---\" has 3 cells where the header has 4".to_string())
    );
}

#[test]
fn a_decisions_header_without_adr_fails_with_the_columns_message() {
    assert_eq!(
        decisions(&readme_with(
            "| Number | Title | Status |",
            "| [0014](docs/adr/0014-x.md) | Title | Accepted |"
        )),
        Err("README.md: the '## Decisions' table has the columns ADR | Title | Status".to_string())
    );
}

#[test]
fn an_adr_cell_that_links_nothing_fails() {
    assert_eq!(
        decisions(&readme_with(
            "| ADR | Title | Status |",
            "| 0014 | Title | Accepted |"
        )),
        Err("README.md: Decisions row \"0014\" must link its record".to_string())
    );
}

#[test]
fn a_decisions_row_linking_a_missing_record_fails() {
    let tree = tempfile::tempdir().unwrap();
    assert_eq!(
        record_status(tree.path(), &decision("[0014](docs/adr/0014-missing.md)")),
        Err(
            "README.md: '## Decisions' row \"0014\" links docs/adr/0014-missing.md, which does not exist"
                .to_string()
        )
    );
}

#[test]
fn a_decisions_row_linking_a_record_without_status_fails() {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir_all(tree.path().join("docs/adr")).unwrap();
    fs::write(
        tree.path().join("docs/adr/0014-x.md"),
        "# 14. Title\n\nDate: 2026-11-05\n\n## Context\n\nText.\n",
    )
    .unwrap();
    assert_eq!(
        record_status(tree.path(), &decision("[0014](docs/adr/0014-x.md)")),
        Err(
            "README.md: '## Decisions' row \"0014\" links docs/adr/0014-x.md, which has no '## Status' section"
                .to_string()
        )
    );
}
```

- [ ] **Step 3: Run them, to see them fail.**

Run: `cargo test --test readme`
Expected: the build fails with `error[E0061]: this function takes 1 argument but 3 arguments were supplied` at each of the eight calls of `tables`, followed by `E0277` and `E0599` errors where the tests treat its result as a `Result`.

- [ ] **Step 4: Write the implementation in `checks/src/lib.rs`.**

Replace the definition of `LINK`, its two lines, with:

```rust
/// A Markdown link: its text, then its target.
pub static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]\n]+)\]\(([^)\s]+)\)").unwrap());
```

Replace `tables()`, from its comment `/// Each table in a section, as its columns and one map per row.` to its closing brace, with:

```rust
fn cells(row: &str) -> Vec<String> {
    row.trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// A block of lines that start with `|` as a table: a header row, a separator row of `|`, `-`,
/// `:` and spaces, and body rows, each row with as many cells as the header. Otherwise a
/// message that names the first row breaking that shape by its first cell, after `place`,
/// which names the file and the section.
fn table(place: &str, header: &str, rest: &[&str]) -> Result<Table, String> {
    let columns = cells(header);
    let row =
        |found: &[String]| format!("{place} row {:?}", found.first().map_or("", String::as_str));
    if !rest
        .first()
        .is_some_and(|line| line.chars().all(|c| "|-: ".contains(c)))
    {
        return Err(format!("{} has no separator row under it", row(&columns)));
    }
    let rows: Vec<Vec<String>> = rest.iter().copied().map(cells).collect();
    if let Some(odd) = rows.iter().find(|found| found.len() != columns.len()) {
        let unit = if odd.len() == 1 { "cell" } else { "cells" };
        return Err(format!(
            "{} has {} {unit} where the header has {}",
            row(odd),
            odd.len(),
            columns.len()
        ));
    }
    let body: Vec<BTreeMap<String, String>> = rows
        .into_iter()
        .skip(1)
        .map(|found| columns.iter().cloned().zip(found).collect())
        .collect();
    Ok((columns, body))
}

/// Each table in the section `## {heading}` of a file, as its columns and one map per row:
/// every block of consecutive lines that start with `|`. A block that is not a regular table
/// fails with a message that names the file, the section and the row.
pub fn tables(file: &str, heading: &str, section: &[String]) -> Result<Vec<Table>, String> {
    let place = format!("{file}: '## {heading}'");
    let mut found = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    for line in section.iter().map(String::as_str).chain([""]) {
        if line.starts_with('|') {
            block.push(line.trim());
        } else if let Some((header, rest)) = block.split_first() {
            found.push(table(&place, header, rest)?);
            block.clear();
        }
    }
    Ok(found)
}
```

In `links()`, replace `.map(|c| c[1].to_string())` with `.map(|c| c[2].to_string())`, since the target is now the second group.

- [ ] **Step 5: Run the gates.**

```bash
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expected: `cargo fmt --check` prints nothing, clippy finishes without a warning, and `cargo test` reports 9 passed in `links`, 15 in `planning`, 14 in `readme` and 7 in `records`.

- [ ] **Step 6: Commit, and point the branch at the commit.**

```bash
git add checks/src/lib.rs checks/tests/readme.rs
git commit -m "Read the README's tables whole, and its Decisions table once"
git branch --force commons-check-hardening HEAD
git log -1 --format=%s commons-check-hardening
```

Expected: the last command prints the commit's subject.

### Task 5: A record's number by one function, and dates that exist

**Files:**
- Modify: `checks/src/lib.rs` (`record_number()` and `is_date()` added after `first_word()`)
- Test: `checks/tests/records.rs` (the whole file)

**Requirements:** REQ-008, REQ-009 and REQ-010; REQ-004 for `ADR_NAME`, `ADR_TITLE`, `ADR_DATE`, `ADR_SECTIONS` and `ADR_DIRECTORY`; REQ-001, REQ-002 and REQ-003 for `records.rs` and the two parses; REQ-016 for four tests. Acceptance criteria 2 for the records' three inputs, 3, and 7.

**Produces:**

```rust
pub fn record_number(root: &Path, path: impl AsRef<Path>) -> Result<u32, String>;
pub fn is_date(value: &str) -> bool;
```

- [ ] **Step 1: Begin from the branch.**

```bash
git switch --detach commons-check-hardening
git log -1 --format=%s
```

Expected: `Read the README's tables whole, and its Decisions table once`.

- [ ] **Step 2: Write the failing tests.** Replace `checks/tests/records.rs` with:

```rust
use std::fs;
use std::path::{Path, PathBuf};
use weforge_commons_checks::{
    ADR_DATE, ADR_DIRECTORY, ADR_SECTIONS, ADR_TITLE, OrFail, first_word, is_date, read,
    record_number, records, relative, root, sections,
};

/// The decision records under the root, each with its text.
fn adrs(root: &Path) -> Vec<(PathBuf, String)> {
    assert!(root.join(ADR_DIRECTORY).is_dir(), "docs/adr is missing");
    let found = records(root).or_fail();
    assert!(!found.is_empty(), "docs/adr holds no decision records");
    found
        .into_iter()
        .map(|path| {
            let text = read(root, &path).or_fail();
            (path, text)
        })
        .collect()
}

/// A record's first line is `# N. Title`, N being the number of its file name. The title's
/// number is parsed before the two are compared, so one too large for `u32` makes a wrong first
/// line, not a panic.
fn opens_with_its_number(root: &Path, path: &Path, text: &str) -> Result<(), String> {
    let number = record_number(root, path)?;
    let first = text.lines().next().unwrap_or("");
    let titled = ADR_TITLE
        .captures(first)
        .and_then(|title| title.get(1))
        .is_some_and(|digits| digits.as_str().parse::<u32>() == Ok(number));
    if titled {
        Ok(())
    } else {
        Err(format!(
            "{}: the first line must be '# {number}. Title'",
            relative(root, path)
        ))
    }
}

/// A record holds a `Date: YYYY-MM-DD` line before its Status section, and its value is a date
/// that exists.
fn is_dated_before_its_status(root: &Path, path: &Path, text: &str) -> Result<(), String> {
    let name = relative(root, path);
    let status = text.find("\n## Status");
    let date = ADR_DATE
        .captures(text)
        .filter(|date| {
            date.get(0)
                .zip(status)
                .is_some_and(|(line, status)| line.start() < status)
        })
        .and_then(|date| date.get(1))
        .ok_or_else(|| format!("{name}: a 'Date: YYYY-MM-DD' line must come before ## Status"))?
        .as_str();
    if is_date(date) {
        Ok(())
    } else {
        Err(format!("{name}: {date} is not a date"))
    }
}

#[test]
fn every_record_is_named_nnnn_kebab_title_in_docs_adr() {
    let root = root();
    let directory = root.join(ADR_DIRECTORY);
    for (path, _) in adrs(&root) {
        record_number(&root, &path).or_fail();
        assert!(
            path.parent() == Some(directory.as_path()),
            "{}: a decision record is named docs/adr/NNNN-kebab-title.md",
            relative(&root, &path)
        );
    }
}

#[test]
fn every_record_opens_with_its_number_and_title() {
    let root = root();
    for (path, text) in adrs(&root) {
        opens_with_its_number(&root, &path, &text).or_fail();
    }
}

#[test]
fn every_record_has_the_four_sections_in_order() {
    let root = root();
    for (path, text) in adrs(&root) {
        let headings: Vec<&str> = text
            .lines()
            .filter(|line| line.starts_with("## "))
            .map(str::trim_end)
            .collect();
        assert!(
            headings == ADR_SECTIONS,
            "{}: the sections must be {}, in that order\n  left: {headings:?}\n right: {ADR_SECTIONS:?}",
            relative(&root, &path),
            ADR_SECTIONS.join(", ")
        );
    }
}

#[test]
fn every_record_is_dated_before_its_status() {
    let root = root();
    for (path, text) in adrs(&root) {
        is_dated_before_its_status(&root, &path, &text).or_fail();
    }
}

#[test]
fn every_record_has_a_status() {
    let root = root();
    for (path, text) in adrs(&root) {
        let found = sections(&text, "## ");
        let status = found.iter().find(|(heading, _)| heading == "Status");
        let word = status
            .map(|(_, lines)| first_word(lines))
            .unwrap_or_default();
        assert!(
            !word.is_empty(),
            "{}: the Status section is empty",
            relative(&root, &path)
        );
    }
}

#[test]
fn records_are_numbered_from_0001_without_gap_or_repeat() {
    let root = root();
    let numbers: Vec<u32> = adrs(&root)
        .iter()
        .map(|(path, _)| record_number(&root, path).or_fail())
        .collect();
    let expected: Vec<u32> = (1..=numbers.len() as u32).collect();
    assert_eq!(
        numbers, expected,
        "docs/adr must be numbered 0001 upward with no gap or repeat"
    );
}

#[test]
fn records_are_the_files_under_docs_adr_that_the_walk_reads() {
    let tree = tempfile::tempdir().unwrap();
    for (name, text) in [
        (".gitignore", "docs/adr/drafts/\n"),
        ("docs/adr/0001-x.md", "text\n"),
        ("docs/adr/notes.txt", "text\n"),
        ("docs/adr/sub/0002-y.md", "text\n"),
        ("docs/adr/drafts/0003-z.md", "text\n"),
    ] {
        let path = tree.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // The root is reached through `docs/..`, as root() is through `checks/..`, so the root's
    // anchored pattern must match through that component.
    let root = tree.path().join("docs").join("..");
    assert_eq!(
        records(&root),
        Ok(vec![
            root.join("docs/adr/0001-x.md"),
            root.join("docs/adr/notes.txt"),
            root.join("docs/adr/sub/0002-y.md"),
        ])
    );
}

#[test]
fn a_misnamed_record_fails_with_the_naming_message() {
    let root = Path::new("/tree");
    let message = "docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md";
    assert_eq!(
        record_number(root, "docs/adr/15-x.md"),
        Err(message.to_string())
    );
    // The title and numbering tests take the number through record_number(), so they fail the
    // same way.
    assert_eq!(
        opens_with_its_number(root, &root.join("docs/adr/15-x.md"), "# 15. Title\n"),
        Err(message.to_string())
    );
    // `\d` matches these Arabic-Indic digits, but their number does not parse.
    assert_eq!(
        record_number(root, "docs/adr/١٢٣٤-x.md"),
        Err(
            "docs/adr/١٢٣٤-x.md: a decision record is named docs/adr/NNNN-kebab-title.md"
                .to_string()
        )
    );
    assert_eq!(record_number(root, "docs/adr/0014-x.md"), Ok(14));
}

#[test]
fn a_title_number_too_large_for_u32_is_a_wrong_first_line() {
    let root = Path::new("/tree");
    let path = root.join("docs/adr/0001-x.md");
    assert_eq!(
        opens_with_its_number(root, &path, "# 99999999999. Title\n"),
        Err("docs/adr/0001-x.md: the first line must be '# 1. Title'".to_string())
    );
    assert_eq!(opens_with_its_number(root, &path, "# 1. Title\n"), Ok(()));
}

#[test]
fn the_date_rule_takes_the_dates_that_exist() {
    for date in ["0001-01-01", "2024-02-29", "2000-02-29", "2026-12-31"] {
        assert!(is_date(date), "{date} is a date");
    }
    // 2100 is not a leap year and 2000 is; there is no year 0. The last value is in Arabic-Indic
    // digits, which `\d` matches.
    for value in [
        "2026-02-30",
        "2026-04-31",
        "2025-02-29",
        "2100-02-29",
        "0000-01-01",
        "2026-13-01",
        "2026-00-01",
        "2026-01-00",
        "٢٠٢٦-٠١-٠١",
    ] {
        assert!(!is_date(value), "{value} is not a date");
    }
}

#[test]
fn a_record_dated_2026_02_30_fails() {
    let root = Path::new("/tree");
    let path = root.join("docs/adr/0001-x.md");
    assert_eq!(
        is_dated_before_its_status(
            root,
            &path,
            "# 1. Title\n\nDate: 2026-02-30\n\n## Status\n\nAccepted.\n"
        ),
        Err("docs/adr/0001-x.md: 2026-02-30 is not a date".to_string())
    );
    assert_eq!(
        is_dated_before_its_status(
            root,
            &path,
            "# 1. Title\n\nDate: 2026-11-05\n\n## Status\n\nAccepted.\n"
        ),
        Ok(())
    );
}
```

- [ ] **Step 3: Run them, to see them fail.**

Run: `cargo test --test records`
Expected: the build fails with `error[E0432]: unresolved imports` for `weforge_commons_checks::is_date` and `weforge_commons_checks::record_number`.

- [ ] **Step 4: Write the implementation.** Add at the end of `checks/src/lib.rs`, after `first_word()`:

```rust
/// The number in a decision record's file name, as `ADR_NAME` matches it; or the naming message.
/// The path is relative to the root or under it. `\d` matches any Unicode digit, so a name whose
/// number is not ASCII digits matches `ADR_NAME` but does not parse: it fails as misnamed.
pub fn record_number(root: &Path, path: impl AsRef<Path>) -> Result<u32, String> {
    let path = root.join(path);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    ADR_NAME
        .captures(&name)
        .and_then(|captures| captures.get(1))
        .and_then(|digits| digits.as_str().parse().ok())
        .ok_or_else(|| {
            format!(
                "{}: a decision record is named docs/adr/NNNN-kebab-title.md",
                relative(root, &path)
            )
        })
}

/// Whether a `YYYY-MM-DD` value is a date: a year from 0001 to 9999, a month from 01 to 12 and
/// a day from 01 to the length of that month, February having 29 days in a leap year and 28
/// otherwise. These are the dates Python's `date.fromisoformat` accepted. Any other value,
/// digits that are not ASCII included, is not a date; the value is split on `-`, never sliced.
pub fn is_date(value: &str) -> bool {
    let number = |part: Option<&str>, width: usize| {
        part.filter(|digits| {
            digits.len() == width && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
        .and_then(|digits| digits.parse::<u32>().ok())
    };
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) = (
        number(parts.next(), 4),
        number(parts.next(), 2),
        number(parts.next(), 2),
        parts.next(),
    ) else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let length = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    year >= 1 && (1..=length).contains(&day)
}
```

- [ ] **Step 5: Run the gates, and check that no test keeps a copy of `lib.rs`'s patterns or constants.**

```bash
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
grep -n 'Regex::new' checks/tests/readme.rs checks/tests/records.rs checks/tests/links.rs
grep -n 'join("docs/adr' checks/tests/*.rs
```

Expected: `cargo fmt --check` prints nothing, clippy finishes without a warning, `cargo test` reports 9 passed in `links`, 15 in `planning`, 14 in `readme` and 11 in `records`, and the first grep prints nothing. (`planning.rs` builds two patterns of its own, which `lib.rs` does not export.) The second grep prints these eight lines and nothing else:

```text
checks/tests/readme.rs:297:    fs::create_dir_all(tree.path().join("docs/adr")).unwrap();
checks/tests/readme.rs:299:        tree.path().join("docs/adr/0014-x.md"),
checks/tests/records.rs:163:            root.join("docs/adr/0001-x.md"),
checks/tests/records.rs:164:            root.join("docs/adr/notes.txt"),
checks/tests/records.rs:165:            root.join("docs/adr/sub/0002-y.md"),
checks/tests/records.rs:181:        opens_with_its_number(root, &root.join("docs/adr/15-x.md"), "# 15. Title\n"),
checks/tests/records.rs:198:    let path = root.join("docs/adr/0001-x.md");
checks/tests/records.rs:231:    let path = root.join("docs/adr/0001-x.md");
```

Each joins a path of a test's own tree, not of the repository: in `readme.rs`, from Task 4, the temporary tree of `a_decisions_row_linking_a_record_without_status_fails`; in `records.rs`, the temporary tree of `records_are_the_files_under_docs_adr_that_the_walk_reads` and the fake root `/tree`, never created, of `a_misnamed_record_fails_with_the_naming_message`, `a_title_number_too_large_for_u32_is_a_wrong_first_line` and `a_record_dated_2026_02_30_fails`. What REQ-004 removes is `docs/adr` spelled out where a test joins it to the repository's root, as `records.rs` did twice before this task; both joins now take `ADR_DIRECTORY`, and none of the eight lines is such a join.

- [ ] **Step 6: Commit, and point the branch at the commit.**

```bash
git add checks/src/lib.rs checks/tests/records.rs
git commit -m "Take a record's number by one function, and accept only dates that exist"
git branch --force commons-check-hardening HEAD
git log -1 --format=%s commons-check-hardening
```

Expected: the last command prints the commit's subject.

### Task 6: The evidence of today's failures and of this checkout's documents

**Files:**
- Create: `docs/evidence/2026-11-commons-check-hardening.md`

**Requirements:** REQ-015; REQ-018 for the evidence; REQ-017 for the gates and the test names. Acceptance criteria 1, 2 and 5, and 9 for the evidence.

The evidence is a document of the repository, as earlier changes' evidence is (`docs/evidence/2026-11-rust-shop.md`). It records what Steps 2 to 4 observe; a scratch directory outside the worktree holds what they build, and nothing of it is committed.

- [ ] **Step 1: Begin from the branch.**

```bash
git switch --detach commons-check-hardening
git log -1 --format=%s
```

Expected: `Take a record's number by one function, and accept only dates that exist`.

- [ ] **Step 2: Run the gates on the branch, and list the tests.**

```bash
git rev-parse --short HEAD
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --list 2>/dev/null | grep -c ': test$'
listed=$(cargo test -- --list 2>/dev/null | sed -n 's/: test$//p')
for name in every_relative_link_resolves documents_are_found_without_git links_leave_out_code_spans_and_fences \
  every_repository_row_carries_a_rad_id_or_none_yet the_decisions_table_has_the_three_columns \
  the_decisions_table_lists_every_record_newest_first each_decisions_row_says_the_records_status \
  every_record_is_named_nnnn_kebab_title_in_docs_adr every_record_opens_with_its_number_and_title \
  every_record_has_the_four_sections_in_order every_record_is_dated_before_its_status every_record_has_a_status \
  records_are_numbered_from_0001_without_gap_or_repeat test_the_planning_section_names_the_moments \
  test_a_session_works_its_own_repository_s_part test_a_bead_that_answers_an_issue_names_it \
  test_the_epic_is_written_in_the_city_s_scope test_a_part_in_a_rig_carries_the_slug_without_a_parent \
  test_a_session_outside_a_rig_names_the_city test_every_create_command_gives_its_priority \
  test_a_part_carries_its_own_specification test_the_priority_move_reaches_every_open_bead \
  test_the_slot_cap_counts_changes_not_parts test_the_change_s_own_discovered_work_goes_beneath_its_part \
  test_a_part_closes_with_its_last_task_after_its_patch_merges \
  test_the_epic_s_close_resolves_only_the_open_issues_the_epic_answers; do
  grep -qx "$name" <<< "$listed" || echo "missing: $name"
done
```

Expected: the gates pass with 9, 15, 14 and 11 tests in `links`, `planning`, `readme` and `records`, the count is `49`, and the loop over the 26 names the change found prints nothing. Keep the commit's short hash for the evidence.

- [ ] **Step 3: Reproduce each input of "What fails today" against the finished checks.** In bash (zsh treats `status` as read-only, so the function avoids the name), from the worktree's root:

```bash
W=$(git rev-parse --show-toplevel)
S=$(mktemp -d)
run() { # run <name> <command>: the input applied alone to a fresh copy of HEAD, then the tests
  local tree="$S/$1"
  mkdir -p "$tree" && git -C "$W" archive HEAD | tar -x -C "$tree"
  (cd "$tree" && eval "$2")
  (cd "$tree" && cargo test --no-fail-fast > "$S/$1.log" 2>&1)
  local exit_code=$?
  {
    echo "### $1 (exit $exit_code)"
    grep -E '^test .* \.\.\. FAILED$' "$S/$1.log"
    grep -A1 -E "^thread '[^']*'( \([0-9]+\))? panicked at" "$S/$1.log" | grep -vE "^thread |^--$"
    grep -E '^test result' "$S/$1.log" | awk '{p += $4; f += $6} END {print "passed " p ", failed " f}'
  } >> "$S/summary.txt"
  rm -rf "$tree"
}
run 00-baseline ':'
run 01-decisions-header "sed -i 's/^| ADR | Title | Status |\$/| Number | Title | Status |/' README.md"
run 02-missing-record "sed -i 's|(docs/adr/0014-weforge-writes-its-programs-in-rust.md)|(docs/adr/0014-missing.md)|' README.md"
run 03-record-without-status "sed -i 's|(docs/adr/0014-weforge-writes-its-programs-in-rust.md)|(CONTRIBUTING.md)|' README.md"
run 04-misnamed-record "cp docs/adr/0014-weforge-writes-its-programs-in-rust.md docs/adr/15-x.md"
run 05-title-overflow "sed -i '1s/.*/# 99999999999. Title/' docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md"
run 06-planning-last "awk '/^## How WeForge is planned/ { moving = 1 } moving && /^## / && !/^## How WeForge is planned/ { moving = 0 } moving { section = section \$0 \"\\n\"; next } { print } END { printf \"\\n%s\", section }' CONTRIBUTING.md > CONTRIBUTING.md.new && mv CONTRIBUTING.md.new CONTRIBUTING.md"
run 07-not-utf8 "printf '\\377' > docs/notes.md"
run 08-date-2026-02-30 "sed -i 's/^Date: .*/Date: 2026-02-30/' docs/adr/0014-weforge-writes-its-programs-in-rust.md"
run 09-date-0000-11-03 "sed -i 's/^Date: .*/Date: 0000-11-03/' docs/adr/0014-weforge-writes-its-programs-in-rust.md"
run 10-dot-directory-link "mkdir -p .github && printf '[guide](missing.md)\\n' > .github/guide.md"
run 11-members-separator "sed -i '/^| Repository | Role | Visibility | RID |\$/{n;d}' README.md"
run 12-fewer-cells "sed -i 's/^| vane | .*/| vane |/' README.md"
run 13-more-cells "sed -i 's/^\\(| weforge | .*\\)\$/\\1 extra |/' README.md"
cat "$S/summary.txt"
```

Expected, in the summary that the last line prints, which names each test that fails and gives the first line of each failure's message (the run made while this plan was written showed exactly these):

- `00-baseline`: exit 0; passed 49, failed 0.
- `01-decisions-header`: `each_decisions_row_says_the_records_status`, `the_decisions_table_has_the_three_columns` and `the_decisions_table_lists_every_record_newest_first` fail, each with `README.md: the '## Decisions' table has the columns ADR | Title | Status`; passed 46, failed 3.
- `02-missing-record`: `every_relative_link_resolves` fails with `README.md: missing docs/adr/0014-missing.md`, `each_decisions_row_says_the_records_status` with `README.md: '## Decisions' row "0014" links docs/adr/0014-missing.md, which does not exist`, and `the_decisions_table_lists_every_record_newest_first` with `README.md: the Decisions table must list every record in docs/adr, newest first`; passed 46, failed 3.
- `03-record-without-status`: `each_decisions_row_says_the_records_status` fails with `README.md: '## Decisions' row "0014" links CONTRIBUTING.md, which has no '## Status' section`, and `the_decisions_table_lists_every_record_newest_first` with `README.md: the Decisions table must list every record in docs/adr, newest first`; passed 47, failed 2.
- `04-misnamed-record`: `every_record_is_named_nnnn_kebab_title_in_docs_adr`, `every_record_opens_with_its_number_and_title` and `records_are_numbered_from_0001_without_gap_or_repeat` fail, each with `docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md`, and `the_decisions_table_lists_every_record_newest_first` with `README.md: the Decisions table must list every record in docs/adr, newest first`; passed 45, failed 4.
- `05-title-overflow`: `every_record_opens_with_its_number_and_title` fails with `docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md: the first line must be '# 1. Title'`; passed 48, failed 1.
- `06-planning-last`: exit 0; passed 49, failed 0.
- `07-not-utf8`: `every_relative_link_resolves` fails with `docs/notes.md: the file is not UTF-8 text`; passed 48, failed 1.
- `08-date-2026-02-30`: `every_record_is_dated_before_its_status` fails with `docs/adr/0014-weforge-writes-its-programs-in-rust.md: 2026-02-30 is not a date`; passed 48, failed 1.
- `09-date-0000-11-03`: `every_record_is_dated_before_its_status` fails with `docs/adr/0014-weforge-writes-its-programs-in-rust.md: 0000-11-03 is not a date`; passed 48, failed 1.
- `10-dot-directory-link`: `every_relative_link_resolves` fails with `.github/guide.md: missing missing.md`; passed 48, failed 1.
- `11-members-separator`: `every_repository_row_carries_a_rad_id_or_none_yet` fails with `README.md: '## Members' row "Repository" has no separator row under it`; passed 48, failed 1.
- `12-fewer-cells`: `every_repository_row_carries_a_rad_id_or_none_yet` fails with `README.md: '## Not members' row "vane" has 1 cell where the header has 3`; passed 48, failed 1.
- `13-more-cells`: `every_repository_row_carries_a_rad_id_or_none_yet` fails with `README.md: '## Members' row "weforge" has 5 cells where the header has 4`; passed 48, failed 1.

A summary that differs from this list is a finding: record what the run showed, in the evidence under "Where the plan was departed from", and do not change a test to make the two agree.

- [ ] **Step 4: Compare the old and the new walk on Babbie's checkout (REQ-015).** Copy the checkout at one moment, lay the branch's crate over the copy, and run a scratch comparison test in it:

```bash
W=$(git rev-parse --show-toplevel)
CHECKOUT=/var/home/pentaxis93/src/weforge-commons
SNAP=$(mktemp -d)
date -u +%Y-%m-%dT%H:%MZ
git -C "$CHECKOUT" rev-parse --short HEAD
git -C "$CHECKOUT" status --short
tar -C "$CHECKOUT" --exclude=./.git --exclude=./target -cf - . | tar -C "$SNAP" -xf -
rm -rf "$SNAP/checks"
git -C "$W" archive HEAD checks Cargo.toml Cargo.lock | tar -C "$SNAP" -xf -
```

Write `"$SNAP/checks/tests/compare.rs"`, which holds `main`'s walk of `0ac1e18` as it was:

```rust
//! The spec's REQ-015: `main`'s walk of `0ac1e18` and this change's walk list the same
//! documents of one state of the checkout. A scratch test, never committed.
use std::fs;
use std::path::{Path, PathBuf};
use weforge_commons_checks::{OrFail, documents, relative, root};

fn walk(directory: &Path, found: &mut Vec<PathBuf>, keep: &dyn Fn(&Path) -> bool) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.') && name != "target" && name != "worktrees" {
                walk(&path, found, keep);
            }
        } else if keep(&path) {
            found.push(path);
        }
    }
}

fn old_documents(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(root, &mut found, &|path| {
        path.extension().is_some_and(|extension| extension == "md")
    });
    found.sort();
    found
}

#[test]
fn the_old_and_the_new_walk_list_the_same_documents() {
    let root = root();
    let old = old_documents(&root);
    let new = documents(&root).or_fail();
    for path in &new {
        println!("{}", relative(&root, path));
    }
    println!("old walk: {} documents; new walk: {} documents", old.len(), new.len());
    println!(
        ".beads/README.md is present: {}",
        root.join(".beads/README.md").exists()
    );
    assert_eq!(old, new);
}
```

Then run it there:

```bash
cd "$SNAP" && cargo test --test compare -- --nocapture
cd "$W"
```

Expected: `test the_old_and_the_new_walk_list_the_same_documents ... ok`, after the list of documents and the lines `old walk: <N> documents; new walk: <N> documents` and `.beads/README.md is present: true`, and no `.beads/` path in the list. When this plan was written the preview listed 50 documents; the number grows with the build's artifacts. Keep the time, the checkout's commit, its untracked files and the count for the evidence. If the two lists differ, change neither walk to make them agree: write the difference into the evidence and stop with a blocker, since REQ-015 does not hold.

- [ ] **Step 5: Write the evidence.** Create `docs/evidence/2026-11-commons-check-hardening.md` from the template under "Appendix: the evidence document", at the end of this plan. Replace each `<…>` with what Steps 2 to 4 observed, and make each reproduction's bullet say what its summary in Step 3 showed.

- [ ] **Step 6: Run the gates again.** The walk now reads the evidence, and its two links must resolve.

```bash
grep -n '<[^>]*>' docs/evidence/2026-11-commons-check-hardening.md
grep -nE '\bw[cf]-[a-z0-9]+' docs/evidence/2026-11-commons-check-hardening.md
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expected: both greps print nothing, and the gates pass with 9, 15, 14 and 11 tests.

- [ ] **Step 7: Commit, and point the branch at the commit.**

```bash
git add docs/evidence/2026-11-commons-check-hardening.md
git commit -m "Record commons-check-hardening's evidence"
git branch --force commons-check-hardening HEAD
git log --format=%s origin/main..commons-check-hardening
```

Expected: the six subjects, newest first.

## Non-Goals

- Rust-shop's four deferred documentation findings: the `GC_SESSION_ID` paragraph in `AGENTS.md`, `CONTRIBUTING.md`'s CI sentence, the Sessions pointer that wraps `gc session new claude` across lines, and `.gitignore`'s citation of ADR 0014 for the Beads scope rule. The patch leaves them as they are.
- Reporting every problem in one run: each test still stops at its first failure.
- A Markdown parser. Tables and links stay line- and pattern-based, so an escaped `\|` in a cell still splits it.
- Rules of plausibility for dates, such as a date not in the future.
- `.git/info/exclude` and the user's global excludes: the walk's result depends on the tree alone. A test cannot set the global excludes without changing the user's configuration, so that one rule goes untested.
- Reporting a `.gitignore` that cannot be read, which the `ignore` crate passes over without an error.
- Leaving out untracked files that `.gitignore` does not ignore; the build's own `docs/superpowers/builds/` stays in the walk on Babbie's checkout.
- Changing what a rule requires, the tests' names or the Checks line, and rewording a message the change does not otherwise touch, such as `planning.rs`'s `"bd ready" not found`.
- An ADR: no decision that binds more than one repository changes.
- The build's own stages. Plan review, decomposition, implementation, code review, the finish of the branch and its publication are the workflow's steps, not tasks here.

## Verification

Each task ends with the three gates on its worktree, through Babbie's `cargo`, with the counts under "Sequencing", and the commit that moves the branch. After Task 6 the branch `commons-check-hardening` holds six commits on `origin/main` and:

- `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass, with 49 tests, the 26 the change found among them under their names (acceptance criterion 1; Task 6, Step 2).
- Each input of "What fails today" but the planning section moved last fails `cargo test` with a message that names the defect and begins with the file's path relative to the root, and on the planning section moved last every test passes (criterion 2; Task 6, Step 3). The tests that pin each case are those the tasks add.
- `is_date()` rejects and accepts the dates of "Example Mapping", and a record dated `2026-02-30` fails with `docs/adr/0001-x.md: 2026-02-30 is not a date` (criterion 3; Task 5).
- The walk's tests show the rules of criterion 4 (Task 2), and both walks list the same documents on Babbie's checkout (criterion 5; Task 6, Step 4).
- The crate's opening comment and the comment on `documents()` state which files the walk reads and why (criterion 6; Task 2), no test declares a copy of `lib.rs`'s patterns or constants (criterion 7; Task 5, Step 5), and the patch touches none of the four deferred passages (criterion 8).
- The branch carries the spec with its `Slug:` line, this plan and the evidence at the paths REQ-018 gives (criterion 9; Tasks 1 and 6).

The workflow's later stages receive that branch: code review reads its diff against `origin/main`, the finish stage prepares it, and publication opens one Radicle patch to `main` from it. The change is done once that patch is merged.

Each requirement and the tasks that meet it:

| ID | Requirement | Tasks | Status |
| --- | --- | --- | --- |
| REQ-001 | A failure message names the file and the defect | 1 to 5 | covered |
| REQ-002 | One function reads every file | 1, 3, 4, 5 | covered |
| REQ-003 | Each input is parsed once | 1 to 5 | covered |
| REQ-004 | The tests share `lib.rs`'s patterns and constants | 4, 5 | covered |
| REQ-005 | The README's tables are regular | 4 | covered |
| REQ-006 | `decisions()` returns only a valid Decisions table | 4 | covered |
| REQ-007 | The status test reports a record it cannot read | 4 | covered |
| REQ-008 | One function gives a record's number | 5 | covered |
| REQ-009 | A title's number cannot overflow | 5 | covered |
| REQ-010 | A `Date:` line holds a date that exists | 5 | covered |
| REQ-011 | The planning section may come last | 3 | covered |
| REQ-012 | The walk follows the tree's `.gitignore` files | 2 | covered |
| REQ-013 | A walk error fails with its path | 2 | covered |
| REQ-014 | The crate documents the walk's rule | 2 | covered |
| REQ-015 | This checkout's documents are unchanged | 6 | covered |
| REQ-016 | Each behaviour has a test that asserts its message | 1 to 5 | covered |
| REQ-017 | The gates pass and the 26 tests keep their names | 1 to 6 | covered |
| REQ-018 | The change arrives with its spec, plan and evidence | 1, 6 | covered |

## Appendix: the evidence document

The template from which Task 6, Step 5 writes `docs/evidence/2026-11-commons-check-hardening.md`. Its two links resolve from `docs/evidence/` once Task 1 has put the spec and the plan on the branch.

```markdown
# Hardened repository checks, November 2026

Record of the change that made weforge-commons' checks fail with a message
that begins with the file's path wherever they panicked, misled or passed on
malformed input, made a decision record's `Date:` line hold a date that
exists, and had the walk read the files that the tree's own `.gitignore`
files do not ignore, dot directories included. It belongs to the
[spec](../superpowers/specs/2026-11-05-commons-check-hardening-design.md) and
the [plan](../superpowers/plans/2026-11-05-commons-check-hardening.md). Its
slug is `commons-check-hardening`.

The work ran on <the dates of the branch's six commits> on Babbie, through
the build workflow `superpowers-build`: one implementation lane per task of
the plan, each in a worktree of its own, building the branch
`commons-check-hardening` in order. Every `cargo` command below is Babbie's
`cargo`, weforge-infra's compute client, which runs the command in a mirror
of the tree it starts in, on the pinned toolchain 1.98.1. The build's first
run was stopped on 2026-11-05, after two of its six tasks had passed, because
the compute host's disk had filled; a second run built the branch afresh from
the same approved design and spec, and from the plan on `main`.

## Where the plan was departed from

<a bullet for each departure that a task's summary records, or "Nowhere.">

The spec and the plan on `main` are the build's approved artifacts without
their front matter. In the spec, each passage that named a bead by its ID now
names what the bead holds, since a public record names a change by its slug
and never by a bead ID, and the three passages that spoke from the build's
directory, where the artifact lies, now speak from `main`.

## The gates

At <the short hash of the fifth commit>, in its worktree:

- `cargo test`: 49 tests passed and none failed, 9 in `links.rs`, 15 in
  `planning.rs`, 14 in `readme.rs` and 11 in `records.rs`. The 26 tests that
  the change found keep their names.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo fmt --check`: no difference.
- `Cargo.lock` holds `ignore` 0.4.34 and the fifteen crates it brings.

## Today's failures, against the new checks

Each input of the spec's "What fails today" was applied alone to a fresh copy
of <the short hash of the fifth commit>, and `cargo test --no-fail-fast` ran
on it. With no input applied, all 49 tests passed.

- The Decisions header with `Number` in place of `ADR`: the columns, order
  and status tests fail, each with
  `README.md: the '## Decisions' table has the columns ADR | Title | Status`.
- ADR 0014's row linking `docs/adr/0014-missing.md`: the status test fails
  with
  `README.md: '## Decisions' row "0014" links docs/adr/0014-missing.md, which does not exist`;
  the link test with `README.md: missing docs/adr/0014-missing.md`, and the
  order test with
  `README.md: the Decisions table must list every record in docs/adr, newest first`
  and both lists of records, relative to the root.
- ADR 0014's row linking `CONTRIBUTING.md`, which has no `## Status`: the
  status test fails with
  `README.md: '## Decisions' row "0014" links CONTRIBUTING.md, which has no '## Status' section`,
  and the order test as above.
- A copy of ADR 0014 named `docs/adr/15-x.md`: the naming, title and
  numbering tests fail, each with
  `docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md`,
  and the order test as above.
- ADR 0001 opening `# 99999999999. Title`: the title test fails with
  `docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md: the first line must be '# 1. Title'`.
- The planning section moved to the end of `CONTRIBUTING.md`, a valid
  layout: all 49 tests pass.
- `docs/notes.md` holding the byte `0xFF`: the link test fails with
  `docs/notes.md: the file is not UTF-8 text`.
- ADR 0014 dated `2026-02-30`: the date test fails with
  `docs/adr/0014-weforge-writes-its-programs-in-rust.md: 2026-02-30 is not a date`;
  dated `0000-11-03`, with
  `docs/adr/0014-weforge-writes-its-programs-in-rust.md: 0000-11-03 is not a date`.
- `.github/guide.md` linking `missing.md`, which does not exist: the link
  test fails with `.github/guide.md: missing missing.md`.
- The Members table without its separator row: the RID test fails with
  `README.md: '## Members' row "Repository" has no separator row under it`.
- The `vane` row cut to one cell: the RID test fails with
  `README.md: '## Not members' row "vane" has 1 cell where the header has 3`.
- The `weforge` row given a fifth cell: the RID test fails with
  `README.md: '## Members' row "weforge" has 5 cells where the header has 4`.

## The walk's documents on Babbie's checkout

The spec has the new walk list the same documents as the old one in the
repository's checkout on Babbie, `/var/home/pentaxis93/src/weforge-commons`,
where the ignored tool directories `.beads/`, `.claude/` and `.gc/` are
present. The comparison ran on one state of that checkout: a copy taken with
`tar` at <the time>, leaving out `.git` and `target/`, of the checkout on
`main` at <its commit>, with
<the untracked paths that git status listed>
in it. The copy's `checks/`, `Cargo.toml` and `Cargo.lock` were
replaced by those of <the short hash of the fifth commit>, and a scratch
test, never committed, listed the copy's documents with `main`'s walk of
`0ac1e18` and with the new `documents()`. It ran through Babbie's `cargo`, so
it walked the compute mirror of the copy, which keeps the tool directories.

Both walks listed the same <the count> documents. `.beads/README.md` was
present and listed by neither: the old walk entered no dot directory, and the
new one left the file out through the root `.gitignore`'s `.beads/*`, an
anchored pattern, which matched through the root's `checks/..`.
```
