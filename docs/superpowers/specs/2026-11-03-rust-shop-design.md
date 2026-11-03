# rust-shop: WeForge's programs in Rust

Slug: `rust-shop`. Home: weforge-commons. Decided by
[ADR 0014](../../adr/0014-weforge-writes-its-programs-in-rust.md).

## Intent

WeForge is a Rust shop. The rule was applied in gazette-works and
weforge-infra but not recorded, and Python spread into the repositories the
Gas City pilot stands on, one plan copying the last. ADR 0014 records the rule.
This change brings the live repositories under it before the pilot builds
further: the operator wants a clean and proper foundation before Task 16 of the
gascity-pilot plan proves delivery on a probe rig. The pilot's epic waits on
this one.

The rule is simple and is judged as such: the programs WeForge writes and runs
are Rust, and shell only glues tools together. No mechanical test of purity is
part of this change; the operator judged that an exact test becomes a problem
of its own.

Two decisions of the operator, made while designing this change, shape it:

- **weforge-method is public.** It was private from its founding on
  2026-09-15 with no recorded reason, and ADR 0006 already counted a public
  document pointing into it as a defect.
- **Sessions start through the city from now on** (`gc session new`), not as a
  bare `claude` or `codex` in a repository. In Gas City the Method takes a
  thinner role: the WeForge pack, an integration and configuration layer. The
  plugin, which exists only for sessions started outside the city, is not
  needed, so its Python is retired rather than ported.

## What is there today

On `main`, as of 2026-11-03:

- **weforge-method**, private, about 4,800 lines of Python with tests, in two
  halves.
  - *The pack's programs*, which the city runs: `assets/scripts/forge` (the
    forge contract and its Radicle adapter); `assets/scripts/bridge.py`, the
    city's `bridge` order every 10 minutes
    (`exec = 'python3 "$ORDER_DIR/../assets/scripts/bridge.py"'`);
    `assets/scripts/checks/merged.sh`, a shell wrapper around inline Python,
    the publish formula's merged gate; `commands/move-parts/move_parts.py`
    behind `run.sh`; and their tests (`tests/test_forge.py`,
    `test_bridge.py`, `test_publish.py`, `test_move_parts.py`,
    `test_pack.py`, `test_fragment.py`). The publish formula's workflows call
    `forge` and `merged.sh` by their paths in the pack. The city imports the
    pack from the checkout `~/src/weforge-method` at a pinned commit
    (`pack.toml`, `packs.lock`).
  - *The plugin's machinery*, about 2,500 lines: the loader's `route`, which
    the `weforge:method` skill runs; `checks/installation.py` and
    `check_installation.py`; the `check.py` of the loader, each harness, the
    WeForge package and the superpowers integration; the Codex worker's
    `resolve_plugin_skill.py`. The plugin also carries Markdown: the WeForge
    package's skills (`weforge/skills/{ship,radicle,reshape,documentation}`),
    the harness worker skills, and the superpowers integration's answers per
    stage (`methodologies/superpowers/*.md`, `routes.toml`,
    `contract.toml`, `agent-types.toml`).
- **The plugin is not installed on the new Babbie.**
  `/etc/claude-code/managed-settings.d/weforge-method.json`, from
  pentaxis93-nix-config's `modules/terminal.nix`, declares the marketplace at
  `~/.local/share/weforge/method`, which does not exist. weforge-method's
  `docs/delivery.md` still describes the old Babbie's Orca controller.
- **weforge-commons**: `checks/check.py` (decision records, links, README
  tables) and `checks/test_planning.py`. `Checks: python3 checks/check.py`.
- **pentaxis93-nix-config** (public; about 750 lines of Python with tests).
  - `modules/beads.nix`: the Claude `SessionStart` hook that writes
    `BEADS_ACTOR` is a `python3 -c` one-liner; the activation that merges the
    planning store's hooks into `~/.codex/hooks.json` runs `merge-hooks.py`.
  - `modules/home/agents.nix`: the activation that restores declared Codex
    settings in `~/.codex/config.toml`, keeping the operator's own, runs
    `merge-settings.py` with `tomlkit`.
  - `modules/home/agent-shortcuts`: the `cl` and `cx` commands.
  - `modules/home/claude/test_status_line.py`, the status line's test.
  - `modules/terminal.nix` installs `python3` and `uv` for every user, and
    `checks/babbie.nix` asserts they are there.
  - Gas City's supervisor runs under a login `zsh`, so it finds `python3` on
    the system `PATH`; Gas City's packs need it.
- **weforge-infra**: two NixOS VM tests start a small Python TCP listener and
  probe with an inline `python -c`; `tests/nixos/forward-policy.nix` holds two
  Python helpers, `serve` and `reach`.
- **Every member's `AGENTS.md`** ends with a "WeForge Method" section telling a
  session to use the `weforge:method` skill.
- **The city** has a `claude` agent template, per rig, that `gc session new`
  can start.

## Goals

1. weforge-method is public, first.
2. The pack's programs are Rust, built by weforge-method's flake and installed
   on Babbie by nix-config, which takes weforge-method as an ordinary flake
   input. The pack, its order and its formulas call them by name.
3. The plugin is retired. Its Python is deleted, not ported; its harness
   skills and its installation machinery go with it; the WeForge package's
   four skills move into the pack's `skills/`, where Gas City gives them to
   the city's sessions. nix-config no longer declares the plugin.
4. Sessions start through the city. Every member's `AGENTS.md` and
   weforge-commons' conventions say so in place of the `weforge:method`
   pointer.
5. weforge-commons' check and nix-config's helpers are Rust, or an established
   tool where one fits. weforge-infra's VM tests use an established tool where
   one does what the Python does.
6. `python3` and `uv` are no longer installed for every user. Gas City's
   supervisor has `python3` explicitly, as Gas City's own dependency.
7. The pilot keeps working through the change: the bridge, the publish
   formula and session start-up are never left pointing at a program that is
   gone.
8. The pack's programs keep their behaviour, proven by their existing tests
   carried over to Rust.

## Non-goals

- Python that WeForge runs but did not write: Gas City's packs, borgbackup,
  podman-compose, `nixos-rebuild-ng`, Python bindings in gdb and lldb, and the
  NixOS test framework, whose test scripts are Python by the framework's
  choice.
- Shell that glues tools together.
- Retired repositories and the attic.
- Python named in specs, plans, evidence and ADRs: they are history.
- The rest of adoption: carrying the Method's answers per stage into the
  pack's prompts, re-vendoring skills, publishing the city.
- New behaviour in the ported programs. A program that deserves redesign gets
  its own change.

## Anti-goals

- A check, test or grep that enforces "no Python".
- A cutover that leaves the city, a session's start-up or the publish formula
  pointing at a program that is gone.
- Rust that only transliterates Python: the ports use Rust's types for the
  records they pass (the forge contract's JSON, bead metadata, TOML settings)
  and Rust's ordinary idioms.
- Porting what is being retired.

## Approaches

Every approach ports the same programs and prefers established tools. They
differ in where the Rust lives and how it reaches Babbie.

1. **Each repository owns its Rust, and Nix builds it.** weforge-method
   becomes a Cargo workspace with a flake; nix-config takes it as an input and
   installs its binaries; weforge-commons gets a small check crate;
   nix-config's helpers become Nix where they can and Rust where they must.
   Babbie stays declared; the cost is Nix work in the Method, and a pack
   program change reaches Babbie through nix-config's lock and a rebuild.
2. **Same ports, the Method stays a checkout, `cargo` builds on refresh.**
   Cheaper now; builds happen outside Nix on the host's toolchain, and a stale
   binary can sit beside new source.
3. **The programs become subcommands of the public `weforge` command.**
   Reuses a working release path; mixes the pack's machinery into the seed's
   command, and every pack change waits on a `weforge` release.

**Chosen: 1**, by the operator, on the recommendation that it keeps the shape
the new Babbie already has, everything declared in nix-config, and keeps each
repository's programs at home. A reviewer then found that a private
weforge-method could not be an input of the public nix-config; the operator
made weforge-method public, which keeps approach 1 as it was.

## The design

### Parts

One change, homed here, with a part in each repository, per ADR 0003 and,
during the pilot, in each rig's scope or under the epic, as CONTRIBUTING.md
says.

1. **weforge-commons** (home): ADR 0014 merged; the README's weforge-method
   row public; the check ported and `AGENTS.md`'s `Checks:` line changed;
   `CONTRIBUTING.md` names ADR 0014 where a plan chooses its stack; its
   `AGENTS.md` and `CONTRIBUTING.md` say sessions start through the city, in
   place of the `weforge:method` pointer. ADR 0010 and ADR 0009 are amended
   in place (below).
2. **weforge-method**: made public after a review that it holds nothing that
   must not be published; a Cargo workspace and a flake providing one
   package with the pack's programs; the pack, order, formulas and
   `move-parts` call the programs by name; the plugin retired; the four
   WeForge skills moved into the pack's `skills/`; `docs/delivery.md`
   rewritten: a merge is delivered when nix-config's lock holds it, Babbie
   has been rebuilt, and the city's pin has moved.
3. **pentaxis93-nix-config**: weforge-method as a flake input, its package on
   the system `PATH`; the managed plugin declaration removed; the helpers
   ported; `python3` and `uv` removed from the interactive install and from
   `checks/babbie.nix`; Gas City's supervisor given `python3` explicitly.
4. **The weforge city**: the pack's pin moved to the commit whose programs are
   installed; its `AGENTS.md` follows weforge-commons.
5. **The other members** (weforge, weforge-infra, docket, weforge-explorer,
   gazette-works, weforge-internal): the `AGENTS.md` pointer changed and
   `.weforge/method.toml` removed. weforge-infra also changes its VM tests.
   weforge-method and weforge-commons remove their own `method.toml` in their
   parts.

`parcel.py` in gazette-works stays: it is material an exercise examines, not
a program WeForge runs. *(Designer's call.)*

### Order

1. ADR 0014's patch merges (open as `0f6a1019`); this spec rides on the same
   branch.
2. weforge-method goes public.
3. weforge-method's flake and Rust ports land beside the Python, which the
   pack still calls.
4. nix-config takes the input and installs the programs; Babbie is rebuilt.
5. The pack switches to the programs by name and the city's pin moves. The
   bridge is watched completing on the new program, and the publish formula's
   gate run once, before the pack's Python is deleted.
6. The plugin is retired and the skills moved; nix-config drops the managed
   plugin declaration, `python3` and `uv`; the `AGENTS.md` pointers change.
   weforge-commons' check and weforge-infra's tests can land at any point.
7. The epic closes; Task 16 of the gascity-pilot plan is unblocked.

### How the pack's programs are found

The flake's package installs binaries whose names say whose they are (for
example `weforge-forge`, `weforge-bridge`, `weforge-move-parts`,
`weforge-merged-check`). The order's `exec`, the formulas' workflows and the
`move-parts` command call them by name. Nothing then depends on where Gas City
caches an imported pack, and the pin only has to be compatible with the
installed build, not equal to it. *(Designer's call.)*

### The plugin's Markdown

The WeForge package's four skills move to the pack's `skills/` unchanged
except for references to the plugin. The harness worker skills are retired:
Gas City starts and watches sessions. The superpowers integration's answers
per stage stay in `methodologies/superpowers/` as Markdown that nothing loads,
the material adoption carries into the pack's prompts; its `checks/` Python
goes. `loader/`, `harnesses/` and the plugin manifests go. *(Designer's call:
keeping the answers keeps adoption's input without porting anything.)*

### ADR 0010 and ADR 0009

With the loader retired, nothing reads `.weforge/method.toml`, and the
Method is no longer a `.weforge/` service. ADR 0010, "A service file carries
an enabled switch", still governs Pages, CI and Docket, so it is amended, not
superseded: an "Amended 2026-11-03 by [ADR 0014]" line under its Status, and
its Consequences paragraph on WeForge Method's route and the `enabled`
migration removed. ADR 0009 is amended the same way where it names
`method.toml` as a service's file. ADR 0014 names the sentences it replaces,
as the repository's convention requires. The WeForge CI plan's Tasks 3 and 4
(the `enabled` migration in the route) are overtaken; their part, `wf-6rx.8`,
was closed on 2026-11-03. Every member's `.weforge/method.toml` is removed in
that member's part. *(Operator's direction to record ADR 0010's Method
consequence as overtaken; amendment rather than supersession is the
designer's call, because the record's switch still serves other services.)*

### Checks and tests

Each pack program's tests become Rust tests, written first against the
existing behaviour, then the port. A repository's `Checks:` line names one
command that runs without Python, such as `nix flake check` or a `cargo`
invocation; weforge-commons, a Markdown repository, gains a Cargo manifest for
its check, as ADR 0014 accepted. An established tool may take what it does
equally well, such as checking links inside the repository.

### nix-config's helpers

- The Codex settings merge must keep the operator's own keys and comments in
  `config.toml`; that is why it is a program. Rust with a format-preserving
  TOML crate, or an established tool that does the same.
- The hooks merge keeps every other entry in `hooks.json`.
- The `BEADS_ACTOR` hook reads the session id from JSON on standard input; a
  shell line around an established JSON tool is glue. *(Builder's call.)*
- The status line is already shell; its test becomes Rust or a shell test.
- `cl` and `cx` become Rust, or shell if they are only glue.

## Constraints

- ADR 0014 as merged.
- The forge contract's JSON shapes and exit statuses, the bridge's behaviour
  (sync each scope, push the allowlist, mail `human` on unrelated histories)
  and `move-parts`' behaviour are kept exactly; the formulas depend on them.
- The Codex merges preserve the operator's settings; a lost setting is a
  regression.
- The Method is supported on Babbie only; no other machine has it installed.
- The gascity-pilot design said the Method keeps serving hand sessions
  unchanged until adoption, and that weforge-method is private. Both are
  superseded by the operator's decisions above; the pilot's evidence records
  it.
- The rust toolchain follows weforge-infra's precedent (`rust-overlay`) unless
  nixpkgs' toolchain is enough. *(Builder's call.)*

## Left to the builder

Crate layout and binary names, argument parsing, the exact `Checks:`
commands, the wording of the `AGENTS.md` pointer, and the plan's split of each
part into tasks.
