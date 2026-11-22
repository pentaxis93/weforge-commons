# 35. A website's repository is named by its domain

Date: 2026-11-22

## Status

Accepted

## Context

A Radicle repository is named by the `name` in its identity's project
payload, set when it is created with `rad init --name` and changed by a new
revision of the identity with `rad id update`. Radicle's names form one flat
namespace with no owner in it: a repository is identified by its RID, and any
repository may carry any name.

Two repositories are the sources of the operator's own websites, and both were
named when they moved from GitHub to Radicle. They took their names from
GitHub's owner/name form: `pentaxis93/pentaxis93.dev` became
`pentaxis93-pentaxis93.dev`, with the owner folded into the name, and
`pentaxis93/aiandi` became `aiandi`, with the owner dropped and the domain's
TLD missing. Neither name was chosen; each is what the migration left.

On 2026-11-22 a third site's repository was being named, the source of
escapewheel.org, and the first name proposed for it copied the existing
names. A name that stands in a repository is the example the next session
follows.

## Decision

A repository that is a website's source is named by the site's domain, TLD
included, with no owner prefix. The source of pentaxis93.dev is the
repository `pentaxis93.dev`, and the source of escapewheel.org will be
`escapewheel.org`, the first repository created under this rule.

On Radicle's flat namespace a domain is the one name nobody else can hold.
It says what the repository is, and for a site the domain is its identity. A
name without the TLD drops what makes the name unique, and an owner prefix is
left over from GitHub's owner/name form, which Radicle does not have.

The existing site repositories follow the rule. `pentaxis93-pentaxis93.dev`
becomes `pentaxis93.dev`, and `aiandi` becomes `aiandi.dev`, each by a new
revision of its identity that keeps its RID, so that its clones, its copies
on the seed and its Pages addresses are unaffected. Whatever names a
repository now by its old name, such as an entry in a register, is brought
into line. A copy of the repository on another forge keeps the name it has
there: aiandi's GitHub repository stays `pentaxis93/aiandi`.

The rule and the renames are the operator's decisions of 2026-11-22. The
reason for the renames is the one the context gives: left as they were, the
old names stood as counterexamples a later session would copy, and one did.

## Consequences

[CONTRIBUTING.md](../../CONTRIBUTING.md) states the rule for contributors.

A repository is named by its domain from its first revision, `rad init --name
<domain>`. A site's repository that is named otherwise is renamed with
`rad id update --payload xyz.radicle.project name '"<domain>"'`. A delegate
proposes the revision, and it takes effect once a majority of the
repository's delegates accept it with `rad id accept`, whatever the
threshold its canonical refs use, and reaches the seed when it is announced
with `rad sync --announce`.

The name is the repository's and is separate from the names Pages serves it
under. Pages serves a repository at a name derived from its RID, at the label
its `.weforge/pages.toml` claims and at the domains it declares there, none
of which a rename changes. A label cannot hold a dot, so the repository
`pentaxis93.dev` claims the label `pentaxis93`.

The operator named `pentaxis93-pentaxis93.dev` and `aiandi` as the existing
site repositories, and this record renames no other repository.

Records of the past keep the names they were written with: evidence, and the
plans and specs of finished work, still name `pentaxis93-pentaxis93.dev` and
`aiandi`. A reader who meets an old name finds the repository by its RID,
which did not change, or by the site's domain.
