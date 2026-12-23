# WeForge's work planned in its beads, October 2026

Record of the change that made Beads WeForge's planning surface: one public
store for the ecosystem, kept in this repository, synced through a hub on
Babbie, mirrored onto Radicle, read by every session at its start, and holding
every change in flight as an epic. It belongs to the
spec (`docs/superpowers/specs/2026-10-31-planning-beads-design.md` at `93b5e31`), the
plan (`docs/superpowers/plans/2026-10-31-planning-beads.md` at `93b5e31`) and
[ADR 0012](../adr/0012-weforge-s-work-is-planned-in-its-beads.md). Its home
issue is `0ef2c02107ee85746371bf547689dcb8f0f800b1` in weforge-commons, and its
slug is `planning-beads`.

The work ran on 2026-10-31 on the development host, inside the Orca
controller on the current Babbie, under the Radicle identity babbie
(`did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD`), with `rad`
1.10.3. It reached the CoreOS host as `ssh babbie` and the workstations as
`ssh mani` and `ssh oreb`. One session worked every part from this home,
across two controller restarts. Every code and documentation patch was
reviewed by a fresh reviewer on the most capable model before it merged,
except a three-line follow-up noted below.

## The handover

The spec was marked approved and committed with the plan. No home issue
existed, so `0ef2c02` was opened with the label `planning-beads`, the first
body line `Slug: planning-beads`, the brief, the seven parts and the
completion condition.

## This repository's files

`scripts/mirror_beads.py` is the scheduled step: `sync` runs `bd sync` (exit
3, transient, goes on; 1, 2 and 4 stop it), `bd reclaim --older-than 16h`,
then fetches the hub's `refs/dolt/data` and pushes it to Radicle; `export`
skips itself off `main`, resets to `rad/main`, writes the JSONL export,
commits only that file as "WeForge beads mirror" and pushes `main` without
force, leaving the commit for the next tick when `main` has moved. Its eight
tests in `checks/test_mirror_beads.py` run against throwaway bare
repositories and a stub `bd`, and `checks/check.py` now runs them. One test
passed before the script existed, because Python exits 2 on a missing file;
it was tightened to assert that `bd sync` was the only call.

ADR 0012 supersedes ADR 0007 whole, following ADR 0001's precedent, and the
README's index records both. `CONTRIBUTING.md` says how WeForge is planned,
how to read and rebuild the store, that a part in another member is a child
bead, and that a change's brief is on its epic; `AGENTS.md` has the brainstorm
record the brief there.

The store's tracked files came from `bd init --prefix wf --skip-agents
--skip-hooks --non-interactive --role maintainer`. Run in a linked worktree,
`bd init` wrote `.beads/` into the main clone instead; the directory was moved
into the worktree and the clone left as it was. The tracked `config.yaml` sets
`sync.remote` to the hub, `export.auto: false` and
`prime.max-memory-chars: 4000`; `metadata.json` says embedded. bd 1.3.2 has
no setting for a claim's lease: its built-in lease is five minutes, refreshed
only by `bd heartbeat`, so the 16-hour reclaim grace is what governs
recovery. The root `.gitignore` gained `.beads.gate.lock`, which bd writes
beside `.beads/`.

The public rebuild in `CONTRIBUTING.md` failed twice before the merge and was
corrected each time. Dolt refuses a remote with no branch, so `main` is pushed
beside `refs/dolt/data`. And a reader whose git defaults to `main` checked out
the tracked `config.yaml`, so `bd bootstrap` went to the private hub: with
`init.defaultBranch=main` and ssh blocked the bootstrap failed with "could not
verify refs/dolt/data on sync.remote", and with `git clone --no-checkout` it
synced and listed all six epics. The clone's `rad` remote fetches only the
canonical branch, so the ref is fetched from Babbie's namespace by URL.

The final review also found that `.beads/README.md`, as `bd init` wrote it,
was bd's generic introduction: an unpinned install script, `bd dolt push` as
the way to sync, and an invitation to `bd init` and create a test issue. It
was replaced by a short account of what the directory holds and a link to
`CONTRIBUTING.md`.

## The store on the current Babbie

`bd` 1.3.2 and Dolt 2.6.2 came from the projects' release pages into
`/var/lib/orca/.local/bin`:

| Asset | SHA-256 | Verified against |
| --- | --- | --- |
| `beads_1.3.2_linux_amd64.tar.gz` | `c6ea3281f6ff82628351b2d0967c9eb85862c8a0ec0ebc24e63e645c8b02462e` | the release's `checksums.txt` (`41ff7150…`) |
| `dolt-linux-amd64.tar.gz` | `e27a7957b8626946a5022fe0ad6ce4bfb3c8f51544c7f1372b0e6db14c1549cf` | the release asset's published digest |

Dolt 2.6.2 was published on 2026-10-31, the day it was installed; it is the
version the spike ran and the spec pins.

The hub is a bare repository at `/var/lib/orca/beads/hub.git` in the
container, the host path
`/var/mnt/stores/orca/controller-profile/beads/hub.git`, seeded with one
empty commit because Dolt pushes only to a repository with a branch. It
answered `git ls-remote` over ssh from the container, from Mani and from
Oreb. The first `bd dolt push` from the worktree wrote `refs/dolt/data` and
`__dolt_remote_info__` there.

The store's checkout is `/var/lib/orca/beads/weforge-commons`, a `rad clone`
of this repository. Its branch had to be fetched from Babbie's namespace,
because `git fetch rad` brings only the canonical branch. In server mode
`bd bootstrap` first failed with "dial tcp 127.0.0.1:0: connect: connection refused":
bd starts no server for a store selected into server mode by the environment.
After `bd dolt start` the bootstrap synced from the hub; the database is in
`.beads/dolt/`, with no `.beads/embeddeddolt/`. bd rewrites the tracked
`metadata.json` to server mode in that checkout; the export commits only its
own file, and the hourly reset puts the tracked value back without harm.
The checkout is on `main` since the home's patch merged.

### Hand setup on the current Babbie

None of this is declared on the current Babbie, which the cutover powers
down whole; the new Babbie's declaration in pentaxis93-nix-config reproduces
it. Each file's content as it stands, with its path and where it lives:

`/var/home/core/.config/weforge-beads/claude-managed-settings.json` (host), bind-mounted read-only as `/etc/claude-code/managed-settings.d/beads.json`:

```json
{"hooks": {"SessionStart": [{"matcher": "", "hooks": [
  {"type": "command", "command": "python3 -c 'import json, os, sys; f = os.environ.get(\"CLAUDE_ENV_FILE\"); s = json.load(sys.stdin)[\"session_id\"]; f and open(f, \"a\").write(\"export BEADS_ACTOR=claude-%s@babbie\\n\" % s[:8])'"},
  {"type": "command", "command": "/var/lib/orca/.local/bin/bd prime --hook-json"}
]}]}}
```

`/var/home/core/.config/containers/systemd/orca-controller.container.d/60-beads.conf` (host):

```ini
[Container]
Environment=BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads
Environment=BEADS_DOLT_SERVER_MODE=1
Volume=/var/home/core/.config/weforge-beads/claude-managed-settings.json:/etc/claude-code/managed-settings.d/beads.json:ro
```

`/var/home/core/.config/systemd/user/beads-dolt.service` (host):

```ini
[Unit]
Description=Start the planning store's Dolt server inside the Orca controller
After=orca-controller.service
PartOf=orca-controller.service

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/bin/podman exec --env PATH=/var/lib/orca/.local/bin:/usr/local/bin:/usr/bin --env BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads --env BEADS_DOLT_SERVER_MODE=1 --workdir /var/lib/orca/beads/weforge-commons orca-controller bd dolt start

[Install]
WantedBy=orca-controller.service
```

`/var/home/core/.config/systemd/user/beads-sync.service` (host):

```ini
[Unit]
Description=Sync the planning store with its hub and mirror its history onto Radicle

[Service]
Type=oneshot
ExecStart=/usr/bin/podman exec --env PATH=/var/lib/orca/.local/bin:/usr/local/bin:/usr/bin --env BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads --env BEADS_DOLT_SERVER_MODE=1 orca-controller python3 /var/lib/orca/beads/weforge-commons/scripts/mirror_beads.py sync
```

`/var/home/core/.config/systemd/user/beads-sync.timer` (host):

```ini
[Unit]
Description=Sync and mirror the planning store every 10 minutes

[Timer]
OnCalendar=*:0/10
Persistent=true

[Install]
WantedBy=timers.target
```

`/var/home/core/.config/systemd/user/beads-export.service` (host):

```ini
[Unit]
Description=Commit the planning store's JSONL export to main on Radicle

[Service]
Type=oneshot
ExecStart=/usr/bin/podman exec --env PATH=/var/lib/orca/.local/bin:/usr/local/bin:/usr/bin --env BEADS_DIR=/var/lib/orca/beads/weforge-commons/.beads --env BEADS_DOLT_SERVER_MODE=1 orca-controller python3 /var/lib/orca/beads/weforge-commons/scripts/mirror_beads.py export
```

`/var/home/core/.config/systemd/user/beads-export.timer` (host):

```ini
[Unit]
Description=Publish the planning store's export hourly

[Timer]
OnCalendar=hourly
Persistent=true

[Install]
WantedBy=timers.target
```

`/var/lib/orca/.codex/hooks.json` (container), the entries added beside Orca's:

```json
{
  "SessionStart": [
    {
      "hooks": [
        {
          "command": "/var/lib/orca/.local/bin/bd codex-hook SessionStart",
          "statusMessage": "Loading Beads context",
          "type": "command"
        }
      ],
      "matcher": "startup|resume|clear"
    }
  ],
  "UserPromptSubmit": [
    {
      "hooks": [
        {
          "command": "/var/lib/orca/.local/bin/bd codex-hook UserPromptSubmit",
          "statusMessage": "Refreshing Beads context",
          "type": "command"
        }
      ]
    }
  ],
  "PostCompact": [
    {
      "hooks": [
        {
          "command": "/var/lib/orca/.local/bin/bd codex-hook PostCompact",
          "statusMessage": "Scheduling Beads context refresh",
          "type": "command"
        }
      ],
      "matcher": "manual|auto"
    }
  ],
  "PreCompact": [
    {
      "hooks": [
        {
          "command": "/var/lib/orca/.local/bin/bd codex-hook PreCompact",
          "statusMessage": "Checking Beads context",
          "type": "command"
        }
      ],
      "matcher": "manual|auto"
    }
  ]
}
```

`/var/lib/orca/.codex/config.toml` (container), the table added:

```toml
[features]
hooks = true
```

`/var/lib/orca/.bashrc` (container), the lines added:

```sh
# Beads: the session's actor, from the harness's session id.
if [ -n "${CODEX_THREAD_ID:-}" ]; then export BEADS_ACTOR="codex-${CODEX_THREAD_ID: -8}@babbie"; elif [ -n "${CLAUDE_CODE_SESSION_ID:-}" ]; then export BEADS_ACTOR="claude-$(printf %.8s "$CLAUDE_CODE_SESSION_ID")@babbie"; fi
```

`/var/lib/orca/.bash_profile` (container), created:

```sh
# Login shells, such as the ones Codex runs commands in, read ~/.bashrc too.
[ -f ~/.bashrc ] && . ~/.bashrc
```

`/var/lib/orca/.config/bd/config.yaml` (container), by bd config set node_id babbie:

```yaml
node_id: "babbie"
```

The checkout also has `git config beads.role maintainer` and `.beads` at mode
0700, both at bd's prompting. Codex runs a hook only once it is trusted in an
interactive session, so the Beads hooks above stay idle until the operator
trusts them.

## The restarts

The first restart, at 19:53 UTC, showed that sessions are primed: the drop-in
put `BEADS_DIR` and `BEADS_DOLT_SERVER_MODE` in every session and the managed
file in `/etc/claude-code/managed-settings.d/`. It also showed two gaps. The
Dolt server did not come back with the container, so `beads-dolt.service`
now starts it with the controller. And Claude Code's shell snapshot keeps
only `PATH` from `.bashrc`, so a Claude session's actor now comes from a
`SessionStart` hook writing to `$CLAUDE_ENV_FILE`; the `.bashrc` line serves
Codex, whose thread id is tested first, and takes the id's last eight
characters, because Codex thread ids are UUIDv7 and their leading characters
are a timestamp that sessions started together share.

Two sessions, two actors: a `claude --print` worker came up as
`claude-24ae220b@babbie`, primed, and claimed a part; this session's claim on
the same part was refused with "issue already claimed by
claude-24ae220b@babbie". `bd unclaim` by another actor is refused too; the
worker had exited, so `bd unclaim --force` released it.

The second restart, at 21:08 UTC, proved the fixes. The controller was
active at 21:08:28 and `beads-dolt.service` at 21:08:29, with the Dolt server
running. The working session resumed after the restart, and its
`SessionStart` hooks ran again: `bd prime` reached the store, and the actor
hook set `BEADS_ACTOR=claude-735c6e1b@babbie`. A subagent of that session
reported the same actor, as a subagent shares its parent's environment; a
separately started session had already shown its own actor after the first
restart. `bash -lc` with `CODEX_THREAD_ID=01a1938b-c525-78b1-bd2e-04a9ed801bff`
gave `codex-ed801bff@babbie`. The sync at 21:10:51 moved `refs/dolt/data`
from `d467a51` to `a1ee4ed` and pushed it to Radicle. Both timers ran through
both restarts; after the first, the 20:00:51 runs synced and skipped the
export off `main`.

## The sub-issues

**weforge-method** (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), sub-issue
`703d9e8140bea3759eac76adf054e6dd567c991e`: the Superpowers integration
gained a Planning store answer, applying when the environment sets
`BEADS_DIR`, in `working.md`, `brainstorming.md`, `planning.md` and a new
`executing.md` routed for both execution skills, with ADR 0016. Review found
that under subagent-driven development no claim instruction reached anyone
and that `bd ready` was not scoped to the change; the controller now claims
and closes and passes the bead's ID in the implementer's brief, and execution
reads `bd ready --parent <epic>`. Patch `bd2d4f31…` merged as
`abfead99f004db951e59c0ee0bdc85290d211df6` and was delivered: the host refresh
moved Babbie's checkout to it, the installation check passed, the installed
route printed `executing.md` for both execution skills, and a fresh
`claude --print` session used `weforge:method` and listed the plugin's
skills. No fresh Codex session was run; the installation check reports that
Codex's copy equals the checkout.

**pentaxis93-dotfiles** (`rad:z22zEcMkDezFezCdr3wvNvA2KZZ92`), sub-issue
`47595fdbf09c9de53a122a2feaf072758ead4c2b`: the workstation profile installs
the pinned pair with verified amd64 and arm64 digests, sets the environment in
`~/.zshenv`, merges Claude's and Codex's Beads hooks into their settings with
modify scripts, and syncs hourly with `bd-sync.timer`. Its tests ran on Mani,
since the container has no zsh or chezmoi. Review found that the Codex merge
also removed Orca's own `codex-hook.sh` entries; it now matches only bd's
commands, which Mani's real `hooks.json` confirmed, and the unit's command was
run under real systemd as a throwaway unit. Patch `87c9f4a4…` merged as
`9bf835d04266b613408a13fee787e3b9e7a439a6`; the UUIDv7 correction followed as
`d4a2ad0f…`, merged as `00fff8c4d4b046a462b22464e443bcf3010fd0bb`, reviewed by
this session since the repository names no review practice. Mani was applied
by this session; Oreb by the operator, after rebasing two unpublished local
commits onto `rad/main`. On each, the store's checkout was cloned and
bootstrapped from the hub, `bd sync` completed, every change's epic was
listed, and `bd-sync.service` ran cleanly. Oreb takes `00fff8c` at its next
apply.

**pentaxis93-nix-config** (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`), sub-issue
`f4b2f748f9fe5927427fb76da740a55e9f1d18ab`: the new Babbie declares the
pinned pair as release-build derivations, the environment with
`BEADS_DOLT_SERVER_PORT` so bd treats the declared server as externally
managed, the hooks, the Dolt server, the hub and the mirror timers, with a
`beads-pins` check. Review found four things, all addressed: the server unit
lacked `git` and `ssh`, which server-mode sync runs inside the server; the new
hub's address needs a committed `sync.remote` at the cutover, now in its
README; its hooks merge also matched Orca's `codex-hook.sh`; and its Codex
actor used the timestamp head of the thread id. Patch `2df78eae…` merged as
`dcf3e859be3ec3219c481022ed361b28d10fdc92`. Nothing is applied until the
cutover.

## Population

Every change in flight became an epic labelled with its slug, its brief in
the description and its open parts as child beads, with blocks dependencies
where its home issue gives an order. Finished parts are named in each epic's
description, not entered.

| Change | Home | Open parts | Order |
| --- | --- | --- | --- |
| `weforge-ci` | weforge-infra | 7 | registry, infrastructure and the two enabled switches, then the gate, the members, the close |
| `chosen-labels` | weforge-infra | 4 | weforge, infrastructure, gate, public parts, in sequence |
| `declared-pages` | weforge-infra | 5 | infrastructure, gate, then weforge and pentaxis93.dev, then the public parts |
| `weforge-pages` | weforge-infra | 4 | the guest and gate, then the explorer and the README, then the pin |
| `radicle-releases` | weforge | 2 | none |

`babbie-guest` and `workstation-nix`, marked for the operator's decision, and
`task-planning` were left. On Babbie each slug resolves to one epic and each
change's ready list matches its home issue's next part. On Mani and on Oreb
each slug resolves to one epic, and Mani's ready list for `weforge-ci` matches
Babbie's.

## Merge and publication

The home's patch `56fc28c1…` had a final whole-branch review against the spec,
the plan's review focus and the executor's rulings; it found no critical
problem and the two documentation defects above, both fixed. Its history was
reshaped into five commits with the reviewed tree, and it merged as
`a3f305e2e387df7dfa7bebdb82b0043f7f51afef`. The first export followed as
`ac026679cf9994f4048cc21860a1b463d6cf25a4`, 35 issues committed by "WeForge
beads mirror", and `seed.weforge.build` serves it.

## Left for the operator

- Trust the Beads hooks once in an interactive Codex session, on Babbie and
  on each workstation.
- Decide bd's usage metrics: its per-user configuration on Oreb carries
  `metrics.disabled: false` with an endpoint at `gastownhall-eventsapi.com`.
- WeForge's own `bd prime` text: the default tells every session that the
  repository has no remote and must not push, and prohibits tools WeForge's
  sessions use. bd reads a tracked `.beads/PRIME.md` in its place; the
  wording is a change of its own, filed in the store.
- Oreb takes the dotfiles follow-up at its next apply, once its Radicle node
  fetches again.
- The cutover adopts pentaxis93-nix-config's declaration, with the steps its
  sub-issue lists.
- Two small documentation points the final review left: `AGENTS.md`'s
  Delivery line does not mention the hourly export commits pushed to `main`,
  and `CONTRIBUTING.md` names Babbie's node before it says what Babbie is.

## Task by task

1. Spec marked approved and committed with the plan; `python3 checks/check.py` passed.
2. `rad issue open … --labels planning-beads` (the plan's `-l` does not exist) → `0ef2c02`, open.
3. Eight tests written and seen failing, then `scripts/mirror_beads.py`; `checks/check.py` runs them: "Ran 8 tests".
4. ADR 0012 and ADR 0007's status; "Validated 12 decision records".
5. `CONTRIBUTING.md` and `AGENTS.md`; the check passed and no text still calls the brief the home issue's body.
6. Assets verified and installed; `bd version` 1.3.2, `dolt version` 2.6.2; hub seeded with commit `32361cd` and reached over ssh.
7. `bd init`, the remote and two settings, `bd dolt push` → `refs/dolt/data` on the hub; tracked files committed and the branch published.
8. Checkout cloned, `bd dolt start`, `bd bootstrap` in server mode; this change's epic and its six parts created, with blocks dependencies; `bd sync` exit 0; `bd ready` listed the parts with no blocker; the home issue commented.
9. Managed settings, drop-in, Codex hooks, actor line written as the hand setup shows; `systemctl --user cat` showed the drop-in in the unit.
10. Units written and verified; the first sync at 19:41:48 pushed `refs/dolt/data` `702c8ba` to Radicle ("Synced with 3 seed(s)"), fetched on Mani under Babbie's namespace; the export skipped off `main`; both timers enabled.
11. Two restarts, as above; the session-configuration part closed.
12. weforge-method merged and delivered, as above.
13. pentaxis93-dotfiles merged, applied on Mani and Oreb, both bootstrapped, as above.
14. pentaxis93-nix-config merged, as above.
15. Population, as above.
16. Home patch merged; checkout switched to `main` with `git branch -f main rad/main && git switch main`; first export `ac02667`; public rebuild verified; this record.
