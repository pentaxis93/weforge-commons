# 8. A change's slug names it in every tool

Date: 2026-10-29

## Status

Accepted

Amended 2026-10-31 by [ADR 0013](0013-weforge-s-work-runs-on-its-beads.md): the slug labels the change's epic, each of its parts and each issue the change answers; the home issue and the sub-issue, with their `Slug:` lines, retired.

## Context

[ADR 0007](0007-weforge-s-work-is-planned-in-its-issues.md) gave every change
a short name: two or three words in kebab case that are its branch name, the
stem of its spec's and plan's filenames after the date, and a label on its home
issue. The change that introduced it, `public-planning`, carried such a name.
The other changes then in flight did not. They were referred to by their
titles, by an ordinal inside a larger unit, or by whatever name their branch
happened to get, and every tool referred to them differently: a branch by one
name, a spec by another, an issue by its title. Those references were prose,
cumbersome to write and easy to get wrong.

The rule went unused because of where it was written. A session in a member
reads that member's `AGENTS.md` and WeForge Method's files, not this
repository's `CONTRIBUTING.md`, so a session naming a branch or a spec never
met the rule.

Three passages shaped the decision:

- Vlad Khononov, *Learning Domain-Driven Design*, 978-1-098-10013-1,
  `learningdomain-drivendesign.epub`, sha256 `acad9f41…`,
  `OEBPS/ch02.html#what_is_a_ubiquitous_languagequestion_m` "What Is a
  Ubiquitous Language?" through "Consistency". Parties that must communicate
  efficiently speak one language rather than translating, and each term has
  one meaning. This decides that one name is used unchanged in every tool, and
  that the name has one word for it, the slug.
- Eben Hewitt, *Semantic Software Design*, 9781492045953,
  `semanticsoftwaredesign.epub`, sha256 `205eef26…`,
  `OEBPS/ch03.html#idm45593314839128` "Naming". A name says as narrowly and
  completely as it can what its thing is, and does not false-advertise. This
  decides that a slug names the change, not its state, its ordinal or its
  parent.
- Tod Golding, *Building Multi-Tenant SaaS Architectures*, 9781098140649,
  `buildingmulti-tenantsaasarchitectures.epub`, sha256 `a15e44e6…`,
  `OEBPS/ch05.html#generating_a_tenant_identifier` "Generating a Tenant
  Identifier". A friendly name is kept apart from an identifier so that the
  friendly name can change freely. A slug is a friendly name doing an
  identifier's job, so this decides the reverse: it is chosen once and does
  not change once Git depends on it, while the change's title stays free.

Three approaches were considered. The first tightened `CONTRIBUTING.md` alone,
which depends on sessions reading a document they never load. The second adds
the operative lines to WeForge Method's Superpowers integration and its
`weforge:radicle` skill, where every session in every member reads them at the
moment each applies. The third adds a check that a change's branch, spec stem
and label agree; no member's check can see Radicle issues or other branches
from `main`, so it would be new machinery policing what the second approach
already makes the easiest path. The operator chose the second.

## Decision

Every WeForge change has a slug, the one name by which it is pointed at in
Git, in Radicle and in any record that refers to it. A slug is two or three
words in kebab case pairing the change's subject with its point, as
`public-planning` and `landmark-slugs` do. It names the thing, not its state
or its place in a larger unit, and is not an action with an object, since
names of that kind recur across members. Slugs form one flat namespace across
every WeForge repository, with no prefix from any larger unit.

The slug is chosen when the change is first named, and at the latest in its
brainstorm, which puts it on the home issue. An issue may be opened without
one and gains it when a change is brainstormed from it. A larger unit of work,
such as an arc of changes, has a slug by the same rules when it has an issue
or a record of its own. An issue carries exactly one slug, that of the change
or unit it is the issue of.

The slug is the change's branch name and its worktree's name; the stem of its
spec's and plan's filenames after the date; a `Slug:` line in the spec's
header; a label on the home issue and on every sub-issue; and the body line
`Slug: <slug>` on each of those issues, the first line on a home issue and the
line after [ADR 0004](0004-a-sub-issue-is-worked-from-its-home.md)'s "Part of"
line on a sub-issue. The label lets one search in any member find every part
of the change; the body line lets a reader of an issue, who cannot tell a slug
label from any other label, find the slug in the text. ADR 0004's marks keep
their meaning. A part worked in another member carries the change's slug, not
one of its own.

Once a slug is in Git it does not change.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) states the rule for contributors, and
the sub-issue form it gives carries the `Slug:` line after the "Part of" line.

WeForge Method's Superpowers integration and its `weforge:radicle` skill carry
the operative lines: the brainstorm chooses the slug and names the spec, branch
and home issue with it; the plan takes its stem from it; the worktree is named
for it; and a sub-issue is opened with it. A session in any member therefore
meets the rule without reading this repository. The Method records its
adoption in its own series.

ADR 0007's statement of the short name is amended by this record, which names
it the slug and says where else it appears, with a dated note in the manner
ADR 0007 established.

Every change in flight received its slug in the change that accepted this
record. Finished work keeps the names it had: its branches, where any remain, its
specs and its plans stay as they are, and a record that points at it uses its
spec stem.
