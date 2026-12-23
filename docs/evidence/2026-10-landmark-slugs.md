# A change's slug in every tool, October 2026

Record of the change that made a change's slug the one name that points at it
in Git, in Radicle and in any record, put the rule where sessions act, and gave
every change in flight its slug. It belongs to the
spec (`docs/superpowers/specs/2026-10-29-landmark-slugs-design.md` at `93b5e31`), the
plan (`docs/superpowers/plans/2026-10-29-landmark-slugs.md` at `93b5e31`) and
[ADR 0008](../adr/0008-a-change-s-slug-names-it-in-every-tool.md). Its home
issue is `5f16e315c05dc44bce8574422ebd2513e2837296` in weforge-commons, and its
slug is `landmark-slugs`.

The work ran on 2026-10-29 on the development host under the Radicle identity
babbie (`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`), with
`rad` 1.10.3. Every issue edit replaced a description only after confirming
that its stored body was the one expected, and the stored body after the edit
was compared with the one before. The session reached mani over ssh to confirm
each edit in a public repository and in weforge-infra; weforge-method is
private and not replicated to mani, so its objects were read back locally.

## The handover

The spec was marked approved and committed with the plan as `bc7c0e8` on
`landmark-slugs`. `python3 checks/check.py` passed with 7 decision records,
71 links, 18 repository rows and 7 decision rows.

The plan expected to open the home issue. An earlier session had already
opened it after the plan's survey, as `5f16e31`, with the label
`landmark-slugs`, the first body line `Slug: landmark-slugs`, the brief and
the completion condition. It was adopted rather than duplicated, and its body
gained the plan's path, the members the pass touches, the evidence's path and
each part's state.

## This repository's documents

`d13d7be` replaced the paragraph on a change's short name in
[CONTRIBUTING.md](../../CONTRIBUTING.md) with the paragraph on slugs, and gave
the sub-issue form its second line, `Slug: <slug>`. ADR 0007 keeps its own
statement of the short name, in its Decision and its Consequences, under the
amendment note the next commit adds.

`6e81180` added ADR 0008, annotated ADR 0007's Status and its paragraph on the
short name, indexed the record in the [README](../../README.md) and linked it
from `CONTRIBUTING.md`. Before the README row existed, the check failed with
"the Decisions table must list every record in docs/adr, newest first"; after
it, the check passed with 8 decision records, 77 links and 8 decision rows.
The link from `CONTRIBUTING.md` to ADR 0008 landed in this commit rather than
the previous one, so that the check passed at every commit.

Patch `fe0b4256242605f40177a6a9a8882b6d91ea35a1` opened with these commits,
to be merged last, and the home issue recorded it. The final review of the
branch found that the spec, the plan and ADR 0008 named a private repository
as the source of their library citations. The commits were rewritten without
it, and at the operator's choice that patch was deleted rather than revised,
since a patch keeps each revision's commits reachable. Patch
`4e138bb926e6a90e82592c071a89de9f2752e3e9` replaced it. The old commits and
blobs were pruned from the repository's storage on this host's node, mani and
oreb, where `git cat-file -e` no longer finds any of them. They remain on
seed.weforge.build, which this session could not reach, and on the public
seeds that had already fetched them, until those nodes prune.

## The Method's part

Sub-issue `6ca56be67f5cde023247bd599f3452a977f9e756` opened in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`) with the labels `sub-issue` and
`landmark-slugs` and the body lines `Part of weforge-commons
(rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue 5f16e315c05dc44bce8574422ebd2513e2837296.`
and `Slug: landmark-slugs`. `rad issue open` accepted the two `--labels`
options as given.

The integration's check was given the new answers' assertions first. It failed with
"working.md: the Worktrees answer must say: the change's slug", and passed
once the answers were written, with 12 answers. Removing "stem" from the
planning answer failed it with "planning.md: the Slug answer must say: stem".
The radicle skill, the roadmap and the Method's ADR 0015 followed.

Patch `7fa4b81e776827b59df1152045d5ab06988f47bd` was reviewed under ship on
the most capable tier, `claude-opus-5-5` at high effort. The review found the
plan delivered and four points to fix:

- the brainstorming answer gave only the slug's form and sent the session to
  weforge-commons for the rest;
- neither text placed the home issue's `Slug:` line first or showed how to add
  it to an existing issue without replacing its body;
- the Worktrees answer had nothing for a change without a slug;
- ADR 0015 did not say why an integration answer suits a slug when ADR 0014
  rejected one for routing.

It also made four minor points. Two were fixed with the rest: the README now
says the slug is chosen when the change is first named, and the radicle skill
says where `$SLUG` comes from. Two were left: the integration README still says
Superpowers decides "where specs and plans go" beside the sentence on the
slug, and the roadmap's sentence on the slug sits in the sub-issues bullet.

The check gained the phrases "no slug yet", "not its state", "first body line"
and "does not change" and failed on the first of them. The answers, the skill
and the ADR were then revised and folded into their commits. Revision
`2c5a495dd31d32365175432cdb736f449efadff8` received an accepting review.

The patch merged by fast-forward as
`e312fd00e505b524d1521a35b7bd2b3271a81a04`, and the sub-issue was solved.
Delivery's prerequisite had been met since 2026-10-10. Delivery confirmed
five things:

- the host's node storage held the merged commit as `main`;
- `p93-orca host refresh --json` reported `revision`
  `e312fd00e505b524d1521a35b7bd2b3271a81a04`, `changed: true`, no error and a
  passing installation;
- the managed checkout was at the merged commit;
- the workspace configuration's directories existed;
- `checks/installation.py` printed only `ok:` lines and exited 0.

The route served the new answers from the checkout, and Codex's copy equaled
it. The integration's qualification scenarios, which need disposable fixtures
in both harnesses, were not run.

## The retroactive pass

| Change | Repository | Slug | Done |
| --- | --- | --- | --- |
| This change | weforge-commons, part in weforge-method | `landmark-slugs` | Home issue `5f16e31` and sub-issue `6ca56be` carry the label and the body line; the branch, worktree, spec and plan already agreed |
| The craft's public home | gazette-works, part in weforge-infra | `gazette-craft` | gazette-works `5d3a721` labelled, first body line `Slug: gazette-craft`; weforge-infra sub-issue `fb8d7f9` labelled, `Slug:` line after its "Part of" line; mani shows both. The branch `craft-contract`, its worktree and its plan `2026-10-29-gazette-craft-contract.md` were being executed by another session, so at the operator's choice the rename was handed to that session for the end of its run, before its patch, by a message and by a comment on `5d3a721` that names the commands. Whether it was done was not confirmed when this evidence was written |
| The babbie guest | weforge-infra | `babbie-guest` | At the operator's choice the change keeps one branch. The design branch `babbie-guest` and its worktree were removed, since `babbie-cutover` held all of its commits; `babbie-cutover` was renamed `babbie-guest` and its worktree moved; `4cd0ddc` added the `Slug:` lines and named `babbie-guest` where the plan named its execution branch and worktree; `rad`'s `babbie-guest` moved from `1b56852` to `4cd0ddc` by fast-forward and `babbie-cutover` was deleted, leaving only `babbie-guest` in the node's storage and on mani; issue `a3401344` now cites "on branch babbie-guest". The gate's evidence file keeps the name `2026-10-babbie-cutover.md` |
| Releases the Radicle way | weforge, part in weforge-infra | `radicle-releases` | weforge `6f98ec7` and weforge-infra `b2e159c` labelled with the first body line; local branch `radicle-releases` at the patch head `9a12989`, tracking patch `c3370ac`. Whether `b2e159c` takes ADR 0004's sub-issue marks is outside this change |
| Nix on the workstations | weforge-infra | `workstation-nix` | Nothing: its names agree and it has no issue |
| Task planning on Radicle issues | weforge | `task-planning` | The operator judged it not in flight; left |
| Robust versions | weforge | `robust-versions` | The operator judged it superseded by `radicle-releases`; left |
| Gazette's daily edition | gazette-works | `daily-edition` | The operator judged it not in flight; left |
| Record minors | gazette-works | `record-minors` | The operator did not know whether it was in flight, so the session checked: its two commits are not on `main`, but `main` carries the same behaviour, a rejected push blocking a delivery and the expected parent's tip adopted, so it is finished work that landed by another route; left |
| Delegation from the catalog | weforge-method | none | The operator judged it covered by the Delegation answer in the Method's `working.md`; left |

Finished work, the larger units and the open issues nobody has brainstormed
were left as the plan's table describes. Finished records keep the names they
had, so references to the old branch name remain where they were written: the
finished plan `2026-10-28-workstation-nix.md` on weforge-infra's `main` still
names `babbie-cutover`.

## Closing

When this evidence was written, two acts remained. The home's patch takes it
as a revision and merges to `main`. The home issue then closes once its
completion condition holds: `CONTRIBUTING.md` and ADR 0008 on `main` here, the
Method's change on its `main`, and every change in flight that has an issue
carrying its slug as label and body line. The rename of `gazette-craft`'s
branch, worktree and plan rests with the session executing that plan; it
touches no issue, so the completion condition does not wait for it.
