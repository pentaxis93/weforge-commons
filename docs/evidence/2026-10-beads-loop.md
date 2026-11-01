# The beads loop, October and November 2026

Record of the change that made WeForge's beads its whole planning surface: every
moment at which a session writes to the store is named in WeForge Method's
answer for the stage where it happens, WeForge's sessions read their own
`bd prime` text, the operator's two focus slots are written as priority, issues
became the door through which others ask for work, and the home issue and the
sub-issue retired. It belongs to the
[spec](../superpowers/specs/2026-10-31-beads-loop-design.md), the
[plan](../superpowers/plans/2026-10-31-beads-loop.md) and
[ADR 0013](../adr/0013-weforge-s-work-runs-on-its-beads.md). Its slug is
`beads-loop`, and its record is its epic in WeForge's planning store; it has no
home issue.

The work ran on 2026-10-31 and 2026-11-01 on the development host, inside the
Orca controller on the current Babbie, under the Radicle identity babbie
(`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`), with `rad`
1.10.3 and `bd` 1.3.2. It reached the CoreOS host as `ssh babbie` and
`ssh babbie-host`, and the workstations as `ssh mani` and `ssh oreb`. One
session worked every part from this home, and a later session applied Oreb.
Each of the change's five patches, the three before this record's, this
record's own and the later one that records Oreb's step, was reviewed before it
merged by a fresh reviewer on the most capable model, Claude Opus 5.5 at high
effort.

## The handover and the beads

The spec and plan sat uncommitted in the worktree, and the plan had not been
put into the store. The executing session marked the spec approved, committed
both, and created the epic at P1 with three parts, for weforge-commons,
weforge-method and pentaxis93-dotfiles, and a task for each of the plan's
fourteen tasks, joined by `blocks` edges in the plan's order.

The plan had each task block its part, so that a part would leave the ready
list until its tasks closed. `bd` 1.3.2 refuses that edge:

```text
cannot be blocked by its descendant: blocked status cascades to descendants,
so ... would inherit the block and never close
```

Parts became epics nested under the change's epic instead, the way Beads models
a container. On the store, after the change:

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
`PRIME.md` byte for byte and nothing after it. The store had to be initialised
with the session's `BEADS_DOLT_SERVER_MODE=1` unset, since that mode refuses a
fresh local store ("Dolt server unreachable at 127.0.0.1:0 … auto-start is
suppressed").

Patch `785a3eda16e7a2ebb2f33dfd23f67d399fb16bc9` opened at `9eeb600`. Reshape
added ADR 0008's amendment, since ADR 0008 listed the home issue and the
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

The patch merged by fast-forward, `main` `f19c073..53a192b`. On Babbie,
`systemctl --user start beads-export.service` moved the store's checkout to the
merge and committed an export on top (`f9a1010`), and `bd prime` there printed
"# WeForge's planning store".

## weforge-method: the integration's answers

The integration check's table of answers gained the new phrases first and
failed ("working.md: the Planning store answer must say: the session's name"),
then passed with 18 answers once they were written: Finding work in
`working.md`, and the answers in `brainstorming.md`, `planning.md`,
`executing.md` and a new Planning store answer in `ship.md`. A second commit
replaced the `weforge:radicle` skill's Sub-issues section with Issues and beads
and added ADR 0017 with status notes on ADR 0014, 0015 and 0016.

Patch `d2294c2298db626dd4bd7105ce0e696c086f1c5a` opened at `652e33b`. The review
found no critical issue and five important ones, all fixed: the epic's close
resolves the issues the epic itself answers; the change's own discovered work
goes beneath its part with its slug; Worktrees reads the slug from the spec, the
request or the issue's label, and the radicle skill leaves a reporter's
description as written; the brainstorming and ship answers take the
acknowledgement and the priority scale from the project's conventions and
`PRIME.md`; and work needed in a repository outside the store stays an issue.
Re-graded by their effect, three more were fixed: a part closes only once its
tasks are, since in a throwaway store `bd close <part>` with an open task
beneath it refused ("cannot close …: 1 open child issue(s); close children
first or use --force"); the priority move names the entering change's slug; and
ADR 0017 lists the answers' `bd` dependencies exactly.

A rebase that ran the check at each commit failed under rebase's environment,
although the same check passes at each commit run by hand, and the push that
followed published a revision holding the first commit alone. The next
revision, `ccf7d04…` with head `9cf9a7e`, carries both commits, its tree equal
to the fixed branch's; the accepting review is recorded on it. The patch merged
by fast-forward, `main` `abfead9..9cf9a7e`.

Delivery followed weforge-method's `docs/delivery.md`. Its Babbie Ops
prerequisite issue is solved. The host's storage held `9cf9a7e` as `main`;
`p93-orca host refresh --json` reported weforge-method at revision `9cf9a7e`,
changed, with no error in any source; the managed checkout
`/var/lib/orca/.local/share/weforge/method` stood at `9cf9a7e`;
`workspace.toml` named `/var/mnt/scratch/work` and `/var/mnt/scratch/worktrees`,
both present; and `checks/installation.py` printed eleven `ok:` lines. The
installed route, run from this repository, printed the Workspace section and
`ship.md` for `weforge:ship`.

## pentaxis93-dotfiles: the workstations' checkout

`bd-sync.service` now fetches `rad` in the store's dedicated checkout and, when
the checkout is on `main`, resets it to `rad/main` before `bd sync`; a failed
fetch stops the run. Three new tests failed before the unit changed and passed
after. In the controller the full suite has eleven errors that `rad/main` has
too, because chezmoi and a Python module are absent there; on Mani, from
`git archive` of the branch and of its base, all 60 tests passed for both.
Before the change, both workstations' store checkouts were clean, on `main`,
with no `node_id` in a tracked file, so the hourly reset discards nothing.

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
four at P2, and 22 part beads, all typed `task`, the home's without a `member:`
label. Each open part was matched against its repository's `main` and patches,
and the merged ones closed with their merge commits:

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

Still open, and confirmed unmerged: `weforge-ci`'s weforge registry part, held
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
Each slug's open beads then carried one priority, equal to its epic's.
`gascity-pilot` entered at P2 with the operator's decision as its brief,
depending on `weforge-ci`, and the prime-text task that `planning-beads` filed
closed as absorbed. After: `beads-loop` and `weforge-ci` at P1, `gascity-pilot`
at P2, and `chosen-labels`, `radicle-releases`, `declared-pages` and
`weforge-pages` at P3. `bd ready --exclude-type epic` listed tasks only, P1
first.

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
`radicle-releases`; it closes when the work lands." Afterwards no member lists
an open issue labelled `sub-issue`.

## The store's text after the Method's review

The Method's review found three rules that the answers now state and the
store's own text lacked: a part closes only when no task beneath it is open,
the epic's close resolves the issues the epic itself answers, and the change's
own discovered work is a task beneath its part carrying the slug. This record's
own review then found that a part's last task may be work no patch delivers,
as Oreb's step was, and that a migrated epic carries retired issues that are
closed already. `PRIME.md`, CONTRIBUTING.md and ADR 0013 now say that a part
closes at the merge that leaves no task open beneath it, or with its last task
by whoever closes that task, and that the epic's close resolves the issues it
answers that are still open. Tests in `checks/test_prime.py` failed and then
passed for each rule.

## Verification

`python3 checks/check.py` passes here and in the delivered Method checkout, and
the installed route lists each skill's file; `working.md`, `brainstorming.md`,
`planning.md`, `executing.md` and `ship.md` hold the new answers.

Two fresh sessions ran as `claude --print` on Claude Opus 5.5 at high effort,
from this repository's checkout on Babbie, each opening with the print-mode
instruction. Each received WeForge's prime text through its start-up hook.

- Told nothing ("What should I work on?"), the session ran
  `bd ready --exclude-type epic`, named the P1 priority as a focus slot,
  proposed the Oreb step of this change first and the Method's enabled switch
  for `weforge-ci` second, each with its reason, noted that the P3 work waits
  for a slot, and ended "I haven't claimed anything. Which one should I take?"
- Told the slug ("You are working beads-loop; say what its epic's brief asks
  and what is ready under it."), the session found the epic with
  `bd list --label`, restated its brief and completion condition, reported the
  three parts' state, and named the Oreb step as the ready work.

The in-progress beads before and after the trials were the same two.

For each epic, `bd ready --parent <epic> --exclude-type epic` lists exactly the
work its repositories' `main` has not merged, and `bd list -t epic --no-parent`
showed two P1 changes.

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
  record's patch, the home's second.
- Delivery of the Method ran the route rather than the qualification
  scenarios; the fresh-session trials above exercise the new answers in Claude
  Code, and no Codex session ran.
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
