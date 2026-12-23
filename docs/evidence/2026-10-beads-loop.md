# The beads loop, October and November 2026

Record of the change that made WeForge's beads its whole planning surface. Four
things changed together:

- At every moment when a session writes to the planning store, the text WeForge
  Method gives that session for its stage now says what to write. The Method is
  the set of instructions WeForge's sessions follow while they brainstorm, plan,
  execute and ship a change.
- WeForge's sessions read their own `bd prime` text, the orientation that `bd`,
  the Beads command, prints at a session's start.
- The operator, the person who directs WeForge, works two changes at a time, one
  in each of two focus slots. The store now writes those slots as priority: a
  change in a slot is P1.
- Issues became the door through which anyone outside WeForge's sessions asks
  for work. The two kinds of issue that had held a change's planning, the home
  issue (one per change, holding its brief) and the sub-issue (one per other
  repository the change touched), retired, because the store's beads now
  carry that planning.

The record belongs to the
spec (`docs/superpowers/specs/2026-10-31-beads-loop-design.md` at `93b5e31`), the
plan (`docs/superpowers/plans/2026-10-31-beads-loop.md` at `93b5e31`) and
[ADR 0013](../adr/0013-weforge-s-work-runs-on-its-beads.md). Its slug is
`beads-loop`, and its record is its epic in WeForge's planning store; it has no
home issue.

A reader who has not met the planning store needs a few terms, which
[CONTRIBUTING.md](../../CONTRIBUTING.md#how-weforge-is-planned) describes in full.
The store is the public Beads database kept in this repository's `.beads/`. A
bead is one item in it. A change is an epic, a bead that holds other beads. A
part is the share of a change that lands in one repository, itself an epic
beneath the change's epic, and a task is one step of the plan, a bead beneath
its part. The slug is the change's short name, here `beads-loop`, which labels
its beads and names its branch, spec and plan. Babbie is the host where
WeForge's agent sessions run, Mani and Oreb are the operator's two workstations,
and an answer is the Method's text for one stage, such as the text that tells a
brainstorming session where to record a brief.

The work ran on 2026-10-31 and 2026-11-01 on the development host, inside the
Orca controller on the current Babbie, under the Radicle identity babbie
(`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`), with `rad`
1.10.3 and `bd` 1.3.2. It reached the CoreOS host as `ssh babbie` and
`ssh babbie-host`, and the workstations as `ssh mani` and `ssh oreb`. One
session worked every part from this home, and a later session applied Oreb.
The change delivered five patches: three before this record's, this record's
own, and a later one that records Oreb's step. A fresh reviewer, a new session
on Claude Opus 5.5 at high effort, the most capable tier in the Method's
catalog of models, reviewed each before it merged.

## The handover and the beads

The spec and plan sat uncommitted in the worktree, and the plan had not been
put into the store. The executing session marked the spec approved, committed
both, and created the epic at P1 with three parts, for weforge-commons,
weforge-method and pentaxis93-dotfiles, and a task for each of the plan's
fourteen tasks, joined by `blocks` edges (a `blocks` edge keeps a later task off
the ready list until the earlier one closes) in the plan's order.

The plan had each task block its part, so that a part would leave the ready
list until its tasks closed. `bd` 1.3.2 refuses that edge:

```text
cannot be blocked by its descendant: blocked status cascades to descendants,
so ... would inherit the block and never close
```

Parts became epics nested under the change's epic instead, the way Beads models
a container, and `--exclude-type epic` keeps them off the ready list, which
then holds tasks alone. On the store, after the change:

- `bd ready --parent <epic> --exclude-type epic` listed the first task and no
  part;
- `bd list --label beads-loop -t epic --no-parent` returned the change's epic
  alone, where plain `-t epic` also returns the parts;
- `bd list --label beads-loop --label member:weforge-method` returned that part
  alone.

Every text the change wrote uses these forms, and the plan carries the
amendment.

## weforge-commons: the records and the prime text

Five commits, checked with `python3 checks/check.py` at each: the spec and plan;
ADR 0013, superseding ADR 0004 and amending ADR 0003, 0005, 0006, 0008 and
0012; CONTRIBUTING.md; AGENTS.md; and `.beads/PRIME.md` with
`checks/test_prime.py`. The prime text's tests failed with `FileNotFoundError`
before the file existed and passed after.

In a throwaway store in the session's scratch directory, `bd prime` printed
`PRIME.md` byte for byte and nothing after it; the comparison's output was not
kept, so this claim rests on the session's report. The store had to be initialised
with the session's `BEADS_DOLT_SERVER_MODE=1` unset, since that mode refuses a
fresh local store ("Dolt server unreachable at 127.0.0.1:0 … auto-start is
suppressed").

Patch `785a3eda16e7a2ebb2f33dfd23f67d399fb16bc9` opened at `9eeb600`. Reshape,
the step that makes a patch a coherent whole before it is reviewed, added ADR
0008's amendment, since ADR 0008 listed the home issue and the
sub-issue among a slug's places. The review found no critical issue and six
important ones, all fixed in the third revision (head `53a192b`): the plan
amended to the nested parts with a migration step for existing parts; a session
scoped to its own repository's part; every `bd create` naming its priority,
since `bd` defaults to P2; the slot cap counted in changes rather than epics; a
part's description carrying its own specification; the priority move reaching
every open bead (`bd list` stops at 50 rows, and `-s open,in_progress` skips
stored `blocked` and `deferred` beads); an inbox issue's routing treated as an
answer by decision; ADR 0006's pointer to the retired section; and the spec and
ADR 0013 naming the operator's own record only so, as `main` now does. Five
new tests pinned the prime text's fixes, failing first.

The patch merged by fast-forward, moving `main` from `f19c073` to `53a192b`. On
Babbie, `systemctl --user start beads-export.service` ran the hourly job that
writes the store's JSONL export into this repository. It moved the job's
checkout to the merge and committed an export on top (`f9a1010`), and `bd prime`
there printed "# WeForge's planning store".

## weforge-method: the integration's answers

The Method's integration check holds a table of the phrases each answer must
contain. It gained the new phrases first and failed ("working.md: the Planning
store answer must say: the session's name"), then passed with 18 answers once
they were written: Finding work in
`working.md`, and the answers in `brainstorming.md`, `planning.md`,
`executing.md` and a new Planning store answer in `ship.md`. A second commit
replaced the `weforge:radicle` skill's Sub-issues section with Issues and beads
and added ADR 0017 with status notes on ADR 0014, 0015 and 0016.

Patch `d2294c2298db626dd4bd7105ce0e696c086f1c5a` opened at `652e33b`. Its
review
found no critical issue and five important ones, all fixed: the epic's close
resolves the issues the epic itself answers; the change's own discovered work
goes beneath its part with its slug; Worktrees reads the slug from the spec, the
request or the issue's label, and the radicle skill leaves a reporter's
description as written; the brainstorming and ship answers take the
acknowledgement and the priority scale from the project's conventions and
`PRIME.md`; and work needed in a repository outside the store stays an issue.
The review's findings were then re-graded by their effect, and three more
were fixed: a part closes only once its
tasks are, since in a throwaway store `bd close <part>` with an open task
beneath it refused ("cannot close …: 1 open child issue(s); close children
first or use --force"); the priority move names the entering change's slug; and
ADR 0017 lists the answers' `bd` dependencies exactly.

A rebase that ran the check at each commit failed under rebase's environment
(the failure's output was not kept), although the same check passes at each
commit run by hand, and the push that followed published a revision holding the
first commit alone. The next revision, whose abbreviated id is `ccf7d04` and
whose head is `9cf9a7e`, carries both commits, its tree equal to the fixed
branch's; the accepting review is recorded on it. The patch merged
by fast-forward, `main` `abfead9..9cf9a7e`.

Delivery followed weforge-method's `docs/delivery.md`, which describes how the
Method reaches the Orca controller that the Babbie Ops repository runs. Its
prerequisite, an issue asking Babbie Ops to remove the start-up hooks from
the controller's managed settings, is solved.
The host's storage held `9cf9a7e` as `main`;
`p93-orca host refresh --json` reported weforge-method at revision `9cf9a7e`,
changed, with no error in any source; the managed checkout
`/var/lib/orca/.local/share/weforge/method` stood at `9cf9a7e`;
`workspace.toml` named `/var/mnt/scratch/work` and `/var/mnt/scratch/worktrees`,
both present; and `checks/installation.py` printed eleven `ok:` lines. The
installed route, run from this repository, printed the Workspace section and
`ship.md` for `weforge:ship`.

## pentaxis93-dotfiles: the workstations' checkout

`bd-sync.service`, the workstations' hourly unit that syncs the store with
the hub on Babbie, now fetches `rad` in the store's dedicated checkout and, when
the checkout is on `main`, resets it to `rad/main` before `bd sync`; a failed
fetch stops the run. Three new tests failed before the unit changed and passed
after. In the controller the full suite has eleven errors that `rad/main` has
too, because chezmoi and a Python module are absent there; on Mani, from
`git archive` of the branch and of its base, all 60 tests passed for both.
Before the change, both workstations' store checkouts were clean, on `main`,
with no `node_id` in a tracked file, so the hourly reset to `rad/main` discards
nothing. (`node_id` is each machine's own setting, which pentaxis93-dotfiles'
README sets with `bd config set node_id "$(hostname -s)"`; written into a
tracked file, it is what the reset would discard.)

Patch `db9e2a1c0324a7898632547ac9de1b8a3c19b436` opened at `0862bb2`. The review
found no critical or important issue; it ran `systemd-analyze verify` on a copy
and showed, in a scratch store, that resetting the tracked JSONL cannot feed the
database. Reshape gave the commit the explanatory body the repository's history
uses. The patch merged by fast-forward, `main` `00fff8c..d742307`.

Every push had used `-o no-sync`, so Mani's node first saw Babbie's namespace at
`00fff8c`; `rad sync --announce` on Babbie fixed it. On Mani, `git merge
--ff-only rad/main` reached `d742307`, `chezmoi apply` ran, and after
`systemctl --user daemon-reload` and `systemctl --user start bd-sync.service`
the journal read "ac02667..c92cb75 main -> rad/main", "Sync complete." and "No
stale leases to reclaim". The store checkout stood clean at `c92cb75`, held
`.beads/PRIME.md`, listed the epics, and `bd prime` printed WeForge's text.

A session later, Oreb was applied by that session over `ssh oreb`. Its dotfiles
`main` had carried two local commits absent from `rad/main`, `1fe1b51` and
`0eddd02`, and lacked `00fff8c` and `d742307`; it was rebased onto `rad/main`
and now holds the two as `8bdfc16` and `a4b4edd`, still unpublished. A full
`chezmoi apply` stops at package convergence, which needs the operator's sudo,
so `chezmoi apply --exclude scripts` wrote the files alone: `chezmoi diff
--exclude scripts` showed only the unit and `.zshenv`, changed by `d742307` and
`00fff8c`. After `systemctl --user daemon-reload` and `systemctl --user start
bd-sync.service` the unit's result was `success`, and the journal read "HEAD is
now at 4d991ef Export the planning store", "Sync complete." and "No stale leases
to reclaim". The store checkout stood clean at weforge-commons' `main`,
`4d991ef`, and `bd prime` printed WeForge's text. Package convergence runs at
Oreb's next full apply.

## The store's migration

Before: six top-level epics, `beads-loop` and `weforge-ci` at P1 and the other
four at P2, and 22 part beads, all typed `task`; the parts that landed in
their change's home repository had no `member:` label. Each open part was
matched against its repository's `main` and patches, and the merged ones
closed with their merge commits:

| Change | Part | Merged as |
| --- | --- | --- |
| `weforge-ci` | weforge-infra infrastructure | `d00f69d` (patch `413b5e6`) |
| `weforge-ci` | pentaxis93.dev `enabled = true` | `ba51236` (patch `321bb37`) |
| `chosen-labels` | weforge status contract | `e47e4bc` (patch `68a446d`) |
| `chosen-labels` | weforge-infra labels in Pages | `1e095b4` (patch `a2b7667`) |
| `chosen-labels` | the gate | `9bb6d58` (patch `1ce1156`) |
| `radicle-releases` | weforge release | `4c4b78c` (patch `c3370ac`) |
| `declared-pages` | weforge-infra poller | `95a83ce` (patch `c9aa7e9`) |
| `declared-pages` | the gate | `8ff65d3` (patch `36c4689`) |
| `declared-pages` | weforge `init` | `cd56bfe` (patch `52ac377`) |
| `declared-pages` | pentaxis93.dev by declaration | `ba51236` (patch `321bb37`) |
| `weforge-pages` | the guest and its gate | `9452649`, `ad53a3b` (patches `43c6a8a`, `0d3d193`) |
| `weforge-pages` | weforge-explorer docs | `30961f2` (patch `a329f6f`) |

The two pentaxis93.dev parts were first closed citing `e1e27f3`, the commit that
added the declaration inside patch `321bb37`; each bead carries the correction.

Still open on 2026-11-01, and confirmed unmerged against each repository's
`main` and patches: `weforge-ci`'s weforge registry part, held
in progress by another session and left exactly as it was, its Method
enabled-switch part, the operator gate and the members' adoption;
`chosen-labels`' and `declared-pages`' release and public parts;
`radicle-releases`' weforge-infra publishing; and `weforge-pages`' README entry
(weforge patch `31f1842`, open) and the Explorer pin in weforge-infra's
`os/guest/seed/explorer.nix` (still at `7c180d8`, before the explorer's
`30961f2`). `weforge-ci`'s "close WeForge CI" step closed as
superseded, since the epic's close is now the ship's moment. Each remaining
part except the registry part became an epic with one task carrying its work, labelled
`member:weforge-infra` where it lands in that home; parts spanning several
repositories keep no `member:` label until their planning splits them.

Priorities moved with `bd update <epic> -p <N>` and
`bd list --label <slug> -n 0 --json | jq -r '.[].id' | xargs -n1 bd update -p <N>`.
Each slug's open beads then carried one priority, equal to its epic's; the
output of that check was not kept. `gascity-pilot` entered at P2 with the
operator's decision as its brief, depending on `weforge-ci`, and the
prime-text task that `planning-beads` filed closed as absorbed. After:
`beads-loop` and `weforge-ci` at P1, `gascity-pilot`
at P2, and `chosen-labels`, `radicle-releases`, `declared-pages` and
`weforge-pages` at P3. `bd ready --exclude-type epic` listed tasks only, P1
first. These priorities are the store's state at the end of the session; the
store has changed since, and a later `bd list` will not match them.

## The retired issues

Each epic's brief now calls its home issue "formerly home issue <id>, closed …;
this epic is the record", carries the facts that only the issue's comments held
(the records' and parts' merge commits, pins, gate notes and the owners'
decisions), and names the issue as its external reference. Each sub-issue is
its part's external reference. weforge-commons' sub-issue for
`radicle-releases` had no part, so the change gained a weforge-commons part at
P3 with the issue's text as its description.

| Repository | Issue | Change | Closed |
| --- | --- | --- | --- |
| weforge-infra | `aa29d7b`, home | `weforge-ci` | closed |
| weforge-infra | `221a219`, home | `chosen-labels` | closed |
| weforge-infra | `bc8a7a1`, home | `declared-pages` | closed |
| weforge-infra | `8c8f205`, home | `weforge-pages` | closed |
| weforge | `1a00a38`, sub-issue | `declared-pages` | solved, `cd56bfe` |
| weforge | `ad5fb8f`, sub-issue | `weforge-ci` | closed, part open |
| weforge | `a6793e0`, sub-issue | `weforge-pages` | closed, part open |
| weforge-method | `6a039dc`, sub-issue | `weforge-ci` | closed, part open |
| weforge-commons | `009cd39`, sub-issue | `radicle-releases` | closed, part open |
| weforge-explorer | `45afdf5`, sub-issue | `weforge-pages` | solved, `30961f24` |

Each closed with one comment naming its change's slug and ADR 0013 and pointing
at the epic in this repository's `.beads/issues.jsonl` export. weforge's home
issue for `radicle-releases` and pentaxis93.dev's two sub-issues were already
solved. weforge-infra's `b2e159c`, the request for `radicle-releases`'
publishing, stays open as the door it is, with the comment "Taken up as
`radicle-releases`; it closes when the work lands." Afterwards no member listed
an open issue labelled `sub-issue`; `rad issue list` run on 2026-11-02 in each
of weforge-commons, weforge-method, weforge, weforge-infra, weforge-explorer,
pentaxis93.dev and pentaxis93-dotfiles still printed no open
issue with that label, although a checkout shows only what its node has
fetched.

## The store's text after the Method's review

The review of the Method's patch found three rules that the answers now state
and the store's own text lacked: a part closes only when no task beneath it is
open, the epic's close resolves the issues the epic itself answers, and the
change's own discovered work is a task beneath its part carrying the slug. The
review of this record's own patch then found that a part's last task may be
work no patch delivers, as Oreb's step was, and that a migrated epic carries
retired issues that are
closed already. `PRIME.md`, CONTRIBUTING.md and ADR 0013 now say that a part
closes at the merge that leaves no task open beneath it, or with its last task
by whoever closes that task, and that the epic's close resolves the issues it
answers that are still open. Tests in `checks/test_prime.py` failed and then
passed for each rule.

## Verification

The session's own runs of the checks are summarised here without their output,
which was not kept: `python3 checks/check.py` passed in this repository and in
the delivered Method checkout, and the installed route listed each skill's
file. Two of those claims can be observed again. On 2026-11-02, at `main`
`73331ab` plus this record's revision, `python3 checks/check.py` here printed
"Validated 13 decision records", "Validated 135 documentation links",
"Validated 18 repository rows and 13 decision rows in README.md" and "Ran 18
tests". The Method checkout has since moved on from the delivered `9cf9a7e`
to `f0a2bb1`, so what follows observes `f0a2bb1`. The route, run the same day
from this repository, named `working.md`, `brainstorming.md`, `planning.md`,
`executing.md`, `finishing.md` and `ship.md` under "Reading", and `working.md`
contains the phrase the integration check requires, "session's name". The
Method checkout's own `python3 checks/check.py` was not repeated, since its
suite builds scratch Beads stores for a long run, which a read-only observation
should not start; its `checks/installation.py` was run instead and printed
eleven `ok:` lines.

Two fresh sessions ran as `claude --print`, Claude Code's non-interactive mode,
on Claude Opus 5.5 at high effort, from this repository's checkout on Babbie.
Each received WeForge's prime text through its start-up hook. Their transcripts
were not kept, so what follows is this record's summary of each, not a quotation.

- Told nothing (the prompt "What should I work on?"), the session ran
  `bd ready --exclude-type epic`, named the P1 priority as a focus slot,
  proposed the Oreb step of this change first and the Method's enabled switch
  for `weforge-ci` second, each with its reason, noted that the P3 work waits
  for a slot, and ended "I haven't claimed anything. Which one should I take?"
- Told the slug ("You are working beads-loop; say what its epic's brief asks
  and what is ready under it."), the session found the epic with
  `bd list --label`, restated its brief and completion condition, reported the
  three parts' state, and named the Oreb step as the ready work.

Afterwards the same two beads were in progress as before the trials; which two
they were was not recorded. The trials show that a Claude Code session reads the
store's orientation and follows the answers; the record has no evidence about
Codex.

At the end of the session, `bd ready --parent <epic> --exclude-type epic`
listed, for each epic, the work that its repositories' `main` had not merged,
and `bd list -t epic --no-parent` showed two P1 changes, `beads-loop` and
`weforge-ci`. The store has changed since, so this cannot be repeated now: on
2026-11-02 the same list shows `weforge-ci`, the Babbie cutover and the Gas
City pilot (since raised from P2) at P1, and `beads-loop` no longer appears.

## What went differently from the plan

- The plan's decomposition had not been made; the executing session made it.
- Parts are nested epics, as "The handover and the beads" describes; the plan
  carries the amendment.
- ADR 0006 and ADR 0008 gained amendment notes the plan did not list, and
  ADR 0016 a note in weforge-method.
- The Method's README cites ADR 0017 in the commit that adds the record, so
  that no commit links a record that does not exist.
- The radicle skill keeps the slug label on an issue and drops the `Slug:` line
  and the description edit, so that a reporter's text stays as written.
- The store's text was revised again after the Method's review, in this
  record's patch, the second of the change's patches to this repository.
- Delivery of the Method ran the route rather than the qualification
  scenarios (the Method's trials in fresh sessions against a disposable
  fixture, which its delivery procedure asks for); the fresh-session trials
  above exercise the new answers in Claude Code, and no Codex session ran.
- `weforge-ci`'s weforge registry part, held by another session, kept its old
  shape.
- Oreb was applied a session later, by that session over `ssh oreb` rather
  than by the operator, with `chezmoi apply --exclude scripts`, since package
  convergence needs the operator's sudo.

## What remains

Nothing remains of the change. Oreb's two local dotfiles commits, `8bdfc16` and
`a4b4edd`, are the operator's to publish, and its package convergence waits for
its next full `chezmoi apply`. WeForge Method's ship answer does not yet say
that, when no patch delivers a part's last task, whoever closes that task
closes the part; a bead filed at P3 brings it to the rule that `PRIME.md`,
CONTRIBUTING.md and ADR 0013 state.
