# 22. On GitHub, the factory works as the person's account, and writes only to what that account owns

Date: 2026-11-11

## Status

Superseded by [ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md) on 2026-11-18.

## Context

[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md)
has the factory deliver to GitHub as well as Radicle. It did not say whose
identity the factory holds there, or what it may write to.

[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
found the identity in the Radicle ontology: a key is a node's and a node is a
device's, so a worker on Babbie runs as Babbie with Babbie's keys.
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
has the factory work as the person who installs it, with that person's keys,
and what it delivers is theirs. On GitHub an account is a person's and not a
machine's, so there is no device's identity to give the factory.

The operator approved the answer on 2026-11-11, in the spec of the change
`github-adapter`, after an outside review and one round of changes. The spec
is weforge-method's (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`)
`docs/superpowers/specs/2026-11-11-github-adapter-design.md`. It is recorded
here because it binds the pack, the hosts the factory runs on, the
repositories that declare them and every project the factory delivers to on
GitHub.

The operator set the boundary in that spec: nothing reaches another person's
project in the operator's name, and the operator files every issue, pull
request and comment in someone else's repository by hand.

GitHub's documentation, read on 2026-11-11, gives the means. A fine-grained
personal access token reaches the resources of one owner; it cannot
contribute to a public repository its owner does not own, nor to one where
the person is a collaborator. Such a token may have no expiry, and GitHub
revokes one unused for a year. The documentation supports the boundary, with
one unanswered report of such a token opening an issue in a public repository
it did not own, so the spec does not take the claim on trust.

The spec weighed the token's permissions and declined two:

- *Administration*: no verb of the forge contract needs it, and with it any
  unattended session could delete or transfer a repository, or make a private
  one public.
- *Write on Actions*: reading a commit's runs is all the contract's `ci` state
  does, and re-running or cancelling a run is a power no part of the factory
  could use, since nothing reaches GitHub but the contract.

## Decision

On GitHub the factory works as the person: `gh`, authenticated as that
person. For someone who has logged `gh` in themselves, the factory adds
nothing to that login. This is the GitHub reading of ADRs 0015 and 0019.

On Babbie the agents and the operator share the operator's GitHub account.
The credential is one fine-grained personal access token whose resource owner
is the operator's personal account, covering all of its repositories, with no
expiry, and with these permissions: read and write on contents, pull
requests, issues and workflows; read on Actions and on commit statuses; and
the permission GitHub calls repository creation. It carries no
administration, unless the trial finds that creating a repository needs it,
for that reason alone.

The factory writes only to what that account owns. In the operator's own
repositories the agents work freely, short of deleting one, transferring it
or changing who can see it. In anyone else's repository they have no power to
file an issue, a pull request or a comment. The token enforces the boundary,
and the Method states it, in the forge skill and in its README.

The boundary is tested before it is relied on. With the token, an issue, a
comment, a push and a pull request are attempted in a repository of an
organisation of the operator's, which the personal account does not own and
the operator's account can itself write to, and each must be refused; the
same four writes on a repository the account owns must succeed. GitHub's
answer to each attempt is recorded. A write outside the account that succeeds
is a finding that stops the change's drill, and the operator decides what
follows.

The token is never text. It appears in no bead, mail, patch, report, prompt,
command line or URL, and reaches `gh` by `gh`'s own means. The path of a
secret is not a secret. Every write the factory makes to GitHub on Babbie is
made with the token, and none with a broader credential the machine holds,
such as an SSH key that reaches further than the token does.

## Consequences

Creating the token and placing it as a secret is an act only the operator can
do. weforge-infra declares the secret, readable by the operator's account
alone, and pentaxis93-nix-config declares `gh` among Babbie's tools.

The pack's GitHub adapter writes to GitHub only over HTTPS with the
credential `gh` holds, whatever form a checkout's remote has, and lets git
use no other credential helper and prompt at no terminal.

The forge skill and the pack's README state the boundary, and a session reads
it there.

A pull request, a comment or a push the factory makes on GitHub carries the
operator's name, the same as the operator's own. A reader tells the factory's
work from the person's only by what the work says of itself, which is why a
review's record names itself as the factory's.

GitHub revokes a token unused for a year, so a factory left idle that long
needs a new token.

The cost taken is that the agents on Babbie hold, in the operator's own
repositories, every power the token grants, and that the boundary in other
people's repositories rests on GitHub's enforcement of the token, which is
tested rather than assumed.
