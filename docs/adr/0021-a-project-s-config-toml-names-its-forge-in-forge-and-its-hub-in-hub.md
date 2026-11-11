# 21. A project's `config.toml` names its forge in `[forge]` and its Hub in `[hub]`

Date: 2026-11-11

## Status

Accepted

Amends
[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
and
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md).

## Context

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
has the factory deliver a project's work to the forge the project names,
GitHub or Radicle, and says that a rig's configuration names it. It left open
where that name is written.

The operator approved the answer on 2026-11-11, in the spec of the change
`github-adapter`, after an outside review and one round of changes. The spec
is weforge-method's (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`)
`docs/superpowers/specs/2026-11-11-github-adapter-design.md`. It is recorded
here because the file it shapes is read by the pack, by the Hub's services
and by `weforge init`, and is written in every project.

[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
defines `.weforge/config.toml` as what a repository says about itself to
WeForge, and gives it one table, `[forge]`, whose `seed` names the Hub seed
the repository has joined. When it was written, every WeForge repository was
a Radicle repository and its forge was the seed. A project now relates to two
things: the factory, which delivers its work to GitHub or Radicle, and the
Hub, which it may join.

Three homes for the forge's name were weighed. Gas City's `city.toml` refuses
a key it does not know, so a rig's entry cannot carry a `forge` line, which
is why ADR 0020's sentence cannot stand as written.

- *The rig's formula variables in `city.toml`*: visible and versioned with
  the city, but the forge program would have to read Gas City's files to map
  a path to a rig, and a repository that is not a rig, which hands work in
  today, has no entry. Declined.
- *The repository's git configuration*: every caller gets the answer from the
  path alone, but a git setting is private to one checkout, and which forge a
  project lives on is the project's fact, the same in every copy. Declined.
- *The project's committed file, `.weforge/config.toml`*: chosen. ADR 0009
  already makes it the repository's word about itself. The factory reads it
  from the checkout it is handed, so it needs no fetch to learn the forge, and
  a file not yet committed is read the same way.

## Decision

`.weforge/config.toml` has one table for each thing a project relates to:

```toml
[forge]
name = "github"                # or "radicle": where this project's work is delivered

[hub]
seed = "seed.weforge.build"    # the Hub seed this project has joined
```

`[forge]` is the factory's, and holds the forge's name and nothing else. The
project's address on that forge stays out of it, because a fork carries the
same committed file and lives somewhere else; the factory takes the address
from the checkout's remote.

`[hub]` is the Hub's. `[hub] seed` carries what `[forge] seed` carried, with
the same meaning: a Hub service acts for the project only when the file names
the service's seed and the service's own file is switched on. `[forge] seed`
is the old spelling of `[hub] seed`.

Each table is optional. A file without `[forge] name`, and a project without
the file, mean Radicle. A file that is not valid TOML, or a name that is
neither `github` nor `radicle`, is an error, never a default.

The factory reads the file at the top of the working tree it is handed, as
that tree holds it, committed or not, and reads no ref. The Hub's services
read it from the canonical default head, as ADR 0009 decides.

The project's file names the forge. A rig's configuration does not.

## Consequences

ADR 0009's `[forge] seed` becomes `[hub] seed`, and its rule that a later
repository-wide fact is a table of `config.toml` gains its first instance in
`[forge] name`. The service files, `pages.toml`, `ci.toml` and `docket.toml`,
do not change.

ADR 0020's consequence that a rig's configuration names its forge is replaced
by this record.

The file reaches its shape in steps. The GitHub adapter's change makes the
pack's `weforge-forge` read `[forge] name`, so no existing file changes then:
a project on GitHub names no seed, and WeForge's own repositories name no
forge. The Hub's side is a change of its own: `weforge init` writes
`[hub] seed`, the seed's services and Docket read it and accept the old
spelling for a time, and the registered repositories' files are rewritten to
`[hub] seed` and gain `[forge] name = "radicle"` in the same edit. The public
documents that give the file's shape change with that change: weforge's
`README.md` and registration contract, the guide on weforge.build, and this
repository's `CONTRIBUTING.md`. When it is done every project names its forge
outright, and the rule that a missing name means Radicle can retire.

A rig's checkout does not follow its default branch, so the file must be in
that checkout before the factory works there. A project's forge changes only
by a migration, which brings its own procedure.

No setting in a session's environment overrules the project's word. The
pack's command keeps a `--forge` argument as the explicit override for tests
and for a checkout whose file is not written yet.

What `[hub]` means for a project on GitHub is the Hub's open question, as
whether a project uses two forges at once is.

The cost taken is that the forge is read from whatever tree the factory is
handed: a checkout without the file, or with an older one, reads as Radicle
until the Hub's side has every project name its forge.
