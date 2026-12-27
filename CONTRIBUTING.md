# Contributing to WeForge

WeForge develops in many public Radicle repositories, the members listed in
[README.md](README.md). Each member is owned by its delegates. Anyone may
contribute by opening an issue or sending a patch, which the delegates accept.
This document holds the conventions that span the members. Each convention is
decided in a record in [docs/adr/](docs/adr/), linked where it applies, and the
record governs wherever this document and a record differ.

WeForge's own delivery is by the forge a repository names, through the WeForge
pack's forge contract, the program `weforge-forge`, as
[ADR 0020](docs/adr/0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
and
[ADR 0046](docs/adr/0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md)
decide. A repository names `radicle` or `github` as `name` under `[forge]` in
its `.weforge/config.toml`, and where it names none the program takes the forge
to be Radicle, as
[ADR 0021](docs/adr/0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md)
decides. Every WeForge repository is on Radicle: the patches and `rad` commands
in this document are Radicle's, and a contributor uses them directly.

## How WeForge is planned

WeForge's unit of work is a feature: one piece of intent with one slug, carried
from a brainstorm to merged code. Its work runs in a
[Gas City](https://github.com/gastownhall/gascity) city, `weforge`, on Babbie,
and is planned in [Beads](https://github.com/gastownhall/beads), as
[ADR 0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) and
[ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) decide.

**The loop** is the WeForge pack's skill `weforge-method.loop`, the file
`skills/loop/SKILL.md` in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). It says what records a feature, what its
phases and parts are, who closes each and on what evidence, how work is found,
claimed, filed, and prioritized, and how a slug is formed. A session in the
city has the skill by name. The records behind it are ADRs
[0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
and
[0030](docs/adr/0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md)
on phases,
[0027](docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md)
on priority,
[0029](docs/adr/0029-the-unit-of-work-is-a-feature.md) on the word,
[0032](docs/adr/0032-nothing-is-left-behind-when-work-merges.md) on what a merge
removes, and
[0040](docs/adr/0040-a-piece-of-work-is-reviewed-by-a-model-of-another-family-than-its-author-s.md)
on review.

What follows is WeForge's own.

**Claims.** A session the city starts has its name as `BEADS_ACTOR`, so a claim
shows who holds what.

**Where work comes from.** Issues are where anyone who is not one of WeForge's
sessions reports a problem or asks for work: each member's issues hold requests
for that member, and this repository's hold requests that span members or
concern the ecosystem itself, as [Filing an issue here](#filing-an-issue-here)
describes. The operator's own record is where WeForge's intent forms, and it
reaches a session as a feature's slug. WeForge's sessions file their own work as
beads. Anyone may pick up an issue, open one, or send a patch, in whatever order
they choose.

**Autonomy.** WeForge's city turns on every setting of
[ADR 0031](docs/adr/0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md).
It merges its own patches
([ADR 0015](docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md))
and publishes the city's scope of its planning store. A proposal that asks only
for the operator's word passes at their silence after 72 hours
([ADR 0016](docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md));
one that asks for their hand or their time never does
([ADR 0053](docs/adr/0053-what-the-city-puts-to-the-operator-holds-whenever-it-is-read.md)).
A question of the Mayor's is answered by whoever can see its truth best, and
[ADR 0051](docs/adr/0051-a-question-of-the-mayor-s-is-answered-by-whoever-can-see-its-truth-best.md)
says what comes to the operator.

**Programs.** WeForge writes its programs in Rust, as
[ADR 0014](docs/adr/0014-weforge-writes-its-programs-in-rust.md) decides; a plan
that chooses otherwise names the record beside its Tech Stack.

## Reading the planning store

The city's scope of the store, which holds every feature's epic, is published as
the ref `refs/dolt/data` of pentaxis93-city
(`rad:zBHqhkM1cFioJbwsVithywp6wLVx`), in the namespace of the node of Babbie,
the host where WeForge's agent sessions run:
`z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`. A rig's scope, which holds
a repository's parts and tasks, is not published.

The store's history up to 2 November 2026, when planning moved to the city, is
in this repository: as the ref `refs/dolt/data`, in the same node's namespace,
and as the JSONL export `.beads/issues.jsonl`, last committed to `main` in
`557ceeb`. The clone's `rad` remote fetches only the canonical branch, so the ref
is fetched by URL. With `bd` 1.3.2 and Dolt 2.6.2 installed, these commands copy
it into a local bare repository, with `main` beside it because Dolt reads only
from a repository that has a branch, bootstrap the database from it and list the
beads. The local clone is made without a checkout, so that `bd bootstrap` reads
the history from it alone:

```sh
rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && cd weforge-commons
git fetch rad://z4AwmzGV2fgzyck7sCvy8cwNqeJpY/z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD refs/dolt/data:refs/dolt/data
git init --bare ../weforge-dolt.git && git push ../weforge-dolt.git refs/dolt/data:refs/dolt/data main:main
git clone --no-checkout ../weforge-dolt.git ../weforge-beads && cd ../weforge-beads && bd bootstrap --yes && bd list --all
```

The store's writers are WeForge's own sessions. A contributor proposes work
through issues and patches.

## One home per feature

Every feature has exactly one home repository, where most of it lands, as
[ADR 0003](docs/adr/0003-one-home-repository-per-change.md) decides. When the
subject is the ecosystem itself, such as a convention every member adopts, a
release that sequences every component's release, or a migration that touches
every member, the home is weforge-commons. A feature whose substance is private
infrastructure or the private work of running WeForge has its home in
weforge-infra or weforge-internal, even when it touches more than one
repository, as
[ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
decides, and its spec, plan, and evidence stay there. A spec staged on a branch
here while its home does not exist yet, as
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md) allows,
is for a public home.

The home holds the evidence and, until the feature's epic closes, the spec and
the plan; after that its history keeps them, as
[ADR 0055](docs/adr/0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md)
decides.

## Saving work

Work is saved once it is on `main` of its repository's canonical home, or in
an open patch there that says when it lands. A local commit, a push to a
mirror, a stash, and a branch nothing owns are not saved. WeForge's own
sessions keep work still under way on its branch on the canonical home,
owned by an open bead of the city's that says what lands it, and push before
they end. Each member's `AGENTS.md` carries a `## Branches` card that says
where its canonical home is, how a change lands there and past what gate, and
which branches only a tool writes.
[ADR 0054](docs/adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md)
records the rule and its reason.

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
replaces it. A plan names a record it adds by its title, without a number, and
the build that writes it takes the next free number. A record whose number is
taken while its patch is open takes the next free number when the patch is
rebased.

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
`CONTRIBUTING.md`, and updating them is a part of the feature that accepts the
ADR.

## How a feature arrives

A brainstorm starts in a session that can reach every member, so it can split
the feature or choose its home, as
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md)
decides. The feature then reaches a member in one of two forms. When the member
is its home, it arrives as a branch named for the feature, holding the approved
spec, and a fresh session started there plans and executes it from the spec
alone. When the feature is homed elsewhere, its part arrives as the feature's
slug, and a session started in the member finds the part in the planning store.

## Naming a website's repository

A repository that is a website's source is named by the site's domain, TLD
included, with no owner prefix: the source of pentaxis93.dev is the
repository `pentaxis93.dev`, as
[ADR 0035](docs/adr/0035-a-website-s-repository-is-named-by-its-domain.md)
decides. On Radicle's flat namespace a domain is the one name nobody else can
hold, and it says what the repository is. The repository takes the name when
it is created, `rad init --name <domain>`. One named otherwise is renamed with
`rad id update --payload xyz.radicle.project name '"<domain>"'`, which takes
effect once a majority of its delegates accept it with `rad id accept`. The
rename keeps its RID, so that its clones, its copies on the seed and its
Pages addresses are unaffected. The name is separate from the label the
repository may claim on Pages, which cannot hold a dot, and a copy of the
repository on another forge keeps the name it has there.

## Spelling

Use American English spelling in public documents, READMEs, sites, and
program messages. Correct existing spelling when your patch touches the text.
A patch can also correct spelling on its own. Use the serial comma, "A, B,
and C", in the same text. Each project sets its own register. See
[ADR 0037](docs/adr/0037-the-operator-s-public-text-is-in-american-english.md)
for the decisions and their reasons.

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

weforge-hub appends this action to `plan`:

```yaml
  - action: shell
    shell: cargo xtask check-versions
```

A member whose `Checks:` line is one command the image can run uses only the
shell action, as `plan: [ { action: shell, shell: <that command> } ]`.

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

No merge gate reads these jobs yet: CI supplies evidence and does not enforce
merging. The gate must require a Succeeded job for
the exact commit it merges by fast-forward against the current default head.
When the target advances, rebase the patch and obtain a new run before
merging. Changes to `.radicle/ambient.yaml` or `.weforge/` require delegate
handling, because such a patch would test itself under its own rules.

## Filing an issue here

This repository's issues are a door into WeForge's work for anyone who is not
one of WeForge's sessions, and they hold two kinds of request. The first is
for the work of the repository itself: an ADR to draft, a member to add, a
convention to change. Such a feature is homed here and worked as a feature in any
member is.

The second is the inbox. A report with no obvious home, such as a problem
whose cause could lie in any of several members, is filed here. An inbox issue
is resolved by routing, which answers it by decision: whoever takes it finds
the repository where the fix lands, files the bead for that work there with
the report stated in full, and closes the inbox issue as answered, with a
comment naming the repository where the work went and the feature's slug. A
report that plainly belongs to one member is filed in that member instead.

Either kind is filed with `rad issue open` in a checkout of this repository.
Give it a title that states the work or the problem, and a body that says what
is wanted and what completes it. A fresh session can brainstorm a feature from
that issue alone.

A contributor works an issue with `rad issue`. A session of the factory works it
through the forge contract's verbs, as
[ADR 0060](docs/adr/0060-a-project-s-issues-are-worked-through-the-forge-contract.md)
decides; the WeForge pack's skill `weforge-method.forge`, the file
`skills/forge/SKILL.md` in weforge-method, gives their arguments, and
`--in <RID>` among them reaches an issue here from the checkout of another
Radicle repository.

**An issue closes when the work lands.** A session that takes an issue files a
bead for the work with the issue as its external reference,
`--external-ref "<repository> issue <full id>"`, the `reference` that
`weforge-forge issue <id>` answers, runs
`weforge-forge take-up-issue <id> --slug <slug>`, and works the bead. The verb
leaves one comment on the issue, "Taken up as `<slug>`; it closes when the work
lands." The comment tells the reporter and the next session that the issue is
held; the bead carries the work's state. A patch that answers an issue of its
own repository names it, with `--resolves <full id>` on `propose`. When the
patch merges, the ship closes the issue as solved with
`weforge-forge close-issue <id> --solved --slug <slug> --proposal <patch>`,
whose comment names the slug, the patch, and the merged commit. An issue
answered by a decision or a comment is closed at once by whoever gives the
answer: a session with `close-issue <id> --answered --body-file <file>`, and a
contributor who opened it, or a delegate, with `rad issue state <id> --closed`.
An issue the feature as a whole answers, such as the one its brainstorm started
from, the Mayor closes when it closes the epic. Open therefore means one thing:
not yet answered.

Anyone may open an issue without a slug. On Radicle the issue gains the
[slug](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md) of the feature
that answers it as a label, and carries exactly that one.
