# 12. WeForge's work is planned in its beads

Date: 2026-10-31

## Status

Accepted

Supersedes [ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md).

Amended 2026-10-31 by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): the brief is on the epic alone, and parts and tasks are beads beneath it.

## Context

WeForge Method hands a change from stage to stage through documents: the
brief, the spec and the plan. Nothing holds the graph of work in flight
between changes or across the repositories one change touches. What blocks
what, what is ready to take, what a session noticed and set aside, and who
holds what are written in prose, in issue bodies and status paragraphs, and
every session that needs the picture rebuilds it by reading the repositories.
Where several changes run at once, that record becomes paragraphs of commit
hashes, patch IDs and dependencies drawn in words, kept current by hand.

[ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md) placed WeForge's
planning in its issues. Issues serve well as a place where anyone reports a
problem or asks for work, but an issue body is a document, and it carries the
same prose dependencies.

Beads (`bd`) is a dependency-aware issue tracker built for agents that work
across many short sessions. Dependencies are data rather than prose; a fresh
session asks for the ready list instead of rebuilding it; work discovered
along the way is filed at once and linked to the work that revealed it; and a
claim shows who holds what. Beads stores its database in Dolt, a
version-controlled SQL database, and it is the work store of Gas City, an
orchestration platform whose Superpowers pack runs the process WeForge Method
runs. Its documentation says most work needs only epics and dependencies.

Three surfaces of planning follow from this:

- Each contributor's own planning, where ideas take shape before they are
  work, is their own affair, as ADR 0007 said.
- Issues are the public contribution surface: anyone may open one to report a
  problem or ask for work.
- Beads are the planning surface: everything that has taken enough form to be
  worked, with the graph between those things.

Dolt cannot push to Radicle: it has its own git client and rejects the `rad`
URL scheme. It pushes its history as the ref `refs/dolt/data` to a plain bare
git repository, on disk or over `git+ssh`, and Radicle accepts and replicates
that ref when it is pushed with git. One bridge, a fetch and a push of that
ref, carries the store's history onto Radicle.

This record supersedes ADR 0007 whole rather than amending it, following the
precedent of [ADR 0001](0001-ecosystem-decisions-live-in-weforge-ecosystem.md):
a record is either superseded entire or amended in place, and a record half
superseded would fit neither this repository's checks nor its readers.

The decision rests on these readings:

- Trevoir Williams, *Agentic AI for DevOps Engineers*
  (`agenticaifordevopsengineers.epub`, sha256 `eb34fc17…`), "Production
  safeguards for durable memory": durable memory holds concise, verified facts
  with provenance and concurrent-write controls, and excludes temporary
  reasoning chains and unverified model output. The store holds work and its
  graph, not session output.
- Adam Bellemare, *Building Event-Driven Microservices*, 2nd edition
  (`buildingevent-drivenmicroservices2ndedition.epub`, sha256 `278be29e…`),
  "Implementing Orchestration via a Durable Execution Engine": work state kept
  in a durable store outside the worker lets the worker resume from its last
  known good state, at the cost of a new dependency. Sessions are the
  disposable workers; the store is that state.
- Andrew Harmel-Law, *Facilitating Software Architecture*
  (`facilitatingsoftwarearchitecture.epub`, sha256 `17614a48…`), "ADRs in
  Work-Ticketing Systems": typed fields, status and queries are what a
  ticketing system adds over documents. The beads are that typed layer; the
  ADRs stay as files.
- Gregor Hohpe, *The Software Architect Elevator*
  (`softwarearchitectelevator.epub`, sha256 `5033c5d7…`), "Single Source of
  Truth": one shared version that everyone edits ends the friction between
  versions. There is one store, and other text points at it instead of
  restating it.

## Decision

WeForge's work is planned in its beads. Issues are the public contribution
surface; WeForge's own planning may start from an issue or directly as a bead.

There is one Beads store for the whole ecosystem. It is public, because it is
the planning of an open-source distribution, and it is homed in
weforge-commons, in its `.beads/` directory, with the issue prefix `wf`.

The store follows Beads' documented practice:

- Each change in flight is an epic, labelled with the change's slug as a bare
  label. Its description is the change's brief.
- An approved plan is decomposed into task beads under the epic before
  execution starts, and execution runs from them: ready, claim, work, close.
- A part of a change worked in another member is a child bead of the epic,
  labelled `member:<repository>`.
- Work noticed along the way is filed at once with a `discovered-from`
  dependency on the bead being worked.

The store's history is published on Radicle. Every machine syncs the store
through a hub, a bare git repository on Babbie, the host where WeForge's agent
sessions run, exactly as Beads documents.
Babbie mirrors the hub's `refs/dolt/data` into weforge-commons on Radicle and
commits the store's JSONL export to `main`, so that anyone can read the store
or rebuild its database from the public repository.

A public record names a change by its slug, never by a bead ID, as
[ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md) requires of every
name a change is pointed at by.

This record keeps what ADR 0007 decided and this record does not change. The
brief is the change's handover artifact, now on its epic, and on the home
issue when one exists. The decisions of
[ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md) stand: a
change is designed from weforge-commons, and the brainstorm ends at the
approved spec, with planning and execution in a fresh session in the home.
[ADR 0003](0003-one-home-repository-per-change.md) still places each change in
one home repository. How a contributor orders their own work is their own
affair.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) says that WeForge is planned in its
beads, what an issue is for, that a change's brief is on its epic, and how to
read the store and rebuild it. This repository's [AGENTS.md](../../AGENTS.md)
has the brainstorm record the brief on the change's epic.

No member repository gains a `.beads` directory, a hook or an instruction
file. Sessions in every member reach the one store through their machine's
configuration, set where each machine's configuration lives: WeForge Method's
Superpowers integration answers when a session reads, claims, files and syncs
beads; the operator's workstations get the store through their dotfiles; and
the next Babbie declares the hub, the server and the mirror in its Nix
configuration.

Each machine runs the same pinned `bd` and Dolt, because `bd` refuses a
database migrated by a newer binary. A new dependency comes with that: the
store's availability depends on the hub on Babbie, and its format on Beads and
Dolt.

Gas City is not adopted by this record. Its adoption is a later decision, and
the store is shaped so that a city can take it over as it stands.
