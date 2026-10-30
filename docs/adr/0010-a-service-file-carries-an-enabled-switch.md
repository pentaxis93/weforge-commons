# 10. A service file carries an enabled switch

Date: 2026-10-30

## Status

Accepted

## Context

[ADR 0009](0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md)
gives each WeForge service its own file under `.weforge/`. It turns a service
on when `config.toml` names the service's seed and the service's file is
present. Turning it off therefore requires removing the file, including the
settings a repository may want to keep for its next use.

An explicit switch lets a repository keep those settings while the service is
off. A reader can see the intended state in the file, without knowing that its
presence carries a meaning. CI needs this declaration in `ci.toml`, and the
same rule serves Pages, WeForge Method and Docket.

## Decision

Every service file under `.weforge/` carries `enabled`, a boolean at its top
level:

```toml
enabled = true
```

A service is on for a repository when `config.toml` names the service's seed
and the service's file holds `enabled = true`. A missing service file, a file
without the key, or `enabled = false` means off. The file keeps its settings
while the service is off.

This amends ADR 0009's use of file presence as the switch. Its other rules
continue to apply: services read their declarations from the canonical default
head, each service owns and documents its file's schema, and each reads its
own file and passes over the others. A declaration proposed in a patch takes
effect when the delegates merge it.

## Consequences

Pages reads `enabled` from `.weforge/pages.toml` from its first live use. The
Pages reader in weforge-infra gains the switch before the publication gate
opens, and pentaxis93.dev adds `enabled = true` to its `pages.toml` before its
site goes live.

WeForge Method's route reads `enabled` from `.weforge/method.toml`, and every
member adds `enabled = true` to that file. During this migration the route
treats a missing key as on until every member carries the line; after the
migration, a missing key means off. The Method's change coordinates the route
and the member declarations.

Docket's `docket.toml`, when its design defines it, carries the key. CI uses
`ci.toml`; its plan remains upstream's `.radicle/ambient.yaml`, read at the
commit under test. The service declaration says whether WeForge runs the plan,
and the plan says what runs.

[CONTRIBUTING.md](../../CONTRIBUTING.md#continuous-integration) states the
switch and CI's declaration and plan for contributors. Each service's public
instructions and examples state the explicit switch as they adopt it, so a
publisher or contributor can reproduce the declaration.
