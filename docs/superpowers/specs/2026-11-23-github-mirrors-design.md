# github-mirrors: WeForge's live repositories mirrored read-only to GitHub from Radicle, with no hand involved

Date: 2026-11-23. Status: designed in an envoy brainstorm, with the liaison
in the operator's chair answering from the operator's decisions, and revised
after an outside review. Approved by the liaison as envoy on 2026-11-23,
under the operator's standing decision of 2026-11-19 on envoy-spec approval.
The order of the city's mirror after its seeding, a fact from the Mayor, the
operator's decision on the repositories' names and the Mayor's call on when
the services repository is renamed were written in after that approval, as
was the record of who runs the setup, changed on 2026-11-26 and returned
on 2026-11-27 ([The GitHub side](#the-github-side-by-the-operators-hand)). Home: weforge-commons, because
the rule that Radicle is the only source and GitHub only mirrors it binds
every WeForge repository. Slug: `github-mirrors`. This spec is kept in
weforge-commons on the branch `github-mirrors`.

## Intent

The operator plans in a project of the Claude app, which reaches GitHub but
not Radicle. It cannot read WeForge's code or documents today. This change
gives each live WeForge repository a read-only mirror on GitHub, kept current
from Radicle with no hand involved, so that the planning project reads what
is true.

The operator's decisions of 2026-11-22, carried by the liaison's handover and
the epic's brief, with their reasons:

- **One way only.** Radicle stays the only source. Each GitHub repository
  says in its README that it is a mirror and where its source is. Nothing is
  accepted on GitHub: no issues, no pull requests, no wiki. Reason: no person
  or agent should ever work in the wrong place.
- **A narrow credential of the mirror's own**, reaching only the mirror
  repositories, not the account-wide token `gh` holds on Babbie. Reason:
  proper security practice from here on.
- **Each mirror keeps its Radicle visibility.** Reason: the Claude app reads
  private GitHub repositories, and these hold nothing secret.
- **A mirror updates whenever its repository's main branch moves**, by any
  merge or tag. The operator left the mechanism to the city, and the Mayor's
  charge left it to this design (the liaison's answer of 2026-11-23, from the
  handover: "How that is triggered is the Mayor's").
- **The list.** Mirrored: the city's repository (`rad:zBHqhkM1cFioJbwsVithywp6wLVx`),
  the services repository (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`), weforge-commons,
  weforge-method, weforge-explorer, weforge-docket, weforge-internal,
  gazette-works and gazette-craft. Not mirrored: the attics, the original
  database archive, the pages proof, tesserine-gazette, weforge-weforge-ops
  and weforge-infra. weforge-infra holds the hosts' encrypted secrets, a push
  cannot be recalled, and planning rarely needs it; the operator may add it
  later by a decision of their own.
- **No two WeForge repositories share a name**, on Radicle and on GitHub
  alike, at any point. The names are those of weforge-commons'
  [ADR 0024](../../adr/0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md),
  as the operator decided on 2026-11-23: the factory, the software WeForge
  distributes, takes `weforge`; the city's repository takes `weforge-city`;
  and the client and seed services repository, the Hub's code, takes
  `weforge-hub`. Reason, the operator's: there are three things called
  WeForge, not two. The distributable software carries the plain name, the
  city is the directory that holds its rigs and its definition, and the
  services are the Hub's. The `weforge` command, its crates and its binaries
  keep their names. The city's repository is `weforge-city`, and the
  services repository becomes `weforge-hub` with this change, ahead of the
  factory's rename (the Mayor's call of 2026-11-23, which ADR 0024's order
  carries). Each mirror is then created under its final name, and `weforge`
  stands free on both forges for the factory, whose rename is not this
  change's. The city's mirror waits for its seeding.
- **WeForge on GitHub under the operator's own account** is a public step the
  operator accepts.
- **Only WeForge's repositories.** The operator's personal repositories are
  not this city's.

## Goals

- Each listed repository has a GitHub mirror whose `main` and tags match
  Babbie's canonical `main` and tags within about two minutes of every
  change, with no hand involved.
- No secret reaches GitHub in any mirrored history.
- The mirror's credential writes to the mirror repositories and nothing else.
  It is held where only the mirror's service reads it, never in an agent's
  session, subject to the limit stated under [The credential](#the-credential).
- A mirror that falls behind or fails reaches the Mayor promptly, by a mail
  that names it, apart from Babbie's health in general.
- No two WeForge repositories share a name.

## Non-goals

- The operator's personal repositories.
- weforge-infra.
- Any path from GitHub back to Radicle.
- Narrowing the `gh` token on Babbie, which the liaison takes up with the
  operator.
- Telling the planning project that a mirror is behind. It reads GitHub
  alone, so a mirror that is behind looks current to it. The Mayor's mail is
  what tells the operator and the Mayor.

## Constraints

- Nothing on GitHub is created, changed or pushed by a design or planning
  session. The repositories are created, and their settings set, by the
  operator at their own workstation, with their own `gh` login, which never
  reaches Babbie. The first push is the deploy's.
- No secret reaches GitHub. A scan of a history runs on Babbie, and its
  findings are written without the secret's value.
- The mirror's program is Rust ([ADR 0014](../../adr/0014-weforge-writes-its-programs-in-rust.md)).
  Shell only glues tools.
- The Healthchecks account is at the Hobbyist plan's limit of twenty checks:
  a new check was refused on 2026-11-23 at 11:17Z. This change adds no check.
  A paid plan costs the operator money, and is not planned on.

## What was read on Babbie on 2026-11-23

- **The source.** Babbie's Radicle node keeps each repository's canonical
  `refs/heads/main` at the top of its storage, and canonical `refs/tags/*`
  where the identity has a canonical-refs rule for tags (only the services
  repository has one, and only it has tags). weforge-infra's `follow` builds
  from the same canonical `main`. Babbie is a delegate of all nine
  repositories, so a merge on Mani or Oreb reaches its storage within seconds.
- **Visibility** is in each identity's `refs/rad/id:embeds/radicle.json`:
  `{"type":"private"}` for weforge-internal, and absent (public) for the
  other eight. `follow` reads the same document.
- **Sizes.** The largest blob reachable from any listed `main` or tag is
  2.1 MB (an image in weforge-explorer). None is near GitHub's limits.
- **A secret scan.** gitleaks 8.30.1 scanned every commit reachable from
  each listed `main` and tag on Babbie, 4,428 of the 4,467 reachable (git's
  log leaves out merges that change nothing), with its output redacted. It found no credential. Its 168 matches, all of the
  generic-api-key rule, were Radicle node IDs and DIDs, which are public
  keys; short fakes in tests; Alchemy keys committed in 2021–22 by the
  upstream Radicle interface that weforge-explorer forks, already public in
  that upstream; and a Gas City session's `instance_token` and `session_key`
  in an old `.beads/issues.jsonl` of weforge-commons. These are a local
  lease fence and a provider session id of a session that ended on
  2026-11-02, not credentials. A scan is not proof, so the service scans
  every commit and tag before it pushes it, the first push included.
- **GitHub Actions.** weforge-explorer's `main` carries seven workflows under
  `.github/workflows`, inherited from upstream, that run on every push.
  Actions must be off on that mirror before its first push. No other listed
  repository has workflows.
- **READMEs.** Eight of the nine have a `README.md`. gazette-craft has none.
- **The rename.** The services repository has three delegates, Babbie, Mani
  and Oreb. An identity revision is accepted by a majority of its delegates,
  whatever the threshold its canonical refs use, so Babbie and one
  workstation sign the rename.
- **The namespace.** None of the nine names, `weforge-city` and
  `weforge-hub` among them, exists on the operator's GitHub account, private
  and archived repositories included, and neither does `weforge`. The near
  names are weforge-adapter-trial, which is live, and weforge-ops,
  weforge-strategy, original-weforge-database-archive and
  babbie-ops-weforge-forgejo, which are archived.
- **Storage modes.** Babbie's node writes most objects readable by all, but
  each pack it fetches from another node readable by itself alone, as
  weforge-infra's `open-storage.nix` says. 322 storage files are mode 0600,
  16 of them gazette-craft's, and gazette-craft's canonical `main` lies in
  one. Another account reads them only once they are opened. The operator's
  home (mode 0700) keeps every other account out of the storage, which a
  bind passes.
- **Sudo and the vault.** Agent sessions on Babbie run as the operator's
  user, which has passwordless sudo. That user also holds a key that is a
  recipient of weforge-infra's vault, so a session can decrypt Babbie's
  sops secrets without escalating, and a key kept in the vault would be in
  an agent's reach.
- **The city's repository is not on the seed.** Its identity is public, but
  seed.weforge.build answers 404 for its RID and 200 for the other seven
  public repositories. No copy of it is readable outside Babbie, Mani and
  Oreb today, so its GitHub mirror will be its first copy the world can
  read. The liaison answered from the operator's record on 2026-11-23 that
  it is mirrored public all the same. The operator decided on 2026-11-01
  that the city is a public repository, unlisted until the pilot's verdict
  passed, with seeding and listing as adoption's first step. The verdict
  passed on 2026-11-06, and on 2026-11-22 the operator listed the city among
  the mirrors, each keeping its Radicle visibility. The seed's 404 is an
  adoption step not yet taken, not a choice to keep the city from view.
  That step is the city's, not this change's: the Mayor has filed seeding
  and listing the city as a task of the adoption arc. It comes before the
  city's mirror, so that GitHub is never the city's first public copy, and
  this design counts on it. The city's mirror starts only once the seed holds
  the city.
- **What the Mayor already hears.** The WeForge pack's wake sweep mails the
  Mayor about any Healthchecks check that is down. The city's repository is a
  pack, with an empty `orders/`.

## Approaches

The trigger was settled first. A service that checks Babbie's canonical refs
every minute catches every move, whoever made it. A cue from the Mayor's
merge would miss an owner's merge and a tag, and would put a hand in the
loop. The liaison confirmed that the operator decided only the what.

The credential was then chosen from three:

- **(A) One SSH deploy key per mirror, with write access.** Chosen. GitHub
  limits a deploy key to one repository, so a leaked key reaches one mirror.
  It needs no token minting and nothing of the operator's account. It costs
  nine keys that do not expire, and a key for each mirror added later.
- **(B) A second GitHub App** with contents and workflows write, installed on
  the mirrors alone, minting an hour's token per run. Its one key reaches
  every mirror, and its short tokens add little against a key leaked from
  disk, since that key does not expire either. It is the fallback for
  weforge-explorer alone if a deploy key cannot push workflow files.
- **(C) A fine-grained token of the operator's.** Ruled out by the liaison
  from the record: the operator decided on a credential "of its own", and
  [ADR 0033](../../adr/0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md)
  keeps the owner's credentials out of the factory's path.

The liaison, as envoy, chose (A) on 2026-11-23: no decision of the
operator's chooses between (A) and (B), and (A) best meets the operator's
test of narrow reach.

For surfacing a failure, a Healthchecks check of the mirror's own was
designed first. It was dropped because the account is full. Folding the
mirror into `babbie-healthy` would not tell a mirror apart from Babbie's
health, so the Mayor is mailed directly instead, by an order of the city's.

## Design

### The service on Babbie

A new weforge-infra mixin, `weforge.mirrors`, sits beside `weforge.follow`.
Babbie's guest configuration lists the nine repositories, each with its RID,
its GitHub name and its expected visibility. The GitHub name is the Radicle
project name, under the operator's account:

| GitHub name | RID | Visibility |
| --- | --- | --- |
| weforge-city | `rad:zBHqhkM1cFioJbwsVithywp6wLVx` | public |
| weforge-hub | `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr` | public |
| weforge-commons | `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` | public |
| weforge-method | `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` | public |
| weforge-explorer | `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy` | public |
| weforge-docket | `rad:z4De6Hp2tRvKbzFq85uyybQucNnii` | public |
| weforge-internal | `rad:z3dAKigw9d31yebBYECBqDH7nDHEc` | private |
| gazette-works | `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` | public |
| gazette-craft | `rad:zHJVYL5q3WW7umfLXAab65pLEB5a` | public |

Each entry also carries the repository's Radicle description, which the
setup gives GitHub, and a switch, `enabled`, so that the deploy can turn the
mirrors on one at a time. A repository not enabled is neither pushed nor
reported.

The mixin declares:

- a system account `github-mirrors`, with its state in
  `/var/lib/github-mirrors`;
- a oneshot unit, `github-mirrors.service`, run as that account by a timer
  one minute after its last run ends, and thirty seconds after boot. Each
  listed repository's directory in Babbie's Radicle storage is bound
  read-only at `/run/github-mirrors/storage/<RID>`, outside the operator's
  closed home, with the `-` prefix, as `follow` binds. A directory missing
  from the storage thus fails that one repository, not the unit. Nothing
  else of the storage is bound;
- a privileged pre-step that opens the nine listed directories, and no
  others, as weforge-infra's `open-storage` opens a storage: it runs as the
  storage's owner with no new privileges, and makes fetched packs readable.
  An account without a bind still cannot pass the operator's home;
- git's `safe.directory` set for the bound storages, since they belong to
  another user, as `follow` sets it;
- a Nix assertion that weforge-infra's RID (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`)
  is not in the list;
- GitHub's SSH host keys, pinned in Nix, as the only known hosts the push
  accepts. If GitHub rotates them, every push fails and the report names it,
  until a deploy brings the new keys.

### The credential

Each mirror has its own Ed25519 SSH deploy key, with write access to that
one repository. The keys are not kept in weforge-infra's vault. A session on
Babbie can decrypt the vault, so a key kept there would be in an agent's
reach. They follow instead the model ADR 0033 gives the App key: each is
written straight into the place the service reads it from, and rests
nowhere else.

- A root oneshot, `github-mirrors-keys.service`, runs before the mirror's
  unit. For each listed repository without a key, it generates one with
  `ssh-keygen` into `/var/lib/github-mirrors-keys/<name>`, a directory
  owned by root with mode 0700, the key file mode 0400. It writes the public
  half beside it, readable by all, at `<name>.pub`. It never overwrites a
  key that exists.
- systemd's `LoadCredential` hands each key to the mirror's unit for the
  length of a run. The `github-mirrors` account holds no copy at rest.
- The directory is outside the operator's home, which Babbie's backup
  copies, so no backup holds the keys. A lost key is replaced by a new one,
  and the setup adds its public half; none is restored from a copy.
- The deploy commits each public half in weforge-infra, beside Babbie's
  configuration, where the setup reads it.
- No key is printed, and none is put in a log, a bead, mail or a command
  line.

**The limit, stated as ADR 0033 states it of the App key.** Until the
release's gate that the factory's workers hold no root lands (the operator's
decision of 2026-11-18), an agent session that escalates with sudo can read
the keys. Without escalating, no agent session can. The completion condition
that the credential "lives where only the mirror's service can read it, not
in an agent's session" is fully met once that gate lands, and the spec does
not claim it sooner.

### The program

`ops mirror run` is Rust in weforge-infra's `ops` crate, beside `follow`. It
reads its list from `/etc/github-mirrors.toml`, written by the mixin. For
each repository, independently, it:

1. refuses weforge-infra's RID, whatever the configuration says;
2. reads the visibility in the identity's `embeds/radicle.json` and refuses
   to push when it differs from the configured visibility. A Radicle
   repository made private thus stops reaching a public mirror, and the
   operator changes the GitHub repository and the configuration by hand;
3. reads the canonical `refs/heads/main` and `refs/tags/*`;
4. when they differ from what it last pushed, scans every commit and tag
   that GitHub does not yet hold with gitleaks (a tool WeForge runs and does
   not write). On the first push that is the whole history. A finding holds
   that repository: nothing of it is pushed, and the report names the
   commit, the file and the rule, never the value. The scan's configuration,
   in weforge-infra, allows Radicle node IDs, DIDs and RIDs, which are
   public keys and names by construction. It also allows the fingerprints of
   the 2026-11-23 scan's other matches, each with its reason recorded beside
   it. A hold is released only by a reviewed change to that configuration;
5. pushes over SSH with that repository's key alone: `main` forced, so the
   mirror matches Radicle even after a rewrite, and the tags forced and
   pruned (`+refs/tags/*`), so a moved or deleted tag reaches GitHub too.
   Nothing else is pushed;
6. once an hour, lists GitHub's heads and tags and compares them with
   Babbie's. It pushes again to repair a difference in `main` or the tags,
   and reports any other branch or tag on GitHub as an error, since only the
   mirror writes there. For a private mirror it also checks that an
   anonymous `ls-remote` over HTTPS is refused. A deploy key cannot read a
   repository's settings, and a private mirror made public on GitHub by
   mistake would otherwise go unseen.

A failure of one repository does not stop the others. The program ends 0
when it ran, whatever any repository's outcome. It ends non-zero only when it
cannot run at all, so that a GitHub outage does not touch Babbie's health.

At every run it writes `/var/lib/github-mirrors/status.json`, readable by
every account. For each repository it records the commit last pushed and
when, since when it has been behind Babbie's canonical refs, and its last
error. The file holds the run's own time too, and no key.

`ops mirror scan <name>` runs the same scan, with the same configuration,
over a listed repository's whole history and tags, and reports what it
finds without its value. It pushes nothing and needs no key. The deploy runs
it before it enables each mirror, and the adoption arc's task that seeds the
city runs it before the seed takes the city, so one scan serves both.

### How a failure is seen

`github-mirrors report`, a second command of the same program, is installed
on Babbie's system path. It reads the status file. It prints nothing and ends
0 when every mirror is current. Otherwise it ends 1 and prints which mirror,
since when and why. Two states count as behind:

- a repository behind Babbie or failing for more than fifteen minutes;
- a status file not written for fifteen minutes, which means the timer
  stopped or the service died.

An order of the city's own, `github-mirrors`, in the city's repository's
`orders/`, runs the report every five minutes. It is the city's first order
of its own. It does nothing until its switch, `WEFORGE_GITHUB_MIRRORS = "on"`
in an override in `city.toml`, is set, as the WeForge pack's `benchmark`
order is switched. The deploy sets the switch once the first mirror is
pushed, so the order does not mail about a service that does not exist yet.

When the report ends 1, the order mails the Mayor
`github-mirrors: a mirror is behind`, with the report as the body, by
`gc mail send --notify`, which wakes the Mayor. Its `--dedup` key names the
set of mirrors behind, so the Mayor gets one mail for each new set while the
last is live, and none every five minutes. The mail says to rerun the
report for the present state, since its body is a snapshot.

What covers what:

- A mirror behind or refused reaches the Mayor within about twenty minutes,
  by a mail that names it. The service stopping reaches the Mayor the same
  way.
- Babbie down stops the city too, and `babbie-healthy` and `city-healthy`
  already cover that.
- Babbie's health conditions gain one condition: the timer is active. A
  deploy that disables the timer thus shows there as well.

### The GitHub side, by the operator's hand

`ops mirror setup <name>…` is a second command in weforge-infra. The
operator runs it at their own terminal on one of their workstations, Mani or
Oreb, from a weforge-infra checkout at the merged commit
(`bin/ops mirror setup …`), with their own `gh` login. Creating the mirrors is a one-off act
of the owner on their own account, so it stays with the owner's hand. No
session logs into the operator's workstations: Babbie's key is kept off
them, so that the strongest reach into the operator's devices is not on the
most reachable machine. The login never reaches Babbie either, since ADR
0033 takes it off the account Babbie's workers run as, and the factory's own
GitHub work goes through its App. Nothing else on the change's path uses
the login. The setup reads each repository's name, visibility, description
and public key from that checkout's configuration of Babbie. For each
repository named, it:

- refuses if the name already exists on the account, and reuses none;
- creates the repository with its Radicle visibility, and a description of
  `<the Radicle description> (read-only mirror of rad:<RID>)`. A public
  repository gets its Explorer page,
  `https://weforge.build/nodes/seed.weforge.build/rad:<RID>`, as its
  homepage;
- turns off issues, pull requests (`has_pull_requests`, a setting GitHub
  added on 2026-02-13), wiki, projects and discussions, and turns Actions
  off;
- adds the repository's deploy key with write access.

`ops mirror setup --check` changes nothing. It reports each listed repository
whose settings differ from these, or whose deploy key is not the committed
one, so that the deploy can prove the settings, and the operator can rerun
it at any time. If GitHub refuses to turn pull requests off, the setup stops
and the deploy brings it back to the liaison rather than leave them open:
"nothing accepted on GitHub" is the operator's decision. The setup never
prints a key.

Two procedures follow from it, and the ADR records them:

- **A mirror added later**, by the operator's decision: an entry in
  Babbie's list, a deploy, which makes its key, the public half committed,
  then `ops mirror setup <name>` for that one name, then the entry enabled.
- **A key replaced**: its file removed on Babbie, the keys unit run again,
  the new public half committed, then `ops mirror setup --replace-key
  <name>`, which swaps that repository's deploy key and touches nothing
  else.

One residual remains: GitHub cannot turn off comments on commits in a public
repository. The README's notice covers it; nothing reads those comments.

The record of who runs the setup, in order:

- 2026-11-23, as this design was approved: the operator, at their own
  terminal on one of their workstations, with their own `gh` login.
- 2026-11-26, about 17:35Z: a session on Babbie, on Oreb over SSH, with the
  operator's `gh` login there, so that the login never reaches Babbie. This
  followed the operator's decision of that day, about 16:45Z, that sessions
  on Babbie log into the operator's own computers, given for low friction
  (the change `low-friction`). When that decision was put to the operator,
  their decision of 2026-11-18, about 16:29Z, that Babbie's key comes off
  their devices for security (factory-machine's decision 4), was not named
  to them. Superseded the next day; it no longer holds.
- 2026-11-27, recorded about 04:24Z: after the Gazette's report of that
  day, the operator restored their decision of 18 November, and the setup
  returned to the operator's hand, as above (the change `key-off`).

### The README

GitHub shows `main`'s README, and `main` must match Radicle. The notice
therefore lives in each repository's README on Radicle, where it is true as
well. Each README gains a section:

> ## Source
>
> This repository's source is on Radicle, at `rad:<RID>`; read it at
> <the Explorer page>. GitHub holds a read-only mirror of its main branch and
> tags at <https://github.com/pentaxis93/<name>>. GitHub is not the forge
> this repository is developed with: it takes no issues or pull requests.
> Propose a change, or report a problem, with a patch or an issue on Radicle.

weforge-internal's section leaves out the clause naming the Explorer page,
since the repository has no public page. The city's section names its
Explorer page, which is live once the seed holds the city, and that comes
before its mirror starts. The model is the Heartwood mirror's
"Please note that GitHub is not the forge that Radicle is being developed
with." gazette-craft gets a README, with its Radicle description and the
section.

### The records

In weforge-commons, the home:

- a new ADR, *Radicle is WeForge's only source, and GitHub holds read-only
  mirrors of its live repositories*. It records the operator's decisions
  above, with their reasons, and the list with what is left out and why. The
  ADR holds the list, since weforge-infra, which carries it out, is private
  and the planning project cannot read it. A repository is added by the
  operator's decision, which amends the ADR and Babbie's list together. The
  ADR records the two procedures above and the recall procedure: a push
  cannot be recalled, since forks, caches and objects reachable by their
  hash outlive a forced `main`. So what reached GitHub by mistake is met by
  deleting the repository, replacing any secret it held, and asking GitHub's
  support to purge cached views;
- its row in the README's ADR index;
- weforge-commons' own README section;
- the members table's row for the services repository, which names it
  `weforge-hub`, and the attics table's row that names it as a successor;
- ADR 0024's order, which renames the Hub's code with this change, ahead of
  the factory's rename; its status stays as it is.

### The rename

The city's repository's Radicle project name is `weforge-city`, by an
identity revision of its two delegates. The services repository's becomes
`weforge-hub`, by an identity revision Babbie proposes and a workstation
accepts, with its description and default branch unchanged. Where its own
README and its install script call it the weforge repository, they name it
`weforge-hub`. Its records, its `weforge` command, its crates and its
binaries keep their names, and every other repository names it by its RID.
Each rename lands before its GitHub mirror is created, so each GitHub name
is final from the start, and no WeForge repository carries `weforge` until
the factory takes it.

## Testing

- Unit tests of the program's decisions. Unchanged refs push nothing. A
  moved `main` or tag pushes. A visibility mismatch and weforge-infra's RID
  are refused. A deleted tag is pruned and a moved tag forced. An extra
  branch on the remote is reported. A repository not enabled is left alone.
  A planted fake credential in a new commit holds that repository and
  pushes none of it, while an allowed DID pushes. One repository's failure,
  or a missing storage directory, leaves the others pushed and the run
  ending 0. The report's two states of behind, and its silence when all are
  current.
- An integration test with local bare repositories standing for Radicle's
  storage and for GitHub (file remotes). It runs through the compute client,
  as weforge-infra's checks run.
- A Nix check in `os/checks.nix` that Babbie's unit runs as
  `github-mirrors`, binds exactly the listed storages and never
  weforge-infra's, opens only those, and takes each key by `LoadCredential`
  from the root-only key directory, which no sops secret and no backup
  path names. It also checks that the timer is among Babbie's health
  conditions.
- `ops mirror setup` and its `--check` against a fake `gh` in tests. Against
  GitHub only in the deploy.

## Parts, in order

One home, weforge-commons, with parts in other repositories by
[ADR 0003](../../adr/0003-one-home-repository-per-change.md):

1. **weforge-commons:** the ADR, its index row, and this repository's README
   section.
2. **weforge-infra:** `ops mirror run`, `report`, `scan` and `setup`; the
   `weforge.mirrors` mixin with the keys unit and the opening pre-step;
   Babbie's list, every entry not enabled; the scan's configuration with its
   allowed fingerprints; the Nix check; the timer among Babbie's health
   conditions. Nearly all the work is here.
3. **The city's repository:** its README section, and the
   `github-mirrors` order, switched off.
4. **The services repository:** the rename to `weforge-hub`, and its
   README section.
5. **The README section** in weforge-method, weforge-explorer,
   weforge-docket, weforge-internal and gazette-works, one part each, and
   gazette-craft's new README.

Parts 1, 3, 4 and 5 merge before the deploy's first push, so that no mirror
ever shows a README without its notice. Part 2 merges before the deploy.

## The deploy

The deploy is its own work, `github-mirrors`' deploy phase (by
[ADR 0030](../../adr/0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md)),
in this order:

1. Deploy Babbie with the service, every entry not enabled. The keys unit
   makes the nine keys; commit their public halves.
2. The Mayor sends the setup to the liaison, who puts it to the operator;
   the operator runs `ops mirror setup` for the eight names other than the
   city's, then `ops mirror setup --check`, which must report each of them
   as set.
3. Run `ops mirror scan` for each of the eight. A finding is judged without
   its value, and stops that repository until it is allowed by a reviewed
   change to the scan's configuration, or found to be a credential and taken
   to the liaison.
4. Enable one small public repository, weforge-docket, and deploy. Its first
   run scans its whole history and pushes. Prove it before going on: its
   `main` equals Babbie's, its README shows the notice, and its settings
   still check.
5. Enable the other seven, and deploy. A hold on any of them stops the
   deploy for that repository, judged as in step 3.
6. Switch the city's order on.
7. Prove the rest:
   - each mirror's `main` and tags equal Babbie's canonical refs;
   - weforge-explorer's push carried its workflow files. If GitHub refuses
     that push to a deploy key, the deploy stops, and the choice goes to the
     liaison: (B) for that one repository, or a change to weforge-explorer;
   - each key's reach, by means that cannot write: weforge-docket's key
     fails `ls-remote` of weforge-internal, and is refused a `push
     --dry-run` to weforge-commons;
   - an anonymous `ls-remote` of weforge-internal is refused;
   - a merge to a listed `main` reaches GitHub within two minutes;
   - stopping the timer brings the Mayor the order's mail within twenty
     minutes, and starting it again leaves the next report silent.
8. When the adoption arc's task reports that the seed holds the city: the
   Mayor sends the setup for `weforge-city` to the liaison, and the operator
   runs it as in step 2; then enable it, deploy, and prove its `main` equals
   Babbie's. The deploy waits for that task, and the change completes only
   after it.

## Completion

The change is complete when the deploy's proofs hold, and:

- each listed repository has a GitHub mirror whose `main` and tags match
  Radicle's within two minutes of every push, with no hand involved;
- every commit and tag pushed was scanned first, and none held a
  credential;
- each key writes to its one mirror alone, and lives only in Babbie's
  root-only key directory and in the unit's credentials. No agent session
  reaches it without escalating. A session that escalates with sudo can
  still read it until the workers' no-root gate lands;
- a mirror that falls behind or fails, or a stopped service, reaches the
  Mayor by the order's mail;
- the city's repository is named `weforge-city` and the services
  repository `weforge-hub`, on Radicle and on GitHub, and no two WeForge
  repositories share a name.

## Findings filed apart

- The operator's user on Babbie, which every agent session runs as, holds a
  recipient key of weforge-infra's vault. Any agent session can therefore
  decrypt every one of Babbie's sops secrets without escalating. The gap is
  wider than this change, which keeps its keys out of the vault, and it
  bears on the workers' no-root gate.
- weforge-commons' members table lists neither the city's repository nor
  gazette-craft, and names weforge-docket `docket`.
- Babbie's Radicle storage, private repositories included, is mostly
  readable by all inside the operator's closed home: everything but the
  packs fetched from other nodes. The home's mode is all that keeps other
  accounts out, and any unit given a bind of the whole storage reads nearly
  every repository, weforge-infra's among them.

## Left to the builder

- How the program reads refs and pushes: git as a subprocess, as `follow`
  does, or a library.
- The exact layout of `status.json` and of the report's lines.
- How the hourly comparison is timed within the one-minute runs.
- The order's exact TOML, within what this spec says it does.
