# 54. Work is saved on main of its canonical home or in an open proposal there, and each member's Branches card says how

Date: 2026-12-23

## Status

Accepted

## Context

The operator made one rule on 2026-12-21 for every repository of their work,
WeForge's among them: nothing is saved until it is on `main` of its canonical
home, or in an open proposal there that says when it lands. A local commit, a
branch pushed with nothing that owns it, a push to a mirror, and a stash are
not saved. Every session ends with each of its commits in one of those two
places. Their reason is that no work is ever to be lost in an unmerged branch.
In the repositories read when the rule was made, the danger was never the
patches. It was the bare branches nobody sweeps.

A weekly check outside the city reads every branch on each canonical home and
reports any whose changes `main` lacks. It needs a way to tell work that is
owned from work that is stranded.

WeForge's own practice adds one thing the rule's words do not name. A change
lives on its branch across sessions and days, through its spec, plan, and
build, before all of it is proposed. The city reads such a branch as saved
while it is on the canonical home and an open bead of the city's owns it and
says what lands it. That reading is the city's, and the operator can correct
it.

On 2026-12-23 the branches of every member were read. Some held work that no
patch proposed and no bead owned. Most of the rest of what `main` lacked had
reached it in a later form, and the branch had stayed.

## Decision

Work is saved once it is on `main` of its repository's canonical home, or in
an open proposal there that says when it lands. A session ends with each of
its commits in one of those places, or, for a change still in work, pushed to
the change's branch on the canonical home with an open bead of the city's
that owns it and says what lands it.

A branch whose changes `main` lacks, with no open proposal that says when it
lands and no such bead, is stranded. It is closed, and its work discarded,
only on the Mayor's decision recorded on a bead.
[ADR 0032](0032-nothing-is-left-behind-when-work-merges.md), still proposed,
asks for a recorded decision before work that will never merge is removed.

Every member carries a `## Branches` card in its `AGENTS.md`. The card is
short, and it says what is true of that repository:

- its kind: delivery, record, or mirror, and of what it is a mirror;
- its canonical home and its mirrors;
- how a change lands there, and the gate it passes;
- any branch that only a tool writes;
- any submodule, with the producer it pins. A submodule pins a commit on the
  producer's `main`, never a branch.

WeForge's code repositories are of the delivery kind: a change lands by patch
after its checks, and a GitHub copy is a mirror that nobody writes by hand,
as
[ADR 0036](0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md)
records.

A change that makes a card false changes the card with it.

## Consequences

A new member gets its card in the change that creates it, with the sentence
that points its sessions here. [README.md](../../README.md) says so, and
[CONTRIBUTING.md](../../CONTRIBUTING.md) states the rule to those who
contribute.

The canonical home of a public member is its repository as the seed serves
it. A private member is not on the seed: its canonical home is its repository
on its delegates' nodes, so a check outside the city reads its branches only
with a delegate's access.

This record binds what is saved and what each repository says. It does not
build the weekly check, and it makes nothing push by itself. When it was
accepted, no program in the city pushed a session's commits at its end or at
a restart, and none reported a commit that no canonical home held. Until one
does, the rule rests on each session pushing what it made.
