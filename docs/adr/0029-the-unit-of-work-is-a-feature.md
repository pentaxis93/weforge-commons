# 29. The unit of work is a feature

Date: 2026-11-16

## Status

Proposed

Amends [ADR 0003](0003-one-home-repository-per-change.md),
[ADR 0005](0005-a-change-is-designed-from-weforge-ecosystem.md),
[ADR 0008](0008-a-change-s-slug-names-it-in-every-tool.md) and
[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
in the word they use for the unit of work.

## Context

Since [ADR 0003](0003-one-home-repository-per-change.md) WeForge's records
have called its unit of work a change: one piece of intent with one slug,
one spec, one plan and one epic, carried from a brainstorm to merged code.
The word spread from the records into CONTRIBUTING, the WeForge pack's
prompts and its programs' help.

The term is narrower than the word. In plain speech any edit is a change,
and so is a deployment; in operations, "change management" includes
deployments by name. On 2026-11-16, in the second brainstorm of
`factory-definition`, the operator was asked whether a deploy is the last
stage of a change, and the word could not carry the question: "A change can
be anything. A deployment is a change."

Three courses were weighed and declined:

- *Keep the word, define it more strictly, and file the rename for a later
  decision.* The operator: "I do not think we should introduce confusing
  nomenclature, even for a minute. If we do that and file it, it could get
  lost, and this nomenclature could ... just get stuck in the system."
- *A word made for the purpose.* The operator: "It's a very specific
  operation. I don't think we should be inventing a name for it at all."
- *An epic,* the store's word for the record. The store types a part and an
  arc as epics too, so the word would name three layers at once.

The industry has a word for the unit from the development side. The branch
such work is built on is a feature branch, whatever the work is. The
methodology the factory ships speaks of feature work. In the ladder the
operator's roadmap already uses, a feature is what sits beneath a
capability.

## Decision

WeForge's unit of work is a **feature**: one piece of intent with one slug,
one spec, one plan and one epic, built in parts, one for each repository,
and carried from a brainstorm to merged code.

Every text a session or an adopter acts on uses the word: CONTRIBUTING, each
repository's `AGENTS.md` and README, the WeForge pack's prompts, skills and
help, and its programs' output.

Where an accepted record says "a change" for this unit, it means a feature.
Accepted records, and past specs, plans and evidence, keep the words they
were written with. The ordinary word keeps its ordinary use: a change to a
file is a change.

## Consequences

The living text is renamed by the feature `factory-definition`, in every
repository it has a part in, and a test in the WeForge pack fails when the
retired term returns to the text the pack ships. A feature designed before
this record and not yet built writes its texts with the new word.

Each of the four records named under Status gains a line that points here,
so that a reader who meets the old word in a title finds what it means.

A feature's record in the store stays an epic, with its slug as a label.
The store has a bead type of its own named `feature`, and every standard
word for a unit of work is one of its types. That type is not used for a
feature's record: the store treats an epic as what holds other beads, and a
bead typed `feature` as a piece of work that its ready list hands out. The
WeForge pack creates no bead of that type, and a doctor check warns when a
scope holds one.

The cost taken is that a removal, a decision record or a rename is called a
feature too. That is the industry's own habit with the word, and the reason
it was preferred to a narrower or a newer one.
