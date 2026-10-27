# How WeForge plans

WeForge develops in many Radicle repositories, its members, which the
[README](../README.md) lists. Most changes land in one of them; some span
several, and some decisions bind them all. This page is for whoever works in a
member, a person or an agent. It explains where WeForge's planning happens, how
a change that spans repositories is held together, how to tell an issue that
may be worked on its own from one that may not, where a decision is recorded,
how a change reaches a member, and what belongs in this repository's issues.
Each rule is decided in a record in [docs/adr/](adr/), linked where it
applies, and the record governs wherever this page and a record differ.

## Where planning happens

WeForge's planning happens in the operator's outline. The operator runs
WeForge, and the outline holds every level of the operator's planning in one
place, from strategy to execution detail. It is private: only the operator and
the operator's agents read and write it. When WeForge Method has a session
record a change's home "where the project's planning lives", for WeForge that
place is the outline. The Method does not name the outline, because it serves
WeForge projects generally and many of the sessions it guides cannot reach it.

Nothing in Git mirrors the outline, and no work in a member depends on reading
it. A change's status lives in the outline as one line with a link to the
change's home issue, while the change's execution record lives in Git: its
issues, spec, plan, patches and evidence. A session in a member therefore finds
everything its work needs in Git and records what it does there. When some
execution detail of a change has nowhere to go, the remedy is to give it a
place in the change's home repository, never to copy planning state into Git.

## One home per change

Every change that leaves planning for the Git workflow has exactly one home
repository, chosen before any session starts on it, as
[ADR 0003](adr/0003-one-home-repository-per-change.md) decides. The home is the
repository where most of the change lands. When the subject is the ecosystem
itself, such as a convention every member adopts, a release that sequences
every component's release or a migration that touches every member, the home
is weforge-ecosystem. The home is named when the change is chosen for work, and
the brainstorm may move it once the change's shape is clear; either way it is
written where the planning lives, and a session in a member receives it already
chosen. The first session that starts on a change opens the home issue. When
the brainstorm then moves the home, that issue is closed as routed to the new
home issue or, if its repository still has a part of the change, relabelled a
sub-issue of it.

The home holds the spec, the plan, the evidence and the home issue. The home
issue lists the change's parts in each repository involved, their order and
the current state of each. It holds the order and the integration, never a
part's local specification. Each other repository involved holds one request
issue for its part, marked as a sub-issue as the next section describes. That
issue's body states the repository-local change and what completes it, in
full, so that someone who cannot read the home can work the part and judge it
done. Someone often cannot: an outside contributor to a public member never
can when the home is private, and a session whose node has no access to this
repository cannot read a home issue here.

Whether one session works every part from the home, or each repository's own
session takes its part, is decided per change in the home issue. The structure
is the same either way.

A member's checks prove its part, not the change. Whoever closes the last part
goes to the home issue, checks that every listed part is closed and that the
home's own completion condition is met with its evidence recorded, and only
then closes the home issue. A change that spans repositories is finished when
its home issue is closed.

## Home issues and sub-issues

Radicle issues have a title, a body and free-text labels, and no relation
between a parent issue and its parts, so
[ADR 0004](adr/0004-a-sub-issue-is-worked-from-its-home.md) builds the mark
from a label and a body line. A home issue carries no
mark: an issue is a home issue unless it is marked as a sub-issue. A sub-issue
carries both of these:

- the Radicle label `sub-issue`, which a reader of the issue list sees beside
  the title;
- a first body line naming the home issue, in the form
  `Part of <home repository name> (<home RID>) issue <full id>.`, where the
  home RID is the home repository's Radicle ID and the full ID is the home
  issue's full Radicle issue ID, not an abbreviation of it, so the pointer
  resolves without a directory listing.

A part whose home is this repository therefore begins:

```text
Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full id>.
```

An issue labelled `sub-issue` is never started on its own. A session working
the change reads the home issue first and works the part as the home directs.
A session that meets a labelled issue and is not working its change leaves it
alone. An unattended loop such as Docket, WeForge's nightly issue loop, skips a
labelled issue entirely, neither triaging nor implementing it.

When the home wants the part's repository to take the part with its own loop
or session, it releases the part by removing the label, in that repository:

```sh
rad issue label --delete sub-issue <issue id>
```

The "Part of" line stays, for context. The label is therefore a state, not a
description: present, it means the home is working the part; absent, it means
the repository is. Whether an issue may be worked on its own is decided from
the issue alone, so no loop or session ever needs to read a home issue, which
matters because a home here is out of reach of every node without access to
this repository.

## Where decisions are recorded

Where a decision is recorded depends on what it binds, as
[ADR 0001](adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md)
decides:

- A decision that binds more than one WeForge repository is an ADR in
  [docs/adr/](adr/) of this repository. The [README](../README.md) indexes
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
> weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private
> repository; a change that touches such a decision cites the record there or
> proposes one.

To cite an ecosystem record from a member, name the series and number with this
repository's Radicle ID and the record's path, for example weforge-ecosystem
ADR 0003 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0003-one-home-repository-per-change.md`). A design that departs from
an ecosystem record does not depart silently: it proposes a new record here
first. A repository's own decisions and the Method's stay in their own series.

This repository is private and several members are public, so an outside
contributor to a public member cannot follow the pointer, and the pointer
cannot be how a rule reaches them. An ADR whose decision binds outside
contributors, such as a check every change passes or a form a patch takes,
names in its Consequences the public documents that must state the rule, such
as a member's `CONTRIBUTING.md`. Updating those documents is a part of the
change that accepts the ADR, so a member's public documents state every
ecosystem rule an outside contributor must follow. Nothing in this repository
is published: a convention WeForge publishes goes to a public commons,
separate from this repository.

## How a change arrives

A change is activated from the ecosystem seat, the role of a session started in
this repository to move the roadmap along, as
[ADR 0005](adr/0005-a-change-is-activated-from-the-ecosystem-seat.md) decides
and [the seat's instructions](../AGENTS.md#the-ecosystem-seat) describe. The
change is brainstormed there, because a session started here can reach every
member and so can split a change or move its home, and a session started in a
member sees only that member. The change then reaches a member in one of two
forms. When the member is its home, it arrives as a branch named for the
change, holding the approved spec; a fresh session started in the member, on
that branch, plans and executes it as Superpowers and WeForge Method direct,
starting from the spec and needing nothing from the session that wrote it.
When the change is homed elsewhere, its part arrives as a sub-issue, worked as
the previous sections describe.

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
lands, opens a new issue there that states the problem in full, since its
readers may not be able to read this repository, and closes the inbox issue
here with a comment naming the new issue by its repository and full ID. A
report that plainly belongs to one member is filed in that member instead.

Either kind is filed with `rad issue open` in a checkout of this repository.
Give it a title that states the work or the problem, and a body that says what
is wanted and what completes it.
