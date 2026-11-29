# 39. The city is its operator's and is named for them

Date: 2026-11-29

## Status

Accepted

## Context

On 2026-11-29, at 17:40 UTC, the operator decided that the city is renamed
for its operator and that its name is `pentaxis93`, their handle. The reason
is theirs: there is one city per operator, and it holds all of that
operator's projects. WeForge is one of those projects, in its three parts:
the factory, WeForge Cloud and WeForge Hub. Escape Wheel, a ventures studio
the operator means to build, and their other personal projects sit beside it.
The name `weforge` confuses the WeForge project with the city that holds it,
and the confusion grows with each rig.

[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
arranged WeForge's repositories by offer and called the city WeForge's own,
with its repository named `weforge-city`.
[ADR 0036](0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md)
repeated that name for the city's mirror on GitHub. Since then the city has
taken rigs that are not WeForge's.

## Decision

There is one city per operator, and it holds all of that operator's
projects. WeForge is one of them, in its three parts: the factory, WeForge
Cloud and WeForge Hub. A project sits in the operator's city and does not
have a city of its own.

This city is named `pentaxis93`, the operator's handle, in its
configuration, its path, its supervisor's registry and the names it gives
its sessions and stores. The reason is the operator's: the name says whose
city it is, and says nothing of any one project. The planning store's
database and prefix stay `wf`, since a prefix is part of every bead's ID and
thousands of records, commits and notes cite those IDs.

The city's repository takes the name `pentaxis93-city`, on Radicle and on
GitHub. Its Radicle ID does not change, so every clone, pin and seed is
unaffected. The reasons are three. The name `weforge-city` says "WeForge's
city", which is the confusion this decision removes. A bare `pentaxis93`
would be, on GitHub, the account's profile repository. And `pentaxis93-city`
keeps the form of the name it replaces and of the operator's other
repositories.

The machine keeps the name `weforge` that the change `factory-machine` gives
it. The reason recorded for it on 2026-11-18, that the machine carries the
name of the city it serves, no longer holds. The name rests on this reason
alone: the machine runs WeForge, the factory. Wherever that reason is cited
from now on, it is cited so.

## Consequences

ADR 0024 and ADR 0036 each carry an amendment under their Status that names
this record and what it changes, and their bodies keep their words. A
historical record, a spec, a plan or evidence is not edited to follow the
rename.

The change `city-name` carries the rename out and brings the documents that
name the city level. CONTRIBUTING.md and the README's tables change with that
change's later part, as each stands, and not with this record.

The record does not decide whether the city's repository remains a member of
WeForge. ADR 0024 lists it among WeForge's operations, and that stands: the
question is not decided here.
