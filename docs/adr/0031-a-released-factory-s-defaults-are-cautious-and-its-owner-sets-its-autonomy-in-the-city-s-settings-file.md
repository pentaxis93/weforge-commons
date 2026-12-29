# 31. A released factory's defaults are cautious, and its owner sets its autonomy in the city's settings file

Date: 2026-11-16

## Status

Accepted

Amends
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md),
[ADR 0016](0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
and
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md):
what each states for every city is a setting that a city's owner turns on.

Amended 2026-11-18 by [ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md):
the factory works with credentials its owner granted, not with its owner's
keys; the conclusion that what makes a branch unwritable is the forge stands.

Amended 2026-11-20 by [ADR 0034](0034-a-build-ends-at-its-reviewed-proposal-where-its-owner-merges-and-the-forge-is-the-record-of-the-owner-s-verdict.md):
a build that stopped at its proposal is finished by its owner's merge of any
shape the forge records, a rebase or a squash on Radicle once it is pushed to
the patch as a revision.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no factory is released for others to install. The autonomy settings, their cautious defaults and
the rules for them stand for this city and for any other the pack runs.

Amended 2026-12-28 by [ADR 0061](0061-the-city-does-not-publish-its-planning-store.md):
WeForge's city turns on the merge and the proposal's deadline, and no longer
the publishing of the stores. The setting and its default stand.

## Context

WeForge's factory was built in one city, for one operator, and it does what
that operator chose.
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
has no step hold finished work, and the WeForge pack merges what it builds.
[ADR 0016](0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
has silence at a proposal's deadline be consent.
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md)
carries both to an adopter's city and makes the deadline a setting in
`city.toml`. The definition of 2026-11-13 added an order by which a factory
would upgrade itself wherever a file named a branch.

The build the factory's is made from stops earlier. Gas City's `gascity`
pack ends its build at `publish`, which pushes a branch and opens a pull
request, each only when a launch authorises it, and merges nothing. Gas
City's `gastown` pack makes the merge a setting of the work: its refinery
merges a branch or publishes a pull request by a merge strategy, and work in
the pull request's mode stays blocked until the merge is seen. Neither
merges unasked.

The WeForge pack can also publish a city's stores to its forge, where a
variable or an argument names the scope.

The operator, on 2026-11-16: "we should really make it clear ... what is
part of Gas City, what is part of WeForge, the product, and what is part of
my personal setup ... otherwise it will never be a clean release. It'll be a
release that has my personal preferences in it, including things like
automatic deployment that could really hurt naive users." The operator
chose that a released factory stops at its reviewed proposal, as the build
it is made from does and as people expect of an agent that writes code. Of
the deadline: "The 72-hour approval by silence rule is my personal rule."

Where an owner turns such a behaviour on was weighed three ways:

- *In the city's settings file, read by the program that performs the act.*
  Chosen.
- *In the owner's own pack, as a named template over a default.* It is Gas
  City's own idiom, and a template reaches a prompt and nothing else. It
  would instruct the Mayor and enforce nothing, and the program that passes
  a proposal could not read it.
- *In the owner's own pack, as a formula of their own.* Which pack's formula
  wins rests on a layering order that Gas City does not document, and the
  owner's copy would drift from the product's at every upgrade.

## Decision

By default a released factory changes nothing outside its own workspace
without its owner's act: not a main branch, not a machine, not itself, not
another project's repository. It takes no decision from its owner's silence.

How far a factory goes beyond that is its **autonomy**. A behaviour that goes
further is an autonomy setting: a program carries it out, the product ships
it off, and a city's owner turns it on with one line in the `[autonomy]`
table of the city's settings file, `weforge.toml`. It is a switch, and it is
not a policy: a policy is a rule that an agent reads and judges by, which is
text, and which an owner replaces from a pack by the named slot that holds
it.

| Setting | Off, the default | On |
| --- | --- | --- |
| The merge | A build stops at its reviewed proposal, and its owner merges | The factory merges its own proposal after its checks and review |
| A proposal's deadline | A proposal waits for its owner's answer | A proposal passes at silence when the deadline its owner set has run |
| The publishing of the stores | The city's stores are published to no forge | The stores of the scopes its owner names are published to their forge |

Three rules hold for every autonomy setting:

- The program that performs the act holds the default, and every path of
  the product to the act goes through that program. An instruction to the
  Mayor describes a setting and is never what holds it.
- Only the settings file turns a setting on. No environment variable, order's
  override or argument does.
- An upgrade never makes a factory bolder. A setting that a later release
  adds arrives off, and a line's name, once released, keeps its meaning.

Upgrading itself is no setting, and the product ships no schedule that
changes the factory: a released factory upgrades at its owner's command and
at no other time, as
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
decides.

The factory works with its owner's keys, so a setting holds the product's
own paths and is no wall against a session that runs the forge's tools
itself. What makes a branch unwritable is the forge, and the product's
documents say so.

What a released factory does write unasked is its own work in its owner's
own repository: the branch it built, the proposal for it, and its notes on
the issues that work answers.

WeForge's own city turns all three settings on, with a deadline of 72 hours. Those are the operator's choices, and they are
written where the operator keeps them, in the city's files.

## Consequences

In WeForge's city nothing changes in how the work runs: ADRs 0015 and 0016
describe it as before. What changes is that they describe one city's
settings and no longer every city's defaults, and each gains a line that
says so. ADR 0018's handful of settings is in `weforge.toml`, where
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
puts a city's settings, and the deadline among them has no default.

An adopter's main branch never changes without them, and an adopter away
for a week returns to proposals that are still open. The cost is theirs to
remove: a feature of several parts pauses at each part's merge, and the
feature a proposal blocks stalls until it is answered.

A later feature that would have the factory act outside its workspace is
tested against the rule, and what does not pass arrives as a setting, off.

A build that stops at its proposal is resumed by hand after its owner has
merged it, and finished by hand where the forge does not record the merge.

Three rules that began as the operator's stay the product's defaults,
because each is already the cautious behaviour: the factory prepares a
contribution to another project and never files it; a build's roles never
run on a premium model; and usage metrics and every optional integration
are off until an owner turns them on.
