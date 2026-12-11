# 40. A piece of work is reviewed by a model of another family than its author's

Date: 2026-12-11

## Status

Accepted

Amends [ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md):
the review a spec has before the operator approves it is the review this
record describes.

## Context

WeForge's work is reviewed by a model at several points: a build's work by
its reviewers, a plan before the Mayor approves it, and a spec before the
operator approves it, after what
[ADR 0026](0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md)
calls an outside review. That review became a special step, run by Gemini by
name, because Gemini was then the one model of another family than the
city's own that the city could reach. Since 2026-11-18 a build's review has
run on another provider than its implementation.

Gemini and Codex are now both in the city. Naming one provider for one kind
of review is an accident of history: it ties a step to capacity the city
could otherwise steer, and keeps a special rule where the general one would
serve.

## Decision

On 2026-12-11 the operator decided that every review, whether of code, a
plan, a spec or a handover, is done by a model of another family than its
author's, at the tier its kind of work takes. A model's family is who made it:
Anthropic's work can be reviewed by Gemini or Codex, Gemini's by Codex or
Claude, and so on. A review counts as another family's only where the run's
own record shows the model that ran, not the model requested. Until Gemini has
a place in the city's tiers, Gemini Orchestrator (Neon) counts as heavyweight.

A spec's review is an ordinary step of the work, routed by capacity like any
other, and no longer a special run by Gemini.

The reason is the operator's. The rule's purpose was always a mind of another
family checking what one family made, and Gemini was named only because it
was the one other family reachable when the rule was made. Dropping the name
gives flexibility in managing capacity. It removes a special rule rather than
adding one, since it generalizes the cross-provider review of builds.

## Consequences

- [CONTRIBUTING.md](../../CONTRIBUTING.md#how-weforge-is-planned) says that
  the operator approves a spec after its review by a model of another family
  and one round. ADR 0026 carries an amendment under its Status that names
  this record, and its body keeps its words.
- A member's text that names Gemini as the reviewer of a kind of work, or
  makes a spec's review a run of its own, follows this record.
- A harness can serve models of more than one family, so a review's provider
  or harness does not show its family. Choosing another provider than the
  author's does not by itself choose another family; the model the run
  recorded does.
- A historical record, a spec, a plan or evidence that names Gemini as the
  outside reviewer is not edited to follow this record.
