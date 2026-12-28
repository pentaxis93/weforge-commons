# 36. Radicle is WeForge's only source, and GitHub holds read-only mirrors of its live repositories

Date: 2026-11-23

## Status

Accepted

Its procedures were changed on 2026-11-26 by the change `low-friction`,
under the operator's decision of that day, about 16:45Z, that sessions on
Babbie log into the operator's own computers, given for low friction, and
their word of about 17:35Z for this change: the procedures gave their
`bin/` and `gh` commands to a session on Babbie, run on Oreb over SSH with
the operator's own `gh` login there. When the decision of 16:45Z was put
to the operator, their decision of 2026-11-18, about 16:29Z, that Babbie's
key comes off their devices for security (factory-machine's decision 4),
was not named to them. On
2026-11-27, after the Gazette's report of that day, the operator restored
the decision of 18 November, and the change `key-off` returned the
procedures to the operator's hand. The change of 26 November is superseded
and no longer holds.

Amended 2026-11-29 by [ADR 0039](0039-the-city-is-its-operator-s-and-is-named-for-them.md):
the city's repository and its mirror on GitHub take the name
`pentaxis93-city`.

Amended 2026-12-01 by the change `sigil-craft-rig`, under the operator's
decision of 2026-12-01, about 19:42Z, that sigil-craft's home becomes a
private Radicle repository with its private GitHub repository as a one-way
mirror, as weforge-internal's is. Their reason: secure private storage the
city can work with, and the GitHub copy the hosted Gemini app reads keeps
working. At the time, sigil-craft held the craft of the Escape Wheel and
was a rig in the city. Its row in the table below is the operator's word
of the same day, about 20:01Z. Like weforge-internal's, the row lists the
repository without describing its contents.

Amended 2026-12-12 by the change `craft-public`. On 2026-12-09 at 18:33Z,
the operator decided to take sigil-craft off the GitHub mirror list once
the craft moved to escapewheel.org. The craft now lives there, and
sigil-craft stays on Radicle as a private archive. Readers of its GitHub
mirror could mistake the archived rules for current ones. Babbie stops
updating that mirror when its list follows this record.

Amended 2026-12-15 by the change `escapewheel-mirror`, under the operator's
decision of 2026-12-15, about 16:27Z, that escapewheel.org is mirrored to
GitHub like the repositories on this record's list. Their reasons: apps that
read GitHub alone can then read the Escape Wheel's site, entries and craft
from their source, and nothing of the Escape Wheel has reached GitHub since
sigil-craft left the list on 2026-12-12; and escapewheel.org is public, so a
mirror makes it easier to discover. Its row keeps its Radicle visibility,
public.

Amended 2026-12-18 by the change `public-mirrors`, under the operator's
decision of 2026-12-18, about 09:23Z, that every active public repository is
mirrored to GitHub, read-only, under this record. The decision is a
criterion, active and public, and the city applies it: it amends this record
and Babbie's list together and gives the operator an account of what it
added and of any active public repository it left off, with the reason, so
the operator need not name each repository. Their reasons: the city
keeps Radicle as its only source while its public work gains GitHub's
visibility; and a designer with access to the repositories then reads any
public repository from its mirror. The city read as WeForge's public
repositories the thirteen its seed served on 2026-12-18, each of whose `main`
had moved that month, so all thirteen were active. Nine were already listed;
`pentaxis93-nix-config`, `pentaxis93.dev` and `prayer-wheel` were added, each
public as on Radicle, each with its README's `## Source` section. The paper's
record, `gazette`, was left off for now: its README is written by
gazette-works under Gazette's own key, so its notice needs a change there
first. The public repositories on Babbie's node that the seed did not serve
were left off, since a public mirror's source must be on the seed before its
setup: `pentaxis93-dotfiles`, which was active, and others whose `main` had
not moved since the summer, attics, proofs and other people's projects. No
private repository was added.

Amended 2026-12-19 by the change `weforge-links`, under the operator's
decision of 2026-12-19, recorded about 10:19Z, that every link to a
repository the city shares, in docs, mail, the Gazette, the site, or to a
person, points to WeForge: the repository's Explorer page,
`https://weforge.build/nodes/seed.weforge.build/<RID>`, or the seed's
anonymous clone address, `https://seed.weforge.build/<RID without rad:>.git`.
No shared link to a repository WeForge serves points to its GitHub mirror.
The mirrors stay, as signposts for people who come to GitHub without a link,
each leading back to its source through its README's `## Source` section. The
decision reaches links already published as well as new ones; dated plans,
specs, and evidence are records of their day and keep the links they were
written with. Their reason: WeForge is the forge the city supports, and a
shared link lands its reader there; the mirror serves people who have no
link, so it does not compete with WeForge. A mirror's README therefore still
says that the repository is mirrored on GitHub, as the decision "One way
only" below requires, but without linking the mirror, and gives the Explorer
page and the clone address, as the Consequences below say. "No path leads
from GitHub back to Radicle" in that decision means that no work comes back
from GitHub: nothing there is accepted or carried over. The README's link to
the source is a reader's way to WeForge, not such a path.

Amended 2026-12-21 by the change `liaison-record`, under the operator's
decision of 2026-12-21, about 16:21Z, that the city liaison's notebook gets
a private Radicle home and a private, read-only GitHub mirror, as
weforge-internal has. The notebook is a git repository of linked notes that
the liaison keeps of the work and reads at every start, and it had no remote.
The home gives it a copy beyond Babbie, and the mirror lets a reader with
access to the private GitHub repository read the state of WeForge's work from
the notebook itself; a separate repository for that reader would duplicate it
and drift. Two costs are accepted: the notebook's whole content sits in a
private repository on GitHub, and a note removed by rewriting the notebook's
history stays in the copies already pushed until those are purged. This
record says what kind of repository the notebook is and publishes nothing of
its notes. The notebook keeps no README, so its mirror carries no `## Source`
section.

Amended 2026-12-22, under the operator's decision of that day, about 13:17Z:
weforge-internal keeps its private, read-only mirror, which is in use, and
that GitHub, an outside company, holds the copy is accepted. The decision
covers this repository and this copy alone.

Amended 2026-12-23, to record how the mirror has treated a branch since its
fix of 2026-12-22. A branch on GitHub other than `main`, which the mirror did
not make, no longer fails that repository's mirror. The mirror neither
pushes, deletes, nor scans it, and keeps `main` and the tags current beside
it. Its report names such branches, up to ten for a repository and the rest
as a count, though that line alone is mailed to nobody. Refusing the branch
had stopped `main` and the tags from reaching GitHub for as long as it stood,
and kept nothing in the branch from anyone. A tag that Radicle does not hold
is still removed, and any other ref there, apart from `HEAD` and GitHub's own
`refs/pull/*`, still fails that mirror. The mirror still brings nothing back
from GitHub.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release of the factory is planned for others to install, so the no-root
gate is no release's gate. The rule is this city's own, and what this record
says of the keys until it holds stands.

## Context

The operator plans in a project of the Claude app. The project reads GitHub
and does not read Radicle, so it cannot read WeForge's code or documents,
which live on Radicle. Planning is then done without what is true.

Each live WeForge repository is therefore given a read-only mirror on GitHub,
kept current from Radicle with no hand involved. The decisions below are the
operator's of 2026-11-22, as [ADR 0035](0035-a-website-s-repository-is-named-by-its-domain.md)'s
were, and the mechanism first built to carry them out is the design of the
`github-mirrors` change
(`docs/superpowers/specs/2026-11-23-github-mirrors-design.md` at `c46b0f7`).

## Decision

Radicle stays WeForge's only source. GitHub holds a mirror of each live
repository's `main` branch and tags, and nothing is accepted there.

The operator's decisions, with their reasons:

- **One way only.** Each GitHub repository says in its README that it is a
  mirror and where its source is. Nothing is accepted on GitHub: no issues,
  no pull requests, no wiki. No path leads from GitHub back to Radicle.
  Reason: no person or agent should ever work in the wrong place.
- **A narrow credential of the mirror's own**, reaching only the mirror
  repositories, and not the account-wide token that `gh` holds on Babbie.
  Reason: proper security practice from here on.
- **Each mirror keeps its Radicle visibility.** Reason: the Claude app reads
  private GitHub repositories, and these hold nothing secret. Where the two
  differ the mirror stops until GitHub's setting, Babbie's list and the table
  below are brought to agree by hand.
- **A mirror updates whenever its repository's `main` moves**, by any merge
  or tag. The operator left the mechanism to the city.
- **No two WeForge repositories share a name**, on Radicle and on GitHub
  alike, at any point. The names are those of
  [ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md):
  the factory, the software WeForge distributes, takes `weforge`; the city's
  repository takes `weforge-city`; and the services repository, the Hub's
  code, takes `weforge-hub`. Reason, the operator's: there are three things
  called WeForge, not two. Each mirror is created under its final name, and
  `weforge` stays free on both forges for the factory, whose rename is not
  this record's.
- **WeForge on GitHub is under the operator's own account**, a public step
  the operator accepts. The list holds WeForge's live repositories and any
  other of the operator's projects they add to it by a decision of their
  own; the rest of their repositories are not mirrored.

The fourteen repositories mirrored, each under the name its Radicle project
bears, with the visibility it has on Radicle:

| GitHub name | RID | Visibility |
| --- | --- | --- |
| weforge-city | `rad:zBHqhkM1cFioJbwsVithywp6wLVx` | public |
| weforge-hub | `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr` | public |
| weforge-commons | `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` | public |
| weforge-method | `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` | public |
| weforge-explorer | `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy` | public |
| weforge-docket | `rad:z4De6Hp2tRvKbzFq85uyybQucNnii` | public |
| weforge-internal | `rad:z3dAKigw9d31yebBYECBqDH7nDHEc` | private |
| weforge-liaison | `rad:zuvZcHNYEQ9Zm2wyoqTtVaeTigQB` | private |
| gazette-works | `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` | public |
| gazette-craft | `rad:zHJVYL5q3WW7umfLXAab65pLEB5a` | public |
| escapewheel.org | `rad:z3qzBQqJpzAQnQ1NRfUXxUT7eXNb6` | public |
| pentaxis93-nix-config | `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s` | public |
| pentaxis93.dev | `rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K` | public |
| prayer-wheel | `rad:z3V6mdzcLjXgLXF8PJ9e7HXZFkLJw` | public |

The city's mirror waits for the city's repository to be seeded.

Six are left out, by the operator's list: the attics, the original database
archive, the pages proof, tesserine-gazette, weforge-weforge-ops and
weforge-infra. The list mirrors the live repositories, and these are not on
it. weforge-infra is left out for a reason of its own: it holds the hosts'
encrypted secrets, a push cannot be recalled, and planning rarely needs it.
The operator may add it later by a decision of their own.

A repository is added to the list, or taken off it, only by the operator's
decision, which amends this record and Babbie's list together. Their
decision of 2026-12-18 is such a decision for every repository that is active
and public: the city applies it, as that day's amendment says. The list is
kept here because weforge-infra, which carries it out, is private and the
planning project cannot read it.

## Consequences

**The rule is one-way.** Radicle is where a change is proposed, reviewed and
merged. Each mirror's README carries a `## Source` section that gives the
repository's RID and, where the seed serves the repository, its Explorer page
and the seed's anonymous clone address. The section says, without linking the
mirror, that the repository's copy on GitHub is a read-only mirror, and that
GitHub is not the forge the repository is developed with. This repository's
README carries it from this record on. GitHub cannot turn off comments on
commits in a public repository, so the notice also covers that: nothing reads
them.

**A credential per mirror, held on Babbie apart from the workers.** Each
mirror has its own deploy key, with write access to that one repository and
no other. A key is made on Babbie, written straight into the place the
mirror's service reads it from, and kept nowhere else: not in
weforge-infra's vault, in which a session on Babbie could decrypt it, and not
in a backup. A lost key is replaced and none is restored. No key is printed
or put in a log, a bead, mail or a command line. The credential has two
limits, stated plainly:

- Until the release's gate that the factory's workers hold no root, the
  no-root gate, lands, an agent session that escalates with sudo can read the
  keys. Without escalating, none can. The credential is out of every agent
  session's reach only once that gate lands, and this record does not claim
  it sooner.
- Babbie's local snapshots hold the keys for their retention, since a
  snapshot copies the directory the keys rest in. A key that a snapshot
  holds is not recalled by replacing the key, and stays readable until that
  snapshot expires.

**Every push is scanned first.** Before the mirror pushes any commit or tag
that GitHub does not yet hold, it scans them for secrets. On the first push
that is the whole history. A finding holds that repository: nothing of it is
pushed, and the report names the commit, the file and the rule, never the
value. A scan hold clears when a rescan finds no secrets in the history
that would be pushed. A reviewed change to the scan's configuration or a
change to the source repository's refs triggers that rescan.

**A mirror that falls behind reaches the Mayor.** A mirror that is behind or
failing for more than fifteen minutes, or a service that has stopped, is
mailed to the Mayor by name, so that a mirror that looks current to the
planning project, which reads GitHub alone, is known to be behind to the
operator and the Mayor.

**The procedures** give each step as a command, or, where a step has no
command, as a step by hand, marked so. `<name>` is the repository's name. A
command that begins with `bin/` or `gh` is the operator's, run by their own
hand at one of their workstations, Mani or Oreb, with their own `gh` login,
which never reaches Babbie; a `bin/` command runs in weforge-infra's
checkout there. No session logs into those workstations. One that begins
with `sudo` runs on Babbie.

- **A mirror added.** There is no switch to turn a mirror on: the
  operator's setup is what enables it. The deploy puts every listed
  repository in Babbie's configuration, a repository never pushed is
  awaiting setup and is tried every ten minutes, and it is pushed at the
  first run its key is allowed.
  1. By hand: add its entry to the list in `weforge.githubMirrors` and
     merge the change in weforge-infra by that repository's rule.
  2. By hand: deploy `metal-1`, as weforge-infra's operations document
     says. The deploy runs the keys unit, which makes the key.
  3. By hand: copy `/var/lib/github-mirrors-public/<name>.pub` into
     weforge-infra as `os/guest/babbie/github-mirrors/<name>.pub` and merge
     it. Babbie reads none of it, so no deploy follows.
  4. In a checkout at that merge:
     `bin/nix build .#github-mirrors-list`, then
     `bin/ops mirror setup --list result <name>`, which creates the
     repository, turns off its issues, pull requests and Actions, and adds
     the key.
  5. `bin/ops mirror setup --check --list result <name>`, which changes
     nothing and ends 1 when a setting or the deploy key differs.
- **A key replaced.**
  1. `sudo touch /var/lib/github-mirrors/hold/<name>`, then
     `sudo systemctl stop github-mirrors.service`, so that no run uses the old
     key; then
     `sudo rm /var/lib/github-mirrors-keys/<name> /var/lib/github-mirrors-keys/<name>.pub /var/lib/github-mirrors-public/<name>.pub`
  2. `sudo systemctl restart github-mirrors-keys.service`, which makes the
     key again and never overwrites one.
  3. By hand: copy the new
     `/var/lib/github-mirrors-public/<name>.pub` into weforge-infra as
     `os/guest/babbie/github-mirrors/<name>.pub` and merge it.
  4. In a checkout at that merge: `bin/nix build .#github-mirrors-list`,
     then `bin/ops mirror setup --replace-key --list result <name>`, which
     swaps that repository's deploy key and touches nothing else.
  5. Once `bin/ops mirror setup --check --list result <name>` ends 0:
     `sudo rm /var/lib/github-mirrors/hold/<name>`. After the next run,
     `github-mirrors report` shows the mirror live.
- **A mirror stopped.** `sudo touch /var/lib/github-mirrors/hold/<name>`. A
  mirror with a hold file is not pushed and is reported as held.
  `sudo rm /var/lib/github-mirrors/hold/<name>` releases it.
- **A recall.** A push cannot be recalled, since forks, caches and objects
  reachable by their hash outlive a forced `main`. What reached GitHub by
  mistake is met in this order:
  1. `sudo touch /var/lib/github-mirrors/hold/<name>`, so that nothing more
     is pushed.
  2. `gh repo delete pentaxis93/<name> --yes`, deleting the repository.
  3. By hand: replace any secret the repository held, in the place that
     holds it.
  4. By hand: ask GitHub's support, through its contact form, to purge the
     cached views of the repository.

  A forced `main` recalls nothing.

Services written for the mirror are Rust, as
[ADR 0014](0014-weforge-writes-its-programs-in-rust.md) requires, and the
change that builds them is a part in each repository the change touches, as
[ADR 0003](0003-one-home-repository-per-change.md) sets out.
