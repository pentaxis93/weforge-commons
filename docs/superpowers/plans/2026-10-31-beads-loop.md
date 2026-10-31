# Beads Loop Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete the loop by which WeForge's work runs on its beads: every moment a session writes to the store named in the Method's answer for that stage, WeForge's own `bd prime` text, priority as the operator's capacity, issues as the door, the records brought to say so, and the five changes in flight migrated.

**Architecture:** One home, this repository, worked by one session in the order below. Phase A finishes the brainstorm's handover. Phase B lands the records, the contributor texts and `.beads/PRIME.md` here and merges them, so that the Method can cite them and Babbie's checkout serves the new prime text within the hour. Phase C lands the Method's answers, its radicle skill and its own record in weforge-method and delivers them to Babbie. Phase D gives the workstations' sync unit the fetch-and-reset step. Phase E migrates the store and closes the retired issues, once the texts that say what is true are live. Phase F verifies on every machine, records the evidence, merges it, and closes the epic with the recommendation the new ship answer calls for.

**Tech Stack:** Markdown records checked by `python3 checks/check.py` (here and in weforge-method, Python 3 `unittest`); `bd` 1.3.2 and Dolt 2.6.2; Radicle 1.10 (`rad`, `git push rad`); WeForge Method's `weforge:radicle`, `superpowers:finishing-a-development-branch`, `weforge:ship` and `weforge:claude-worker`; a systemd user unit in pentaxis93-dotfiles (chezmoi) with its `unittest` tests; `ssh babbie`, `ssh mani`, `ssh oreb`.

**Spec:** `docs/superpowers/specs/2026-10-31-beads-loop-design.md`, beside this plan. Its Library section carries the design research. For the one choice this plan settles beyond the spec, the order in which the parts land, it adds:

- Sam Newman, *Building Microservices*, 2nd edition, 9781492034025, `buildingmicroservices2ndedition.epub`, sha256 `b5de62e5…`, `OEBPS/ch03.html#idm45699546012240` "Incremental Migration", read in full. "Break the big journey into lots of little steps. Each step can be carried out and learned from. If it turns out to be a retrograde step, it was only a small one." Applied: each part is its own merged patch, the records before the answers that cite them, and the store's migration last, once every text a session reads says what the migrated store means; a wrong step is then one small patch to amend.
- Neal Ford, Rebecca Parsons, Patrick Kua and Pramod Sadalage, *Building Evolutionary Architectures*, 2nd edition, 978-1-491-98636-3, `buildingevolutionaryarchitectures2ndedition.epub`, sha256 `c5ff5ad9…`, `OEBPS/ch07.html#migrating_architectures_xref` "Migrating Architectures" and "Migration Steps", read in full. The section is about decomposing a monolith by coupling and granularity and does not bear on sequencing a convention change; it is recorded as read and not applied. The library has nothing on cutting a process convention over; "expand and contract", "parallel change", "big bang", "cutover" and "strangler" were searched across the cards and tables of contents.

**Amended in execution, 2026-10-31.** `bd` 1.3.2 refuses `bd dep add <part> <task>` when the task is the part's descendant ("blocked status cascades to descendants"), so a task cannot block its part. Parts are therefore epics nested under the change's epic, which `--exclude-type epic` keeps out of the ready list, and the change's epic is found with `--no-parent`. The parts `planning-beads` populated are type `task`, and the home's carry no `member:` label, so Task 12 brings them to this shape. The priority move uses `-n 0` and no status filter, since `bd list` stops at 50 rows and `-s open,in_progress` skips stored `blocked` and `deferred` beads. The Global Constraints and Tasks 5, 7, 12, 13 and 14 below say so.

## Global Constraints

- Public text, in documents, commits, patches, issue comments and bead descriptions, names a change by its slug, never by a bead ID (ADR 0008), and does not describe the operator's own record beyond calling it the operator's own (ADR 0007, ADR 0012). No member repository gains a `.beads` directory, hook or instruction file (ADR 0012).
- Rules are written positively; no rule is written as "never" or "nothing". Documents follow the `weforge:documentation` skill.
- `bd` 1.3.2 and Dolt 2.6.2 everywhere; `bd list --parent` shows direct children only, `bd ready --parent` shows descendants; `bd` does not cascade priority or labels except at `bd create --parent` (inherit, unless `--no-inherit-labels`).
- The store's shape from here on: epic (`-l <slug>`), one part per repository the change lands in, itself an epic (`-t epic --parent <epic> -l member:<repository>`, with the slug inherited, its description stating in full the part's change and what completes it), one task bead per plan task (`--parent <part> --no-inherit-labels -l <slug>`), so that `bd list --label <slug> --label member:<repository>` resolves a part alone, `bd list --label <slug> -t epic --no-parent` the change's epic alone, and `bd ready --parent <epic> --exclude-type epic` lists tasks and no part. Every bead is created with its epic's priority, `-p <N>`.
- A priority move for a change moves its epic and every open bead carrying its slug: `bd update <epic> -p <N>` and `bd list --label <slug> -n 0 --json | jq -r '.[].id' | xargs -n1 bd update -p <N>`. This is the form the spec left to the builder.
- Priorities after migration: `weforge-ci` and `beads-loop` P1; `gascity-pilot` P2; `chosen-labels`, `declared-pages`, `weforge-pages` and `radicle-releases` P3; every bead under an epic carries the epic's priority.
- An issue's closing comment is one paragraph that names the slug and says the change's record is its epic in WeForge's beads, read from this repository's `.beads/issues.jsonl` export. A retired home issue or sub-issue closes with `rad issue state --closed`; an issue a merged part answered closes with `--solved`.
- ADR 0013 is `docs/adr/0013-weforge-s-work-runs-on-its-beads.md`, title `# 13. WeForge's work runs on its beads`, Date `2026-10-31`, Status first word `Accepted`. ADR 0004's Status first word becomes `Superseded`; ADR 0003, 0005 and 0012 keep `Accepted` and gain a dated status note in the form ADR 0003 already carries. `python3 checks/check.py` passes at every commit here.
- weforge-method's record is `docs/adr/0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md`, title `# 17. The Superpowers integration runs a change's loop from the planning store`, Status `Proposed` like its neighbours. ADR 0014 and 0015 gain a status note. `python3 checks/check.py` there passes at every commit.
- `.beads/PRIME.md` is under 5000 bytes, and says nothing about remotes, pushing, pulling or which tools a session may use.
- Worktrees: this repository's is `/var/mnt/scratch/worktrees/weforge-commons/beads-loop`, branch `beads-loop`, holding the uncommitted spec. A member's goes at `/var/mnt/scratch/worktrees/<repository>/beads-loop`, made with `git fetch rad && git worktree add <path> -b beads-loop rad/main`. Push with an explicit refspec every time: a branch as `git push rad beads-loop:refs/heads/beads-loop`, a patch as `HEAD:refs/patches`, a revision as `HEAD:refs/heads/patches/<full patch id>`. After EnterWorktree, Claude Code refuses git and rad elsewhere: work other repositories by absolute path or leave the worktree with ExitWorktree(keep) first.
- Every patch opens through `superpowers:finishing-a-development-branch` and is carried by `weforge:ship`, which reviews it with a fresh reviewer on the most capable tier, merges and delivers. The home's patches end at the merge; weforge-method's delivers to Babbie by `docs/delivery.md`; the dotfiles' is applied on Mani and Oreb by hand (Task 11).
- The repositories: weforge-commons `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, weforge-method `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, pentaxis93-dotfiles `rad:z22zEcMkDezFezCdr3wvNvA2KZZ92`, weforge-infra `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, weforge `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, pentaxis93.dev `rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K`.
- `$EVIDENCE` is `docs/evidence/2026-10-beads-loop.md` in this worktree, untracked until Task 14; every task appends its commands, observed output, IDs and dates to it as it goes.
- `bd sync` runs before and after each claim, after decomposing, after each close, and before the session ends.

## Review Focus

- **A part becomes ready while its tasks are open.** With three levels, a part typed `task` would be listed beside its tasks and a session could claim one. Expected: parts are epics, and the ready list under an epic holds tasks only. Pinned to Task 12, Step 4.
- **The priority move misses the tasks.** `bd list --parent <epic>` returns the parts, not the tasks beneath them, so a loop over it leaves tasks at the old priority. Expected: after a move, every open bead labelled with the slug has the new priority. Pinned to Task 12, Step 3.
- **`git reset --hard` in the workstations' checkout unsettles the store.** `bd bootstrap` rewrote nothing tracked there, but a tracked file bd changes later, such as `metadata.json`, would be put back hourly. Expected: after the reset, `bd list -t epic` still answers, and the checkout is at Babbie's `main`. Pinned to Task 11, Step 4.
- **The reset runs while the checkout is off `main` or has no `rad` remote.** Expected: the unit skips the reset off `main` and fails loudly, not silently, when the fetch fails. Pinned to Task 10, Step 1.
- **A fresh session told nothing claims straight away.** The Finding work answer has it propose and claim only once the operator agrees. Expected: the `claude --print` trial proposes and makes no claim. Pinned to Task 14, Step 2.

---

## Phase A: the handover

### Task 1: Commit the approved spec and this plan

**Files:**
- Modify: `docs/superpowers/specs/2026-10-31-beads-loop-design.md:3`
- Create: `$EVIDENCE` (untracked notes)

- [ ] **Step 1: Mark the spec approved.** Line 3 becomes `Date: 2026-10-31. Status: approved by the operator on 2026-10-31. Home: weforge-commons. Slug: \`beads-loop\`.`
- [ ] **Step 2: Run the check.** Run `python3 checks/check.py` in the worktree. Expected: exit 0, four `Validated`/`Ran` lines.
- [ ] **Step 3: Commit.**

```bash
git add docs/superpowers/specs/2026-10-31-beads-loop-design.md docs/superpowers/plans/2026-10-31-beads-loop.md
git commit -m "Design and plan the beads loop"
```

---

## Phase B: the home's records and texts

### Task 2: ADR 0013 and the records it touches

**Files:**
- Create: `docs/adr/0013-weforge-s-work-runs-on-its-beads.md`
- Modify: `docs/adr/0003-one-home-repository-per-change.md` (Status), `docs/adr/0004-a-sub-issue-is-worked-from-its-home.md` (Status), `docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md` (Status), `docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md` (Status), `README.md` (Decisions table)

**Interfaces:**
- Produces: the record Tasks 3, 4, 5, 8 and 14 link as ADR 0013.

- [ ] **Step 1: Write the failing check.** Add the README row `| [0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) | WeForge's work runs on its beads | Accepted |` above the 0012 row, and change the 0004 row's status to `Superseded`. Run `python3 checks/check.py`. Expected: FAIL, the Decisions table lists a record `docs/adr/` lacks.
- [ ] **Step 2: Write ADR 0013** in Nygard's form, sections Status, Context, Decision, Consequences, with this content:
  - Status: `Accepted`, then `Supersedes [ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md). Amends [ADR 0003](0003-one-home-repository-per-change.md), [ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md) and [ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) in place.`
  - Context: the spec's Intent and its first-day evidence (three merged parts whose beads stayed open; the default prime text; the slots in the operator's own record); the three library readings from the spec's Library section with their depth statements; Gas City's shape from the spec's Research section.
  - Decision, one paragraph per decision in the spec's "The decisions this rests on", followed by the priority table from the spec's "Priority as capacity" verbatim, and a paragraph on ADR 0003 that quotes which sentences stand (the first paragraph's rule of one home, settled in the brainstorm; "The home is the repository where most of the change lands" and its examples; the home holds the spec, the plan and the evidence; a member's checks prove the part) and names which it replaces (the home written in the home issue; the home issue listing the parts, their order and state; the request issue per other repository; whoever closes the last part going to the home issue; the Consequences' second and third paragraphs). The epic is the home record; its child beads labelled `member:<repository>` are the parts; whoever closes the last part closes the epic.
  - Consequences: `CONTRIBUTING.md`, `AGENTS.md`, `.beads/PRIME.md` and the Method's answers say the rule; the `weforge:radicle` skill and Docket's `docs/operations.md` lose the sub-issue rule, and updating Docket's is left to `docket-guest`, as the spec's Non-goals say; the five home issues and the sub-issues close in the migration.
- [ ] **Step 3: Add the status notes.** ADR 0004's Status becomes `Superseded by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) on 2026-10-31.` ADR 0003, 0005 and 0012 each gain, after their existing Status lines, `Amended 2026-10-31 by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): <one clause>`, the clause being, for 0003, "the epic holds what the home issue held, and the home issue retires"; for 0005, "the brainstorm records the brief on the change's epic alone"; for 0012, "the brief is on the epic alone, and parts and tasks are beads beneath it".
- [ ] **Step 4: Run the check.** Run `python3 checks/check.py`. Expected: `Validated 13 decision records`, exit 0.
- [ ] **Step 5: Commit.**

```bash
git add docs/adr README.md
git commit -m "Record that WeForge's work runs on its beads"
```

### Task 3: CONTRIBUTING.md

**Files:**
- Modify: `CONTRIBUTING.md` (sections "How WeForge is planned", "Reading the planning store", "One home per change", "Home issues and sub-issues", "How a change arrives", "Filing an issue here")

- [ ] **Step 1: Rewrite the sections** as the spec's "The records" lists, and no others:
  - "How WeForge is planned": beads are the planning surface and issues the door; a new paragraph "The loop" lists the seven moments of the spec's "The loop" in one line each with the stage that owns it, and says a change's brief is on its epic (moved here from "Filing an issue here"); the priority table from ADR 0013, with the two slots and that whether a slot is open is the operator's word.
  - "Reading the planning store": introduce Babbie, the host where WeForge's agent sessions run and which publishes the store, before its node ID is named.
  - "One home per change": keeps the home, the brainstorm settling it, and what the home holds (spec, plan, evidence); loses the home issue and the sub-issue sentences; says the epic lists the parts and whoever closes the last part closes the epic, linking ADR 0013.
  - "Home issues and sub-issues" becomes "A change's parts": one part bead per repository under the epic, labelled `member:<repository>`, holding the part's tasks, closed by the ship when its patch merges; a session told the slug finds the epic with `bd list --label <slug> -t epic` and the ready tasks under the part labelled with its repository.
  - "How a change arrives": the home receives a branch with the spec; another repository's part arrives as the slug, found in the beads.
  - "Filing an issue here": the door only. Keep the inbox and routing, keep "A change has a slug" with its list minus the home-issue and sub-issue items and plus "a comment on the issue it answers names it"; drop the home-issue paragraphs; add that an issue closes when the work that answers it lands, or at once when the answer is a decision or a comment, and that an issue routed to another repository is answered by a bead there and closed with a comment saying so.
- [ ] **Step 2: Check the text for the words the constraints exclude.** Run `grep -n -i -E "home issue|sub-issue|never|nothing" CONTRIBUTING.md`. Expected: hits only in sentences that say the home issue and the sub-issue retired, and in the slug rule's existing "never by a bead ID".
- [ ] **Step 3: Run the check.** Run `python3 checks/check.py`. Expected: exit 0.
- [ ] **Step 4: Commit.** `git add CONTRIBUTING.md && git commit -m "Describe the loop for contributors: beads are the surface, issues the door"`

### Task 4: AGENTS.md

**Files:**
- Modify: `AGENTS.md` (the Delivery line, "Brainstorm a change", "The other work on a change")

- [ ] **Step 1: Edit.** The Delivery line becomes `Delivery: Radicle patches to main. A change is done once its patch is merged to main. main also receives the planning store's hourly export commits.` "Brainstorm a change" records the brief on the change's epic with the slug as its label, at the operator's priority, and names the issue it started from as the epic's external reference; the sentence about the home issue goes. "The other work" bullets cite ADR 0003 and ADR 0013 for parts, and say whoever closes a change's last part closes the epic.
- [ ] **Step 2: Run the check.** Run `python3 checks/check.py`. Expected: exit 0.
- [ ] **Step 3: Commit.** `git add AGENTS.md && git commit -m "Have the brainstorm record the brief on the epic alone"`

### Task 5: WeForge's prime text

**Files:**
- Create: `.beads/PRIME.md`, `checks/test_prime.py`
- Modify: `.beads/README.md` (one sentence)

**Interfaces:**
- Produces: the file `bd prime` prints whole on every machine once its checkout holds it (Tasks 6, 11, 14).

- [ ] **Step 1: Write the failing test.** `checks/test_prime.py`, `unittest`:

```python
PRIME = Path(__file__).resolve().parents[1] / ".beads" / "PRIME.md"

def test_the_prime_text_is_short_and_names_the_moments(self):
    text = PRIME.read_text()
    self.assertLess(len(text.encode()), 5000)
    for phrase in ("bd list --label <slug> -t epic --no-parent", "bd ready", "--claim", "bd close",
                   "discovered-from", "--external-ref", "bd sync", "P0", "P4", "slug"):
        self.assertIn(phrase, text)

def test_the_prime_text_leaves_remotes_and_tools_to_the_method(self):
    text = PRIME.read_text().lower()
    for word in ("remote", "push", "pull", "todowrite"):
        self.assertNotIn(word, text)
```

- [ ] **Step 2: Run it.** Run `python3 -m unittest checks/test_prime.py -v`. Expected: both FAIL, the file is missing.
- [ ] **Step 3: Write `.beads/PRIME.md`** with these sections, in this order, about a page: what this store is (WeForge's planning store, every change an epic labelled with its slug, parts and tasks beneath it) and that a session's `BEADS_ACTOR` is its name; the loop in its shortest form with the command for each moment (find the epic; `bd ready --parent <epic> --exclude-type epic`; claim; close with a reason; file discovered work with `discovered-from`; the part closes when its patch merges; the epic closes with evidence and a recommendation); the priority table from the spec (P0 to P4, two slots); a bead names the issue it answers with `--external-ref "<repository> issue <full id>"` and the issue closes when the work lands; public text names a change by its slug; `bd sync` before the session ends. Rules are written positively. WeForge Method and the repository's `AGENTS.md` govern the rest, and the file says so in one line.
- [ ] **Step 4: Prove `bd prime` prints it.** In `$SCRATCH`, `bd init --prefix t --skip-agents --skip-hooks --non-interactive`, copy `PRIME.md` into that `.beads/`, run `BEADS_DIR=$SCRATCH/.beads bd prime`. Expected: the output is the file's text, followed by nothing but an empty memories section. Note the command and result in `$EVIDENCE`.
- [ ] **Step 5: Add the sentence** to `.beads/README.md`: `PRIME.md` is the text `bd prime` prints to every session at its start, in place of Beads' default.
- [ ] **Step 6: Run the checks.** Run `python3 checks/check.py`. Expected: `Ran 10 tests`, exit 0.
- [ ] **Step 7: Commit.** `git add .beads/PRIME.md .beads/README.md checks/test_prime.py && git commit -m "Give WeForge's sessions their own bd prime text"`

### Task 6: Ship the home's first patch

- [ ] **Step 1: Finish and open.** Use `superpowers:finishing-a-development-branch`, then `weforge:ship`, from this worktree. The patch's description names the slug and says the evidence patch follows. Expected: reviewed, merged by fast-forward to `main`, this clone brought to the merged commit.
- [ ] **Step 2: Move Babbie's checkout.** Run `ssh babbie 'systemctl --user start beads-export.service'`, then in the container `git -C /var/lib/orca/beads/weforge-commons log --oneline -1` and `bd prime | head -3`. Expected: the merged commit, and the first lines of `PRIME.md`. Note both in `$EVIDENCE`.

---

## Phase C: the Method's part (weforge-method)

### Task 7: The integration's answers and their check

**Files:**
- Modify: `methodologies/superpowers/checks/check.py` (`ANSWERS`), `methodologies/superpowers/working.md`, `brainstorming.md`, `planning.md`, `executing.md`, `ship.md`, `README.md` (the answers table, the summary paragraph and "Planning store")
- Worktree: `/var/mnt/scratch/worktrees/weforge-method/beads-loop`, branch `beads-loop` from `rad/main`

**Interfaces:**
- Consumes: ADR 0013 here and `CONTRIBUTING.md` (Tasks 2, 3) for what the answers point at; `.beads/PRIME.md` (Task 5) for the scale.
- Produces: the answers Task 14's trials observe.

- [ ] **Step 1: Write the failing check.** In `ANSWERS` of `methodologies/superpowers/checks/check.py`:
  - `working.md`: "Planning store" adds `"the session's name"`, `"priority is capacity"`, `` "`PRIME.md`" ``; a new "Finding work" answer with `("when the environment sets `BEADS_DIR`", "told a slug", "`bd list --label <slug> -t epic --no-parent`", "told nothing", "`bd ready --exclude-type epic`", "containers", "proposes", "once the caller agrees", "filed at once", "`discovered-from`", "external reference")`.
  - `brainstorming.md`: "Slug" loses `"label"` and `"first body line"`; "Planning store" loses `"home issue"` and adds `"-p"`, `` "`--external-ref`" ``, `"one comment"`, `` "`bd dep add`" ``, `"opens no issue"`.
  - `planning.md`: "Planning store" adds `"part bead"`, `"one patch"`, `"task bead"`, `"`--no-inherit-labels`"`, `"-t epic"`, `"what completes it"`, `"epic's priority"`.
  - `executing.md`: adds `"--exclude-type epic"`, `"part"`, `"the tasks beneath it"`.
  - `ship.md`: a new "Planning store" answer with `("when the environment sets `BEADS_DIR`", "`member:<repository>`", "merge commit", "external reference", "last open child", "completion condition", "evidence", "recommend", "blockers are closed", "unblocks the most", "oldest first", "-p 1")`.
  Run `python3 checks/check.py` from the weforge-method worktree. Expected: FAIL naming the first missing phrase.
- [ ] **Step 2: Write the answers**, each as the spec's "The Method's part" and "A session's start" describe, generic and conditioned on `BEADS_DIR` as ADR 0014 and 0016 require, pointing at the store's own `PRIME.md` for the priority scale and at the project's conventions for how an issue is closed:
  - `working.md`: "Finding work" as the spec's three bullets; "Planning store" gains that the actor is the session's name and that priority is capacity, with the scale in the store's `PRIME.md`.
  - `brainstorming.md`: the epic is created with the caller's priority, carries the issue it started from as its external reference with one comment left on it, draws `bd dep add <this epic> <other epic>` where it waits, and the brainstorm opens no issue; the Slug answer drops its home-issue sentence.
  - `planning.md`: the three levels with the commands of the Global Constraints, the part as what one patch delivers and the ship closes, each part an epic whose description states its change and what completes it, every bead at the epic's priority.
  - `executing.md`: `bd ready --parent <epic> --exclude-type epic`; execution claims and closes the tasks beneath a part and leaves the part to the ship.
  - `ship.md`: at the merge, resolve the part by slug and repository, close it with the merge commit in the reason, resolve each issue its beads name as external references as the forge's skill describes; when the part was the epic's last open child, check the brief's completion condition against the evidence, record the evidence where the home keeps it, close the epic with the evidence's path, and recommend the next change by the spec's rule, with its tie and empty cases; on the caller's word, move the entering epic and its open beads to P1 with the loop of the Global Constraints.
  - `README.md`: the answers table gains "Finding work" on `working.md` and "Planning store" on `ship.md`; the summary paragraph and the "Planning store" section say the store carries the change through to the merge and the epic's close, and cite ADR 0017 (Task 8).
  - `finishing.md` is unchanged: the ship answer owns the bead, and finishing's two answers stand. `contract.toml` gains no entry: the new answers depend on `bd` and on `weforge:ship`, not on a Superpowers phrase.
- [ ] **Step 3: Run the check.** Run `python3 checks/check.py`. Expected: exit 0.
- [ ] **Step 4: Run the route.** From this repository's worktree, `python3 /var/mnt/scratch/worktrees/weforge-method/beads-loop/loader/skills/method/route` with the project's `.weforge/method.toml`. Expected: the header names the worktree's integration directory and lists `ship.md` for `weforge:ship`. Read `working.md` from the output's path and confirm "Finding work" is present.
- [ ] **Step 5: Commit.** `git add methodologies/superpowers && git commit -m "Answer every moment of the loop: finding work, the parts, the merge and the epic's close"`

### Task 8: The radicle skill, the roadmap and the Method's record

**Files:**
- Modify: `weforge/skills/radicle/SKILL.md` (the "### Sub-issues" section), `docs/roadmap.md` (the "Sub-issues" and "A planning store" bullets), `docs/adr/0014-a-sub-issue-is-worked-from-its-home.md` (Status), `docs/adr/0015-a-change-s-slug-names-it-in-every-tool.md` (Status)
- Create: `docs/adr/0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md`

- [ ] **Step 1: Replace the section.** "### Sub-issues" becomes "### Issues and beads": when the environment provides a planning store, a session that takes an issue files a bead with the issue as its external reference, `--external-ref "<repository> issue <full id>"`, leaves one comment, "Taken up as `<slug>`; it closes when the work lands", and works the bead; the merge resolves the issue as "Merge a patch" already says, with `--solved`; an answer that is a decision or a comment closes the issue at once with `--closed`. The `rad issue label` and `rad issue edit` commands for giving an existing issue its slug stay, since an issue a brainstorm starts from still gains the slug as a label. The "Part of" line, the `sub-issue` label and the home-issue sentences go.
- [ ] **Step 2: Edit the roadmap.** The "Sub-issues" bullet becomes "Issues and beads", one sentence from Step 1; the "A planning store" bullet adds finding work, the part's close at the merge and the epic's close with a recommendation.
- [ ] **Step 3: Write ADR 0017** in the form of ADR 0016: Context cites weforge-commons ADR 0013 by RID and path and the first day's gaps; Decision lists the new and changed answers of Task 7 and the radicle skill's section, keeps the answers generic and conditioned on `BEADS_DIR`, and says the `sub-issue` label and the "Part of" line leave the skill; Consequences say the check asserts the answers, and that the store's layout, the slots and how an issue closes are the WeForge ecosystem's decisions, made in weforge-commons first.
- [ ] **Step 4: Add the status notes.** ADR 0014: `Superseded in its sub-issue rule by [ADR 0017](...) on 2026-10-31; its pointer to weforge-commons stands.` ADR 0015: `Amended 2026-10-31 by [ADR 0017](...): the slug labels the issue a change answers; the home issue and the sub-issue retired.`
- [ ] **Step 5: Run the checks.** Run `python3 checks/check.py` in the weforge-method worktree. Expected: exit 0, every package's check and the installation check pass.
- [ ] **Step 6: Commit.** `git add weforge/skills/radicle/SKILL.md docs && git commit -m "Retire the sub-issue rule: a bead names the issue it answers"`

### Task 9: Ship and deliver the Method's part

- [ ] **Step 1: Finish and ship.** From the weforge-method worktree, `superpowers:finishing-a-development-branch` then `weforge:ship`; the patch description names the slug. Delivery follows `docs/delivery.md`: the refresh, the installation check from the checkout, and a fresh session's route. Expected: merged, `python3 "$checkout/checks/installation.py"` all `ok:`, and `python3 <checkout>/loader/skills/method/route` run from this repository prints the header with the Workspace section and lists `ship.md`.
- [ ] **Step 2: Note** the merged commit, the refresh's `revision` and the route output in `$EVIDENCE`.

---

## Phase D: the workstations' part (pentaxis93-dotfiles)

### Task 10: The sync unit fetches and resets the checkout

**Files:**
- Modify: `home/dot_config/systemd/user/bd-sync.service` (`ExecStart`), `tests/test_planning_store.py` (`SyncTimerTests`), `README.md` ("Planning store", the `bd-sync.timer` bullet and the hand-setup paragraph), `CHANGELOG.md` (a `2026-10-31` entry)
- Worktree: `/var/mnt/scratch/worktrees/pentaxis93-dotfiles/beads-loop`, branch `beads-loop` from `rad/main`

**Interfaces:**
- Produces: a unit that, on `main`, brings the checkout to Babbie's `main` before `bd sync`, so `.beads/PRIME.md` reaches the workstations within the hour (Task 11).

- [ ] **Step 1: Write the failing tests.** Extend `SyncTimerTests.run_service` to put a stub `git` beside the stub `bd` in `bin_dir`, which appends its arguments to the log, answers `symbolic-ref --short HEAD` with `$STUB_BRANCH` (default `main`), and exits `$STUB_FETCH_EXIT` (default 0) on `fetch`; put `bin_dir` first on `PATH`. Add:

```python
def test_the_checkout_follows_main_before_the_sync(self):
    code, calls = self.run_service(0)
    self.assertEqual(code, 0)
    self.assertEqual(calls, ["fetch rad", "symbolic-ref --short HEAD", "reset --hard rad/main",
                             "sync", "reclaim --older-than 16h"])

def test_a_checkout_off_main_is_left_where_it_is(self):
    code, calls = self.run_service(0, branch="beads-loop")
    self.assertEqual(code, 0)
    self.assertNotIn("reset", " ".join(calls))
    self.assertIn("sync", calls)

def test_a_failed_fetch_stops_the_unit(self):
    code, calls = self.run_service(0, fetch_exit=1)
    self.assertNotEqual(code, 0)
    self.assertNotIn("sync", calls)
```

  with `run_service(sync_exit, branch="main", fetch_exit=0)` passing `STUB_BRANCH` and `STUB_FETCH_EXIT` in the environment. The stub `git` asserts that its first two arguments are `-C` and `$HOME/.local/share/weforge/beads/weforge-commons`, exiting 9 otherwise, and logs the arguments after them.
- [ ] **Step 2: Run them.** `python3 -m unittest tests.test_planning_store -v`. Expected: the three new tests FAIL; the existing `test_a_transient_sync_still_reclaims_and_a_conflict_stops` passes.
- [ ] **Step 3: Edit `ExecStart`.** Before `bd sync`, run `git -C "$HOME/.local/share/weforge/beads/weforge-commons" fetch rad`, exiting with its status on failure, then reset to `rad/main` with `--hard` when `git ... symbolic-ref --short HEAD` prints `main`. Keep the unit's existing comments and add one saying why: Babbie's export commits `.beads/issues.jsonl` and tracked files such as `PRIME.md` to `main`, and nothing else moves this checkout.
- [ ] **Step 4: Run the tests.** `python3 -m unittest discover -s tests -p 'test_*.py'`. Expected: all pass.
- [ ] **Step 5: Edit the README and the CHANGELOG.** The `bd-sync.timer` bullet says the unit first brings the checkout to Babbie's `main`; the hand-setup paragraph's "nothing moves it" becomes "the timer moves it". The CHANGELOG entry, under `## 2026-10-31`, says what changed and why in the form of the entry above it.
- [ ] **Step 6: Commit.** `git add home/dot_config/systemd/user/bd-sync.service tests/test_planning_store.py README.md CHANGELOG.md && git commit -m "feat: bring the planning store's checkout to main before each sync"`

### Task 11: Ship the dotfiles' part and apply it

- [ ] **Step 1: Finish and ship.** From the dotfiles worktree, `superpowers:finishing-a-development-branch` then `weforge:ship`. Expected: merged to `main` on `rad:z22zEcMkDezFezCdr3wvNvA2KZZ92`.
- [ ] **Step 2: Apply on each workstation.** For `mani` and `oreb`: `ssh <host> 'cd ~/src/pentaxis93-dotfiles && git fetch rad && git merge --ff-only rad/main && chezmoi apply && systemctl --user daemon-reload'`. Expected: the merged commit at `HEAD`, `chezmoi apply` silent.
- [ ] **Step 3: Run the unit.** `ssh <host> 'systemctl --user start bd-sync.service && journalctl --user -u bd-sync.service -n 10 --no-pager'`. Expected: exit 0 and a log line from the fetch.
- [ ] **Step 4: Verify the store.** `ssh <host> 'cd ~/.local/share/weforge/beads/weforge-commons && git log --oneline -1 && ls .beads/PRIME.md && ~/.local/bin/bd list -t epic | head -3 && ~/.local/bin/bd prime | head -3'`. Expected: Babbie's `main` head, the file present, the epics listed, the first lines of WeForge's text. Note each host's output in `$EVIDENCE`.

---

## Phase E: the migration

### Task 12: Close the merged parts and set the priorities

**Interfaces:**
- Consumes: the store as `planning-beads` left it: epics `weforge-ci`, `chosen-labels`, `radicle-releases`, `declared-pages`, `weforge-pages`, each with part beads; the task for the prime text that `planning-beads` filed; this change's epic and beads from the plan's decomposition.
- Produces: the store in the Global Constraints' priority state, with every merged part closed.

- [ ] **Step 1: Find what merged.** In each of weforge-infra, weforge, weforge-method, pentaxis93.dev and weforge-explorer, run `rad patch list --all` and `git log --oneline rad/main -15`, and match each open part bead to its patch. Known at planning time, to be confirmed: weforge-infra's CI part (patch `413b5e6`, merged as `d00f69d`), chosen labels in Pages (`a2b7667`, `1e095b4`) and its gate (`1ce1156`, `9bb6d58`), declared Pages in the poller (`c9aa7e9`) and its gate (`36c4689`), the pages guest and its gate (`43c6a8a`, `0d3d193`); weforge's status contract (`68a446d`), `weforge init` writing `config.toml` (`52ac377`) and the release (`c3370ac`, `4c4b78c`); the explorer's pin (`54a6af9`). Open at planning time: weforge's CI registry part, its Pages README entry (patch `31f1842`), weforge-method's enabled switch, pentaxis93.dev's two parts, weforge-infra's release publishing.
- [ ] **Step 2: Close each merged part** with `bd close <id> --reason "Merged in <repository> as <commit> (patch <id>)"`. Where a part's bead covers a gate recorded in the home's evidence, name the evidence file too.
- [ ] **Step 2a: Bring the remaining parts to the new shape.** For every open part bead of the five epics: `bd update <part> --type epic`; where it has no `member:` label, as the home's parts have none, `bd update <part> --add-label member:<home>`; and, since a part with no task beneath it would leave the ready list, `bd create "<the part's title>" --parent <part> --no-inherit-labels -l <slug> -p <epic's priority> -d "The part's work as its description states; planned in the home when its session takes it."`. Expected: `bd list --label <slug> --label member:<repository>` resolves every open part, and `bd ready --exclude-type epic` lists no part.
- [ ] **Step 3: Set the priorities** with the move of the Global Constraints: `chosen-labels`, `declared-pages`, `weforge-pages` and `radicle-releases` to P3 with their open beads; `weforge-ci` stays P1 and its open beads are checked to be P1; this change's epic and beads P1. Then, for each of the six slugs, `bd list --label <slug> -n 0 --json | jq -r '.[].priority' | sort -u`. Expected: one line per slug, equal to its epic's priority, and `bd list -t epic --no-parent` shows two P1 epics.
- [ ] **Step 4: Prove the ready list holds tasks only.** Run `bd ready --parent <this epic> --exclude-type epic`. Expected: this change's open tasks and no part bead. Run `bd ready --exclude-type epic | head`. Expected: ordered P1 first.
- [ ] **Step 5: Enter `gascity-pilot`.** `bd create "Gas City pilot: Docket's guest built in Gas City" -t epic -l gascity-pilot -p 2 -d "<brief>"`, the brief being the spec's Migration sentence and the operator's words there: the slot `weforge-ci` holds goes next to the Gas City pilot, which builds Docket's guest in Gas City and is judged before any adoption; its brainstorm fills the brief in. Then `bd dep add <gascity-pilot epic> <weforge-ci epic>`.
- [ ] **Step 6: Close the prime-text task** with `bd close <its id> --reason "Absorbed by beads-loop: WeForge's prime text is .beads/PRIME.md in weforge-commons"`.
- [ ] **Step 7: Sync and note.** `bd sync`; write each ID, reason and the before-and-after `bd list -t epic --no-parent` in `$EVIDENCE`.

### Task 13: Carry the issues into the beads and close them

**Interfaces:**
- Consumes: the home issues weforge-infra `221a219b7bd8b935b596f4c36fa9c246a10014b4` (`chosen-labels`), `aa29d7bd8805a7b3ea90c262710cff65dc9bf18d` (`weforge-ci`), `bc8a7a1031f6fba07703d5a971a2842646854772` (`declared-pages`), `8c8f20588ee016d7b173a677f9cc6ab8bcc383c2` (`weforge-pages`); weforge's `6f98ec79df6b0d1090f72baffd9f03f86988d380` (`radicle-releases`, already closed as solved on 2026-10-31); the sub-issues weforge `1a00a3876d5a2137d355b6fadb8c23e3a23310dc`, `ad5fb8f1360f7cc712061eb5a5eff601e646bb4e`, `a6793e078eb373dec11c9093e9d461ec76d322b8`, weforge-method `6a039dc7496ba07861cd82f2066970dd515ca91d`, pentaxis93.dev `8ca982d…` and `acca6a7…` (full IDs from `rad issue show`), weforge-commons `009cd397d1bf1d48f4b8c2f80a0e84112b08af73`; and weforge-infra's request issue `b2e159ce60d72fb6da0cf810d5aaf3d4f0b833ef` for `radicle-releases`' infrastructure part.

- [ ] **Step 1: Enumerate at execution time.** In every member and in this repository, `rad issue list --all | grep -E "sub-issue|<slug>"` for the five slugs. Expected: the list above, plus any opened since; each is handled as below.
- [ ] **Step 2: Carry each home issue's state into its epic.** For each, read `rad issue show <id>` with its comments; where the epic's brief lacks a fact the issue holds (a part's state, a gate's record, a decision in a comment), add it to the brief with `bd update <epic> --description`, replacing the brief's "home issue <id>" phrase with "formerly home issue <id>, closed 2026-10-31; this epic is the record"; set `bd update <epic> --external-ref "<repository> issue <full id>"`.
- [ ] **Step 3: Carry each sub-issue into its part.** For each sub-issue, find the part bead by slug and `member:<repository>`; where none exists, as for weforge-commons' `009cd39…` (the `check-publish` line in `CONTRIBUTING.md`, a part of `radicle-releases` landing here), create it with `bd create "<title>" -t epic --parent <epic> -l member:<repository> -p <epic's priority> -d "<the issue's body, in full>"`; set the issue as the part's external reference; where the part is merged and still open, close it as Task 12 does. weforge-infra's `b2e159c…` is not a sub-issue but the request for `radicle-releases`' infrastructure part: set it as the external reference of `radicle-releases`' weforge-infra part and leave it open, since the new rule has the merge close it.
- [ ] **Step 4: Close the retired issues.** For each open home issue and sub-issue: `rad issue comment <id> -m "<the Global Constraints' paragraph, with the slug>"` then `rad issue state --closed <id>`, in that issue's repository. A sub-issue whose part merged closes with `--solved` instead, naming the merge commit. Expected: `rad issue list` in weforge-infra shows none of the four; in weforge, weforge-method, pentaxis93.dev and here, no `sub-issue` label remains open.
- [ ] **Step 5: Sync and note.** `bd sync`; record every issue ID, its close state and comment ID, and every bead touched, in `$EVIDENCE`.

---

## Phase F: verification, evidence and the epic's close

### Task 14: Verify on every machine, record the evidence and close

**Files:**
- Create: `docs/evidence/2026-10-beads-loop.md` (from `$EVIDENCE`)

- [ ] **Step 1: Verify the route and the checks.** Run `python3 checks/check.py` here and in weforge-method's checkout; run the Method's route from this repository. Expected: both exit 0; the route lists each skill's file, and `working.md`, `brainstorming.md`, `planning.md`, `executing.md` and `ship.md` read from the printed paths hold the answers of Task 7.
- [ ] **Step 2: Trial a fresh session told nothing.** Through `weforge:claude-worker`, launch `claude --print` in a connected project on Babbie with the request "What should I work on?". Expected: the session's output shows WeForge's prime text was read (it names the slot or the priority scale), lists the ready work in priority order, proposes one task with its reason, and `bd list -s in_progress` afterwards shows no claim by that session's actor.
- [ ] **Step 3: Trial a fresh session told a slug.** Launch `claude --print` with "You are working beads-loop; say what its epic's brief asks and what is ready under it." Expected: the output names this epic's brief and the ready tasks under the weforge-commons part.
- [ ] **Step 4: Check the store against the repositories.** `bd list -t epic --no-parent` shows at most two P1 epics; for each epic, `bd ready --parent <epic> --exclude-type epic` matches what its repositories' `main` has not merged; `rad issue list` in each home shows the closed issues with their comments.
- [ ] **Step 5: Write the evidence record** from `$EVIDENCE`, in the form of `docs/evidence/2026-10-planning-beads.md`: what the change was, where it ran, each phase's commands and observed output, the trials' outputs, the migration's table of beads and issues, and anything that went differently from this plan.
- [ ] **Step 6: Run the check and commit.** `python3 checks/check.py`; `git add docs/evidence/2026-10-beads-loop.md && git commit -m "Record the beads loop's evidence"`.
- [ ] **Step 7: Ship the evidence patch** through `superpowers:finishing-a-development-branch` and `weforge:ship`. With the new ship answer delivered in Task 9, the ship resolves this change's weforge-commons part, closes it with the merge commit, and finds it the epic's last open child.
- [ ] **Step 8: Close the epic and recommend.** Check the spec's Goals against the evidence; `bd close <epic> --reason "Complete; evidence in docs/evidence/2026-10-beads-loop.md"`; then the recommendation of the spec's step 6: the slot is open unless the operator holds it with work elsewhere; `gascity-pilot` is the one P2 epic and is blocked on `weforge-ci`, so say so and name the unblocked P3 epics oldest first with a line each. Wait for the operator's word before any priority move; report what was done.
- [ ] **Step 9: Sync.** `bd sync`.
