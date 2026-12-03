# Public Planning Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make WeForge's public documents say that WeForge's work is planned in its issues, and remove every reference to the operator's planning record from the public members' `main` and from their current issue and patch descriptions.

**Architecture:** One home, this repository, worked by one session. Tasks 1 to 3 finish the brainstorm's handover (commit the spec, write the private search terms, open the home issue). Tasks 4 to 9 land this repository's documents as one patch: `CONTRIBUTING.md` in place of `docs/planning.md`, the rewritten `AGENTS.md`, ADR 0007, the four amendments, and the earlier records edited. Task 10 edits the Radicle descriptions here. Tasks 11 and 12 work the two sub-issues. Task 13 runs the completion search, lands the evidence and closes the home issue last.

**Tech Stack:** Markdown; Radicle 1.10.3 (`rad`, `rad issue edit`, `rad patch edit`, `rad sync`); Python 3 for `checks/check.py`; WeForge Method's `weforge:radicle`, `superpowers:finishing-a-development-branch` and `weforge:ship` for patches; `ssh mani` and the seed's HTTP API to confirm a Radicle edit propagated.

**Spec:** `docs/superpowers/specs/2026-10-29-public-planning-design.md`, beside this plan. Its Constraints carry the design research: the reading on the ADR lifecycle, read in full (ADRs are immutable; a later decision supersedes and links back), kept in the spec's record (library record, 1), which ADR 0007 answers for the four amendments. For `CONTRIBUTING.md` this plan adds one reading, kept privately in `pentaxis93-library: citations/weforge-commons/2026-10-29-public-planning.md` (library record, 1 in that record), on internal open source, read in full through "Tooling": the owners of a codebase are its core committers; anyone else asks a committer or sends a patch; the committers vet each change for consistency and carry the cost of gatekeeping; the tooling that supports this is a distributed version control system with patches that can be discussed. `CONTRIBUTING.md`'s opening states exactly that route for WeForge: the delegates own each repository, anyone proposes by issue or patch, and the delegates accept. The library has no passage on the `CONTRIBUTING.md` file itself (searched the originals for that filename; nothing). The records list no corrections to the catalogue.

## Global Constraints

- This change's own spec, plan, evidence, commits, issue and patch descriptions name no planning tool, reproduce no identifier of the pattern below, quote nothing from the operator's planning record and describe none of its mechanics. They say "the operator's planning record" or "the operator's own records". The terms the completion search uses are written only in weforge-internal (`rad:z3dAKigw9d31yebBYECBqDH7nDHEc`), at `operations/public-search-terms.md`; a session copies them into a file in its scratch directory, never into a tracked file or a Radicle object.
- Public members and their `main` as of this plan: weforge-commons `76d9efe` (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), weforge `451da68` (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`), weforge-docket `6617989` (`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`), weforge-explorer `df17201` (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`), gazette-works `42f9ff8` (`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`), pentaxis93-nix-config `9df0719` (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`). Every line number in this plan is as of that repository's commit.
- The identifier pattern: `[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}`.
- `python3 checks/check.py` passes at every commit of this repository: links resolve, each ADR keeps `# N. Title`, a `Date:` line before `## Status` and the four sections in order, and the README's Decisions table lists every record newest first with the first word of its Status section.
- ADR 0007 is `docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md`, title `# 7. WeForge's work is planned in its issues`, `Date: 2026-10-29`, Status `Accepted`.
- Each amended ADR's Status section ends with one sentence of the form `Amended 2026-10-29 by [ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md): <what changed>.` ADR 0001's Status keeps its Superseded sentence first, so the check still reads `Superseded`.
- Documents follow the `weforge:documentation` skill: written for a reader who knows nothing of their history, no authoring residue. Rules are stated positively.
- The worktree for this repository is `/var/mnt/scratch/worktrees/weforge-commons/public-planning`, branch `public-planning` from `rad/main`; it exists and holds the uncommitted spec. Worktrees for other repositories go at `/var/mnt/scratch/worktrees/<repository>/public-planning`, created with `git worktree add <path> -b public-planning rad/main` after `git fetch rad`. A worktree branch pushes only to `HEAD:refs/patches` (a new patch) or `HEAD:refs/patches/<full patch id>` (a revision).
- Every patch opens with `superpowers:finishing-a-development-branch` and merges with `weforge:ship`. A patch in a sub-issue's repository ends its description with `Resolves issue <sub-issue full id>.` Commit subjects are imperative sentences without a prefix.
- The sub-issue mark (ADR 0004): label `sub-issue` and the first body line `Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.`, `<HOME>` being the home issue's full ID.
- The operator's own records: the spec assigns their update to the brainstorm session and gives this plan no task for it. The planning session of 2026-10-29 could not confirm it was done. Before Task 3, ask the caller; the home issue lists it as done only once the caller confirms.
- Keep running notes for the evidence in `docs/evidence/2026-10-public-planning.md` in this worktree, untracked until Task 13: each step's command, observed result, IDs and dates.

## Review Focus

- **A generic match is treated as a hit, or a hit as generic.** The search passes when nothing found refers to the record, not when nothing matches. Expected: every match that remains after the change is listed in the evidence with its judgment, and the terms file names the known generic uses (a CSS property in weforge-explorer, a terminal element in pentaxis93-nix-config, a repository's own planning document in weforge and gazette-works, and the test-fixture identifier at weforge-explorer `crates/radicle-httpd/src/api/v1/repos/job.rs:163`, which the spec's count of identifiers missed). Pinned to Task 2, Step 1 and Task 13, Step 1.
- **This change's own files carry a term onto `main`.** The spec, this plan, the home issue and the patch descriptions are searched too. Expected: the search over the worktree in Task 9, Step 1 finds nothing before the patch opens, and the search in Task 13 covers the merged evidence. Pinned to Task 9, Step 1.
- **A Radicle edit stays local.** `rad issue edit` and `rad patch edit` change babbie's copy of the object. Expected: after `rad sync --announce`, mani's copy and the seed's API return the edited description. Pinned to Task 10, Step 3.
- **A record's amendment breaks the check.** Adding the amendment sentence before ADR 0001's Superseded sentence makes the README's `Superseded` disagree with the record. Expected: the check passes after each amendment. Pinned to Task 7, Step 3.
- **An earlier record stops reading as a record.** Deleting a whole step or task leaves a numbering gap or a dangling cross-reference ("Step 7", "Task 14"). Expected: a step or task whose whole subject was the record becomes a one-line note under its own heading, so every cross-reference still resolves. Pinned to Task 8, Step 1.

---

## Phase A: the handover

### Task 1: Commit the spec and this plan

**Files:**
- Modify: `docs/superpowers/specs/2026-10-29-public-planning-design.md` (line 3)
- Commit: the spec and this plan, on branch `public-planning`, in the worktree

- [ ] **Step 1: Mark the spec approved**

Line 3 becomes `Date: 2026-10-29. Status: approved by the operator on 2026-10-29. Home: weforge-commons. Short name: \`public-planning\`.`

- [ ] **Step 2: Run the check**

Run: `python3 checks/check.py`
Expected: exit 0, three `Validated` lines.

- [ ] **Step 3: Commit**

```bash
git add docs/superpowers/specs/2026-10-29-public-planning-design.md docs/superpowers/plans/2026-10-29-public-planning.md
git commit -m "Design and plan public planning"
```

### Task 2: The search terms, in weforge-internal

**Files:**
- Create: `operations/public-search-terms.md` in a worktree of `/var/home/core/src/weforge-internal`
- Read, for the terms: in this repository at `76d9efe`, the Tech Stack line (line 9) of both earlier plans, which names the tool; `docs/planning.md` lines 13–27 and `AGENTS.md` line 36, which give the two words the public documents used for the record; `AGENTS.md` lines 36–49 and 67–82 and the spec `docs/superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md` lines 72–75 and 105–110, which name its mechanics.

**Interfaces:**
- Produces: the terms file, read by Tasks 9, 11, 12 and 13 into `$TERMS`, a file in the session's scratch directory with one lowercase term per line.

- [ ] **Step 1: Write the file**

Heading `# Public search terms`; one paragraph saying what the file is, that it was written on 2026-10-29 from that day's audit for weforge-commons change `public-planning`, and that the completion test of that change and of any later change reads it; a section `## Terms` holding one fenced `text` block with one lowercase term per line (the tool's name, each word the public documents used for the record, each word for its mechanics); a section `## Matches that are not hits` listing, one bullet each with repository and path, the generic uses in Review Focus above. Run `weforge-internal validate` only if the README says it covers `operations/`; otherwise `git diff --check`.

- [ ] **Step 2: Commit, patch, merge**

```bash
git add operations/public-search-terms.md
git commit -m "Record the search terms for references to the operator's planning record"
```

Open the patch and ship it. Record the merged commit in the notes.

### Task 3: The home issue

**Files:**
- State: this repository's issues.

**Interfaces:**
- Produces: `<HOME>`, the home issue's full ID, used by every later task.

- [ ] **Step 1: Open the issue**

```sh
rad issue open -t "WeForge's work is planned in its issues" -d "$BODY" -l public-planning
```

`$BODY`, in order: the purpose, two sentences from the spec's Intent in neutral terms; the spec's path on branch `public-planning` and this plan's; the working mode (one session works every part from this home, as ADR 0003 leaves to the home issue); the parts, one line each with its state, in this order: the search terms in weforge-internal at `operations/public-search-terms.md` (done, Task 2's merged commit); the operator's own records (done, if the caller confirmed; otherwise open, the operator's); this repository's documents (open; the files and line numbers of Tasks 4 to 8 as of `76d9efe`); this repository's issue and patch descriptions (open; the IDs in Task 10); pentaxis93-nix-config (open; the files and line numbers of Task 11 as of `9df0719`); weforge-docket (open; the file and lines of Task 12 as of `6617989`); the evidence file `docs/evidence/2026-10-public-planning.md` (open); then the completion condition: the search of the spec's "The completion search", over every tracked file on `main` of the six public members and the current descriptions and comments of their issues and patches, for the terms in weforge-internal `operations/public-search-terms.md` and the identifier pattern, finds nothing that refers to the operator's planning record, and the evidence file on `main` records the run. Name no term and no identifier.

- [ ] **Step 2: Record `<HOME>`**

Run: `rad issue show <HOME> --header`
Expected: title, label `public-planning`, status open. Copy the full ID into the notes.

---

## Phase B: this repository's documents, one patch

### Task 4: `CONTRIBUTING.md` replaces `docs/planning.md`

**Files:**
- Create: `CONTRIBUTING.md`
- Delete: `docs/planning.md`
- Modify: `README.md:5-12`, `AGENTS.md:3-8` (the link only; Task 5 rewrites the rest), `docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md:70-71`, `docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md:129,153`
- Test: `checks/check.py`

**Interfaces:**
- Produces: `CONTRIBUTING.md` with the headings below; Tasks 5, 6 and 7 link it as `CONTRIBUTING.md` from the root and `../../CONTRIBUTING.md` from `docs/adr/`.

- [ ] **Step 1: Write `CONTRIBUTING.md`**

Heading `# Contributing to WeForge`. An opening paragraph for a stranger: WeForge develops in many public Radicle repositories, the members the README lists; each is owned by its delegates; anyone contributes by opening an issue or sending a patch, which the delegates accept; this document holds the conventions that span the members, each decided in a record in `docs/adr/`, and the record governs where the two differ. Then these sections, in this order, with the content the spec's "CONTRIBUTING.md replaces docs/planning.md" fixes:

1. `## How WeForge is planned`: the spec's point 1, verbatim in substance.
2. `## One home per change`: `docs/planning.md` lines 31–66 carried over, with line 46–47's sentence now: the home issue names the home as soon as it is known, and the brainstorm's approved spec confirms it; and lines 68–76 ending at "A change that spans repositories is finished when its home issue is closed." The rule for a home that moves (lines 50–53) stays.
3. `## Home issues and sub-issues`: lines 80–115 unchanged.
4. `## Where decisions are recorded`: lines 119–162 unchanged, the ADR links rewritten for the root (`docs/adr/…`).
5. `## How a change arrives`: lines 166–178, the link to `AGENTS.md#sessions-started-here`.
6. `## Filing an issue here`: lines 182–200, then the two new paragraphs, **A change's brief is its home issue's body** and **A change has a short name**, each with the content the spec gives, the second ending "This change's is `public-planning`."

Every link is relative to the repository root. Nothing from `docs/planning.md` lines 13–27 is carried.

- [ ] **Step 2: Point the links at it and delete the old page**

`README.md` line 5 loses "and the planning home of the ecosystem"; lines 7–8 say "the conventions a contributor follows" in place of "the description of how WeForge plans"; lines 11–12 link `[CONTRIBUTING.md](CONTRIBUTING.md)` as where to learn how a change moves into the members. `AGENTS.md` lines 7–8: the link goes to `[CONTRIBUTING.md](CONTRIBUTING.md)`, described as the conventions a contributor follows. ADR 0005 line 70 and ADR 0006 line 129 link `[CONTRIBUTING.md](../../CONTRIBUTING.md)`; ADR 0006 line 153 names `CONTRIBUTING.md` in place of `docs/planning.md`. Then `git rm docs/planning.md`.

- [ ] **Step 3: Run the check**

Run: `python3 checks/check.py && git grep -n 'planning.md' -- . ':!docs/superpowers' ':!docs/evidence'`
Expected: exit 0 from the check; the grep prints nothing.

- [ ] **Step 4: Commit**

```bash
git add -A CONTRIBUTING.md docs/planning.md README.md AGENTS.md docs/adr
git commit -m "State the contributor's conventions in CONTRIBUTING.md"
```

### Task 5: `AGENTS.md` keeps WeForge's rules

**Files:**
- Modify: `AGENTS.md:3-12` (first paragraph), `AGENTS.md:22-92` (the section "Sessions started here", rewritten whole)

- [ ] **Step 1: Rewrite the first paragraph**

Line 3 describes the repository as the public commons of the WeForge ecosystem (not a planning home); the rest of the paragraph stays, with Task 4's link.

- [ ] **Step 2: Rewrite "Sessions started here"**

Written for the session reading it as it starts here, with the content the spec's "AGENTS.md keeps WeForge's rules" fixes, in this order: lines 24–34 (where a session starts decides what it reads; why a change is designed here; a session in a member works a change already placed there and brings it back here when it reaches other repositories) kept; then the two kinds of request: a session here either brainstorms a change, from a request or from its issue, under `superpowers:brainstorming` and the Method, settling the home as part of the design, writing the approved spec into the home's checkout on a branch named for the change (here when the home does not exist yet), recording the brief in the home issue as `CONTRIBUTING.md` describes (updating the issue when it exists, opening it when it does not), and ending at the approved spec without starting planning; or it works a change whose home is this repository, under the Method as a change in any member is worked, planning and execution of a change homed here included, started in a fresh session on the spec's branch; then planning and execution start in a fresh session in the home, on the spec's branch, with parts elsewhere under ADR 0003 and ADR 0004, and whoever closes the last part closes the home issue; then lines 83–92's paragraph on the session boundary and its precedence, unchanged, citing ADR 0005. Lines 36–38, 42–49, 67–68 and 77–82 are not carried.

- [ ] **Step 3: Check and commit**

Run: `python3 checks/check.py`
Expected: exit 0.

```bash
git add AGENTS.md
git commit -m "Describe the two kinds of session started here"
```

### Task 6: ADR 0007

**Files:**
- Create: `docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md`
- Modify: `README.md:73-81` (the Decisions table)
- Test: `checks/check.py`

- [ ] **Step 1: Write the record**

Nygard's form, as Global Constraints fix the title, date and status. Context, Decision and Consequences carry the three bullets of the spec's "ADR 0007: WeForge's work is planned in its issues", each as prose. Context cites the reading on the ADR lifecycle as the spec's Constraints do (library record, 1, in the spec's record). Decision links `[CONTRIBUTING.md](../../CONTRIBUTING.md)`. Consequences link ADRs 0001, 0003, 0005 and 0006 by relative path and name the two sub-issue repositories.

- [ ] **Step 2: Index it**

A new first row in the README's Decisions table: `| [0007](docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md) | WeForge's work is planned in its issues | Accepted |`.

- [ ] **Step 3: Check and commit**

Run: `python3 checks/check.py`
Expected: `Validated 7 decision records`, exit 0.

```bash
git add docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md README.md
git commit -m "Record that WeForge's work is planned in its issues"
```

### Task 7: Amend ADRs 0001, 0003, 0005 and 0006

**Files:**
- Modify: `docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md:7,32-47`; `docs/adr/0003-one-home-repository-per-change.md:7,39-42`; `docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md:7,34-47,59-60`; `docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md:7,30-32,42,111-114`
- Test: `checks/check.py`

- [ ] **Step 1: Rewrite the sentences**

As the spec's "Amendments to ADRs 0001, 0003, 0005 and 0006" fixes:

- ADR 0001 lines 32–41 become a paragraph saying the operator's own planning is the operator's and outside WeForge, and Git holds each change's record; lines 43–47 lose their contrast between the operator's private planning and a public commons and keep that a public commons serves outside readers and contributors.
- ADR 0003 lines 39–42 become: the home is written in the home issue as soon as it is known, and the brainstorm's approved spec confirms it.
- ADR 0005 lines 34–47 become the two paragraphs the spec gives (designed from weforge-commons; the brainstorm's start, what it settles, writes and records, and its end). Lines 49–55 stay. Lines 59–60 name the brief, the home issue, and then the spec as the handover artifacts.
- ADR 0006 lines 30–32 become: how any contributor orders their own work is their own and outside WeForge; line 42 says the deleted issue quoted private planning; lines 111–114 (in Decision) become: the private work of running WeForge stays in weforge-internal, and a contributor's own planning stays theirs.

- [ ] **Step 2: Add the Status sentences**

Each record's Status section gains the amendment sentence of Global Constraints, after its existing text, saying in a few words what changed in that record.

- [ ] **Step 3: Check and commit**

Run: `python3 checks/check.py && grep -c 'Amended 2026-10-29' docs/adr/000[1356]-*.md`
Expected: exit 0; `1` for each of the four files.

```bash
git add docs/adr
git commit -m "Amend four records to say the operator's planning is outside WeForge"
```

### Task 8: The earlier records here

**Files:**
- Modify: `docs/superpowers/specs/2026-10-27-ecosystem-planning-repository-design.md` (lines 22–25, 34, 42, 72–75, 86–90, 96–97, 105–110, 159, 183–188, 279–281, 289, 294–296, 328–330, 368–370, 375–381, 426–428, and the section at 447–453)
- Modify: `docs/superpowers/specs/2026-10-28-weforge-commons-design.md` (lines 26, 40–41, 66–67, 75, 191, 231, 251–253, 277, 304, 367, the section at 424–451, 467, 480)
- Modify: `docs/superpowers/plans/2026-10-27-ecosystem-planning-repository.md` (lines 5, 7, 9, 18, 21, 112, 140, 190, 212, 282, 358, 536, 549, Task 14 at 563–585, 605, 626–627)
- Modify: `docs/superpowers/plans/2026-10-28-weforge-commons.md` (lines 7, 9, 23, 32, Task 1's Interfaces and Steps 4–5 at 42–94, 96, 101, Task 11 at 364–378, 394, 400–403)
- Modify: `docs/evidence/2026-10-ecosystem-repository.md` (lines 16, 85, 207, Step 7 at 244–271, 377)
- Modify: `docs/evidence/2026-10-weforge-commons.md` (lines 91, 136, Step 7 at 222–247)

Lines in these files that name weforge-work's or weforge-method's own planning files (weforge-work's Spec Kit ledger under `.specify/`, weforge-method's plan under `docs/`) refer to Git files, not the record, and stay.

- [ ] **Step 1: Edit each file**

By the rule of the spec's "The earlier records here": no line refers to the record, its tool, its identifiers, its structure, its rules, quoted lines from it or tool calls on it. A sentence that only reported such a step says the operator's own records were updated, or goes when nothing else remains. A step or task whose whole subject was the record keeps its heading and becomes one line: `This step was the operator's own; the operator's own records were updated.` The records keep everything else.

- [ ] **Step 2: Search the six files**

Run, with `$TERMS` from Task 2 and `$ID` the identifier pattern:

```sh
git grep -n -i -E -f "$TERMS" -- docs/superpowers docs/evidence; git grep -n -E "$ID" -- docs/superpowers docs/evidence
```

Expected: every line printed is a generic use named in the terms file's second section, or nothing. Judge and note each.

- [ ] **Step 3: Check and commit**

Run: `python3 checks/check.py`
Expected: exit 0.

```bash
git add docs/superpowers docs/evidence
git commit -m "Remove references to the operator's planning record from the earlier records"
```

### Task 9: Search the branch, open the patch, merge

**Files:**
- No new files. State: one patch in this repository.

**Interfaces:**
- Produces: `<DOCS_COMMIT>`, the merged commit on `main`, cited by Tasks 10, 11, 12 and 13.

- [ ] **Step 1: Search the whole worktree**

```sh
git grep -n -i -E -f "$TERMS" HEAD; git grep -n -E "$ID" HEAD
```

Expected: nothing, or only generic uses the terms file lists. A hit in the spec or this plan is fixed in a further commit before the patch opens.

- [ ] **Step 2: Open the patch and ship it**

Use `superpowers:finishing-a-development-branch`, then `weforge:ship`. The description says what the patch does in neutral terms, names the check `python3 checks/check.py`, and ends `Part of home issue <HOME>.` Record `<DOCS_COMMIT>` and comment on `<HOME>` that the documents part is done.

---

## Phase C: Radicle objects and the sub-issues

### Task 10: This repository's issue and patch descriptions

**Files:**
- State: issues `c34ff32a5ed3ed3861d883e1af8d8e14934fd3ad` and `640b342337ad315a02452afcfcc2abdc6064b13a`; patches `31ae2406d93f000f77b5793803724c51f71726c0` and `347aa18539e80a0a644f9447976e2d892c4d9cf6`; any other object the search of Step 1 finds.

- [ ] **Step 1: Search every current description and comment**

For each ID in `rad issue list --all` and `rad patch list --all`: `rad issue show <id>` or `rad patch show -v <id>`, piped through `grep -n -i -E -f "$TERMS"` and `grep -n -E "$ID"`. Expected on 2026-10-29: hits in the two issues' root descriptions (c34ff32: the part listing the operator's records and the completion sentence; 640b342: the completion sentence and the order constraint) and the two patches' root descriptions (31ae240: two sentences; 347aa18: one phrase); patch 13dc8c4's mention of weforge-work's ledger is a Git file and stays. Judge and note every match.

- [ ] **Step 2: Edit the descriptions**

```sh
rad issue edit <id> -d "$NEW"          # the full description, with the referring sentences rewritten
rad patch edit <id> -m "$NEW"          # the root revision's description
```

Each rewrite says, where the old text named the record, that the operator's own records were updated, or that a condition held; everything else in the description stays. Rerun Step 1. Expected: nothing, or only generic uses.

- [ ] **Step 3: Announce and confirm elsewhere**

```sh
rad sync --announce
ssh mani rad issue show <id> --repo rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY
curl -s https://seed.weforge.build/api/v1/repos/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/issues/<id>
curl -s https://seed.weforge.build/api/v1/repos/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/patches/<id>
```

Expected: each returns the edited description for each of the four objects. If a node has not caught up, wait and retry; do not go on without confirmation from mani or the seed. Note the results and comment on `<HOME>` that the part is done, saying the objects' history keeps the earlier text.

### Task 11: pentaxis93-nix-config

**Files:**
- Worktree of `/var/home/core/src/pentaxis93-nix-config` at `/var/mnt/scratch/worktrees/pentaxis93-nix-config/public-planning`
- Modify: `docs/superpowers/plans/2026-10-28-pentaxis93-nix-config.md:105,872,886-888`
- Modify: `docs/superpowers/specs/2026-10-28-pentaxis93-nix-config-design.md` (the record: lines 9–10, 34, 114, 587, 664; the numbering, "project N", "stage N" and "the CI epic": lines 3, 5, 7, 21, 40, 75, 77, 90, 128, 131, 142, 290, 297, 308, 349, 367, 387, 453, 488, 518, 520–522, 544, 547, 583, 585, 619, 621, 650, 655, 658, 690–691; the month the other machines join: lines 28, 38, 69, 78, 158, 166, 184, 239, 288, 348, 457, 570, 574, 585, 651)
- State: one sub-issue and one patch in pentaxis93-nix-config.

- [ ] **Step 1: Open the sub-issue**

```sh
rad issue open -t "Remove references to the operator's planning record from the spec and plan" -d "$BODY" -l sub-issue
```

`$BODY`: the ADR 0004 first line with `<HOME>`; then the part in full, so it can be worked from this repository alone: the files and lines above as of `9df0719`; the rule (each affected sentence stands on its own: a numbered project or stage is named by its repository and design instead, the plan's step whose whole subject was the record becomes the one-line note of Task 8 plus its remaining report sentence, and the sentences giving the month lose the month and keep that the other hosts join later); that `README.md:144-147` and `AGENTS.md:46` also give the month and stay, being current documents outside this part; the completion test (the search of Step 3 finds nothing); and the check.

- [ ] **Step 2: Edit the two files**

In the worktree, by the rule in the sub-issue.

- [ ] **Step 3: Search, check, commit**

```sh
git grep -n -i -E -f "$TERMS" HEAD; git grep -n -E "$ID" HEAD; git grep -n -i -E 'project [0-9]|stage [0-9]|epic|december' HEAD -- docs/superpowers
```

Expected: nothing, or only the generic use the terms file lists for this repository. Then the check its `AGENTS.md` names, from the worktree: `export WEFORGE_INFRA_EXTRA_CHECKOUT="$PWD"` and `NIX=/var/home/core/src/weforge-infra/bin/nix tests/run --quick`, as the README's checking section shows; if Nix cannot run on the host, record that and run `git diff --check`.

```bash
git add docs/superpowers
git commit -m "Remove references to the operator's planning record from the spec and plan"
```

- [ ] **Step 4: Patch, merge, close**

Open and ship the patch, its description ending `Resolves issue <sub-issue full id>.` Then `rad issue state --solved <sub-issue id>` if ship did not, and comment on `<HOME>` with the sub-issue, patch and merged commit.

### Task 12: weforge-docket

**Files:**
- Worktree of `/var/home/core/src/weforge-docket` at `/var/mnt/scratch/worktrees/weforge-docket/public-planning`
- Modify: `docs/superpowers/specs/2026-10-24-issue-follow-through-loop-design.md:91,128,138,716`
- State: one sub-issue and one patch in weforge-docket.

- [ ] **Step 1: Open the sub-issue**

As Task 11, Step 1, with the file and four lines as of `6617989`, the rule (each sentence stands on its own: the constraint at line 91 says records stay in repositories and coding-agent workflows; the position quoted at lines 128 and 138 becomes the design's own reasoning without attributing it; the input at line 716 goes), the completion test and the check.

- [ ] **Step 2: Edit, search, check, commit**

Edit the four lines. Run the search of Task 11, Step 3's first line. Expected: nothing. Then, with `CARGO_BUILD_JOBS=2` and `CARGO_TARGET_DIR` outside the worktree: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: exit 0.

```bash
git add docs/superpowers/specs/2026-10-24-issue-follow-through-loop-design.md
git commit -m "Remove references to the operator's planning record from the design"
```

- [ ] **Step 3: Patch, merge, close**

As Task 11, Step 4.

---

## Phase D: completion

### Task 13: The completion search, the evidence and the close

**Files:**
- Create: `docs/evidence/2026-10-public-planning.md` (from the running notes), in a fresh worktree from `rad/main` after Task 9's merge, or on the existing branch rebased onto `rad/main`
- Test: `checks/check.py`

- [ ] **Step 1: Run the completion search**

```sh
for r in weforge-commons weforge weforge-docket weforge-explorer gazette-works pentaxis93-nix-config; do
  git -C /var/home/core/src/$r fetch -q rad
  echo "== $r"; git -C /var/home/core/src/$r grep -n -i -E -f "$TERMS" rad/main; git -C /var/home/core/src/$r grep -n -E "$ID" rad/main
done
```

Then, in each of the six repositories, Task 10's Step 1 over every issue and patch (`rad issue list --all`, `rad patch list --all`, `rad issue show`, `rad patch show -v`). Expected: every match is a generic use the terms file lists; nothing refers to the record. A match that does is fixed in its repository before this task goes on.

- [ ] **Step 2: Write the evidence**

In the form of `docs/evidence/2026-10-weforge-commons.md`: one numbered step per part with its command and observed result: the spec's commit; the terms file's repository, path and merged commit, without its contents; `<HOME>`; the documents patch and `<DOCS_COMMIT>` with the check; each Radicle object edited, with the confirmation from mani and the seed and the note that the objects' history keeps the earlier text; each sub-issue, patch, merged commit and check; the completion search, naming the repositories searched, the object counts, each remaining match with its judgment, and that it found nothing referring to the record, without reproducing a term; that the operator's own records were updated; and anything left for the operator. Name no term and no identifier.

- [ ] **Step 3: Search, check, commit, patch, merge**

Run Task 9, Step 1's search over the worktree, then `python3 checks/check.py`. Expected: nothing that refers to the record; exit 0.

```bash
git add docs/evidence/2026-10-public-planning.md
git commit -m "Record how WeForge's planning moved into its issues"
```

Open the patch (`Part of home issue <HOME>.`) and ship it.

- [ ] **Step 4: Close the home issue last**

Run: `rad issue show <id> --repo <rid> --header` for both sub-issues. Expected: `closed (solved)` for each.

```sh
rad issue comment <HOME> -m "All parts done; evidence in docs/evidence/2026-10-public-planning.md on main at <commit>."
rad issue state --solved <HOME>
rad sync --announce
```

Report to the caller: `<HOME>`, `<DOCS_COMMIT>`, the two sub-issues and their merged commits, the evidence commit, and that the completion search found nothing.
