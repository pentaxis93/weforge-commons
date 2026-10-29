# A change's slug names it in every tool

Date: 2026-10-29. Status: approved by the operator on 2026-10-29. Home: weforge-commons. Slug: `landmark-slugs`.

## Intent

The change `public-planning` gave every WeForge change a short name: two or
three kebab-case words that are its branch name, the stem of its spec's and
plan's filenames after the date, and a label on its home issue. One change
carries it. Every other change in flight is referred to by its title, by an
ordinal inside a larger unit, or by whichever name its branch happened to get,
and the references are prose: cumbersome to write, easy to get wrong, and
different in every tool. Work that is pointed at should be pointed at by one
name, the way a landmark is.

This change finishes what `public-planning` started. It makes the name, the
slug, the one name by which a change is pointed at in Git, in Radicle and in
any record that refers to it; assigns slugs to the changes now in flight; and
puts the rule where sessions act, so that every change from now on carries its
slug from the moment it is named.

## Goals

- One name, used unchanged, points at a change in every tool: a branch, a
  worktree, a spec and plan filename, an issue label, a body line, and a
  search term.
- A session in any member meets the rule at the moments it applies, in the
  Method's own instructions, without having to read this repository.
- Every change in flight carries its slug when this change is done.

## Non-goals

- Finished work. A merged change keeps whatever name it had: its branch is
  gone, its spec and plan stay as they are, and nothing navigates to it. This
  is for future work, not history.
- Tooling that enforces the rule. The Method's instructions make the slug the
  path of least resistance; no check polices it.
- Any description, in a public document, of how a contributor orders their
  own work. [ADR 0007](../../adr/0007-weforge-s-work-is-planned-in-its-issues.md)
  keeps that outside WeForge. A record that refers to a change points at it by
  its slug, and what else that record names is its own affair.

## Anti-goals

- A slug that changes. Once a slug is in Git, in a branch, a filename or a
  label, renaming it breaks the one thing the slug exists for. A slug is a
  friendly name doing an identifier's job, and Golding's advice on tenant
  identifiers applies: a friendly name may be changed only while nothing
  depends on it.
- A slug that false-advertises. A slug names the thing, not its state, its
  ordinal or its parent, as Hewitt advises for any name.
- Two slugs on one thing. A branch, a worktree and a filename can hold one
  name; an issue that carried two slug labels could not say which names its
  branch.

## Constraints

- Radicle issues have free-text labels and no relation between issues, so a
  label alone cannot be told from any other label. The slug is therefore both
  a label, for the issue list and label search, and a body line, for a reader
  of the issue. [ADR 0004](../../adr/0004-a-sub-issue-is-worked-from-its-home.md)'s
  marks stay as they are; the slug joins the `sub-issue` label and the
  "Part of" line on a sub-issue, it does not replace them.
- The Method's worktree rule names a worktree `<repository>/<name>`; the slug
  is that name.
- The rule binds every member, so its record is an ADR here, and its
  statement for contributors is in [CONTRIBUTING.md](../../../CONTRIBUTING.md).
  No member's own documents need to state it: the slug is a convention of
  working under the Method, not a condition on a patch a stranger sends.

## Approaches

Three were considered. The rule already existed; what decides whether it is
used is where a session reads it. A session in a member reads its own
`AGENTS.md` and the Method's files, not this repository's `CONTRIBUTING.md`.

1. **Convention only.** Tighten the paragraph in `CONTRIBUTING.md`, note it in
   the ADR series, and run one retroactive pass. Cheapest, but it depends on
   sessions reading a document they never load, which is how the current rule
   went unused.
2. **Convention carried by the Method.** Everything in 1, plus the operative
   lines in the Method's Superpowers integration, where every session in
   every member reads them at the moment each applies. One part in
   weforge-method.
3. **Approach 2 plus a check.** A check that a change's branch, spec stem and
   label agree. No member's checks can see Radicle issues or other branches
   from `main`, so this is new machinery in the Method's finishing step, and
   it polices what approach 2 already makes the path of least resistance.

The operator chose approach 2.

## Design

### The rule

Every change has a slug: two or three words in kebab case. It names the thing,
not its state or its place in a larger unit; it pairs the change's subject with
its point, as `public-planning` and `landmark-slugs` do, rather than an action
with an object, as `fix-labels` or `update-method` would, since the latter
collide across members over time. Slugs form one flat namespace: a slug is
unique across every WeForge repository and every record that uses it, and
carries no prefix from any larger unit. Once a slug is in Git it does not
change.

The slug is chosen when the change is first named, and at the latest in its
brainstorm. Anyone may open an issue without one: an issue states a problem or
a request, and becomes a change's home issue when the change is brainstormed
from it. The brainstorm chooses the slug if none was chosen before, and puts
it on the home issue.

A larger unit of work that a record navigates by, such as a stage or an arc
of changes, has a slug of its own by the same rules when it has an issue or a
record of its own. A change's slug and its unit's slug never meet: a change's
branch, worktree, spec and plan carry the change's slug alone, and an issue
carries the slug of the one change or unit it is the issue of.

In Git and Radicle the slug is:

- the branch name, and the worktree name under the Method's worktree rule;
- the stem of the spec's and plan's filenames after the date;
- a line in the spec's header, `Slug:` followed by the slug in code, as this
  spec's header carries;
- a label on the home issue and on every sub-issue of the change, so that one
  label search in any member finds every part of the change;
- a body line `Slug: <slug>` on the home issue and on every sub-issue, so
  that a reader of the issue, who cannot tell a slug label from any other
  label, finds the slug without guessing; on a sub-issue it follows the
  "Part of" line of ADR 0004.

A part worked in another member is worked under the change's slug: its
sub-issue, branch and worktree in that member carry the change's slug, not a
slug of their own, and a session that starts on a sub-issue reads the slug
from the sub-issue's body line.

The word is "slug". The public documents say "slug" where they now say "short
name", so that one term has one meaning, as Khononov requires of a ubiquitous
language. The change that introduced the convention, `public-planning`, is
named as its first example; this change is the second.

### Where the rule lives

- **`CONTRIBUTING.md`**, "Filing an issue here": the paragraph "A change has a
  short name" becomes the paragraph on slugs, stating the rule above as it
  binds a contributor: what a slug is, when it is chosen, where it appears,
  that it labels and names sub-issues as well as the home issue, and that it
  does not change. The sub-issue form in "Home issues and sub-issues" gains
  the body line.
- **ADR 0008**, "A change's slug names it in every tool": the decision in
  Nygard's form, citing the three passages below. ADR 0007's paragraph on the
  short name gets a dated note pointing at ADR 0008, in the manner ADR 0007
  itself established for amendments. [README.md](../../../README.md) indexes
  the new record.
- **The Method's Superpowers integration** (weforge-method,
  `methodologies/superpowers/`), as a sub-issue of this change: the operative
  lines at the moments they apply. In `brainstorming.md`, the spec carries the
  slug in its header, takes its filename stem from it and is committed on the
  branch named for it; the home issue gets the slug as label and body line.
  In `planning.md`, the plan takes its stem from the slug. In `working.md`,
  the worktree's name is the slug, read from the spec's header or, on a
  sub-issue, from the issue's body line. Wherever a sub-issue is opened, it
  gets the slug as label and body line. The exact wording and placement are
  the builder's.

### The retroactive pass

Every change in flight gets a slug. The plan carries the table, one line per
change with its proposed slug, the Git names it already has and the issues it
touches, so that the operator approves the plan and the table in one reading.
The rules for choosing:

- Where a branch or a spec stem already exists, that name is the slug, so that
  the retroactive pass renames as little as possible. Where the two differ,
  the branch name wins, since the branch is what sessions and worktrees are
  named after. A spec or plan not yet merged to `main` is renamed on its
  branch, with `git mv`, to the slug's stem, and gets the `Slug:` header
  line, so that it does not drift from its branch for good when it merges. A
  spec or plan already on `main` keeps its filename.
- Where no Git presence exists yet, the slug is chosen now and used when the
  branch, spec and issue appear.
- Finished work is left alone. Where something in flight still points at a
  finished change, the referring record uses the finished change's spec stem
  as its slug; no closed issue is labelled and no merged file is renamed.

Applying the table means labelling each open home issue and sub-issue in each
member with its slug and adding the body line. Labelling is an issue edit, not
a patch, so the pass needs no patch in any member other than the Method's and
those whose unmerged spec or plan is renamed; the home issue here lists each
member whose issues or branches it touches.

### Parts and order

1. weforge-commons, the home, prepared on the `landmark-slugs` branch:
   `CONTRIBUTING.md`, ADR 0008, the note in ADR 0007, the README index, this
   spec and its plan with the retroactive table.
2. weforge-method, a sub-issue: the integration's lines, merged to its `main`.
3. The retroactive pass across the members, from the home, as the approved
   table says.
4. The evidence recorded here, and the home's patch merged to `main`.

One session works every part from the home. The change is complete when
`CONTRIBUTING.md` and ADR 0008 are on `main` here, the Method's change is on
its `main`, and every change in flight that has an issue carries its slug as
label and body line.

## Left to the builder

- The wording of `CONTRIBUTING.md`, ADR 0008 and the Method's lines, within
  what this document fixes.
- The retroactive table, carried in the plan for the operator's approval.

## Library

Read in full:

- Vlad Khononov, *Learning Domain-Driven Design*, 978-1-098-10013-1,
  `learningdomain-drivendesign.epub`, sha256 `acad9f41…`,
  `OEBPS/ch02.html#what_is_a_ubiquitous_languagequestion_m` "What Is a
  Ubiquitous Language?" through `#consistency-id000043` "Consistency", read in
  full. Parties that must communicate efficiently speak one language instead
  of translating; each term has one and only one meaning, and two terms are
  not used interchangeably. Applied: one slug, used unchanged in every tool,
  and one word for it.
- Eben Hewitt, *Semantic Software Design*, 9781492045953,
  `semanticsoftwaredesign.epub`, sha256 `205eef26…`,
  `OEBPS/ch03.html#idm45593314839128` "Naming", read in full. Name things as
  narrowly and as completely as their idea communicates; do not false-advertise
  in the name. Applied: a slug names the thing, not its state, ordinal or
  parent.
- Tod Golding, *Building Multi-Tenant SaaS Architectures*, 9781098140649,
  `buildingmulti-tenantsaasarchitectures.epub`, sha256 `a15e44e6…`,
  `OEBPS/ch05.html#generating_a_tenant_identifier` "Generating a Tenant
  Identifier", read in full. A friendly name is kept apart from the identifier
  so that the friendly name can change without impact on the rest of the
  system. Applied in the other direction: a slug is a friendly name doing an
  identifier's job, so it is chosen once and does not change once Git depends
  on it; the title stays free to change.
