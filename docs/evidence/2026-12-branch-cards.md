# branch-cards: the branches, read once

On 2026-12-23 the branches of the ten members were read from their storage on
the city's host after a fetch, and for the public members from the seed, at
`GET https://seed.weforge.build/api/v1/repos/<rid>/remotes`, which agreed.
This records the reading that
[ADR 0054](../adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md)
rests on. It is a record of its day: the branches move by the hour.

Nothing was removed. What follows each branch is what was proposed to the
Mayor, who decides it. weforge-infra and weforge-internal are private, and
their branches are not listed here.

## Branches that nothing owned

Holding work `main` never took:

| Repository | Branch | Head | Proposed |
| --- | --- | --- | --- |
| weforge-commons | `gascity-pilot` | `f7e5a86` | keep, and file the work that lands its record |
| weforge-hub | `patches/4b5da00`, a task-planning crate of 2026-10-08 | `d495ef7` | discard |
| weforge-hub | `declared-pages`: its code landed, its own design and plan did not | `324e555` | keep, and file the work that lands the two documents |

Whose work `main` had taken in a later form, all proposed for discard:

| Repository | Branch | Head |
| --- | --- | --- |
| weforge-explorer | `landing-copy-1` | `b50aa0a` |
| weforge-explorer | `weforge-site` | `0834980` |
| weforge-commons | `city-capacity` | `aec44af` |
| weforge-commons | `planning-beads` | `a2ceae7` |
| weforge-commons | `patches/276bbf2` | `85f2105` |
| weforge-method | `patches/001d8c7`, its patch archived | `b1f66c0` |
| weforge-method | `route-audit-ca494d7` | `cea5ba1` |
| pentaxis93-city | `patches/4582f4a`, its patch still open | `735d253` |
| pentaxis93-city | `patches/861455a` | `f59193b` |

weforge-docket, gazette-works, and gazette-craft held no unowned branch with
changes `main` lacked.

## What a branch's state was read from

A branch was taken as holding nothing `main` lacks where its head was an
ancestor of `main`, where merging it would change nothing, or where each of its
commits was on `main` as the same change. For the rest, the lines each branch
added were looked for in every version `main` had held of the same file, and an
owner was looked for in the planning stores of the city and its member rigs.

## Commits that no canonical home held

The members' checkouts on the city's host held many local branches and detached
worktrees with commits no canonical home had, most of them the last days' work
and some from September. Nothing in the city pushes a session's commits when it
ends or restarts, and nothing reports such a commit. That gap is filed in the
city's store.

## What was not done

The weekly check outside the city was not built, and was not run against this
reading. A check that reads the seed cannot see the two private members.
