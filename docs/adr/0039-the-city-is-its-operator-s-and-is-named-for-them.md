# 39. The city is its operator's and is named for them

Date: 2026-11-29

## Status

Accepted

## Context

[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
arranged WeForge's repositories by offer and named the city's repository
`weforge-city`.
[ADR 0036](0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md)
used the same name for its GitHub mirror. As the city took on rigs that
belonged to other projects, the name blurred the distinction between the
WeForge project and the city that runs it. The operator settled the city's
name on 2026-11-29 at 17:40 UTC.

## Decision

The city is named for its operator so readers can tell whose city it is.
This city uses `pentaxis93`, the operator's handle, in its configuration,
path, supervisor's registry, and the names of its sessions and stores. The
planning store keeps `wf` as its database name and prefix. The prefix is part
of every bead's ID, and records, commits, and notes already cite those IDs.

On 2026-12-15 the operator decided that the work determines how many cities
an operator runs. A city may serve several projects, and a project may have
a city of its own.

The city's repository is `pentaxis93-city` on Radicle and on GitHub. The name
identifies it as the operator's city repository, follows the existing
`-city` naming pattern, and leaves `pentaxis93` available for the GitHub
profile repository. The repository keeps its Radicle ID so existing clones,
pins, and seeds still point to it.

The machine keeps the name `weforge`, set by `factory-machine` on
2026-11-18, because it runs WeForge, the factory.

## Consequences

The Status sections of ADR 0024 and ADR 0036 record the city repository's
name. Their bodies, along with historical records, specs, plans, and evidence,
retain the names used at the time.

Whether the city's repository remains a WeForge member is a separate
decision. ADR 0024 lists the repository among WeForge's operations.

The `city-name` change applies the name to the running city and the
documentation that refers to it, including CONTRIBUTING.md and the README
tables.
