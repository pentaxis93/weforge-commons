# 37. The operator's public text is in American English

Date: 2026-11-27

## Status

Accepted

## Context

The operator's projects publish documents, READMEs, sites, and messages from
programs. A shared spelling convention gives readers consistent public text
across those projects and gives contributors a default for new projects.

## Decision

On 2026-11-27 the operator chose American English spelling for all public
text across their projects, including WeForge. A single convention gives
each project the same default from its first publication. Each project sets
its own register. Write new text in American English and correct existing
spelling when a change touches the text.

On 2026-12-15 the operator decided that a patch may consist entirely of
spelling corrections. Readers can get a correction as soon as someone spots
the error. Sequence spelling fixes around active patches that touch the same
text as you would any overlapping changes.

On 2026-12-19 the operator decided that WeForge's public text uses the
serial comma, "A, B, and C": its sites, its READMEs, its documents, and its
programs' messages. New text is written that way, and the change
`weforge-links` brought WeForge's existing site pages and READMEs to it in
one pass. The decision sets punctuation only: the spelling above still holds,
and each project still sets its own register. Their reason: the serial comma
is the convention of American technical writing, as the Chicago Manual of
Style and Google's and Microsoft's developer style guides give it, and with
it all the operator's public text reads in one style, as escapewheel.org's
already did.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) states the rule for contributors.

The WeForge pack's documentation skill, in weforge-method, is to cite this
record, in a change of its own there, so that a session writing public text in
any member finds the rule where it writes.

This record binds WeForge's repositories. The operator applies the same
convention to their other projects.
