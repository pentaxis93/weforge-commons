# A landmark's slug names it in every tool

Date: 2026-10-29. Status: draft, for the operator's approval. Home: weforge-commons. Slug: `landmark-slugs`.

## Intent

The change `public-planning` gave every WeForge change a short name: two or
three kebab-case words that are its branch name, the stem of its spec's and
plan's filenames after the date, and a label on its home issue. One change
carries it. Every other piece of work in flight is referred to by its title, by
an ordinal inside its parent, or by whichever name its branch happened to get,
and the references are prose: cumbersome to write, easy to get wrong, and
different in every tool. A piece of work that goes into a focus slot should
click in by one name.

This change finishes what `public-planning` started. It makes the name, the
slug, the one name by which work is pointed at in Git, in Radicle and in any
planning record that refers to it; assigns slugs to the work now in flight;
and puts the rule where sessions act, so that every change from now on carries
its slug from the moment it is named.

## Goals

- One name, used unchanged, points at a piece of work in every tool: a branch,
  a worktree, a spec and plan filename, an issue label, and a search term.
- A session in any member meets the rule at the moments it applies, in the
  Method's own instructions, without having to read this repository.
- Every piece of work in flight that is navigated to carries a slug when the
  change is done.

## Non-goals

- Finished work. A merged change keeps whatever name it had: its branch is
  gone, its spec and plan stay as they are, and nothing navigates to it. This
  is for future work, not history.
- Tooling that enforces the rule. The Method's instructions make the slug the
  path of least resistance; no check polices it.
- Any description, in a public document, of how a contributor orders their
  own work. [ADR 0007](../../adr/0007-weforge-s-work-is-planned-in-its-issues.md)
  keeps that outside WeForge. A planning record that refers to WeForge's work
  uses the slug, and that is its own affair.

## Anti-goals

- A slug that changes. Once a slug is in Git, in a branch, a filename or a
  label, renaming it breaks the one thing the slug exists for. A slug is a
  friendly name doing an identifier's job, and Golding's advice on tenant
  identifiers applies: a friendly name may be changed only while nothing
  depends on it.
- A slug that false-advertises. A slug names the thing, not its state, its
  ordinal or its parent, as Hewitt advises for any name.

## Constraints

- Radicle issues have free-text labels and no relation between issues, so the
  slug is a label and nothing more. [ADR 0004](../../adr/0004-a-sub-issue-is-worked-from-its-home.md)'s
  marks stay as they are; the slug label joins the `sub-issue` label on a
  sub-issue, it does not replace it.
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

A landmark is any piece of work that is navigated to: it can be worked by a
session, hold a next step, stand as another piece of work's prerequisite, or
be put in front of someone as what to do next. Every landmark has a slug,
chosen when the landmark is first written down, which is before any issue,
branch or spec exists. A change under the Method is a landmark; so is a larger
unit the change belongs to when work is navigated by that unit.

A slug is two or three words in kebab case. It names the thing, not its state
or its place in a parent. Slugs form one flat namespace: a slug is unique
across every WeForge repository and every record that uses it, and carries no
prefix from any parent. Once a slug is in Git it does not change.

In Git and Radicle the slug is:

- the branch name, and the worktree name under the Method's worktree rule;
- the stem of the spec's and plan's filenames after the date;
- a line in the spec's header, `Slug: `name``, as this spec carries;
- a label on the home issue and on every sub-issue of the change, so that one
  label search in any member finds every part of the change.

The word is "slug". The public documents say "slug" where they now say "short
name", so that one term has one meaning, as Khononov requires of a ubiquitous
language. The change that introduced the convention, `public-planning`, is
named as its first example; this change is the second.

### Where the rule lives

- **`CONTRIBUTING.md`**, "Filing an issue here": the paragraph "A change has a
  short name" becomes the paragraph on slugs, stating the rule above as it
  binds a contributor: the slug, when it is chosen, where it appears, that it
  labels sub-issues as well as the home issue, and that it does not change.
- **ADR 0008**, "A landmark's slug names it in every tool": the decision in
  Nygard's form, citing the three passages below. ADR 0007's paragraph on the
  short name gets a dated note pointing at ADR 0008, in the manner ADR 0007
  itself established for amendments. [README.md](../../../README.md) indexes
  the new record.
- **The Method's Superpowers integration** (weforge-method,
  `methodologies/superpowers/`), as a sub-issue of this change: the operative
  lines at the moments they apply. In `brainstorming.md`, the spec carries the
  slug in its header, takes its filename stem from it and is committed on the
  branch named for it; the home issue is labelled with it. In `planning.md`,
  the plan takes its stem from the slug. In `working.md`, the worktree's name
  is the slug. Wherever a sub-issue is opened, it is labelled with the slug.
  The exact wording and placement are the builder's.

### The retroactive pass

Every landmark in flight gets a slug. The executing session proposes the
table, one line per landmark with its proposed slug and the Git names it
already has, and the operator approves it before any label is applied. The
rules for choosing:

- Where a branch or a spec stem already exists, that name is the slug, so that
  nothing on disk is renamed. Where the two differ, the branch name wins,
  since the branch is what sessions and worktrees are named after; the spec
  and plan keep their filenames.
- Where no Git presence exists yet, the slug is chosen now and used when the
  branch, spec and issue appear.
- Finished work is left alone, unless something in flight still points at it,
  in which case it gets the slug of its spec stem.

Applying the table means labelling each open home issue and sub-issue in each
member with its slug. Labelling is an issue edit, not a patch, so the pass
needs no patch in any member other than the Method's; the home issue here
lists each member whose issues it touches.

### Parts and order

1. weforge-commons, the home: `CONTRIBUTING.md`, ADR 0008, the note in
   ADR 0007, the README index, this spec and its plan, and the evidence.
2. weforge-method, a sub-issue: the integration's lines.
3. The retroactive pass across the members, from the home, after the operator
   approves the table.

One session works every part from the home. The change is complete when
`CONTRIBUTING.md` and ADR 0008 are on `main` here, the Method's change is on
its `main`, and every landmark in flight that has an issue carries its slug
label.

## Left to the builder

- The wording of `CONTRIBUTING.md`, ADR 0008 and the Method's lines, within
  what this document fixes.
- The retroactive table, proposed for the operator's approval.
- Where in `brainstorming.md` the home-issue label is stated, given that the
  home issue may be opened before the brainstorm by someone else: the rule is
  that the brainstorm labels it if it is not labelled yet.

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
