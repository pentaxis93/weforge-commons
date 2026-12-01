# github-mirrors: implementation plan

Date: 2026-11-23. Status: planned by the hand the Mayor charged on
2026-11-23, from the approved spec, revised from its outside review
([The review's round](#the-reviews-round)), and carrying the operator's
decision on the repositories' names and the Mayor's call on the rename's
timing, as the spec does.
Slug: `github-mirrors`.
Home: weforge-commons, with parts in weforge-infra, the city's repository,
weforge-hub, weforge-method, weforge-explorer, weforge-docket, weforge-internal,
gazette-works and gazette-craft.

**Spec:** `docs/superpowers/specs/2026-11-23-github-mirrors-design.md`
(weforge-commons), cited as "the spec".

> **For agentic workers:** parts 1 and 2 are rig parts, built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor) from the inputs `gc weforge-method derive` makes from
> this plan on weforge-commons' merged `main`. Each part's prose carries what
> its build needs, since a derived brief carries the part and not this
> plan's other sections. Parts 3 to 10 are each one small change in its own
> repository, worked by a hand that the Mayor charges in the city's scope
> ([Who works each part](#who-works-each-part)). The deploy's tasks carry
> the label `deploy` and are the Mayor's to file beneath the change's deploy
> phase. Steps use checkbox (`- [ ]`) syntax, each on one line.

**Goal:** the nine listed repositories have read-only GitHub mirrors,
pushed from Babbie's canonical refs by a service of their own. Every
commit pushed is scanned first, each mirror has its own key, and a mirror
that falls behind is mailed to the Mayor.

**Architecture:** weforge-infra's `ops` crate gains a binary,
`github-mirrors`, with three commands: `run` for the timer, `report` for
the order, and `scan` for the deploy and the seeding task. The `ops` binary
gains `mirror setup`, which the operator runs by hand at a workstation
through `bin/ops`, with their own `gh` login. A new mixin declares the
account, the keys unit, the unit, its binds and its timer, and Babbie's
configuration lists the nine.
weforge-commons records the decision, the city gains an order, and each
repository's README gains its notice.

**Tech Stack:** Rust (weforge-infra's `ops` crate, its pinned toolchain),
NixOS modules, git and gitleaks run as child processes through
`weforge_ops::run::Cmd`, `gh` for the setup, a Gas City order.

---

## Who works each part

| Part | Repository | Rig? | Who works it |
| --- | --- | --- | --- |
| 1 | weforge-commons | yes | a build, derived and slung |
| 2 | weforge-infra | yes | a build, derived and slung |
| 3 | the city's repository (`rad:zBHqhkM1cFioJbwsVithywp6wLVx`) | the city's own (HQ) | a hand in the city's scope |
| 4 | weforge-hub (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`) | no | a hand in the city's scope |
| 5 | weforge-method | yes | a hand in the city's scope |
| 6 | weforge-explorer | yes | a hand in the city's scope |
| 7 | weforge-docket | no | a hand in the city's scope |
| 8 | weforge-internal | no | a hand in the city's scope |
| 9 | gazette-works | no | a hand in the city's scope |
| 10 | gazette-craft | no | a hand in the city's scope |

weforge-method and weforge-explorer are rigs, but parts 5 and 6 are a
README section each. A build's convoy for a paragraph costs more than it
saves, so they go to the hand that carries the other README parts. One
hand can carry parts 3 to 10 in turn, one patch per repository, each merged
by its own repository's rule. `derive` is not run on parts 3 to 10, which
are hand parts.

## The order, and what restarts Babbie

Babbie's configuration reaches it by a deploy of `metal-1`. That deploy
restarts Babbie, and every session with it, whenever Babbie's closure
changes, and a change under `ops/` also restarts every other guest that
carries an `ops` program (weforge-infra's `docs/operations.md`). Such a
deploy runs on Oreb or Mani by the operator's hand, since no session logs
into those machines: at a seam of the builds, the Mayor escalates it as a
proposal that waits, with the commands for the operator to copy, as
weforge-method's `docs/delivery.md` says, and finishes it as weforge-infra's
document says once Babbie is back.

The work plans **one** restart, Deploy task D2. That is possible because
nothing that turns a mirror on is in Babbie's configuration (Decision 1).

| After | What is live | Restarts |
| --- | --- | --- |
| Parts 1, 3–10 merged | the ADR; the README notices; the services repository's new name; the city's order, switched off. Nothing on GitHub | none: no part changes a machine |
| Part 2 merged; D1's fingerprints, if any, merged | nothing yet: Babbie runs the old configuration | none |
| D2, the metal-1 deploy | the account, the keys (made at boot), the unit and its timer, the status file, `github-mirrors` on Babbie's path. Every mirror is `awaiting setup`, and nothing is pushed | Babbie once, and the other guests that carry `ops` once |
| D4, D5, D7, the operator's setups | each set-up mirror pushed within ten minutes, then kept current every minute | none |
| D6, the order switched on | the Mayor's mail when a mirror is behind | none: a city configuration change |

Three things would each need another `metal-1` deploy, and so another
restart:
- a fingerprint for a match in a commit made after D1;
- a rotation of GitHub's SSH host keys;
- a second App for weforge-explorer, if GitHub refuses its workflow push to
  a deploy key.

None of these is planned. Each comes to the Mayor when it happens.

## Global Constraints

- Nothing is created, changed or pushed on GitHub but by the deploy's
  tasks, and the repositories only by the operator's setup.
- The operator's `gh` login is used at their own workstation, by their own
  hand. Nothing of it reaches Babbie, and no session logs into the
  workstations.
- No key, token, ping URL or secret value is printed, logged, committed or
  written into a bead, mail or record. A scan's finding is named by commit,
  file, rule and line, never by its value.
- Until the Mayor mails that gc-main-lane's verify work in its heavy-work
  window is done, no part runs a heavy build, test suite or benchmark on
  Babbie or `metal-1`. weforge-infra's `tests/run` counts, and so does
  `bin/nix build .#ops`, which runs the crate's tests. A build that reaches
  its verification before that mail waits for it.
- weforge-infra is private and this plan is public. A weforge-infra part's
  records stay in weforge-infra. Its patch names no host address, no
  secret's name beyond those in the spec, and no value.
- Each repository's own rules govern its patch: its commit subjects, its
  checks and its merge.

## Decisions this plan makes

1. **The operator's setup turns a mirror on, not a switch in Babbie's
   configuration.** The spec gives each entry an `enabled` switch, so that
   the deploy can turn the mirrors on one at a time. Each turn would be a
   deploy of `metal-1`, and so a restart of Babbie: three restarts where
   one serves. Instead, every listed repository is in Babbie's
   configuration from D2. A repository never pushed is `awaiting setup`. It
   is tried every ten minutes, so that unregistered keys do not knock at
   GitHub every minute, and it becomes live at the first push its key is
   allowed. The operator's setup, which creates the repository and adds its
   key, is the act that enables it. Who runs the setup: the operator, at
   their own workstation, as this plan was made; a session on Oreb over
   SSH from 2026-11-26, by the operator's decision of that day for low
   friction, when their decision of 2026-11-18, about 16:29Z, that
   Babbie's key comes off their devices for security, was not named to
   them, superseded the next day; the operator again from 2026-11-27, when
   they restored the decision of 18 November after the Gazette's report.
   The spec's
   [The GitHub side](../specs/2026-11-23-github-mirrors-design.md#the-github-side-by-the-operators-hand)
   keeps the record.

   The staged order of the spec's deploy stands, gated by the setups:
   D4 before D5 before D7. The guards the switch gave are kept by other
   means:
   - **A stop without a deploy:** a file
     `/var/lib/github-mirrors/hold/<name>`, made by root, holds that
     repository.
   - **A private repository made public by mistake:** a private mirror is
     checked anonymously before every push, not only hourly.
   - **The city live before the seed holds it:** the setup refuses a public
     repository that seed.weforge.build does not hold.

   This departs from the spec's wording and keeps its intent. The Mayor may
   refuse it before the parts are derived.
2. **The commands' names.** The spec names `ops mirror run`, `report` and
   `scan`. They are one binary of the `ops` crate, `github-mirrors`, with the
   commands `run`, `report` and `scan`, installed on Babbie as `follow` is.
   `ops mirror setup` stays a command of `ops`. The operator runs it with
   `bin/ops mirror setup`, which, like `bin/ops backup mirror`, starts `ops`
   without the Bitwarden step. The mixin's option is `weforge.githubMirrors`,
   the spec's `weforge.mirrors` renamed so that it names what it mirrors to.
3. **The keys and the host's snapshots.** The spec says a key rests nowhere
   but its root-only directory. The host keeps local, automatic snapshots of
   its guests' state for rollback, Babbie's included. So a key also rests in
   those snapshots for their retention, readable only by the host's root,
   which already reaches the whole of Babbie. No off-host backup holds a
   key. An unsnapshotted place would cost a change to Babbie's runner for no
   reader the host's root does not already have. The ADR says so in these
   terms.

## Parts, in order

### Part 1: weforge-commons, the record

Repository weforge-commons, rig `weforge-commons`. The record of the
decision that binds every member, as the spec's "The records" sets it out,
with the plan's Decision 1 and Decision 3 where they change what the spec
says. Built by the dispatched path. It merges before D4. The part is done
when its merge is on `main`.

The record is
`docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md`,
titled *36. Radicle is WeForge's only source, and GitHub holds read-only
mirrors of its live repositories*. The records check requires four
sections in order, Status, Context, Decision and Consequences, with
`Date: 2026-11-23` before Status. Its status is `Accepted`: its decisions
are the operator's of 2026-11-22, as ADR 0035's were, and the mechanism is
the approved spec's.

- **Context:** the operator's planning project in the Claude app reads
  GitHub and not Radicle.
- **Decision:**
  - the operator's decisions with their reasons, from the spec's Intent;
  - the table of the nine, from the spec's "The service on Babbie", and
    what is not mirrored and why;
  - a repository is added only by the operator's decision, which amends
    this record and Babbie's list together.
- **Consequences:**
  - the one-way rule and the README notice;
  - a credential per mirror, held on Babbie apart from the workers, with
    its limits stated plainly: a session that escalates with sudo can read
    the keys until the workers' no-root gate lands, and the host's local
    snapshots hold them for their retention;
  - every push is scanned first;
  - a mirror that falls behind reaches the Mayor;
  - the procedures, each step a command.

The procedures:
- **A mirror added:** an entry in Babbie's list, then a deploy, which makes
  its key. Then its public half committed, then `bin/ops mirror setup
  <name>`.
- **A key replaced:** the key's file removed on Babbie, then the keys unit
  run, then the new public half committed, then `bin/ops mirror setup
  --replace-key <name>`.
- **A mirror stopped:** the hold file made.
- **A recall:** what reached GitHub by mistake is met by deleting the
  repository, replacing any secret it held and asking GitHub's support to
  purge cached views. A forced `main` recalls nothing.

The README gains the spec's notice for weforge-commons, with its Explorer
page
`https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
in a `## Source` section before `## Members`.

**Requirements**

1. The ADR records the operator's decisions with their reasons, the nine
   mirrors with their GitHub names and RIDs, the six left out with why, the
   credential and both its limits, and the four procedures.
2. The README's Decisions table lists the ADR, newest first, and the README
   gains its `## Source` section.

#### Task 1.1: the ADR, its row and the README's notice

**Covers:** 1, 2

**Files:**
- Create: the ADR above
- Modify: `README.md`

- [ ] **Step 1: Write the record, its row in the Decisions table, and the `## Source` section.**
- [ ] **Step 2: Run `cargo test`; expected: pass.**
- [ ] **Step 3: Commit, subject `Record that Radicle is WeForge's only source, and GitHub holds read-only mirrors of its live repositories`.**

Verify: `cargo test` passes. The record names the nine mirrors and their
RIDs, the six left out, both limits of the credential and the four
procedures. It holds no host address, no secret's name and no value.

### Part 2: weforge-infra, the mirror service

Repository weforge-infra, rig `weforge-infra`. Everything the spec puts on
Babbie, with the plan's Decisions 1 to 3. Built by the dispatched path. Its
delivery is D2, the Mayor's deploy of `metal-1`. The part is done when its
merge is on `main` and the merged commit's full `tests/run` passes.

**What the build must hold to.** Rust processes start only through
`weforge_ops::run::Cmd` (the source-boundary test enforces it). Tests call
no `rad`, no GitHub and no network: git and gitleaks run on fixture
repositories with `file://` remotes. A storage directory is named by the
RID without its `rad:` prefix, which is also the form systemd's paths and
`open-storage`'s word check accept. No secret value is ever printed or
logged.

**Where the program reads and writes:**

| What | Where | Mode |
| --- | --- | --- |
| the list | `/etc/github-mirrors/list.toml`, or `--list <path>` | world-readable |
| the scan's rules | `/etc/github-mirrors/gitleaks.toml`, or `--config <dir>` | world-readable |
| the scan's allowed fingerprints | `/etc/github-mirrors/.gitleaksignore`, in the same directory | world-readable |
| the known hosts | `/etc/github-mirrors/known_hosts` | world-readable |
| the state | `/var/lib/github-mirrors/state.json` | 0600, the account's |
| the status | `/var/lib/github-mirrors/status.json`, in a directory of mode 0755 | 0644 |
| a hold | `/var/lib/github-mirrors/hold/<name>`, made by root | any |
| the storages | `/run/github-mirrors/storage/<rid>` | read-only binds |
| the keys | `$CREDENTIALS_DIRECTORY/<name>` | the unit's credentials |
| the private keys at rest | `/var/lib/github-mirrors-keys/<name>`, in a directory of mode 0700 owned by root | 0400 |
| the public halves | `/var/lib/github-mirrors-public/<name>.pub`, in a directory of mode 0755 | 0444 |

The list carries the nine entries, as `{ name, rid, visibility,
description }`. It also carries `remote_base`
(`git@github.com:pentaxis93/`), `anonymous_base`
(`https://github.com/pentaxis93/`) and `seed_api`
(`https://seed.weforge.build/api/v1/repos/`). Tests set the bases to
`file://` paths.

**The scan's allow lists.**
- `gitleaks.toml` extends gitleaks' default rules with an allowlist of
  regexes for Radicle's public identifiers, against the secret that a rule
  extracts:
  - `^(did:key:)?z6Mk[1-9A-HJ-NP-Za-km-z]{44}$`, a node ID or DID;
  - `^(rad:)?z[1-9A-HJ-NP-Za-km-z]{25,30}$`, a RID.
- `.gitleaksignore` holds the ten fingerprints of 2026-11-23's scan that
  were judged not to be credentials, each under a comment with its reason.
  The scan passes the file with `--gitleaks-ignore-path`. All ten commits
  are in public repositories:

| Fingerprint | Reason |
| --- | --- |
| `00fff83ab2883642849fb116ae5eae624938fdc3:.beads/issues.jsonl:generic-api-key:310` | a Gas City session's lease fence and provider session id, of a session ended 2026-11-02 |
| `025e7254f9a01b17bf1de80a15cdf81205e25d51:src/marketing/docs/guides/user.md:generic-api-key:137` | a mistyped DID in upstream Radicle's guide |
| `ab59f11727093ff195b51c8208991a54abc951a5:src/ethereum/networks/homestead.json:generic-api-key:14` | upstream Radicle's public Alchemy key, 2022 |
| `ab59f11727093ff195b51c8208991a54abc951a5:src/ethereum/networks/goerli.json:generic-api-key:15` | the same |
| `fd47a329135808ab27d3659e81b952304c29c5b4:src/config.json:generic-api-key:67` | the same, 2021 |
| `cd2fd881bbe594ee06ee4d6a3118645f56291efc:src/config.json:generic-api-key:25` | the same, 2021 |
| `b6537bf2ce92309a50adca7bfcff60275c0f4b7f:src/config.json:generic-api-key:44` | the same, 2021 |
| `086114431b0dc2f6f2afd3e6dee3cc79f5116f61:crates/dispatch/tests/forge.rs:generic-api-key:340` | a short fake DID in a test |
| `086114431b0dc2f6f2afd3e6dee3cc79f5116f61:crates/dispatch/tests/forge.rs:generic-api-key:343` | the same |
| `6b0f1edba7ed76cdb2cda8aa63b2106b2f9ca1bb:crates/gazette-fakes/tests/fakes.rs:generic-api-key:114` | a short fake in a test |

A hold for a finding is released only by a reviewed weforge-infra patch
that adds its fingerprint with its reason, and reaches Babbie by a deploy.

**What is scanned and what is pushed.**
- The scan covers the commits and tags reachable from the refs read and not
  from those last scanned clean: `git log <read> --not <scanned>`. With no
  state, that is the whole history, so a lost state costs a full rescan,
  never a skipped one.
- "Scanned clean at these refs" is kept apart from "pushed". A repository
  awaiting setup, or held, is not scanned again until its refs move.
- The push sends the exact object IDs scanned, never a ref name read again
  from the live storage:
  - `<main sha>:refs/heads/main`, forced;
  - `<tag object id>:refs/tags/<tag>`, forced, for each tag;
  - a deletion `:refs/tags/<tag>` for each tag GitHub holds that Babbie no
    longer does.

  A merge that lands between the scan and the push is therefore not
  pushed until the next run scans it. The hourly repair goes through the
  same path.

**The report.**
- When nothing is behind, `report` ends 0 and prints one line per mirror
  not live (`awaiting setup since <time>`, `held: <reason>`), or nothing.
- When something is behind, it ends 1. Its first line is `behind:
  <names, sorted, comma-separated>`, with `service` among the names when
  the status file is older than fifteen minutes. A line follows per mirror
  behind, with since when and why.
- A mirror behind or failing for more than fifteen minutes is behind. A
  hold made by root is not.
- The city's order keys its mail's dedup on that first line.

**Requirements**

1. `github-mirrors scan <name> [--storage <dir>] [--list <path>]
   [--config <dir>]` scans a listed repository's whole main and tags with
   gitleaks and the allow lists above. It reports a finding by commit,
   file, rule and line alone.
2. The list's reader refuses weforge-infra's RID, a name or RID repeated,
   and a visibility other than `public` and `private`. A repository's
   reader takes the visibility from the identity's `embeds/radicle.json`
   and the canonical `refs/heads/main` and `refs/tags/*`, with
   `safe.directory` set.
3. `github-mirrors run` does the following for each listed repository,
   independently:
   - refuses weforge-infra's RID, a visibility mismatch and a hold;
   - scans what is new, and holds the repository on a finding;
   - for a private mirror, requires an anonymous `ls-remote` to be refused
     before every push;
   - pushes the scanned object IDs, over SSH with that repository's key
     alone and the pinned known hosts;
   - treats a repository never pushed as `awaiting setup`, tried every ten
     minutes.

   It ends 0 whatever any repository's outcome.
4. Hourly, `run` compares GitHub's heads and tags with what it pushed,
   repairs a difference through the same path, and reports any other ref.
5. `run` writes the state and the status. `report` reads the status, as
   above.
6. `bin/ops mirror setup <name>…`, `--check <name>…` and `--replace-key
   <name>` do what the spec's "The GitHub side" says, with `--list <path>`
   and the public halves read from the checkout. The setup refuses a public
   repository that the seed's API does not hold, and resumes a repository
   that an earlier setup of its own started.
7. The mixin `weforge.githubMirrors` declares:
   - the account;
   - the keys unit;
   - the unit, with its opening pre-step for the listed storages alone, its
     binds with the `-` prefix, its credentials, its path and its timer;
   - the files above;
   - the assertion against weforge-infra's RID;
   - the timer among Babbie's health conditions.

   Babbie's list is plain data, which the flake also renders as
   `.#github-mirrors-list` without evaluating a host.
8. Policy checks hold the unit to all of that, and `docs/operations.md`
   describes the mirrors, the report and the procedures.

#### Task 2.1: the scan

**Covers:** 1

**Files:**
- Create: `ops/src/mirror/mod.rs`, `ops/src/mirror/scan.rs`, `ops/src/mirror/list.rs`, `ops/src/bin/github-mirrors.rs`, `os/mixin/github-mirrors/gitleaks.toml`, `os/mixin/github-mirrors/.gitleaksignore`
- Modify: `ops/src/lib.rs`, `ops/Cargo.toml` (the binary), `ops/package.nix` (gitleaks pinned as `WEFORGE_GITLEAKS` and among the check inputs, as `WEFORGE_SEED_SSH_KEYGEN` pins `ssh-keygen`)
- Test: `ops/tests/mirror_scan.rs`, `ops/tests/support/mirror.rs` (fixture repositories)

`scan::scan(repo_dir, range, config_dir) -> Result<Vec<Finding>>` runs
gitleaks' `git` mode. It passes `--log-opts` set to the range,
`--config <dir>/gitleaks.toml`, `--gitleaks-ignore-path
<dir>/.gitleaksignore`, `--redact`, and a JSON report into a private
scratch file. A `Finding` carries the commit, file, rule, line and
fingerprint. The binary's `scan` command prints one line per finding, and
ends 1 on any finding, 0 on none.

Tests, each written to fail first: `a_planted_key_is_a_finding_named_without_its_value`, `a_did_and_a_rid_are_not_findings` (against the secret a rule extracts from a line holding each), `an_ignored_fingerprint_is_not_a_finding`, `a_range_scans_only_new_commits`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the scan, the binary's `scan` command and the two configuration files.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: scan a repository with gitleaks`.**

Verify: the four tests pass under `tests/run --check ops`. A DID planted in
a fixture is not a finding with the shipped `gitleaks.toml`.

#### Task 2.2: the list and a repository's reader

**Covers:** 2

**Files:**
- Create: `ops/src/mirror/repo.rs`
- Modify: `ops/src/mirror/list.rs`
- Test: `ops/src/mirror/list.rs` (unit tests), `ops/tests/mirror_scan.rs`

The list is `List { remote_base, anonymous_base, seed_api, mirrors }`, and
each `Mirror` is `{ name, rid, visibility, description }`, read from TOML.
The reader refuses weforge-infra's RID (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`,
a constant of the module, which a Nix assertion repeats), a repeated name or
RID, and an unknown visibility.

`repo::read(storage, rid) -> Result<Source>` returns:
- the visibility, from `git cat-file -p
  refs/rad/id:embeds/radicle.json`. `{"type":"private"}` is private; an
  absent field is public;
- `main`, the object ID of `refs/heads/main`;
- the tags, as `refs/tags/*` at the top of the storage, never under
  `refs/namespaces/`.

Each git call carries `-c safe.directory=*`. A missing storage directory is
an error of that repository.

Tests, each written to fail first: `the_list_refuses_weforge_infra`, `the_list_refuses_a_repeated_name`, `a_private_identity_reads_private`, `an_identity_without_visibility_reads_public`, `namespaced_tags_are_not_canonical`, `a_missing_storage_is_that_repositorys_error`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the reader and the list's checks.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: read the list and a repository's canonical refs`.**

Verify: the six tests pass under `tests/run --check ops`.

#### Task 2.3: the run

**Covers:** 3

**Files:**
- Create: `ops/src/mirror/run.rs`, `ops/src/mirror/state.rs`
- Modify: `ops/src/bin/github-mirrors.rs` (`run`)
- Test: `ops/tests/mirror_run.rs`

For each mirror, in the list's order and independently:

1. Skip it if a hold file names it.
2. Read the source, and refuse a visibility that differs from the list's.
3. If the refs equal those last pushed, stop there.
4. If they differ from those last scanned clean, scan the new range. On a
   finding, hold the repository with the finding recorded.
5. For a private mirror, run `git -c credential.helper= ls-remote
   <anonymous_base><name>.git` with `GIT_TERMINAL_PROMPT=0`, and refuse to
   push if it succeeds.
6. Push the scanned object IDs to `<remote_base><name>.git` with
   `--porcelain --atomic`, and the deletions with them. With an `ssh` base,
   `GIT_SSH_COMMAND` is `ssh -F /dev/null -i
   $CREDENTIALS_DIRECTORY/<name> -o IdentitiesOnly=yes -o
   UserKnownHostsFile=/etc/github-mirrors/known_hosts -o
   StrictHostKeyChecking=yes -o BatchMode=yes`.
7. Record the outcome.

A repository never pushed whose push is refused at authentication is
`awaiting setup`, not failed. It is tried again ten minutes after its last
try. After its first push, the same refusal is a failure. The run ends 0
unless it cannot read the list or write its state.

Tests, each written to fail first: `unchanged_refs_push_nothing`, `a_moved_main_is_pushed`, `a_rewritten_main_is_forced`, `a_moved_tag_is_forced`, `a_deleted_tag_is_deleted`, `a_visibility_mismatch_pushes_nothing`, `a_hold_file_pushes_nothing`, `a_finding_holds_the_repository_and_pushes_none_of_it`, `a_held_repository_is_not_rescanned_until_its_refs_move`, `a_commit_landing_after_the_scan_is_not_pushed` (the fixture moves `main` between the scan and the push, through a hook of the test), `main`, `a_private_mirror_readable_anonymously_is_not_pushed`, `one_failure_leaves_the_others_pushed_and_the_run_ending_0`, `a_never_pushed_refused_repository_awaits_setup_for_ten_minutes` (the clock a parameter), `a_lost_state_rescans_the_whole_history`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the run and its state.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: push each repository's scanned refs when they move`.**

Verify: the fourteen tests pass under `tests/run --check ops`, and the
source-boundary test still passes.

#### Task 2.4: the hourly comparison

**Covers:** 4

**Files:**
- Modify: `ops/src/mirror/run.rs`, `ops/src/mirror/state.rs`
- Test: `ops/tests/mirror_run.rs`

Once an hour, by the state's time of the last comparison, `run` lists the
remote's refs for each live repository. A difference in `main` or the tags
from what was pushed is pushed again, through Task 2.3's path. Any other
ref is an error of that repository, apart from GitHub's own `refs/pull/*`.

Tests, each written to fail first: `a_remote_main_changed_behind_the_mirrors_back_is_repaired`, `an_extra_branch_on_the_remote_is_an_error`, `the_comparison_runs_once_an_hour`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the comparison.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: compare GitHub's refs with what was pushed every hour`.**

Verify: the three tests pass under `tests/run --check ops`.

#### Task 2.5: the status file and the report

**Covers:** 5

**Files:**
- Create: `ops/src/mirror/status.rs`, `ops/src/mirror/report.rs`
- Modify: `ops/src/bin/github-mirrors.rs` (`report`), `ops/src/mirror/run.rs`
- Test: `ops/tests/mirror_report.rs`

`status.json` holds the run's time and, per repository:
- its state: `live`, `awaiting setup`, `held` or `failed`;
- the commit last pushed, and when;
- since when it has been behind;
- its last error, without a value.

It is written by renaming a temporary file. `report [--status <path>]
[--now <time>]` prints and ends as "The report" above says.

Tests, each written to fail first: `all_current_ends_0`, `awaiting_setup_is_listed_and_ends_0`, `behind_for_sixteen_minutes_ends_1`, `behind_for_ten_minutes_ends_0`, `a_status_older_than_fifteen_minutes_names_the_service`, `the_first_line_names_the_set_sorted`, `no_value_reaches_the_status_file`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the status and the report.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: write the mirrors' status and report what is behind`.**

Verify: the seven tests pass under `tests/run --check ops`.

#### Task 2.6: the operator's setup

**Covers:** 6

**Files:**
- Create: `ops/src/cmd/mirror_setup.rs`
- Modify: `ops/src/cmd/mod.rs`, `ops/src/main.rs` (`mirror setup`), `bin/ops` (`mirror setup` starts `ops` without the Bitwarden step, as `backup mirror` does)
- Test: `ops/tests/mirror_setup.rs`, with a fake `gh` and a fake seed API on the test's `PATH` that record their calls and answer from fixtures

`bin/ops mirror setup [--list <path>] <name>…` reads the list. It reads
each public half from `os/guest/babbie/github-mirrors/<name>.pub`, which
D3 commits. `gh` runs through `Cmd` with the environment its login needs
passed through: `HOME`, `XDG_CONFIG_HOME` and `DBUS_SESSION_BUS_ADDRESS`.
For each name, in this order:

1. For a public repository, refuse unless `<seed_api>rad:<RID>` answers
   200.
2. If `gh api repos/pentaxis93/<name>` answers, resume only if its
   description is this setup's, `… (read-only mirror of rad:<RID>)`.
   Otherwise refuse.
3. `POST /user/repos` with:
   - the name;
   - `private` from the visibility;
   - that description;
   - for a public repository, the Explorer page as its homepage;
   - `has_issues`, `has_wiki`, `has_projects` and `has_discussions` false.
     GitHub documents `has_discussions` for creation alone.
4. `PATCH` the repository with `has_pull_requests` false.
5. `PUT actions/permissions` with `enabled` false.
6. `POST keys` with the public half, `read_only` false, titled
   `github-mirrors`.

The setup stops at the first refusal and names it.

`--check <name>…` changes nothing. It reports every setting that differs
and whether the deploy key is the committed one, and ends 1 when anything
does. `--replace-key <name>` deletes the key titled `github-mirrors` and
adds the committed one. No call prints a key, the public half included.

Tests, each written to fail first: `setup_refuses_a_public_repository_the_seed_lacks`, `setup_refuses_a_foreign_existing_name`, `setup_resumes_its_own_repository`, `setup_makes_the_calls_in_order`, `a_refused_pull_request_switch_stops_the_setup_naming_it`, `check_reports_a_drifted_setting_and_ends_1`, `check_reports_a_wrong_key`, `replace_key_touches_only_the_key`, `a_private_repository_gets_no_homepage`, `gh_gets_its_login_environment`.

- [ ] **Step 1: Write the failing tests listed above.**
- [ ] **Step 2: Run `tests/run --check ops` and see them fail.**
- [ ] **Step 3: Write the setup and the `bin/ops` line.**
- [ ] **Step 4: Run `tests/run --check ops` and see them pass.**
- [ ] **Step 5: Commit, `mirror: set up GitHub's mirror repositories for the operator`.**

Verify: the ten tests pass under `tests/run --check ops`.

#### Task 2.7: the mixin and Babbie's list

**Covers:** 7

**Files:**
- Create: `os/mixin/github-mirrors.nix`, `os/guest/babbie/github-mirrors.nix` (plain data: an attribute set, no module arguments), `os/mixin/github-mirrors/known_hosts` (GitHub's published SSH host keys, with the date read as a comment)
- Modify: `flake.nix` (the mixin among the mixins and its exports; `.#github-mirrors-list`, a JSON rendering of the plain list), `os/guest/babbie/default.nix` (the option set from the list)

The option `weforge.githubMirrors` has `storage`, `storageOwner`,
`remoteBase`, `anonymousBase`, `seedApi` and `mirrors`: an attribute set of
`{ rid, visibility, description }` by GitHub name. Babbie sets the storage
to the operator's `.radicle/storage` and the owner to the operator's user.
The nine come from the spec's table. The builder copies each description
from `rad inspect <rid> --payload` into the list by hand. The mixin
declares:

- `users.users.github-mirrors`, a system user and its group, home
  `/var/lib/github-mirrors` at mode 0755, with `hold/` in it, owned by root;
- `github-mirrors-keys.service`, run as root, oneshot, and required by and
  ordered before the mirror's unit. For each name without a key, it runs
  `ssh-keygen -t ed25519 -N "" -C github-mirrors-<name>` into
  `/var/lib/github-mirrors-keys/<name>`, then copies the `.pub` to
  `/var/lib/github-mirrors-public/`, with the modes in the table above. It
  never overwrites a key;
- `github-mirrors.service`, oneshot, run as the user `github-mirrors`:
  - `path`: git, openssh and gitleaks;
  - `environment.HOME`: `/var/lib/github-mirrors`;
  - `ExecStartPre`: `open-storage`'s pre-step, once per listed storage
    directory, as the storage's owner. `open-storage` warns that it is for
    public storages. Here it opens only the listed directories, and they
    are reached only through this unit's binds, inside a home closed to
    every other account;
  - `BindReadOnlyPaths`:
    `-<storage>/<rid without rad:>:/run/github-mirrors/storage/<rid without rad:>`
    for each mirror;
  - `LoadCredential`: `<name>:/var/lib/github-mirrors-keys/<name>` for
    each mirror;
  - `ProtectSystem=strict`, `ReadWritePaths=/var/lib/github-mirrors`,
    `PrivateTmp`, `NoNewPrivileges`;
  - `ExecStart`: `github-mirrors run`;
- a timer, `OnBootSec=30s`, `OnUnitInactiveSec=60s`;
- the `/etc/github-mirrors/` files of the table;
- `github-mirrors` on the system path, for the order's report and the
  deploy's scan;
- an assertion that no entry's RID is weforge-infra's;
- `weforge.health.conditions` gains `systemctl is-active --quiet
  github-mirrors.timer`.

- [ ] **Step 1: Write the failing policy checks of Task 2.8.**
- [ ] **Step 2: Run `tests/run --check guest-policy` and see them fail.**
- [ ] **Step 3: Write the mixin, the list and the flake's lines.**
- [ ] **Step 4: Run `tests/run --check guest-policy` and see them pass.**
- [ ] **Step 5: Commit, `babbie: mirror the listed repositories to GitHub`.**

Verify: `tests/run --check guest-policy` passes. Evaluating Babbie with
weforge-infra's RID added to the list fails with the assertion's message,
and `nix eval .#github-mirrors-list` evaluates no host.

#### Task 2.8: the policy checks and the operations text

**Covers:** 7, 8

**Files:**
- Modify: `os/checks.nix` (the checks, and the exported-mixins check's list), `docs/operations.md` (a section `## GitHub mirrors`)

The checks, on Babbie's evaluated configuration:
- the unit runs as `github-mirrors`;
- its binds are exactly the listed storages, at the paths of the table,
  each with the `-` prefix, and none of them weforge-infra's;
- its pre-steps open exactly those directories;
- its credentials are exactly the listed names, from
  `/var/lib/github-mirrors-keys`;
- no sops secret and no backup path names `github-mirrors`;
- the timer is among the health conditions;
- the keys unit is ordered before the mirror's unit.

The operations section says what runs and where, how to read the report,
and the four procedures as commands. It also says how a hold for a finding
is released, what to do when GitHub rotates its host keys, and that each of
these needs a deploy of `metal-1`.

- [ ] **Step 1: Write the checks.**
- [ ] **Step 2: Run `tests/run --check guest-policy`, and see it pass with Task 2.7's mixin and fail with a fixture that binds weforge-infra's storage.**
- [ ] **Step 3: Write the operations section.**
- [ ] **Step 4: Run the full `tests/run`.**
- [ ] **Step 5: Commit, `babbie: hold the mirror's unit to its policy`.**

Verify: the full `tests/run` passes. The fixture with weforge-infra's
storage fails `guest-policy` with a message that names the bind.

### Part 3: the city's repository, its notice and its order

Repository `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city's, worked by a hand
in the city's scope. Its name is `weforge-city`, on Radicle and on GitHub. The
part merges before D7. The part is done when its patch is on the city's
`main`.

**Requirements**

1. The README gains the spec's notice with the Explorer page, naming its
   mirror `https://github.com/pentaxis93/weforge-city`. The page is live once
   the seed holds the city, which comes before D7.
2. `orders/github-mirrors.toml` runs the report every five minutes, and
   does nothing unless `WEFORGE_GITHUB_MIRRORS` is `on`.

#### Task 3.1: the notice and the order

**Covers:** 1, 2

**Files:**
- Modify: `README.md`
- Create: `orders/github-mirrors.toml`

```toml
# github-mirrors: mail the Mayor when a GitHub mirror is behind. Off until
# city.toml sets WEFORGE_GITHUB_MIRRORS = "on" in an override
# (weforge-commons' github-mirrors plan, deploy task D6).
[order]
scope = "city"
no_work_gate = true
trigger = "cooldown"
interval = "5m"
timeout = "1m"
exec = '''
[ "${WEFORGE_GITHUB_MIRRORS:-off}" = on ] || exit 0
status=0
report=$(github-mirrors report) || status=$?
[ "$status" -eq 0 ] && exit 0
[ "$status" -eq 1 ] || exit "$status"
set=$(printf '%s\n' "$report" | sed -n '1s/^behind: //p')
gc mail send mayor --notify --dedup "github-mirrors:$set" \
  -s "github-mirrors: a mirror is behind" \
  -m "$report

Rerun 'github-mirrors report' on Babbie for the present state."
'''
```

While the switch is off, the order exits before it calls the report. A
report that cannot run ends with a status other than 0 or 1, and the order
then fails without mailing. An order that keeps failing reaches the Mayor
by the watchdog (weforge-method's ADR 0035).

- [ ] **Step 1: Write the README section and the order.**
- [ ] **Step 2: Check that `gc order list` names `github-mirrors`.**
- [ ] **Step 3: Commit and merge by the city's rule, subject `Say where the city's source is, and watch its GitHub mirrors`.**

Verify: the README's section names `github.com/pentaxis93/weforge-city`;
`gc order list` shows `github-mirrors`, and its script run with the switch
unset ends 0 and sends nothing.

### Part 4: weforge-hub, its name and its notice

Repository `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, the client and seed services
repository, worked by a hand. Its Radicle project name becomes
`weforge-hub`, the name weforge-commons' ADR 0024 gives the Hub's code, by
the operator's decision of 2026-11-23. It takes that name now, ahead of the
factory's rename, by the Mayor's call of 2026-11-23, so that its mirror is
created under its final name and `weforge` stands free for the factory;
ADR 0024's order says so. Its delegates are Babbie, Mani and Oreb, and an
identity revision is accepted by a majority of them, so Babbie proposes the
rename and a workstation accepts it. The `weforge` command, its crates and
its binaries keep their names. It merges before D5. The part is done when
its patch is on `main`, the identity's name reads `weforge-hub`, and
weforge-commons' tables name it so.

**Requirements**

1. The identity's project name is `weforge-hub`, with its description,
   default branch and canonical-refs rule unchanged.
2. The README gains the spec's notice with its Explorer page, naming its
   mirror `https://github.com/pentaxis93/weforge-hub`. Where the README
   and `release/install.sh` call it the weforge repository, they name it
   `weforge-hub`. Its records keep their text.
3. weforge-commons' members table names it `weforge-hub`, and so does
   the attics table where it names it as a successor.

#### Task 4.1: the rename to weforge-hub, and the notice

**Covers:** 1, 2, 3

**Files:**
- Modify: `README.md`, `release/install.sh`
- Modify, in weforge-commons: `README.md`

- [ ] **Step 1: Read the payload with `rad inspect rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --payload`.**
- [ ] **Step 2: Run `rad id update --title "Rename the services repository weforge-hub" --payload xyz.radicle.project name '"weforge-hub"' --repo rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, and ask the Mayor for a workstation's acceptance of the revision it names.**
- [ ] **Step 3: Read the payload again: the name is `weforge-hub`, and the rest is as Step 1 read it.**
- [ ] **Step 4: Add the `## Source` section to `README.md`, and name the repository `weforge-hub` where the README and the install script call it the weforge repository.**
- [ ] **Step 5: Run the checks its `AGENTS.md` names, under the Global Constraint on heavy work.**
- [ ] **Step 6: Commit, and merge by its rule.**
- [ ] **Step 7: In weforge-commons, name it `weforge-hub` in the members and attics tables, and merge by that repository's rule.**

Verify: `rad inspect rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --payload` shows
`"name": "weforge-hub"`, and no other WeForge repository carries that
name. `README.md` on `main` carries the section with
`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, its Explorer page and
`github.com/pentaxis93/weforge-hub`. weforge-commons' README names it
`weforge-hub`.

### Part 5: weforge-method, its notice

As Part 4's notice, for weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`),
worked by a hand. It merges before D5.

**Requirements**

1. The README gains the spec's notice with its Explorer page.

#### Task 5.1: the notice

**Covers:** 1

- [ ] **Step 1: Add the `## Source` section to `README.md`.**
- [ ] **Step 2: Run the repository's checks.**
- [ ] **Step 3: Commit, and merge by its rule.**

Verify: `README.md` on `main` carries the section with its RID and Explorer
page.

### Part 6: weforge-explorer, its notice

As Part 4's notice, for weforge-explorer (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`),
worked by a hand. It merges before D5. Its workflows stay as they are,
since Actions is off on its mirror.

**Requirements**

1. The README gains the spec's notice with its Explorer page.

#### Task 6.1: the notice

**Covers:** 1

- [ ] **Step 1: Add the `## Source` section to `README.md`.**
- [ ] **Step 2: Run the repository's checks.**
- [ ] **Step 3: Commit, and merge by its rule.**

Verify: `README.md` on `main` carries the section with its RID and Explorer
page.

### Part 7: weforge-docket, its notice

As Part 4's notice, for weforge-docket (`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`),
worked by a hand. It merges before D4, since weforge-docket is mirrored
first.

**Requirements**

1. The README gains the spec's notice with its Explorer page.

#### Task 7.1: the notice

**Covers:** 1

- [ ] **Step 1: Add the `## Source` section to `README.md`.**
- [ ] **Step 2: Run the repository's checks.**
- [ ] **Step 3: Commit, and merge by its rule.**

Verify: `README.md` on `main` carries the section with its RID and Explorer
page.

### Part 8: weforge-internal, its notice

As Part 4's notice, for weforge-internal (`rad:z3dAKigw9d31yebBYECBqDH7nDHEc`),
worked by a hand. It merges before D5. Its section leaves out the clause
that names the Explorer page.

**Requirements**

1. The README gains the spec's notice, without the Explorer page.

#### Task 8.1: the notice

**Covers:** 1

- [ ] **Step 1: Add the `## Source` section to `README.md`.**
- [ ] **Step 2: Run the repository's checks.**
- [ ] **Step 3: Commit, and merge by its rule.**

Verify: `README.md` on `main` carries the section with its RID and no
Explorer link.

### Part 9: gazette-works, its notice

As Part 4's notice, for gazette-works (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`),
worked by a hand. It merges before D5.

**Requirements**

1. The README gains the spec's notice with its Explorer page.

#### Task 9.1: the notice

**Covers:** 1

- [ ] **Step 1: Add the `## Source` section to `README.md`.**
- [ ] **Step 2: Run the repository's checks.**
- [ ] **Step 3: Commit, and merge by its rule.**

Verify: `README.md` on `main` carries the section with its RID and Explorer
page.

### Part 10: gazette-craft, its README

Repository gazette-craft (`rad:zHJVYL5q3WW7umfLXAab65pLEB5a`), worked by a
hand. It has no README. It merges before D5. Gazette's key is among its
delegates, and Babbie, also one, merges.

**Requirements**

1. A `README.md` holds:
   - the title `gazette-craft`;
   - its Radicle description;
   - a sentence on what the repository holds, read from its tree;
   - the spec's notice with its Explorer page.

#### Task 10.1: the README

**Covers:** 1

- [ ] **Step 1: Write `README.md`.**
- [ ] **Step 2: Commit, and merge by its rule.**

Verify: `README.md` on `main` exists and carries the section with its RID
and Explorer page.

## The deploy

Each task below carries the label `deploy`, and the Mayor files it beneath
the change's deploy phase.
- D1 waits on Part 2's merge, and each later task on the one before it.
- D4 also waits on Parts 1 and 7, and D5 on Parts 4–6 and 8–10.
- D7 also waits on Part 3 and on the adoption arc's task that seeds and
  lists the city's repository, filed under Clean City. The edge `bd dep
  add <D7> <that task>` is written once both beads exist. The plan's bead
  names that task's store ID.
- That seeding task in turn waits on D2, for the installed scan its
  secret check runs. That edge is the Mayor's to write.

The rest of the deploy waits on nothing outside this change.

### D1: the scan, before the deploy

After the Global Constraint on heavy work allows it, build `ops` from
Part 2's merged commit on Babbie (`bin/nix build .#ops`, which runs the
crate's tests). Then, for each of the nine, run `result/bin/github-mirrors
scan <name> --storage ~/.radicle/storage --list <the rendered list>
--config os/mixin/github-mirrors`, where the rendered list is
`bin/nix build .#github-mirrors-list`'s output.

- A finding is judged without its value.
- A credential stops that repository and goes to the liaison.
- A finding that is not a credential becomes a fingerprint, with its
  reason, in a reviewed weforge-infra patch that merges before D2.

Record the counts, not the values, in weforge-infra's evidence. The city's
repository is scanned here too. Its own seeding task scans it again before
the seed takes it.

### D2: the metal-1 deploy

The operator deploys `metal-1` from Oreb or Mani by their own hand, on the
Mayor's proposal that waits, with the commands to copy, as "The order, and
what restarts Babbie" says. The commit deployed is the tip of
weforge-infra's `main` that carries Part 2 and D1's fingerprints, after its
full `tests/run`. The deploy is finished as weforge-infra's operations
document says. **This is the change's one planned restart of
Babbie.** Then, on Babbie:

- the nine `.pub` files are in `/var/lib/github-mirrors-public/`, and no
  key file is readable by the operator's user;
- `github-mirrors.timer` is active;
- `github-mirrors report` ends 0, with a line per mirror awaiting setup.

### D3: the public halves

A hand copies the nine `.pub` files from `/var/lib/github-mirrors-public/`
into weforge-infra at `os/guest/babbie/github-mirrors/<name>.pub`, in a
patch merged by its rule. Babbie reads none of them, so the patch needs no
deploy.

### D4: the first mirror, by the operator's hand

The setup is a one-off act on the operator's own account, so it is theirs.
The Mayor sends the liaison the setup for weforge-docket alone, and the
liaison puts it to the operator. On Mani or Oreb, in weforge-infra at D3's
merged commit, with their own `gh` login, which never reaches Babbie, the
operator runs:

```sh
bin/nix build .#github-mirrors-list
bin/ops mirror setup --list result weforge-docket
bin/ops mirror setup --check --list result weforge-docket
```

Until the operator runs it, the service keeps weforge-docket awaiting
setup, and nothing is pushed. The operator tells the liaison the check's
exit status; the Mayor proves the rest from Babbie, with
`github-mirrors report` and the public mirror read over HTTPS without a
login. Within ten minutes of the setup:
- weforge-docket's `main` on GitHub equals Babbie's;
- its README shows the notice;
- the check ends 0;
- `github-mirrors report` shows it live.

### D5: the other seven but the city, by the operator's hand

As D4, for weforge-hub, weforge-commons, weforge-method, weforge-explorer,
weforge-internal, gazette-works and gazette-craft, in one setup and one
check. Then prove:

- each mirror's `main` and tags equal Babbie's canonical refs;
- weforge-explorer's push carried its seven workflow files. If GitHub
  refuses that push to a deploy key, weforge-explorer stays failed and the
  choice goes to the liaison: a second App for that one repository (a
  deploy of `metal-1`), or a change to weforge-explorer;
- each key's reach, by means that cannot write: weforge-docket's key fails
  `ls-remote` of weforge-internal, and is refused a `push --dry-run` to
  weforge-commons;
- an anonymous `ls-remote` of weforge-internal is refused;
- a merge to a listed `main` reaches GitHub within two minutes;
- the check ends 0 for all seven. A refusal to turn pull requests off goes
  to the liaison and is not left open.

### D6: the order on

A hand adds to the city's `city.toml`, merged by the city's rule:

```toml
[[orders.overrides]]
name = "github-mirrors"
[orders.overrides.env]
WEFORGE_GITHUB_MIRRORS = "on"
```

Then the Mayor proves the order by stopping `github-mirrors.timer` on
Babbie, a privileged act that is the Mayor's alone. Within twenty minutes
the Mayor has the order's mail, naming `service`. The Mayor then starts the
timer again, and the next report ends 0. The stopped timer also fails
Babbie's health condition for those minutes, so `babbie-healthy` goes down
and the wake sweep mails the Mayor of it. The Mayor expects that mail, and
tells the liaison beforehand so that the operator is not alarmed.

### D7: the city's mirror, last, by the operator's hand

Blocked by the adoption arc's seeding task. That task runs, before the seed
takes the city, `github-mirrors scan weforge-city --storage
~/.radicle/storage` with the binary and configuration installed at D2. Once
the seed holds the city, the Mayor sends the liaison the setup for
`weforge-city`, and the operator runs it as in D4; the setup itself refuses
while the seed does not hold it. Its push is proved as D4's. The change is
complete after this task, with the spec's Completion checked against the
deploy's record.

## Self-check against the spec

| Spec | Where |
| --- | --- |
| The service, the account, the binds, the opening, `safe.directory`, the assertion, the host keys | Tasks 2.2, 2.3, 2.7, 2.8 |
| The credential, the keys unit, `LoadCredential`, no backup | Tasks 2.7, 2.8; Decision 3 |
| The program's steps 1 to 6 | Tasks 2.1–2.4 |
| The status file, the report, the order, `--notify`, the dedup key, the switch | Tasks 2.5, 3.1; D6 |
| The GitHub side, `--check`, the procedures, the residual | Task 2.6, Part 1, Task 2.8 |
| The README notice, gazette-craft's README, the city's link | Parts 1, 3–10 |
| The records | Part 1; Task 4.1 for the members and attics tables |
| The rename | Task 4.1 |
| Testing | Tasks 2.1–2.8 |
| The deploy and its proofs, the staged first push, the city last | D1–D7; Decision 1 |
| `ops mirror scan` for the seeding task | Task 2.1; D1; D7 |

## The review's round

A fresh Opus reader, given the spec, the plan, the charge and the code,
read only, reviewed the first draft on 2026-11-23. It found thirteen
problems. Each was checked against the code, and all were taken. The
draft's form also parsed under `derive --dry-run`.

1. **Commits could be pushed unscanned**, if a merge landed between the
   scan and a push by ref name. Taken: the push sends the scanned object
   IDs (Part 2, "What is scanned and what is pushed").
2. **The order could not read the status file** in a home of mode 0700.
   Taken: the home is 0755, and the state alone is 0600.
3. **D1 could not run before D2**, which writes `/etc/github-mirrors/`, and
   the seeding task had no scanner. Taken: `--list` and `--config`, D1 run
   from the merged commit, and an edge from the seeding task to D2 for the
   Mayor to write.
4. **Fingerprints belong in `.gitleaksignore`**, not in the configuration.
   Checked against gitleaks 8.30.1's `--gitleaks-ignore-path`. Taken, with
   a test that a DID's extracted secret matches the allow list.
5. **The operator's commands would fail.** `nix run .#ops` finds no
   `mainProgram`, D4's check named every repository, `--list` was not
   passed, and `Cmd` clears the environment `gh`'s login may need. Checked:
   `bin/ops` already starts `backup mirror` without Bitwarden. Taken:
   `bin/ops mirror setup`, `--check <name>…`, `--list`, and `gh`'s
   environment passed through with a test.
6. **The public halves were unreadable** without sudo. Taken: they go to a
   directory readable by all.
7. **Decision 1 lost guards.** Taken:
   - a hold file, for a stop without a deploy;
   - the anonymous check before every push to a private mirror;
   - the setup refusing a public repository that the seed does not hold;
   - the procedures reworded without "enabled";
   - a wrong key is caught by the deploy's check within ten minutes.
8. **Restarts.** Taken: the three unplanned restarts are named; D2 deploys
   the commit with D1's fingerprints; the city is scanned at D1; D6 warns of
   `babbie-healthy`.
9. **Derived briefs were garbled**, since `derive` keeps a step's wrapped
   lines. The Decisions also do not reach a derived brief. Taken: each step
   on one line, Part 2's prose carries its paths, allow lists, scan and push
   rules and report, and the parts are derived from merged `main`.
10. **The report contradicted D2**, and a stale status had no name in the
    dedup key. Taken: the report ends 0 with lines for mirrors not live,
    and `service` names a stale status.
11. **Scan load:** a repository awaiting setup was rescanned every ten
    minutes. Taken: "scanned clean" is kept apart from "pushed".
12. **Smaller points.** Taken:
    - storage directories are named without `rad:`;
    - the exported-mixins check lists the new mixin;
    - the list is plain data;
    - descriptions are copied by hand;
    - the setup resumes its own repository;
    - the anonymous check runs without a credential helper or prompt;
    - the unit gets its path and `HOME`;
    - the rename of the option is stated;
    - `open-storage`'s warning is answered.
13. **Privacy:** Decision 3 named the host's snapshot layout, and the plan
    named guests. Taken: both are worded generically.
