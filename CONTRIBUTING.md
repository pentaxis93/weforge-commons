# Contributing to WeForge

WeForge develops in many public Radicle repositories, the members listed in
[README.md](README.md). Each member is owned by its delegates. Anyone may
contribute by opening an issue or sending a patch, which the delegates accept.
This document holds the conventions that span the members. Each convention is
decided in a record in [docs/adr/](docs/adr/), linked where it applies, and the
record governs wherever this document and a record differ.

## How WeForge is planned

WeForge's work is planned in its beads, as
[ADR 0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) decides.
One public [Beads](https://github.com/gastownhall/beads) store, kept in this
repository's `.beads/`, holds every change in flight as an epic and its work
as beads beneath it, with the dependencies between them, who has claimed
what, and the work discovered along the way. A session asks the store what is
ready instead of rebuilding the picture from the repositories, and it files
what it notices at once, linked to the work that revealed it.

Issues are where anyone reports a problem or asks for work. Each member's
issues hold requests for that member, and this repository's issues hold
requests that span members or concern the ecosystem itself. WeForge's own
planning may start from an issue or directly as a bead. Anyone may pick up an
issue, open one, or send a patch, in whatever order they choose; how a
contributor orders their own work is their own affair. Git holds each
change's record: its spec, plan, patches and evidence.

## Reading the planning store

The store's JSONL export, `.beads/issues.jsonl` on `main`, holds every bead
and is refreshed hourly. It opens in any text viewer and imports into `bd`.

The store's full history is published here as the ref `refs/dolt/data`, so
anyone can rebuild its database. Babbie's node,
`z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`, publishes it in its own
namespace; the clone's `rad` remote fetches only the canonical branch, so the
ref is fetched from that namespace by URL. With `bd` 1.3.2 and Dolt 2.6.2
installed, these commands copy the ref into a local bare repository, with
`main` beside it because Dolt reads only from a repository that has a branch,
bootstrap the database from it and list the beads. The local clone is made
without a checkout, so that `bd bootstrap` reads the history from it rather
than from the hub that the tracked `.beads/config.yaml` names for WeForge's
own machines:

```sh
rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && cd weforge-commons
git fetch rad://z4AwmzGV2fgzyck7sCvy8cwNqeJpY/z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD refs/dolt/data:refs/dolt/data
git init --bare ../weforge-dolt.git && git push ../weforge-dolt.git refs/dolt/data:refs/dolt/data main:main
git clone --no-checkout ../weforge-dolt.git ../weforge-beads && cd ../weforge-beads && bd bootstrap --yes && bd list --all
```

The store's writers are WeForge's own sessions, which sync through a hub on
Babbie, the host where they run. A contributor proposes work through issues
and patches.

## One home per change

Every change has exactly one home repository, as
[ADR 0003](docs/adr/0003-one-home-repository-per-change.md) decides.
The home is the repository where most of the change lands. When the subject is
the ecosystem itself, such as a convention every member adopts, a release that
sequences every component's release or a migration that touches every member,
the home is weforge-commons. A change whose substance is private infrastructure
or the private work of running WeForge has its home in weforge-infra or
weforge-internal, even when it touches more than one repository, as
[ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
decides, and its spec, plan and evidence stay there. A spec staged on a branch
here while its home does not exist yet, as
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md) allows, is
for a public home.

The home is part of the change's design, so the brainstorm settles it, and it
may be clear earlier. The home issue names the home as soon as it is known,
and the brainstorm's approved spec confirms it. A session in a member
therefore works a change already placed there. When that change
turns out to reach other repositories, the session takes it back to
weforge-commons, where its home and its parts are settled. The first session
that starts on a change opens the home issue. When the brainstorm then settles
a different home, that issue is closed as routed to the new home issue or, if
its repository still has a part of the change, relabelled a sub-issue of it.

The home holds the spec, the plan, the evidence and the home issue. The home
issue lists the change's parts in each repository involved, their order and the
current state of each. It holds the order and the integration. A part's local
specification lives in its request issue. Each other repository involved holds
one request issue for its part, marked as a sub-issue as the next section
describes. That issue's body states the repository-local change and what
completes it, in full, so that someone who cannot read the home can work the
part and judge it done.

Whether one session works every part from the home, or each repository's own
session takes its part, is decided per change in the home issue. The structure
is the same either way.

A member's checks prove its part, not the change. Whoever closes the last part
goes to the home issue, checks that every listed part is closed and that the
home's own completion condition is met with its evidence recorded, and only
then closes the home issue. A change that spans repositories is finished when
its home issue is closed.

## Home issues and sub-issues

In the planning store, a part of a change worked in another member is a child
bead of the change's epic, labelled `member:<repository>`. A sub-issue is
opened in that member when the part wants public discussion there or the
repository's own loop or session, and it is marked as this section describes.

Radicle issues have a title, a body and free-text labels, and no relation
between a parent issue and its parts, so
[ADR 0004](docs/adr/0004-a-sub-issue-is-worked-from-its-home.md) builds the mark
from a label and a body line. A home issue needs no sub-issue mark; only sub-issues
are marked. A sub-issue carries all of these:

- the Radicle label `sub-issue`, which a reader of the issue list sees beside
  the title;
- a first body line naming the home issue, in the form
  `Part of <home repository name> (<home RID>) issue <full id>.`, where the
  home RID is the home repository's Radicle ID and the full ID is the home
  issue's full Radicle issue ID, not an abbreviation of it, so the pointer
  resolves without a directory listing;
- the change's slug, as a label and as the second body line `Slug: <slug>`,
  as [Filing an issue here](#filing-an-issue-here) describes.

A part whose home is this repository therefore begins:

```text
Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full id>.
Slug: <slug>
```

A sub-issue is worked from its home: read the home issue first and work the
part as the home directs. An unattended loop such as Docket, WeForge's nightly
issue loop, skips a labelled issue, neither triaging nor implementing it.

When the home wants the part's repository to take the part with its own loop
or session, it releases the part by removing the label, in that repository:

```sh
rad issue label --delete sub-issue <issue id>
```

The "Part of" line stays, for context. The label is therefore a state, not a
description: present, it means the home is working the part; absent, it means
the repository is. Whether an issue may be worked on its own is decided from
the issue alone, so a loop or session can tell whether it may work an issue
without reading the home issue.

## Where decisions are recorded

Where a decision is recorded depends on what it binds, as
[ADR 0001](docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md) decides
and [ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
carries forward:

- A decision that binds more than one WeForge repository is an ADR in
  [docs/adr/](docs/adr/) of this repository. The [README](README.md) indexes
  every record, newest first, with its status.
- A decision contained in one repository is an ADR in that repository's own
  `docs/adr/`.
- A decision about WeForge Method is a record in the Method's own series.

The records in this repository use Michael Nygard's form in Markdown: files
named `NNNN-kebab-title.md`, numbered in sequence and never reused, and a
superseded record kept, marked superseded, with a link to the record that
replaces it.

Every member's `AGENTS.md` carries the same sentence pointing its sessions
here:

> Decisions that bind more than one WeForge repository are recorded in
> weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository;
> a change that touches such a decision cites the record there or proposes
> one.

To cite an ecosystem record from a member, name the series and number with this
repository's Radicle ID and the record's path, for example weforge-commons
ADR 0003 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0003-one-home-repository-per-change.md`). A design that departs from
an ecosystem record does not depart silently: it proposes a new record here
first. A repository's own decisions and the Method's stay in their own series.

This repository is public, as
[ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
decides, so anyone can read the record and its reasoning. Anyone may propose a
decision, or a change to one, by opening an issue or a patch here, and the
repository's delegates accept it. A member's public documents state the rules
its own contributors follow, because a contributor reads the member, and link
the record here: the record is the source, and the member's document is where
its reader looks. An ADR whose decision binds outside contributors, such as a
check every change passes or a form a patch takes, names in its Consequences
the public documents that must state the rule, such as a member's
`CONTRIBUTING.md`, and updating them is a part of the change that accepts the
ADR.

## How a change arrives

A change is designed from weforge-commons, as
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md) decides
and the
[instructions for sessions started there](AGENTS.md#sessions-started-here)
describe. The change is brainstormed there, because a session started in
weforge-commons can reach every member and so can split a change or settle
its home, and a session started in a member sees only that member. The change
then reaches a member in one of two forms. When the member is its home, it
arrives as a branch named for the change, holding the approved spec; a fresh
session started in the member, on that branch, plans and executes it as
Superpowers and WeForge Method direct, starting from the spec and needing
nothing from the session that wrote it. When the change is homed elsewhere, its
part arrives as a sub-issue, worked as the previous sections describe.

## Continuous integration

WeForge CI runs a repository's Ambient plan on every push to its default
branch and every patch revision, when the registry entitles the repository and
its delegates have enabled CI. The declaration follows
[ADR 0009](docs/adr/0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
and its explicit switch in
[ADR 0010](docs/adr/0010-a-service-file-carries-an-enabled-switch.md).

To declare CI, commit `.weforge/config.toml` naming the seed:

```toml
[forge]
seed = "seed.weforge.build"
```

Alongside it, commit `.weforge/ci.toml`:

```toml
# WeForge CI runs .radicle/ambient.yaml on every push to the default
# branch and every patch revision, when the registry entitles this
# repository.
enabled = true
```

`enabled` is a top-level boolean and the only key CI currently reads; later
keys can be added without breaking an older poller. A missing file, a missing
key or `enabled = false` means off. Setting it to false keeps the file's
settings for later use. The service reads these declarations from the
canonical default head, so a change proposed in a patch takes effect when the
delegates merge it.

The plan is upstream's `.radicle/ambient.yaml` at the commit under test, read
by the Ambient adapter. `ci.toml` says whether WeForge runs it; the plan says
what runs. Use the actions and syntax in the
[Ambient user guide](https://doc.liw.fi/ambient-ci/userguide.html). A commit
without `.radicle/ambient.yaml` gets no run and no reported result: the
broker's `HasFile` filter passes it over.

For a Rust member, use this standard plan, replacing the example channel with
the channel pinned in that repository's `rust-toolchain.toml`:

```yaml
pre_plan:
  - action: deb_get
    packages: [build-essential, pkg-config, libssl-dev]
  - action: rustup
    channel: "1.98.0"
    profile: default
  - action: cargo_fetch
plan:
  - action: deb_install
  - action: cargo_fmt
  - action: cargo_clippy
  - action: cargo_test
```

The pre-plan downloads the packages, pinned toolchain and crate dependencies
in a networked preparation VM. The actual plan installs those packages and
runs the checks in a fresh VM without network access.

weforge adds `target: aarch64-apple-darwin` to the `rustup` action and appends
these actions to `plan`:

```yaml
  - action: shell
    shell: cargo xtask check-versions
  - action: shell
    shell: cargo xtask check-macos
  - action: shell
    shell: cargo xtask check-publish
```

A member without Rust, including weforge-commons and weforge-method, uses only
this plan, since `git` and `python3` are in the image:

```yaml
plan: [ { action: shell, shell: python3 checks/check.py } ]
```

At its first live run, each member records any adjustments to this sequence
and updates this section with the proven form. Its `AGENTS.md` names checks CI
does not run, so contributors know what still needs local or operator
verification.

The seed's registry grants CI entitlements and names the CI node. Read
`GET /registry/v1/services/ci` on the seed named by `config.toml` to learn that
node's DID and the entitled repositories. A Succeeded job COB of type
`xyz.radworks.job` from that node means the exact commit it names ran in
isolation under the repository's own plan. The job records the commit, node,
outcome and log link and is replicated to the seed. A job by another node is
not WeForge's evidence.

A merge gate that reads these jobs is the next change. CI supplies evidence;
it does not yet enforce merging. The gate must require a Succeeded job for
the exact commit it merges by fast-forward against the current default head.
When the target advances, rebase the patch and obtain a new run before
merging. Changes to `.radicle/ambient.yaml` or `.weforge/` require delegate
handling, because such a patch would test itself under its own rules.

## Filing an issue here

This repository's issues hold two kinds of work. The first is the work of the
repository itself: an ADR to draft, a member to add, a convention to change.
Such a change is homed here and worked under WeForge Method as a change in any
member is. When it spans repositories, its issue is the home issue: the body
lists each part with its repository, its order and its current state, says
whether one session works every part from here or each repository's own
session takes its part, and states the condition that completes the change.

The second is the inbox. A report with no obvious home, such as a problem
whose cause could lie in any of several members, is filed here. An inbox issue
is resolved by routing: whoever takes it finds the repository where the fix
lands, opens a new issue there that states the problem in full, so that its
readers need nothing from this repository, and closes the inbox issue
here with a comment naming the new issue by its repository and full ID. A
report that plainly belongs to one member is filed in that member instead.

Either kind is filed with `rad issue open` in a checkout of this repository.
Give it a title that states the work or the problem, and a body that says what
is wanted and what completes it.

**A change's brief is on its epic.** Anyone may open an issue before a
brainstorm, stating the problem or the request and what would complete it; a
fresh session can brainstorm the change from that issue alone, or from a
request made directly. When the brainstorm ends, the session records the
brief on the change's epic in the planning store, with the change's slug as a
bare label: the problem or request, the home, the parts in each repository
and their order, the completion condition, and the spec's path on its branch
in the home. When the change has a home issue, the session also writes the
brief there, with `rad issue edit`. When the home differs from the repository
of the issue the brainstorm started from, the session closes or relabels the
first issue as "One home per change" describes. In a public home, the spec
becomes public with the change's patch; until then the brief stands on its
own.

**A change has a slug.** The slug is the one name by which a change is pointed
at in Git, in Radicle and in any record that refers to it: two or three words
in kebab case that pair the change's subject with its point, as
`public-planning` and `landmark-slugs` do. It names the thing, not its state or
its place in a larger unit, and it is not an action with an object, such as
`fix-labels`, since names of that kind recur across members over time. Slugs
form one flat namespace: a slug is unique across every WeForge repository and
carries no prefix from any larger unit.

The slug is chosen when the change is first named, and at the latest in its
brainstorm, which puts it on the home issue. Anyone may open an issue without
one; the issue gains its slug when the change is brainstormed from it. A larger
unit of work, such as an arc of changes, has a slug by the same rules when it
has an issue or a record of its own, and an issue carries exactly one slug,
that of the change or unit it is the issue of.

The slug appears, unchanged, in each of these places:

- the change's branch name, and its worktree's name;
- the stem of its spec's and plan's filenames after the date;
- a `Slug:` line in the spec's header;
- a label on the home issue and on every sub-issue, so that one label search
  in any member finds every part of the change;
- the body line `Slug: <slug>` on each of those issues, the first line on a
  home issue and the line after the "Part of" line on a sub-issue, so that a
  reader who cannot tell a slug label from any other label finds the slug in
  the text;
- a bare label on the change's epic in the planning store, so that
  `bd list --label <slug> -t epic` resolves a slug to its epic.

A part worked in another member carries the change's slug in its sub-issue,
branch and worktree there, not a slug of its own. Once the slug is in Git it
does not change, because every one of these places depends on it. A public
record names a change by its slug, never by a bead ID. The change
`public-planning` introduced the convention, `landmark-slugs` made it the
slug, as [ADR 0008](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md)
records, and `planning-beads` put it on the change's epic, as
[ADR 0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) records.
