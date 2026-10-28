# WeForge Commons, October 2026

Record of the project that made this repository public as weforge-commons,
WeForge Commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), retired the first
attempt at a commons as weforge-commons-attic, and gave every reference to the
record in a member a public target. It belongs to the
[spec](../superpowers/specs/2026-10-28-weforge-commons-design.md), the
[plan](../superpowers/plans/2026-10-28-weforge-commons.md) and
[ADR 0006](../adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md),
and its home issue is `c34ff32a5ed3ed3861d883e1af8d8e14934fd3ad` in this
repository. Each step gives its commands and their observed results.

Everything ran on 2026-10-28 from the development host, under the Radicle
identity babbie (`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`)
with `rad` 1.10.3. The session reached the other two delegates' nodes, mani
and oreb, over ssh, and signed mani's acceptances there. The operator
authorized the run end to end, and asked to be stopped only if the
pre-publication audit found anything; it found nothing.

## Step 1: The deleted issue

Issue `b574f029751c377a8307591f9b49b140809fa46a`, closed, quoted the
operator's private planning. By the operator's decision it was removed from
every node before the repository went public. The search terms used to
confirm it are distinctive phrases from the issue; they were kept in the
session's scratch directory and appear in no commit, issue or patch.

On babbie the storage held one ref for the issue, in babbie's namespace. A
search of every ref's full history (`git log --all --full-history -p`) for
the phrases matched 136 lines before the deletion.

```
$ rad issue delete b574f029751c377a8307591f9b49b140809fa46a
✓ Synced with 1 seed(s)
$ git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" for-each-ref | grep -c b574f029
0
```

- mani, whose node runs, dropped its copy when it fetched babbie's new signed
  refs: `ssh mani rad sync --fetch rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, after
  which its storage held no ref for the issue and did hold the new home issue.
- oreb's node was stopped and was left stopped. Its storage held one ref for
  the issue, which `git update-ref -d` removed.

The phrase search over every ref's full history then matched nothing on babbie,
mani or oreb. Removing the refs was not enough, though: a Radicle node serves
upload-pack with `uploadpack.allowAnySha1InWant=true`, so a peer that knows an
object's ID can fetch it whether or not a ref reaches it, and the issue's ID
and tip remain listed in the history of babbie's signed refs. The final review
found this before the repository's record of the change was published. The
objects behind the deleted refs were then pruned on all three nodes (Step 3
gives the commands), and `git cat-file -e` fails on each node for the issue's
root `b574f029…` and its tip `be91f04…`; no blob in any node's storage contains
the phrases. Patch `276bbf2` was already archived. The plan's own search, `git
grep` over each ref's tip tree, could not have shown the issue: it matched
nothing even before the deletion, because a collaborative object's content
lives in its commit history.

## Step 2: weforge-commons-attic

The old weforge-commons (`rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`) was retired as
weforge-commons-attic, sub-issue `88c76b864b1fbb7f70140f816aca5b1223bb850c`.

- `rad patch archive` archived its 11 open patches (`032f94f`, `d58a091`,
  `f512b70`, `b51e13a`, `ecd68b5`, `faa1840`, `b6d4f92`, `3d5a72d`,
  `42a5fa0`, `a1834ac`, `c39f592`); `rad patch list` then printed "Nothing
  to show".
- Its open defect `a5d7ad0` was refiled as weforge-method issue
  `8fb3561b1fb477f2e19fe324e6e3a2684098c51f`, labelled defect, and closed in
  the attic with a comment naming the new issue.
- babbie proposed identity revision
  `56c17e47bc09aea9d8ddcd9a2ec802c54aed3d37` (name weforge-commons-attic,
  description "Retired first attempt at a public commons, replaced by
  weforge-commons"), and mani accepted it with
  `rad id accept 56c17e47… --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c --no-confirm`
  after fetching from babbie. `rad inspect --identity` on babbie then showed
  the new name and description. The attic was retired on 2026-10-28.
- Patch `d1a3734756bbe0b2c2b300fce946c17cfd6096b5` gave the README the heading
  weforge-commons-attic and the retirement notice, and `AGENTS.md` the
  sentence that the repository is retired. It merged as `2812f3b`, with
  `git diff --check` clean and no remaining mention of weforge-ecosystem.

## Step 3: This repository's documents

ADR 0006 was written first, and `python3 checks/check.py` failed as expected
("the Decisions table must list every record in docs/adr, newest first") until
the README indexed it.

The first patch for the documents, `ff121f6c5ecc625fde8ea9a149a3e4e119556300`,
had a fresh review at the most capable tier. One of its findings was critical:
a verification line in the plan named a private outline item that the spec
does not name. The other findings were ADR 0006's count of public members,
its silence on ADR 0001's "separate public commons" clause, an audit claim
that the plan's own host paths contradicted, and smaller ones; all were fixed.
A Radicle patch object keeps every revision's head as a commit parent, so a
new revision would have kept the faulty commit reachable. The patch was
therefore deleted (`rad patch delete` and the removal of its head ref).

Because a node serves any object it holds by ID (Step 1), the deleted issue's
and patch's objects were pruned on every node after the final review:

```
$ git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" reflog expire --expire-unreachable=now --all
$ git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" gc --prune=now
```

on babbie, on oreb with its node stopped, and on mani with
`systemctl --user stop radicle-node` before and `start` after. Babbie's node is
run by the host's controller, outside the session, and was pruned while it
ran; the node itself runs `git gc` on live storage. Afterwards `git cat-file
-e` fails on every node for the patch `ff121f6…` and its commits `9514b8d`,
`f55558b` and `43bb0f7`, and `git fsck --connectivity-only` reports nothing.

Patch `1fff64442258103aae643c14d810774691fe1a29` carried the corrected spec,
plan, ADR 0006, README, `AGENTS.md` and `docs/planning.md`, with an accepting
review summarising the review and the fixes. It merged as `95cf10d`.
`python3 checks/check.py` reported 6 decision records, 45 documentation links,
17 repository rows and 6 decision rows.

## Step 4: The audit

Immediately before the identity revision, everything babbie's storage holds
was searched: each ref (one identity, three issues, nine patches, `main`, the
archived patch's head and the Radicle refs) and its whole history,
`git log --all --full-history -p`, 11,487 lines.

- The phrase search for the deleted issue matched nothing.
- The plan's pattern search for credentials, keys, addresses, tailnet and
  sops references, host paths and ssh matched 61 lines. 41 are the words
  "passes" or "passed". The words token, secret, sops, tailnet, tailscale,
  hostname and `.local` occur only in the audit's own search terms and the
  spec's description of the audit. `/var/mnt`, `/var/lib` and `ssh` are the
  plan's host paths, node aliases and commands, and a scratch-quota note
  already on `main`; they open nothing. No IPv4 or IPv6 address matched.
- Every issue, patch, revision description, review and comment was read in
  full. They describe repository work. None quotes the outline's strategy.

Nothing was found, so nothing was held for the operator.

## Step 5: Public, registered, seeded

babbie proposed identity revision `373305d5f9220da2887d7b9c7884a8fdd63e0467`,
"Name the repository weforge-commons and make it public". Its diff changes the
name, the description and the visibility, and nothing else. mani accepted it
after fetching from babbie.

```
$ rad inspect --visibility rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY
public
$ rad inspect --identity rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY
      "description": "WeForge Commons: the decisions, members and planning conventions the WeForge ecosystem shares",
      "name": "weforge-commons"
```

The delegates are unchanged: babbie, mani and oreb, threshold 1.

`weforge init --existing rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` stopped because
the session had no user service manager. With `--external-node`, for a node
something else manages, it reported `"status":"ready"` and the next step
"View it at https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY".
The seed's registry reports it registered
(`https://seed.weforge.build/registry/v1/repositories/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`:
`"registered":true`, added 2026-10-28T03:54:49Z), and the seed's API lists
weforge-commons at head `95cf10d`.

`ssh mani rad seed rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` met its target, and on
oreb a seeding policy already existed. `rad sync status` showed babbie, mani,
WeForge's seed and seven public seeds in sync. oreb's node stays stopped and
fetches the repository when it next runs.

## Step 6: The parts

Each part had a sub-issue in its repository, labelled `sub-issue`, whose first
line names this repository's home issue, and a patch that resolves it. Each
patch's accepting review checked the diff against its sub-issue, and every
sub-issue shows closed (solved).

| Repository | Sub-issue | Patch | Merged | Check |
| --- | --- | --- | --- | --- |
| weforge | `9af817ab95ed7e00a9181aa0438c6e0527c33ad0` | `1f594703c644ffbfbcd0f05d099e082dd2400c9a` | `451da68` | `cargo fmt --check` |
| weforge-method | `9ae115331c367527188f4e4ad9f68458de1434ad` | `1acf072c3a800882f6e493732c0e0db4782364c5` | `b7f583a` | `python3 checks/check.py` |
| docket | `f7b7baf43f41ff5db3b324c6df549dc0456ed330` | `7dc9397e6952c1c3087e4ab45dfee76ff14f7faa` | `6617989` | `cargo fmt --check` |
| weforge-explorer | `52cbbf3cbf6ec809e8eaf4b005162b05e6e9083e` | `3689f449ece143c8251b50efef0bc7c231ec8c78` | `df17201` | `scripts/weforge-check` |
| gazette-works | `708d33f58086a5c4fc0297dd99bd16978bb69191` | `daea3fe7c593f0df6e0f572c208fdc93781fe4ff` | `07be977` | `cargo fmt --check` |
| weforge-infra | `471ea004eb898b44eb1f8d23cadda025b352a347` | `990bf7525598d2fe144879eb5c79c88042141c37` | `71bf5ed` | `git diff --check` |
| weforge-internal | `1a53e6d6196e2b41a6a37c0d71e8d2f035bc96a2` | `5dfa4b044e35f5863b23f18e803fb4a42d80b8b4` | `7010b87` | `git diff --check` |
| weforge-proposals | `9cdd67c8d6378ee153a195b7f2a71cdda18d3b0a` | `9924c39a4122c9bf4c33082974e5a182d5ddeed2` | `ff8da97` | `bin/nix flake check` |
| weforge-work-attic | `4852b226ed5395e49e30c4f59013051c02cd9a25` | `e46088fefaa933196fa3e85e9fb1556dc58904cc` | `eb823b4` | `git diff --check` |

- Every member's `AGENTS.md`, and the Method's `loader/README.md` and
  `methodologies/superpowers/README.md`, carry the sentence ADR 0006 fixes.
- weforge's ADR 0001 and ADR 0002 Status notes name weforge-commons, public.
- weforge's and weforge-explorer's `CONTRIBUTING.md`, and docket's and
  gazette-works' `README.md`, say where the shared decisions are recorded, how
  to clone or read them, and that anyone may propose one.
- weforge-explorer's `CONTRIBUTING.md` is an upstream file, so the patch also
  lists it in `docs/upstream-seams.txt`, as that repository's drift check
  requires of a deliberate seam.
- The two retirement notices name weforge-commons, public.

Each Check is the one the plan named for these documentation-only changes.
Several members name fuller suites, such as clippy and `cargo test` for
weforge, docket and gazette-works, and `tests/run` for weforge-infra. Those
were not run, since no test reads the changed files.

The Method was delivered to the host by its delivery procedure:

- The host's node storage holds `b7f583a` as `main`.
- `p93-orca host refresh --json` reported the weforge-method source at
  `b7f583a` with no error and its installation check passed.
- The managed checkout is at `b7f583a`, and `checks/installation.py` printed
  only `ok:` lines and exited 0.

Starting fresh sessions and running the qualification scenarios, the last
step of that procedure, was not done. The change touches no skill, route or
integration file, only the sentence about shared decisions.

A search of every repository's `rad/main` for "private repository" beside this
repository's ID, ADR texts excepted, now finds only plans and the earlier
evidence record, which quote the old wording as history.

## Step 7: The outline

The new item and its decision lines were created under WeForge › Development,
and its mirror replaced Resolve Gazette's repository boundaries in the visible
focus slot. That item keeps its place under Gazette and is a candidate again
at the next refill.

A search for weforge-ecosystem and for this repository's ID found 17 nodes.
Each node stating weforge-ecosystem as current fact was rewritten to name
weforge-commons:

- the ADR 0001 line under WeForge command and seed, which also lost
  "(private)";
- the three ADR 0002 citations;
- the Gazette boundaries status line;
- the two bullets that send the next session to the `nix-config-design`
  branch;
- the two decision lines under Create the ecosystem planning repository that
  the spec names, now saying the repository went public and that issue
  b574f029 was removed first;
- that item's three decision lines about this repository's `AGENTS.md`;
- that item's closed status line, whose open seeding request is now done.

After the rewrite, the remaining matches are "formerly weforge-ecosystem",
the closed item's title and history, and the new item's own decision line.

## Left for the operator

The checkout directories on the development host are renamed between
sessions, because a session cannot rename the directory it runs in. Run this
after this session ends and before any session starts in either directory. It
runs in its own shell and stops at the first failure:

```sh
bash -eu <<'EOF'
src=/var/home/core/src; wt=/var/mnt/scratch/worktrees; proj=/var/lib/orca/.claude/projects
# The attic first, so the Commons' names are free.
for p in "$src/weforge-commons-attic" "$wt/weforge-commons-attic" "$proj/-var-home-core-src-weforge-commons-attic"; do test ! -e "$p"; done
mv "$src/weforge-commons" "$src/weforge-commons-attic"
mv "$wt/weforge-commons" "$wt/weforge-commons-attic"
mv "$proj/-var-home-core-src-weforge-commons" "$proj/-var-home-core-src-weforge-commons-attic"
git -C "$src/weforge-commons-attic" worktree repair "$wt"/weforge-commons-attic/*/ 2>/dev/null || true
# Then the Commons.
for p in "$src/weforge-commons" "$wt/weforge-commons" "$proj/-var-home-core-src-weforge-commons"; do test ! -e "$p"; done
mv "$src/weforge-ecosystem" "$src/weforge-commons"
mv "$wt/weforge-ecosystem" "$wt/weforge-commons"
mv "$proj/-var-home-core-src-weforge-ecosystem" "$proj/-var-home-core-src-weforge-commons"
git -C "$src/weforge-commons" worktree repair "$wt"/weforge-commons/*/
git -C "$src/weforge-commons" worktree list
EOF
```

The last command lists the checkout at `/var/home/core/src/weforge-commons`
and its worktrees under `/var/mnt/scratch/worktrees/weforge-commons/`,
`nix-config-design` among them. The next session started in weforge-commons
confirms this, and if it was not done, does it before anything else.

oreb's node is stopped; it fetches weforge-commons when it next runs.
