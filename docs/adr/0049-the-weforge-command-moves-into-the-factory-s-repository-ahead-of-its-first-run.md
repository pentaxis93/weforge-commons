# 49. The weforge command moves into the factory's repository ahead of its first run

Date: 2026-12-22

## Status

Superseded by
[ADR 0056](0056-the-weforge-command-stays-in-the-hub-s-repository.md)
on 2026-12-24: the command stays in the Hub's repository.

Amends
[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md).

## Context

[ADR 0024](0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md)
made the factory one repository, weforge-method
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), and said that the `weforge` command
would join it when the command became the factory's first run, the repository
then taking the name `weforge`. The command is in the Hub's repository,
weforge-hub (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`), where its verbs act on the
public service and every release of the Hub builds and publishes it.

The operator made four decisions on 2026-12-05 that this record rests on. In
them, "Release 1" is the public release of the factory then planned, and the
"fold" is the release at which the names under `hub` reach people.

| Time | Decision | Reason |
| --- | --- | --- |
| 19:02Z | The release's `weforge` is one command, holding the present command's verbs and the factory's. Installing the factory updates the person's present `weforge` rather than standing beside it, and no second program of that name forwards to the first. | Two programs sharing a name, with what runs depending on the order of the person's search path and one forwarding to the other, is a fragile design; the fold was already planned before Release 1, and doing it first removes the interim. |
| 20:04Z | In the one command the factory holds the top level, and its report is `weforge status`. The public service's verbs move under one noun of their own. Each action word means one thing under every noun. A top-level `init` is left to the first run. | A command's names should map two axes, which system a verb acts on and what it does; in one flat list the choice of synonym carried the object. The top level belongs to what a person works with day to day, which for a WeForge user is the factory. |
| 20:05Z | The noun is `hub`: `weforge hub add`, which takes the place of `init`, `weforge hub remove`, and `weforge hub status`. | It names which system a verb acts on, and is short and plain for a shared central place. `repo` names an object the factory also acts on, and `seed` already has a meaning in Radicle. The cost accepted: `hub` is a new public word. |
| About 20:19Z | The command's source moves into the factory's repository. The Hub's verbs go under `hub`, `tools` among them. For one release the present top-level `init` and `remove` answer with a line naming the new verb, and the top-level `status` says where the Hub's went. On macOS it is the same command, and the factory's verbs say the factory is a Linux release. The public pages that name the present verbs change with them. The present command's release in flight is not stranded; a person on the present command keeps a working one throughout; the Hub's interface contracts stay where they are. | The shape follows from the three decisions above and the light install's approved spec. It holds two readings of the liaison's from that spec: `tools` goes under the noun, and each action word means one thing from the fold on, so that a script calling `weforge status` for a repository's standing stops there with a line saying why. |

The spec that carries these decisions out, `one-command`, is in
weforge-method at `docs/superpowers/specs/2026-12-16-one-command-design.md`.
It was written when the factory was to be released for people to install on
their own machines.
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md)
have since ended that: WeForge hosts the factories it serves, for the
operator and for Second Wind's clients, and the ecosystem has no front door,
now or later. Under them the command is for the registrations of the
operator, and later of a client who graduates and is invited to join.

## Decision

Each of the following four points is the liaison's reading until the operator
has read the spec's "Answered from silence".

1. **The command moves first.** The `weforge` command moves into the
   factory's repository ahead of the factory's first run. That its source
   moves is the operator's decision of 20:19Z; the reading is that it moves
   before the command becomes the first run, where ADR 0024 joined the two.
   The spec separates the move from the factory's verbs because the move is
   the part of the one-command decisions that can be carried out before those
   verbs exist.
2. **The rename is a feature of its own.** The factory's repository takes the
   name `weforge` after two other features are built: `factory-definition`,
   which builds the definition of
   [ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md),
   and `light-install`, which now stands a city up in its own account on
   WeForge's hosting. The rename's feature brings to the operator the
   question of whether the pack keeps the name `weforge-method`, which is a
   public name. The reason is that ADR 0024's decision ties the rename to the
   command becoming the factory's first run, and the move does not make it
   one. A later rename also rewrites the documents when no work is in flight
   beneath them. The spec placed the rename before the factory release's
   first final release. ADR 0045 put a private city in that release's place,
   so the rename's feature sets its own timing.
3. **The command's contract moves with the command.** The Hub keeps the
   contracts of its own interfaces, among them one for the `.weforge`
   directory, the files in a project that the Hub's services read. A contract
   is the promise of whoever holds the program, so the command's promises are
   kept where the command is changed. This narrows the 20:19Z constraint that
   the Hub's interface contracts stay where they are.
4. **The factory's repository takes up the command's version line** at
   `0.3.0-dev`. A version is public text, and every release of the command a
   person was ever served has to sort below what comes from its new home. The
   Hub's last release of the command is 0.2.0. The renamed verbs break the
   command's contract, and before 1.0 a breaking change raises the minor
   version.

## Consequences

The factory's repository holds the command before it takes the name `weforge`,
and the command is no longer built by a repository named for the Hub. Until
the rename, the repository's name describes one of its parts.

The move does not make the command the factory's first run, and no planned
change does. The spec expected `light-install` to add the factory's verbs
beside the Hub's. `light-install` now declares a hosted city's account from
the factory's definition and adds no verbs to the command, so the top-level
`status` has no factory to report and fails, saying that none is installed.

The command keeps serving the Hub's verbs, under `hub`. It is not a
public way to install the factory, and registration stays as ADR 0047 decides.
The first release of the command from its new home is left to a later change.

ADR 0024's arrangement of the repositories stands. What it says of when the
command joins the factory's repository, and of the rename happening in the
same change, is replaced by this record.
