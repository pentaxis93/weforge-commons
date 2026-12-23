# WeForge's programs in Rust, November 2026

Record of the change that moved the programs WeForge writes and runs into Rust:
the pack's bridge, forge, merged check and move-parts, nix-config's agent
helpers and weforge-infra's VM-test tools. It also retired the Method plugin
for the city's pack, started sessions through the city, and took python3 and uv
out of Babbie's profile for every user. It belongs to the
spec (`docs/superpowers/specs/2026-11-03-rust-shop-design.md` at `93b5e31`), the
plan (`docs/superpowers/plans/2026-11-03-rust-shop.md` at `93b5e31`) and
[ADR 0014](../adr/0014-weforge-writes-its-programs-in-rust.md). Its slug is
`rust-shop`. The commands and results below come from the execution notes and
ledger; they describe the completed work before this evidence was written.

The work ran on 2026-11-03 and 2026-11-04 on the development host, Babbie, from
one controller session that dispatched an implementer and a fresh reviewer for
each task. A broad patch review on the most capable model preceded every
merge of weforge-method, nix-config and the home's check; the small mechanical
patches are named below where they merged without one. Under the operator's
authority of 2026-11-03 the controller opened, reviewed and fast-forward merged
every part's patch; it stopped for the two deploys.

## Where the plan was departed from

- Task 1 opened a new patch. The plan said to revise the design's patch
  `0f6a101`, but that patch had already merged, so it could not be revised.
- Rust 1.98.1 comes from rust-overlay in weforge-method. The plan assumed
  nixpkgs 26.05 carried it; it carries 1.95. weforge-method's flake builds with
  `rust-bin.stable."1.98.1".minimal` through `makeRustPlatform`, the pattern
  weforge-infra's `ops/package.nix` already uses. nix-config's two crates build
  with the consumer's nixpkgs and declare 1.95, since nix-config's modules use
  the consumer's packages. Task 20's tools use rust-bin 1.98.0, as
  weforge-infra's package does.
- `weforge-forge` fails closed on a missing passwd entry. The plan's
  `Radicle::new -> Radicle` would have failed open. The port must add no
  behaviour, and the Python raised a `KeyError` there; `Radicle::new` returns a
  `Result`, and a missing entry prints an error and exits 1. The review caught
  it and one fix round closed it.
- The gate probe ran in gc's check environment, not as a full formula run. No
  probe build's report survived Babbie's rebuild, so the formula could not
  reach its check. Task 15 records what ran instead.
- Skill names are in the dot form. The plan, and the Task 16 brief, wrote
  `/weforge-method:ship`; Gas City materialises `weforge-method.ship`. The
  patch review of M3 found the colon form unresolvable and the skills were
  renamed.
- The controller ran `weforge init`, not the operator. It built `weforge` from
  its main, 95ba6ae, into a scratch path, took the artifact tools (0.20.0) from
  `weforge tools` under a scratch HOME so nothing shadowed the system `rad`, and
  installed nothing.
- Both deploys ran from Oreb with its own key. From Babbie, deploy-guard refuses
  a deploy that restarts the guest it runs in, and Oreb has no
  `id_ed25519_orca`, so `WEFORGE_INFRA_OPERATOR_KEY=~/.ssh/id_ed25519` named the
  key `admin@metal-1` accepts. Each ran as a detached user unit.
- N2's python3 sits beside gc's tools. The review found that exec checks take
  gc's whitelist PATH, the directories where gc finds bd, gc, dolt and jq plus
  `/usr/bin:/usr/local/bin:/bin`, so a bare python3 prefix on the supervisor's
  PATH would not reach them and every build gate would lose python3. A
  `symlinkJoin` of gc, bd, dolt, jq and python3 now leads the PATH.
- The bridge's city scope still refuses; the Radicle divergence behind it
  predates the change and is left to the operator (Task 15).
- weforge's version returned to `0.2.0-dev`, which its `cargo xtask
  check-versions` and `docs/release.md` require for a change after
  `0.2.0-rc.1`.
- Two members' suites fail on their main as well: docket and gazette-works.
  Task 24 names the tests.
- The brief supervisor parse-error window came from a non-atomic edit of the
  city's `pack.toml`. Task 15 records it.
- The nix store ran out of inodes before Task 3 and out of bytes during
  Task 19's fix wave, while Task 20 built VMs. Dead store paths were deleted
  and `nix store gc` run; the store is documented as rebuilt as needed. Task
  19's fix wave then waited for Task 20.

## Task 1: the home's first patch

`python3 checks/check.py`, run after the three ADR amendments and before the
commit:

```
Validated 14 decision records
Validated 144 documentation links
Validated 18 repository rows and 14 decision rows in README.md
Ran 13 tests
```

Exit code 0. A line-length scan of ADRs 0009, 0010 and 0014 found two lines
over 80 columns, both verbatim link lines to ADR 0009 (ADR 0010 line 15, ADR
0014 line 100). Patch `ee376c71b84903d17f48ceb7e98e50396141c7b0` carried the
task and merged by fast-forward as `00e5bbf`.

## Task 2: weforge-method published

Secret scan of weforge-method's 364 commits: `git grep` for key blocks,
`secret`, `password`, `token` and `api key` over every revision, excluding
`docs/superpowers`, gave 9194 hits on 118 distinct lines, all prose or code
about tokens (context windows, PID start tokens, identifier tokens) and secrets
in the abstract. None is key material or a credential. A scan for credential
formats (`ghp_`, `github_pat_`, `sk-ant-`, `sk-`, `xox?-`, `AKIA`, `-----BEGIN`)
found nothing. Nine session-evidence files carry `total_cost_usd` billing
telemetry, which is not a secret. A scan for tailnet addresses found nothing.

The operator's gate: `rad publish` ran after the clean scan and printed
"Repository is now public". `rad inspect --identity` now carries no
`visibility` field, which Radicle omits for a public repository; it read
`{"type": "private"}` before.

Registration with the seed (Step 3): `weforge init --json --no-install
--no-startup --external-node` in weforge-method returned status ready with RID
`rad:z2LuffJQq988nTwt4xePkdaD8kpYE` and wrote `.weforge/config.toml` naming
`seed.weforge.build`. `git ls-remote
https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git refs/heads/main`
printed `c483f4d04d4a67914fe5e44dc7e607c878aa1d1b`. M1 had already merged, so
the config file rode in M2.

## Tasks 3 to 8: weforge-method, the programs in Rust (M1)

Patch `e367847458771bc929c615503ee66abffcc7dd82`, "rust-shop: the pack's
programs in Rust, beside the Python", merged 2026-11-03 by fast-forward; M1 is
`c483f4d`. The tasks and their ranges: the crate, flake and test double
(`6ada0fd..dd8d107`), `weforge-forge` (to `980ff79`), `weforge-bridge` (to
`ed99510`), `weforge-merged-check` (to `15ca967`), `weforge-move-parts` (to
`f418471`), and the programs documented and checked (to `c483f4d`).

`nix flake check` passed, including the ignored bd-backed move-parts tests.
`python3 checks/check.py` fails seven `test_merged_*` on Babbie because there is
no bash in `/usr/bin`, identically on main `6ada0fd`; the Rust `merged` tests
carry those cases and pass, so M1 merged with the Python half red as main
already was. The patch review said ready to merge.

Review minors deferred, with Task 14 or 16 where it was due: `hq: null` handling
in the bridge (fixed in M2), `checkFlags` against `cargoTestFlags`, the
installed package running the full suite on every rebuild, no
`meta.mainProgram`, and the forge's escaping of DEL and lack of argparse-style
abbreviations.

## Tasks 9 to 12: nix-config installs the programs (N1)

Patch `1b4fa18c9054c6e70af59bb1dfef74c5e331f5e1`, "rust-shop: the WeForge
pack's programs installed, and the helpers in Rust", merged 2026-11-04 by
fast-forward; N1 is `60afc7a06c1e71a79ba79086235958901c3d45f1`. `tests/run`
passed, including the babbie VM: four programs on the login PATH, and
`weforge-forge --help` names `default-branch`.

The patch review needed fixes: the Codex settings merge dropped comment lines
above declared keys (toml_edit's insert clears key decor), a status test
ignored the exit status, and the README was stale. One fix wave addressing
six findings, a single commit, `cdb6ccb..60afc7a`, closed them, with a test
for the comment case, and the re-review approved. nix-config's crates build
with nixpkgs 26.05's Rust 1.95.

## Task 13: Babbie takes the programs

The operator's gate. weforge-infra patch
`6811b83dba742586d9d362bb227b57b5694048b4`, "rust-shop: Babbie takes the pack's
programs", merged 2026-11-04 as `340be65`, with `pentaxis93-nix-config` at N1.
`tests/run --check guest-babbie` passed. The operator approved the deploy on
2026-11-04.

From Babbie, `bin/deploy --skip-checks .#metal-1` was refused by deploy-guard
("refused: this deploy restarts babbie, the guest it runs in"). A first run on
Oreb was refused for the missing `id_ed25519_orca`; the second ran as a detached
user unit with `WEFORGE_INFRA_OPERATOR_KEY=~/.ssh/id_ed25519` and printed
"Deployment confirmed.", exit 0, with no rollback line. Babbie restarted. (The
patch's `rad announce` timed out once; Oreb fetched it without trouble.)

On Babbie after the restart:

- `command -v weforge-forge weforge-bridge weforge-move-parts
  weforge-merged-check` printed four paths under `/run/current-system/sw/bin`.
- `weforge-forge --repo ~/src/weforge-commons default-branch` printed
  `{"branch": "main", "head": "00e5bbfce9e079cce525e6a2a8f2e1be865796bb"}`.
- `systemctl --user is-active gascity` printed `active`.

## Tasks 14 and 15: the pack calls its programs by name, and the city's pin moves

weforge-method patch `a9ae9773cc0f0ddd868bacd71e6e3bb590d09c96`, "rust-shop: the
pack calls its programs by name", merged 2026-11-04 as `d803bee` (M2).
`python3 checks/check.py` exited 0 with the Python tests gone, and `nix flake
check` passed. The bridge's `hq: null` skip became `unwrap_or(false)`. The patch
review said ready to merge.

The city's `pack.toml` and `packs.lock` were pinned at
`d803bee2bb813518f21f9fef0862525a1a88bd3c` with `gc import install`
("Installed 6 remote import(s)"), and `gc lint` was ok. City patch
`ebb0e695358827971d1614942a68a978ecdf71bf`, "rust-shop: the city's pack calls
the programs by name", merged as `6e965ac` and `~/cities/weforge` was pulled
clean. It merged without a separate review, since it copies what
`gc import install` wrote, which `gc lint` and the diff stat verified. The
supervisor logged "orders reloaded: changed bridge" at 01:25:00.

### The bridge observation

The bridge's first run on the Rust program began at 01:25:13. Its log starts
`+ gc --city /var/home/pentaxis93/cities/weforge rig list --json`. Each rig scope
committed, pushed (`DOLT_PUSH` status 0) and reclaimed. The city scope failed at
`weforge-forge --repo /var/home/pentaxis93/cities/weforge push-ref
refs/dolt/data` with `{"refused": "target-moved"}`, so the run exited 1.

That failure predates the change: the Python bridge failed identically in 29
runs (the journal's 58 lines are two per run), the first at 2026-11-03 20:19:36,
ten minutes after `dd9f1a9`, and the last just before the pin. The city's
`refs/dolt/data` in Radicle storage (`dd9f1a9`, 2026-11-03 20:09) has diverged
from the hub's (`2bc3492`), with 63 commits only on Radicle and 31 only in the
hub, as of 2026-11-04 01:25; the hub has moved since. The forge refuses a
non-fast-forward by contract. The port reproduces the Python exactly, and
which history wins is the operator's decision, so it was filed as discovered
work under the city's part and left.

### The gate observation

No closed probe build's report survived Babbie's rebuild, so the formula could
not reach its check. The pinned pack's `assets/scripts/checks/merged.sh` was run
instead in gc's documented exec-check environment: `env -i`,
`PATH=/run/current-system/sw/bin:/usr/bin:/usr/local/bin:/bin`, `HOME` the city,
`GC_HOME`, `GC_BEAD_ID`, `BEADS_DIR`, no `RAD_HOME`. Against a real bead it
printed `merged-check: bead metadata is missing or malformed` and exited 1. The
shim ran `weforge-merged-check` by name from the system profile, which reached
the bead through gc and failed closed. The full formula path, and gc's own
exec path, are exercised by the pilot's probe build. This probe could not
have shown that the programs resolve on the whitelist PATH after N2; the final
fix below is where that was found.

### The parse-error window

The pin edit of the city's `pack.toml` was done with two `sed` steps, which left
an unterminated string for about twenty seconds. The supervisor logged parse
errors at 01:24:2x and recovered by 01:24:40, with none after. The live config
is written atomically from there on.

## Tasks 16 and 17: the plugin retired, the pack delivered by its flake (M3)

weforge-method patch `315c090986aab3646e4171104defa856c9bf5fa4`, "rust-shop:
the plugin retired, the pack delivered by its flake", merged 2026-11-04 as
`4ac2cff22f0bf9895ab6b58016b69aefc635c4b1` (M3).  `git ls-files '*.py'`
prints nothing, and `nix flake check` passed.

The patch review needed fixes: the skills' names in the colon form,
which Gas City does not give, and a delivery step with the wrong target
and host. The skills name themselves `weforge-method.<skill>`, as the city
materialises them.  One fix wave addressing seven findings, a single commit,
`eb0ffbe..4ac2cff`, closed them and the re-review approved. Deferred minors:
the skills' README Install sentence, two unwrapped lines in a `SKILL.md`,
and a delivery step repeating `gc import install`.

## Task 18: the city carries the skills

The city was pinned at M3 (`gc import install`; `gc lint .` ok). A session
started with `gc session new claude --no-attach` (closed after) materialised in
`~/cities/weforge/.claude/skills`:

- `weforge-method.documentation`
- `weforge-method.radicle`
- `weforge-method.reshape`
- `weforge-method.ship`

They sit beside `gc.mayor`, `superpowers.brainstorming` through
`superpowers.writing-plans` and the `core.gc-*` skills. City patch
`fff2e8b47e866979eb33a2c0afbe1c9c1aaa1986`, "rust-shop: the city carries the
Method's skills", carried the pin, the Sessions pointer, the removal of
`.weforge/method.toml` and a note of superseded statements under the pilot's gap
catalogue. It merged as `fbbf3b0`, was reviewed and approved, and the city was
pulled clean with `gc lint .` ok. The bridge's city scope still meets the
divergence recorded under Task 15.

## Tasks 22 and 23: the home (C2)

Patch `633bd0af1928223235da6dbd188e3042d4fa3e3a`, "rust-shop: the home's check
in Rust and its conventions on sessions", merged 2026-11-04 as `6d48a01` (C2).
`cargo test` runs 26 tests (records, links, readme, planning) and passes;
`checks/check.py` is gone. The C2 review said ready to merge.

Rulings kept: the ADR date check accepts a day of 1 to 31 in any month and any
year, as the plan's hand parse specifies, so an impossible date like
2026-02-30 passes; and the document walk skips dot directories, so a future
tracked `.github/*.md` goes unchecked for links. Review minors left to the
operator: the session-kinds paragraph of `AGENTS.md` keys on `GC_SESSION_ID`,
which a city session likely always sets; its CI sentence no longer says what the
image has; the pointer wraps `gc session new claude` across lines, which grep
misses; and a `.gitignore` comment cites ADR 0014 for the Beads scope rule,
which belongs to another record.

## Task 24: the other members

Each merged 2026-11-04 by fast-forward, patch titled "rust-shop: sessions start
through the city":

- docket (weforge-docket): patch `fe3e0cab76e76b63cd767b3f51cfff4e3ab3ad1c`,
  merged as `a13b1fa`. Sessions pointer; `.weforge/method.toml` removed.
  `cargo test` has one failure,
  `a_check_that_leaves_its_process_group_is_still_stopped_at_the_timeout`, that
  also fails on its main `388d1e0`.
- gazette-works: patch `7a58fdf754e39dcaff975fc0905ca59d44cd9ef2`, merged as
  `1bad2b2`. Pointer, and the README's Development sentence now says sessions
  start through the city; `method.toml` removed. `gazette --test abandon` has
  eight failures, which also fail on its main `dce05b5`.
- weforge: patch `a50b1fa175c71c320d3f2f71b9c3c71e4a87df18`, merged as
  `e1dadbd`. `method.toml` removed, and the workspace version returned to
  `0.2.0-dev`. All its checks pass.
- weforge-internal: patch `4d20ba4bdea3329088f9d13891f64d723fbbf27e`, merged as
  `610ee20`. `method.toml` removed.

### The members without a pointer

weforge lost only its `method.toml`, and weforge-internal likewise; neither
takes a Sessions pointer, neither has one to replace, and weforge-internal
has no Checks line. weforge-explorer has neither a pointer nor a `.weforge`
directory, so it has no part. A review approved the four patches together.

## Task 19: python3 and uv leave the profile (N2)

nix-config patch `cb79022cbcc7ce01a3a3864d3a05f06841956e11`,
"rust-shop: python3 and uv leave Babbie's profile", merged 2026-11-04 as
`09e56cea2b2cf620202ac69338b80f3e10696de3` (N2). `tests/run` passed, including
the babbie VM, where a login shell resolves neither python3 nor uv. The
supervisor's PATH resolves python3, and so does the exec-check whitelist PATH
built as the pilot recorded it. The weforge-method input moved from M1 to M3,
since Babbie otherwise keeps M1's bridge with its `hq: null` skip, fixed in M2.

The review found the whitelist problem described above, and one fix wave
addressing four findings, a single commit, `4c9360e..09e56ce`, put the
`symlinkJoin` at the head of the PATH with VM assertions that reproduce the
pilot's recorded rule.

## Tasks 20 and 21: weforge-infra and the second deploy

weforge-infra patch `f88dbf10f14ec6192d8543750043796f06294766`, "rust-shop:
Babbie without python3 and uv for everyone", merged 2026-11-04 as `378ca2a`. It
carries Task 20's VM-test tools, `serve`, `reach` and `forge` in Rust with the
ping listener and connection probe as socat glue (forward-policy, guest-babbie
and health-pending pass; `git grep python tests/` leaves only
`seed-publish.nix`'s check that the seed-publish wrapper does not contain
"python"), and Task 21's input bump to N2
`09e56ce`, the Sessions pointer and the removal of `.weforge/method.toml`.
`guest-babbie` passed. The listener records a ping only on a request line,
because the brief's inline socat counted bare connections and made
health-pending fail. Task 21's diff was nineteen lines and the controller
read it inline, without a separate review seat.

The operator's gate. The deploy was approved on 2026-11-04 and run from Oreb
(`bin/deploy --skip-checks .#metal-1`,
`WEFORGE_INFRA_OPERATOR_KEY=~/.ssh/id_ed25519`): "Deployment confirmed.",
exit 0. Babbie restarted.

### What Babbie resolves after Task 21

- `zsh -lc 'command -v python3 uv'` exits 1: neither resolves for a user.
- The supervisor's PATH begins with
  `/nix/store/vcxmxvk7…-gascity-supervisor-path/bin`, which resolves python3.
- The exec-check whitelist PATH, built from where bd, gc, dolt and jq resolve
  plus `/usr/bin:/usr/local/bin:/bin`, resolves python3 from that directory.
- The gc tmux server's PATH starts with the same directory.
- `/etc/claude-code/managed-settings.d/` holds only `pentaxis93.json`.
- `cl --help` prints `Usage: cl [model] [effort] [-- native-arguments...]`.
- The four `weforge-*` programs are on PATH, and `gascity` is active.
- The bridge ran at 03:09, 03:20 and 03:31. Every rig scope pushed, and the city
  scope was refused `target-moved`, the divergence recorded under Task 15.

That verification checked python3 on the whitelist PATH only. It did not check
that the pack's own programs resolve there, which the final fixes below found.

## The final fixes: the publish gate's programs and tools (N3, N4)

The final review found that since N2, gc's exec-check whitelist PATH (the
directories where bd, gc, dolt and jq resolve, now the joined supervisor-path
directory, then `/usr/bin:/usr/local/bin:/bin`) no longer reached
`weforge-merged-check` or `weforge-forge`, so the publish gate would have
failed. The programs sit in the system profile, which that PATH no longer
includes. The controller's post-deploy verification of Task 21 had checked
python3 on that PATH only.

nix-config patch `137bc40be7f4caaa31e3d7f6ccc202c25cb3a47d`, "rust-shop: put
the publish gate's programs where Gas City's checks look", merged as
`e3ae0de0ac48673f6014b644688877ebf18ce4d2` (N3). It adds the option
`pentaxis93.gascity.supervisorPackages`, which the weforge-method module fills
with the pack's programs. The VM asserts that both programs resolve on the
reproduced whitelist and that `weforge-merged-check` runs there
(`merged-check: GC_BEAD_ID is required`, exit 1). The VM check failed first with
`missing weforge-merged-check`.

weforge-infra patch `ba99adea0d5adf7742bda0565fb049d55060ef9c`, "rust-shop:
Babbie's publish gate finds its programs", moved the input to N3 and merged as
`4641102`, guest-babbie passing. The third deploy, approved by the operator and
run from Oreb, ended "Deployment confirmed.", exit 0. On Babbie, both programs
then resolved on the whitelist PATH, but the gate's `gc bd show` failed inside
gc: `reading cached import …: git rev-parse HEAD: exec: "git": executable file
not found in $PATH`. Before N2 the whitelist was the system profile, which holds
git; with git added to the PATH by hand, the probe reached the bead.

nix-config patch `ea81927498b5c89fa086404b3c1c0dcc8a97f352`, "rust-shop: give
Gas City's checks the system profile beside its tools", merged as
`b666395ee8f2b9128bae56381676d021c1077f0e` (N4). The join now also takes the
system profile, after gc's tools, python3 and the pack's programs, so a check
finds everything it found before N2, plus python3. The VM asserts that git,
bash, grep, sed, awk, find, xargs, flock and tmux resolve on the reproduced
whitelist; it failed first on `git --version`. weforge-infra patch
`f61adf2fb820fd7745c21e6987aeeba0f44b5e9e`, "rust-shop: Babbie's checks keep
the system profile", moved the input to N4 and merged as `021339c`,
guest-babbie passing. The fourth deploy, approved by the operator and run from
Oreb, ended "Deployment confirmed.", exit 0.

The gate probe on Babbie afterwards, as gc runs an exec check: the whitelist
PATH, built from where bd, gc, dolt and jq resolve on the supervisor's PATH, is
`…-gascity-supervisor-path/bin:/usr/bin:/usr/local/bin:/bin`, and
`weforge-merged-check`, `weforge-forge`, python3, git and rad all resolve on it.
The pinned pack's `assets/scripts/checks/merged.sh`, run under `env -i` with
that PATH, `HOME=<city>`, `GC_HOME`, `BEADS_DIR` and a real bead as
`GC_BEAD_ID`, printed `merged-check: bead metadata is missing or malformed` and
exited 1: it reached the bead through gc and failed closed, as a bead that is
not a workflow iteration should. `zsh -lc 'command -v python3 uv'` still exits 1.

## The completion condition

The epic's condition: "Complete when: the programs WeForge writes and runs in
these repositories are Rust (judged, not measured; shell only as glue), the
pilot's bridge and publish formula run on them, sessions start through the
city, and Babbie no longer installs python3 and uv for every user."

- The programs are Rust, shell only as glue: **met.** weforge-method's
  `git ls-files '*.py'` prints nothing; the check of the home is a Rust crate
  and `checks/check.py` is gone; nix-config's helpers and weforge-infra's
  VM-test tools are Rust, and `git grep python tests/` leaves only a check
  that a wrapper does not contain "python" (the image assertion for python3
  in weforge-infra's flake checks an image WeForge does not write). The
  shell that remains is launchers, the ping listener and the connection
  probe, and Nix glue. Python remains where a retained service needs it:
  the supervisor keeps python3 for exec checks.
- The pilot's bridge and publish formula run on them: **met, with an
  exception.** The bridge runs the Rust programs for every rig scope, from the
  pin at M2, and again after the second deploy. Its city scope is refused by
  the Radicle divergence, which predates the change and is the operator's to
  resolve. The publish formula's check ran as gc runs it at Task 15 and reached
  `weforge-merged-check` by name, but after N2 neither the programs nor git,
  which gc itself needs, resolved on gc's whitelist PATH; N3 and N4 put them
  there. After the fourth deploy the gate, run as gc runs it, reached the bead
  and failed closed (see the final fixes above).
  No full formula run was possible without a surviving probe report, so the
  pilot's probe build is its full exercise.
- Sessions start through the city: **met.** The city carries the four
  `weforge-method` skills beside the Superpowers and `core.gc-*` ones, the
  plugin is retired, and the Sessions pointer in weforge-method,
  pentaxis93-nix-config, weforge-infra, the city, weforge-commons, docket and
  gazette-works says so. weforge and weforge-internal carry no pointer, and
  weforge-explorer has no `.weforge` directory.
- Babbie no longer installs python3 and uv for every user: **met.** A login
  shell resolves neither, while the supervisor, the exec-check whitelist and
  gc's tmux server resolve python3, as gc's exec checks need.

## Left for the operator

- Decide which history of the city's `refs/dolt/data` wins, so that the
  bridge's city scope publishes (63 commits only on Radicle, 31 only in the
  hub, as of 2026-11-04 01:25; the hub has moved since).
- The pilot's probe build runs the publish formula in full and exercises gc's
  own exec path.
- The deferred minors named under Tasks 3 to 8, 9 to 12, 16 and 17, and 22 and
  23, and the pre-existing failures in docket and gazette-works.
