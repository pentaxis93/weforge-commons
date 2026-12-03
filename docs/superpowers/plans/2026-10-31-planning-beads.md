# Planning Beads Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make Beads WeForge's public planning surface: one store for the ecosystem in this repository, synced through a hub on Babbie, mirrored onto Radicle, read by every session at its start, and holding every change in flight as an epic.

**Architecture:** One home, this repository, worked by one session in the spec's order. Phase A finishes the brainstorm's handover (approved spec and this plan committed, home issue opened). Phase B lands this repository's documents and the mirror step on the `planning-beads` branch. Phase C brings up the store on the current Babbie by hand: pinned binaries, hub, tracked `.beads` files, the dedicated checkout in server mode, the session configuration, the mirror timers, and a controller restart that proves it all survives. Phase D works the three sub-issues (weforge-method, pentaxis93-dotfiles, pentaxis93-nix-config). Phase E populates the store from the table below. Phase F merges the home's patch, switches every checkout to `main`, publishes the first export and closes the change.

**Tech Stack:** `bd` 1.3.2 and Dolt 2.6.2 from their release pages; Python 3 (`checks/check.py`, `scripts/mirror_beads.py`, `unittest`); Git and Radicle 1.10 (`rad`, `git push rad`); systemd user units and a Quadlet drop-in on Babbie's CoreOS host, reached as `ssh babbie`; chezmoi (pentaxis93-dotfiles) and Nix (pentaxis93-nix-config); WeForge Method's `weforge:radicle`, `superpowers:finishing-a-development-branch` and `weforge:ship` for every patch.

**Spec:** `docs/superpowers/specs/2026-10-31-planning-beads-design.md`, beside this plan. Its Library section carries the design research (durable agent memory, durable execution, ticketing systems, a single source of truth, and the Kanban definition; the spec's record, library record, 1 to 5) and its Upstream read section the Beads documentation. For the two choices this plan settles beyond the spec, it adds two readings, kept privately in `pentaxis93-library: citations/weforge-commons/2026-10-31-planning-beads.md`; the record lists no corrections to the catalogue:

- A machine configured uniquely and maintained by hand (library record, 1), read in full. A server that is configured uniquely and maintained by hand is a risk, not an achievement: nobody can re-create it. Applied: the current Babbie is set up by hand because it is about to be powered down. Every hand step is therefore recorded in the evidence with its exact file and command. The store lives in the hub and on Radicle, not on the machine. The new Babbie's declaration (Task 14) reproduces the setup from that record.
- Snapshots and logs for bootstrapping state (library record, 2), read in full. A snapshot copies the current state, and a log carries the changes. A consumer that must rebuild needs the log, while a snapshot serves a reader of the present. Applied, as this plan's own judgement: `refs/dolt/data` is the log and is mirrored on every sync tick. The JSONL export is the snapshot and is committed to `main` at most hourly, so `main` gains no more than one export commit an hour. The library has nothing on how often to publish a derived export as commits. I searched snapshot, change data capture, outbox and materialized view across the cards and contents.

Upstream facts this plan relies on, from beads.gascity.com at release 1.3.2, read on 2026-10-31:
- `bd init` writes a managed `AGENTS.md` section and Codex setup unless `--skip-agents`, and installs git hooks unless `--skip-hooks`.
- `bd dolt remote add origin <url>` persists `sync.remote` in the tracked `.beads/config.yaml`, and `bd bootstrap` clones from `sync.remote` before anything else.
- Embedded mode keeps its database in `.beads/embeddeddolt/` and server mode in `.beads/dolt/`. `BEADS_DOLT_SERVER_MODE=1` selects server mode, and `bd` starts and manages the server itself unless `BEADS_DOLT_SERVER_PORT` declares one externally managed.
- `bd sync` exits 0 (synced), 1 (error), 2 (conflict, halted), 3 (transient, retry next tick) or 4 (stuck, operator needed).
- `bd reclaim` takes `--older-than`, a grace of about twice the lease TTL, and reaps only leases its own replica granted, named by `node_id` in the per-machine `~/.config/bd/config.yaml`, never in the tracked config.
- `bd prime` takes the `prime.max-memory-chars` config key.
- Claude Code's hook command is `bd prime --hook-json`, and Codex's hooks are `bd codex-hook <Event>`, with `[features] hooks = true`.

## Global Constraints

- Pins: `bd` 1.3.2 and Dolt 2.6.2 on every machine, installed from the projects' GitHub release assets with the release's published checksums verified.
- The store: one Beads store in this repository's `.beads/`, issue prefix `wf`. The tracked files say embedded; `export.auto` is false; the scheduled export is the only writer of `.beads/issues.jsonl`.
- The hub: `git+ssh://core@babbie.tailee4ebe.ts.net/var/mnt/stores/orca/controller-profile/beads/hub.git`, which is the container path `/var/lib/orca/beads/hub.git`. It is the tracked `sync.remote` for every machine, Babbie included.
- Babbie's dedicated checkout is the container path `/var/lib/orca/beads/weforge-commons`, which is the host path `/var/mnt/stores/orca/controller-profile/beads/weforge-commons`. A workstation's is `~/.local/share/weforge/beads/weforge-commons`. Each machine sets `BEADS_DIR=<checkout>/.beads`. Babbie also sets `BEADS_DOLT_SERVER_MODE=1`. A checkout is on `planning-beads` until Task 16 and on `main` after.
- `node_id`: `babbie`, `mani`, `oreb`, set with `bd config set node_id <name>` on that machine.
- The actor: `claude-<first 8 characters of $CLAUDE_CODE_SESSION_ID>@<machine>` in Claude Code, `codex-<first 8 characters of $CODEX_THREAD_ID>@<machine>` in Codex, and unset elsewhere. One shell-profile line composes it:

  ```sh
  if [ -n "${CLAUDE_CODE_SESSION_ID:-}" ]; then export BEADS_ACTOR="claude-$(printf %.8s "$CLAUDE_CODE_SESSION_ID")@MACHINE"; elif [ -n "${CODEX_THREAD_ID:-}" ]; then export BEADS_ACTOR="codex-$(printf %.8s "$CODEX_THREAD_ID")@MACHINE"; fi
  ```

- Leases: TTL 8h where `bd` makes it configurable; `bd reclaim --older-than 16h`. Sync tick every 10 minutes; export at most hourly.
- The export commit: author and committer `WeForge beads mirror <git@pentaxis93.dev>`, subject `Export the planning store`.
- ADR 0012 is `docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md`, title `# 12. WeForge's work is planned in its beads`, Status `Accepted`. Its `Date:` is the day Task 4 is worked, written `<DAY>` below, and ADR 0007's superseded sentence uses the same day.
- `python3 checks/check.py` passes at every commit of this repository. After Task 3 it also runs `checks/test_*.py`.
- Public text (documents, commits, issue, patch and bead descriptions) names a change by its slug, never by a bead ID, and does not describe the operator's own record.
- Documents follow the `weforge:documentation` skill: written for a reader who knows nothing of their history, rules stated positively.
- Worktrees: this repository's is `/var/mnt/scratch/worktrees/weforge-commons/planning-beads`, branch `planning-beads`, which exists and holds the uncommitted spec. A member's goes at `/var/mnt/scratch/worktrees/<repository>/planning-beads`, made with `git fetch rad && git worktree add <path> -b planning-beads rad/main`. Run `git rev-parse --abbrev-ref @{upstream}` before every push. A branch is pushed with `git push rad planning-beads:refs/heads/planning-beads`, a patch opened with `HEAD:refs/patches`, and a patch revised with `HEAD:refs/heads/patches/<full patch id>`. Never use a bare `git push`.
- After EnterWorktree, Claude Code refuses git and rad commands elsewhere. Work every repository by absolute path, or leave the worktree with ExitWorktree(keep) first.
- Sub-issue marks (ADR 0004 and ADR 0008): labels `sub-issue` and `planning-beads`; first body line `Part of weforge-commons (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <HOME>.`, second `Slug: planning-beads`. A sub-issue's patch description ends `Resolves issue <sub-issue full id>.`, and the home's ends `Part of home issue <HOME>.`
- `$SCRATCH` is the session's own scratch directory (the harness's, or a directory of its own under `/var/mnt/scratch/work`). Downloads and throwaway repositories go there.
- Running notes for the evidence go in `$EVIDENCE` = `docs/evidence/<YYYY-MM>-planning-beads.md` in this worktree, the month execution starts. The file stays untracked until Task 16 and records each step's command, observed result, IDs, paths and dates. It lives on the scratch volume, so it survives the controller restart. `/tmp` does not survive it.

## Review Focus

- **Server mode does not take over the tracked embedded store.** The tracked `metadata.json` says embedded. Babbie's checkout must still come up with its database in `.beads/dolt/`, served by a `dolt sql-server`, cloned from the hub, and with no `.beads/embeddeddolt/`. Pinned to Task 8, Step 3.
- **A file written into the container's `/etc` vanishes at the next restart.** Quadlet runs the controller with `podman run --replace --rm`, so only the image and bind mounts persist. The Claude Code hook must reach `/etc/claude-code/managed-settings.d/` through the drop-in's bind mount, and every session started after a restart must be primed. Pinned to Task 11, Step 2.
- **Two sessions on one machine claim the same bead as the same actor.** A claim is idempotent for its holder. Two concurrent sessions must therefore have different `BEADS_ACTOR` values, and the second session's claim on a held bead must be refused. Pinned to Task 11, Step 3.
- **The export lands on the wrong branch or loses a race.** Expected:
  - before the merge, the dedicated checkout is on `planning-beads` and the export pushes nothing;
  - when `main` moves between the export's fetch and its push, the push is rejected without force, and the next tick commits on the new head.
  Pinned to Task 3's `test_export_skips_off_main` and `test_export_race_leaves_commit_for_next_tick`.
- **A workstation cannot reach the hub.** The hub URL logs in as `core` on Babbie with the workstation user's key. Expected: `git ls-remote` against the hub's ssh URL succeeds from Mani and Oreb before either bootstraps. Pinned to Task 13, Step 5.

---

## Phase A: the handover

### Task 1: Commit the approved spec and this plan

**Files:**
- Modify: `docs/superpowers/specs/2026-10-31-planning-beads-design.md:3`
- Create: `$EVIDENCE` (untracked notes)

- [x] **Step 1: Mark the spec approved.** Line 3 becomes `Date: 2026-10-31. Status: approved by the operator on 2026-10-31. Home: weforge-commons. Slug: \`planning-beads\`.`
- [x] **Step 2: Run the check.** Run `python3 checks/check.py` in the worktree. Expected: exit 0, three `Validated` lines.
- [x] **Step 3: Commit.**

```bash
git add docs/superpowers/specs/2026-10-31-planning-beads-design.md docs/superpowers/plans/2026-10-31-planning-beads.md
git commit -m "Design and plan the planning store"
```

### Task 2: The home issue

**Interfaces:**
- Produces: `<HOME>`, the home issue's full ID, used by Tasks 8, 12 to 14 and 16.

- [x] **Step 1: Open it.** Run `rad issue open -t "WeForge's work is planned in its beads" -l planning-beads -d "$BODY"`. `$BODY` follows `CONTRIBUTING.md` "Filing an issue here" as it stands today, in this order:
  - `Slug: planning-beads`.
  - The brief: the problem, from the spec's Intent in two sentences.
  - Home weforge-commons; one session works every part from here.
  - The spec's and this plan's paths on branch `planning-beads`.
  - The seven parts of the spec's "Parts and order", one line each with its state.
  - The completion condition, verbatim from the spec's last paragraph of "Parts and order".
- [x] **Step 2: Verify.** Run `rad issue show <HOME> --header`. Expected: the title, label `planning-beads`, status open. Copy the full ID into `$EVIDENCE`.

---

## Phase B: the home's files

### Task 3: The mirror step

**Files:**
- Create: `scripts/mirror_beads.py`
- Create: `checks/test_mirror_beads.py`
- Modify: `checks/check.py` (`main`, and one new function)

**Interfaces:**
- Produces: `python3 scripts/mirror_beads.py [--root PATH] sync|export`, exit status as below. Tasks 10 and 14 schedule it. `--root` defaults to the script's parent's parent, the checkout.
- `sync`:
  1. Runs `bd sync`. Exit 0 or 3 goes on; exit 3 prints `bd sync: transient, retrying next tick`. Exit 1, 2 or 4 is returned at once.
  2. Runs `bd reclaim --older-than 16h`.
  3. Reads the hub with `bd config get sync.remote`, dropping a leading `git+`.
  4. Runs `git fetch <hub> +refs/dolt/data:refs/dolt/data`, then `git push rad +refs/dolt/data:refs/dolt/data`.
  5. Returns 0.
- `export`:
  1. When `git symbolic-ref --short HEAD` is not `main`, prints `not on main; export skipped` and returns 0.
  2. Otherwise runs `git fetch rad`, `git reset --hard rad/main` and `bd export -o .beads/issues.jsonl`.
  3. When the file did not change, returns 0.
  4. Otherwise commits only that file, with the Global Constraints' identity and subject.
  5. Pushes with `git push rad HEAD:refs/heads/main`, never force. A rejected push prints `main moved; export left for the next tick` and returns 0.
- Constants: `RECLAIM_GRACE = "16h"`, `EXPORT_PATH = ".beads/issues.jsonl"`, `REMOTE = "rad"`, `BRANCH = "main"`, `AUTHOR = "WeForge beads mirror"`, `EMAIL = "git@pentaxis93.dev"`, `SUBJECT = "Export the planning store"`.

- [x] **Step 1: Write the failing tests.** `checks/test_mirror_beads.py`, `unittest`, standard library only. A fixture per test builds, in a `tempfile.TemporaryDirectory`:
  - a bare `hub.git` whose `refs/dolt/data` points at a commit;
  - a bare `rad.git` with a `main` branch;
  - a checkout cloned from `rad.git`, with its remote renamed `rad`;
  - a stub `bd` on `PATH`, a Python script. `config get sync.remote` prints `git+file://<hub.git>`. `sync` exits `$STUB_SYNC_EXIT` (default 0). `export -o P` writes `$STUB_EXPORT` to P. With `STUB_RACE=1`, `export` first pushes another commit to `rad.git`'s `main`. Every call is appended to a log file. Fixture commits set `GIT_AUTHOR_*` and `GIT_COMMITTER_*`, so the tests need no git configuration and run in CI.

  Each test runs the script with `subprocess.run([sys.executable, SCRIPT, "--root", checkout, cmd], env=...)` and asserts:
  - `test_sync_mirrors_hub_ref`: exit 0; `git -C rad.git rev-parse refs/dolt/data` equals the hub's.
  - `test_sync_reclaims_with_grace`: the log holds `reclaim --older-than 16h`, after `sync`.
  - `test_sync_conflict_halts`: with `STUB_SYNC_EXIT=2`, the exit is 2, the log holds no `reclaim` and `rad.git` has no `refs/dolt/data`.
  - `test_sync_transient_goes_on`: with `STUB_SYNC_EXIT=3`, the exit is 0 and the ref is mirrored.
  - `test_export_commits_changed_export`: exit 0. `rad.git`'s `main` gains one commit. The commit's only path is `.beads/issues.jsonl`, its author is `WeForge beads mirror <git@pentaxis93.dev>` and its subject is `Export the planning store`.
  - `test_export_unchanged_makes_no_commit`: running twice with the same `$STUB_EXPORT` leaves one commit, not two.
  - `test_export_skips_off_main`: with the checkout on a branch `planning-beads`, the exit is 0, the output holds `not on main`, and `rad.git`'s `main` is unchanged.
  - `test_export_race_leaves_commit_for_next_tick`: with `STUB_RACE=1`, the exit is 0, the output holds `main moved`, and `rad.git`'s `main` is the racing commit. A second run without `STUB_RACE` puts the export commit on top of the racing commit.

- [x] **Step 2: Run them to see them fail.** Run `python3 -m unittest checks/test_mirror_beads.py -v`. Expected: every test errors, because `scripts/mirror_beads.py` does not exist.
- [x] **Step 3: Implement `scripts/mirror_beads.py`** as the Interfaces block fixes, with `main(argv: list[str]) -> int`, `sync(root: Path) -> int` and `export(root: Path) -> int`. Its docstring says what the step is for, in two sentences: it is the one bridge from the hub to Radicle, and the scheduled export's only writer. Commit with `git -c user.name=... -c user.email=... commit`, setting `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL` the same.
- [x] **Step 4: Run them to see them pass.** Run `python3 -m unittest checks/test_mirror_beads.py -v`. Expected: 8 tests, OK.
- [x] **Step 5: Run the tests from the check.** Add `check_tests()` to `checks/check.py`, called last in `main`. It runs `unittest` discovery over `checks/` with pattern `test_*.py`, fails on any failure, and prints `Ran N tests`. Run `python3 checks/check.py`. Expected: exit 0, three `Validated` lines and `Ran 8 tests`.
- [x] **Step 6: Commit.**

```bash
git add scripts/mirror_beads.py checks/test_mirror_beads.py checks/check.py
git commit -m "Add the step that mirrors the planning store onto Radicle"
```

### Task 4: ADR 0012 supersedes ADR 0007

**Files:**
- Create: `docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md`
- Modify: `docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md:7` (Status)
- Modify: `README.md:82-94` (the Decisions table)

- [x] **Step 1: Write the record.** Nygard's form, with the title, file and status of Global Constraints and `Date: <DAY>`. It says what the spec's "Public documents and the record" fixes, as one record:
  - **Context:** the gap the spec's Intent names; the three surfaces; why ADR 0007 is superseded whole rather than amended (ADR 0001's precedent); and the readings it rests on, cited as the spec's Library cites them.
  - **Decision:**
    - WeForge's work is planned in its beads.
    - Issues are the public contribution surface, optional for WeForge's own planning.
    - There is one store, public, homed in weforge-commons.
    - Granularity follows Beads' practice: an epic per change labelled with its slug, task beads from the approved plan, and a part elsewhere as a child bead labelled `member:<repository>`.
    - The store's history is published on Radicle through Babbie's hub and mirror.
    - A public record names a change by its slug, never by a bead ID.
    - It restates what it keeps from ADR 0007: the brief is the change's handover artifact, now on the epic; ADR 0005's session rule stands; and how a contributor orders their own work is their own affair.
  - **Consequences:** `CONTRIBUTING.md` and `AGENTS.md` change. The sub-issues in weforge-method, pentaxis93-dotfiles and pentaxis93-nix-config carry it to the Method and the machines. Gas City is a later decision.

  Links are relative: `../../CONTRIBUTING.md`, and `000N-….md` for ADRs 0001, 0003, 0005, 0007 and 0008.
- [x] **Step 2: Supersede ADR 0007.** Its Status line `Accepted` becomes `Superseded by [ADR 0012](0012-weforge-s-work-is-planned-in-its-beads.md) on <DAY>.`, and its Amended line stays below it.
- [x] **Step 3: Index it.** The Decisions table gains a first row `| [0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) | WeForge's work is planned in its beads | Accepted |`, and the 0007 row's Status becomes `Superseded`.
- [x] **Step 4: Check and commit.** Run `python3 checks/check.py`. Expected: `Validated 12 decision records`, exit 0.

```bash
git add docs/adr README.md
git commit -m "Record that WeForge's work is planned in its beads"
```

### Task 5: `CONTRIBUTING.md` and `AGENTS.md`

**Files:**
- Modify: `CONTRIBUTING.md:10-17` ("How WeForge is planned"), `:64-104` ("Home issues and sub-issues"), `:269-337` ("Filing an issue here"); add a section "Reading the planning store" after "How WeForge is planned".
- Modify: `AGENTS.md:38-46` (the "Brainstorm a change" bullet)

- [x] **Step 1: Rewrite "How WeForge is planned".** WeForge's work is planned in its beads: one public Beads store, kept in this repository's `.beads/`, in which every change in flight is an epic and its work is beads, with their dependencies, claims and the work discovered along the way. Issues are where anyone reports a problem or asks for work; WeForge's own planning may start from one or directly as a bead. Git holds each change's record: spec, plan, patches and evidence. Link ADR 0012. Drop the sentence that WeForge Method names no planning tool.
- [x] **Step 2: Write "Reading the planning store".**
  - A reader opens `.beads/issues.jsonl`, refreshed hourly.
  - To rebuild the database, a reader runs, with `bd` 1.3.2 and Dolt 2.6.2:

    ```sh
    rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && cd weforge-commons
    git fetch rad refs/dolt/data:refs/dolt/data
    git init --bare ../weforge-dolt.git && git push ../weforge-dolt.git refs/dolt/data:refs/dolt/data
    git clone ../weforge-dolt.git ../weforge-beads && cd ../weforge-beads && bd bootstrap --yes && bd list
    ```

  - Contributors propose work through issues and patches; the store's writers are WeForge's own sessions.
- [x] **Step 3: Amend "Home issues and sub-issues".** A first paragraph says a part in another member is a child bead of the change's epic, labelled `member:<repository>`. A sub-issue, marked as the section goes on to describe, is opened when the part wants public discussion or the repository's own loop.
- [x] **Step 4: Rewrite "Filing an issue here".**
  - The two kinds of issue stay.
  - The paragraph "A change's brief is its home issue's body" becomes "A change's brief is on its epic". At the brainstorm's end the brief goes on the change's epic in the store, with the slug as a bare label: the problem or request, the home, the parts and their order, the completion condition, and the spec's path. The brainstorm also writes the brief to the home issue when one exists.
  - The slug paragraphs gain the epic's label as one more place the slug appears: `bd list --label <slug> -t epic` resolves a slug to its epic.
  - The last paragraph names `planning-beads` and ADR 0012 beside `public-planning` and `landmark-slugs`.
- [x] **Step 5: Amend `AGENTS.md`.** In the "Brainstorm a change" bullet, the session records the brief on the change's epic, with its slug as label, as `CONTRIBUTING.md#filing-an-issue-here` describes (a relative link in `AGENTS.md`), and in the home issue when one exists. The rest of "Sessions started here" is unchanged.
- [x] **Step 6: Check and commit.** Run `python3 checks/check.py && git grep -n -E "brief is (its|the) home issue" -- CONTRIBUTING.md AGENTS.md`. Expected: the check exits 0 and the grep prints nothing.

```bash
git add CONTRIBUTING.md AGENTS.md
git commit -m "Describe planning in beads for contributors and sessions"
```

---

## Phase C: the store on the current Babbie

### Task 6: Pinned binaries and the hub

**Files:**
- State: `/var/lib/orca/.local/bin/bd`, `/var/lib/orca/.local/bin/dolt` in the container; `/var/lib/orca/beads/hub.git`.

- [x] **Step 1: Install the pins.** Download the Linux x86-64 assets of `gastownhall/beads` v1.3.2 and `dolthub/dolt` v2.6.2 into the session's scratch directory. Verify each against the checksums file of its release. Install `bd` and `dolt` into `/var/lib/orca/.local/bin`, which persists and is on every session's `PATH`. Run `bd version; dolt version`. Expected: `1.3.2` and `2.6.2`. Record the asset names and SHA-256s in `$EVIDENCE`.
- [x] **Step 2: Make the hub.** Dolt pushes only to a bare repository that has a branch, so the hub gets one empty commit:

```sh
mkdir -p /var/lib/orca/beads && git init --bare -b main /var/lib/orca/beads/hub.git
s=$(mktemp -d -p "$SCRATCH") && git -C "$s" init -b main && git -C "$s" commit --allow-empty -m "Start the planning hub" && git -C "$s" push /var/lib/orca/beads/hub.git main
```

- [x] **Step 3: Reach it as every machine will.** Run `git ls-remote ssh://core@babbie.tailee4ebe.ts.net/var/mnt/stores/orca/controller-profile/beads/hub.git`. Expected: one `refs/heads/main` line. A failure here means the host path differs; read the `Volume=` line of `ssh babbie cat ~/.config/containers/systemd/orca-controller.container` and stop to report rather than change the URL silently.

### Task 7: The store's tracked files

**Files:**
- Create, by `bd init`: `.beads/config.yaml`, `.beads/metadata.json`, `.beads/.gitignore`, and whatever else `bd init` tracks.

**Interfaces:**
- Produces: the branch `planning-beads` on Radicle, carrying the tracked `.beads` files, with `refs/dolt/data` on the hub. Task 8 clones it.

- [x] **Step 1: Initialize, embedded, in the worktree.** Run `env -u BEADS_DIR -u BEADS_DOLT_SERVER_MODE bd init --prefix wf --skip-agents --skip-hooks --non-interactive --role maintainer`. Then run `git status --short`. Expected: only paths under `.beads/` are new, and `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.codex/` and `.agents/` are untouched.
- [x] **Step 2: Configure.**

```sh
bd dolt remote add origin git+ssh://core@babbie.tailee4ebe.ts.net/var/mnt/stores/orca/controller-profile/beads/hub.git
bd config set export.auto false
bd config set prime.max-memory-chars 4000
```

  Then find the lease TTL key with `bd help update; bd help heartbeat; bd config show | grep -i -E 'lease|ttl'`. If a key exists, set it to `8h`. Either way, record what you found in `$EVIDENCE`. Run `bd config show --source config.yaml`. Expected: `sync.remote` is the hub, `export.auto` is false, and `dolt.mode` is embedded or absent.
- [x] **Step 3: First push.** Run `bd dolt push`, then `git ls-remote <hub ssh URL> | grep dolt`. Expected: a `refs/dolt/data` line.
- [x] **Step 4: Check, commit, publish the branch.** Run `python3 checks/check.py`. Expected: exit 0; a `.beads/README.md` from `bd init` has no broken links. Then:

```bash
git add .beads
git commit -m "Add the planning store's tracked files"
git rev-parse --abbrev-ref @{upstream}; git push rad planning-beads:refs/heads/planning-beads
```

  Then remove the worktree's ignored embedded database with `rm -rf .beads/embeddeddolt`. The hub holds the store now, and this copy goes stale.

### Task 8: The dedicated checkout and the first epic

**Files:**
- State: `/var/lib/orca/beads/weforge-commons`; `/var/lib/orca/.config/bd/config.yaml`.

**Interfaces:**
- Consumes: the branch and hub of Task 7; `<HOME>`.
- Produces: `<EPIC>`, this change's epic, and child beads for Parts 3 to 7, used by later tasks for claim and close.

- [x] **Step 1: Clone.** Run `cd /var/lib/orca/beads && rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, then `git -C weforge-commons fetch rad && git -C weforge-commons switch -c planning-beads rad/planning-beads`.
- [x] **Step 2: Bootstrap in server mode.** Until Task 11 the environment is not machine-wide yet, so prefix every `bd` command run before then with `B="BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads BEADS_DOLT_SERVER_MODE=1"`. Run `env $B bd bootstrap --yes`, then `env $B bd config set node_id babbie`.
- [x] **Step 3: Verify server mode.** Run `env $B bd config show`, `ls /var/lib/orca/beads/weforge-commons/.beads`, `env $B bd dolt remote list` and `pgrep -a dolt`. Expected:
  - the mode is server, from env;
  - `.beads/dolt/` exists and `.beads/embeddeddolt/` does not;
  - `origin` is the hub;
  - a `dolt sql-server` process is running.

  If bootstrap refuses server mode against the tracked embedded metadata, stop and report to the caller with the output, and do not improvise a migration.
- [x] **Step 4: The first epic.** Create the epic and its children:
  - The epic: `env $B bd create "WeForge's work is planned in its beads" -t epic -p 1 -l planning-beads --description "<the home issue's brief, from rad issue show <HOME>>"`.
  - One child per remaining part, with `--parent <EPIC>`. These are Parts 3 to 7 of the spec, plus this phase's remaining Tasks 9 to 11 as one child, "Session configuration and restart on Babbie". Label the member parts `member:weforge-method`, `member:pentaxis93-dotfiles` and `member:pentaxis93-nix-config`.
  - `blocks` dependencies: population after the session configuration, and the merge-and-evidence part after every other.

  Then run `env $B bd sync; env $B bd ready`. Expected: `bd sync` exits 0, and the ready list shows the parts with no blocker.
- [x] **Step 5: Record and comment.** Add `<EPIC>` to `$EVIDENCE` only, never to a public text. Run `rad issue comment <HOME> -m "The store exists; this change is its first epic, labelled planning-beads."`

### Task 9: Session configuration on Babbie

**Files (host, by hand):**
- Create: `/var/home/core/.config/weforge-beads/claude-managed-settings.json`
- Create: `/var/home/core/.config/containers/systemd/orca-controller.container.d/60-beads.conf`

**Files (container):**
- Modify: `/var/lib/orca/.codex/hooks.json`, `/var/lib/orca/.codex/config.toml`
- Modify: `/var/lib/orca/.bashrc`

- [x] **Step 1: Claim the part.** Run `env $B bd update <session-configuration child> --claim` with `BEADS_ACTOR` set by hand for this session to the Global Constraints' form, then `env $B bd sync`.
- [x] **Step 2: The Claude Code hook.** On the host, the managed file holds exactly:

```json
{"hooks": {"SessionStart": [{"matcher": "", "hooks": [{"type": "command", "command": "/var/lib/orca/.local/bin/bd prime --hook-json"}]}]}}
```

- [x] **Step 3: The drop-in.** On the host, `60-beads.conf` holds:

```ini
[Container]
Environment=BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads
Environment=BEADS_DOLT_SERVER_MODE=1
Volume=/var/home/core/.config/weforge-beads/claude-managed-settings.json:/etc/claude-code/managed-settings.d/beads.json:ro
```

  Run `ssh babbie systemctl --user daemon-reload`, then `ssh babbie systemctl --user cat orca-controller.service | grep -E 'BEADS_|beads.json'`. Expected: the two environment entries and the volume. Do not restart; Task 11 does.
- [x] **Step 4: The Codex hooks.** Merge the four entries of the Beads Codex manual fallback (`SessionStart`, `PreCompact`, `PostCompact`, `UserPromptSubmit`, each running `/var/lib/orca/.local/bin/bd codex-hook <Event>`) into `/var/lib/orca/.codex/hooks.json`. Keep every existing entry. Make sure `config.toml` has `[features] hooks = true`. Copy both files to the session's scratch directory first, and diff after.
- [x] **Step 5: The actor.** Append the Global Constraints' profile line, with `MACHINE` as `babbie`, to `/var/lib/orca/.bashrc`, preceded by the comment `# Beads: the session's actor, from the harness's session id.` Run `CLAUDE_CODE_SESSION_ID=0123456789ab bash -ic 'echo $BEADS_ACTOR'`. Expected: `claude-01234567@babbie`.
- [x] **Step 6: Record.** Copy each file's final content into `$EVIDENCE` under "Hand setup on the current Babbie", with its path, so the new Babbie's declaration can reproduce it.

### Task 10: The mirror timers and the first mirror

**Files (host, by hand):**
- Create: `/var/home/core/.config/systemd/user/beads-sync.service`, `beads-sync.timer`, `beads-export.service`, `beads-export.timer`

- [x] **Step 1: Write the units.** The services are `Type=oneshot`, with `ExecStart=/usr/bin/podman exec --env PATH=/var/lib/orca/.local/bin:/usr/local/bin:/usr/bin orca-controller python3 /var/lib/orca/beads/weforge-commons/scripts/mirror_beads.py sync` (or `export`). The timers are `OnCalendar=*:0/10` for sync and `OnCalendar=hourly` for export, both with `Persistent=true` and `WantedBy=timers.target`. Each unit's `Description=` says what it does in one line.
- [x] **Step 2: Run sync once by hand.** Run `ssh babbie 'systemctl --user daemon-reload && systemctl --user start beads-sync.service; journalctl --user -u beads-sync.service -n 20 --no-pager'`. Expected: the run exits 0 and the journal shows `bd sync` and the ref push. If the push or the hub fetch fails inside `podman exec`, the cause is the exec's environment (`HOME`, `RAD_HOME`, ssh config). Fix it in the unit's `--env` and note the fix.
- [x] **Step 3: The ref is on Radicle.** Run `rad inspect --refs rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY | grep dolt`, then `ssh mani 'rad sync --fetch rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY; rad inspect --refs rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY | grep dolt'`. Expected: `refs/dolt/data` under babbie's namespace, locally and on mani.
- [x] **Step 4: Export is skipped before the merge.** Run `ssh babbie systemctl --user start beads-export.service` and read its journal. Expected: `not on main; export skipped`.
- [x] **Step 5: Enable.** Run `ssh babbie 'systemctl --user enable --now beads-sync.timer beads-export.timer && systemctl --user list-timers --no-pager | grep beads'`. Expected: both timers are listed with a next run. Record the units in `$EVIDENCE`.

### Task 11: Restart the controller and verify

The restart ends every session in the container, this one included. Commit the plan's ticked boxes in the worktree and make sure `$EVIDENCE` is saved before the operator restarts. Verify from a fresh session started in this worktree after the restart, reading this plan from Task 11, Step 2.

- [ ] **Step 1: Ask for the restart.** Tell the caller that Tasks 6 to 10 are done and the controller needs `ssh babbie systemctl --user restart orca-controller.service` at a moment of their choosing. Wait for them.
- [ ] **Step 2: Every new session is primed.**
  - In the fresh Claude Code session, run `env | grep -E '^BEADS_'` and `cat /etc/claude-code/managed-settings.d/beads.json`. Expected: `BEADS_DIR`, `BEADS_DOLT_SERVER_MODE=1` and `BEADS_ACTOR=claude-…@babbie`, and the file of Task 9.
  - The session's start context holds `bd prime` output, so ask the session whether it was given Beads workflow context.
  - Run `codex exec "Print the value of BEADS_ACTOR and say whether you were given Beads workflow context at start."`. Expected: `codex-…@babbie`, and yes.
  - Run `bd ready`, with no prefix now. Expected: this change's ready parts.
- [ ] **Step 3: Two sessions, two actors.** From this session, start a worker with `claude --print "Run: bd update <a ready child> --claim; then print BEADS_ACTOR"`, following `weforge:claude-worker`. Then run `bd update <that child> --claim` here. Expected: the two actors differ, and the second claim is refused because another actor holds the bead. Release it with `bd unclaim <that child>`.
- [ ] **Step 4: The timers survived.** Run `ssh babbie systemctl --user list-timers --no-pager | grep beads` and read the last `beads-sync` journal. Expected: both timers are listed, and runs after the restart exited 0.
- [ ] **Step 5: Close the part.** Run `bd close <session-configuration child> --reason "Babbie primes every session; verified after restart"` and `bd sync`. Record the results in `$EVIDENCE`.

---

## Phase D: the sub-issues

Each sub-issue is worked from this home, in its repository's worktree, under that repository's `AGENTS.md`. The pattern is the same each time:
1. Claim the part's child bead.
2. Open the sub-issue with the marks of Global Constraints. Its body states the part in full, so that someone who cannot read the home can work it and judge it done.
3. Work it, run the repository's check, commit, then open and ship the patch.
4. Close the sub-issue if ship did not, and comment on `<HOME>` with the sub-issue, patch and merged commit.
5. Close the child bead with that reason, and run `bd sync`.

### Task 12: weforge-method

**Files:** in `/var/mnt/scratch/worktrees/weforge-method/planning-beads`, the integration's files under `methodologies/superpowers/` that the Method's own conventions choose, with its `contract.toml` entries and qualification scenarios.

- [ ] **Step 1: Open the sub-issue.** Title `Answer Superpowers' stages with the planning store`. The body is the marks, then the four answers of the spec's "The Method's answers", verbatim in substance:
  - at the brainstorm's end, the brief is written to the change's epic, labelled with the slug, beside the home issue when one exists;
  - after the plan is approved, its tasks become beads under the epic, with their dependencies, before execution starts;
  - the implementer claims the bead it works and closes it when the task is done, filing discovered work with `discovered-from`;
  - every session runs `bd sync` before and after claiming, after decomposing, after closing, and at its end.

  Then the completion condition: the route prints the answers at their moments, and the Method's check passes. The wording, placement, contract entries and scenarios are the Method's own.
- [ ] **Step 2: Work it.** Read the Method's `AGENTS.md` and its check's answer table first. Each new answer is listed in the check with its phrases.
- [ ] **Step 3: Check.** Run `python3 checks/check.py` in the worktree. Expected: exit 0, with the new answers counted.
- [ ] **Step 4: Ship, then confirm the installed copy.** After the merge, and once the host's refresh has updated `/var/lib/orca/.local/share/weforge/method`, run `python3 /var/lib/orca/.local/share/weforge/method/loader/skills/method/route` and `grep -l -i "bd " /var/lib/orca/.local/share/weforge/method/methodologies/superpowers/*.md`. Expected: the files holding the new answers. Record the refresh's time.

### Task 13: pentaxis93-dotfiles, and Mani and Oreb

**Files:** in `/var/mnt/scratch/worktrees/pentaxis93-dotfiles/planning-beads`, as the repository's README places each concern:
- `home/.chezmoidata/packages.yaml` or the repository's pinned-release installers, for `bd` 1.3.2 and Dolt 2.6.2 on the workstation profile, with digests verified as its other pinned releases are;
- the zsh environment, for `BEADS_DIR` and the actor line with `MACHINE` from `.chezmoi.hostname`;
- `home/dot_claude/modify_settings.json`, for the Claude Code `SessionStart` hook;
- the Codex hooks and `[features] hooks = true`, where chezmoi manages Codex's settings, or a new `modify_` script beside the Claude one if it manages none;
- `home/dot_config/systemd/user/`, for `bd-sync.service` and `.timer`, hourly, running `bd sync && bd reclaim --older-than 16h`.

- [ ] **Step 1: Open the sub-issue.** Title `Give the workstations the planning store`. The body is the marks, then the list above with every value from Global Constraints. It also gives the one-time steps by hand on each workstation, the dedicated checkout and its bootstrap:

```sh
mkdir -p ~/.local/share/weforge/beads && cd ~/.local/share/weforge/beads
rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY && cd weforge-commons
git fetch rad && git switch -c planning-beads rad/planning-beads   # main once the home's patch merges
bd bootstrap --yes && bd config set node_id "$(hostname -s)"
```

  The completion condition: the README's Verify commands pass, and the change is on `main`.
- [ ] **Step 2: Work it.** Read the README sections "Package convergence", "Profile-owned command-line tools" and "Claude Code status line" first, and follow their patterns.
- [ ] **Step 3: Check.** Run the README's Verify commands: `zsh tests/test_surface.zsh`, `zsh tests/test_render_profiles.zsh`, `zsh tests/test_home_tool_installers.zsh`, `python3 tests/test_direct_launchers.py` and the rest the section lists. Expected: each passes.
- [ ] **Step 4: Ship.**
- [ ] **Step 5: Apply on each workstation.** An apply runs a full `pacman -Syu`, so ask the caller before running it on Mani and Oreb. Then, for each machine:
  1. Run the apply as the README says.
  2. Run `ssh <machine> 'bd version; dolt version; echo $BEADS_DIR'`.
  3. Check the hub: `ssh <machine> git ls-remote ssh://core@babbie.tailee4ebe.ts.net/var/mnt/stores/orca/controller-profile/beads/hub.git`. If it is refused, the machine's key is not authorized for `core` on Babbie; report to the caller and do not edit Babbie's `authorized_keys` unasked.
  4. Run the sub-issue's one-time steps.
  5. Run `ssh <machine> 'bd sync && bd list --label planning-beads -t epic'`. Expected: this change's epic.
  6. Run `ssh <machine> systemctl --user list-timers | grep bd-sync`.

  Record each machine's results.

### Task 14: pentaxis93-nix-config

**Files:** in `/var/mnt/scratch/worktrees/pentaxis93-nix-config/planning-beads`: `hosts/babbie/default.nix` and the modules its `AGENTS.md` and README place each concern in, with `modules/home/agents.nix` holding the harness settings.

- [ ] **Step 1: Open the sub-issue.** Title `Declare the planning store on the new Babbie`. The body is the marks, then the declaration:
  - `beads` and `dolt` overridden to 1.3.2 and 2.6.2;
  - `BEADS_DIR` at the dedicated checkout's `.beads`, and `BEADS_DOLT_SERVER_MODE=1`;
  - the actor line with `MACHINE` the host's name;
  - the Claude Code `SessionStart` hook through the existing Claude Code settings option, and the Codex hooks through `modules/home/codex/merge-settings.py`;
  - a `dolt sql-server` service on the checkout's `.beads/dolt`, with `BEADS_DOLT_SERVER_PORT` set so `bd` treats it as externally managed;
  - a bare hub reachable over ssh by Mani and Oreb;
  - two systemd timers running `scripts/mirror_beads.py sync` every 10 minutes and `export` hourly from the checkout;
  - the `node_id`.

  Then the cutover's steps, for the cutover's plan to adopt:
  1. Carry the old hub's bare repository across, or re-push it.
  2. Bootstrap the store from the new hub or from Radicle.
  3. If the hub's host or path changes, change `sync.remote` in weforge-commons' `.beads/config.yaml` by patch.
  4. Compare `bd list --all --json` counts on the old and new Babbie.
  5. Release beads still claimed under the old Babbie with `bd unclaim`.

  Finally, the hand setup recorded in this change's evidence, as the reference, and the completion condition: `tests/run --quick` passes and the change is on `main`.
- [ ] **Step 2: Work it.** Read the repository's `AGENTS.md` and README first.
- [ ] **Step 3: Check.** As its `AGENTS.md` says: `export WEFORGE_INFRA_EXTRA_CHECKOUT="$PWD"; NIX=/var/home/core/src/weforge-infra/bin/nix tests/run --quick`. Expected: pass. If Nix cannot run here, record that and run `git diff --check`.
- [ ] **Step 4: Ship.** Nothing is applied: the new Babbie adopts it at the cutover.

---

## Phase E: population

### Task 15: Every change in flight becomes an epic

A change in flight has an open home issue carrying a brief, an open patch, or a branch with commits in the last two weeks; an open issue nobody has brainstormed is not a change yet and stays an issue. The operator approves this table with the plan; a line marked "operator decides" is worked as the operator marks it and left otherwise. As of 2026-10-31:

| Change | Slug | Home | Home issue | Known parts | Action |
| --- | --- | --- | --- | --- | --- |
| WeForge's work is planned in its beads | `planning-beads` | weforge-commons | `<HOME>` | Task 8's children | Done in Task 8 |
| WeForge CI | `weforge-ci` | weforge-infra | `aa29d7b` | weforge `ad5fb8f`, weforge-method `6a039dc`; weforge-commons `13a9d13` closed | Epic and open parts |
| Chosen labels | `chosen-labels` | weforge-infra | `221a219` | weforge-commons `4465e9a` closed | Epic and open parts |
| Declared Pages | `declared-pages` | weforge-infra | `bc8a7a1` | weforge `1a00a38`; weforge-commons `f0a8612` closed | Epic and open parts |
| WeForge Pages | `weforge-pages` | weforge-infra | `8c8f205` | weforge `a6793e0` (patch `31f1842`), weforge-explorer `45afdf5` | Epic and open parts |
| Releases the Radicle way | `radicle-releases` | weforge | `6f98ec7` | weforge patch `c3370ac`; weforge-infra `b2e159c` | Epic and open parts |
| The babbie guest | `babbie-guest` | weforge-infra | none labelled | branch `babbie-guest`, last commit 2026-10-29 | Operator decides |
| Nix on the workstations | `workstation-nix` | weforge-infra | none | none | Operator decides |
| Task planning on Radicle issues | `task-planning` | weforge | none; patch `4b5da00` open | none | Operator judged it not in flight on 2026-10-29; left unless the operator marks it |

- [ ] **Step 1: Claim the population child bead.**
- [ ] **Step 2: For each line marked for an epic.**
  1. Read the home issue (`rad issue show <id> --repo <rid>`) and the spec and plan it names.
  2. Run `bd create "<home issue title>" -t epic -l <slug> --description "<the brief: problem, home, parts and order, completion condition, spec path>"`.
  3. For each open part, add a child with `--parent <epic>`, labelled `member:<repository>` when it is in another member. Its description names the sub-issue or patch by repository and full ID.
  4. Add `blocks` dependencies where the home issue gives an order.
  5. Close no part. Finished parts are named in the epic's description, not entered.
- [ ] **Step 3: Verify.** Run `bd sync`, then `for s in <each slug>; do bd list --label $s -t epic; done` and `bd ready`. Expected: one epic per slug, and a ready list that matches each home issue's next part. Run it again on Mani. Expected: the same.
- [ ] **Step 4: Close the child bead.** Record the table's outcome, slug by slug, in `$EVIDENCE`.

---

## Phase F: merge, publish, close

### Task 16: The home's patch, the first export, the evidence

- [ ] **Step 1: Open and ship the home's patch.** Claim the merge-and-evidence child bead. Run `python3 checks/check.py` and `git grep -n -E "\bwf-[a-z0-9]+(\.[0-9]+)*\b" -- . ':!.beads'`. Expected: the check exits 0, and the grep finds no bead ID in a public text. Then `superpowers:finishing-a-development-branch`, then `weforge:ship`. The description says what the patch does, names the check, and ends `Part of home issue <HOME>.` Record the merged commit as `<DOCS_COMMIT>`.
- [ ] **Step 2: Switch every checkout to `main`.**
  1. On Babbie: `git -C /var/lib/orca/beads/weforge-commons fetch rad && git -C /var/lib/orca/beads/weforge-commons switch main && git -C /var/lib/orca/beads/weforge-commons merge --ff-only rad/main`.
  2. The same on Mani and Oreb, at their checkout path.
  3. Run `bd ready` on each. Expected: it is unchanged.
- [ ] **Step 3: The first export.** Run `ssh babbie systemctl --user start beads-export.service`, then `git -C /var/home/core/src/weforge-commons fetch rad && git -C /var/home/core/src/weforge-commons log -1 --format='%an %s' rad/main -- .beads/issues.jsonl`. Expected: `WeForge beads mirror Export the planning store`. Confirm on the seed with `curl -s https://seed.weforge.build/api/v1/repos/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY/tree/<head>/.beads/issues.jsonl`.
- [ ] **Step 4: The public rebuild works.** In a new directory in scratch, run `CONTRIBUTING.md`'s "Reading the planning store" commands verbatim, with `BEADS_DIR` unset. Expected: `bd list` shows every epic. If a command needs changing, fix the document in the evidence patch below.
- [ ] **Step 5: The evidence.** In a fresh worktree from `rad/main`, write `$EVIDENCE` from the running notes, in the form of `docs/evidence/2026-10-landmark-slugs.md`. It has one numbered step per task, with its command and observed result, and these sections:
  - "Hand setup on the current Babbie", every file and unit with its path and content;
  - the pinned assets and their checksums;
  - the restart's verification;
  - each sub-issue, patch and merged commit;
  - the population table's outcome;
  - the export commit and the public rebuild;
  - what is left for the operator.

  It names changes by slug and no bead ID. Run `python3 checks/check.py`. Expected: exit 0. Then commit, open a patch ending `Part of home issue <HOME>.`, and ship it:

```bash
git add docs/evidence/<YYYY-MM>-planning-beads.md
git commit -m "Record how WeForge's planning moved into its beads"
```

- [ ] **Step 6: Close.** Run `rad issue show <id> --repo <rid> --header` for the three sub-issues. Expected: `closed (solved)` for each. Then:

```sh
bd close <merge-and-evidence child> --reason "Merged; evidence on main" && bd close <EPIC> --reason "All parts done" && bd sync
rad issue comment <HOME> -m "All parts done; evidence in docs/evidence/<YYYY-MM>-planning-beads.md on main at <commit>."
rad issue state --solved <HOME>
rad sync --announce
```

  Report to the caller: `<HOME>`, `<DOCS_COMMIT>`, the three sub-issues and their merged commits, the evidence commit, the epics created, and anything left for the operator.
