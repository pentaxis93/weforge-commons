# Hardened repository checks, November 2026

Record of the change that made weforge-commons' checks fail with a message
that begins with the file's path wherever they panicked, misled or passed on
malformed input, made a decision record's `Date:` line hold a date that
exists, and had the walk read the files that the tree's own `.gitignore`
files do not ignore, dot directories included. It belongs to the
spec (`docs/superpowers/specs/2026-11-05-commons-check-hardening-design.md` at `93b5e31`) and
the plan (`docs/superpowers/plans/2026-11-05-commons-check-hardening.md` at `93b5e31`). Its
slug is `commons-check-hardening`.

The work ran on 2026-11-06 on Babbie, through the build workflow
`superpowers-build`: one implementation lane per task of the plan, each in a
worktree of its own, building the branch
`commons-check-hardening` in order. Every `cargo` command below is Babbie's
`cargo`, weforge-infra's compute client, which runs the command in a mirror
of the tree it starts in, on the pinned toolchain 1.98.1. The build's first
run was stopped on 2026-11-05, after two of its six tasks had passed, because
the compute host's disk had filled; a second run built the branch afresh from
the same approved design and spec, and from the plan on `main`.

## Where the plan was departed from

Nowhere. The code of Tasks 1 to 5 was committed as the plan gives it.

One sentence of the plan is wrong, and was left as it is. Task 5, Step 5 says
that `planning.rs` builds two patterns of its own, which `lib.rs` does not
export. It builds three. Task 5's review found the miscount; it touches no
gate, since the step's first grep, for `Regex::new`, does not cover
`planning.rs`.

The spec and the plan on `main` are the build's approved artifacts without
their front matter. In the spec, each passage that named a bead by its ID now
names what the bead holds, since a public record names a change by its slug
and never by a bead ID, and the three passages that spoke from the build's
directory, where the artifact lies, now speak from `main`.

## The gates

At `e65894c`, in its worktree:

- `cargo test`: 49 tests passed and none failed, 9 in `links.rs`, 15 in
  `planning.rs`, 14 in `readme.rs` and 11 in `records.rs`. The 26 tests that
  the change found keep their names.
- `cargo clippy --all-targets -- -D warnings`: no warning.
- `cargo fmt --check`: no difference.
- `Cargo.lock` holds `ignore` 0.4.34 and the fifteen crates it brings.

## Today's failures, against the new checks

Each input of the spec's "What fails today" was applied alone to a fresh copy
of `e65894c`, and `cargo test --no-fail-fast` ran on it. With no input applied,
all 49 tests passed.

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
`tar` at 2026-11-06T10:32Z, leaving out `.git` and `target/`, of the checkout
on `main` at `0ac1e18`, with the untracked `docs/superpowers/builds/` in it.
The copy's `checks/`, `Cargo.toml` and `Cargo.lock` were replaced by those of
`e65894c`, and a scratch test, never committed, listed the copy's documents
with `main`'s walk of `0ac1e18` and with the new `documents()`. It ran through
Babbie's `cargo`, so it walked the compute mirror of the copy, which keeps the
tool directories. `tar` reported that `.beads/dolt/server.log` changed while it
was read; `.gitignore` ignores it.

Both walks listed the same 92 documents, 53 of them in the untracked
`docs/superpowers/builds/`. `.beads/README.md` was present and listed by
neither: the old walk entered no dot directory, and the new one left the file
out through the root `.gitignore`'s `.beads/*`, an anchored pattern, which
matched through the root's `checks/..`.
