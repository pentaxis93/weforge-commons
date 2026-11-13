# The definition: WeForge's factory as one flake, and a city made from its template

Date: 2026-11-13. Status: written on 2026-11-13 from the brainstorm with the
operator, who decided each question and approved each section of the design
there; awaiting the outside review. Home: weforge-method, which this change
makes the factory's repository. Slug: `factory-definition`. The first work
beneath the capability `one-command-install`, on the route to the factory
release. This spec is committed in weforge-commons, on the branch
`factory-definition`, beside the two records it proposes, as its handover
directed; the planning session carries it into the home with its first commit.

## Intent

A person cannot install WeForge's factory today, because the factory is not
one thing. Read on Babbie on 2026-11-13:

- **What builds it is spread over four repositories.** weforge-method holds
  the WeForge pack and its twelve programs. pentaxis93-nix-config, the
  operator's own repository, holds Gas City with its patch, `bd`, Dolt, the
  two harnesses and the supervisor's unit, beside the operator's shell, keys
  and tailnet. weforge-infra builds Babbie and pins that configuration. The
  city's repository holds `city.toml`, the pack pins and a Mayor's prompt
  that name the operator's paths, hosts and secret files.
- **The pins disagree.** Babbie's programs were built from one commit of
  weforge-method, the city's pack was pinned at another, and `main` was at a
  third. `bd` and Dolt are pinned twice, in pentaxis93-nix-config and in
  weforge-method's `nix/beads.nix`.
- **A new program takes three repositories to deliver.** That morning
  `weforge-capacity` reached Babbie by a merge in weforge-method, a moved
  input in pentaxis93-nix-config, a moved pin in weforge-infra, two patches,
  a check in each and a restart of Babbie from a workstation, which is a
  proposal to the operator with a deadline. The city's pack pin moved
  separately again.
- **The repository set has grown by accretion.** Two repositories carry the
  name `weforge`, and neither is the factory: one holds the Hub's command and
  seed programs, the other is the city. Five live or historical repositories
  appear in no list.

The operator, on 2026-11-13: "we have attic repositories, we have the
functionality split in several different ways, and I have the feeling that
there's a way to rationalize this and make it simpler and saner. And it all
hinges on this Nix flake definition."

This change makes the factory one Nix flake in one repository that WeForge
owns, with every version exact, and a city template that names no path, no
secret, no forge and no provider. Babbie then runs the factory from that
definition as an adopter would. It also records the structure of the whole
repository set, of which the factory's repository is the first piece carried
out. It builds no installer: the light install is the next change beneath the
same capability, and this one leaves it a clean thing to install.

## Principles this change applies

**One definition cannot drift** (weforge-commons ADR 0017). What WeForge runs
and what an adopter installs are built from the same flake, so a fault
reaches WeForge first.

**A distribution supplies the minimum glue, and users adapt to the system**
(the city upgrade's conventions). Each piece is first sought in Gas City's
own vocabulary: a pack imported by path, a fragment a city includes, `gc init
--from`, a delegated supervisor unit.

**The definition holds exactly what a city needs to run, and nothing a person
would have chosen for themselves.** That line decides what leaves
pentaxis93-nix-config and what stays.

**A city holds only its owner's choices.** What WeForge decides arrives by
reference and moves with an upgrade.

## Goals

- One revision of one repository fixes the whole factory: Gas City, `bd`,
  Dolt, the harnesses, the tools they call, the packs and the pack's
  programs.
- A pack's text and its programs cannot disagree, because they are installed
  together.
- A city is made from the template with Gas City's own command, on either
  provider alone, and runs with no forge, no second machine and no optional
  integration configured.
- An upgrade of the factory is one switch that touches no file in the city
  and is undone by one command.
- A merge to the factory's `main` reaches Babbie with no workstation, no
  restart of Babbie and no hand.
- Everything an install places outside the Nix store is listed in one place,
  so that the light install can place it and remove it.
- The repository set has a recorded structure in which each offer has one
  family of repositories and each thing has one home.

## Non-goals

- **The installer.** The one command, the Nix bootstrap on a clean machine,
  the public address a release is fetched from and the uninstall are the
  light install's. This change supplies what it installs and the list of
  what it removes.
- **Cutting a release.** A release is defined here; the first one, its
  number, its published cache of built packages and the upgrade test that
  gates the second are the release's change.
- **The box.** The machine module is built thin and used by the checks.
  Babbie rebuilt as a box is the box's own proof.
- **macOS and other systems.** This change builds and tests x86-64 Linux and
  claims nothing else.
- **The renames, the lists and the deletions** of the structure's record,
  beyond the factory's own rows. Each is named under Left to the Mayor with
  the change that carries it.
- **Delivering a change end to end on Codex alone.** It is a drill of the
  loop, and a gate of the factory release.
- **A redesign of how the Mayor reaches a phone.** The operator intends one;
  this change only makes the present path optional.
- **Isolating a city's sessions from a person's own harness configuration.**
  It is named for the light install's brainstorm under Left to the Mayor.

## Anti-goals

- A second packaging path. Nothing installs a tool, a pack or a program by
  another road than the definition, on Babbie or anywhere.
- A path, a host name, a tailnet name or a secret's path in the template or
  in the pack.
- A forge or a provider assumed by the template or the pack.
- A file in an adopter's city rewritten by an upgrade.
- A pack changed under a build in flight.
- A disruption of the running city: no session lost at the cutover, and
  every step before the last undone in minutes.
- A claim the documents make that no run has shown, such as a system or a
  provider that was never tried.
- The definition writing into a person's own harness configuration.

## Constraints

- **The pins today.** Gas City 1.5.1 with upstream's #7497 applied, built
  from source with Go 1.26.10; `bd` 1.3.2 and Dolt 2.6.2, the projects' own
  release builds verified by SHA-256; Claude Code and Codex from the
  `llm-agents` flake, auto-update off; nixpkgs `nixos-26.05`; Rust 1.98.1
  for the pack's crate; the gascity packs at `0b0d962`.
- **Gas City at v1.5.1, read in its source and not run.** The plan's spike
  runs each point this design rests on before anything depends on it.
  - *An import from a plain path* is read live at every load. Nothing is
    copied to a cache, it has no entry in `packs.lock`, and `gc import
    install` and `gc import check` pass over it. A relative path resolves
    against the city's root. `~` and environment variables are not expanded
    at load. A read-only directory works: the load only reads.
  - *A `file://` source* needs a git repository and a lock entry, so it
    cannot name a directory in the Nix store.
  - *The core, `bd` and gascity packs are embedded in the binary.* A pinned
    source at the binary's own pin resolves with no network.
  - *A fragment that `city.toml` includes* may carry agents, named sessions,
    rigs and agent patches, which append, and providers, which merge by
    field. A fragment's `[orders]` table replaces the city's whole table.
    Imports in a fragment are dropped. A fragment cannot include another,
    and an absent fragment fails every load.
  - *Rig paths* live only in the machine-local `.gc/site.toml`, with the
    workspace's name and prefix. `city.toml` holds none.
  - *`gc init --from <directory>`* copies a local city directory. `gc init`
    with a template and a provider over a directory that already holds a
    `city.toml` exits 2, which the steps in the city's README do not allow
    for.
  - *The supervisor.* Left alone, the first `gc start` writes its own user
    unit with the binary's store path in it and turns on lingering for the
    account, and its uninstall does not turn lingering off. With
    `GC_SUPERVISOR_SYSTEMD_UNIT` and `GC_SUPERVISOR_SYSTEMD_SCOPE` set, it
    drives an existing unit and writes none; the scope must be given, since
    it defaults to the system's. This delegation is an error on anything but
    Linux. One supervisor serves every city the account has registered.
  - *A session's harness wiring* is Gas City's: a Claude session is started
    with the city's `.gc/settings.json`, a Codex session gets hook files in
    its working directory, and an MCP server declared for an agent is
    projected into the session's working directory in the form its harness
    reads. Gas City writes nothing to `~/.claude` or `~/.codex`.
  - *Outside the city* Gas City keeps its home, `~/.gc` unless `GC_HOME`
    names another, a runtime directory, and tmux sockets. Its usage metrics
    are on by default after a first notice, and `GC_DISABLE_USAGE_METRICS`
    turns them off.
- **Babbie is a microVM guest of metal-1.** A change to its system image
  restarts it, from a workstation, on a proposal to the operator with a
  deadline. What is installed in the operator's account is outside that
  image.
- **Clean close is building `weforge-pin`** as its spec has it, by the
  Mayor's decision of 2026-11-13, for the days until this change lands. This
  change retires its pin-specific half and carries the rest over (The
  upgrade).
- **City capacity puts `capacity.toml` in a city,** and a routes fragment
  that the route tool writes and `city.toml` includes; the template carries
  both.
- **The GitHub adapter makes the forge a project's own word.** A project
  names its forge in its committed `.weforge/config.toml` (weforge-commons
  ADR 0021), and every forge operation goes through `weforge-forge`.
- **The identity.** The factory works as the person, with the person's keys
  (ADRs 0015, 0019 and 0022). Logging a harness or a forge in is the
  person's act.
- **Public text names a change by its slug.** Bead IDs stay in the store,
  and a secret is never text; the path of a secret is not a secret.

## Approaches

Each was laid out in the brainstorm as statements of the world afterwards,
and the operator chose.

**Where the factory lives.** *One repository, the one called weforge-method
today:* chosen. It holds most of the factory already, the changes in flight
are undisturbed, and one pin carries a merge from the first day. *One
repository, the one called `weforge` today,* with weforge-method merged into
it: the product's name and public ID would be kept, but the city's busiest
repository would have to move first, an arc that would hold the release's
route behind it. *A repository of its own for the flake and the template:*
one more repository, and every pack change would take two moves for ever.
Both of the first two end with one factory repository named `weforge`; the
choice was which repository ID keeps going, and moving the quiet
repository's contents into the busy one is the cheaper direction.

**Whether the definition carries the packs.** *It does, and a city imports
them by path:* chosen. One lock, one fetch, one switch, and the rule that
the pin never names a pack whose programs are not installed holds by
construction. It costs that every pack change is a new revision that must be
installed, which is why Babbie takes the account's form. *The pack stays a
pinned import beside the definition:* pack text would move without an
install and Gas City's cache would work as upstream intends, but two things
could disagree, an order would exist to reconcile them, and the template
could not name its own commit.

**How a city relates to the template.** *The city holds only its owner's
choices, and WeForge's defaults arrive by reference:* chosen. *The template
is copied once and every file is the adopter's from then on:* simple, and
every city, WeForge's among them, would keep the defaults of the day it was
made.

**What follows what.** *Babbie follows the head and adopters follow
releases:* chosen; it is how the operator already works, and how the
maintainers of most distributions do. *Everyone follows releases:* a release
for every merge, or a city waiting days for a fix to its own prompts.
*Everyone follows the head:* adopters would take every experiment the day it
is made.

**What a fresh city needs.** *Either subscription alone:* chosen. The
operator set it against the cheaper claim, Claude alone, so the design must
make it true and the documents may say it only when a run has shown it
(Completion; Left to the Mayor). *Both subscriptions:* matches Babbie and
doubles the price of a first trial.

## Design

### The structure of the repository set

Each of WeForge's three offers has one family of repositories, and each
thing has one home. The record proposed beside this spec states it in full;
this is its table.

| Family | Repository | Holds | Change from today |
| --- | --- | --- | --- |
| Factory | today's weforge-method | The packs, the programs, the definition and the template; later the `weforge` command | Takes the name `weforge` at the first-run change |
| Hub | today's weforge | The registry, the observatory, the seed's crates and the interface contracts | Takes the name `weforge-hub` at the same moment |
| Hub | weforge-explorer | The Explorer and the site | None |
| Operations | weforge-infra | Hosts, guests and the compute pool | Stops pinning the factory through pentaxis93-nix-config |
| Operations | the city | WeForge's own city: the template plus WeForge's choices | Its repository takes the name `weforge-city` and joins the members |
| Operations | weforge-internal, weforge-commons | Records | None |
| Clients | gazette-works, docket | As now | None |
| Clients | gazette-craft | The newsroom's craft | Joins the members |
| Not a member | pentaxis93-nix-config | The operator's machines | Loses its Beads, Gas City and pack modules and the harness pins |
| Not a member | vane | A design document | None |

weforge-attic and weforge-original-database-archive join the retired list.
weforge-pages-proof, label-proof-1 and label-proof-2 are deleted, as two
repositories were on 2026-10-29. pentaxis93-babbie-ops is the operator's
own and gets a retirement notice in its own README.

This change carries out the factory's row and the rows of
pentaxis93-nix-config and weforge-infra. The rest is recorded as the target,
and each move is named under Left to the Mayor.

### What the definition holds

**In the definition, each pinned once:**

- Gas City with its one patch, `bd` and Dolt. The pins in
  pentaxis93-nix-config and in weforge-method's `nix/beads.nix` become this
  one.
- Claude Code and Codex, with auto-update off.
- What `gc` and the pack's checks call: tmux, jq, git, `flock`, `pgrep`,
  `lsof`, and Python with PyYAML.
- Both forges' tools, `gh` and Radicle's, since the template assumes
  neither forge.
- The pack's programs.
- The packs: the WeForge pack, the Superpowers integration, and the upstream
  packs the city imports.
- The supervisor as a user unit, with the settings that keep sessions alive
  across its restarts.
- The city template and WeForge's defaults for a city.

**Stays the operator's, in pentaxis93-nix-config:** the account, SSH keys
and hosts, the tailnet, the shell, editor and terminal tools, the git
identity, the tmux seat, the status line and shortcuts, the Radicle node's
configuration and peers, the builder delegation, Podman, and the
directories Babbie lays out for cities and worktrees, which are the
machine's facts.

**Stays weforge-infra's:** Babbie's host boundary, storage, backup, health
checks, the compute client, and the secrets.

**Always the adopter's, never in the definition:** the harness logins and
subscriptions, the forge login, and the secrets of any integration.

Three things the survey found in pentaxis93-nix-config are in none of
these lists, because they date from before the city: the Method's workspace
file, which nothing in the pack reads, and the machine-wide Beads session
hooks and Superpowers plugin, which are removed before this change's build
(Findings).

### The flake

The flake at the root of the factory's repository exposes four things.

| Output | What it is | Who uses it |
| --- | --- | --- |
| The factory | One environment: every tool in one `bin`, the packs, the template, the defaults and the supervisor's unit file | An account install; Babbie |
| The parts | Each tool, the programs, the packs and the template as packages of their own | weforge-infra's compute pool, which takes `bd` and Dolt from here; the checks |
| A machine module | A NixOS module that gives a named account the factory and applies the account contract | The checks now; the box later |
| The checks | Described under The checks | The Mayor, at every merge |

One lock file and the fixed hashes of the fetched sources pin everything.
The gascity packs become an input of the flake, so the pack's recorded
copies of upstream's files are checked against that input and no longer
against a pack cache.

**How `gc` is shipped.** The definition's `gc` is wrapped so that every call
hands the supervisor's lifecycle to the definition's unit, with the user
scope named, and turns Gas City's usage metrics off. `bd`'s metrics are off
by the same means or by its own configuration, whichever needs no write to
the account. The README states both defaults, and an adopter may turn them
on. One directory holds every tool, because a step's check runs with only
the directories where the supervisor finds `gc`, `bd`, Dolt and jq.

**The supervisor's unit** is the definition's, and is not named
`gascity-supervisor` or by that prefix, which `gc` treats as its own. It
keeps what Babbie's unit has today: it signals only the supervisor's own
process, preserves the sessions on a signal, survives a session killed for
memory, and does not restart a duplicate that lost the API port. Its
sessions get the factory's tools first and the account's own `PATH` after
them, since a project's checks run with the project's own toolchain.

**One version.** The definition has one version, kept in one place, and
every program and the wrapped `gc` report it with the revision they were
built from. Clean close's change already has the programs print their build
commit.

**Systems.** The flake builds and tests x86-64 Linux. Its pins are written
by system, so that a second system is added pins and not a redesign.
macOS needs its own answer for the supervisor, since Gas City's delegation
is Linux's.

### The account contract

The definition ships a manifest: a list of everything an install places
outside the Nix store, with its place and what removes it. It is the
contract between the definition and whatever installs it. The machine module
applies it; the light install will apply it, and its uninstall will remove
exactly that list.

The manifest holds, as far as the brainstorm read them: the installed
generation itself; the link to the supervisor's unit; whether the account
lingers, which a machine wants and a trial may not; Gas City's home; the
directory in which the bridge keeps its hubs, which the bridge already makes
for itself; the directory in which the pack's programs keep their state (The
upgrade); and any setting `bd` or git needs that cannot be given through the
wrapper. What a harness writes for itself, under `~/.claude` and `~/.codex`,
is the harness's and is listed as such, not removed.

The definition writes nothing into a person's own harness configuration.

### The template and the city

**The template** is a directory in the definition. A city is made by copying
it with `gc init --from`. The repository keeps one source for it, and the
build produces a copy for Claude and a copy for Codex, which differ in the
workspace's provider, the models of the capacity table and the Mayor's
provider-specific settings.

**After the copy an adopter's city holds only their choices:** the city's
name; their provider's models; their rigs, which `gc rig add` writes;
anything they chose to override; and a short section of their own facts for
the Mayor.

**Everything WeForge decides arrives by reference,** through one link in the
city that points at the installed factory. The link is machine-local and
ignored by git, as Gas City's own `.gc` is. Through it the city imports the
packs, by a path relative to the city, and includes WeForge's defaults: the
Mayor's session and prompt, the roles and their routes' starting values, the
orders that escalate to the Mayor, and the intervals WeForge has tuned. An
upgrade moves what the link points at, and no file in the city changes.

The aim is one import at the city and one for each rig. Gas City names a
pack's skills by its import's binding and orders a rig's formula layers by
those bindings, so the four explicit imports each rig has today may have to
stay; the plan's spike settles it. Whatever Gas City cannot layer stays in
the copied files, and a doctor check of the pack compares that remainder
with the installed template and names what differs. It rewrites nothing.

**The Mayor's prompt** arrives from the definition. Its section on the city
takes the city's path, its scope and its rigs from Gas City, not from text.
The city adds a section of its own facts, which for WeForge's city is Babbie
and the workstations.

**The settings file.** The pack's optional integrations are configured
today as overrides in `city.toml`'s `[orders]` table: the files that hold
the two ping URLs, the file that holds the Healthchecks key, the scopes the
bridge publishes and the wake's quiet limit. That table cannot be layered,
so while a city sets it the definition cannot. The pack's programs therefore
read those settings from a small file at the city's root, as
`weforge-capacity` already reads `capacity.toml`, and the `[orders]` table
belongs wholly to the definition. The file holds paths to secrets and never
a secret. An environment variable still overrides it, for tests.

The template ships an example of the file, with every integration shown,
commented, with placeholder values, under a name the programs never read.
An adopter copies it to the real name and edits it. With no settings file
every integration is off: a proposal that needs the active pole is still a
record in the store and stands in the Mayor's briefing, as ADR 0018 requires
of every crossing, and nothing pings. The watchdog and the wake skip what is
not configured and report no failure for it.

**The Mayor's channel** is declared once, in the pack, as an MCP server of
the Mayor's agent, and Gas City projects it for either harness. The
hand-written `.mcp.json` at the city's root, which only Claude reads, goes.

**How the template stays free of each thing.**

| Free of | How |
| --- | --- |
| A person's paths | Rig paths are Gas City's machine-local binding; imports and includes are relative to the city; the prompt takes the city's facts from Gas City; worktrees and hubs go where Gas City and the pack's programs put them by default |
| Secrets | The template holds no secret and no secret's path; the settings file is the adopter's and starts as an example |
| Any one forge | The template names no forge and publishes nothing; a project names its own in `.weforge/config.toml`; both forges' tools are installed |
| Any one provider | The provider is chosen at the copy; no prompt, order or check of the pack names one; the channel is projected by Gas City |

The city upgrade's test that there is one path to the forge is the model: a
test in the pack reads the template, the defaults and the pack's text and
fails on an absolute path under a home, a host or tailnet name, `/run/secrets`
and a provider's or a model's name outside the capacity table and the two
provider copies.

**WeForge's own city** becomes the template plus WeForge's choices: its four
rigs, the Codex rows of its capacity table, Remote Control for the Mayor,
its settings file, and the Mayor's section on Babbie and the workstations.

### The upgrade, the pin and a release

**An upgrade.** The installed factory is one generation in the account. An
upgrade builds or fetches the target revision, checks it, and switches the
account to it. No file in the city changes and nothing is committed to the
city's repository.

**One program does it, for Babbie and for an adopter.** It is clean close's
`weforge-pin`, re-aimed, and the pin becomes the installed revision of the
factory. The convention keeps its sentence: the pin follows the pack.

| Step | What happens |
| --- | --- |
| Target | On Babbie, the head of the factory's `main`, by the `pin` order on its cooldown. For an adopter, a release, by a command the light install wraps |
| Check | A scratch copy of the city is pointed at the new revision and must lint and pass the doctor's checks, as clean close has it |
| Route audit | When the revision changes a formula, a step's prompt, a check or a worker role, the `route-audit` task opens before the switch (weforge-method's ADR 0024) |
| Switch | The account moves to the new generation; the supervisor's unit is reloaded and restarted, keeping its sessions; the city reloads softly, so that a running session keeps what it started with |
| A failed check | Nothing of the running city was touched. One task in the city's scope, one mail to the Mayor, and that revision is not tried again while the task is open |

What retires from clean close's version: the comparison of the pin, the head
and the installed build; the fast-forward of the checkout the city imported
from; the rewrite of versions in `pack.toml` and `city.toml`; and the commit
to the city's `main`, which was the one place the city wrote to its own
`main` without review. A run that waits now waits for one thing, a revision
that will not build, and records it as clean close's waiting task does. The
`pin-level` check reads the installed revision against its target.

**A build in flight.** Gas City's cache kept a pinned pack's old commit for
a build that started under it. A path import has no such copy, so the switch
must never change the pack under a running build. The plan's spike chooses
the means between two: the city names the generation's own immutable
directory, so that a build keeps reading the one it started under until the
generation is collected, or the switch waits for a moment when no build is
in flight and records its wait. It states which it chose and what a build
started before a switch read after it.

**Rollback.** The previous generation stays installed, and an upgrade that
breaks the city is undone by switching back, with one command. The sweep
collects a generation no city and no build still reads.

**The programs' state.** Gas City names a pack's state directory after the
pack's cached copy, so what a program kept there was lost when the pin
moved, which a finding in weforge-method's scope records. Under a path
import the name would change with every generation. The pack's programs
therefore keep their state in one directory for each city, outside the city
and the store, listed in the account contract.

**A release** is a tag on a revision of the factory's repository that Babbie
has run. Its version is the definition's one version. The newest release is
the supported one, and any older one upgrades to it. Babbie never walks the
path from one release to the next, so that path is tested by machine when a
release is cut: a clean virtual machine installs the previous release, makes
a city from its template, upgrades to the candidate and must still pass. The
test needs a previous release, so it is the second release's gate and the
release's change builds it.

The factory's repository is already fetchable by plain HTTPS git from
WeForge's seed, with no Radicle on the fetching machine. The address an
adopter is given, and a published cache of built packages, without which a
first install compiles Gas City and the programs for some minutes, are the
installer's and the release's.

### The checks

- Each pinned tool reports the version it is pinned at. The two pin checks
  move here from pentaxis93-nix-config.
- The programs' tests and the pack's tests run as today.
- The template lints, once for each provider's copy, and the test of what
  the template is free of passes.
- In a virtual machine, the machine module gives an account the factory. A
  city is made from each provider's copy of the template, with the
  provider's readiness probe skipped. The supervisor is active under the
  definition's unit and wrote none of its own, the doctor's checks of the
  pack pass, and the account holds what the manifest lists and nothing
  else.

No provider can be logged in inside a check, so a Mayor that answers is
proven on Babbie, in the scratch cities of Babbie's move.

### Babbie's move

Each step leaves the city working, and every step before the last is undone
in minutes.

1. **Build.** The definition is built in the factory's repository. Nothing
   on Babbie changes.
2. **Install beside.** The factory is installed in the operator's account,
   beside the system's tools. Nothing uses it yet. The steps that install it
   are written in the factory's README, by hand until the light install
   automates them, and they are that change's starting point.
3. **Prove in scratch.** A scratch city on Claude alone and one on Codex
   alone are made from the template with the installed factory. Each one's
   Mayor starts and answers, the doctor passes, and the city is removed. The
   account then holds what the manifest lists.
4. **Rewrite the city's files.** WeForge's city becomes the template plus
   its choices, on a branch. In a scratch copy, Gas City's resolved
   configuration before and after must be equal but for the differences the
   plan names in advance: the packs' sources, the settings that moved to the
   settings file, and the channel's declaration.
5. **Cut over, at a seam with no build in flight.** The city's files merge,
   the old supervisor unit stops and the definition's starts. Gas City
   adopts the running sessions again, as at any restart of the supervisor.
   The old unit is masked in the account, so that a restart of Babbie before
   the clean-up starts the definition's unit alone. The old unit and the old
   files remain, so the way back is one command and one revert.
6. **Clean up.** pentaxis93-nix-config drops `beads.nix`, `gascity.nix`,
   `weforge-method.nix`, the harness pins and the two pin checks, and its
   README and `AGENTS.md` say what the repository now is. weforge-infra
   takes `bd` and Dolt for the compute pool from the definition, and its
   guest check reads the new arrangement. This is the last restart of Babbie
   the factory causes, and it may ride with any other deploy.

## Findings this change takes

| Finding | Disposition |
| --- | --- |
| The machine-wide Beads session hooks: pentaxis93-nix-config gives every Claude session on Babbie a `bd prime` hook and an actor-naming hook, names Codex sessions in `/etc/zshenv` and merges `bd`'s hooks into `~/.codex/hooks.json`. They predate the city, and a hand the city started on 2026-11-13 received `bd prime`'s generic protocol beside its own instructions | Filed under the slug in the city's scope and decided by the operator: removed, delivered and verified before part 1 is built, so that the definition is built on the clean state |
| The pack's state directory moves at every pin move (weforge-method's scope) | Taken whole, by the programs' one state directory for each city |
| The city's README gives recreation steps that Gas City 1.5.1's source refuses | Taken whole: the README's steps are replaced by the making of a city from the template |
| `bd` and Dolt are pinned twice | Taken whole |
| The machine-wide Claude settings in pentaxis93-nix-config enable an auto-updating Superpowers plugin for every Claude session on Babbie, the city's among them, beside the pinned Superpowers pack | Filed under the slug in the city's scope and decided by the operator: removed with the session hooks, before part 1 is built. A city's sessions take Superpowers from the pinned pack alone |

## Parts, in order

The removal of the legacy session hooks and of the machine-wide
Superpowers plugin comes before part 1.

1. *weforge-method, the factory.* The flake's four outputs with their pins;
   the packs as an output and the gascity packs as an input; the wrapped
   `gc`; the supervisor's unit; the account contract and the machine module;
   the template, its two copies and the example settings file; WeForge's
   defaults and the doctor check of the copied remainder; the programs'
   reading of the settings file and their one state directory; the channel
   declared in the pack; the test of what the template is free of; `pin`
   re-aimed with its order and check; the checks; the README, with the
   account's install steps, `docs/delivery.md` rewritten, and the records in
   that repository's series. Dispatched. The pack's changes keep serving
   today's city until the cutover: an override in `[orders]` still works.
2. *Babbie, the install beside and the scratch cities.* The Mayor, with a
   hand.
3. *The city.* Its files as the template plus WeForge's choices, checked in
   a scratch copy; the cutover; `packs.lock` and `.mcp.json` removed; its
   README and `AGENTS.md`. The Mayor.
4. *pentaxis93-nix-config.* The removals. A hand.
5. *weforge-infra.* The pool's input, the guest's check, and the deploy from
   a workstation as the part's task after its merge. A hand, with the
   Mayor's proposal for the restart.
6. *weforge-commons.* The two records accepted, a line on ADRs 0017 and
   0019 that names the record which carried out their consequences, and the
   README's index. A hand.

## Completion

The change is complete when:

- Babbie's city runs its tools, programs and packs from one installed
  revision of the definition, in the operator's account, and the city's
  repository holds no `packs.lock`;
- the resolved configuration matched across the cutover but for the named
  differences, and the sessions running at the cutover survived it;
- afterwards a merge to the factory's `main` that changes a program reached
  Babbie by the `pin` order alone: checked in a scratch copy, switched, with
  no restart of Babbie, no workstation and no hand;
- a dispatched part then merged through the loop with no hand between the
  sling and the part's close;
- a scratch city came up from the template on Claude alone and on Codex
  alone, its Mayor answered, and each was removed leaving the account as the
  manifest says;
- pentaxis93-nix-config holds no factory module, and weforge-infra pins the
  factory through nothing else;
- the checks pass, and the two records are on weforge-commons' `main`.

The measure is in the third condition: one merge and no restart, against
three repositories, two patches and a restart on 2026-11-13.

## Left to the Mayor

- **The legacy session hooks and the machine-wide Superpowers plugin** are
  removed ahead of part 1, by the operator's decision of 2026-11-13, and the
  city is verified without them.
- **The structure's other moves,** each with the change that carries it:
  the three names, `weforge`, `weforge-hub` and `weforge-city`, at the
  first-run change, when the `weforge` command moves into the factory's
  repository; the city and gazette-craft into the members list and
  weforge-attic and weforge-original-database-archive into the retired list,
  with the public steps; the three proof repositories deleted; a retirement
  notice in pentaxis93-babbie-ops.
- **Three findings of the survey, with no verdict here:** the Gazette
  guest's design pins two scripts from the retired weforge-ops, to be
  checked before that repository is treated as history only; the crate
  `agent-launch` is copied between gazette-works and docket and has drifted,
  which is the home team's design to settle; and weforge-infra builds the
  Explorer and the seed's tools by recipes of its own beside those in their
  source repositories.
- **The delivery on Codex alone** is named as a gate of the factory
  release, and the documents say a fresh city runs on either subscription
  only once it has passed.
- **For the light install's brainstorm:** the account contract is what it
  installs and removes; whether Gas City's home is moved with `GC_HOME` so
  that an uninstall removes one directory; whether a trial account lingers;
  the Nix bootstrap and its removal; the public address; and the fact that a
  city's sessions read the person's own harness configuration, their hooks,
  plugins and instructions among it, since the factory works as the person.
- **For the release's change:** the first version's number, the published
  cache, and the upgrade test.
- **Record numbers.** The two records take the next free numbers on this
  branch, 0024 and 0025. City capacity's proposed record holds 0024 on its
  own branch, so whichever merges second is renumbered.

## Left to the builder

The plan's spike, in a scratch city on the city's pins, settles what this
spec states as read and not run:

- that `gc init --from` makes a working city from the template;
- how few lines an adopter's files can hold, and which defaults a fragment
  or a pack can carry;
- that each pack reaches a city with no network fetch and no lock entry,
  by path from the definition or from the binary's own bundle;
- the means by which a switch never changes the pack under a build in
  flight, and what a soft reload does to a session when the pack's path
  changes;
- that the supervisor's sessions find the account's own toolchain;
- how an MCP server declared in the pack is projected for each harness.

The builder also decides: the names of the settings file and its example,
of the link, of the supervisor's unit and of the defaults' files; the
manifest's form; the place of the programs' state directory; how the
version is kept; the patterns of the test of what the template is free of;
and the names and numbers of the records in weforge-method's series.

## Inputs

- The handover brief, in the operator's outline under the change's item,
  and the outline's branches it names: the roadmap method, the capability
  `one-command-install`, the factory release, the on-ramp's decisions, the
  distribution analogy, and the outcome of the strategy session
  `release-milestones`.
- The brainstorm's exchange of 2026-11-13 with the operator, whose decisions
  this spec states.
- weforge-commons: `README.md`, `CONTRIBUTING.md` and ADRs 0017 to 0023.
- The survey of 2026-11-13, of every member, every retired and attic
  repository, the city, pentaxis93-nix-config, vane and the other checkouts
  beside them: each one's stated role, what it holds, who consumes it and
  whether it is live.
- How Babbie's factory is built: pentaxis93-nix-config's `flake.nix`,
  `modules/gascity.nix`, `modules/beads.nix`, `modules/weforge-method.nix`,
  `modules/terminal.nix`, `modules/home.nix`, `modules/workspace.nix` and
  `hosts/babbie`; weforge-infra's `flake.nix` and `os/guest/babbie`; the
  city's `city.toml`, `pack.toml`, `packs.lock`, `AGENTS.md`, `README.md`
  and Mayor's prompt.
- weforge-method: `flake.nix`, `README.md`, `docs/delivery.md`, the orders,
  `src/bin/bridge.rs`, and the specs of clean close, city capacity and the
  GitHub adapter, with the adapter's plan.
- The city upgrade's record, in the city's repository:
  `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, its shape,
  changes 7 and 8, and its conventions.
- Gas City's source at v1.5.1: the resolution of imports and includes, the
  site binding, `gc init`, the supervisor's install and delegation, the
  hooks and the materialisation of a session's files, and the builtin packs.
- The Mayor's mail of 2026-11-13 on clean close's `weforge-pin`.
