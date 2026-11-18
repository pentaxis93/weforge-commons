# 23. A review is recorded through the forge contract, and names itself as the factory's own

Date: 2026-11-11

## Status

Accepted

Amends
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md).

Amended 2026-11-18 by [ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md):
the record's fixed sentence no longer says the review is made under the
author's identity, and reads "This is the factory's own review, made by a
separate session of the factory, and not a second person's approval."

## Context

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
has every forge operation of the loop go through the pack's forge contract,
the program `weforge-forge` and its six verbs: `default-branch`, `state`,
`propose`, `merge`, `delete` and `push-ref`. None of them records a review.
On Radicle the pack's `ship` skill records an accepting review on the patch
with Radicle's own commands, which is a second path to the forge beside the
contract.

[ADR 0022](0022-on-github-the-factory-works-as-the-person-s-account-and-writes-only-to-what-that-account-owns.md)
has the factory work on GitHub as the person's account, so the factory is the
author of every pull request it opens. GitHub's convention is that an
approval comes from another account.

The operator approved the answer on 2026-11-11, in the spec of the change
`github-adapter`, after an outside review and one round of changes. The spec
is weforge-method's (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`)
`docs/superpowers/specs/2026-11-11-github-adapter-design.md`. It is recorded
here because it changes the contract ADR 0020 decides, and because what a
review's record claims is read by everyone who reads a delivered change on
either forge.

Two places for the review were weighed:

- *An approval through a second identity*: it would look like independence
  and prove none, since whoever holds one key on the machine holds both.
  Declined.
- *A comment on the pull request, in a fixed form that says what the review
  is*: chosen, with the same sentence in a Radicle review's message.

The factory's reviews are real: a separate session, a fresh context, often
another model. What one key cannot show is that a second party looked, so the
record claims no more than it shows.

## Decision

The forge contract gains two verbs, `review` and `reviews`, and has eight.

`review` records a review of a proposal at a named head, with a verdict,
accept or reject, a SHA-256 fingerprint and a body. It refuses `head-moved`
when the proposal's head is another commit. The adapter writes the record's
fixed part: the verdict, the head, the fingerprint, and the sentence that
this is the factory's own review, made by a separate session under the
author's identity, and not a second person's approval. On GitHub the record
is a comment on the pull request; on Radicle it is a review of the patch,
whose message carries the same fixed part.

`reviews` returns a proposal's recorded reviews: each one's verdict, head,
fingerprint and author, and whether it counts. A review counts when its
author is the running identity or someone with authority over the
repository: on Radicle a delegate, and on GitHub an account to which GitHub's
reading of permissions gives write access or more. The association GitHub
prints beside a comment is not used, since it calls an invited reader a
collaborator, and on a public repository anyone may post a comment that
carries the fixed part. A Radicle review recorded before the adapters
implement `review` has no fingerprint and is reported without one.

The factory gives no approval under a second identity.

## Consequences

ADR 0020's count of the contract's verbs becomes eight.

The pack's `ship` skill decides whether to review from `reviews` and records
its review with `review`, and names no forge's commands for it. Both
adapters implement the two verbs.

A delivered change on GitHub carries one comment that records the factory's
review and says what it is. When a repository's rules withhold a merge for
lack of another person's approval, the contract's `merge` refuses with
`blocked`; the factory does not supply that approval under a second identity.

The cost taken is that on GitHub the factory's review is a comment and not an
approval, so a reader learns what was reviewed from the record and not from
GitHub's own mark.
