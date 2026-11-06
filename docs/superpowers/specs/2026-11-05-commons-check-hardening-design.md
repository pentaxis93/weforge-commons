# commons-check-hardening: requirements for the hardened repository checks

Slug: `commons-check-hardening`. Home: weforge-commons. Built as the change's
one part by the workflow `superpowers-build`.

These are the change's requirements, written on 2026-11-05 from the approved
design candidate. The Mayor approved that design at its gate at 08:59Z, as
recommended (A1, B1 and C1), under the operator's preapproval of 05:52Z, and
approved this spec at its gate at 11:25Z, under the same preapproval. At the
gates of the build's second run, on 2026-11-06, the Mayor approved the same
design and spec again, under the same preapproval. The design candidate, the
records of the gates and the spec's reviews stay in the build's directory, the
untracked `docs/superpowers/builds/commons-check-hardening/` of the
repository's checkout on Babbie. This copy is the approved spec without its
front matter, and REQ-018 gives it its place on `main`.

## Problem Statement

weforge-commons checks itself with the Rust crate under `checks/`: `cargo test`
is the repository's Checks line, and ADR 0014 made the check Rust. Its 26 tests
read `README.md`, `CONTRIBUTING.md`, the decision records in `docs/adr/` and
every Markdown document the walk finds, and enforce the rules those files
follow. On malformed input, and on one valid layout, many of the tests panic
without naming the file, one fails with a misleading message and others pass.
A record's `Date:` line may hold a date that does not exist. The walk skips
every dot directory, so a tracked document in `.github/` would go unchecked.

The change makes the checks fail with a message that names the file and the
defect wherever they now panic, mislead or pass on malformed input, and pass on
the valid layout that now makes them panic. A record's `Date:` line must hold a
date that exists, and the walk reads the files that the tree's `.gitignore`
files do not ignore, dot directories included. Each behaviour has a test. The
change is done when the part's patch is merged to `main`.

The findings come from rust-shop's review of its Task 22, which ported the
retired Python check to Rust in `21fde41`. That review deferred a minor finding,
"map-index panics on malformed README rows". It also ruled to keep two
weakenings that the port's plan had specified: a date check that accepts any
day from 1 to 31 in any month, and a walk that skips every dot directory
(`docs/evidence/2026-11-rust-shop.md`, "Tasks 22 and 23"). The bead that holds
rust-shop's deferred findings for this repository carries those three. The
review named two more minor findings that it did not carry: the walk follows
symbolic links, and two number parses panic on overflow. This change takes
both, since the overflow is malformed input and the rule on symbolic links is
part of deciding which directories the walk enters.

Each input below was reproduced on a scratch copy of `main` at `0ac1e18` with
Babbie's `cargo`, changing one input at a time. The last row is read from the
code.

| Input | What happens today | Where |
| --- | --- | --- |
| The Decisions header without an `ADR` column | Two tests panic with `no entry found for key`; only the columns test explains | `checks/tests/readme.rs:60` |
| A Decisions row linking a file that does not exist | The status test panics with `Os { code: 2, kind: NotFound, … }`, naming no file | `checks/tests/readme.rs:87` |
| A Decisions row linking a file with no `## Status` | `called Option::unwrap() on a None value` | `checks/tests/readme.rs:89` |
| A misnamed file in `docs/adr/` | The naming test explains; the title and numbering tests panic on `unwrap` | `checks/tests/records.rs:44`, `:120` |
| A title number too large for `u32`, such as `# 99999999999. Title` | `ParseIntError { kind: PosOverflow }` | `checks/tests/records.rs:48` |
| The planning section last in `CONTRIBUTING.md`, a valid layout | 12 of the 13 planning tests panic on `unwrap`; the 13th reads the whole file | `checks/tests/planning.rs:14` |
| A Markdown file that is not UTF-8 | `stream did not contain valid UTF-8`, naming no file | `checks/tests/links.rs:9`, and the reads in the other three test files |
| `Date: 2026-02-30`, or `Date: 0000-11-03` | Passes | `checks/tests/records.rs:90` |
| A broken link in `.github/guide.md` | Passes: the walk skips every dot directory | `checks/src/lib.rs:49` |
| The Members table without its separator row | Passes: the block is not taken for a table, so its rows go unchecked | `checks/src/lib.rs:108` |
| A row with fewer cells than its header | Fails with a misleading message, `'## Not members' row "vane" carries no rad:z ID` | `checks/tests/readme.rs:33` |
| A row with more cells than its header | The extra cells are dropped without a word | `checks/src/lib.rs:112` |

Most rows share one cause. The Python check tested each input in one function,
so an assertion guarded each index that followed it: it asserted the Decisions
columns before reading `row["ADR"]`, and a record's name before parsing its
number. The port split each function into independent tests, so the tests that
index now run with no assertion before them. The Python also rejected
impossible dates and the year 0 through `date.fromisoformat`, and it read every
file that git tracks or would track
(`git ls-files --cached --others --exclude-standard`), dot directories
included.

The review also named `row[&columns[0]]` (`checks/tests/readme.rs:36`) as a
map-index panic. That index cannot fail, since every row has at least one cell
and so holds its first column, and it needs no change.

## W6H

- **Who:** whoever changes weforge-commons and runs its Checks line reads the
  checks' failures, whether a session of the city working in the rig or the
  operator. The publish helper also runs `cargo test`, in a delivery worktree,
  before a patch merges.
- **What:** the crate `weforge-commons-checks` under `checks/`: how its tests
  fail on malformed input, what its date rule accepts and which files its walk
  reads.
- **When:** every run of `cargo test`, whether in a checkout, in the compute
  mirror in which Babbie's `cargo` runs it, or in a delivery worktree.
- **Where:** `checks/src/lib.rs`, the four test files `checks/tests/links.rs`,
  `planning.rs`, `readme.rs` and `records.rs`, `checks/Cargo.toml` and
  `Cargo.lock`. The checks' inputs are `README.md`, `CONTRIBUTING.md`,
  `docs/adr/` and every Markdown document the walk finds.
- **Why:** a check that panics names neither the file nor the rule, so its
  reader has to open the check to learn what broke, and a check that passes on
  an impossible date or skips a directory claims more than it checked.
- **How:** each input is parsed once, by a function that returns the value or
  the message (A1). The walk follows the tree's own `.gitignore` files through
  the `ignore` crate (B1), and the date rule is written by hand (C1).

## User Stories

- As a contributor whose change breaks one of the README's tables, I get a
  failure that names `README.md`, the section and the row, so I can mend the
  table without reading the check.
- As a contributor who dates a decision record `2026-02-30`, I am told by
  `cargo test` that it is not a date.
- As a contributor who adds a document under a tracked dot directory such as
  `.github/`, I have its links checked like those of any other document.
- As a session running the check in the compute mirror, I read each file's path
  relative to the repository root, not the mirror's absolute path through
  `checks/..`.
- As the operator, I can take a passing `cargo test` to mean that the rules
  hold for every document the repository keeps, wherever the tree is copied.

## Technical Stories

- As a maintainer of the check, I find each input's validation in one function,
  and a failure test calls that function on a string or a small temporary tree
  instead of building a whole repository.
- As a maintainer, I keep the rule for which directories the walk enters in the
  `.gitignore` files the repository already keeps for git, not in a second list
  inside the check.
- As a maintainer, I change a pattern in one place, since the tests use the
  patterns and constants that `checks/src/lib.rs` exports.
- As a maintainer, I see a test fail if a release of the `ignore` crate changes
  a default the walk relies on, since tests pin the walk's behaviour.

## Constraints

- The check walks the tree from the crate's parent directory and never calls
  git, so it runs wherever the tree is copied. On Babbie, `cargo` is
  weforge-infra's `compute-client`, which runs the command in a mirror of the
  tree. The mirror leaves out only the root's `target/` and every `.git` and
  `.jj`, and it rebuilds the root's `.git`. Ignored tool directories such as
  `.beads/`, `.gc/` and `.claude/` are copied into it. The publish helper runs
  the Checks line in a delivery worktree.
- The Checks line is `cargo test`. `cargo clippy --all-targets -- -D warnings`
  and `cargo fmt --check` pass on `main` today and keep passing, since
  CONTRIBUTING's standard Rust CI plan runs both. The toolchain is pinned at
  1.98.1, with edition 2024 and `rust-version = "1.98"`.
- ADR 0014: the program is Rust, and an established library is preferred where
  it fits. The choice is the combination with the least total maintenance
  burden, counting integration code, error handling, testing and dependency
  upkeep.
- The rules the checks enforce keep their meaning. What changes is how they
  fail, what counts as a date and which files they read. The 26 tests keep
  their names; the planning tests' names are those of the retired
  `test_planning.py`.
- No decision that binds more than one repository is touched. The checks
  belong to this repository, so no ADR is proposed, and ADR 0014 governs the
  language and the choice of library.
- The slug `commons-check-hardening` names the branch and goes on a `Slug:`
  line in the spec's header (ADR 0008). Delivery is a Radicle patch to `main`,
  and the repository keeps a change's spec, plan and evidence on `main`
  (`AGENTS.md`).

## Accepted Design

The design candidate set out three choices with real alternatives, and the gate
approved the recommended option of each. The requirements below elaborate
them. The rejected options are recorded so that the plan does not reopen them.

- **A1, parse once.** One function parses each input and returns the parsed
  value or a message naming the file and the defect, and every test that reads
  the input goes through it. This removes the cause named above. Rejected: A2,
  guarding each `unwrap` and index in place, under which each test repeats
  validation that another test owns and every failure test needs a whole
  fixture tree. Also rejected: A3, reporting every problem in one run, which
  regroups the 26 named tests, so that the planning tests lose the names they
  share with the retired Python, and goes beyond the brief.
- **B1, follow `.gitignore`.** The walk enters every directory that the tree's
  `.gitignore` files do not ignore, dot directories included, never enters
  `.git` and follows no symbolic link. It is built on the `ignore` crate, the
  walker that ripgrep uses, which adds about ten crates to `Cargo.lock`
  (`memchr` and `regex-automata` are there already). B1 restores the Python's
  coverage without calling git, but for the two kinds of file that "Risks"
  names. Rejected: B2, keeping the skip of every dot directory as a stated
  limit, which leaves the review's Important finding in place. Also rejected:
  B3, a list of tool directories kept in the check, which repeats `.gitignore`,
  so a directory added there is still read until the list names it too.
- **C1, the date by hand.** A fixed rule of about six lines, which needs no
  upkeep. Rejected: C2, a date crate such as `jiff`, `time` or `chrono`, whose
  integration code is about as long as the rule and whose every release is
  upkeep that gains nothing.

Both library choices follow the measure in ADR 0014. Ignore rules are hard to
implement correctly, and an established crate already does it; a fixed
six-line rule costs less than any dependency that would replace it.

## Behavior Requirements

### Messages and reading

**REQ-001: a failure message names the file and the defect.** Every failure
message that this change writes or touches begins with the path of the file or
directory it concerns, as `checks/tests/links.rs` already does
(`README.md: missing docs/adr/…`), and each path the check writes in it is
relative to the root of the tree checked. The message then states the rule
broken and names the row or the value. A new message names a row by its first
cell, and the messages of REQ-007 name a Decisions row by its ADR cell's link
text, which is the record's number. Absolute paths through `checks/..` appear
in three places today: the messages of `checks/tests/records.rs`, the status
test's `README.md: the Decisions row for … disagrees with the record`, and the
two lists of records that the order test prints when it fails. Each gets
relative paths and otherwise keeps its wording, as does every message that is
already clear. A message that concerns no single file, such as
`no documentation link was checked`, keeps its wording too. On any input the
tree supplies, no check panics in an `unwrap`, a map index or a number parse.
No failure reads `called Option::unwrap()`, `called Result::unwrap()`,
`no entry found for key`, a `ParseIntError` or an I/O error that names no
file. A test that gets a message from a parsing function fails by panicking
with it as written, since returning the result from the test would print the
message quoted and escaped, after `Error:`.

**REQ-002: one function reads every file.** A function in `checks/src/lib.rs`
reads every file the checks open: `README.md`, `CONTRIBUTING.md`, each
document, each decision record and each record that a Decisions row links. It
returns the text, or a message that begins with the file's path:
`docs/notes.md: the file is not UTF-8 text` when the bytes are not UTF-8, and
the path followed by the operating system's error when the file cannot be read.

### Parsing once

**REQ-003: each input is parsed once.** Each input is parsed in one function,
which returns the parsed value or the message, and every test that reads the
input takes it through that function. A test that reads a malformed input
therefore fails with that function's message, whichever rule the test checks.
`checks/src/lib.rs` holds five of these functions: reading a file (REQ-002),
the walk (REQ-012), the tables (REQ-005), a record's number from its file name
(REQ-008) and the date rule (REQ-010). A parse that only one test file uses
otherwise stays in that file, as `decisions()` in `readme.rs` and `planning()`
in `planning.rs` do now. Each function takes its input as text, as a path or as
the root of a tree, so a failure test calls it on a string or on a small
temporary tree.

**REQ-004: the tests share lib.rs's patterns and constants.** The tests use the
patterns and constants that `checks/src/lib.rs` exports, `ADR_NAME`,
`ADR_TITLE`, `ADR_DATE`, `ADR_SECTIONS`, `RID` and `ADR_DIRECTORY`, and declare
no copies of them. Today `records.rs` declares its own copies of the first four
and spells out `docs/adr` where it joins the path, and `readme.rs` declares its
own `RID`. A message may still name `docs/adr` in its text.

### The README's tables

**REQ-005: the README's tables are regular.** `tables()` reads each block of
consecutive lines that start with `|` as a header row, a separator row and body
rows, and each of those rows, the separator row included, has as many cells as
the header. A separator row holds only `|`, `-`, `:` and spaces, as today.
`tables()` returns the section's tables or a message. A block whose second
line is not a separator row, a block of one line included, fails with its
section and its header's first cell:
`README.md: '## Members' row "Repository" has no separator row under it`.
A row with more or fewer cells than the header fails with its section, its
first cell and both counts:
`README.md: '## Not members' row "vane" has 1 cell where the header has 3`.
Today the first kind of block is not taken for a table, so its rows go
unchecked, and a row of the second kind is cut to the header's length or left
without its last columns; a separator row's cells go uncounted.

**REQ-006: decisions() returns only a valid Decisions table.** `decisions()`
returns the rows of the `## Decisions` table, each with the record its ADR cell
links, only once the table's columns are `ADR | Title | Status` and each ADR
cell holds exactly one link. Otherwise it returns the message. The columns,
order and status tests all read the table through it, so a header without
`ADR` fails all three with the columns test's message,
`README.md: the '## Decisions' table has the columns ADR | Title | Status`,
where today two of them panic with `no entry found for key`. An ADR cell
without exactly one link fails with today's message,
`README.md: Decisions row "0014" must link its record`.

**REQ-007: the status test reports a record it cannot read.** For each
Decisions row, the status test reads the `## Status` section of the record the
row links and compares its first word with the row's Status cell, as today. A
linked file that does not exist fails with
`README.md: '## Decisions' row "0014" links docs/adr/0014-missing.md, which does not exist`.
A linked file with no `## Status` section fails in the same shape, ending
`which has no '## Status' section`.

### The decision records

**REQ-008: one function gives a record's number.** A function in
`checks/src/lib.rs` takes a record's path and returns the number in its file
name, as `ADR_NAME` matches it, or the naming message,
`docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md`.
The naming, title and numbering tests all take the number through it, so a
misnamed file in `docs/adr/` fails the title and numbering tests with the
naming message, as the Python did, where today they panic. The naming test
keeps its check that a record sits directly in `docs/adr/`.

**REQ-009: a title's number cannot overflow.** The title test compares the
number in a record's first line with the number of its file name in a way that
cannot panic, whatever the number's length. `# 99999999999. Title` in
`docs/adr/0001-x.md` therefore fails as a wrong first line:
`docs/adr/0001-x.md: the first line must be '# 1. Title'`.

**REQ-010: a Date: line holds a date that exists.** `checks/src/lib.rs` holds
the date rule. A `YYYY-MM-DD` value is a date when its year is 0001 to 9999,
its month 01 to 12 and its day 01 to the length of that month. February has 29
days in a leap year, which is a year divisible by 4 except a century not
divisible by 400, and 28 days otherwise. These are the dates that Python's
`date.fromisoformat` accepted. The rule is written by hand, without a date
crate. A record whose `Date:` line `ADR_DATE` matches but the rule rejects
fails with today's message, its path made relative:
`docs/adr/0001-x.md: 2026-02-30 is not a date`.

### The planning section

**REQ-011: the planning section may come last.** `planning()` takes the
section of `CONTRIBUTING.md` from the heading `## How WeForge is planned` to
the next line that begins with `## `, or to the end of the file when no such
line follows. When `CONTRIBUTING.md` has no such heading, each test that reads
the section fails with
`CONTRIBUTING.md: the section '## How WeForge is planned' is missing`.

### The walk

**REQ-012: the walk follows the tree's .gitignore files.** `documents()` and
`records()` take their files from one walk, built on the `ignore` crate. The
walk:

- starts at the root of the tree, so that every `.gitignore` in the tree
  applies to both functions. `documents()` keeps the files with the extension
  `md`, and `records()` keeps every file under `docs/adr/`, at any depth, as
  today;
- applies each `.gitignore` in the tree to the directory that holds it and the
  directories below, as git does, whether or not a `.git` directory is present;
- applies no other source of ignore rules: not `.git/info/exclude`, the user's
  global excludes, `.ignore` files or the ignore files of directories above the
  root;
- includes hidden files and directories, but never enters a directory named
  `.git`, at any depth;
- follows no symbolic link: a link to a directory is not entered, and a link to
  a file is not listed;
- returns its files sorted, as today, and never calls git.

The names `target` and `worktrees` leave the walk's code, because `.gitignore`
already ignores both: `target/`, and `/worktrees`, the link to the rig's
worktrees. `checks/Cargo.toml` gains the `ignore` crate as a dependency, and
`Cargo.lock` records it and the crates it brings.

**REQ-013: a walk error fails with its path.** An error that the walk reports,
such as a directory it cannot read or a pattern in a `.gitignore` that the
`ignore` crate cannot parse, fails both `documents()` and `records()`,
wherever in the tree it occurs, since they share the walk. The message begins
with the path concerned, relative to the root. Today the walk skips
`read_dir`'s errors without a word. A `.gitignore` that cannot be read is not
such an error, since the `ignore` crate passes over it without one; "Risks"
says what follows.

**REQ-014: the crate documents the walk's rule.** The crate's opening comment
and the comment on `documents()` state which files the walk reads and why. It
reads the files that the tree's own `.gitignore` files do not ignore, so the
rule lives in one place, the `.gitignore` the repository already keeps for git,
and the check carries no second list. It reads them without calling git, so the
check runs wherever the tree is copied.

**REQ-015: this checkout's documents are unchanged.** In the repository's
checkout on Babbie, `/var/home/pentaxis93/src/weforge-commons`, where the
ignored tool directories `.beads/`, `.claude/` and `.gc/` are present, the new
`documents()` lists the same files as the old one. Everything under the dot
directories there, other than `.git`, is ignored by `.gitignore`, and the
untracked `docs/superpowers/builds/` is read before and after. The comparison
runs the old and the new walk over one state of the tree, since this run adds
files to the build directory as it goes, and the change's evidence records its
result.

### Tests, gates and delivery

**REQ-016: each behaviour has a test that asserts its message.** Each
behaviour that REQ-002 and REQ-005 to REQ-013 set has a test, in the test file
of the rules it serves, as `links.rs` already tests `documents()` and
`links()`; "Testing Expectations" lists the tests. Their assertions of the
messages pin REQ-001, and their calls of the parsing functions pin REQ-003.
The one behaviour without a test is the walk's disregard of the user's global
excludes, which a test cannot set without changing the user's configuration. A
failure test asserts the whole message, so any later change to the wording is
deliberate, and the messages quoted under "Example Mapping" are the ones the
tests assert. Where part of a message comes from the operating system or a
library, such as an I/O error or the `ignore` crate's account of a bad pattern,
the test asserts the part the checks write, the path included.

**REQ-017: the gates pass and the 26 tests keep their names.** `cargo test`,
`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass on the
pinned toolchain. The 26 existing tests keep their names and pass on the
repository's tree.

**REQ-018: the change arrives with its spec, plan and evidence.** The change is
delivered from the branch `commons-check-hardening` as one Radicle patch to
`main`, and it is done once that patch is merged. Besides the code, the patch
carries the change's spec at
`docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`, with a
`Slug: commons-check-hardening` line in its header. It also carries the
change's plan under `docs/superpowers/plans/`, named by its date and the slug,
and its evidence at `docs/evidence/2026-11-commons-check-hardening.md`, which
records at least the comparison of REQ-015. The later lanes choose which of
this run's artifacts become those documents.

## Example Mapping

Each rule below has its examples: the case that passes, the failures, and the
edge cases that a reading of the rule could get wrong. A temporary tree stands
in for the repository wherever a rule reads more than one file. The messages
quoted here are the ones the tests assert (REQ-016).

**The README's tables (REQ-005).**

- Today's `README.md`, whose five tables are regular: the four README tests
  pass.
- The `## Members` table without its separator row: the RID test fails with
  `README.md: '## Members' row "Repository" has no separator row under it`.
- The `## Not members` row `| vane |` under a header of three cells:
  `README.md: '## Not members' row "vane" has 1 cell where the header has 3`.
- A `## Members` row of five cells under a header of four:
  `README.md: '## Members' row "weforge" has 5 cells where the header has 4`.
- A `## Members` separator row of three cells under a header of four:
  `README.md: '## Members' row "---" has 3 cells where the header has 4`.
- Edge: a section that holds a single line starting with `|` fails as a block
  without its separator row, named by that line's first cell.

**The Decisions table (REQ-006, REQ-007).**

- The header `ADR | Title | Status`, with each ADR cell linking one record that
  exists and has a `## Status` section: the columns, order and status tests
  pass.
- `Number` in place of `ADR` in the header: all three fail with
  `README.md: the '## Decisions' table has the columns ADR | Title | Status`.
- The ADR cell `[0014](docs/adr/0014-missing.md)`, whose file does not exist:
  the status test fails with
  `README.md: '## Decisions' row "0014" links docs/adr/0014-missing.md, which does not exist`.
- The ADR cell `[0014](docs/adr/0014-x.md)`, whose file has no `## Status`:
  `README.md: '## Decisions' row "0014" links docs/adr/0014-x.md, which has no '## Status' section`.
- Edge: the ADR cell `0014`, which links nothing:
  `README.md: Decisions row "0014" must link its record`, as today.

**The decision records (REQ-008 to REQ-010).**

- `docs/adr/0001-x.md`, opening `# 1. Title`, dated `Date: 2026-11-05` before
  its `## Status` and holding the four sections in order: every record test
  passes.
- `docs/adr/15-x.md` beside it: the naming, title and numbering tests fail with
  `docs/adr/15-x.md: a decision record is named docs/adr/NNNN-kebab-title.md`.
- `docs/adr/0001-x.md` opening `# 99999999999. Title`:
  `docs/adr/0001-x.md: the first line must be '# 1. Title'`.
- The date rule rejects `2026-02-30`, `2026-04-31`, `2025-02-29`,
  `2100-02-29`, `0000-01-01`, `2026-13-01`, `2026-00-01` and `2026-01-00`. It
  accepts `0001-01-01`, `2024-02-29`, `2000-02-29` and `2026-12-31`. The edges
  are the year's lower bound and the centuries: 2100 is not a leap year, and
  2000 is.
- `docs/adr/0001-x.md` dated `Date: 2026-02-30`:
  `docs/adr/0001-x.md: 2026-02-30 is not a date`.

**The planning section (REQ-011).**

- Today's `CONTRIBUTING.md`: the 13 planning tests pass.
- Edge: the planning section moved to the end of the file, a valid layout: the
  13 planning tests still pass.
- No `## How WeForge is planned` heading: the 12 tests that read the section
  fail with
  `CONTRIBUTING.md: the section '## How WeForge is planned' is missing`.

**Reading a file (REQ-002).**

- `docs/notes.md` holding the byte `0xFF`: reading it fails with
  `docs/notes.md: the file is not UTF-8 text`.
- Reading `docs/absent.md`, which does not exist: the message begins
  `docs/absent.md:` and carries the operating system's error.

**The walk (REQ-012, REQ-013).**

- A tree that holds `.git/skipped.md` and `docs/.git/skipped.md`, a
  `.gitignore` of `target/` and `.beads/`, a `docs/.gitignore` of `drafts/`,
  and the files `README.md`, `docs/guide.md`, `.github/guide.md`,
  `target/skipped.md`, `.beads/skipped.md` and `docs/drafts/skipped.md`.
  Beside them are a symbolic link `docs/loop` to `..` and another,
  `docs/linked.md`, to `../README.md`. `documents()` lists `.github/guide.md`,
  `README.md` and `docs/guide.md`, in that order.
- Edge: the ignore sources the walk must not apply leave its list unchanged.
  They are a `.git/info/exclude` that names `docs/guide.md`, a `.ignore` that
  names `README.md`, and a `.gitignore` of `*.md` in the directory above the
  tree's root. The test places each where it would take effect if the walk
  applied it.
- The tree of `documents_are_found_without_git`, which has no `.git`, once it
  gains a `.gitignore` of `target/` and `.beads/`: `documents()` lists
  `README.md` and `docs/guide.md`, as today.
- A tree whose root `.gitignore` holds `docs/adr/drafts/`, with the files
  `docs/adr/0001-x.md`, `docs/adr/notes.txt`, `docs/adr/sub/0002-y.md` and
  `docs/adr/drafts/0003-z.md`: `records()` lists the first three, in that
  order. It keeps every file under `docs/adr/`, at any depth, so that the
  naming test sees a misnamed or misplaced file, and it leaves out the one that
  the root's `.gitignore` ignores.
- Edge: a `.gitignore` that holds the pattern `[z-a]`, a range whose end
  comes before its start, which the crate cannot parse: `documents()` and
  `records()` both fail with a message that begins `.gitignore:`.
- Edge: a tree holding a directory `docs/locked/` with the mode `000`, which
  the walk cannot read: `documents()` and `records()` both fail with a message
  that begins `docs/locked:`.
- This checkout: the old and the new `documents()` list the same files
  (REQ-015).

## Testing Expectations

- `readme.rs` gains tests of a Decisions header without `ADR`, an ADR cell
  that links nothing, a row linking a missing file and a row linking a file
  without `## Status`. It also gains tests of a table without its separator
  row, a block of one line, a row with too many cells, one with too few and a
  separator row with too few.
- `records.rs` gains tests of a misnamed record, through the number function;
  of an overflowing title number; of the date rule over the dates listed under
  "Example Mapping"; of a record dated `2026-02-30`; and of `records()` over
  the tree under "Example Mapping" whose root `.gitignore` ignores a directory
  in `docs/adr/`.
- `planning.rs` gains tests of the section last in the file and of the section
  missing.
- `links.rs` gains tests of a file that is not UTF-8 and of a path that cannot
  be read. It also gains tests of the walk over the tree with `.git` under
  "Example Mapping", whose `.gitignore` files and `.git` directories sit at
  its root and in `docs/`; of the ignore sources it must not apply; and of the
  walk failing, in `documents()` and `records()` alike, on a `.gitignore` it
  cannot parse and on a directory it cannot read.
  `documents_are_found_without_git` keeps its tree without `.git`, and that
  tree gains its `.gitignore`.
- A failure test calls the function that owns the rule directly, on a string or
  on a small temporary tree made with `tempfile`, which is already a
  dev-dependency. The walk's tests create their symbolic links in that tree;
  WeForge's hosts are Linux. The test of a directory the walk cannot read
  sets its mode to `000` and restores the mode before the tree is removed.
  The mode binds every account but root, so where the directory stays
  readable the test cannot make the error and asserts nothing. Compute runs a
  build under the client's own account (`--uid="$client"` in weforge-infra's
  `os/host/compute-1/compute-run.sh`), so the test asserts there.
- Verification runs `cargo test`, `cargo clippy --all-targets -- -D warnings`
  and `cargo fmt --check` in the checkout, through Babbie's `cargo`. It also
  reproduces each input of "What fails today" against the new code on a scratch
  copy of the tree, one input at a time, and confirms the outcome that
  "Acceptance Criteria" gives for it. Finally, it compares the old and the new
  `documents()` as REQ-015 describes.

## Acceptance Criteria

1. `cargo test`, `cargo clippy --all-targets -- -D warnings` and
   `cargo fmt --check` pass. The 26 existing tests keep their names and pass
   (REQ-017).
2. On a scratch copy of the tree, every input of "What fails today" but one
   makes `cargo test` fail with a message that names the defect and begins with
   the file's path relative to the repository root. The exception is the
   planning section moved to the end of `CONTRIBUTING.md`, a valid layout, on
   which the 13 planning tests pass. No failure reads as an `unwrap`, a map
   index, a number parse or an I/O error that names no file, and a test pins
   each case (REQ-001 to REQ-011, REQ-016).
3. The date rule rejects and accepts the dates listed under "Example Mapping",
   among them `2026-02-30`, `2026-04-31`, `2025-02-29`, `2100-02-29` and
   `0000-01-01`, and the record check applies it: a record dated `2026-02-30`
   fails with `docs/adr/0001-x.md: 2026-02-30 is not a date` (REQ-010).
4. A test tree shows that the walk reads a document in a dot directory that
   `.gitignore` does not ignore. It enters neither an ignored directory nor a
   directory named `.git`, at the root or below it, and follows no symbolic
   link. It applies a `.gitignore` below the root as well as the root's, and
   it applies `.gitignore` without a `.git` directory. Tests show that it
   applies neither `.git/info/exclude`, nor a `.ignore` file, nor the
   `.gitignore` of a directory above the root. Another test tree shows that
   `records()` keeps every file under `docs/adr/`, at any depth, except one
   that the root's `.gitignore` ignores. A `.gitignore` that the `ignore`
   crate cannot parse, and a directory the walk cannot read, each fail both
   `documents()` and `records()` with a message that begins with its path
   (REQ-012, REQ-013).
5. On this checkout, the old and the new `documents()` list the same files, and
   the change's evidence records the comparison (REQ-015).
6. The crate's opening comment and the comment on `documents()` state which
   files the walk reads, and why (REQ-014).
7. No test declares its own copy of a pattern or constant that
   `checks/src/lib.rs` exports (REQ-004).
8. The patch leaves the four passages that rust-shop's deferred findings name
   as they are ("Out Of Scope").
9. The patch carries the change's spec, with its `Slug:` line, its plan and its
   evidence at the paths that REQ-018 gives.

## Risks

- **The crate's defaults are not the rule.** By default the `ignore` crate
  skips hidden entries and applies `.gitignore` only inside a git repository.
  It also reads `.ignore` files, `.git/info/exclude`, the global excludes and
  the ignore files of parent directories. The walk sets each of these, and its
  tests pin the result of all but the global excludes. A release that changes
  one of the pinned defaults then fails a test. Once hidden entries are
  included, the crate enters `.git` like any other directory, since nothing in
  0.4.34 skips that name, so the walk leaves `.git` out itself.
- **The `.gitignore` files above the root are still read.** `parents(false)`
  keeps their patterns from applying, but while `git_ignore` is on, the crate
  still reads the `.gitignore` of every directory above the root
  (`add_parents` in `dir.rs`, 0.4.34). A pattern there that it cannot parse
  would then fail every walk with a path outside the tree, which REQ-013
  cannot write relative to the root, and the walk's result would no longer
  depend on the tree alone ("Out Of Scope"); the design has the walk read
  none of those files. One configuration reads none of them: with
  `git_ignore` off and `.gitignore` named as a custom ignore file, the crate
  applies each `.gitignore` in the tree to its directory and those below,
  with or without a `.git` directory. No directory above this checkout holds
  a `.gitignore`.
- **The root holds a `..`.** `root()` is `checks/..`, so the walk's paths keep
  that component, and an anchored pattern in the root's `.gitignore` must
  still match them. A temporary tree does not exercise this. The comparison of
  REQ-015 on this checkout does, through `.beads/*`, which must keep
  `.beads/README.md` out of the walk. `/worktrees` does not exercise it, since
  the walk enters no symbolic link whatever the patterns.
- **This run's own documents are walked.** The run's Markdown files under the
  untracked `docs/superpowers/builds/` are documents of the walk on this
  checkout, before the change and after it. A relative link in one of them
  that does not resolve fails `every_relative_link_resolves` here, though not
  in a clean delivery worktree. The run's artifacts keep their links resolvable
  or write paths in code spans, as this one does.
- **Untracked dot directories are read.** Under B1, the documents in an
  untracked dot directory that `.gitignore` does not name are read. Such a
  directory also shows in `git status`, and ignoring it in `.gitignore` serves
  git and the check alike.
- **The walk enters `.beads/`.** The root's `.gitignore` ignores `.beads/*`,
  the directory's contents, so the walk enters `.beads/` and parses
  `.beads/.gitignore`, which `bd` writes; today's walk enters no dot
  directory. An unreadable `.beads/`, or a pattern in that file that the crate
  cannot parse, would fail every test that walks (REQ-013), in this checkout
  and in the compute mirror alike. The gates of REQ-017, run through Babbie's
  `cargo`, show whether the mirror can read it.
- **A `.gitignore` that cannot be read is passed over.** The `ignore` crate
  reports no I/O error on an ignore file: `create_gitignore`, in 0.4.34, drops
  it. A `.gitignore` that the walk cannot open therefore applies none of its
  patterns, and one whose bytes stop being UTF-8 applies only the lines before
  that point. The walk then reads what the file would have left out, or leaves
  out what its negations would have kept, and no walk error says so. Catching
  it would mean reading every `.gitignore` a second time. This tree's two, at
  the root and in `.beads/`, are readable UTF-8.
- **Two kinds of file go unread.** A file that git tracks although
  `.gitignore` ignores it, added with `git add -f`, is not read, and neither is
  a symbolic link to a document. The tree holds neither today.
- **The dependency has a cost.** It adds about ten crates to `Cargo.lock`,
  which `cargo` fetches from the registry the first time it builds them, and
  each of their releases is upkeep under ADR 0014's measure.
- **Some message text is not the check's.** An I/O error or the crate's account
  of a bad pattern varies with the platform and the crate's version, which is
  why REQ-016 has their tests assert the part the checks write.

## Out Of Scope

- rust-shop's four deferred documentation findings stay deferred: the
  `GC_SESSION_ID` paragraph in `AGENTS.md`, `CONTRIBUTING.md`'s CI sentence,
  the Sessions pointer that wraps `gc session new claude` across lines, and
  `.gitignore`'s citation of ADR 0014 for the Beads scope rule.
- Reporting every problem in one run: each test still stops at its first
  failure.
- A Markdown parser. Tables and links stay line- and pattern-based, so an
  escaped `\|` in a cell still splits the cell; no cell in the README uses one.
- Rules of plausibility for dates, such as a date not in the future.
- `.git/info/exclude` and the user's global excludes: the walk's result depends
  on the tree alone.
- Reporting a `.gitignore` that cannot be read, which the `ignore` crate
  passes over without an error ("Risks").
- Leaving out untracked files that `.gitignore` does not ignore. They stay in
  the walk, as they are today and were in the Python, and the build's own
  `docs/superpowers/builds/` is one of them.
- Changing what any rule requires, the tests' names or the Checks line, and
  rewording a message the change does not otherwise touch, such as
  `planning.rs`'s `"bd ready" not found`.
- An ADR: no decision that binds more than one repository changes.

## Open Questions

None. Planning the change needs no answer that only the operator can give. The
change's epic, rust-shop's deferred findings and the Task 22 review settle the
outcome, the constraints and what success looks like. The reproductions confirm
each defect, and the gate approved the three design choices. The points that
the design left open or stated two ways are settled under "Decisions made in
writing", for the review to check.

## Traceability

### Sources

- The approved design candidate, `brainstorming/design-candidate.md` in the
  build's directory, at sha256
  `f09b03db3f8928a090cf7cf608bd426d2b1bda29e12243f6043751921f380fb6`, from
  which each requirement is drawn, REQ-001 to REQ-018.
- The design gate's record, `brainstorming/design-approval-1.md` in the build's
  directory, at sha256
  `ab4ef41d6504646beaeee87628e3c338fb4b2b73300d684ae67ddc520c651d5a`, with the
  Mayor's approval under the operator's preapproval.
- The change's epic, whose brief this change answers; its part, done when
  merged; and rust-shop's deferred findings, whose documentation findings stay
  out of scope.
- The code at `0ac1e18`, whose lines "What fails today" cites.
- The `ignore` crate's source at 0.4.34, from crates.io, whose `walk.rs` and
  `create_gitignore` in `dir.rs` show how the walk reports its errors and
  passes over a `.gitignore` it cannot read. Its `gitignore.rs` reads an
  unclosed `[` as itself, and `add_parents` in `dir.rs` reads the `.gitignore`
  files above the root.
- The `globset` crate's source at 0.4.21, from crates.io, the newest release
  and the one `cargo` resolves for the `ignore` crate, whose `glob.rs` rejects
  `[z-a]` as an invalid range.
- weforge-infra's `os/host/compute-1/compute-run.sh` at `d902458`, which
  starts a compute build under the client's own account.

### Coverage

| ID | Requirement | Design section | Status |
| --- | --- | --- | --- |
| REQ-001 | A failure message names the file and the defect | Messages | covered |
| REQ-002 | One function reads every file | Messages; Parsing once | covered |
| REQ-003 | Each input is parsed once | Parsing once; Approaches, A1 | covered |
| REQ-004 | The tests share lib.rs's patterns and constants | Parsing once; Acceptance criteria, 6 | covered |
| REQ-005 | The README's tables are regular | The README's tables | covered |
| REQ-006 | decisions() returns only a valid Decisions table | The README's tables | covered |
| REQ-007 | The status test reports a record it cannot read | The README's tables | covered |
| REQ-008 | One function gives a record's number | The decision records | covered |
| REQ-009 | A title's number cannot overflow | The decision records | covered |
| REQ-010 | A Date: line holds a date that exists | The decision records; Approaches, C1 | covered |
| REQ-011 | The planning section may come last | The planning section | covered |
| REQ-012 | The walk follows the tree's .gitignore files | The walk; Approaches, B1 | covered |
| REQ-013 | A walk error fails with its path | The walk | covered |
| REQ-014 | The crate documents the walk's rule | The walk; Acceptance criteria, 5 | covered |
| REQ-015 | This checkout's documents are unchanged | The walk; Acceptance criteria, 4 | covered |
| REQ-016 | Each behaviour has a test that asserts its message | Tests | covered |
| REQ-017 | The gates pass and the 26 tests keep their names | Constraints; Acceptance criteria, 1 | covered |
| REQ-018 | The change arrives with its spec, plan and evidence | Constraints | covered |

### The spec's place on main

The stock location for this spec is
`docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md`, and
REQ-018 puts it there through the change's patch. This copy was made on the
change's branch, after the spec gate, from the approved artifact in the build's
directory, so that it could not drift from what the gate approved. It leaves
out the artifact's front matter, and the passages that named a bead by its ID
or spoke from the build's directory say the same from `main`. No requirement
changed.

### Decisions made in writing

The design left some points open or stated them two ways. These requirements
settle them as follows, and the review should check each.

1. **The planning section moved last passes.** The design's acceptance
   criterion 2 has every input of "What fails today" fail, but one of them, the
   planning section last in `CONTRIBUTING.md`, is a valid layout that must
   pass. Acceptance criterion 2 here says so.
2. **A symbolic link to a file is not listed.** The design says the walk
   follows no symbolic link, and its test uses a link to a directory. Reading a
   linked file would follow the link, so REQ-012 lists neither kind, and the
   walk's test tree holds a link to a document.
3. **Nine tests join the design's list.** The design gives each behaviour a
   test and has the walk's tests settle the crate's defaults, but its list
   lacks nine tests, which "Testing Expectations" adds. They cover two walk
   errors, a path that cannot be read, an ADR cell that links nothing, a block
   of one line, a separator row with too few cells, a record dated
   `2026-02-30`, the ignore sources the walk must not apply, and the files
   that `records()` takes from the walk. The walk's tree also gains a
   `.gitignore` and a `.git` below its root, so that tests show the one
   applying where it sits and the other left out at any depth, as REQ-012
   requires. The two walk errors are a `.gitignore` that the `ignore` crate
   cannot parse and a directory the walk cannot read. The crate reports the
   first on the entry of the directory that holds the file and the second in
   place of an entry (`walk.rs` in 0.4.34), so a walk could catch one and
   miss the other. The bad pattern is `[z-a]`, a range that runs backwards.
   The `globset` crate, which parses the patterns, rejects it whether or not
   unclosed classes are allowed (`glob.rs` in 0.4.21). A lone `[` would not
   serve: the `ignore` crate builds each `.gitignore` with unclosed classes
   allowed (`gitignore.rs`), so `[` matches itself and the walk reports no
   error. Each of the two tests asserts that both `documents()` and
   `records()` fail. The global excludes alone go untested, since a test
   cannot set them without changing the user's configuration.
4. **The walk starts at the root for both functions.** The design has
   `documents()` and `records()` share one walk that reads the tree's
   `.gitignore` files. A walk started at `docs/adr/` would not read the root's
   `.gitignore`, so REQ-012 starts it at the root, and `records()` keeps the
   files under `docs/adr/`. The record tests cannot show this on the
   repository's tree, where nothing under `docs/adr/` is ignored, so
   `records()` has a test tree of its own, in which a walk started at
   `docs/adr/` would list the file that the root's `.gitignore` ignores.
5. **ADR_DIRECTORY is shared too.** The design lists five patterns and
   constants, and its acceptance criterion forbids a copy of any that `lib.rs`
   exports, while `records.rs` spells out `docs/adr` twice. REQ-004 adds
   `ADR_DIRECTORY` to the list.
6. **Rows are named by their first cell.** The design's examples name a
   Not-members row by its first cell, `vane`, and a Decisions row by its
   record's number, `0014`, which is the link text of its first cell. REQ-001
   gives new messages the first rule and REQ-007's messages the second.
7. **A failure is the message itself.** The design forbids failures that read
   as an `unwrap`. Unwrapping a result that carries the message would still
   print `called Result::unwrap()`, so REQ-001 forbids that too. Returning the
   result from the test would print the message quoted and escaped, after
   `Error:`, so that it no longer begins with the path, and REQ-001 has the
   test panic with the message as written.
8. **A one-line block is a table without a separator.** REQ-005 reports it,
   since the design reads every block of lines that start with `|` as a table.
9. **Messages are asserted whole.** The design has each failure test assert its
   message. REQ-016 makes the messages under "Example Mapping" the ones
   asserted, and has a test assert only the check's own part where the rest
   comes from the operating system or a library. The design gave three of
   those messages; the others follow their shape.
10. **The comparison has a place and a time.** REQ-015 runs the comparison in
    Babbie's checkout, where the ignored tool directories exist, over one state
    of the tree. The evidence, which REQ-018 puts in the patch, records it.
11. **Delivery is a requirement.** The design's constraints keep the change's
    spec, plan and evidence on `main`, and leave the later lanes to choose
    which artifacts become them. REQ-018 makes that a requirement, so that the
    plan carries it.
12. **The year's lower bound has an example.** The accepted dates add
    `0001-01-01` to the design's list, so that a test pins the bound the rule
    states.
13. **The status and order tests lose their absolute paths too.** The design
    names `records.rs` as printing absolute paths through `checks/..`. The
    status test's mismatch message in `readme.rs` does as well, and so do the
    two lists of records that the order test prints when it fails, so REQ-001
    makes their paths relative.
14. **Library text keeps its own paths.** REQ-001 makes relative the paths the
    check writes, not those inside an operating system's or a library's text,
    which REQ-016 leaves out of the asserted part.
15. **A walk error is one that the walk reports.** The design gives an
    unreadable directory and a bad pattern in a `.gitignore` as walk errors,
    and the `ignore` crate reports both. It reports nothing for a `.gitignore`
    it cannot read, so REQ-013 leaves that case out, and "Risks" says what it
    costs.
16. **The separator row is counted too.** The design gives a table's header,
    separator and body rows "each with as many cells as the header", which
    may be read as the body rows alone. REQ-005 counts the separator row's
    cells as well, since in GitHub Flavored Markdown a block whose separator
    row has another number of cells than its header is not a table.
