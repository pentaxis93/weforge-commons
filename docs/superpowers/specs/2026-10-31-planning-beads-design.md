# WeForge's work is planned in its beads

Date: 2026-10-31. Status: approved by the operator on 2026-10-31. Home: weforge-commons. Slug: `planning-beads`.

## Intent

WeForge Method hands a change from stage to stage through documents: the
brief, the spec, the plan. Between changes, and across the repositories a
change touches, nothing holds the graph of work in flight. What blocks what,
what is ready, what a session discovered and set aside, and who holds what
live in prose, in issue bodies and status paragraphs, and every session that
needs the picture rebuilds it from the repositories. The cost shows wherever
several changes run at once: the record of two changes in progress is a pair
of hand-written paragraphs of commit hashes, patch IDs and dependencies drawn
in words, kept current by a person.

Steve Yegge's Beads (`bd`) is a dependency-aware issue tracker built for
exactly this gap. Its author's account, "Introducing Beads" (October 2025),
and the appendix in which Claude describes using it, name the failure of
documents as agent memory and the remedy: dependencies as queryable data
rather than prose, a ready list a fresh session can ask for, discovered work
filed at once instead of dropped, and claims that show who holds what. A year
on, Beads is a 1.x product on an embedded, version-controlled SQL database
(Dolt), and it is the work store of Gas City, the orchestration platform
whose Superpowers pack runs the same process WeForge Method runs.

This change adopts Beads as WeForge's planning surface: one public store for
the whole ecosystem, homed here, in which every change in flight is an epic
and its work is beads, synced through Babbie and published on Radicle as part
of the collaboration history. It does not adopt Gas City. That is a later
change, piloted after the next milestone on a stable base; this change is
shaped so that the store it creates is the store a city would adopt unchanged.

## The three surfaces

The design rests on a distinction the operator drew, which every part below
follows.

- **The operator's own record** is a private thinking space, where ideas take
  shape before they have any. Nothing moves from it into Beads, and WeForge's
  public documents do not describe it, as ADR 0007 already requires. It is
  outside this change.
- **Issues** are the public contribution surface. Anyone may open one to
  report a problem or ask for work, and Docket keeps reading them. They are
  optional for WeForge's own planning: a change may begin as an issue, or
  directly as a bead.
- **Beads** are the planning surface. Everything that has taken enough form to
  be worked, and the graph between those things, is here. It is public because
  it is the planning of an open-source distribution.

## Goals

- A fresh session, in any member, starts from the current graph of work in
  flight: what is ready, what is claimed, what blocks what.
- Dependencies, readiness and claims are data a session queries, never prose a
  session or a person maintains.
- Work noticed along the way is filed at once, linked to the work that
  revealed it.
- The store's history is part of WeForge's public collaboration record, on
  Radicle, and anyone can read it or rebuild the database from it.
- The store, its granularity and its session loop follow Beads' documented
  practice, so that Gas City can adopt the store as it stands.

## Non-goals

- Gas City, formulas, molecules, gates, mail or any orchestration. Beads'
  documentation says most work needs only epics and dependencies; that is all
  this change uses.
- Replacing the spec or the plan. Both stay written documents. What changes
  is that an approved plan is decomposed into beads and executed from them.
- Replacing issues or changing Docket. Issues keep their role; Docket keeps
  reading them.
- Synchronising beads with Radicle issues in either direction. A bead that
  refines an issue names it; closing is a rule people and sessions follow,
  not a mechanism.
- Member repositories. No member gains a `.beads` directory, a hook or an
  instruction file; sessions in members reach the one store through their
  machine's configuration.

## Anti-goals

- A second source of truth for execution state. The store holds the graph;
  issue bodies and status paragraphs point at beads by slug and stop
  restating what the graph knows. Hohpe's observation about shared documents
  applies: when everyone works on one version, the "my version versus your
  version" discussions go away.
- Session output in the store. Williams' safeguards for durable agent memory
  exclude temporary reasoning chains and unverified model output; a bead
  carries concise, verified facts about work, and the operator's thinking
  stays in the operator's record.
- Improvised sync. Beads syncs Dolt history through a Dolt remote, as its
  documentation describes; this design adds one step, in one place, to carry
  that history onto Radicle, and nothing else.
- Public records that cite bead IDs instead of slugs. ADR 0008 makes the slug
  the one name a change is pointed at by; a bead carries the slug, and public
  text names the change by it.

## Constraints

- **Dolt cannot reach Radicle.** Verified on 2026-10-31: Dolt has its own git
  client, never calls the git CLI, rejects the `rad` scheme, and pushes its
  history to a plain bare git repository on disk or over `git+ssh`,
  writing `refs/dolt/data` and a one-file marker branch
  `__dolt_remote_info__` that bootstrap does not need. Radicle in turn
  accepts `refs/dolt/data` from `git push`, stores it in the signer's
  namespace and lists it in the signed refs that other nodes replicate. The
  bridge between the two is one git push or fetch of that ref.
- **The tracked files record the Dolt mode.** `.beads/metadata.json`, which
  Beads tracks in git, carries `dolt_mode`, so one tracked file cannot say
  embedded on a workstation and server on Babbie. Beads provides the
  environment switch `BEADS_DOLT_SERVER_MODE` and an untracked
  `config.local.yaml`, merged last, for machine-specific settings.
- **Several writers need a server.** Beads' embedded mode serves one writer at
  a time; its documentation says to use server mode, a `dolt sql-server`,
  when several processes on one machine write. Babbie runs several sessions
  at once.
- **One `bd` version across machines.** `bd` exits when a database was
  migrated by a newer binary, so every machine runs the same pinned pair.
  The pin is `bd` 1.3.2 and Dolt 2.6.2: what the spike ran, and Gas City's
  floor for a managed store. nix-config's nixpkgs channel (26.05) carries
  `beads` 1.0.3 and `dolt` 1.86.6, and unstable 1.3.1 and 2.5.0, so
  nix-config overrides its packages to the pinned releases rather than taking
  the channel's versions.
- **No JSONL-only mode.** Beads 1.3 has removed every backend but Dolt. The
  JSONL file is an export for viewers and interchange, never the store.
- **Pins stay the rule.** `bd` and `dolt` are pinned and changed by reviewed
  deploy, like every tool we do not own.
- **The current Babbie is being replaced, and it is two layers.** Sessions,
  the harness settings and the Radicle identity live inside the Orca
  container, which has no systemd; schedules, sshd and the bind-mounted home
  under `/var/home/core` belong to the CoreOS host. The store starts on this
  Babbie, from pinned release binaries, and the cutover carries the hub and
  the server across as declared services of the new one.
- **The workstations are not on the Nix configuration yet.** Mani and Oreb
  run CachyOS; their harness settings come from pentaxis93-dotfiles through
  chezmoi, and nix-config defers the workstation hosts to December. Their
  part of this change therefore goes through the dotfiles, as the operator
  decided on 2026-10-31.
- **ADR 0007 stands until superseded.** This change opens its home issue under
  the current convention; its epic becomes the first bead once the store
  exists.

## Approaches

Three were considered for where Dolt's history meets Radicle. In each, Beads
itself is used as documented and the store is public.

1. **Radicle carries everything, on every machine.** Each machine's Dolt
   remote is a local bare mirror, and a sync step on every machine pushes and
   fetches `refs/dolt/data` through `rad`. Radicle is the only transport, but
   every machine runs a two-hop sync that wraps upstream's push and pull.
2. **A `git+ssh` hub on Babbie, upstream as documented.** Every machine syncs
   to a bare repository on Babbie exactly as the Beads documentation
   describes, with no delta. The public sees the JSONL export committed here.
   The live database lives on a host rather than in the forge.
3. **Approach 2, with Babbie mirroring the hub's Dolt ref into this
   repository on Radicle.** Machines stay upstream-plain; one bridge, in one
   place, publishes the full Dolt history to the forge beside the JSONL
   export, and anyone can bootstrap the database from the public repository.

The operator chose approach 3, because the planning history is part of the
code base and the collaboration record, and this approach puts it there with
the smallest departure from upstream.

Earlier in the same brainstorm the operator decided the questions that frame
these approaches: to adopt Beads now rather than wait for the Gas City pilot;
to keep the store public rather than private; to keep one ecosystem store
rather than one per member; and to follow Beads' documented granularity rather
than mirror issues one to one.

## Design

### The store

One Beads store for the ecosystem, in this repository: `.beads/` holds the
tracked configuration and metadata and the ignored Dolt database. Its issue
prefix is `wf`.

On each machine the live store sits in a **dedicated checkout** of this
repository, at a fixed path the machine's configuration names, kept on
`main` and used for nothing else. Sessions work in worktrees elsewhere, so no
branch switch, worktree or clean of a working checkout can touch the
database, and the tracked `.beads` files the store reads are always
`main`'s. Until this change's patch merges, that checkout is on the
`planning-beads` branch. `BEADS_DIR` is set machine-wide to that checkout's
`.beads`, which is Beads' documented answer for one agent working across
several repositories, and it is why no member needs anything.

The tracked files say embedded. Babbie selects server mode through
`BEADS_DOLT_SERVER_MODE` in its environment, and every machine-specific
setting goes in the untracked `config.local.yaml` beside the tracked one.
Each machine is one replica with its own `node_id` in the per-user Beads
configuration, as `bd reclaim` requires; sessions on Babbie share its server
and so its replica.

When Gas City later registers members as rigs, it scopes them inside this
same store by ID prefix. The store is adopted as the city's as it stands;
whether beads already filed under `wf` for a member are re-prefixed into the
member's rig scope is a question for the pilot, not a conversion this change
prepares for.

### Granularity and the loop

Beads' documented practice, which this design follows without variation:

- One epic per change, carrying the change's slug as a bare label, exactly
  as its Radicle issues carry it, so that one search term finds the change
  in both: `bd list --label <slug> -t epic` resolves a slug to its epic. Its
  description is the change's brief: the problem or request, the home, the
  parts and their order, the completion condition, and the spec's path once
  it exists. The epic names the home issue when one exists.
- One bead per unit of work beneath the epic. Children are parallel by
  default; only an explicit `blocks` dependency makes a sequence. Dotted child
  IDs go three levels deep, which covers change, part and task. A part worked
  in another member is a child bead labelled `member:<repository>`, the
  dimension-and-value form Beads recommends for labels.
- An approved plan is decomposed into task beads under the epic before
  execution starts, and execution runs from the beads: ready, claim, work,
  close, repeat. Sessions are disposable; the work survives them. When
  implementation shows the plan was wrong, the session changes the graph,
  adding, re-parenting or closing beads with a reason, rather than diverging
  from it or decomposing again from scratch.
- Work noticed along the way is filed at once with a `discovered-from`
  dependency on the bead being worked.
- Priorities use Beads' scale, 0 to 4. Types use Beads' set: epic, feature,
  task, bug, chore.
- A claim is `bd update <id> --claim`, which sets the actor and
  `in_progress` atomically and takes a lease. The actor is the session's
  identity, set per harness through `BEADS_ACTOR`; the builder chooses the
  naming. A claim is atomic within one replica; across machines it travels
  with the next sync, which is why a session syncs before and after claiming.
- A dead session's claims are recovered the way Beads recovers them: the
  lease expires, and `bd reclaim`, run on a timer on each replica, returns
  the bead to ready and records the recovery. The lease TTL is set longer
  than a task takes and the reclaim grace at twice the TTL, as the command's
  documentation directs; the builder sets the numbers.
- Closing a change's last bead closes its epic, and whoever closes the epic
  closes the home issue when one exists, as ADR 0003 already requires of the
  last part.

Formulas, molecules, wisps, gates and mail are not used.

### Sync and publication

- **The hub.** Babbie holds a bare git repository that is every machine's
  Dolt remote, reached over `git+ssh`. Babbie's own store is a client of the
  hub like the others; nothing syncs by itself. Every machine syncs with
  `bd sync`, Beads' one command that pulls, checks for conflicts positively,
  recomputes blocked flags and pushes with bounded retries when another
  replica wins the race, and whose exit codes a timer can branch on. What
  `bd sync` cannot settle it halts on, and a person resolves it with
  `bd conflicts`; the pull beneath it settles the classes it can, including
  last write wins on an issue's cells. A new machine or a fresh clone runs
  `bd bootstrap`. This is upstream's documented setup, verified end to end
  on 2026-10-31 between this host and Mani, including bootstrap from a fresh
  clone.
- **The mirror.** On a schedule, from the store's dedicated checkout, Babbie
  runs `bd sync` and `bd reclaim`, pushes the hub's `refs/dolt/data` into
  this repository on Radicle under the operator's node, and, when the store
  has changed, writes the JSONL export, commits it and pushes `main`
  fast-forward only, leaving the commit for the next tick when `main` has
  moved beneath it. Only that ref travels: bootstrap from a remote carrying
  `refs/dolt/data` alone was verified on 2026-10-31. Patches on change
  branches carry no export churn: the automatic export on commit stays off,
  and the scheduled step is the only writer of the export.
- **Reading and rebuilding in public.** A reader opens the JSONL in the
  explorer or imports it. Anyone with `bd` fetches `refs/dolt/data` from the
  Radicle repository into a local bare repository and bootstraps the database
  from it; `CONTRIBUTING.md` gives the commands.
- **Writing from outside.** Contributors do not push to the hub. They propose
  work through issues and patches, which is Beads' own contributor model and
  the role this design gives issues.

### Sessions

- Every session in every member starts primed: a session-start hook runs
  `bd prime`, which prints the workflow and the current state in one or two
  thousand tokens and runs again after compaction. The hook is installed
  machine-wide for each harness in use, so that no member repository carries
  it. Workers launched by the Method's worker skills inherit the machine's
  environment and so the same store.
- A session reads its work with `bd ready`, claims what it takes, files what
  it finds, and closes what it finishes. It runs `bd sync` before it claims,
  after it claims, after it decomposes a plan, after it closes, and at its
  end, so that a session cut off without its end never holds more than one
  step's state another machine cannot see. Prime's output is bounded by
  design, and its memories section is capped by configuration; the design
  adds no memories of its own.

### The Method's answers

WeForge Method's Superpowers integration gains the answers that make the loop
happen at the moments it applies, as a sub-issue of this change in
weforge-method:

- At the brainstorm's end, the brief is written to the change's epic, with the
  slug as label, in place of or beside the home issue.
- After the plan is approved, the plan's tasks become beads under the epic,
  with their dependencies, before execution starts; this is the decompose
  stage that Gas City's Superpowers pack runs between plan review and
  implementation.
- During execution, the implementer claims the bead it works and closes it
  when the task is done; discovered work is filed with `discovered-from`.
- At every session's end, the store is pushed.

The exact wording, placement among the integration's files, the contract
entries and the qualification scenarios are the Method's own.

### Public documents and the record

- **A new ADR**, "WeForge's work is planned in its beads", in Nygard's form,
  superseding ADR 0007 whole: the repository's precedent is that a record is
  superseded entire (ADR 0001) or amended in place, and a record half
  superseded would fit neither its checks nor its readers. The new record
  states what it changes, and restates what it keeps from ADR 0007: that the
  brief is the change's handover artifact, now on the epic; that ADR 0005's
  session rule stands; and that how a contributor orders their own work is
  their own affair. It records: that WeForge's work is planned in its beads
  and that issues are the public contribution surface, optional for
  WeForge's own planning; that the store is one, public, and homed here; that
  its history is published on Radicle through Babbie's hub and mirror; and
  that a public record names a change by its slug, never by a bead ID. ADR
  0007's status becomes superseded with a link forward; the README indexes
  the new record and updates ADR 0007's row. Whether the decision is one
  record or two is the builder's.
- **`CONTRIBUTING.md`**: "How WeForge is planned" says beads; "Filing an issue
  here" says what an issue is for now and that a change's brief lives on its
  epic; a new section tells a reader how to read the store and rebuild it;
  "Home issues and sub-issues" says a part in another member is a child bead
  and that a sub-issue is opened when the part wants public discussion or a
  repository's own loop.
- **`AGENTS.md`**: the brainstorm records the brief on the epic; the rest of
  "Sessions started here" is unchanged.

### Machines

Three machines, three routes to the same setup: the pinned `bd` and `dolt`,
`BEADS_DIR` pointing at the checkout's `.beads`, and the session-start hooks
for Claude Code and Codex.

- **The current Babbie, by hand**, so that the store exists now. The store's
  dedicated checkout, the Dolt server and the bare hub live inside the
  container, under the bind-mounted home, where sessions reach them by path
  and the workstations over `git+ssh` to the host. The mirror is a host
  timer that executes the scheduled step inside the container, where the
  Radicle key is. The session hook goes in the managed
  settings directory beside the plugin entry already there, because Orca
  rewrites the user-level settings; the task verifies the hook survives a
  restart. None of this is declared anywhere: the machine is powered down
  whole at the cutover, and the plan's evidence records what was done.
- **The new Babbie, declared in pentaxis93-nix-config** as a sub-issue of
  this change: the packages overridden to the pinned versions, `BEADS_DIR`,
  the hooks through the existing Claude Code settings option, the
  `dolt sql-server`, the bare hub reachable over ssh by the operator's
  machines, and the scheduled step as a systemd timer. The cutover's plan
  adopts it, and the new Babbie takes the store over without re-creating it:
  its hub is the old hub's bare repository carried across or re-pushed, and
  its store is bootstrapped from that hub or from Radicle. Bead IDs are
  hashes, so nothing renumbers; the cutover verifies that the new Babbie
  sees every bead the old one had.
- **Mani and Oreb, through pentaxis93-dotfiles** as a sub-issue of this
  change: `bd` and `dolt` at the pinned versions, `BEADS_DIR`, and the hooks
  added where chezmoi already manages each harness's settings. When the
  workstations join the Nix configuration, it takes this over.

### Population

Once the store exists, every change in flight gets its epic and its known
parts and dependencies, from the issues, specs and plans in the members: the
changes the landmark-slugs pass labelled, and any opened since. The plan
carries the list for the operator's approval, as the landmark-slugs plan
carried its table. Finished work is not entered.

### Parts and order

1. weforge-commons, the home, on the `planning-beads` branch: the store's
   tracked files, the ADR, ADR 0007's note, the README index,
   `CONTRIBUTING.md`, `AGENTS.md`, this spec and its plan.
2. The current Babbie: `bd` and `dolt` at the pinned versions, the store's
   checkout, the server, the hub, the scheduled step, the hooks; the first
   sync and the first mirror into this repository. The first epic is this
   change's own, its brief copied from the home issue, so that the first
   change in the store shows the convention; the home issue stays as the
   public record and names the slug.
3. weforge-method, a sub-issue: the integration's answers.
4. pentaxis93-dotfiles, a sub-issue: Mani and Oreb.
5. pentaxis93-nix-config, a sub-issue: the declaration for the new Babbie.
6. Population of the store from the approved list, from the home.
7. Evidence recorded here, and the home's patch merged to `main`.

One session works every part from the home. The change is complete when the
ADR and `CONTRIBUTING.md` are on `main` here, the Method's answers are on its
`main`, the dotfiles and nix-config changes are on their `main`, every
machine in use syncs to the hub, this repository on Radicle carries
`refs/dolt/data` and the JSONL export, and every change in flight is an epic
in the store.

## Left to the builder

- The wording of the ADR, `CONTRIBUTING.md`, `AGENTS.md` and the Method's
  answers, within what this document fixes.
- The actor naming for sessions and workers, the lease TTL and the reclaim
  grace.
- The scheduled step's cadence and the identity it commits the export under,
  the path of the store's checkout on each machine, and the hub's path and
  ssh address on each Babbie.
- How nix-config overrides the packages to the pinned versions, and how the
  dotfiles install them on CachyOS.
- The population list, carried in the plan.
- The Method's contract entries and qualification scenarios for the new
  answers.

## Evidence from the spike

On 2026-10-31, in a throwaway repository on this host, with `bd` 1.3.2 and
`dolt` 2.6.2 from the projects' release pages:

- `bd init`, an epic with two children, `bd ready`, `bd dep add`, claim and
  close behaved as documented.
- `git push rad refs/dolt/data:refs/dolt/data` to a private Radicle repository
  succeeded; `rad inspect --refs` showed the ref in the node's namespace, and
  the `refs/rad/sigrefs` blob listed it.
- `bd dolt remote add origin rad://<rid>` was accepted and `bd dolt push`
  failed with "unknown url scheme: 'rad'"; no git process ran under
  `GIT_TRACE=1`.
- `bd dolt push` to a bare repository on disk and to `git+ssh://mani/...`
  succeeded once the bare repository had an initial branch, writing
  `refs/dolt/data` and `refs/heads/__dolt_remote_info__`; `bd dolt pull`
  returned; `bd bootstrap` in a fresh clone of the bare repository restored
  the three issues.
- `bd init --no-db` is rejected and `config.yaml`'s `no-db` comment is stale.
- In a second run the same day: `.beads/metadata.json`, which Beads tracks,
  carries `dolt_mode`; `__dolt_remote_info__` holds one file,
  `DOLT_REMOTE.md`; and `bd bootstrap` in a fresh clone of a bare repository
  carrying `refs/dolt/data` and no info branch restored the store.

The private repository and the scratch directories were removed.

## Upstream read

- Steve Yegge, "Introducing Beads: A coding agent memory system", 13 October
  2025, read in full including Appendix A, from the Internet Archive's copy
  of 9 October 2026.
- Steve Yegge, "Gas Town: from Clown Show to v1.0" (3 April 2026) and
  "Welcome to Gas City" (24 April 2026), read in full.
- Beads documentation at beads.gascity.com, release 1.3.2: quick start,
  issues, molecules, agent coordination, multi-repo routing and migration,
  sync concepts and setup, Dolt backend, git integration, Claude Code
  integration, `bd prime`, FAQ; read in full.
- Gas City: README, "How Gas City Works", "Coming from Gas Town", Tutorial 01;
  gascity-packs README and the `superpowers` pack's README and provenance
  file, which vendors obra/superpowers at commit `6fd4507`, 245 commits
  behind the 7.0.1 release this environment runs; read in full.

## Library

Read in full unless stated:

- Trevoir Williams, *Agentic AI for DevOps Engineers*,
  `agenticaifordevopsengineers.epub`, sha256 `eb34fc17…`,
  `EPUB/Chapter_6.xhtml#h1_142` "Memory in DevOps agents" and `#h2_144`
  "Production safeguards for durable memory". Durable memory holds concise,
  reusable facts with provenance, validation, scope, retention, deletion,
  deduplication and concurrent-write controls; it excludes secrets,
  temporary reasoning chains and unverified model output. Applied: the store
  holds work and its graph; the operator's thinking and session output stay
  out.
- Adam Bellemare, *Building Event-Driven Microservices*, 2nd edition,
  `buildingevent-drivenmicroservices2ndedition.epub`, sha256 `278be29e…`,
  `OEBPS/ch10.html` "Implementing Orchestration via a Durable Execution
  Engine" through "Further Considerations of Durable Execution". Work state
  kept in a durable store outside the worker lets the worker resume from its
  last known good state; the costs are a new dependency with lock-in, a
  learning curve, engine-specific abstractions and versioning. Applied: the
  store is that durable state for disposable sessions, and the named costs
  are the cost of Dolt and Beads, equal across the approaches.
- Andrew Harmel-Law, *Facilitating Software Architecture*,
  `facilitatingsoftwarearchitecture.epub`, sha256 `17614a48…`,
  `OEBPS/ch06.html#ch06_adrs_in_work_ticketing_systems` "ADRs in
  Work-Ticketing Systems". Typed fields, status, targeted alerting and
  queries are what a ticketing system adds over documents; start simple and
  swap later. Applied: the beads are the typed, queryable layer; the ADRs
  stay as files here.
- Gregor Hohpe, *The Software Architect Elevator*,
  `softwarearchitectelevator.epub`, sha256 `5033c5d7…`,
  `OEBPS/ch25.html#idm46778097279336` "Single Source of Truth". One shared
  version that everyone edits ends the "my version versus your version"
  friction. Applied: one store, and status text that points at it instead of
  restating it.
- *The Cloud DevOps Engineer's Guide*, `clouddevopsengineersguide.epub`,
  sha256 `1866f693…`, `EPUB/Chapter_1.xhtml#h3_28` "Kanban: Visualizing the
  flow of work", definition only. Limits on work in progress prevent
  bottlenecks and keep flow continuous. Applied: a bounded number of claimed
  epics is such a limit; the library has nothing deeper on ready-work
  selection or dependency-driven queues, searched under work in progress,
  kanban, backlog, ready queue, issue tracker, dependency graph and critical
  path.
