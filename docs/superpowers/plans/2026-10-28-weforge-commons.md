# WeForge Commons Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make this repository public as weforge-commons, record the decision as ADR 0006, give every reference to the record in a member a public target, and retire the old weforge-commons as weforge-commons-attic.

**Architecture:** Five phases in the order the spec's "Order and completion" fixes. Phase A records the approval, opens the home issue and removes issue b574f029 from every node while the repository is still private. Phase B retires the old Commons, so the name is free and its retirement date known. Phase C lands this repository's documents (ADR 0006, README, AGENTS.md, planning.md, the spec and this plan) as one patch, then audits everything the storage holds and makes the repository public, registered and seeded. Phase D lands the nine parts in other repositories. Phase E rewrites the outline, records the evidence, closes the home issue and hands the operator the host rename.

**Tech Stack:** Markdown; Radicle 1.10.3 (`rad`); `weforge init --existing` for registration; Python 3 for `checks/check.py`; the Dotflowy tools for the outline; WeForge Method's `weforge:radicle`, `superpowers:finishing-a-development-branch` and `weforge:ship` for patches.

**Spec:** `docs/superpowers/specs/2026-10-28-weforge-commons-design.md`, beside this plan. Its "What the library says" carries the design research (Harmel-Law, *Facilitating Software Architecture*, ch. 6 and 8; McCabe, *Fundamentals of Enterprise Architecture*, ch. 4; Newman, *Building Microservices* 2nd ed., ch. 15). ADR 0006's Context cites them from there.

## Global Constraints

- This repository: `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`. New name `weforge-commons`; visibility public; description `WeForge Commons: the decisions, members and planning conventions the WeForge ecosystem shares`. Delegates unchanged: babbie `did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`, mani `did:key:z6MkjhPJfa5NTXyCzafzYns8BgQVois3BDxjPm8oJhbduf5F`, oreb `did:key:z6MkvmyaPn1RRY3T2CcRxRWQjCgkapnVbQSdyzKRpAiMZgjh`.
- The old Commons: `rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`. New name `weforge-commons-attic`; description `Retired first attempt at a public commons, replaced by weforge-commons`.
- An identity revision needs a majority of delegates, whatever the threshold: babbie proposes, and the session accepts as mani over ssh: `ssh mani rad id accept <revision> --repo <RID>`. A delegate with an active revision redacts it before proposing another (`rad id list --repo <RID>` shows them).
- The pointer sentence, identical in every member's `AGENTS.md`, this repository's included: "Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one."
- The contributors' sentence, identical in weforge's and weforge-explorer's `CONTRIBUTING.md` and in docket's and gazette-works' `README.md`: "The decisions that bind more than one WeForge repository, this one included, are recorded in WeForge Commons, a public Radicle repository (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`): clone it with `rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` or read it at <https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY>. Anyone may propose a decision, or a change to one, there by opening an issue or a patch."
- The sub-issue mark (ADR 0004): label `sub-issue`, first body line `Part of <home name> (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full home id>.`, where `<home name>` is the name the identity carries when the sub-issue is opened.
- ADRs 0001 to 0005, the Method's ADR 0014 and weforge's ADR texts are immutable; only a Status section moves. ADR 0001's Status becomes `Superseded by [ADR 0006](0006-ecosystem-decisions-are-public-in-weforge-commons.md) on <date>.`
- Rules are stated positively: the ADR, README and planning page say what goes where, not what is forbidden.
- Nothing from the deleted issue, and nothing from the outline beyond what the spec already names, enters a commit, issue, patch description, review or comment in this repository: it all publishes with it. The search terms for the issue's fragments live in `$PHRASES`, a file in the session's scratch directory, and never in a tracked file.
- Worktrees at `/var/mnt/scratch/worktrees/<clone directory>/<name>`, branched from `rad/main`. A worktree branch tracks `rad/main`, so push only to `HEAD:refs/patches` (a new patch) or `HEAD:refs/patches/<full patch id>` (a revision), never a bare `git push rad`.
- Every patch in another repository ends its description with `Resolves issue <sub-issue full id>.`, opens with `superpowers:finishing-a-development-branch` and merges with `weforge:ship`. Commit subjects are imperative sentences without a prefix.
- The session reaches mani and oreb with `ssh mani …` and `ssh oreb …` (both answered with rad 1.10.3 on 2026-10-28); the operator is not on either node. Each remote command and its output goes into the notes. If ssh to a node fails, the step waits and the session reports it; it does not go on without that node.
- Each repository's own check is the one its `AGENTS.md` names; for a documentation-only change in a repository without one, `git diff --check`. Documentation follows the `weforge:documentation` skill.
- Keep running notes for the evidence file in `docs/evidence/2026-10-weforge-commons.md` in this worktree, untracked until Task 12: each step's command, observed result, IDs and dates.

## Review Focus

- **The spec carries the deleted issue's fragments onto public `main`.** Its Intent quotes outline fragments to describe b574f029, and a commit keeps them in history even if a later commit removes them; the same holds for any search term naming them. Expected: they are struck before the spec's first commit, the search terms stay in `$PHRASES` outside the repository, and no commit on any branch pushed to `rad` contains them. Pinned to Task 1, Step 2 and Task 6, Step 2.
- **The audit misses what arrives after it.** The docs patch, its review, the home issue and its comments are written after the early deletion. Expected: the full audit runs immediately before the identity revision, over every ref's history and every collaborative object, the spec and this plan included. Pinned to Task 6.
- **A copy of b574f029 survives on mani or oreb.** On 2026-10-28 mani and oreb each held one ref for it in storage; mani's node runs, oreb's was stopped. Expected: after the deletion and a fetch, neither node has a ref for the issue in any namespace. Pinned to Task 2, Steps 4–5.
- **The host rename collides with the attic's paths.** `/var/mnt/scratch/worktrees/weforge-commons` and `/var/lib/orca/.claude/projects/-var-home-core-src-weforge-commons` (the old Commons' memory) already exist. Expected: the attic's paths move first and every `mv` refuses an existing target. Pinned to Task 12, Step 5.
- **A pointer missed.** Expected: after Phase D, no file on any member's or retired repository's `rad/main` pairs the RID with "a private repository", ADR texts excepted. Pinned to Task 12, Step 1.

---

## Phase A: approval, home issue, deletion

### Task 1: Record the approval and the outline item

**Files:**
- Modify: `docs/superpowers/specs/2026-10-28-weforge-commons-design.md` (Status line; Intent's description of issue b574f029)
- Commit: the spec and this plan, on branch `weforge-commons`
- State: the outline

**Interfaces:**
- Produces: the outline item `Make the ecosystem's record public as WeForge Commons (home: weforge-commons)`, its status-line node ID, and its mirror under Current focus › Execution priorities (`8702211a-f19c-4921-bc87-3e8535550447`). Tasks 11 and 12 rewrite them.

The brainstorm left these undone: the spec is uncommitted and says draft, and the outline has no item.

- [ ] **Step 1: Mark the spec approved**

Its second line becomes `Date: 2026-10-28. Status: approved by the operator on 2026-10-28. Home:`, the rest of the line unchanged.

- [ ] **Step 2: Strike the fragments from the spec's Intent**

First copy each quoted fragment in that sentence, one per line, into `$PHRASES` (`<scratch directory>/phrases`). Then the sentence beginning "The third, b574f029", which ends with the list of four fragments, becomes: `The third, b574f029 "Proposed ADRs from weforge-work's roadmap ledger", closed and declined, summarises seven proposals against the outline's strategy and quotes fragments of it.` The next sentence ("It is deleted before…") stays.

Run: `grep -ciF -f "$PHRASES" docs/superpowers/specs/*.md docs/superpowers/plans/*.md`
Expected: `0` for every file.

- [ ] **Step 3: Commit the spec and plan**

```bash
git add docs/superpowers/specs/2026-10-28-weforge-commons-design.md docs/superpowers/plans/2026-10-28-weforge-commons.md
git commit -m "Design and plan WeForge Commons"
```

- [ ] **Step 4: Create the outline item**

Read "How we use this outline" first. Under WeForge › Development, a task `Make the ecosystem's record public as WeForge Commons (home: weforge-commons)` with these children: the two design decisions (operator, 28 October 2026: make this repository public rather than publish a second copy or only finish ADR 0001's mitigation; rename it weforge-commons and retire the old one as weforge-commons-attic); the decision to delete issue b574f029 before the repository goes public; the decision that the item takes the visible slot; the spec's path and branch; a status line `28 October 2026 — planning session: designed and planned; spec and plan on weforge-ecosystem branch weforge-commons. Next: execution, Task 2.`

- [ ] **Step 5: Swap the mirror**

Under Execution priorities, delete the mirror `32b62cc1-1095-48da-8b13-3e8bf71a11d4` (Resolve Gazette's repository boundaries; its original `9cd5a6c4-e9e4-435a-88ba-a1617c093d9f` stays) and mirror the new item in its place. Rewrite decision line `ac7b041c-b3bc-4d47-b89f-60c2f4aa5613` so it also says: by the operator's decision of 28 October 2026 the visible slot passes to Make the ecosystem's record public as WeForge Commons; Resolve Gazette's repository boundaries is a candidate again at the next refill.

Verify: `get_outline` on `8702211a-f19c-4921-bc87-3e8535550447` lists the new mirror and no mirror of `9cd5a6c4…`.

### Task 2: The home issue and the deletion of b574f029

**Files:**
- No tracked file changes. State: this repository's issues and patches, on babbie, mani and oreb.

**Interfaces:**
- Produces: `<HOME>`, the home issue's full ID, used by every later task.

- [ ] **Step 1: Open the home issue**

```sh
rad issue open -t "Make the ecosystem's record public as WeForge Commons" -d "$BODY"
```

`$BODY`, in order: the spec and plan paths on branch `weforge-commons`; the working mode (one session works every part from this home); the parts, one line each with state `open`, in this order: the deletion of b574f029 and archiving of patch 276bbf2; weforge-commons-attic (`rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`); this repository's documents; this repository's identity revision, registration and seeding; weforge, weforge-method, docket, weforge-explorer, gazette-works, weforge-infra, weforge-internal (any order); weforge-proposals and weforge-work-attic; the outline; the evidence file; then the completion condition copied from the spec's "Order and completion". Describe the deletion only as "a closed issue holding private planning"; quote nothing from it.

- [ ] **Step 2: Archive patch 276bbf2 if it is still open**

Run: `rad patch show 276bbf2 | grep -i status` (the list shows it with the open marker, though issue 0e97fb7's comment says archived). If it is not archived: `rad patch archive 276bbf21231a7f22a8f5b45140a4666be78baf00`.

- [ ] **Step 3: Delete the issue on babbie**

First append two distinctive phrases from its body to `$PHRASES`, for the searches below. Then:

```sh
rad issue delete b574f029751c377a8307591f9b49b140809fa46a
git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" for-each-ref | grep -c b574f029
```

Expected: `0`.

- [ ] **Step 4: Remove the copies on mani and oreb**

On 2026-10-28 each of mani and oreb held one ref for b574f029 in its storage. mani's node runs as the user service `radicle-node`; oreb's node was stopped. Leave each node in the state it was found.

mani, whose node fetches babbie's new signed refs:

```sh
ssh mani 'rad sync --fetch --repo rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY; git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" for-each-ref | grep b574f029'
```

oreb, whose node stays stopped, so its storage is checked as it is:

```sh
ssh oreb 'git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" for-each-ref | grep b574f029'
```

Expected: no output from either. Where a ref remains, delete it with the node stopped: on mani `systemctl --user stop radicle-node`, then `git --git-dir "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY" update-ref -d <ref>`, then `systemctl --user start radicle-node`; on oreb the `update-ref -d` alone. Run the search again; expected: no output.

- [ ] **Step 5: Search for the phrase on babbie**

```sh
cd "$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY"
git grep -ciF -f "$PHRASES" $(git for-each-ref --format='%(objectname)') ; echo "exit $?"
```

Expected: no matches (exit 1). Decide whether to prune the unreachable objects (`git gc --prune=now` with the node stopped) or leave them, since no fetch reaches them; the notes say which. Update the home issue's first part to `done` with a comment.

---

## Phase B: the attic

### Task 3: Retire the old weforge-commons

**Files (in `rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`, worktree `/var/mnt/scratch/worktrees/weforge-commons/retire` from `rad/main`; the checkout at `/var/home/core/src/weforge-commons` stays on `describe-weforge`):**
- Modify: `README.md` (heading and first paragraph), `AGENTS.md:32-36` (the two sentences naming weforge-ecosystem)

**Interfaces:**
- Consumes: `<HOME>`.
- Produces: `<ATTIC_DATE>`, the date the attic revision is accepted, used by Task 5's README row and the evidence.

- [ ] **Step 1: Open the sub-issue**

`rad issue open --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c --labels sub-issue -t "Retire the repository as weforge-commons-attic" -d "$BODY"`, the body's first line `Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.`, then Steps 2 to 6 below as the local change, and its completion: the revision accepted, the README and AGENTS.md patch merged, no open patch, the defect issue refiled.

- [ ] **Step 2: Archive every open patch**

For each ID in `rad patch list --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`: `rad patch archive <id> --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`.
Verify: the list prints no open patch. Record the count (the spec counted eleven).

- [ ] **Step 3: Refile the defect in weforge-method**

Open in `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` an issue with the title and body of `a5d7ad0` ("Reshape can mistake temporary records for durable knowledge") and the label `defect`, the body's last line `Moved from weforge-commons issue <a5d7ad0 full id>.` Then in the old Commons: `rad issue comment <a5d7ad0> -m "Refiled as weforge-method issue <new full id>."` and `rad issue state --closed <a5d7ad0>`, both with `--repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`.

- [ ] **Step 4: Propose the attic revision**

```sh
rad id list --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c
rad id update --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c --title "Retire as weforge-commons-attic" \
  --description "Replaced by weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY)" \
  --payload xyz.radicle.project name '"weforge-commons-attic"' \
  --payload xyz.radicle.project description '"Retired first attempt at a public commons, replaced by weforge-commons"' \
  --no-confirm
```

Redact an active babbie revision first if the list shows one. Record the revision ID.

- [ ] **Step 5: Accept it on mani**

`ssh mani 'rad sync --fetch --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c && rad id accept <revision> --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c --no-confirm'`. Verify on babbie after `rad sync --fetch --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`: `rad inspect --identity --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c` shows the new name and description. `<ATTIC_DATE>` is that day.

- [ ] **Step 6: Write the notice**

`README.md`: heading `# weforge-commons-attic`, so the attic is not taken for the Commons; first paragraph `**Retired on <ATTIC_DATE>.** This was WeForge's first attempt at a public commons. WeForge Commons is now weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), the public record of the decisions, members and planning conventions the WeForge ecosystem shares. This repository is kept as history; nothing here is current.` The rest of the README is unchanged. `AGENTS.md`: the bullet at line 32 becomes `- This repository is retired. WeForge Commons is weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository.`; in the bullet at lines 33–36 the sentence "Use the planning in weforge-ecosystem as planning context;" goes, and the rest stays.

Run: `git grep -c weforge-ecosystem; git diff --check`
Expected: no match, exit 0 from `git diff --check`.

- [ ] **Step 7: Commit, patch, merge**

`git commit -am "Retire the repository as weforge-commons-attic"`, then the patch procedure in Global Constraints. Confirm the sub-issue is solved. Comment on `<HOME>`.

---

## Phase C: this repository

### Task 4: ADR 0006

**Files:**
- Create: `docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md`
- Modify: `docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md` (Status only), `README.md` (Decisions table only)
- Test: `checks/check.py`

**Interfaces:**
- Produces: the record Tasks 5, 7 and 8 link to by file name.

- [ ] **Step 1: Write ADR 0006 and mark 0001 superseded**

Title `# 6. Ecosystem decisions are public, in weforge-commons`, `Date:` the day of writing, Status `Accepted`. Context, Decision and Consequences as the spec's "ADR 0006" section gives them. The Decision's bullets in the spec are its content, the pointer sentence from Global Constraints verbatim. Context names the Gazette report, ADR 0001's reason for privacy and why it no longer applies, the audit as a fact (no credential, address or infrastructure detail; weforge-internal's RID stays), the three library works, and both decisions' alternatives B and C. Context says nothing of the deleted issue's content. ADR 0001: Status becomes the line in Global Constraints, the rest of the file byte-identical.

- [ ] **Step 2: Run the check to see it fail**

Run: `python3 checks/check.py`
Expected: AssertionError: `the Decisions table must list every record in docs/adr, newest first`.

- [ ] **Step 3: Index the records**

The Decisions table gains a first row `| [0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md) | Ecosystem decisions are public, in weforge-commons | Accepted |`, and 0001's Status cell becomes `Superseded`.

- [ ] **Step 4: Run the check**

Run: `python3 checks/check.py` and `git diff -- docs/adr/0001-*.md`
Expected: three `Validated …` lines including `Validated 6 decision records`; the diff touches only the Status line.

- [ ] **Step 5: Commit**

```bash
git add docs/adr README.md
git commit -m "Record that ecosystem decisions are public, in weforge-commons"
```

### Task 5: README, AGENTS.md, planning.md; patch and merge

**Files:**
- Modify: `README.md`, `AGENTS.md`, `docs/planning.md`
- Test: `checks/check.py`

**Interfaces:**
- Consumes: `<ATTIC_DATE>`.
- Produces: the merged docs patch, whose merge date fixes ADR 0001's "on <date>" (amend before merge if the day has turned).

- [ ] **Step 1: README**

Heading `# WeForge Commons`. Opening paragraph: what WeForge Commons is, that it is public, who reads it (anyone reading or contributing to a member, the operator, the operator's agents), how to reach it (`rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` and the Explorer URL from Global Constraints), and how to propose a decision (an issue or a patch here). Members: columns `Repository | Role | Visibility | RID`, each member's visibility from `rad inspect --identity --repo <RID>`, the last row `| weforge-commons | This repository | public | rad:z4Aw… |`. Not members unchanged. The Dormant section goes. Retired gains `| weforge-commons-attic, formerly weforge-commons | <ATTIC_DATE> | weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) | `rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c` |`. The "Replaced by" cells for weforge-proposals and weforge-work-attic become `weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`)`. Every other "weforge-ecosystem" meaning this repository becomes "weforge-commons".

- [ ] **Step 2: AGENTS.md**

The first paragraph names the repository weforge-commons, WeForge Commons. The pointer paragraph becomes the sentence from Global Constraints. The rest is unchanged. (The spec says "drops 'a private repository'"; the sentence ADR 0006 fixes says "a public repository", and this repository is a member, so it carries that sentence.)

- [ ] **Step 3: planning.md**

As the spec's "This repository's documents" says: "Where decisions are recorded" cites ADR 0006 beside ADR 0001, quotes the new pointer sentence, and replaces its last paragraph with the public route (anyone reads the record and proposes one by issue or patch; a member's public documents state the rules its contributors follow and link the record). "One home per change" names weforge-commons and gains ADR 0006's boundary (a change whose substance is private infrastructure or the private work of running WeForge has its home in weforge-infra or weforge-internal; a spec staged here under ADR 0005 is for a public home); its sentence on an outside contributor who cannot read a private home goes. "Home issues and sub-issues": the example line names weforge-commons, and the last sentence ("That matters because…") goes. "Where planning happens" is unchanged.

- [ ] **Step 4: Verify**

Run: `python3 checks/check.py; grep -n "weforge-ecosystem" README.md AGENTS.md docs/planning.md; grep -n "private repository" README.md AGENTS.md docs/planning.md`
Expected: the check passes, with no change to `checks/check.py` (it reads only a table's RID column, so the Visibility column needs nothing); "weforge-ecosystem" remains only in the two Retired cells and in ADR file names and titles; "private repository" has no match.

- [ ] **Step 5: Commit, patch, merge**

`git add README.md AGENTS.md docs/planning.md && git commit -m "Describe the repository as WeForge Commons, public"`. Open the patch from this branch (the spec, plan, ADR and documents) with `superpowers:finishing-a-development-branch`, leaving `docs/evidence/` untracked, and merge with `weforge:ship`. Verify: `git fetch rad && git ls-tree --name-only rad/main docs/adr | tail -1` prints the 0006 file.

### Task 6: Audit, then make the repository public

**Files:**
- No tracked file changes. State: this repository's identity, the seed's registry, mani's and oreb's nodes.

**Interfaces:**
- Consumes: Task 3's accepted attic revision; Task 5's merge.
- Produces: `<REVISION>`, the identity revision ID, and the registration result.

- [ ] **Step 1: Confirm the gates**

`rad inspect --identity --repo rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c` shows the attic name; `rad issue list --all` does not list b574f029; the nix-config-design branch is local only (`git ls-remote rad | grep -c nix-config` gives `0`) and is left alone.

- [ ] **Step 2: Audit everything the storage holds**

In `$(rad path)/storage/z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, over every ref (`git for-each-ref`, which includes every namespace and every collaborative object) and its whole history (`git log --all --full-history -p`, which shows commit messages, past diffs and COB operations):

```sh
git log --all --full-history -p | grep -nEi 'pass(word)?|secret|token|api[_-]?key|BEGIN [A-Z ]*PRIVATE|age1[0-9a-z]{20,}|sops|tailnet|tailscale|ts\.net|\b([0-9]{1,3}\.){3}[0-9]{1,3}\b|[0-9a-f:]{3,}:[0-9a-f:]+:[0-9a-f]{1,4}\b|\.local\b|/var/(lib|mnt)|hostname|ssh '
git log --all --full-history -p | grep -ciF -f "$PHRASES"
```

Read every hit of the first search and judge it, recording each judgment. The second must print `0`. Then read each issue, patch and review in full (`rad issue list --all`, `rad patch list --all`, `rad issue show`, `rad patch show -v`) for fragments of the outline. A finding stops the task until the operator decides it.

- [ ] **Step 3: Propose the revision**

```sh
rad id update --title "Name the repository weforge-commons and make it public" \
  --description "ADR 0006: ecosystem decisions are public, in weforge-commons" \
  --visibility public \
  --payload xyz.radicle.project name '"weforge-commons"' \
  --payload xyz.radicle.project description '"WeForge Commons: the decisions, members and planning conventions the WeForge ecosystem shares"' \
  --no-confirm
```

Verify with `rad id show <REVISION>` that it changes the name, description and visibility and nothing else.

- [ ] **Step 4: Accept it on mani**

`ssh mani 'rad sync --fetch --repo rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && rad id accept <REVISION> --repo rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY --no-confirm'`, then `rad sync --fetch` on babbie. Verify: `rad inspect --identity` shows name `weforge-commons`, visibility `{"type": "public"}`, the three delegates.

- [ ] **Step 5: Register and seed**

From the checkout: `weforge init --existing rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`. Verify: `curl -sf -o /dev/null -w '%{http_code}\n' https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` prints `200`, and the directory at weforge.build lists weforge-commons. Seed it on both workstations, which the operator has wanted since 2026-10-27: `ssh mani rad seed rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` and the same on oreb. Record `rad sync status` afterwards; expected: babbie and mani in sync. oreb's node was stopped, so oreb fetches when it next runs; record whether it is running.

---

## Phase D: the parts

The procedure for every part: open its sub-issue (label and first line from Global Constraints, home name `weforge-commons`, then the local change and its completion in full, so a reader who never opens the home can work and judge it), create a worktree from `rad/main`, make the change, run the check, commit, patch, merge, confirm the sub-issue solved with `rad issue show <id> --repo <RID>`, and comment on `<HOME>`. Record each patch ID, merged commit and check result.

### Task 7: weforge

**Files (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`):**
- Modify: `AGENTS.md:8`, `docs/adr/0001-record-ecosystem-decisions.md` (Status), `docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md` (Status), `CONTRIBUTING.md` (the contributors' sentence, in the opening section before `## Prerequisites`)

- [ ] **Step 1: Make the change**

`AGENTS.md:8`: the pointer sentence. ADR 0001 Status: `Superseded by weforge-commons ADR 0001 on 2026-10-27. That repository (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) is public; the decision it records is that ecosystem decisions live there, and this directory holds weforge's own decisions from ADR 0003 on. See weforge-commons ADR 0006.` ADR 0002 Status: `Moved to weforge-commons ADR 0002 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, a public repository) on 2026-10-27, still in force. The text stays here because weforge is public and the rule is one outsiders may read; the moved copy is the record.`

- [ ] **Step 2: Verify**

Run: `git diff --stat; git diff docs/adr | grep '^[-+][^-+]' | wc -l; cargo fmt --check`
Expected: four files; exactly two removed and two added lines in `docs/adr`; `cargo fmt --check` exit 0.

- [ ] **Step 3: Commit, patch, merge**: `Point at weforge-commons, a public repository`.

### Task 8: weforge-method

**Files (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`):**
- Modify: `AGENTS.md:16`, `loader/README.md:32`, `methodologies/superpowers/README.md:84`, and any other occurrence `git grep -n -e weforge-ecosystem -e z4AwmzGV2fgzyck7sCvy8cwNqeJpY` finds outside `docs/adr/`

- [ ] **Step 1: Make the change**: each occurrence becomes the pointer sentence; ADR 0014 is untouched.
- [ ] **Step 2: Verify**: `git grep -n -e weforge-ecosystem -e "a private repository" -- ':!docs/adr'` prints nothing; `python3 checks/check.py` exits 0.
- [ ] **Step 3: Commit, patch, merge**: `Point at weforge-commons, a public repository`. Ship delivers the Method to the host by its delivery procedure; record that it did.

### Task 9: The five other members

**Files:**
- docket (`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`, `/var/home/core/src/weforge-docket`): `AGENTS.md:11`; `README.md`, a section `## Contributing` before `## Layout` holding the contributors' sentence
- weforge-explorer (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`): `AGENTS.md:7`; `CONTRIBUTING.md`, the contributors' sentence after its heading
- gazette-works (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`): `AGENTS.md:53`; `README.md`, a section `## Contributing` after `## Development` holding the contributors' sentence
- weforge-infra (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`): `AGENTS.md:7`
- weforge-internal (`rad:z3dAKigw9d31yebBYECBqDH7nDHEc`): `AGENTS.md:6`

- [ ] **Step 1: One patch per repository**, each its own sub-issue, commit subject `Point at weforge-commons, a public repository`. Checks, as the previous change ran them: docket `cargo fmt --check`; weforge-explorer `scripts/weforge-check`; gazette-works `cargo fmt --check`; weforge-infra and weforge-internal `git diff --check`.
- [ ] **Step 2: Verify all five**: for each, `git -C <checkout> fetch rad && git -C <checkout> grep -c "weforge-commons" rad/main -- AGENTS.md` prints `1`, and `grep -c "rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY"` on the three contributor documents prints `1`.

### Task 10: weforge-proposals and weforge-work-attic

**Files:**
- weforge-proposals (`rad:z4W72hnr2d1xZ7k1cN7RGWYywep9k`): `README.md:3`
- weforge-work-attic (`rad:z5FC16HK8tZVyRCmuugFxsAwsUiU`): `README.md:3`

- [ ] **Step 1: Rewrite each notice**: in both, "weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository" becomes "weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository"; the rest of the line stays.
- [ ] **Step 2: Check**: weforge-proposals `bin/nix flake check` (exit 0, `all checks passed!`); weforge-work-attic `git diff --check`.
- [ ] **Step 3: Commit, patch, merge** each with its sub-issue: `Name weforge-commons as the planning home`.

---

## Phase E: outline, evidence, close

### Task 11: The outline

**Files:**
- State: Dotflowy nodes. Re-read each node immediately before editing it.

- [ ] **Step 1: Search before**: `search_nodes` for `weforge-ecosystem` and for `z4AwmzGV2fgzyck7sCvy8cwNqeJpY`; record the node IDs.
- [ ] **Step 2: Rewrite the lines the spec names** to today's fact, naming weforge-commons (public): `fff0de62-38d1-42bb-8896-60ae3946e86b` (also drops "(private)"); `47ba4fcf-cf40-41c1-a27d-aaec9210c090`, `90886d72-0026-468b-a7ca-4479d6830393`, `1f0727e2-2217-415c-ab22-74a484aecbc6` (ADR 0002 citations); `d34169ba-56b8-4489-9887-23b16e3d88ac` ("No weforge-commons record filed"); `bbdccf89-e441-4242-80c9-837189e7f1c6` and `3024bb61-2f8f-486c-8848-da8c6a0b9867` (the branch now sits in weforge-commons, `/var/home/core/src/weforge-commons`, once the operator's rename in Task 12 is done). Under Create the ecosystem planning repository: `360475dd-1bad-4053-a824-e28e7320ac2d` gains that the repository was made public as weforge-commons on `<date>` (see the new item); `91f07414-58d6-4a21-b071-987b483cacd1` says weforge-commons was retired as weforge-commons-attic on `<ATTIC_DATE>` and that issue b574f029 was removed before the repository went public. Any other current-fact node the search found gets the same treatment; history lines keep their words.
- [ ] **Step 3: Search after**: the same two searches. Expected: every remaining hit is history, a status line of a closed item, or the new item's own lines.

### Task 12: Evidence, closing and the host rename

**Files:**
- Create: `docs/evidence/2026-10-weforge-commons.md` (from the running notes)
- Test: `checks/check.py`

- [ ] **Step 1: Confirm every pointer moved**

```sh
for r in weforge weforge-infra weforge-method weforge-docket weforge-explorer gazette-works weforge-internal weforge-proposals weforge-work-attic weforge-commons; do
  git -C /var/home/core/src/$r fetch -q rad
  git -C /var/home/core/src/$r grep -n "private repository" rad/main -- ':!docs/adr' | grep z4AwmzGV2fgzyck7sCvy8cwNqeJpY
done; echo done
```

Expected: only `done`. (The old Commons' checkout is still at `/var/home/core/src/weforge-commons` until Step 5.) Every sub-issue shows `closed (solved)`.

- [ ] **Step 2: Write the evidence**

In the form of `docs/evidence/2026-10-ecosystem-repository.md`: one numbered step per part, each with its command and observed result: the deletion and the checks on each node (the phrase withheld), the attic (archived patch count, refiled issue, revision ID, `<ATTIC_DATE>`, patch), the docs patch, the audit (search terms, hits and judgments), `<REVISION>` and its acceptance, registration and seeding, each part's sub-issue, patch, merged commit and check, the outline nodes rewritten, and the host rename handed to the operator with its commands. It quotes nothing from the outline or the deleted issue.

- [ ] **Step 3: Check, commit, patch, merge**

Run: `python3 checks/check.py` (exit 0). In a fresh worktree from `rad/main`: `git commit -m "Record how WeForge Commons went public"`, then patch and ship.

- [ ] **Step 4: Close the home and the outline item**

`rad issue comment <HOME> -m "All parts done; evidence in docs/evidence/2026-10-weforge-commons.md on main at <commit>."` and `rad issue state --solved <HOME>`. In the outline: the item's status line says complete with the evidence path; the item is marked complete; its mirror is removed; the slot is refilled by the outline's rule (keeping one slot on visible work), with the choice written as a decision line under Execution priorities.

- [ ] **Step 5: Hand the operator the host rename**

The session renames nothing it runs in. Report this block, for the operator to run after this session ends and before any session starts in either directory:

```sh
set -eu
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
```

Expected last output: the checkout at `/var/home/core/src/weforge-commons` and each worktree (`nix-config-design` among them) under `/var/mnt/scratch/worktrees/weforge-commons/`. The next session started in weforge-commons confirms this and, if it was not done, does it before anything else.
