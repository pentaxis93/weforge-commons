# 50. A session runs on the harness its city names, and the factory reaches each harness through the harness contract

Date: 2026-12-22

## Status

Proposed

## Context

A harness is the program that runs a model as a coding agent. The factory
runs on three: Claude Code, Codex, and Antigravity. A session's start,
prompts, and mail are held for each harness by Gas City's provider layer. Gas
City records the models and tokens of Claude Code's and Codex's calls, and
none of Antigravity's. Meters and routes are the WeForge pack's, which
decides by the harness's name in many places of its own, most of them written
for Claude Code and Codex alone. Antigravity is served least well. A start
that passes it a model in a form it does not take can run another model
without saying so.

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
met the same problem for forges with one contract and an adapter behind it for
each forge. This decision binds more than the pack too: a city's settings, the
packaging of the harnesses, and weforge-internal all name harnesses.

The operator holds harness independence as a principle of WeForge's
architecture, and agreed these for the design:

- There is one harness contract, with each harness behind its own adapter.
- Each adapter is native to its harness and uses that harness's own sessions,
  hooks, and remote access.
- The harnesses are parallel implementations, with no special case in either
  direction.
- The adapter builds on Gas City's provider layer wherever the contract
  already lives there, and what belongs upstream goes upstream.
- Every harness reports the same facts for every run, at least the model, the
  share of its meter spent, and how the work fared in review, so that the
  value of each subscription can be measured.
- A harness is not one vendor.

The design is the spec of `harness-adapter`, in weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`,
`docs/superpowers/specs/2026-12-11-harness-adapter-design.md`). The liaison
approved it as the operator's envoy. That one line of a city's settings moves
a role is part of what the operator counts as done, decided on 2026-12-08.
That a session keeps its harness for its life, and how a line a harness
cannot honor is refused, are the liaison's answers. The list of items, the
verbs, the kinds of seat, the waivers, and the three results of verification
are the design's own choices.

## Decision

A session runs on the harness its city names, and the factory reaches that
harness through the harness contract. Moving a role from one harness to
another takes one line of the city's settings. A session keeps its harness for
its life.

### Harness, allowance, and family

"Provider" has meant three things, so the contract uses three words:

- A **harness** is named as Gas City names it: `claude`, `codex`, or
  `antigravity`.
- An **allowance** is a quota that a subscription meters on its own, reached
  through one harness's sign-in. One harness can hold more than one.
- A **family** is who made a model. It is what
  [ADR 0040](0040-a-piece-of-work-is-reviewed-by-a-model-of-another-family-than-its-author-s.md)
  compares.

Every model a city runs through a harness has all three. A harness can run
models of several makers, so another company's provider brought into a
harness is a new model entry with its own allowance and family, and needs no
new adapter.

### Nineteen items in two halves

The contract lists what a harness gives. A session's half is kept in Gas
City's provider layer:

1. A start on exactly the model and effort named, with the role's prompt,
   unattended.
2. The prime, the context `gc prime` gives a session, at a start and after
   a resume.
3. Mail and nudges reaching the session's next turn.
4. A nudge that opens a turn in an idle session.
5. The city's and the pack's skills.
6. The tools the city declares for an agent.
7. Continuity: resume and handoff, a hook before compaction, and Gas City's
   advisory that a handoff is due.
8. A state the controller can tell: ready, busy, idle, waiting on a prompt,
   or out of quota.
9. A hook that sees an agent the session starts of its own.

The city's half is held by one program of the pack:

10. The harness's command and version.
11. The state of its sign-in.
12. The models it offers, each with its allowance, family, and efforts.
13. The meters of each allowance.
14. The exact start form of a model and effort (provider options, arguments,
    and environment), or a refusal.
15. A bounded, unattended run of one prompt (print mode).
16. What ran, with its tokens, from the harness's own record.
17. The adapter's declaration of each item: native, met by another named
    means, or absent.
18. The harness's own channels, which reach a session without the city giving
    them, such as its memory, saved settings, and global skills. The adapter
    says of each whether a city session is kept from it or inherits it.
19. The harness's own remote access, which no role is required to have.

### The program and its verbs

The city's half is `weforge-harness`, also run as `gc weforge-method
harness`, with one adapter for each harness. It answers in one line of JSON,
as the forge contract's program does, and has eleven verbs: `version`,
`login`, `models`, `meters`, `form`, `run`, `ran`, `declares`, `channels`,
`check`, and `prove`. No other code of the pack builds a harness's command
line, reads its files, or decides by which harness it is. A harness's name
can still appear as data, as in a city's configuration.

### A line is refused where it is written

The pack states what each kind of seat needs from the list: a build's worker;
a hand, an interactive session; a standing session, such as the Mayor's; and
a print-mode run. `check` refuses a line of a city's configuration that its
harness cannot honor, such as a missing need, a harness that is not signed
in, or a model or effort it does not offer, and names the gap. A refused line
changes nothing, so the role stays where it was. No form is written that a
harness would replace with another model. A gap the city already lives with
can carry a dated waiver with its reason, which `check` lists instead of
refusing. A waiver keeps existing work going and verifies nothing.

### A run is verified after it ends

A start can still differ from the route, so what was asked is compared
afterward with what the harness's own record shows ran. A run is
**verified**, **not as asked**, or **unverified** where a conversation, the
request, or the harness's record cannot be read, and the Mayor is told of
each run that is not verified. ADR 0040's rule that a review counts only by
the model its record shows is held in two places: a print-mode run refuses
the family it was told to avoid, and a build is not published while a review
of it does not count. A review also does not count where the family of the
reviewed work cannot be read.

## Consequences

The pack gains `weforge-harness` and its adapters, and its places that decide
by a harness's name call it. The pack's half of this decision, its two layers
and its program, is to be recorded in weforge-method's own series when the
program is built.

None of this is in force until the program that carries it is built and
delivered. Until then ADR 0040 is held by reading each run's record.

An entry of a city's capacity table can name its harness and allowance, and
an entry that names neither reads as it did. Which model a kind of work
takes, and when capacity is spent, stay outside the contract. An adapter
assigns no model, moves no route, and closes no session.

A harness that is not installed or was never signed in shows no meter reading
and draws no warning unless the city's configuration names it.

The cost taken is a contract that spans two codebases, Gas City's and the
pack's, so its conformance is checked two ways, and an adapter to keep current
with each version of each harness. Verification after the run does not stop a
wrong model from finishing its piece; it keeps the piece from being counted as
what it was not.
