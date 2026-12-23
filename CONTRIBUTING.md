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

WeForge's work runs on its beads, as
[ADR 0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) and
[ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) decide. The
[Beads](https://github.com/gastownhall/beads) planning store holds every
change in flight as an epic and its work as beads beneath it, with the
dependencies between them, who has claimed what, and the work discovered
along the way. A session asks the store what is ready instead of rebuilding
the picture from the repositories, and it files what it notices at once,
linked to the work that revealed it.

Since 2 November 2026 the planning store is piloted in a
[Gas City](https://github.com/gastownhall/gascity) city, `weforge`, on Babbie,
under the change `gascity-pilot`, and this repository no longer tracks it.
The city's scope keeps each change's epic, and a rig's scope keeps that
repository's parts and tasks. The record is ADR 0014, on the
`gascity-pilot` branch in Babbie's namespace of this repository, fetched by
URL as [Reading the planning store](#reading-the-planning-store) fetches the
ref. It lands on `main` if the pilot is adopted; if it is not, the branch is
dropped, and with it the pilot's text in this document and in
[AGENTS.md](AGENTS.md).

**Finding your work.** A session's `BEADS_ACTOR` is its name, so a claim shows
who holds what. A session in a rig's checkout reaches the rig's scope with
`bd`; elsewhere it names the city, `gc bd --city ~/cities/weforge`, and
reaches a rig's scope with `gc --city ~/cities/weforge bd --rig <rig>`. A
change's epic is always in the city's scope, so a session creates, reads,
links, reprioritises and closes it with `gc bd --city ~/cities/weforge`,
wherever it runs. A part is in its repository's rig scope when the
repository is a rig, linked to its epic by the slug, since no edge crosses
scopes; a part in a repository that is not a rig is in the city's scope,
beneath its epic. Told a slug, a session finds the change's epic, whose
description is its brief, with `bd list --label <slug> -t epic --no-parent`
in the city's scope, then its own repository's part with
`bd list --label <slug> --label member:<repository>` in the part's scope, and
the part's ready tasks with `bd ready --parent <part> --exclude-type epic`.
Told nothing, a session lists the ready tasks in priority order with
`bd ready --exclude-type epic` in its scope, or across every scope with
`gc --city ~/cities/weforge ready`, proposes what it would take and why, and
claims once the operator agrees.

Work reaches the beads through two doors. Issues are where anyone who is not
one of WeForge's sessions reports a problem or asks for work: each member's
issues hold requests for that member, and this repository's issues hold
requests that span members or concern the ecosystem itself, as
[Filing an issue here](#filing-an-issue-here) describes. The other door is
the operator's own record, where WeForge's intent forms and from which it
reaches a session as a change's slug. WeForge's sessions file their own work
as beads. Anyone may pick up an issue, open one, or send a patch, in whatever
order they choose; how a contributor orders their own work is their own
affair. Git holds each change's record: its spec, plan, patches and evidence.

**The loop.** A change passes through seven moments, and the stage in which
each happens owns it:

1. **Intent** arrives as a slug from the operator's conversation with the
   city's liaison, from the operator's own record, through an issue, or as
   work a session notices and files at once. The Mayor makes its
   epic and phase beads when the change's handover brief is written, as the
   next moment says. The epic is created in the city's scope,
   `gc bd --city ~/cities/weforge create "<title>" -t epic -l <slug> -p <N> -d "<brief>"`.
   Beneath it, the phase beads are tasks for brainstorm, plan and build, and
   for deploy where the plan names one. Each carries the slug and
   `phase:<name>` as labels, and each is blocked by the phase before it, as
   [ADR 0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
   decides. The epic carries the slug too. A change's brief is on its epic:
   the request, the home, the parts in each repository
   and their order, the completion condition, and the spec's path on its
   branch, filled in as the design settles them. A change that waits on another
   change is linked to it with `bd dep add <this epic> <other epic>`, and a
   change started from an issue carries the issue as the epic's external
   reference, as [Filing an issue here](#filing-an-issue-here) describes.
2. **The brainstorm**, in a fresh session that can reach every member, starts from
   the handover brief. The brief is written by the session that had the
   conversation: the liaison, or the Mayor for a change that begins in the
   Mayor's own session. The liaison's mail to the Mayor carries the brief the
   epic will hold, in public terms, and the Mayor opens the change from that
   mail alone, making the epic and phase beads and starting the brainstorm's
   session, so a change that waits for its brainstorm is already a record. It
   ends at the approved spec on the slug's branch in the home and
   the brief rewritten on the epic to match it. The spec is approved once its
   review by a model of another family than its author's has come back and
   each finding has been triaged, as
   [ADR 0040](docs/adr/0040-a-piece-of-work-is-reviewed-by-a-model-of-another-family-than-its-author-s.md)
   describes. The operator approves a spec they shape directly. The liaison
   approves an envoy brainstorm's spec on that record. The brainstorm's session
   closes its phase bead with the spec's commit in the reason. In a public
   home the spec becomes public with the change's patch; until then the brief
   stands on its own.
3. **Planning**, in a fresh session in the home, writes the plan and its
   parts, one per repository, with the tasks each part needs. The command
   `gc weforge-method derive` makes each part's task beads from the plan,
   each at the epic's priority, as [A change's parts](#a-changes-parts)
   describes. The resulting records have these forms. A part in a rig is
   created in the rig's scope, carrying the slug, since
   it has no parent to take it from,
   `bd create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<the part's change and what completes it>"`;
   a part in a repository that is not a rig is created beneath the epic in
   the city's scope,
   `bd create "<title>" -t epic --parent <epic> -l member:<repository> -p <N> -d "<the part's change and what completes it>"`.
   A task is
   `bd create "<title>" --parent <part> --no-inherit-labels -l <slug> -p <N>`,
   in its part's scope, with blocking edges `bd dep add <later> <earlier>`
   forming one chain. A part builds in one stacked worktree, so each task
   starts from its predecessor's result. Put independent work in separate
   parts so it can run in parallel. The Mayor approves the plan when its
   review passes and closes the plan's phase bead once the approved plan is
   merged and every part's beads have been made from it. Nothing of the change is slung while
   its plan bead is open.
   A plan's Tech Stack follows
   [ADR 0014](docs/adr/0014-weforge-writes-its-programs-in-rust.md): Rust for
   the programs WeForge writes, and a plan that chooses otherwise names the
   record beside its Tech Stack. A plan names a decision record it adds by its
   title, without a number, and the build that writes the record takes the next
   free number, since another change can merge a record between the plan and
   the build. A record whose number is taken while its patch is open takes the
   next free number when the patch is rebased.
4. **Execution** claims and closes the tasks under its repository's part, in
   the order `bd ready --parent <part> --exclude-type epic` gives them, or
   under each part in turn, in the part's own scope, when one session works
   them all. It
   claims a task as it starts, `bd update <id> --claim`, and closes it as it
   completes, `bd close <id> --reason "<what was done>"`. Work it notices for
   the change is filed at once as a task beneath the part, carrying the slug
   and the epic's priority,
   `bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>`;
   other work it notices is
   `bd create "<title>" --deps discovered-from:<id> -p 3`.
5. **The ship**, when a part's patch merges, closes the issues its beads
   answer, and closes the part with the merge commit in the reason when no
   task beneath it is left open, `bd close <part> --reason "Merged as <commit>"`.
   Otherwise the part closes once its patch has merged and the last task
   beneath it is closed, by whoever closes that task, since `bd` refuses to
   close a bead with open children. The Mayor closes the build's phase bead
   when every part carrying the slug is closed in every scope, and the
   deploy's phase bead, where the plan names one, when the parts' deploy
   tasks are closed. The step that confirms a merge removes what the work
   left, its worktrees, branches and working files, by the pack's
   `weforge-close`, which publish runs for a dispatched part and whoever
   merges runs for a hand, as
   [ADR 0032](docs/adr/0032-nothing-is-left-behind-when-work-merges.md)
   decides. A part left open at its merge for a task no patch delivers, such
   as a deploy, records the merge, and whoever closes that last task closes
   the part, with the merge in the reason. No change merges before it has
   passed the elegance gate, at its design and at its review, as the pack's
   skill `weforge-method.loop` says.
6. **The epic's close**: after the parts and the applicable phase beads are
   closed, the Mayor checks the epic's completion condition against the
   build's final report, committed by publish by slug. When that condition
   is met, the Mayor closes the issues the epic itself answers that are
   still open, such as the one its brainstorm started from, closes the epic
   naming that committed evidence's path in the reason, and recommends the
   change that should be lifted next. The change's spec and plan are then
   deleted from its home, as
   [ADR 0055](docs/adr/0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md)
   decides.
7. **Read-back**: the city's stores run in Beads' proxied-server mode, where
   each write goes to the store's server as it is made and `bd sync` is
   refused, so a session has nothing to sync. It checks a write by reading it
   back from the store: after a claim, a close, or any other write, it reads
   the bead with `bd show <id>` in the scope it wrote to.

The approved spec is the decision. Everything from the plan to the deploy is a
consequence of that approval, and no later step holds finished work for a
formal approval. There is no operator gate, as
[ADR 0015](docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
decides. A checkpoint is a deliverable saved and approved where it was made.
A session that meets a decision it cannot settle from the spec takes it to the
Mayor. What the Mayor cannot resolve it puts in a proposal, which passes by
lazy consensus, as
[ADR 0016](docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
decides, and which reaches the liaison first where one runs, as
[ADR 0028](docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md)
records. A proposal's form and answer, and the rules for an act of the
operator's hand, are in
[ADR 0053](docs/adr/0053-what-the-city-puts-to-the-operator-holds-whenever-it-is-read.md),
so that each holds whenever it is read.

A question of the Mayor's, a proposal among them, is answered by whoever can
see the truth of it best. The liaison answers from a decision on record and
cites it. Where the question turns on engineering truth, it answers by its own
judgment, and the costlier a wrong answer is to undo, the surer it must be. It
records such an answer as its own, with its reason. What comes to the operator
is what is theirs and no decision of theirs yet settles: a real trade-off of
values, what the project is, their money, a public commitment in their name,
an act only their hand can do, an answer that would change what they asked
for, or a question whose answer needs a fact only they hold, as
[ADR 0051](docs/adr/0051-a-question-of-the-mayor-s-is-answered-by-whoever-can-see-its-truth-best.md)
decides. The operator is the active pole, whoever holds the key, a human or an
agent, and a proposal, like all that crosses to them, is a record in the store
before it is carried in the form they take in, as
[ADR 0018](docs/adr/0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md)
decides.

**Priority orders the queue.** The store no longer writes capacity as a
count. A city's capacity is each subscription's allowance over its window and
what its host can build at once, which the city's Mayor reads and steers, as
[ADR 0027](docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md)
decides. Priority orders the queue and nothing else:

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting everything | The operator, or a session at once, saying so |
| P1 | On the route to the next milestone | The Mayor, by the route the operator set |
| P2 | Beside the route | The Mayor, or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

The Mayor takes the lowest number first among the changes that wait. P1 has
no limit. Every bead under an epic carries the epic's priority, so the store's
ready list reads in priority order. `bd` gives a new bead P2 unless told
otherwise, so every bead is created with its priority named. When a change
changes priority, its epic and its open beads move together, with the new
number in place of the 1 below: `bd update <epic> -p 1` in the city's scope,
then
`bd list --label <slug> -n 0 --json | jq -r '.[].id' | xargs -n1 bd update -p 1`
in the city's scope and in each rig's scope that holds one of its parts.

## Reading the planning store

During the Gas City pilot this repository's copy of the store stands still.
The JSONL export, `.beads/issues.jsonl`, was last committed to `main` on
2 November 2026 at 23:05 UTC, in `557ceeb`, and is read from that commit;
the file has left `main`. The store's history up to the pilot's cutover, the
same day, is published here as the ref `refs/dolt/data`, so anyone can
rebuild the database as it stood then. What is planned after the cutover is
kept in the city, which is private until the pilot's verdict.

Babbie, the host where WeForge's agent
sessions run, publishes it from its Radicle node,
`z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`, in that node's own
namespace; the clone's `rad` remote fetches only the canonical branch, so the
ref is fetched from that namespace by URL. With `bd` 1.3.2 and Dolt 2.6.2
installed, these commands copy the ref into a local bare repository, with
`main` beside it because Dolt reads only from a repository that has a branch,
bootstrap the database from it and list the beads. The local clone is made
without a checkout, so that `bd bootstrap` reads the history from it alone:

```sh
rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && cd weforge-commons
git fetch rad://z4AwmzGV2fgzyck7sCvy8cwNqeJpY/z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD refs/dolt/data:refs/dolt/data
git init --bare ../weforge-dolt.git && git push ../weforge-dolt.git refs/dolt/data:refs/dolt/data main:main
git clone --no-checkout ../weforge-dolt.git ../weforge-beads && cd ../weforge-beads && bd bootstrap --yes && bd list --all
```

The store's writers are WeForge's own sessions, whose writes go to the store's
server on Babbie. A contributor proposes work through issues and patches.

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

The home is part of the change's design. The brainstorm confirms it even
when it is apparent from the brief, so its starting session can reach every
member and choose any of them as the home.

The home holds the evidence and, until the change's epic closes, the spec and
the plan; after that its history keeps them. The change's epic in the
planning store holds the rest of its record, as
[ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) decides: the
brief, the parts in each repository, their order and the state of each.
Whether one session works every part from the home, or each repository's own
session takes its part, is decided per change in the brief. The structure is
the same either way.

A member's checks prove its part, not the change. After the parts close, the
Mayor closes the applicable phase beads, then checks the epic's completion
condition against the build's final report, committed by publish by slug.
When that condition is met, the Mayor closes the epic with the committed
evidence's path in the reason and recommends the change that should be
lifted next, as
[ADR 0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
decides. A change that spans repositories is finished when its epic is closed.

## A change's parts

A change lands in one or more repositories, and each landing is a part: what
the change's patches to that repository deliver, usually one. In the planning
store each part is a bead labelled `member:<repository>` and carrying the
change's slug, beneath the change's epic in the city's scope, or, during the
Gas City pilot, in its rig's scope and joined to the epic by the slug when its
repository is a rig. Its description states in full what the part changes in
that repository and what completes it, so that someone who cannot read the
home can work the part and judge it done. Planning writes the parts in the
plan. A part is an epic itself, because it holds that repository's tasks
rather than being work to claim. The command `gc weforge-method derive`
makes a part's task beads from the plan, one beneath it for each task that
lands there, as
[ADR 0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
decides, and execution claims and closes them. The ship closes the part at
the merge that leaves no task open beneath it, with the merge commit in the reason; when
the last task is work that no patch delivers, such as a step on a machine,
whoever closes that task closes the part.

A session told a change's slug finds the change's epic and reads its brief,
then finds the part labelled with its own repository and takes the ready
tasks beneath it:

```sh
bd list --label <slug> -t epic --no-parent
bd list --label <slug> --label member:<repository>
bd ready --parent <part> --exclude-type epic
```

A reader of a public member whose home is private read the change's beads in
this repository's public export until the Gas City pilot; what is planned
since is kept in the city, as
[Reading the planning store](#reading-the-planning-store) describes. The
home issues and sub-issues that changes kept before
[ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) have retired and
are closed, each named as the external reference of the bead that took its
place.

## Saving work

Work is saved once it is on `main` of its repository's canonical home, or in
an open patch there that says when it lands. A local commit, a push to a
mirror, a stash, and a branch nothing owns are not saved. WeForge's own
sessions keep a change still in work on its branch on the canonical home,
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

A brainstorm starts in a session that can reach every member, so it can
split the change or choose its home, as
[ADR 0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md)
decides. The change then reaches a member in one of two forms. When the
member is its home, it arrives as a branch named for the change, holding the approved spec; a fresh
session started in the member, on that branch, plans and executes it as
Superpowers and the WeForge pack direct, starting from the spec and needing
nothing from the session that wrote it. When the change is homed elsewhere, its
part arrives as the change's slug: a session started in the member is told the
slug and finds its part in the planning store, as
[A change's parts](#a-changes-parts) describes.

A session starts through the city, as each member's `AGENTS.md` says, and
reaches the pack's skills by the names Gas City gives them, such as
`weforge-method.ship`.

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

A merge gate that reads these jobs is the next change. CI supplies evidence;
it does not yet enforce merging. The gate must require a Succeeded job for
the exact commit it merges by fast-forward against the current default head.
When the target advances, rebase the patch and obtain a new run before
merging. Changes to `.radicle/ambient.yaml` or `.weforge/` require delegate
handling, because such a patch would test itself under its own rules.

## Filing an issue here

This repository's issues are a door into WeForge's work for anyone who is not
one of WeForge's sessions, and they hold two kinds of request. The first is
for the work of the repository itself: an ADR to draft, a member to add, a
convention to change. Such a change is homed here and worked
as a change in any member is.

The second is the inbox. A report with no obvious home, such as a problem
whose cause could lie in any of several members, is filed here. An inbox issue
is resolved by routing, which answers it by decision: whoever takes it finds
the repository where the fix lands, files the bead for that work there with
the report stated in full, and closes the inbox issue with
`rad issue state --closed` and a comment naming the repository where the work
went and the change's slug. A report that plainly belongs to one member is
filed in that member instead.

Either kind is filed with `rad issue open` in a checkout of this repository.
Give it a title that states the work or the problem, and a body that says what
is wanted and what completes it. A fresh session can brainstorm a change from
that issue alone.

**An issue closes when the work lands.** A session that takes an issue files a
bead for the work with the issue as its external reference,
`--external-ref "<repository> issue <full id>"`, puts the change's slug on the
issue with `rad issue label <id> --add <slug>`, leaves one comment on the
issue, "Taken up as `<slug>`; it closes when the work lands," and works the
bead. The comment tells the reporter and the next session that the issue is
held; the bead carries the work's state. When the patch that answers the issue
merges, the ship closes the issue as solved, `rad issue state --solved`, with
a comment naming the slug and the merge commit. An issue answered by a
decision or a comment is closed at once by whoever gives the answer, with
`rad issue state --closed`. Open therefore means one thing: not yet answered.

**A change has a slug.** The slug is the one name by which a change is pointed
at in Git, in Radicle and in any record that refers to it. It is short, usually
two or three words, in kebab case. It pairs the change's subject with its point, as
`public-planning` and `landmark-slugs` do. It names the thing, not its state or
its place in a larger unit, and it is not an action with an object, such as
`fix-labels`, since names of that kind recur across members over time. Slugs
form one flat namespace: a slug is unique across every WeForge repository and
carries no prefix from any larger unit.

The slug is chosen when the change is first named, and at the latest in its
brainstorm. Anyone may open an issue without one; the issue gains the slug of
the change that answers it. A larger unit of work, such as an arc of changes,
has a slug by the same rules when it has a record of its own, and an issue
carries exactly one slug, that of the change that answers it.

The slug appears, unchanged, in each of these places:

- the change's branch name, and its worktree's name;
- the stem of its spec's and plan's filenames after the date;
- a `Slug:` line in the spec's header;
- a bare label on the change's epic, on each of its parts and on each of the
  tasks beneath them in the planning store, so that
  `bd list --label <slug> -t epic --no-parent` resolves a slug to its epic and
  `bd list --label <slug> --label member:<repository>` to a part;
- a label on each issue the change answers, so that one label search in any
  member finds them, and the comment on that issue that says it was taken up.

A part worked in another repository carries the change's slug in its branch
and worktree there, not a slug of its own. Once the slug is in Git it does not
change, because every one of these places depends on it. A public record names
a change by its slug, never by a bead ID. The change `public-planning`
introduced the convention, `landmark-slugs` made it the slug, as
[ADR 0008](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md) records,
`planning-beads` put it on the change's epic, as
[ADR 0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) records,
and `beads-loop` made the epic the change's whole record, as
[ADR 0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) records.
