# 48. pentaxis93-city takes the MIT License, and gazette-works names pentaxis93 as its copyright holder

Date: 2026-12-22

## Status

Accepted

Amends
[ADR 0042](0042-weforge-commons-and-gazette-craft-take-the-mit-license-and-weforge-infra-takes-none-while-it-is-private.md),
which decides no other repository's license.

## Context

[ADR 0042](0042-weforge-commons-and-gazette-craft-take-the-mit-license-and-weforge-infra-takes-none-while-it-is-private.md)
gave weforge-commons and gazette-craft the MIT License, with pentaxis93 as the
copyright holder, and left every other repository to what it carried.

The city's own repository, pentaxis93-city, formerly weforge
(`rad:zBHqhkM1cFioJbwsVithywp6wLVx`), is public on Radicle and carries no
license. gazette-works is public and carries the MIT License, with WeForge as
the copyright holder. WeForge is not a legal entity, so that name points to
nobody.

## Decision

On 2026-12-22 the operator decided that the city's repository, pentaxis93-city, takes
the MIT License, with pentaxis93 as the copyright holder, worded as
weforge-commons' `LICENSE` is. gazette-works keeps the MIT License and names
pentaxis93 as its copyright holder where it named WeForge.

The reason is the one of ADR 0042. Both repositories hold working texts and
software, which agents run and people adapt, and one license across the
WeForge repositories is the simplest to explain. For gazette-works, the name
WeForge names no legal entity.

## Consequences

- pentaxis93-city carries the MIT License's text in `LICENSE` at the root, and its
  README's License section names it.
- gazette-works' `LICENSE` names pentaxis93 as its copyright holder. The
  licenses of the fonts it carries stay as their authors wrote them.
- Anyone may reuse the city's setup, commercially too. The license cannot be
  taken back for versions published under it.
- This record decides no repository other than these two.
