# Landmark Slugs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make a change's slug the one name that points at it in Git, in Radicle and in any record, put the rule where sessions act, and give every change in flight its slug.

**Architecture:** One home, this repository, worked by one session in the order the spec fixes. Phase A finishes the brainstorm's handover: the spec is approved and committed with this plan, and the home issue, which the brainstorm did not open, is opened. Phase B lands this repository's documents on the `landmark-slugs` branch and opens its patch. Phase C works the Method's part as a sub-issue and merges it. Phase D runs the retroactive pass the table below fixes. Phase E records the evidence, merges the home's patch and closes the home issue.

**Tech Stack:** Markdown; Radicle 1.10.3 (`rad issue open`, `rad issue label`, `rad issue edit`, `rad sync`); Git branches and worktrees at `/var/mnt/scratch/worktrees/<repository>/<name>`; Python 3 for `checks/check.py` here and in weforge-method; `superpowers:finishing-a-development-branch` and `weforge:ship` for patches; `ssh mani` to confirm a Radicle edit propagated.

**Spec:** `docs/superpowers/specs/2026-10-29-landmark-slugs-design.md`, beside this plan. Its Library section carries the design research: Khononov on one term with one meaning, Hewitt on names that do not false-advertise, Golding on a friendly name that may change only while nothing depends on it. For the retroactive pass this plan adds two readings:

- Neal Ford, Rebecca Parsons, Patrick Kua and Pramod Sadalage, *Building Evolutionary Architectures*, 2nd ed., 978-1-491-98636-3, `buildingevolutionaryarchitectures2ndedition.epub`, sha256 `c5ff5ad9…`, `OEBPS/ch06.html#idm45887149045424` "Shared Database Integration", the Expand/Contract pattern, read in full through its three options. With no integration points the rename is one step: add the new name, drop the old. With existing integrators both names are kept through a transition, and the old one goes once every integrator has moved. Applied: a local branch, a worktree and an unmerged file have no integrators, so the pass renames them outright; a branch pushed to Radicle, or a name an issue body cites, has, so the pass pushes the new name and edits the citing record before it deletes the old ref.
- Sam Newman, *Building Microservices*, 2nd ed., 9781492034025, `buildingmicroservices2ndedition.epub`, sha256 `b5de62e5…`, `OEBPS/ch05.html#a50-versioning` "Handling Change Between Microservices", "Avoiding Breaking Changes" and "Expansion Changes" read in full, and `OEBPS/ch05.html#idm45699529031600` "Coexist Incompatible Microservice Versions" read in full. Add new things and do not remove old ones; running two versions side by side costs more the longer it lasts. Applied: the slug is added to issues as a label and a body line beside ADR 0004's marks, which stay; where the pass keeps an old and a new branch name at once, it does so within one task, not across sessions.

## Global Constraints

- The word is "slug". No public document written by this change says "short name" for it.
- A slug is two or three words in kebab case, names the thing and not its state, ordinal or parent, and once in Git does not change. The slugs this plan assigns are in the table under "The retroactive pass".
- The slug's marks on an issue: the label, and the body line `Slug: <slug>`. On a sub-issue the body line follows the "Part of" line of ADR 0004; on a home issue it is the first line of the body.
- The sub-issue mark (ADR 0004): label `sub-issue` and the first body line `Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.`, `<HOME>` being the home issue's full ID.
- `python3 checks/check.py` passes at every commit of this repository: links resolve, each ADR keeps `# N. Title`, a `Date:` line before `## Status` and the four sections in order, and the README's Decisions table lists every record newest first with the first word of its Status section. The check reads every tracked Markdown file, this plan included, so a relative link here resolves or is written as a code span.
- ADR 0008 is `docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md`, title `# 8. A change's slug names it in every tool`, `Date: 2026-10-29`, Status `Accepted`.
- ADR 0007's amendment note has the form `Amended 2026-10-29 by [ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md): <what changed>.` and comes after `Accepted` in Status, so the check still reads `Accepted`.
- Documents follow the `weforge:documentation` skill: written for a reader who knows nothing of their history, rules stated positively, no authoring residue.
- Worktrees: this repository's is `/var/mnt/scratch/worktrees/weforge-commons/landmark-slugs`, branch `landmark-slugs` from `rad/main`; it exists and holds the spec at `3c6401f`. The Method's is `/var/mnt/scratch/worktrees/weforge-method/landmark-slugs`, created with `git fetch rad && git worktree add <path> -b landmark-slugs rad/main` from `/var/home/core/src/weforge-method`. A worktree branch pushes only to `HEAD:refs/patches` or `HEAD:refs/patches/<full patch id>`.
- Every patch opens with `superpowers:finishing-a-development-branch` and merges with `weforge:ship`. The Method's patch ends its description with `Resolves issue <sub-issue full id>.` Commit subjects are imperative sentences without a prefix.
- A Radicle issue edit replaces the whole description. Every `rad issue edit -d` in this plan reads the current body with `rad issue show <id>` into a scratch file, inserts the line there, and passes that file's content; the step then shows the issue again and confirms the body differs from the old one only by the added line.
- After every Radicle edit, `rad sync --announce` in that repository, and `ssh mani rad issue show <id> --repo <RID>` shows the edit before the step is done.
- Members' `main` as of this plan: weforge-commons `14f53b4`, weforge-method `b7f583a`, weforge `451da68`, weforge-infra `5630186`, gazette-works `35e217d`. Every line number here is as of that repository's commit.
- Keep running notes in the session's scratch directory, outside every repository, for the evidence in Task 14: each step's command, observed result, IDs and dates.

## Review Focus

- **An issue edit drops the body.** `rad issue edit -d` with the new line alone would replace the brief. Expected: the body after the edit is the body before plus one line. Pinned to the edit rule in Global Constraints, which every edit in Tasks 5, 6, 9 to 12 and 14 follows by diffing the shown body before and after.
- **A reader cannot tell the slug label from the `sub-issue` label.** Expected: every issue the pass labels also carries the `Slug:` body line, and `rad issue show` prints both. Pinned to the verification step of Tasks 10, 11 and 12.
- **The Method's check does not see the new answers.** The integration's check asserts only the answers listed in its `ANSWERS` table, so a new answer the table does not list is unchecked, and a phrase the table lists but the file lacks fails the check. Expected: the check lists each new answer with its phrases and passes. Pinned to Task 7, Steps 3 and 4.
- **ADR 0007's note moves its status.** A note before `Accepted` makes the README disagree with the record. Expected: the check passes after the note. Pinned to Task 4, Step 4.
- **A deleted Radicle branch ref comes back.** Another node still serves `refs/heads/babbie-cutover` and a later fetch restores it. Expected: after the push that deletes it and `rad sync --announce`, `ssh mani git --git-dir ~/.radicle/storage/z4UfkCMB1pmskpWMQUutj8yr7aLF3 for-each-ref | grep babbie-cutover` prints nothing. Pinned to Task 11, Step 6.

## The retroactive pass

Every change in flight in a member, with the slug this plan assigns, the Git names it has today and the issues it touches. The operator approves this table with the plan; a line marked "operator decides" is worked as the operator marks it, and left alone otherwise. A change in flight is one with an open patch, an open home issue carrying a brief, or a branch with commits in the last two weeks; an open issue nobody has brainstormed is not a change yet, and its slug is chosen when it is.

| Change | Repository | Slug | Git names today | Issues | Action |
| --- | --- | --- | --- | --- | --- |
| This change | weforge-commons | `landmark-slugs` | branch, worktree and spec stem agree | home issue: none yet; sub-issue in weforge-method: none yet | Task 2 opens the home issue; Task 6 opens the sub-issue; both labelled with the body line |
| The craft's public home | gazette-works, part in weforge-infra | `gazette-craft` | spec `2026-10-27-gazette-craft-design.md` and plan `2026-10-27-gazette-craft-expand.md` on `main`; branch `craft-contract`, two commits, not pushed, worktree `/var/mnt/scratch/worktrees/gazette-works/craft-contract`, plan `2026-10-29-gazette-craft-contract.md` on it | home `5d3a721058eca7d7db6362032ce1d7faef99c083`; sub-issue `fb8d7f9d9f68c429e5f770d286e3d892686afd3b` in weforge-infra | Task 10: label both with the body line; rename branch and worktree to `gazette-craft`; rename the plan on the branch to `2026-10-29-gazette-craft.md` with the `Slug:` line. Departs from the branch-wins rule: the branch names a step of the change, which a slug may not. Files on `main` keep their names |
| The babbie guest | weforge-infra | `babbie-guest` | spec `2026-10-24-babbie-guest-design.md` and plan `2026-10-28-babbie-guest.md` on branches `babbie-guest` (9 commits) and `babbie-cutover` (26 commits, containing all of `babbie-guest`), both pushed as `rad/babbie-guest` and `rad/babbie-cutover`, worktrees of both | none labelled; `a3401344bc106464e4f00cdcc17df8f6cf1c9c1e` cites "branch babbie-cutover" at its line 19 | Task 11, operator decides: the recommended option keeps one branch, `babbie-guest`, at `babbie-cutover`'s head, deletes the other ref, worktree and branch, edits the citing line and adds the `Slug:` header line to spec and plan. The alternative, two branches for one change, is what the rule forbids |
| Releases the Radicle way | weforge, part in weforge-infra | `radicle-releases` | spec `2026-10-26-radicle-releases-design.md` and plan `2026-10-26-radicle-releases.md` on `main`; patch `c3370ac5a24f38bcec86a8f561f8d57d02066491`, head `9a12989`, no local branch | `6f98ec79df6b0d1090f72baffd9f03f86988d380` in weforge, which the patch resolves; `b2e159ce60d72fb6da0cf810d5aaf3d4f0b833ef` in weforge-infra, the change's request there, without ADR 0004's marks | Task 12: label both with the body line; create local branch `radicle-releases` at the patch head so the next revision pushes from it. Whether `b2e159c` gets the sub-issue marks is outside this change |
| Nix on the workstations | weforge-infra | `workstation-nix` | plan `2026-10-28-workstation-nix.md` and evidence on `main`; branch `rad/workstation-nix`, 4 commits, last 2026-10-29 | none | nothing: the names agree and there is no issue to label |
| Task planning on Radicle issues | weforge | `task-planning` | patch `4b5da00820ad1bd0d437b411b152d82991dd0cf7`, open, last revised 2026-10-08; branch `task-planning-design`; spec `2026-10-01-task-planning-design.md` and plan `2026-10-01-task-planning-crate.md` on it | none | Task 13, operator decides whether it is in flight. If so: rename the branch to `task-planning`, the plan to `2026-10-01-task-planning.md`, add the `Slug:` line to both, and push a revision from the renamed branch. The branch name carries a state word, so the branch-wins rule yields |
| Robust versions | weforge | `robust-versions` | branch `robust-versions`, 24 commits, last 2026-10-12, no patch; spec and plan stems agree | its issue `152a02a` is closed | Task 13, operator decides. Likely superseded by `radicle-releases`. If in flight: add the `Slug:` line to spec and plan; nothing else |
| Gazette's daily edition | gazette-works | `daily-edition` | branch `daily-edition`, one commit of 2026-09-27, spec only | none | Task 13, operator decides. If in flight: the `Slug:` line; nothing else |
| Record minors | gazette-works | `record-minors` | branch `record-minors`, 2 commits of 2026-10-24, no spec, no patch | none | Task 13, operator decides. If in flight: nothing to rename; the slug is used when its issue, spec or patch appears |
| Delegation from the catalog | weforge-method | none yet | branch `delegation-from-the-catalog`, one commit of 2026-09-30, spec only; the Delegation answer in `working.md` has since covered it | none | Task 13, operator decides. Four words is too long for a slug; if in flight, the operator names it and the branch and spec are renamed as for `task-planning` |

Larger units with a record of their own: weforge-infra's `private-cloud-rebuild` (spec `2026-10-19-private-cloud-rebuild-design.md` on `main`) and `triskele-private-cloud` (its superseded predecessor). Neither has an open issue, so nothing is labelled; a record that refers to either from now on uses that slug. Finished changes keep their names, `public-planning` included.

Left alone, as residue of finished work and not changes in flight: weforge `field-test`; weforge-infra `rad/compute-pool`, `rad/following-main` and `rad/config-schema-rule`, whose specs and plans are on `main` and whose branches are behind it, and the merged `rad/gazette-guest-design`, `rad/rebuild-design` and `rad/seed-guest-design`; weforge-explorer `rad/landing-copy-1` and `rad/weforge-site`, whose patches merged; gazette-works `superpowers` and `backup/pre-rebuild-main-20260922`; weforge-method `recovery/*`, `design-and-specs`, `kelpie` and `worktree-radicle-issues`. Deleting residue is weforge-method's ADR 0011's business, not this change's.

Open issues nobody has brainstormed get no slug now: 8 in weforge, 5 in weforge-infra, 2 in weforge-method, 5 in weforge-docket, 1 in weforge-explorer, 11 in gazette-works, 1 in weforge-internal. The brainstorm that starts from one chooses its slug, as the rule says.

---

## Phase A: the handover

### Task 1: Approve the spec and commit this plan

**Files:**
- Modify: `docs/superpowers/specs/2026-10-29-landmark-slugs-design.md:3`
- Commit: the spec and this plan, on branch `landmark-slugs`, in the worktree

- [ ] **Step 1: Mark the spec approved**

Line 3 becomes `Date: 2026-10-29. Status: approved by the operator on 2026-10-29. Home: weforge-commons. Slug: \`landmark-slugs\`.`

- [ ] **Step 2: Run the check**

Run: `python3 checks/check.py`
Expected: exit 0, three `Validated` lines.

- [ ] **Step 3: Commit**

```bash
git add docs/superpowers/specs/2026-10-29-landmark-slugs-design.md docs/superpowers/plans/2026-10-29-landmark-slugs.md
git commit -m "Approve the slug design and plan its parts"
```

### Task 2: The home issue

**Files:**
- State: this repository's issues. `rad issue list` here shows none open.

**Interfaces:**
- Produces: `<HOME>`, the home issue's full ID, used by every later task.

- [ ] **Step 1: Write the body**

Into a scratch file, in order: `Slug: landmark-slugs` as the first line; the purpose, two sentences from the spec's Intent; the spec's path on branch `landmark-slugs` and this plan's; the working mode: one session works every part from this home; the parts, one line each with its state, in the spec's order: this repository's documents (open; `CONTRIBUTING.md`, ADR 0008, the note in ADR 0007, the README index, Tasks 3 to 5); weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), the integration's lines, the radicle skill, its ADR (open; sub-issue to be opened in Task 6); the retroactive pass, naming each member whose issues or branches it touches, gazette-works, weforge-infra and weforge, with the slugs the table assigns (open; Tasks 10 to 13); the evidence file `docs/evidence/2026-10-landmark-slugs.md` (open); then the completion condition from the spec's "Parts and order": `CONTRIBUTING.md` and ADR 0008 on `main` here, the Method's change on its `main`, and every change in flight that has an issue carrying its slug as label and body line.

- [ ] **Step 2: Open the issue**

```sh
rad issue open -t "A change's slug names it in every tool" -d "$(cat "$BODY")" --labels landmark-slugs
rad sync --announce
```

- [ ] **Step 3: Record `<HOME>`**

Run: `rad issue show <HOME> --header`
Expected: title, label `landmark-slugs`, status open, first body line `Slug: landmark-slugs`. Copy the full ID into the notes.

---

## Phase B: this repository's documents

### Task 3: `CONTRIBUTING.md` states the slug

**Files:**
- Modify: `CONTRIBUTING.md:70-84` (the sub-issue marks and the example), `CONTRIBUTING.md:201-206` (the short-name paragraph)
- Test: `checks/check.py`

**Interfaces:**
- Produces: the paragraph **A change has a slug.** in "Filing an issue here", which ADR 0008 and the Method's sub-issue link to by that heading's anchor `CONTRIBUTING.md#filing-an-issue-here`.

- [ ] **Step 1: Replace the short-name paragraph**

Lines 201–206 become the paragraph **A change has a slug.**, stating as the spec's "The rule" fixes: two or three words in kebab case that pair the change's subject with its point, as `public-planning` and `landmark-slugs` do, not an action with an object; one flat namespace across every member, with no prefix from any larger unit; chosen when the change is first named and at the latest in its brainstorm, which puts it on the home issue; anyone may open an issue without one; a larger unit with an issue or record of its own has a slug by the same rules, and an issue carries exactly one slug, that of the thing it is the issue of; where the slug appears: the branch and worktree name, the stem of the spec's and plan's filenames after the date, the `Slug:` line in the spec's header, the label on the home issue and every sub-issue, and the body line `Slug: <slug>` on each; a part worked in another member carries the change's slug; once in Git the slug does not change. The paragraph ends by naming `public-planning` as the change that introduced the convention and `landmark-slugs` as the one that made it the slug, and links `docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md` as ADR 0008.

- [ ] **Step 2: Add the body line to the sub-issue marks**

In lines 70–78 the list says a sub-issue carries three things: the label `sub-issue`, the first body line of ADR 0004, and, as the next item, the change's slug as a label and as a second body line `Slug: <slug>`. The example at lines 80–84 becomes two lines:

```text
Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full id>.
Slug: <slug>
```

- [ ] **Step 3: Run the check and search for the old term**

Run: `python3 checks/check.py && git grep -n -i 'short name' -- CONTRIBUTING.md AGENTS.md README.md docs/adr`
Expected: exit 0 from the check; the grep prints only ADR 0007's line 48, which Task 4 annotates.

- [ ] **Step 4: Commit**

```bash
git add CONTRIBUTING.md
git commit -m "State a change's slug in the contributor's conventions"
```

### Task 4: ADR 0008 and the note in ADR 0007

**Files:**
- Create: `docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md`
- Modify: `docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md:5-7` (Status), `:48-51` (the short-name paragraph)
- Modify: `README.md:75` (the Decisions table gains a first row)
- Test: `checks/check.py`

- [ ] **Step 1: Write ADR 0008**

Nygard's form, the four sections. Context: what `public-planning` gave a change and what every other change in flight was referred to by; the three library passages the spec's Library section cites, each with its book, identifier, file, checksum prefix and fragment as the spec gives them, and what each decides; the three approaches considered and why the operator chose the second. Decision: the rule as `CONTRIBUTING.md`'s paragraph states it, in the record's own words, including the timing, the flat namespace, the larger unit, the one-slug-per-issue rule, the places the slug appears, and that it does not change. Consequences: `CONTRIBUTING.md` states the rule for contributors and the sub-issue form carries the body line; the Method's Superpowers integration and `weforge:radicle` skill carry the operative lines, so a session in any member meets the rule without reading this repository; ADR 0007 is amended in the manner it established; every change in flight received its slug in the change that accepted this record, and finished work keeps its names.

- [ ] **Step 2: Annotate ADR 0007**

Status, after `Accepted`, gains the line `Amended 2026-10-29 by [ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md): the short name is the change's slug, which ADR 0008 defines and extends.` The paragraph at lines 48–51 gains, as its last sentence, `ADR 0008 names it the slug and says where else it appears.`

- [ ] **Step 3: Index the record**

The Decisions table gains, above the 0007 row, `| [0008](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md) | A change's slug names it in every tool | Accepted |`.

- [ ] **Step 4: Run the check**

Run: `python3 checks/check.py`
Expected: `Validated 8 decision records`, the links line, and `8 decision rows`.

- [ ] **Step 5: Commit**

```bash
git add docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md README.md
git commit -m "Record that a change's slug names it in every tool"
```

### Task 5: Open the home's patch

- [ ] **Step 1: Open the patch**

Use `superpowers:finishing-a-development-branch`, choosing the Radicle patch. Description: the purpose, the parts and that the patch is merged last, after the Method's part and the pass, with the evidence added as a revision. Record the patch ID in the notes. Do not ship it yet.

- [ ] **Step 2: Update the home issue**

Edit `<HOME>` so the documents part says "patch opened, `<patch id>`", under the edit rule in Global Constraints.

---

## Phase C: the Method's part

### Task 6: The sub-issue and the worktree

**Files:**
- State: weforge-method's issues; worktree `/var/mnt/scratch/worktrees/weforge-method/landmark-slugs`

**Interfaces:**
- Produces: `<SUB>`, the sub-issue's full ID; the worktree, in which Tasks 7 to 9 work.

- [ ] **Step 1: Open the sub-issue**

From `/var/home/core/src/weforge-method`:

```sh
rad issue open -t "Carry a change's slug in the integration's answers and the radicle skill" -d "$(cat "$BODY")" --labels sub-issue --labels landmark-slugs
rad sync --announce
```

`$BODY`'s first two lines are `Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.` and `Slug: landmark-slugs`. The rest states the local change in full, so that a reader who cannot read the home can work it: the files and lines of Tasks 7 and 8, the answers and phrases to add, the ADR to write, and the completion condition: the change merged to `main` and delivered as `docs/delivery.md` says. If `rad issue open` rejects the second `--labels`, pass `--labels sub-issue,landmark-slugs` and confirm both labels in the header.

- [ ] **Step 2: Create the worktree**

```sh
git fetch rad
git worktree add /var/mnt/scratch/worktrees/weforge-method/landmark-slugs -b landmark-slugs rad/main
```

Enter it with EnterWorktree. Run `python3 checks/check.py` there. Expected: exit 0, the five `Validated` lines.

- [ ] **Step 3: Update the home issue**

Edit `<HOME>` so the Method part names `<SUB>`.

### Task 7: The integration's answers

**Files:**
- Modify: `methodologies/superpowers/brainstorming.md`, `methodologies/superpowers/planning.md`, `methodologies/superpowers/working.md:17-25` (the Worktrees answer)
- Modify: `methodologies/superpowers/checks/check.py:27-48` (the `ANSWERS` table), `methodologies/superpowers/README.md:43-45` (the Answers column)
- Test: `python3 checks/check.py`

**Interfaces:**
- Produces: a `Slug` answer in `brainstorming.md` and in `planning.md`, and the Worktrees answer naming the slug; the phrases below, which `ANSWERS` asserts.

- [ ] **Step 1: Write the answers**

Each answer is one `- Label:` item in the file's list, in the file's voice. `brainstorming.md` gains `- Slug:` saying: the change's slug, two or three words in kebab case as weforge-commons' `CONTRIBUTING.md` defines, is chosen in the brainstorm when none was chosen before; the spec carries `Slug:` in its header, takes its filename stem from the slug and is committed on the branch named for the slug; the home issue gets the slug as a label and as the body line `Slug: <slug>`. `planning.md` gains `- Slug:` saying the plan's filename stem after the date is the slug from the spec's `Slug:` header line. The Worktrees answer in `working.md` gains the sentence: the worktree's name is the change's slug, read from the spec's `Slug:` header line or, when work starts from a sub-issue, from the issue's `Slug:` body line.

- [ ] **Step 2: Run the check to see it ignore the new answers**

Run: `python3 checks/check.py`
Expected: exit 0 with `Validated 10 answers`, which shows the new answers are not yet asserted.

- [ ] **Step 3: Assert the answers**

In `ANSWERS`: `brainstorming.md` gains `"Slug": ("kebab case", "`Slug:`", "stem", "branch named for", "label", "body line")`; `planning.md` gains `"Slug": ("stem", "`Slug:`")`; `working.md`'s `"Worktrees"` tuple gains `"the change's slug"` and `"`Slug:`"`. In the README's table the brainstorming and planning rows list `Slug` after `Design research`.

- [ ] **Step 4: Run the check**

Run: `python3 checks/check.py`
Expected: exit 0, `Validated 12 answers`. Then remove the word `stem` from `planning.md`'s answer, run again, expect a failure naming `planning.md: the Slug answer must say: stem`, and restore the word.

- [ ] **Step 5: Commit**

```bash
git add methodologies/superpowers
git commit -m "Carry a change's slug in the integration's answers"
```

### Task 8: The radicle skill, the roadmap and the Method's record

**Files:**
- Modify: `weforge/skills/radicle/SKILL.md:178-208` ("Sub-issues")
- Modify: `docs/roadmap.md:47-49` (the sub-issues bullet)
- Create: `docs/adr/0015-a-change-s-slug-names-it-in-every-tool.md`
- Test: `python3 checks/check.py`

- [ ] **Step 1: Extend the sub-issue section**

The `rad issue open` command at line 186 passes the slug as a second label; the description's first two lines are the "Part of" line and `Slug: <slug>`, the slug being the change's, read from the home issue; the paragraph after the block says a session that starts on a sub-issue reads the slug from that line and names its branch and worktree with it. The "Part of" line and the `sub-issue` label keep their meaning and their release rule.

- [ ] **Step 2: Extend the roadmap**

The sub-issues bullet at line 47 gains a sentence: a change's slug, as weforge-commons' `CONTRIBUTING.md` defines it, names its branch, worktree, spec, plan and issues, and the integration's answers and the radicle skill carry it.

- [ ] **Step 3: Write ADR 0015**

Title `# 15. A change's slug names it in every tool`, `Date: 2026-10-29`, Status `Proposed`, as ADR 0001's test and ADR 0014's form require. Context: ADR 0014 adopted the ecosystem's rule for sub-issues; the ecosystem's ADR 0008 now gives every change one slug, and a session in a member meets a rule only where the Method's instructions state it. Decision: the Superpowers integration's answers and the `weforge:radicle` skill carry the slug at the moments it applies, as Task 7 and Step 1 state, citing weforge-commons ADR 0008 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, `docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md`). Consequences: a session names its branch and worktree without reading weforge-commons; the integration's check asserts the answers.

- [ ] **Step 4: Run the check**

Run: `python3 checks/check.py`
Expected: exit 0, the five `Validated` lines with the link count raised.

- [ ] **Step 5: Commit**

```bash
git add weforge/skills/radicle/SKILL.md docs/roadmap.md docs/adr/0015-a-change-s-slug-names-it-in-every-tool.md
git commit -m "Give a sub-issue its change's slug and record the decision"
```

### Task 9: Merge the Method's part

- [ ] **Step 1: Open the patch**

Use `superpowers:finishing-a-development-branch`, choosing the Radicle patch, with the Method's `finishing.md` answers. The description ends `Resolves issue <SUB>.`

- [ ] **Step 2: Ship it**

Use `weforge:ship` with the Method's `ship.md` answers. Expected: the patch merged by fast-forward, `<SUB>` solved, delivery as `docs/delivery.md` describes or ship's report of where it stopped. Record the merged commit.

- [ ] **Step 3: Confirm the loader reads it**

Run: `diff -r /var/home/core/src/weforge-method/methodologies/superpowers /var/lib/orca/.local/share/weforge/method/methodologies/superpowers`
Expected: no output once delivery's refresh has run; otherwise record that the hourly refresh is pending.

- [ ] **Step 4: Update the home issue**

Edit `<HOME>` so the Method part is done, with the merged commit.

---

## Phase D: the retroactive pass

Each task below works one line of the table. Every issue edit follows the edit rule in Global Constraints, and every task ends with `rad sync --announce` and the mani readback.

### Task 10: `gazette-craft`

**Files:**
- State: gazette-works issue `5d3a721058eca7d7db6362032ce1d7faef99c083`; weforge-infra issue `fb8d7f9d9f68c429e5f770d286e3d892686afd3b`
- Rename: branch `craft-contract` and its worktree; `docs/superpowers/plans/2026-10-29-gazette-craft-contract.md` on it

- [ ] **Step 1: Label and mark the home issue**

From `/var/home/core/src/gazette-works`: `rad issue label 5d3a721058eca7d7db6362032ce1d7faef99c083 --add gazette-craft`, then edit the description so `Slug: gazette-craft` is its first line.

- [ ] **Step 2: Label and mark the sub-issue**

From `/var/home/core/src/weforge-infra`: `rad issue label fb8d7f9d9f68c429e5f770d286e3d892686afd3b --add gazette-craft`, then edit the description so `Slug: gazette-craft` follows the "Part of" line.

- [ ] **Step 3: Rename the branch, the worktree and the plan**

From `/var/home/core/src/gazette-works`:

```sh
git branch -m craft-contract gazette-craft
git worktree move /var/mnt/scratch/worktrees/gazette-works/craft-contract /var/mnt/scratch/worktrees/gazette-works/gazette-craft
```

In the moved worktree: `git mv docs/superpowers/plans/2026-10-29-gazette-craft-contract.md docs/superpowers/plans/2026-10-29-gazette-craft.md`, and after the plan's `**Spec:**` line add the line `**Slug:** \`gazette-craft\``. Commit: `git commit -am "Name the contract step's plan by the change's slug"`.

- [ ] **Step 4: Verify**

Run: `git worktree list && git -C /var/mnt/scratch/worktrees/gazette-works/gazette-craft log --oneline -1 && rad issue show 5d3a721058eca7d7db6362032ce1d7faef99c083 --header`
Expected: the worktree at its new path on branch `gazette-craft`; the issue header shows label `gazette-craft` and the first body line `Slug: gazette-craft`. Then the same header check on the sub-issue from weforge-infra, and the mani readback of both.

### Task 11: `babbie-guest`

Worked as the operator marked the table. The steps below are the recommended option.

**Files:**
- Rename: branch `babbie-cutover` to `babbie-guest` in weforge-infra; worktrees `/var/mnt/scratch/worktrees/weforge-infra/babbie-guest` and `.../babbie-cutover`
- Modify: on the branch, `docs/superpowers/specs/2026-10-24-babbie-guest-design.md` and `docs/superpowers/plans/2026-10-28-babbie-guest.md` (a `Slug:` header line each)
- State: issue `a3401344bc106464e4f00cdcc17df8f6cf1c9c1e`, line 19

- [ ] **Step 1: Confirm the containment**

Run: `git -C /var/home/core/src/weforge-infra log --oneline babbie-cutover..babbie-guest`
Expected: no output. If any commit prints, stop and report: the option assumed `babbie-guest` is wholly in `babbie-cutover`.

- [ ] **Step 2: Remove the design branch's worktree and branch**

```sh
git worktree remove /var/mnt/scratch/worktrees/weforge-infra/babbie-guest
git branch -D babbie-guest
```

`git worktree remove` refuses a worktree with uncommitted changes; if it refuses, stop and report what the worktree holds.

- [ ] **Step 3: Rename the branch and move its worktree**

```sh
git branch -m babbie-cutover babbie-guest
git worktree move /var/mnt/scratch/worktrees/weforge-infra/babbie-cutover /var/mnt/scratch/worktrees/weforge-infra/babbie-guest
```

- [ ] **Step 4: Add the header lines and commit**

In the moved worktree, the spec gains `Slug: \`babbie-guest\`` as a line of its own after its title's first paragraph, and the plan gains `**Slug:** \`babbie-guest\`` after its `**Spec:**` line. Commit: `git commit -am "Carry the slug in the babbie guest's spec and plan"`.

- [ ] **Step 5: Push the new name, then delete the old ref**

```sh
git push rad babbie-guest:refs/heads/babbie-guest
git push rad :refs/heads/babbie-cutover
rad sync --announce
```

The first push fast-forwards `rad/babbie-guest`, which the old branch's head is an ancestor of.

- [ ] **Step 6: Edit the citing issue and verify**

Edit `a3401344bc106464e4f00cdcc17df8f6cf1c9c1e` so line 19 says `on branch babbie-guest`. Then run: `git fetch rad --prune && git branch -a | grep babbie` and `ssh mani git --git-dir ~/.radicle/storage/z4UfkCMB1pmskpWMQUutj8yr7aLF3 for-each-ref | grep babbie`.
Expected: locally `babbie-guest` and `rad/babbie-guest` only; on mani no `babbie-cutover` ref. If mani still serves it, delete it there with the same push from mani's checkout and record the step.

### Task 12: `radicle-releases`

**Files:**
- State: weforge issue `6f98ec79df6b0d1090f72baffd9f03f86988d380`; weforge-infra issue `b2e159ce60d72fb6da0cf810d5aaf3d4f0b833ef`
- Create: local branch `radicle-releases` in `/var/home/core/src/weforge`

- [ ] **Step 1: Label and mark both issues**

In weforge: `rad issue label 6f98ec79df6b0d1090f72baffd9f03f86988d380 --add radicle-releases`, then the edit adding `Slug: radicle-releases` as the first body line. In weforge-infra: the same for `b2e159ce60d72fb6da0cf810d5aaf3d4f0b833ef`.

- [ ] **Step 2: Give the patch its branch**

```sh
git -C /var/home/core/src/weforge fetch rad
git -C /var/home/core/src/weforge branch radicle-releases rad/patches/c3370ac5a24f38bcec86a8f561f8d57d02066491
```

- [ ] **Step 3: Verify**

Run: `git -C /var/home/core/src/weforge rev-parse --short radicle-releases` and both issue headers.
Expected: `9a12989`; each header shows the label and the `Slug:` line; the mani readback agrees.

### Task 13: The lines the operator decides

For each of `task-planning`, `robust-versions`, `daily-edition`, `record-minors` and the Method's delegation branch, do what the approved table's Action column says for the operator's marking, in the step style of Tasks 10 and 11: a `git branch -m` for a branch, a `git mv` and a `Slug:` header line for an unmerged spec or plan, one commit per branch, and for `task-planning` a patch revision pushed to `HEAD:refs/patches/4b5da00820ad1bd0d437b411b152d82991dd0cf7` from the renamed branch. A line the operator left unmarked is left alone, and the evidence says so.

- [ ] **Step 1: Work the marked lines**

- [ ] **Step 2: Verify**

Run, in each touched repository: `git branch -a` and `git log --oneline -1 <branch>`.
Expected: the branch under its slug, its last commit the rename.

---

## Phase E: the evidence and the merge

### Task 14: Evidence, merge, close

**Files:**
- Create: `docs/evidence/2026-10-landmark-slugs.md` in the worktree
- Test: `checks/check.py`

- [ ] **Step 1: Write the evidence**

In the form of `docs/evidence/2026-10-public-planning.md`: a heading, the paragraph naming the spec, the plan, ADR 0008 and `<HOME>`; one section per task, with the commands, IDs, commits and dates from the notes; the retroactive table as applied, one row per change with what was done, including the lines left alone and why; the Method's merged commit and whether delivery's refresh had run.

- [ ] **Step 2: Run the check and commit**

Run: `python3 checks/check.py`
Expected: exit 0.

```bash
git add docs/evidence/2026-10-landmark-slugs.md
git commit -m "Record how every change in flight received its slug"
```

- [ ] **Step 3: Revise and ship the home's patch**

Push `HEAD:refs/patches/<patch id>` as a revision, then use `weforge:ship`. Expected: merged by fast-forward to `main` here, and `python3 checks/check.py` passing on `main`.

- [ ] **Step 4: Close the home issue**

Check `<HOME>`'s parts: every one done, the Method's part merged, each labelled issue carrying its slug. Edit the issue so every part reads done, then `rad issue state --closed <HOME>` and `rad sync --announce`. Expected: `rad issue show <HOME> --header` reads `closed (solved)`, and mani agrees.
