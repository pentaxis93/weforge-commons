# 52. A project may place its own check before everything its city writes to GitHub, in a sender that alone can write

Date: 2026-12-23

## Status

Proposed

Amends
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md).

## Context

A branch, a commit message, and a pull request's text are public once they
are sent to a public repository, and deleting one does not recall a copy
already made. A hosted city's sessions can read material that is private to
its project. Under
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md)
they also use the tokens of the project's GitHub App, which write, within the
App's grants, to every repository it is installed on. So nothing on the
machine stands between what a session writes and GitHub.

A check the sessions themselves call does not close that. Every session of a
city runs in one account, which can skip a check it has to call and can edit
the settings that would name one.

The design is in weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`,
`docs/superpowers/specs/2026-12-23-outbound-check-design.md`). The decision
is recorded here because it binds the pack, which holds the GitHub adapter
and the sender's program, and the repository that declares WeForge's hosts,
whose machines carry the accounts and the checks.

The courses declined: a check named in the city's or the project's settings,
which a session can edit; a check run in the account that holds the App's
key, which would process a session's input beside that key; and a gate
repository with the check as its hook, whose branches would have to be kept
equal to GitHub's.

## Decision

**A machine may be declared with a sender, and there the sender alone writes
to GitHub.** The sender is an account of its own, beside the account that
holds the App's key and the account the sessions run in. It alone reads a
token that can write, and the sessions' account reads a token that can only
read. The GitHub adapter hands every write to the sender: a push, a deletion,
or a call that is not a read. The sender takes only a closed list of calls,
each with exactly its fields, since GitHub's API can also write files from
encoded text; a verb built later adds its entry. It runs the project's check
on what it was handed and, where the check passes, sends that itself. A push
is checked and sent from a copy no session can write, and a text is held in
memory from the check to the send, so what is checked is what is sent.

**The check is the project's own, and nothing is sent without its word.** It
is a program in the sender's account, with the project's list beside it. It
is found by the number GitHub gives the repository, which a rename or a
reused name does not carry to another repository's check. The hand that
deploys the machine places it, and no session can read, place, or change it.
For a push it can read everything new to what GitHub held when the sender
last asked: each commit with its message, each file's name, and the files of
every commit on the way. For a call it is given every field. Where a
repository has no check, or its check cannot run, fails, or runs too long,
nothing is sent. What a check matched is never printed or logged, and the
sender's answer names only the part it refused. A repository its owner wants
unchecked gets a check that passes.

**The sender stands before the App.** On a machine that has held the sender
since it first held the App's key, the sender is on, and shown to send
nothing, before the App is registered, so no session there ever holds a token
that writes. For a repository's owner it stays one act: one installation of
the App names the repositories. A repository gets nothing sent until its
check stands, and work on the chosen repository stays suspended until the
drill's proofs are recorded. A machine whose sessions have held a token that
writes goes the longer way the design gives.

**The limits are stated.** The sender does not hold against the machine's
administrator or the deploy's own login; against another credential in the
city's account, whose absence is a standing condition of the machine; against
the network elsewhere; or against content the check does not recognize, since
a session that sets out to encode or split a text defeats any list. A
workflow file a city pushes is checked like any other file, and what GitHub's
automation then does is past the sender. What a workflow fetches or publishes
is either content the check passed or content that had already left the
machine another way, so automation opens no first way out. Two settings of a
protected repository are conditions beside it: GitHub Actions' own token set
to read, and no secret in a workflow. The design lists the rest.

## Consequences

ADR 0033's account apart from the sessions still holds the App's key and
makes the tokens. On a machine with a sender it makes two: one for the
sessions, written only where GitHub's answer grants nothing above read, and
one that writes, for the sender. A machine never declared with a sender
behaves as before. One that has had a sender and is declared without it makes
no tokens, so a declaration rolled back stops the factory and does not open
it.

On a machine with a sender, the forge contract's `create-repository` is
refused until a later design.

The names the pack and a machine's declaration share, the declared file, the
sender's directory, its socket, and the accounts, are the design's.

A check for Radicle and a check of what a session reads are not decided here.

The cost taken is that a check that cannot run stops the city's writes to its
repository, and that refusals let a session probe whether a text is on the
list.
