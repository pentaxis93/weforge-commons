# 9. A repository turns a WeForge service on in its `.weforge` directory

Date: 2026-10-30

## Status

Accepted

Amended by [0010](0010-a-service-file-carries-an-enabled-switch.md), dated
2026-10-30: a service file carries an explicit `enabled` switch.

Amended 2026-11-03 by [ADR 0014](0014-weforge-writes-its-programs-in-rust.md):
WeForge Method is no longer a `.weforge/` service, so `method.toml` is
withdrawn from the service files.

Amended 2026-11-11 by
[ADR 0021](0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md):
`config.toml` has a table for the factory, `[forge]`, whose `name` is the
project's forge, and one for the Hub, `[hub]`, whose `seed` is the seed it has
joined; `[forge] seed` is the old spelling of `[hub] seed`, and the factory
reads the file from the working tree it is handed.

## Context

WeForge Method keeps a project's methodology selection in
`.weforge/method.toml`. WeForge Pages needed a way for a repository to ask for
a site at a WeForge address, where no DNS record of the publisher's exists to
authorize it, and Docket's design had reserved the same directory for its
per-repository settings. Each service was about to define the directory for
itself.

Every forge keeps committed configuration in a directory named for the owner
with one file per concern (`.github/`, `.gitlab/`, `.forgejo/`, Radicle's
`.radicle/native.yaml`); the shared-manifest convention (`pyproject.toml`'s
`tool.*`, Cargo's `package.metadata`, Backstage's `catalog-info.yaml`) belongs
to a single reader with namespace rules. WeForge's readers are independent
services in different repositories. Hosting services pair a committed file with
an account-side link, and read files a pull request can change from the default
or base branch only.

Three passages shaped the decision:

- Neal Ford, Mark Richards, Pramod Sadalage and Zhamak Dehghani, *Software
  Architecture: The Hard Parts*, `softwarearchitecture_thehardparts.epub`,
  sha256 `d6c2b426…`, `OEBPS/ch13.html#ch13-contracts` "Contracts" through
  "Stamp Coupling". A structure that changes often and is used by several
  distinct parts creates problems; contracts stay at a "need to know" level,
  and one structure each party touches a corner of is often an accidental
  anti-pattern. This decides one file per service over one shared manifest.
- Max Körbächer, Andreas Grabner and Hilliary Lipsig, *Platform Engineering for
  Architects*, 978-1-83620-359-9, `platformengineeringforarchitects.epub`,
  sha256 `20cba576…`, `OEBPS/Text/B31164_05.xhtml#_idParaDest-140` "Providing
  templates as Golden Paths for easier starts!" through "Software catalog".
  Templates reach developers through a command that initializes repositories,
  and catalogs work by parsing metadata files in those repositories. This
  decides that `weforge init` writes the directory and that services read it
  from the repository.
- Ajay Chankramath, Nic Cheneweth, Bryan Oliver and Sean Alvarez, *Effective
  Platform Engineering*, 9781633436497, `Effective_Platform_Engineering.epub`,
  sha256 `103ef52f…`, `OEBPS/Text/chapter-6.html`, the paragraph on keeping
  local pipelines "as dumb as possible". The repository's file says when; the
  platform holds how. This decides that a service's file carries its switch and
  its settings, and the service keeps how it acts.

Three shapes were considered: one file per service, with presence as the
switch; one shared manifest with a table per service; and one file per service
beside a repository-wide `config.toml` that holds only what the repository says
about itself to WeForge, as Git keeps sectioned configuration beside
per-feature files. The operator chose the third, for the forge declaration the
repository-wide file gives a home.

## Decision

A WeForge repository connects to WeForge through `.weforge/` at its root, on
its default branch. `config.toml` declares the repository's forge:

```toml
[forge]
seed = "seed.weforge.build"
```

Each service has one file named for it, `pages.toml`, `docket.toml`, whose
schema the service owns and documents. A service is on for a repository when
`config.toml` names the service's seed and the service's file is present, and
off otherwise; these two files are the switch. Services read these files from
the canonical default head, the delegates' statement under the identity's
threshold, so a change to them proposed in a patch or on a delegate's own branch
takes effect once it is merged. Each service reads its own file and passes over
the others. `weforge init` writes `config.toml` when it registers a repository.
A later repository-wide fact is a table in `config.toml` added by a change that
cites this record. The format is TOML.

## Consequences

The repository's delegates hold the switch for every service. A service that
merges patches leaves a change to `.weforge/` for the delegates to merge
themselves. Registration remains the act that makes a repository WeForge's; the
file is the repository's consent, and a service acts when both hold.

WeForge Pages is the first service under the rule, and `pages.toml` is its
file. The rule binds everyone who publishes from a WeForge repository, so these
public documents state it, and updating them is part of the change that accepts
this record:

- weforge (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`): its `README.md` and the
  registration contract say that `weforge init` writes `config.toml` when it
  registers a repository and reads it on a rerun;
- weforge-explorer (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`): the `/pages` guide on
  weforge.build gives `config.toml` and `pages.toml` and says that the two files
  turn a site on, and `agents.md` states the same capability for agents.

Docket's per-repository settings become `docket.toml` under this rule. Services
that were running before this record, following-main and the compute pool, adopt
it through their own changes.
