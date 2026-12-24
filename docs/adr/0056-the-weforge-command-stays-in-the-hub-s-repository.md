# 56. The weforge command stays in the Hub's repository

Date: 2026-12-24

## Status

Accepted

Supersedes
[ADR 0049](0049-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md).
Amends
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md).

## Context

[ADR 0049](0049-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md)
had the `weforge` command move from the Hub's repository, weforge-hub
(`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`), into the factory's, weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`). It rests on the operator's decisions of
2026-12-05: the factory's command and the Hub's are one program, since two
programs named `weforge` would be fragile, and the Hub's verbs go under `hub`,
since the top level belongs to what a person works with day to day, the
factory. Both reasons need a factory command that reaches people.

On 2026-12-21 the operator decided that there is no front door, now or later
([ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md)),
and the change `light-install`, which was to add the factory's verbs to the
command, adds none. There is no second program to clash with and no factory
verb to make room for.

The command's release 0.2.0, from the Hub's repository, is published, and
`https://weforge.build/install.sh` installs it.

## Decision

On 2026-12-24 the liaison ended `one-command`, the change that was to move the
command, at the command's release 0.2.0. The answer is the liaison's and not a
decision the operator made. The reasons given for the move on 2026-12-05 have
ended, and the operator's word reopens it.

The `weforge` command stays in the Hub's repository, weforge-hub. It does not
move into weforge-method, since nobody would use what the move was for. Its
contract, its releases, and its version line stay with it, and its verbs are
not moved under `hub`.

The decisions of 2026-12-05, one program and the Hub's verbs under `hub`, are
not withdrawn. They hold if a factory command is wanted one day, and
[ADR 0049](0049-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md)
records them.

The rename of the factory's repository to `weforge` remains a change of its
own, apart from the command. This record does not decide whether it is still
wanted.

## Consequences

The command goes on living in a repository named for the Hub, the cost that
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
took only until the factory's rename. ADR 0024 has the command join the
factory's repository when it becomes the factory's first run; no planned change
makes it that. The rest of ADR 0024's arrangement stands.
