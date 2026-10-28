# Ecosystem repository, October 2026

Record of the project that created weforge-ecosystem
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), WeForge's private planning repository,
and landed its ten parts in other repositories. It belongs to the
[spec](../superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md)
and the [plan](../superpowers/plans/2026-10-27-ecosystem-planning-repository.md),
and its home issue is `640b342337ad315a02452afcfcc2abdc6064b13a` in this
repository. Commands and their observed results; where a result comes from a
session's own report rather than a command rerun for this record, the step
says so.

Everything ran on 2026-10-27 on the development host, under the Radicle
identity babbie (`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`)
with `rad` 1.10.3. The operator authorized the run end to end: merges in
every repository, the issues, the outline edits and the closing of the home
issue.

## Step 1: The identity

`rad init` created the repository private, with babbie as its only delegate.
Identity revision `b92c1545089a81b1a2f454101295a233e7738746` ("Add the
workstation delegates", parent `cfccad0008257ae13ce7c9604aba432765d3a30e`)
added the two workstations, so that the record does not depend on one host.
It is accepted with quorum.

```
$ rad inspect rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY --identity
  "delegates": [
    "did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD",
    "did:key:z6MkjhPJfa5NTXyCzafzYns8BgQVois3BDxjPm8oJhbduf5F",
    "did:key:z6MkvmyaPn1RRY3T2CcRxRWQjCgkapnVbQSdyzKRpAiMZgjh"
  ],
  "threshold": 1,
  "visibility": {
    "type": "private"
  }
```

The delegates are babbie, mani and oreb, weforge's set. No allow-list entry or
remote was added.

The operator is asked to run `rad seed rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` on
mani and on oreb. When this record was written it had not been done:
`rad sync status rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` lists babbie alone, so the
repository, its issues and its patch exist only on babbie's node until then.

## Step 2: The repository's own patch

Patch `2a1806eb30b25be35395d9935b7998b5fb0cb811`, "Create the ecosystem
planning repository", carried AGENTS.md with the ecosystem seat,
`checks/check.py`, ADRs 0001 to 0005, `docs/planning.md`, the README and the
project's spec and plan. Before it opened, the whole branch had a review at
the most capable tier. Its one Important finding, telling a seat session from
a change homed here in AGENTS.md, was fixed in `3fcaacf` and confirmed by a
scoped re-review, and the minor findings were fixed in `c91032c`. The accepting
review is recorded on revision `2a1806eb` (range `7ef5699..c91032c`).

Ship reshaped the history only: nine commits became five, with a tree
byte-identical to `c91032c`, published as revision
`6ecc5d5a091dd85c08331abe1cde807f543f8cf5`. The recorded review counted by
ship's fingerprint rule (`8b2cda4d…ab22e8` before and after), and `main`
fast-forwarded from `7ef5699` to `4c07ec1daa031aaf5099e232265212ebd6b6ef86`.

```
$ rad patch show 2a1806eb30b25be35395d9935b7998b5fb0cb811 --repo rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY -v
│ Head     4c07ec1daa031aaf5099e232265212ebd6b6ef86
│ Base     7ef5699ecfc357e8c7434e892282764b27abf90a
│ Status   merged
$ python3 checks/check.py        # at 4c07ec1
Validated 5 decision records
Validated 31 documentation links
Validated 17 repository rows and 5 decision rows in README.md
```

The commits before the head fail the check, because the check arrives before
the files it validates. The series was kept so, since the merge is a single
fast-forward and no one runs those commits alone.

## Step 3: The home issue and the parts

The home issue `640b342337ad315a02452afcfcc2abdc6064b13a`, "Create the
ecosystem planning repository", names the spec and plan, lists the ten parts
in order and states its completion condition: every part solved, the
outline's decision lines citing this repository, the operator holding the
proposal for the Current focus rule, and this file on `main`. Its comment
`63d5c74` lists each part's issue.

Each part is an issue in its own repository, labelled `sub-issue`, whose first
body line is `Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY)
issue 640b342337ad315a02452afcfcc2abdc6064b13a.` (ADR 0004). For each part,
`rad issue show <id> --repo <rid>` shows `Labels sub-issue`, `Status closed
(solved)` and that first line with the home's full ID.

## Step 4: The parts

Every part is a Radicle patch to its repository's `main` whose description
says `Resolves issue <sub-issue id>.`. After the part's task review passed,
the controlling session opened its patch and recorded that review as an
accepting review on the first revision. A ship session then merged it: in every part the recorded
review counted by ship's fingerprint rule and no new review ran. After the
merge the ship session commented the patch and merged commit on the sub-issue
and marked it solved, keeping the label. For each part,
`rad patch show <patch> --repo <rid>` shows `Status merged` with the merged
commit as head, and `git log -1 rad/main` in the repository's clone shows the
same commit.

1. **weforge** (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`). Sub-issue
   `596aaefd4410a355174aa002e3ad7ef8e058918f`, patch
   `fe8c13fcc725cf607522ebcb51cf4243e6ba155d`, merged as
   `d6180165834ad869d5f05fe86e36003a7e59e20a`. ADR 0001 is marked superseded
   by ecosystem ADR 0001, ADR 0002 marked moved and still in force, the
   README's sentence on ecosystem decisions removed and the pointer added.
   Check: `cargo fmt --check`, exit 0, at commit and on the final tree; the
   wider Cargo suite was not run for this documentation change. Reshape
   changed the subject to `docs: hand ecosystem decisions to
   weforge-ecosystem`.
2. **weforge-method** (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). Sub-issue
   `cd07c88ae3e7c68e532cde2e5c739e4748a15f02`, patch
   `7912eab92ef146c0179edc6ba9a4e4e54463a759`, merged as
   `83e873bc294d62d9d05953e80c2d40e5511a12e3`. The routing answer in
   brainstorming, the `### Sub-issues` section of the radicle skill, the
   connect step's paragraph, roadmap entries, the pointer and the Method's
   ADR 0014. One fix round before review passed. Reshape added a body to the
   commit; the tree was unchanged. Check: `python3 checks/check.py`, exit 0,
   `Validated 11 answers in the files that hold them`. Delivery followed the
   Method's `docs/delivery.md`: the host refresh reported `83e873b`, the
   installation check printed 11 `ok:` lines, and fresh Claude Code
   (`--print`) and Codex (`exec`) sessions in a probe project ran the route
   and saw the new sections.
3. **docket** (`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`). Sub-issue
   `0672637fc551d8f2abddc7d1c79c04eae2716d9f`, patch
   `5b7cdedb020e02eb8fbeb20a455abb5ddc39ab37`, merged as
   `44c76afdd32c0619fd1b99a780dc74f3403515bb`. Docket reads issue labels,
   treats output with no `labels` key as no labels, notes labelled issues in
   the run journal's Sync notes, and gives a labelled issue no new record; a
   record it already has is kept and is neither triaged nor executed. Checks on the final tree: `cargo fmt --check`, `cargo clippy
   --all-targets -- -D warnings` and `cargo test`, all exit 0, 301 tests
   passed. Reshape made no change. The part is on `main` ahead of Deploy
   Docket, as the home's order constraint requires.
4. **weforge-infra** (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`). Sub-issue
   `4c8254f0a22201642cbff532dcd94281df68e3b9`, patch
   `806695de62e3593336598527cee2356012ca82a9`, merged as
   `18b2bbc2d05bb27ff60d8f5200b0a35b09fb1feb`. The pointer. Check: `git diff
   --check`; the Nix checks were not run for this documentation change.
   Reshape changed the subject to `docs: Point at weforge-ecosystem for
   ecosystem decisions`.
5. **gazette-works** (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`). Sub-issue
   `c7db5f398ff0c69fc3369247afc16fc796b33de8`, patch
   `48a0274b17654f1c0fc04fe5cf7b618b92601bab`, merged as
   `bfb7a6703fcb673b8e092741a4f825ba799337d0`. The pointer. Check: `cargo fmt
   --check`, exit 0; tests, Clippy and the live palette test were not run.
6. **weforge-internal** (`rad:z3dAKigw9d31yebBYECBqDH7nDHEc`). Sub-issue
   `791a0891f963088e301ed4d1156478cb35f4a109`, patch
   `526ef3ddd93cd3ba4c350e0aee6c405257e12b11`, merged as
   `006e6e70022ad9d6be5c736ad21f2dae77916dda`. The pointer. Check: `git diff
   --check`; `weforge-internal validate` applies to `compliance/` and
   `marketing/`, which were untouched.
7. **weforge-explorer** (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`). Sub-issue
   `2909887ee7446b7a55fb30d13157b3ed1d207d9d`, patch
   `8b33259991f278da257c41b18f5a3bd2ecb9079f`, merged as
   `189fb17a1b6ea771fef2c14caa47115f8705375b`. A new AGENTS.md with the
   pointer, imported on the first line of CLAUDE.md. Check:
   `scripts/weforge-check`, exit 0 at commit (158 tests passed, build
   succeeded, `Upstream drift check passed: 45 seams against upstream
   e888a949c266.`); ship reran `scripts/upstream-drift` with the same result.
8. **weforge-commons** (`rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`). Sub-issue
   `d9ccc62a3be0645886229bb35e2801cbee722251`, patch
   `ed616aee76ae5b8c39378d15ea2a2ad9f148ea78`, merged as
   `be49c805b39d4ea690f35be4167bd3293c22b12a`. AGENTS.md names
   weforge-ecosystem as the planning home in place of weforge-work. The
   repository has no configured check; `grep -c weforge-work AGENTS.md`
   prints `0`.
9. **weforge-proposals** (`rad:z4W72hnr2d1xZ7k1cN7RGWYywep9k`). Sub-issue
   `1c9ba3d0d71c58174fe56b7427cebefb1efea8ee`, patch
   `9af81610b9269b5ea543008ad0ce6568cef2b4b0`, merged as
   `4bc956117d1343323c8d67e1e4323bbf24d75d38`. The retirement README,
   "Retired on 2026-10-27", naming weforge-ecosystem as a private repository.
   The spec asks that its one open draft, if any, be closed with a pointer;
   there was none, since `rad patch list --all` shows only the merged setup
   patch `44ad946` besides this one. Check: `bin/nix flake check`, exit 0, `all checks passed!`, at commit and
   again at ship; the systems other than x86_64-linux were omitted.
10. **weforge-work** (`rad:z5FC16HK8tZVyRCmuugFxsAwsUiU`). Sub-issue
    `48b7ea563de0d7126f741d910015561c7a0f7cfc`, patch
    `dcf337f0e83a5decfd902e41568715900c2af267`, merged as
    `4a9db3ff69d9423f889c1350707f305eee62be79`. The retirement README, which
    also said the roadmap ledger had been read for decisions still in force;
    that sentence was removed when the harvest was declined (Step 5).
    No check is specified; `git diff --check` passed. Reshape changed the
    subject to `docs: Retire the repository in favour of weforge-ecosystem`
    and added a body. The repository's own rules require acceptance on the
    exact revision merged, so ship also recorded accepting review
    `5c8aead90c34121cf88ba01e9e7e14c6db33a0ef` on the final revision
    `f32d445d047c3739d03c7125ebac107f07d37f19`.

The pointer sentence, "Decisions that bind more than one WeForge repository
are recorded in weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a
private repository; a change that touches such a decision cites the record
there or proposes one.", is found once in the AGENTS.md on `rad/main` of
weforge, weforge-method, docket, weforge-infra, gazette-works,
weforge-internal and weforge-explorer.

## Step 5: The harvest of weforge-work's ledger

weforge-work's roadmap ledger (`.specify/memory/roadmap.md` on `rad/main`
`69bafc1`, version 2.3.0) was read whole against ecosystem ADRs 0001 to 0005,
weforge's and the Method's ADRs and the outline's decision lines. Its 44
entries, 27 decisions and 17 open questions, were judged:

| Judgment | Count | Entries |
| --- | --- | --- |
| Candidate | 10, as 7 proposed records | C-14, C-15, C-17, C-18, C-19, C-22, C-23, C-24, Q-07, Q-12 |
| Already recorded | 8 | C-05, C-06, C-13, C-20, C-27, Q-11, Q-13, Q-16 |
| Overtaken | 26 | the rest |

The candidates were proposed as issue
`b574f029751c377a8307591f9b49b140809fa46a` in this repository, "Proposed ADRs
from weforge-work's roadmap ledger". The operator declined all seven on
2026-10-27 and the issue is closed: weforge-work was retired because its
governance was too cumbersome, and the proposals carry its form, absolute and
negative rules. The ecosystem's records take nothing from the ledger.
weforge-work's patch `72a631dd0bbd82860dd5e663a879ceb3faa1d607`, merged as
`d9060527faa5db8571d3c9f58c684f0b832a092e`, removed the README's sentence on
the ledger.

## Step 6: weforge-speckit-weforge

The paragraph on weforge-speckit-weforge (`rad:z4RxmYmq46bwrPmXYMhtMxAx4e8QB`)
is comment `7c27cd8` on the home issue. In short: it is a public Spec Kit
extension for WeForge governance whose last commit on `main` is `5cca825` of
2026-09-08, one commit after its latest release, v0.5.0 (`git describe` prints
`v0.5.0-1-g5cca825`). Eight issues and one patch, `735c036`, are open, as
`rad issue list` and `rad patch list` with `--repo
rad:z4RxmYmq46bwrPmXYMhtMxAx4e8QB` show; the comment counts seven issues,
missing `86fb0f6`, the oldest. No member
installs it or names it, apart from Docket's design, which lists it as an
earlier-era repository, and this repository's README, which listed it as not a
member. The recommendation was to retire it in a later change, by a README that
names WeForge Method as what replaced it, with that change deciding its open
issues and patch. That change is issue `0e97fb7` in this repository: the
README's notice landed by patch `23bca5c` there, and the operator decided on
2026-10-28 that its open issues and patch stay open.

## Step 7: The outline

Four decision lines that cited weforge's `docs/adr` now cite
weforge-ecosystem's:

- `47ba4fcf-cf40-41c1-a27d-aaec9210c090`, Pins stay the rule (Reliable
  autonomous development): "ADR 0002 in weforge-ecosystem docs/adr".
- `90886d72-0026-468b-a7ca-4479d6830393`, Have the Gazette guest follow
  gazette-works' trunk: the same.
- `1f0727e2-2217-415c-ab22-74a484aecbc6`, the handover brief's inputs for the
  development loop: the same.
- `fff0de62-38d1-42bb-8896-60ae3946e86b`, WeForge command and seed: rewritten
  to the current fact, that cross-repository decisions are recorded in
  weforge-ecosystem (ADR 0001 there, 27 October 2026) and weforge's
  `docs/adr` holds its own from ADR 0003 on.

The proposal for the operator is node `145f840a-80b3-472b-b5a8-737e5df63264`,
a child of the Current focus rule in the operator's branch "How we use this
outline": "Proposed (27 October 2026, ecosystem repository project): when an
item enters focus, its home repository is chosen and written in the item's
first line; the brainstorm may move it and writes the change back. See
weforge-ecosystem ADR 0003." It is left for the operator to fold into the rule
or decline. The project item's bullet `105c56da` records that the proposal
was written beneath the rule.

The project's status line, `5a45e013-8621-45fe-8948-67720e715d1e`, was
rewritten in place as parts closed. When this record was written it read
"parts 10 of 10 solved; evidence and closing under way".

The home issue stays open until this file is on `main`; its closing comment
names that commit.

## Skipped or decided during execution

### The repository's own content

- Wherever the plan writes `<RID>` or `rad:<RID>`, the result is the full
  `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, never `rad:rad:`.
- The check validates the ADRs, then the links, then the README. While Phase A
  was being written it failed on files later tasks created; that was expected.
- vane alone may carry "none yet" in its RID cell, because it is not a Radicle
  repository yet.
- The `gazette` record's RID, `rad:z39t2QoozxYt6GFTXXZQFDyT2P6xE`, comes from
  weforge-infra's `docs/evidence/2026-10-gazette-launch.md`. It is not in this
  host's `rad ls`, because Gazette's key is its only delegate.
- The earlier private weforge (`rad:z3fE3U8LRdvp5L7T6Kt6Ai4JBiMc2`) is listed
  as retired on 2026-10-01, the date of its last commit, "Point to the weforge
  repository". weforge-gylf-ops is listed as retired on 2026-10-22, replaced
  by weforge-infra, as its README says.
- The README's retired row names weforge-ops, where `rad ls` names the same
  repository weforge-weforge-ops; the RID, `rad:z3ndq6bqb61mu7hUwfwFjZDZNJEJb`,
  is the same.
- weforge-commons is listed as dormant since 2026-09-24, its last activity (a
  patch commit of that date); the last commit on its `main` before this
  project is of 2026-09-22.
- This repository keeps each homed project's spec, plan and evidence on
  `main`. The Method's ship guidance removes such working files before merge;
  AGENTS.md says otherwise for this repository, and it takes precedence.
- `rad ls` also shows weforge-attic (`rad:z3Wc9jYEoyPA4X6BrmZmkeZr3MHaU`),
  weforge-gazette (`rad:z4EJvKH61Wd77kD71fzmkM5SfM1x2`) and
  weforge-original-database-archive (`rad:z4GUYvK2PbF5R214XPeD9VHaU3Gcz`).
  The spec does not name them, so the README leaves them out until the
  operator says where they belong.
- A minor finding was left: the check's table-separator test also accepts a
  row of empty cells (`| | |`).

### The plan and the spec

- The plan is a working file, and some of its lines were superseded by rulings
  rather than rewritten. Lines 19, 45, 77 and 104 still describe replacing the
  RID placeholder, which now reads circularly since the replacement was made.
  Line 121's expected check order gave way to the order above. Line 238 takes
  the `gazette` RID from `rad ls`; it came from weforge-infra's evidence.
  Line 371 expects `Validated 6 answers`; the Method's check already printed
  10, and the routing answer made 11. Line 549 counts four ecosystem ADRs;
  five were used. Task 10's Step 7 says reconcile needs no change; see Docket
  below.
- The plan's global constraints ask for commit subjects without a prefix.
  Reshape in weforge, weforge-infra and weforge-work matched each repository's
  own convention and added `docs:`. The subjects were accepted as merged,
  since rewriting a shared `main` costs more than one prefix.
- The spec says "first four records" (lines 275 to 278 and 488), although its
  amendment, named in its "Resolved during review", adds ADR 0005. The spec
  is the approved record and was not rewritten.
- The spec calls both retired repositories public; `rad ls` shows weforge-work
  as private. Both retirement READMEs use the same wording, naming
  weforge-ecosystem as a private repository.

### Order and execution

- The parts in different repositories ran in parallel, since they share no
  files. The harvest (Step 5) ran before weforge-work's retirement part, whose
  README said the ledger was read.
- Docket: Sync's open list is what reconcile treats as the set of open issues,
  so an issue missing from it is taken as solved by others. Leaving labelled
  issues out of that list, as the plan's Step 7 had it, would have marked
  their records solved. Instead Sync keeps labelled open issues in the open
  list and also notes them (`<name>: sub-issues <ids>` or `<name>: no
  sub-issues`), read back by `noted_sub_issues`. Reconcile gives a noted
  sub-issue no new record, and triage and execution skip records whose issue
  is noted. Invalidation by a label operation works unchanged.
- Docket's morning briefing does not show the noted sub-issues; they are in
  the run journal's Sync notes. The spec asks for skipping, not reporting, so
  a later Docket change can add them to the briefing.
- The Docket build stopped three times. The cause was the workspace quota:
  `/var/mnt/scratch/work` has a 1.0 GiB XFS project quota, nearly all used by
  other sessions, which `df` does not show. `/var/mnt/scratch/worktrees` has
  its own 2.0 GiB quota. Docket was built in its worktree's own ignored
  `target/` with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_DEBUG=0`, and the build output was removed after.
- The Method's delivery verified the print and exec half of the "Pointer
  followed" scenario. The interactive and after-compaction runs and the
  qualification scenarios that need the disposable Radicle fixture were not
  run.
- weforge-commons, weforge-explorer and weforge-work select no methodology:
  the Method's route found no `.weforge/method.toml` there. Their ship
  sessions followed the Superpowers integration's `ship.md` directly and added
  no configuration.
- The main checkouts of weforge-commons (on `describe-weforge`) and
  weforge-work (on `wip/standalone-governance-earlier-draft`) were left on
  their branches and not fast-forwarded.
- Pre-existing warnings, not from this project, were left: weforge-explorer's
  `npm audit` findings and bundle-size warning, weforge-proposals' dirty-tree
  warning in the flake check, and stderr noise and a slow-test notice in
  Docket's suite.

### Left for the operator

- weforge-commons' Spec Kit files still name weforge-work as its planning
  context: `.specify/memory/constitution.md` lines 6 and 104, and
  `.specify/extensions/roadmap/roadmap-config.yml` lines 7 and 11. The spec
  scopes the Commons part to its AGENTS.md and the repository is dormant, so
  they were left.
- The seed request (Step 1), the focus-rule proposal (Step 7) and the three
  repositories outside the README.
