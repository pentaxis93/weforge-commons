# 63. One thing has one name

Date: 2027-01-02

## Status

Accepted

## Context

A reader, whether a person or a session, knows which thing is meant by its
name, and one who meets two names has to work out whether they stand for two
things. WeForge has settled this case by case.
[ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md) gave each feature
one name for every tool, its slug, after different tools had referred to the
same feature in different ways.
[ADR 0029](0029-the-unit-of-work-is-a-feature.md) replaced the word for the
unit of work because it was confusing, and kept the old word where history had
written it. Neither record gives a rule for names in general, so whoever names
something else has none to read.

## Decision

On 2027-01-02 the operator decided that one thing has one name, used
consistently everywhere, because bad names are very confusing.

When a name changes, living text takes the new one. Decision records, merged
designs, and other old records keep the old word, as history.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) states the rule, where whoever names
something reads it.

After a rename, history and living text use different words for the same
thing, so a reader of an old record has to learn that the name changed.

A slug is still chosen once and does not change once it is in Git, as ADR 0008
decides.
