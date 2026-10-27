# Ecosystem Planning Repository Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the WeForge ecosystem its own private Radicle repository, weforge-ecosystem, holding the ecosystem ADR series, the members list and the planning description; home this project there; and land its parts in every member repository, in the two retired repositories and in the operator's outline.

**Architecture:** Three phases. Phase A builds weforge-ecosystem itself (identity, checks, five ADRs, the ecosystem seat's instructions, planning description, README) and merges it as one patch, because every sub-issue points at those records. Phase B opens the home issue and one labelled sub-issue per repository, then works each part from the home as a patch in that repository: weforge, weforge-method, docket, the other members' pointers, weforge-commons, and the two retirements. Phase C harvests weforge-work's ledger, edits the outline, records the evidence and closes the home issue last, as ADR 0003 requires.

**Tech Stack:** Markdown; Radicle 1.10 (`rad`); Python 3 for the repository check (no dependencies, the form weforge-method's `checks/check.py` uses); Rust for the docket part (`cargo`, `CARGO_BUILD_JOBS=2`); the Dotflowy tools for the outline; WeForge Method's `weforge:radicle` and `weforge:ship` skills for patches.

**Spec:** `docs/superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md`, beside this plan.

## Global Constraints

- The repository is **private**, named `weforge-ecosystem`, with the three-delegate set weforge uses: babbie `did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`, mani `did:key:z6MkjhPJfa5NTXyCzafzYns8BgQVois3BDxjPm8oJhbduf5F`, oreb `did:key:z6MkvmyaPn1RRY3T2CcRxRWQjCgkapnVbQSdyzKRpAiMZgjh`, threshold 1.
- ADRs are Nygard's form in Markdown, named `NNNN-kebab-title.md`, numbers never reused, superseded records kept and marked. Sections in order: title `# N. Title`, `Date: YYYY-MM-DD`, `## Status`, `## Context`, `## Decision`, `## Consequences`.
- The first five records are fixed: 0001 where ecosystem decisions live; 0002 a service follows its trunk when four tests hold (moved, text and date `2026-10-26` unchanged); 0003 one home repository per change; 0004 the sub-issue convention; 0005 a change is activated from the ecosystem seat.
- The ecosystem seat is the role of a session started in weforge-ecosystem to move the roadmap along, named by its repository as every seat is. Its instructions live in this repository's `AGENTS.md` only, make no distinction between a person and an agent, point at the outline's branch "How we use this outline" without restating it, and never go into the Method.
- The sub-issue mark is the Radicle label `sub-issue` plus the first body line `Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full id>.` where `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` is the RID Task 1 records and `<full id>` the home issue's full ID.
- The member pointer sentence, identical in every member's `AGENTS.md`: "Decisions that bind more than one WeForge repository are recorded in weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository; a change that touches such a decision cites the record there or proposes one."
- Nothing from the outline's branch "How we use this outline" (focus slots, refill rule, GTD mechanics) is written into the repository. The Method's text never names the outline.
- Both retired repositories' READMEs name weforge-ecosystem as a private repository and do not describe what is in it. (The spec calls both public; `rad ls` shows weforge-work as private. The same wording is used in both regardless.)
- Nothing in weforge-ecosystem is published; no delegate, allow-list entry or remote is added beyond the three delegates.
- Documentation follows the `weforge:documentation` skill: each document regenerated whole for a reader who knows nothing of its history, no authoring residue, links that resolve.
- Every task in another repository is a Radicle patch to that repository's default branch whose description says `Resolves issue <sub-issue id>.`, opened with `superpowers:finishing-a-development-branch` and merged with `weforge:ship`, in a worktree the Method's workspace configuration names. Commit subjects are imperative sentences without a prefix.

## Review Focus

- **A `sub-issue` label added after Docket has already triaged the issue.** Docket must not implement it that night; the record stays and nothing runs. Test pinned to Task 10.
- **`rad cob show` output with no `labels` key.** Docket's issue parser must treat it as no labels rather than fail. Test pinned to Task 10.
- **A record for a labelled issue whose label is then removed.** The removal is an operation by another identity, so the triage is invalidated and the issue is triaged afresh; a labelled issue that never had a record gets one. Test pinned to Task 10.
- **An ADR added without an index row, or a numbering gap.** The repository check must fail. Test pinned to Task 2.
- **An outside reader of a public member who follows the pointer.** The sentence must say the repository is private, so the reader is not sent to a 404. Pinned by the Global Constraints copy and checked by grep in Tasks 8, 9, 10 and 11.

---

## Phase A: the repository

### Task 1: Create the Radicle identity

**Files:**
- No tracked file changes. State: the Radicle identity of `/var/home/core/src/weforge-ecosystem`.

**Interfaces:**
- Produces: `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, the repository's Radicle ID, used verbatim by every later task. Write it into the plan's Global Constraints in place of `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` once known (that edit lands with Task 2's commit).

- [ ] **Step 1: Confirm the checkout is a Git repository with one commit and no Radicle identity**

Run: `cd /var/home/core/src/weforge-ecosystem && git log --oneline && rad . 2>&1`
Expected: one commit `7ef5699 initial commit`; `rad .` reports "not a Radicle repository".

- [ ] **Step 2: Initialise the private repository**

```sh
cd /var/home/core/src/weforge-ecosystem
rad init --private --name weforge-ecosystem --default-branch main --no-confirm \
  --description "Private planning home of the WeForge ecosystem: its decision records, members and planning description"
```

The seed registry rejects private repositories, so `weforge init` is not used; the repository is replicated by the delegates' own nodes, as weforge-internal is.

- [ ] **Step 3: Add the two workstation delegates**

```sh
rad id update --title "Add the workstation delegates" \
  --description "The ecosystem's record must not depend on one host; the delegate set matches weforge." \
  --delegate did:key:z6MkjhPJfa5NTXyCzafzYns8BgQVois3BDxjPm8oJhbduf5F \
  --delegate did:key:z6MkvmyaPn1RRY3T2CcRxRWQjCgkapnVbQSdyzKRpAiMZgjh \
  --threshold 1 --no-confirm
```

babbie is the sole delegate at this point, so its signature accepts the revision.

- [ ] **Step 4: Verify the identity**

Run: `rad inspect --identity | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["visibility"], len(d["delegates"]), d["threshold"])'` and `rad .`
Expected: `{'type': 'private'} 3 1`, and `rad .` prints the RID. Record the RID as `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`.

- [ ] **Step 5: Ask the operator to seed the repository on mani and oreb**

Report: "Run `rad seed rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` on mani and on oreb." This is the operator's act; the plan does not wait on it. Record the request in the evidence file in Task 15.

### Task 2: Skeleton, Method connection and the repository check

**Files:**
- Create: `.weforge/method.toml`, `AGENTS.md`, `CLAUDE.md`, `checks/check.py`
- Commit (already present, untracked): `docs/superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md`, `docs/superpowers/plans/2026-10-27-ecosystem-planning-repository.md` (this file)
- Modify: `README.md` (placeholder heading only; Task 6 writes it)

**Interfaces:**
- Produces: `python3 checks/check.py`, the repository's only check. It validates relative Markdown links across tracked `.md` files; `docs/adr/` file names `^\d{4}-[a-z0-9-]+\.md$` numbered `0001` upward with no gap; each ADR's heading `# N. Title` with N equal to its file number, a `Date: YYYY-MM-DD` line, and the sections `## Status`, `## Context`, `## Decision`, `## Consequences` in that order; the README's ADR table listing every ADR, newest first, with each row's status equal to the first word of the ADR's Status section; and every row of the README's Members, Not members, Dormant and Retired tables carrying a `rad:z` ID. It prints one `Validated …` line per check and exits non-zero on the first assertion failure.

- [ ] **Step 1: Write the check**

Write `checks/check.py` in the form of weforge-method's `checks/check.py` (`documents()` from `git ls-files`, a `LINK` regex, assertions with messages) with the functions `check_links()`, `check_adrs()` and `check_readme()` and a `__main__` that runs all three. The README tables are found by their `## Members`, `## Not members`, `## Dormant`, `## Retired` and `## Decisions` headings; a table row is a line starting with `|` after the header separator.

- [ ] **Step 2: Run the check to see it fail on the empty repository**

Run: `python3 checks/check.py`
Expected: AssertionError naming `docs/adr` as missing (or no ADRs), exit 1.

- [ ] **Step 3: Pin the RID in the plan**

The spec and this plan already sit in `docs/superpowers/`. Replace `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` throughout this plan with the RID from Task 1.

- [ ] **Step 4: Connect to WeForge Method**

`.weforge/method.toml` holds exactly `methodology = "superpowers"`. `CLAUDE.md` holds exactly `@AGENTS.md`. `AGENTS.md` is "# Project instructions" followed by: one paragraph saying what the repository is (the ecosystem's planning home: decision records in `docs/adr/`, the members list in `README.md`, how WeForge plans in `docs/planning.md`, and the seat from which a change is activated) and that a change here is good when a session in any member repository can find the rule that binds it; the pointer sentence from Global Constraints in its own paragraph, since this repository is a member too; the line `Checks: python3 checks/check.py`; `Delivery: Radicle patches to main. A change is done once its patch is merged to main.`; the section `## The ecosystem seat` (next step); and the `## WeForge Method` section exactly as weforge-method's `loader/README.md` gives it.

- [ ] **Step 4a: Write the section "The ecosystem seat"**

Written from the spec's section of the same name, for the session reading it at the moment it starts here. It states, in this order: that where a session starts decides what it reads, so a session started here sits in the ecosystem seat and reads nothing of any member; that two kinds of session start here, a change homed here (worked as any member change, the stages below not applying) and a seat session, and how to tell which one this is (the request names an item of the roadmap, or a change to this repository); that the roadmap is the operator's outline, whose branch "How we use this outline" the session reads before writing there and whose rules bind it; then the five stages as the spec gives them, each with where its session starts and what it hands over: shaping (in the outline), filling a slot (fill by the outline's rule, write the home in the item's first line and the handover brief in its working branch, stop; propose, do not take), brainstorming (start here from the brief; run `superpowers:brainstorming` under the Method; write the approved spec into the home's checkout beside this one on a branch named for the change, or here when the home does not exist yet; rewrite the status and decision lines; end without starting planning), planning and execution (a fresh session in the home, on the branch), closing (ADR 0003; release the slot). Last, one paragraph with the reason for the session boundary at the spec, and that this instruction takes precedence over the Method's integration for sessions started here and nowhere else. Cite `docs/adr/0005-a-change-is-activated-from-the-ecosystem-seat.md`. No distinction between a person and an agent anywhere in it.

- [ ] **Step 5: Give README.md a heading so links resolve**

`README.md` holds `# weforge-ecosystem` and one sentence: the repository is being set up; Task 6 writes it.

- [ ] **Step 6: Run the check and commit**

Run: `python3 checks/check.py`
Expected: still fails, now only on `docs/adr` having no records (links validate; README tables absent is reported after ADRs). Adjust the check order so links are validated first and the failure names `docs/adr`.

```bash
git checkout -b ecosystem-repository
git add .weforge AGENTS.md CLAUDE.md checks docs README.md
git commit -m "Connect the repository to WeForge Method and add its check"
```

### Task 3: ADR 0001 and ADR 0002

**Files:**
- Create: `docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md`, `docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md`
- Test: `checks/check.py`

**Interfaces:**
- Produces: the two records Task 8's weforge edits link to by file name.

- [ ] **Step 1: Write ADR 0001**

Title `# 1. Ecosystem decisions live in weforge-ecosystem`, `Date: 2026-10-27`, Status `Accepted`. Context: from the spec's Intent (weforge's `docs/adr/` was lent to the ecosystem by weforge ADR 0001 and is a code repository's own; weforge-work and weforge-proposals were each more formal than the planning the operator does; the outline is the planning surface and stays private; private planning and public commons are different things). Decision, each as its own sentence: decisions that bind more than one WeForge repository are recorded as ADRs in `docs/adr/` of this repository in Nygard's form, numbered and never reused, superseded records kept and marked; the repository is private because the operator's planning of WeForge is intertwined with planning that is nobody else's business; each repository keeps its own series for decisions contained in it, and WeForge Method's series continues for the Method; a convention WeForge publishes goes to a public commons, separate from this repository, when there is one; this record supersedes weforge ADR 0001 (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, `docs/adr/0001-record-ecosystem-decisions.md`). Consequences: a member cites or proposes a record here; the pointer sentence in every member's `AGENTS.md`; an ADR whose decision binds outside contributors names in its Consequences the public documents that must state the rule, and updating them is a part of the change that accepts it; the README's index lists every record newest first. Write the alternatives from the spec's Approaches considered into Context.

- [ ] **Step 2: Write ADR 0002 as a moved copy**

Copy `/var/home/core/src/weforge/docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md` verbatim. Change only the Status section, which becomes:

```
Accepted

First recorded as weforge ADR 0002 (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`,
`docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md`) on
2026-10-26 and moved here on 2026-10-27 under ADR 0001, keeping its number. The
weforge copy stays in place, marked moved and still in force, because weforge is
public and the rule is one outsiders may read.
```

- [ ] **Step 3: Verify the moved text is unchanged apart from Status**

Run: `diff <(sed '/^## Status/,/^## Context/d' /var/home/core/src/weforge/docs/adr/0002-*.md) <(sed '/^## Status/,/^## Context/d' docs/adr/0002-*.md)`
Expected: no output.

- [ ] **Step 4: Run the check and commit**

Run: `python3 checks/check.py`
Expected: ADR checks pass for 0001 and 0002; the README index check fails (no `## Decisions` table yet).

```bash
git add docs/adr
git commit -m "Record where ecosystem decisions live and move the trunk rule here"
```

### Task 4: ADR 0003, ADR 0004 and ADR 0005

**Files:**
- Create: `docs/adr/0003-one-home-repository-per-change.md`, `docs/adr/0004-a-sub-issue-is-worked-from-its-home.md`, `docs/adr/0005-a-change-is-activated-from-the-ecosystem-seat.md`
- Test: `checks/check.py`

**Interfaces:**
- Produces: the three records that the Method's radicle skill (Task 9), Docket's documentation (Task 10), `docs/planning.md` (Task 5) and the seat section of `AGENTS.md` (Task 2) cite by file name.

- [ ] **Step 1: Write ADR 0003**

Title `# 3. One home repository per change`, `Date: 2026-10-27`, Status `Accepted`. Context: a change that spans repositories has had no centre, so two sessions could each believe their repository is it; Newman's two modes for a cross-cutting change (one team submitting changes to others' services, or asking those teams), painful and exceptional, cited as in the spec's Library section. Decision, from the spec's "One home per change": every piece of work that leaves planning for the Git workflow has exactly one home repository, chosen before any session starts; routing is explicit at two points, when the item enters the focus of whoever plans and inside the brainstorm, and a changed home is written back where the planning lives; the home is the repository where most of the change lands, or this repository when the subject is the ecosystem itself (a release that sequences every component, a convention every member adopts, a migration touching all of them); the home holds the spec, the plan, the evidence and the home issue listing the parts, their order and each one's state; each other repository holds one request issue, labelled a sub-issue, whose body states the repository-local change and its completion in full; whether one session works the parts from the home or each repository's session takes its own is decided per change in the home issue; whoever closes the last part checks the home's listed parts and its completion condition with evidence recorded, and only then closes the home. Consequences: a member's checks prove the part, not the change; a home issue moved by the brainstorm is closed as routed to the new home issue or, when its repository still has a part, relabelled a sub-issue of it.

- [ ] **Step 2: Write ADR 0004**

Title `# 4. A sub-issue is worked from its home`, `Date: 2026-10-27`, Status `Accepted`. Context: Radicle issues have a title, a body and free-text labels, and no parent relation; a reader of the issue list and an agent parsing one issue must both see the mark; Docket's node has no access to this private repository, so the rule must not require reading the home. Decision: a home issue carries no mark; a sub-issue carries the Radicle label `sub-issue` and the first body line in the form fixed in Global Constraints; an issue labelled `sub-issue` is never started on its own: a session working the change reads the home first and works the part as the home directs, and an unattended loop skips it entirely; the home releases a part by removing the label, and the "Part of" line stays; the label is a state, present meaning the home is working it and absent meaning the repository is. Consequences: this decision binds outside contributors who file or take issues in public members, so the public documents that must state the rule are the `weforge:radicle` skill in WeForge Method and Docket's `docs/operations.md`; updating them is a part of this change (Tasks 9 and 10).

- [ ] **Step 3: Write ADR 0005**

Title `# 5. A change is activated from the ecosystem seat`, `Date: 2026-10-27`, Status `Accepted`. Context: a session's instructions come from where it starts (the harnesses load the working directory's `AGENTS.md`, the Method's route finds the selection from there); routing happens inside the brainstorm, so the brainstorm must start where a change may be split or its home moved, and a session started in a member cannot do either; Superpowers assumes a person carrying context between stages, while WeForge's sessions are often workers carrying nothing; the Method's Superpowers integration gives no answer on sessions by design. Decision: the role of a session started in weforge-ecosystem to move the roadmap along is the ecosystem seat, named by its repository; a seat session fills an open focus slot, writes the home in the item's first line and a handover brief, and stops; the brainstorm starts in the seat from the brief, writes the approved spec into the home on a branch named for the change (or here when the home does not exist yet), rewrites the outline's status and decision lines, and ends without starting planning; planning and execution start fresh in the home on that branch; the session boundary at the approved spec is a project instruction of weforge-ecosystem, applying to sessions started there and nowhere else. Consequences: the instructions live in this repository's `AGENTS.md` and make no distinction between a person and an agent; the Method's overlay is unchanged, and taking the session rule into it for every project is a later Method decision; a member's reader learns from `docs/planning.md` that a change arrives as a branch holding a spec or as a sub-issue.

- [ ] **Step 4: Run the check and commit**

Run: `python3 checks/check.py`
Expected: five ADRs validate; only the README checks fail.

```bash
git add docs/adr
git commit -m "Record the home rule, the sub-issue convention and the ecosystem seat"
```

### Task 5: The planning description

**Files:**
- Create: `docs/planning.md`

**Interfaces:**
- Produces: `docs/planning.md`, which `AGENTS.md` and `README.md` link, and whose "Filing an issue here" section the home issue's body (Task 7) follows.

- [ ] **Step 1: Write `docs/planning.md`**

Title `# How WeForge plans`. For a reader who works in a member repository. Sections, each a few paragraphs: **Where planning happens** (in the operator's outline, read and written by the operator and the operator's agents; the outline is WeForge's instance of "where the planning lives" that WeForge Method's routing step refers to; nothing in Git mirrors it, and status lives there as one line with a link while the execution record lives in Git); **One home per change** (the rule of ADR 0003 in the reader's terms: how the home is chosen, what it holds, what a request issue in another repository holds, who works it, who closes); **Home issues and sub-issues** (ADR 0004: the label, the body line with its exact form, what an agent does on meeting the label, how a part is released); **Where decisions are recorded** (ecosystem decisions here, repository decisions in that repository's `docs/adr/`, the Method's in its own; how to cite; the public-documents consequence for a rule that binds outsiders); **How a change arrives** (one paragraph: a change is activated from the ecosystem seat, ADR 0005, and reaches a member as a branch holding its spec, which a fresh session in that member plans and executes, or as a sub-issue of a change homed elsewhere); **Filing an issue here** (the work of this repository: an ADR to draft, a member to add, a convention to change; the inbox for a report with no obvious home, resolved by routing: a new issue in the repository where the fix lands and a closing comment here naming it). It does not describe focus slots, the refill rule or GTD mechanics.

- [ ] **Step 2: Run the check and commit**

Run: `python3 checks/check.py`
Expected: links validate; README checks still fail.

```bash
git add docs/planning.md
git commit -m "Describe how WeForge plans for whoever works in a member"
```

### Task 6: README, patch and merge

**Files:**
- Modify: `README.md`
- Test: `checks/check.py`

**Interfaces:**
- Produces: the README's tables in the form `checks/check.py` validates. The Phase A patch, merged on `main`, which every sub-issue points at.

- [ ] **Step 1: Write README.md**

`# weforge-ecosystem`. Opening paragraph: what the repository is (the private planning home of the WeForge ecosystem: the decision records that bind more than one repository, the list of members, how WeForge plans, and the seat from which a change is activated), who reads it (the operator and the agents working in any member), and where to go next (`docs/planning.md`, `docs/adr/`). Then these sections, each a table with the columns `Repository | Role | RID`, except Decisions:

- `## Members`: weforge `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr` (the `weforge` command and the seed's programs), weforge-infra `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3` (declared hosts), weforge-method `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` (development methodologies), docket `rad:z4De6Hp2tRvKbzFq85uyybQucNnii` (the nightly issue loop), weforge-explorer `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy` (weforge.build and the Explorer), gazette-works `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` (the newspaper's works), weforge-internal `rad:z3dAKigw9d31yebBYECBqDH7nDHEc` (the private work of running WeForge), weforge-ecosystem `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` (this repository). Preceded by the membership rule from the spec: a Radicle repository WeForge's delegates own in which agents develop under the ecosystem's rules; the rule, not the list, decides.
- `## Not members`: the `gazette` record (a product Gazette's key writes, not a repository agents develop in; RID from `rad ls`), vane (not a Radicle repository yet; joins when it becomes one; row carries `rad:` with "none yet"; adjust the check to accept that one cell), weforge-speckit-weforge `rad:z4RxmYmq46bwrPmXYMhtMxAx4e8QB` (not known to be live; Task 13 reports).
- `## Dormant`: weforge-commons `rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c`, public, dormant since 2026-09-24, WeForge's first attempt at a public commons and the place conventions are published when WeForge needs one again; not the planning home.
- `## Retired`: columns `Repository | Retired | Replaced by | RID`: weforge-ops 2026-10-22 → weforge-infra, `rad:z3ndq6bqb61mu7hUwfwFjZDZNJEJb`; weforge (the earlier private repository) → weforge `rad:zyT4…`, `rad:z3fE3U8LRdvp5L7T6Kt6Ai4JBiMc2`, date from its last commit; weforge-proposals 2026-10-27 → weforge-ecosystem, `rad:z4W72hnr2d1xZ7k1cN7RGWYywep9k`; weforge-work 2026-10-27 → weforge-ecosystem, `rad:z5FC16HK8tZVyRCmuugFxsAwsUiU`.
- `## Decisions`: one sentence (every non-draft record, newest first, titles stating the decision), then the table `ADR | Title | Status` with rows 0005, 0004, 0003, 0002, 0001, each ADR cell a link to the file.

- [ ] **Step 2: Run the check**

Run: `python3 checks/check.py`
Expected: three `Validated …` lines, exit 0.

- [ ] **Step 3: Commit, open the patch and merge it**

```bash
git add README.md checks/check.py
git commit -m "Describe the repository, list the members and index the decisions"
```

Use `superpowers:finishing-a-development-branch` to open the patch and `weforge:ship` to merge it to `main`. Record the patch ID and merged commit for the evidence file.

- [ ] **Step 4: Verify main holds the records**

Run: `git fetch rad && git ls-tree --name-only rad/main docs/adr`
Expected: the five ADR files.

---

## Phase B: the parts

Each part below is worked from the home by this plan's executor, which is the per-change call recorded in the home issue (Task 7). The procedure for every part: read the sub-issue, create a worktree on the repository's default branch, make the change, run the repository's checks, commit, open a patch whose description ends `Resolves issue <sub-issue id>.`, merge with `weforge:ship`, and confirm the sub-issue is solved with `rad issue show <id> --repo <rid>`. Record the patch ID and merged commit for Task 15.

### Task 7: The home issue and the sub-issues

**Files:**
- No tracked file changes. State: issues in weforge-ecosystem and ten other repositories.

**Interfaces:**
- Produces: `<HOME>`, the home issue's full ID, and one sub-issue ID per repository, used by Tasks 8 to 12 and 15.

- [ ] **Step 1: Open the home issue**

```sh
rad issue open -t "Create the ecosystem planning repository" -d "$DESCRIPTION"
```

The description, in order: the spec and plan paths; the completion condition (every part below solved, the outline's decision lines cite this repository, the operator has the focus-rule proposal, the evidence file is on `main`); the working mode (one session works every part from this home); the parts, one line each in this order with state `open`: weforge (supersede ADR 0001, mark ADR 0002 moved, remove the README sentence, add the pointer), weforge-method (routing step, sub-issue rule in the radicle skill, connect step, pointer), docket (skip labelled issues, pointer), weforge-infra (pointer), gazette-works (pointer), weforge-internal (pointer), weforge-explorer (AGENTS.md with the pointer), weforge-commons (planning-space sentence), weforge-proposals (retirement README), weforge-work (retirement README); then the order constraint: the docket part lands before Docket is deployed to any member holding a labelled issue, and the plan orders it before Deploy Docket. Record its full ID as `<HOME>`.

- [ ] **Step 2: Open the ten sub-issues**

For each repository, with `--labels sub-issue`, a title naming the local change and a description whose first line is exactly `Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.` followed by a blank line, the repository-local change in full and what completes it, so a reader without access to the home can work and judge it. Use the Files and Interfaces of Tasks 8 to 12 as the local change; for the pointer-only members the completion is the sentence present in `AGENTS.md` on the default branch. Example:

```sh
rad issue open --repo rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --labels sub-issue \
  -t "Hand ecosystem decisions to weforge-ecosystem" -d "$DESCRIPTION"
```

- [ ] **Step 3: Verify every sub-issue carries the label and the line**

Run, for each RID: `rad issue show <id> --repo <rid> | head -20`
Expected: `Labels: sub-issue` and the `Part of weforge-ecosystem` line first in the body.

- [ ] **Step 4: Add the parts' IDs to the home issue**

`rad issue comment <HOME> -m "$LIST"` where the comment lists each part's repository, RID and issue ID.

### Task 8: weforge

**Files:**
- Modify: `/var/home/core/src/weforge/docs/adr/0001-record-ecosystem-decisions.md` (Status), `docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md` (Status), `README.md:104-105`, `AGENTS.md`

**Interfaces:**
- Consumes: `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, the ecosystem ADR file names from Tasks 3 and 4.

- [ ] **Step 1: Mark ADR 0001 superseded**

Its Status section becomes: `Superseded by weforge-ecosystem ADR 0001 on 2026-10-27. That repository (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) is private; the decision it records is that ecosystem decisions live there, and this directory holds weforge's own decisions from ADR 0003 on.` The rest of the file is unchanged.

- [ ] **Step 2: Mark ADR 0002 moved**

Its Status section becomes: `Moved to weforge-ecosystem ADR 0002 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, a private repository) on 2026-10-27, still in force. The text stays here because weforge is public and the rule is one outsiders may read; the moved copy is the record.` The rest of the file is unchanged.

- [ ] **Step 3: Replace the README sentence**

`README.md` lines 104–105 become: `[`docs/adr/`](docs/adr/) records weforge's own architecture decisions.`

- [ ] **Step 4: Add the pointer**

In `AGENTS.md`, after the first paragraph, a new paragraph holding the pointer sentence from Global Constraints.

- [ ] **Step 5: Verify**

Run: `grep -n "weforge-ecosystem" docs/adr/000[12]-*.md README.md AGENTS.md; grep -c "private" AGENTS.md`
Expected: a hit in each ADR and in AGENTS.md, none in README.md, and `private` present in AGENTS.md.

- [ ] **Step 6: Commit, patch, merge**

```bash
git commit -am "Hand ecosystem decisions to weforge-ecosystem"
```

Follow the part procedure. weforge's Cargo checks are unaffected by a documentation change; run `cargo fmt --check` only.

### Task 9: WeForge Method

**Files:**
- Modify: `/var/home/core/src/weforge-method/methodologies/superpowers/brainstorming.md`, `methodologies/superpowers/README.md` (the Instructions table and the Select the integration section), `methodologies/superpowers/checks/check.py` (`ANSWERS`), `loader/README.md` (Connecting a project), `weforge/skills/radicle/SKILL.md` (Issues section), `docs/roadmap.md` (the capabilities list, beside its library line), `AGENTS.md`

**Interfaces:**
- Produces: the public statement of the sub-issue rule, named in ADR 0004's Consequences; the connect step every new member follows.

- [ ] **Step 1: Add the Routing answer to the check first**

In `methodologies/superpowers/checks/check.py`, `ANSWERS["brainstorming.md"]` gains `"Routing": ("before writing the design", "home repository", "where the project's planning lives")`.

- [ ] **Step 2: Run the check to see it fail**

Run: `cd /var/home/core/src/weforge-method && python3 checks/check.py`
Expected: `brainstorming.md needs a Routing answer`.

- [ ] **Step 3: Write the Routing answer**

Append to `brainstorming.md` a bullet `- Routing:` saying: before writing the design, confirm or change the change's home repository, the one repository that holds its spec, plan, evidence and home issue, and record the result where the project's planning lives; a changed home is written back there; the home holds the order of the parts, and each other repository involved gets a request issue, as the `weforge:radicle` skill describes. It names no outline.

- [ ] **Step 4: State the sub-issue rule in the radicle skill**

In `weforge/skills/radicle/SKILL.md`, under Issues, a subsection `### Sub-issues` with: when a change has a home repository and needs a change in another, open the request issue there with `--labels sub-issue` and the first body line `Part of <home repository name> (<home RID>) issue <id>.`, and a body that states the local change and its completion in full; an issue labelled `sub-issue` is never started on its own: read the home issue first and work the part as it directs, and an unattended loop skips it; the home releases a part with `rad issue label <id> --delete sub-issue --repo <rid>`, and the "Part of" line stays; whoever closes the last part checks the home's listed parts and completion before closing the home. Include the two commands.

- [ ] **Step 5: Add the connect step and the pointer**

In `methodologies/superpowers/README.md` "Select the integration" and `loader/README.md` "Connecting a project", after the WeForge Method pointer block, one paragraph: a repository WeForge's delegates own also adds the member pointer sentence to its `AGENTS.md`, quoting the sentence from Global Constraints. Update the README's Instructions table row for `brainstorming.md` to `Design research, Routing`. In `docs/roadmap.md`, add the routing step and the sub-issue rule beside the library line. In `AGENTS.md`, add the pointer sentence as a paragraph after the ADR paragraph.

- [ ] **Step 6: Run the checks**

Run: `python3 checks/check.py`
Expected: every `Validated …` line, exit 0, including `Validated 6 answers in the files that hold them` (one more than before).

- [ ] **Step 7: Commit, patch, merge**

```bash
git add -A && git commit -m "Route each change to one home and work sub-issues from it"
```

Follow the part procedure; ship delivers the Method to Babbie by its delivery procedure.

### Task 10: Docket

**Files:**
- Modify: `/var/home/core/src/weforge-docket/crates/docket/src/forge/issue.rs`, `crates/docket/src/run/sync.rs`, `crates/docket/src/run/triage.rs`, `crates/docket/src/run/execute.rs` (`choose`), `crates/docket-fakes/src/forge.rs` (`issue_view`), `docs/operations.md`, `docs/superpowers/specs/2026-10-24-issue-follow-through-loop-design.md` (Goals), `README.md:5-11`, `AGENTS.md`
- Test: `crates/docket/src/forge/issue.rs` (unit), `crates/docket/tests/reconcile.rs`, `crates/docket/tests/execute.rs`

**Interfaces:**
- Produces: `Issue::labels: Vec<String>`, `Issue::is_sub_issue(&self) -> bool`, `forge::issue::SUB_ISSUE: &str = "sub-issue"`, `sync::noted_sub_issues(journal: &RunJournal, name: &str) -> Option<Vec<String>>`.

- [ ] **Step 1: Write the failing parser tests**

In `forge/issue.rs`'s test module:

```rust
#[test]
fn an_issue_carries_its_labels() {
    let issue = Issue::parse("a1", &shown_with(r#""labels": ["sub-issue", "docs"]"#)).unwrap();
    assert_eq!(issue.labels, vec!["sub-issue", "docs"]);
    assert!(issue.is_sub_issue());
}

#[test]
fn an_issue_shown_without_labels_has_none() {
    let issue = Issue::parse("a1", &shown_with("")).unwrap();
    assert!(issue.labels.is_empty());
    assert!(!issue.is_sub_issue());
}
```

`shown_with` builds the `rad cob show` JSON the existing tests use, with the given fragment in place of the `labels` member.

- [ ] **Step 2: Run them to see them fail**

Run: `CARGO_BUILD_JOBS=2 cargo test -p docket labels`
Expected: compile error, no field `labels`.

- [ ] **Step 3: Parse labels**

Add `#[serde(default)] labels: Vec<String>` to `RawIssue`, `pub labels: Vec<String>` to `Issue`, the constant and `is_sub_issue`. Verify the real shape once with `rad cob show --repo rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr --type xyz.radicle.issue --object <the weforge sub-issue from Task 7>`: `labels` is a top-level array of strings.

- [ ] **Step 4: Teach the fake forge labels**

In `docket-fakes/src/forge.rs` `issue_view`, collect `label` actions (`{"type": "label", "labels": [...]}`, the last one wins) and emit them as `labels` instead of `[]`. Tests label an issue with `forge.append_op(rid, issue, did, &[json!({"type": "label", "labels": ["sub-issue"]})])`.

- [ ] **Step 5: Write the failing loop tests**

In `tests/reconcile.rs`:

```rust
#[test]
fn an_issue_labelled_sub_issue_gets_no_record_and_is_noted() { /* open a labelled issue; run; assert no triage record and the Sync note "weforge: sub-issues <id>" */ }

#[test]
fn an_issue_whose_sub_issue_label_was_removed_gets_a_record_on_the_next_run() { /* labelled on day 1, label deleted via append_op with "labels": [] on day 2; assert an untriaged record after the day-2 run */ }
```

In `tests/execute.rs`:

```rust
#[test]
fn a_routine_record_whose_issue_is_now_labelled_sub_issue_is_not_executed() { /* a routine record from day 1; label added on day 2 by another DID; run day 2; assert no implementation launch and the record unchanged apart from invalidation */ }
```

In `tests/triage.rs`:

```rust
#[test]
fn an_untriaged_record_whose_issue_is_labelled_sub_issue_is_not_triaged() { /* assert the triage worker is not launched for it and the record stays untriaged */ }
```

- [ ] **Step 6: Run them to see them fail**

Run: `CARGO_BUILD_JOBS=2 cargo test -p docket sub_issue`
Expected: the four fail on their assertions.

- [ ] **Step 7: Skip labelled issues**

In `sync.rs`, the loop over issue ids puts a labelled open issue in `sub_issues` instead of `open`, and notes `"{name}: sub-issues {ids}"` or `"{name}: no sub-issues"`; add `noted_sub_issues` beside `noted_open_issues`. In `triage.rs`, skip a record whose issue is in `noted_sub_issues`. In `execute.rs` `choose`, skip the same. Reconcile needs no change: a labelled issue is absent from the open list, so it gets no record, and a label change is an operation by another identity that invalidates an existing triage as any other does.

- [ ] **Step 8: Run the whole suite**

Run: `CARGO_BUILD_JOBS=2 cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
Expected: all pass.

- [ ] **Step 9: Document the rule and add the pointer**

`docs/operations.md`: a paragraph in the section that explains what the loop does with issues: an issue labelled `sub-issue` is part of a change homed in another repository and is skipped, neither triaged nor implemented, and listed by count in the briefing's Sync notes; removing the label returns it to the loop at the next run. The design's Goals bullet "Every open issue in a served repository has a current triage record" gains "unless it is labelled `sub-issue`, which marks a part worked from its home". README lines 5–11: "every open issue" becomes "every open issue that is not a sub-issue of a change homed elsewhere". `AGENTS.md`: the pointer sentence after the first paragraph.

- [ ] **Step 10: Commit, patch, merge**

```bash
git add -A && git commit -m "Skip issues labelled sub-issue and leave them to their home"
```

Follow the part procedure.

### Task 11: Pointers in the other members

**Files:**
- Modify: `/var/home/core/src/weforge-infra/AGENTS.md`, `/var/home/core/src/gazette-works/AGENTS.md`, `/var/home/core/src/weforge-internal/AGENTS.md`
- Create: `/var/home/core/src/weforge-explorer/AGENTS.md`; modify its `CLAUDE.md` (first line `@AGENTS.md`)

**Interfaces:**
- Consumes: the pointer sentence; the sub-issue IDs from Task 7. Four patches, one per repository.

- [ ] **Step 1: weforge-infra**

Add the pointer sentence as a paragraph after the first paragraph of `AGENTS.md`. Checks: none needed for a documentation line (`tests/run` is for Nix checks). Commit "Point at weforge-ecosystem for ecosystem decisions". Part procedure.

- [ ] **Step 2: gazette-works**

Same sentence, as a paragraph before "## WeForge Method". Run `cargo fmt --check` only. Same commit subject. Part procedure.

- [ ] **Step 3: weforge-internal**

Same sentence after the Delivery paragraph. Do not touch `compliance/` or `marketing/`. Same commit subject. Part procedure.

- [ ] **Step 4: weforge-explorer**

Create `AGENTS.md`: `# Project instructions`, one paragraph naming what the repository is (weforge.build and the Explorer, built on Radicle Explorer; `CLAUDE.md` holds the working conventions and `docs/upstream.md` the upstream zones), then the pointer sentence. Put `@AGENTS.md` as the first line of `CLAUDE.md` so Claude Code sessions read it. Run `npm run check` is not needed for Markdown; run `scripts/weforge-check` if it checks tracked files. Commit "Add project instructions with the ecosystem pointer". Part procedure.

- [ ] **Step 5: Verify all four**

Run: `for r in weforge-infra gazette-works weforge-internal weforge-explorer; do grep -c "weforge-ecosystem" /var/home/core/src/$r/AGENTS.md; done`
Expected: `1` four times.

### Task 12: weforge-commons, weforge-proposals and weforge-work

**Files:**
- Modify: `/var/home/core/src/weforge-commons/AGENTS.md` (the two bullets naming `weforge-work`)
- Modify: `/var/home/core/src/weforge-proposals/README.md` (whole)
- Create: `/var/home/core/src/weforge-work/README.md`

**Interfaces:**
- Consumes: the retirement precedent form from weforge-ops's README: a bold "Retired on <date>." opening, what replaced it with its RID, "kept as history".

- [ ] **Step 1: weforge-commons**

The bullet "`weforge-work` provides the private, multi-repository planning space…" becomes: "`weforge-ecosystem` (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository, is WeForge's planning home and records the decisions that bind more than one repository; the Commons does not need a separate roadmap." In the feature-specification bullet, replace "the corresponding entry in the `weforge-work` roadmap" with "the planning in weforge-ecosystem". No check is configured; verify with `grep -c weforge-work AGENTS.md` giving `0`. Commit "Name weforge-ecosystem as the planning home". Part procedure.

- [ ] **Step 2: weforge-proposals**

Replace `README.md` with: `# WeForge Enhancement Proposals`; `**Retired on 2026-10-27.** WeForge Enhancement Proposals were replaced by the architecture decision records of weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository. No proposal was accepted. This repository is kept as history; nothing here is a current process.`; then one short paragraph saying what the repository was (one AsciiDoc document per proposal with a shared metadata block, checked by the flake), kept so the history reads. Remove the Index, Lifecycle, Writing a proposal and Tooling sections. Run `bin/nix flake check` only if `bin/nix` is already installed on this host; otherwise note the check was not run in the patch description. `rad patch list` shows no open draft, so nothing is closed. Commit "Retire the repository in favour of weforge-ecosystem". Part procedure.

- [ ] **Step 3: weforge-work**

Create `README.md`: `# weforge-work`; `**Retired on 2026-10-27.** The planning this repository held moved to weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository. Its roadmap ledger, `.specify/memory/roadmap.md`, was read on 2026-10-27 for decisions still in force, which were proposed as records there. This repository is kept as history; nothing here is a current plan.` Canonical is `rad/main`. Commit "Retire the repository in favour of weforge-ecosystem". Part procedure.

- [ ] **Step 4: Verify**

Run: `head -3 /var/home/core/src/weforge-proposals/README.md /var/home/core/src/weforge-work/README.md | grep -c "Retired on 2026-10-27"`
Expected: `2`.

---

## Phase C: harvest, outline, evidence, close

### Task 13: Harvest weforge-work's ledger and report on weforge-speckit-weforge

**Files:**
- Read: `/var/home/core/src/weforge-work/.specify/memory/roadmap.md` ("Constraints & Decisions", lines 125–335, and the "Open Questions" section), `/var/home/core/src/weforge-speckit-weforge/README.md` and its last commits.
- State: one issue in weforge-ecosystem.

**Interfaces:**
- Produces: the issue "Proposed ADRs from weforge-work's roadmap ledger" and a one-paragraph report on weforge-speckit-weforge, both cited by Task 15.

- [ ] **Step 1: Read the ledger once**

For each decision under Constraints & Decisions (the `C-nn` entries) and each Open Question still bearing on current work, judge: still in force and stated by no current record (a candidate), already recorded (cite where), or overtaken (say by what). The current records are the four ecosystem ADRs, weforge's ADRs, the Method's ADRs and the decision lines in the outline's "What WeForge is" and "Development" branches.

- [ ] **Step 2: Open the proposals issue**

```sh
rad issue open -t "Proposed ADRs from weforge-work's roadmap ledger" -d "$DESCRIPTION"
```

The description lists each candidate as a bullet: the proposed title stating the decision, the ledger ID, the one-sentence reason it still holds, and what contradicts it if anything. A closing line counts the entries judged recorded and overtaken. Nothing is accepted silently; the operator decides each.

- [ ] **Step 3: Report on weforge-speckit-weforge**

Read its README and `git log -5`. Write one paragraph: what it is, its last commit date, whether anything in the ecosystem depends on it, and the recommendation (leave as is, or retire by the precedent in a later change). This paragraph goes in the evidence file (Task 15) and as a comment on `<HOME>`.

### Task 14: The outline

**Files:**
- State: Dotflowy nodes. Re-read each node immediately before editing it, as the outline's rules require.

**Interfaces:**
- Consumes: `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, `<HOME>`.

- [ ] **Step 1: Rewrite the decision lines that cite the old location**

Nodes `47ba4fcf-cf40-41c1-a27d-aaec9210c090`, `90886d72-0026-468b-a7ca-4479d6830393` and `1f0727e2-2217-415c-ab22-74a484aecbc6`: replace "ADR 0002 (weforge docs/adr)" / "ADR 0002 in weforge docs/adr" with "ADR 0002 in weforge-ecosystem docs/adr". Node `fff0de62-38d1-42bb-8896-60ae3946e86b` (the ADR 0001 decision line under WeForge command and seed) is rewritten to the current fact: decisions that bind more than one repository are recorded in weforge-ecosystem (ADR 0001 there, 27 October 2026); weforge's `docs/adr` holds weforge's own from 0003 on. Node `a443ee21-23dd-4cd7-b723-c4b780cd6dd4` names no location and stays.

- [ ] **Step 2: Write the project's status line**

Under WeForge › Development, the project item "Create the ecosystem planning repository (home: weforge-ecosystem)", node `06679c2f-596d-4925-a913-0aea06200369`, added on 2026-10-27 with the decisions as its children; its status line (node `5a45e013-8621-45fe-8948-67720e715d1e`) reads `<date> — <author>: parts n of 10 solved; home issue <HOME> in weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY)`, rewritten in place as parts close.

- [ ] **Step 3: Propose the focus-rule edit to the operator**

Under node `56872a0a-93b9-4994-97d2-d3f2bf4539dd` (the Current focus rule), add one child: "Proposed (27 October 2026, ecosystem repository project): when an item enters focus, its home repository is chosen and written in the item's first line; the brainstorm may move it and writes the change back. See weforge-ecosystem ADR 0003." The branch is the operator's; the operator folds it into the rule or declines.

- [ ] **Step 4: Verify**

Run `search_nodes` with `"weforge docs/adr"` scoped to the WeForge node.
Expected: no decision line cites "ADR 0002 in weforge docs/adr" or "(weforge docs/adr)".

### Task 15: Evidence and closing

**Files:**
- Create: `docs/evidence/2026-10-ecosystem-repository.md`
- Modify: `README.md` only if a RID or date recorded in Phase A proved wrong.
- Test: `checks/check.py`

**Interfaces:**
- Consumes: every patch ID, merged commit, issue ID and date recorded in Tasks 1 to 14.

- [ ] **Step 1: Confirm every part is solved**

Run, for each of the ten sub-issues: `rad issue show <id> --repo <rid> --header`
Expected: `Status: closed (solved)` for every one. A part not solved is finished first; the home does not close.

- [ ] **Step 2: Write the evidence file**

`docs/evidence/2026-10-ecosystem-repository.md`, in the form weforge-infra's evidence takes (a heading, the plan and spec it belongs to, then numbered steps with commands and observed results): the identity (RID, the identity revision, the seed request to mani and oreb and whether it was done); the Phase A patch and merged commit; each part's repository, sub-issue, patch and merged commit, with the check run and its result; the harvest issue's ID and counts; the weforge-speckit-weforge paragraph; the outline nodes rewritten and the proposal left for the operator; anything skipped and why (for example the proposals flake check not run).

- [ ] **Step 3: Run the check, commit, patch, merge**

Run: `python3 checks/check.py`
Expected: exit 0.

```bash
git add docs/evidence
git commit -m "Record how the repository was created and the parts landed"
```

Open the patch and merge it with the Method's skills, as in Task 6.

- [ ] **Step 4: Close the home issue**

```sh
rad issue comment <HOME> -m "All ten parts solved; evidence in docs/evidence/2026-10-ecosystem-repository.md on main at <commit>."
rad issue state --solved <HOME>
```

- [ ] **Step 5: Complete the outline item**

Rewrite the project's status line to complete with the evidence link, mark the task complete, and if the operator placed it in Current focus, remove its mirror and report that a slot is open. Then report to the operator: the RID, the seed request, the harvest issue, the focus-rule proposal, and that the docket part is on `main` ahead of Deploy Docket.
