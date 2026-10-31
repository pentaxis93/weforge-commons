# The beads loop: WeForge's work runs on its beads

Date: 2026-10-31. Status: approved by the operator on 2026-10-31. Home: weforge-commons. Slug: `beads-loop`.

## Intent

`planning-beads` built WeForge's Beads store and gave WeForge Method three
answers: the brainstorm records a change's brief on an epic, writing-plans
decomposes the approved plan into beads, and the execution skills claim and
close them. It did not say how a session starts and finds its work, what
happens to a part's bead when its patch merges, who closes an epic, what a
session is told by `bd prime` at start, or how the operator's intent reaches
the beads. The first day showed the gaps: three parts merged and their beads
stayed open, because no stage owned the moment; every session read Beads'
default start-up text, which tells it the repository has no remote and that
it must not push; and the operator's two focus slots lived only in the
operator's own record, where no session reads.

This change completes the loop. It makes the beads WeForge's whole planning
surface, with the operator's own record and the repositories' issues as the two
doors through which work arrives, names every moment at which a session
writes to the beads and puts each moment in the Method's answer for the stage
where it happens, writes WeForge's own start-up text, and encodes the
operator's capacity as priority so that a session can read it, act on it and
recommend at each transition. It leaves the beads in the shape Gas City's
documentation says a city adopts: plain task beads, blocking dependencies,
priority as the only order, epics for tracking.

The operator's request, in the operator's words: "the bead is essential; that
is the actual execution unit. The issues and the [operator's own record] above that exist
only to make sure that the correct beads get created." And: "We have to lower
the friction of these transactions, these transition points."

## The decisions this rests on

Each was taken by the operator in the brainstorm of 2026-10-31.

- **Beads are the planning surface; the operator's own record and issues are doors.** The
  operator's own record is where intent forms and is handed over as a slug.
  Issues are the public door: anyone who is not one of WeForge's sessions
  reports a problem or asks for work there. Everything that is work is a
  bead. WeForge's own work opens no issue of its own, slugged or not: no home
  issue, no sub-issue. ADR 0003's home and ADR 0004's sub-issue convention
  are superseded in the parts that rest on issues.
- **A bead names the issue it answers, and the issue closes when the work
  lands,** not when the bead is filed. An issue's one state is honest: open
  means not yet answered. A bead that answers an issue with a decision or a
  comment closes it at once.
- **Capacity is two focus slots, written as priority.** P1 means in a focus
  slot; at most two epics carry it. P2 is planned and next; P3 is filed and
  waiting; P4 is parked; P0 preempts. A task bead carries its epic's
  priority.
- **The session that closes an epic recommends the next one** and sets the
  priorities when the operator agrees. No milestone fact is kept in the
  beads: the route is the dependencies between epics and each epic's
  completion condition.
- **A store per lane.** WeForge's store holds WeForge's changes, including
  parts that land in repositories that are not members. The operator's
  personal repositories, Babbie's move among them, get a store of their own
  in a change of the operator's; a bead lives in the store of the change it
  belongs to, not of the repository it lands in. A directory per city, which
  the operator's arc `#repository-homes` decides, is how a session will find
  its store; until then nothing in this change needs a second store to exist.
- **Standing answers, not formulas or scripts** (see Approaches).

## Goals

- Every moment a session writes to the beads is named once, in the answer for
  the stage where it happens, so a session never has to remember it.
- A session started with nothing told to it can find its work from the beads
  alone and propose; a session told a slug needs nothing else.
- A transition, a task done, a part merged, an epic closed, costs the operator
  one answer, with a recommendation in front of it.
- WeForge's `bd prime` text says what WeForge's sessions do and nothing that
  contradicts the Method.
- The records say what is true: beads are the planning surface, issues are the
  door, the epic is the home record.
- The five changes in flight are brought current and the five home issues
  closed, so the new way starts without duplicates.

## Non-goals

- Gas City, formulas, molecules, convoys, gates or a second store. The beads
  keep the shape that `planning-beads` chose and Gas City adopts as it stands.
- A readable public view of the beads beyond the JSONL export. That is a
  change of its own, when wanted.
- Synchronising beads and issues by mechanism. The link is a name in the
  bead and a close in the ship step.
- Docket. It reads issues and is not yet deployed; what it does with an issue
  that has a bead is the business of `docket-guest`.
- The operator's personal store and the move to a directory per city.
- Changing Superpowers itself or the harness hooks that run `bd prime`.

## Anti-goals

- A rule written as "never" or "nothing": the operator rejects absolute
  negative rules and unasked-for machinery.
- A status kept in two places. Wherever a fact can be read from the beads it
  is not also written in prose, in an issue or in a record.
- A moment that depends on a session's memory rather than on the stage it is
  in.

## Constraints

- `bd` 1.3.2 and Dolt 2.6.2, pinned on every machine. Verified in a
  throwaway store on 2026-10-31: `bd prime` prints a tracked
  `.beads/PRIME.md` whole in place of its default and appends memories;
  `bd ready` orders by `(priority, created_at, id)`, lists open epics among
  the ready work, and takes `--parent <epic>` and `--exclude-type epic`;
  priority does not cascade from a parent to its children; beads nest to any
  depth with `--parent`; `--external-ref` is a field on create and update;
  claims are atomic with a lease that `bd reclaim --older-than 16h`
  recovers. Beads' default prime text is 5.5 kB; the Method's answers are
  read beside it, so the replacement should be shorter, not longer.
- The Method's integration routes one file per skill and `working.md` at
  once; a session-start answer and a ship answer have files to go in:
  `working.md` and `ship.md`. The contract lists the upstream phrases an
  answer depends on.
- Every machine's sessions reach the store through `BEADS_DIR`; a tracked
  file in `.beads/` reaches a machine when its checkout of this repository
  moves to the commit that holds it. Babbie's checkout resets to `rad/main`
  hourly; the workstations' checkouts are moved by their own configuration.
- Public records name a change by its slug, never by a bead ID (ADR 0008).
  Member repositories gain no `.beads` directory, hook or instruction file
  (ADR 0012).
- The operator's own record is private; no public document describes it beyond
  calling it the operator's own record, as ADR 0007 and ADR 0012 already do.
- Radicle issues are closed with `rad issue state --solved` or `--closed`
  and commented with `rad issue comment`; a patch does not close an issue by
  itself.
- WeForge Method's own records bound what its integration may say: its
  ADR 0014 keeps ecosystem policy out of the integration's answers, because
  an answer binds every project that selects the integration, and ADR 0016
  admitted the planning store by conditioning on `BEADS_DIR`. The
  `weforge:radicle` skill in the Method states the sub-issue rule and
  resolves issues at merge.

## Approaches

Three were considered; a fourth, a sync between beads and issues, fell away
once issues were decided to carry no state.

- **A. Standing answers.** The loop lives where the rest of the Method
  lives: one answer per Superpowers stage, with a session-start answer and a
  ship answer added, plus WeForge's own `bd prime` text in a tracked
  `.beads/PRIME.md`, and the records that follow. No new tooling. It relies
  on sessions following prose, which is how every other rule here works, and
  it extends exactly what `planning-beads` set up.
- **B. Formulas.** Encode the loop as a `bd` formula poured per change, with
  gates at the approvals, so the beads drive the sequence. It resembles Gas
  City's Superpowers pack, but Gas City has left `bd`'s molecule model for a
  formula compiler of its own, so this would build structure the pilot
  replaces rather than inherits; and `planning-beads` put formulas out of
  scope on Beads' own advice that most work needs only epics and
  dependencies.
- **C. A skill with scripts.** A `weforge:beads` skill whose scripts perform
  the moments. Deterministic where prose might be skipped, but machinery of
  our own on top of one-line commands, and nothing a city would use.

The operator chose A. If a moment turns out to be skipped in practice, a
script for that one moment can be added then, with evidence.

## Design

### The loop

One change, from intent to closure, with the moment at which each stage
writes to the beads:

1. **Intent** forms in the operator's own record and is handed over as a slug,
   or arrives through an issue, or is noticed mid-session.
2. **Brainstorm** (a session started in weforge-commons, `brainstorming.md`):
   ends at the approved spec, committed on the slug's branch in the home, and
   the epic: `bd create "<title>" -t epic -l <slug> -d "<brief>" -p <N>`,
   where the brief is the request, the home, the parts in each repository and
   their order, the completion condition and the spec's path, and the
   priority is the one the operator gives it, P2 when a slot is not open.
   When the brainstorm started from an issue, the epic carries the issue as
   its external reference, `--external-ref "<repository> issue <full id>"`,
   the brief names it, the session leaves one comment on the issue, "Taken
   up as `<slug>`; it closes when the work lands," and the issue stays open.
   Where the change waits on another change, `bd dep add <this epic> <other
   epic>`. No issue is opened.
3. **Plan** (a fresh session in the home, on the branch, `planning.md`): the
   session is told the slug; `bd list --label <slug> -t epic` finds the epic,
   whose brief names the spec. The approved plan is decomposed in three
   levels. Under the epic, one **part bead** per repository the change lands
   in, the home included, labelled `member:<repository>`; a part is what one
   patch delivers, and it is closed by the ship when that patch merges. Under
   each part, one **task bead** per plan task, with `blocks` dependencies
   where order matters; tasks are closed by execution. A change that lands in
   its home alone has one part. Every bead is created with the epic's
   priority, which `bd` does not cascade: `bd create ... --parent <part>
   -p <N>`. The part beads that `planning-beads` populated are already this
   shape, minus the tasks.
4. **Execute** (`executing.md`, unchanged in substance): `bd ready --parent
   <epic> --exclude-type epic`, claim as a task starts, close with a reason
   as it completes, file discovered work at once with `discovered-from`,
   change the beads when the plan was wrong. A part bead is never claimed by
   execution and never closed by it; the tasks beneath it are. A part worked
   by a session in another repository is worked the same way: the session is
   told the slug, finds the epic, and takes the ready tasks under the part
   labelled with its repository.
5. **Finish and ship** (`finishing.md`, `ship.md`): opening the patch is
   routine; the patch names no bead, as ADR 0008 requires, and needs none:
   its branch is the slug and its repository names the part. When the patch
   merges, the ship resolves the part, `bd list --label <slug> --label
   member:<repository>`, closes it with the merge commit in the reason, and
   resolves each issue the part's beads carry as external references, with
   `rad issue state --solved` and a comment naming the slug and the commit.
   When that part was the epic's last open child, the ship goes on to the
   epic's close.
6. **Close the epic** (`ship.md`): check the brief's completion condition
   against the evidence, record the evidence where the home keeps it, close
   the epic with the evidence's path in the reason, and recommend for the
   slot: "the slot is open unless you hold it with work elsewhere; here the
   next is `<slug>`, because ..." Among the P2 epics, prefer those whose
   blockers are closed, then the one that unblocks the most other work; on a
   tie, name the tied epics oldest first with a line each; when no P2 epic
   exists, say so and name the unblocked P3 epics. When the operator agrees,
   move the entering epic and its open beads to P1:
   `bd update <epic> -p 1` and
   `bd list --parent <epic> -s open,in_progress --json | jq -r '.[].id' |
   xargs -n1 bd update -p 1`, or its equivalent. The leaving epic is closed,
   so needs no move. The session reports what it did, and the operator's
   own record is the operator's to update.
7. **Sync** before the session ends, as `working.md` already says.

### A session's start

`working.md` gains an answer, "Finding work", that holds for every session
in a connected project:

- Told a slug: resolve it to the epic and read its brief; work follows the
  stage the session is in.
- Told nothing: `bd ready --exclude-type epic` shows the ready tasks in
  priority order; epics and parts are containers, never claimed. The session
  proposes what it would take and why, and claims only once the operator
  agrees. A small session for maintenance takes from the ready work that is
  under no P1 or P2 epic, or whatever the operator points at.
- Work noticed in any session, at any stage, is a bead filed at once, with
  `discovered-from` when something revealed it; it is not an issue. A bead
  that answers an issue carries it as its external reference and leaves the
  one comment on it.

### WeForge's `bd prime` text

A tracked `.beads/PRIME.md` in this repository replaces Beads' default. It
says, in about a page: what this store is and whose work it holds; that a
session's name is its actor; the loop above in its shortest form, with the
commands for the moments; the priority scale and what it means; that a bead
names the issue it answers and the issue closes when the work lands; that
public text names a change by its slug; and that `bd sync` runs before the
session ends. It says nothing about remotes, pushing or which tools a
session may use: WeForge Method and the repository's `AGENTS.md` govern
those. `agent.profile` is left alone: with a `PRIME.md` present, `bd prime`
prints it whole and the profile changes nothing, verified on `bd` 1.3.2.

Beads appends memories to the prime text. This change writes none and sets
no rule for `bd remember`; a fact a session needs lives in a bead, a brief,
a record or an answer.

### Priority as capacity

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting the slots | The operator, or a session at once, saying so |
| P1 | In a focus slot; at most two epics | The session that fills the slot, at the operator's word |
| P2 | Planned and next when a slot opens | The brainstorm, or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

Every bead under an epic carries the epic's priority, so `bd ready` across
the store reads in slot order, and a bead under no epic carries its own.
`bd` does not cascade priority, so a bead is created with it and a slot
change moves the epic and its open beads together, as step 6 shows.

The two slots are the operator's capacity, not this store's: a slot may be
held by work in another store, as Babbie's move holds one today. So this
store shows at most two P1 epics, and whether a slot is open is the
operator's word, never inferred from the count. An epic may exist before its
brainstorm, at P2 or P3, when the operator has already decided it is next;
its brief is then a line or two from the operator, and the brainstorm fills
it in.

### Issues as the door

An issue is where anyone who is not a WeForge session reports a problem or
asks for work: a member's issues for that member, this repository's for the
ecosystem or for a report with no obvious home. A session that takes an issue
files a bead with the issue as its external reference, leaves one comment on
the issue saying it is taken up and closes when the work lands, and works the
bead. The comment is the door's only acknowledgement: it tells the reporter
and the next session that the issue is held, and it is not a status that is
kept. The issue closes when the work that answers it lands, by the ship, with
`rad issue state --solved`, or at once when the answer is a decision or a
comment, by whoever gives it, with `--closed`. An issue that routes to
another repository is answered by a bead there and closed with a comment
saying so; no second issue is opened.

WeForge's own sessions open no issue for their own work. The home issue and
the sub-issue retire: the epic is the home record, its child beads labelled
`member:<repository>` are the parts, and a reader of a public member whose
home is private reads the change's beads in the public export.

### The records

- **A new ADR**, "WeForge's work runs on its beads", in Nygard's form, that
  records the decisions above and supersedes ADR 0004 whole and ADR 0003 in
  the home-issue parts: the home stays one repository per change, settled in
  the brainstorm, holding the spec, the plan and the evidence; what the home
  issue held, the parts, their order and their state, is the epic's; whoever
  closes the last part closes the epic. The ADR says which of ADR 0003's
  sentences stand and which it replaces, following ADR 0012's precedent of
  superseding whole where the whole is replaced. ADR 0005's "records the
  brief in the home issue" is amended by a status note pointing here, as
  ADR 0007's was by ADR 0012. ADR 0012's status gains the same note where it
  speaks of a home issue.
- **CONTRIBUTING.md**: "How WeForge is planned" says beads are the planning
  surface and issues the door; "One home per change" loses the home issue
  and keeps the home; "Home issues and sub-issues" is replaced by a short
  section on a change's parts: one part bead per repository under the epic,
  labelled by repository, closed when its patch merges; "How a change arrives"
  says a part arrives as the slug, found in the beads; "Filing an issue here"
  describes the door only, keeps the inbox and the slug, and drops the home
  issue and "the brief is on its epic" moves to a section on the loop. The
  text fixes the two points the `planning-beads` review left: the Delivery
  line mentions the hourly export commits, and Babbie is introduced before
  its node is named.
- **AGENTS.md**: the brainstorm records the brief on the epic only; the
  "other work" bullets point at the epic rather than the home issue; the
  Delivery line is corrected.
- **README.md**: the ADR index gains the new record and marks the superseded
  ones.

### What is the integration's and what is WeForge's

The integration's answers stay generic and conditioned on `BEADS_DIR`, as
the Method's ADR 0014 and ADR 0016 require: a session finds work from the
store and proposes; priority is capacity and the store's own `PRIME.md`
gives the scale; the plan's beads carry the epic's priority; the merge closes
the delivered bead and the issues the project's conventions say the work
answers; the last part's close closes the epic with a recommendation by the
rule above. The numbers and the door are WeForge's: two slots, what each
priority means here, issues as the door and how a Radicle issue is closed
live in `PRIME.md` and `CONTRIBUTING.md`, which the answers point at. One
rule, one text: where `PRIME.md` restates a moment, it restates the command,
not a second rule.

### The Method's part (weforge-method)

- `working.md`: the "Finding work" answer; the Planning store answer names
  priority as capacity and the actor as the session's name.
- `weforge:radicle`: its sub-issue section, which tells every session how to
  open a sub-issue, read the home issue first and close the home issue after
  the last part, goes; what remains says that a bead names the issue it
  answers and that the merge resolves the issue with `--solved`. The Method's
  ADR 0014, which adopted the sub-issue rule, is superseded in that part, and
  ADR 0015, which ties the slug to the home issue, gains a status note.
- `brainstorming.md`: the epic is created with the operator's priority, names
  the issue it started from, draws its dependency on another epic, and opens
  no home issue; the brief's contents as today.
- `planning.md`: the three levels, epic, part per repository and tasks, with
  the part as what the ship closes; every bead created with the epic's
  priority.
- `executing.md`: unchanged in substance; the wording is checked against the
  loop.
- `ship.md`: the merge resolves the part by slug and repository, closes it
  and resolves the issues its beads reference; the epic's close with the
  recommendation, its tie and empty cases, and the priority move with its
  loop.
- `finishing.md`: unchanged, or a sentence pointing at ship for the bead.
- `contract.toml` and the route's checks: entries for any upstream phrases
  the new answers depend on; the installation check passes.
- The integration's own ADR, in weforge-method's record, as its `planning-
  beads` part had.

### The workstations' part (pentaxis93-dotfiles)

The workstations' checkout of this repository, from which their `bd` reads
`PRIME.md` and the tracked configuration, is a dedicated service checkout at
`~/.local/share/weforge/beads/weforge-commons`, apart from the operator's
working clones under `~/src`; it was cloned once by hand and nothing moves
it: the dotfiles' `bd-sync.service` runs `bd sync` and `bd reclaim` only.
The unit gains the step Babbie's export already has, a fetch of this
repository's canonical `main` and a reset of the checkout to it when the
checkout is on `main`, with its test and an apply on Mani and Oreb. This is
a part of a WeForge change that lands in a repository that is not a member,
as `planning-beads` had, and it is a part bead labelled
`member:pentaxis93-dotfiles`.

### Migration

Work in the plan, done by the session that executes it, in WeForge's store:

- Close the merged parts: `weforge-ci`'s infrastructure part (weforge-infra
  `413b5e6`, merged), `chosen-labels`' weforge part and its infrastructure
  part, each with the merge commit in the reason; check every other open
  part against its repository's `main` and the home issue's state before
  the issue closes.
- Set priorities. `weforge-ci` and its open tasks P1. This change's epic P1:
  the operator gave it slot 1 on 2026-10-31, beside `weforge-ci`. The four
  other epics, `chosen-labels`, `declared-pages`, `weforge-pages` and
  `radicle-releases`, P3 with their tasks, since the operator's standing
  allocation ranks none of them next; the operator may raise any of them.
  The prime-text bead that `planning-beads` filed is absorbed by this change
  and closed as superseded by its epic.
- Enter `gascity-pilot` at P2, blocked on `weforge-ci`: the operator decided
  on 2026-10-31 that `weforge-ci`'s slot goes next to the Gas City pilot,
  which builds Docket's guest in Gas City and is judged before any adoption.
  Its brief is that sentence and the operator's words; its brainstorm fills
  it in.
- Close the five home issues, four in weforge-infra and `radicle-releases`'
  in weforge, and the open sub-issues, three in weforge, one in
  weforge-method and any in pentaxis93.dev. Before each closes, its state is
  carried into its bead and its repository and full ID are set as the
  external reference of the epic or the part it was, so the link from the
  bead back to the retired issue survives. Each then closes with a comment
  naming the slug and saying the change's record is its epic in WeForge's
  beads, read from the export.
- Babbie's move and the operator's arc are not entered; they belong to the
  operator's store.

### Verification

- `python3 checks/check.py` passes here; weforge-method's installation check
  passes; the route prints the new answers for each skill.
- A fresh `claude --print` session on Babbie, with nothing told to it, prints
  WeForge's prime text, lists the ready work in priority order and proposes;
  a fresh session told a slug finds its epic and brief.
- On Mani and on Oreb, `bd-sync.service` moves the checkout and `bd prime`
  prints WeForge's text.
- After migration, `bd ready` for each epic matches its repository's state,
  `bd list -t epic` shows at most two P1 epics, and `rad issue list` in each
  home shows the five home issues closed with their comments.
- The evidence record in `docs/evidence/` names each of these with its
  output.

## What's left to the builder

- The exact wording of each answer and of `PRIME.md`, within the contents
  above, and whether `finishing.md` says anything.
- The shape of the dotfiles' fetch-and-reset step and its test.
- The exact form of the priority-move loop in `ship.md`, given the commands
  above work on `bd` 1.3.2.
- The order of the ADR's text and which sentences of ADR 0003 it quotes as
  standing.

## Research

- Gas City (`gastownhall/gascity`, `main` as of 2026-10-31): engdocs
  glossary, beads, and life-of-a-bead; docs on formulas, CLI and config;
  release notes v1.4.0, v1.5.0, v1.5.1; the ROADMAP; design notes on
  convoy-first formulas and the Beads–Dolt contract. `gastownhall/gascity-
  packs`: the `superpowers` pack's README, requirements, the build and
  development formulas and the worker role fragment. Beads docs: prime,
  remember, reclaim, heartbeat, formulas, molecules, dependencies,
  coordination, Claude Code and Codex integrations. Read by a researcher in
  this brainstorm; the findings that shaped the design: pull not push, with
  the claim as the first act; priority as the only order in both tools;
  plain task beads and `blocks` edges, epics as tracking only; the agent that
  did the work closes its bead and the container is closed separately; the
  pack decomposes a plan into scope-only task beads and drains them one claim
  at a time, closing each with the commit or PR in the reason; no milestone
  or focus concept exists in either tool.

## Library

Read in full unless stated, from the reference library, originals verified
by SHA-256 against their cards:

- Thiago Maior, *The Cloud DevOps Engineer's Guide*, 978-1-83546-167-9,
  `clouddevopsengineersguide.epub`, sha256 `1866f693…`,
  `EPUB/Chapter_1.xhtml#h3_28` "Kanban: Visualizing the flow of work", read
  in full. Kanban is flow-based: visualize the workflow, limit work in
  progress, optimize flow; explicit WIP limits "prevent bottlenecks and
  ensure a smooth, continuous flow of work," and the method suits "teams that
  deal with a high volume of unplanned work." Supports the two slots as an
  explicit WIP limit and the small sessions beside them as the unplanned
  work Kanban expects.
- Gregor Hohpe, *The Software Architect Elevator*, 978-1-492-07754-1,
  `softwarearchitectelevator.epub`, sha256 `5033c5d7…`,
  `OEBPS/ch25.html` "Single Source of Truth", read in full with the
  following "Trunk-Based Development". Version control helps "if all team
  members look at the same version"; copies kept apart give "each person
  their own source of truth, which is going to lead to friction in the best
  case and lost information in the worst," and a shared document ended
  "my version versus your version" discussions. Supports retiring the home
  issue as a second copy of the epic's state.
- Tanusree McCabe, *Fundamentals of Enterprise Architecture*,
  9781098159375, `fundamentalsofenterprisearchitecture.epub`, sha256
  `f63f8a35…`, `OEBPS/ch04.html#ch04_distribute_single_source_of_truth_…`
  "Distribute: Single Source of Truth", read in full. One authoritative
  source per piece of information avoids "proliferation, or having multiple
  places to find the same information"; a contribution made elsewhere should
  be "encouraged to contribute … to the official source of truth and link to
  it." Supports the door-and-record shape: an issue is a contribution, the
  bead is the record, and the bead links back.

The library has no book on issue-tracker practice or on agent task
coordination as such; "WIP", "kanban", "triage" and "single source of truth"
were the terms searched across cards and tables of contents.
