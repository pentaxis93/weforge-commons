# 4. A sub-issue is worked from its home

Date: 2026-10-27

## Status

Superseded by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md) on 2026-10-31.

## Context

[ADR 0003](0003-one-home-repository-per-change.md) gives every change one home
repository. The home issue lists the change's parts, and each other repository
involved holds one request issue for its part. A session that meets such a
request issue must know that it is a part of a larger change, and where that
change's home is, before it does anything with it. A session that starts on a
part by itself works without the order, the integration and the completion
condition that only the home holds.

Radicle issues have a title, a body and free-text labels. They have no parent
relation, so the mark has to be built from those. It has to be visible to two
kinds of reader: someone scanning a repository's issue list, who sees titles
and labels, and an agent reading one issue, which sees its body and labels.

Docket, the nightly loop that reads every open issue of the repositories it
serves and gives each an outcome, is one such agent. It runs unattended, and
its node has no access to this repository, which is private. A rule that
required reading the home issue to decide whether a part may be worked would
be one Docket could not follow whenever the home is here.

## Decision

A home issue needs no mark; only sub-issues are marked.

A sub-issue carries two marks:

- the Radicle label `sub-issue`;
- a first body line naming the home issue, in the form
  `Part of <home repository name> (<home RID>) issue <full id>.`, where the
  home RID is the home repository's Radicle ID and the full ID is the home
  issue's full Radicle issue ID, so the pointer resolves without a directory
  listing. A part whose home is this repository begins
  `Part of weforge-ecosystem (rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY) issue <full id>.`

A sub-issue is worked from its home: a session reads the home issue first and
works the part as the home directs. An unattended loop skips a labelled issue,
neither triaging nor implementing it.

When the home wants a repository's own loop or session to take a part, it
releases the part by removing the `sub-issue` label. The "Part of" line stays
for context. The label is therefore a state, not a description: present means
the home is working the part, and absent means the repository is.

## Consequences

Whether an issue may be worked on its own is decided from the issue alone, by
its label, so a loop or session, Docket included, can tell whether it may work
an issue without reading the home issue, wherever the home is.

The rule binds outside contributors who file or take issues in public members,
and they cannot read this repository. The public documents that must state it
are the `weforge:radicle` skill in WeForge Method, which opens and works
Radicle issues, including the request issues a change files in other
repositories, and Docket's `docs/operations.md`, which describes how the loop
treats the issues it reads. Updating them is a part of the change that accepts
this record.
