# 33. The factory signs as itself on every forge, and on GitHub it is an App its owner registers and installs

Date: 2026-11-18

## Status

Proposed

Supersedes
[ADR 0022](0022-on-github-the-factory-works-as-the-person-s-account-and-writes-only-to-what-that-account-owns.md).
Amends
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md),
[ADR 0023](0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md)
[ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
and
[ADR 0020](0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md).

Amended 2026-12-12 by [ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md):
On Radicle the factory signs with the person's key and has no identity of its own.

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the GitHub App stands for a hosted city that builds to GitHub, and what this
record requires of the light install falls with ADR 0019.

Amended 2026-12-23 by
[ADR 0052](0052-a-project-may-place-its-own-check-before-everything-its-city-writes-to-github-in-a-sender-that-alone-can-write.md):
on a machine with a sender, the tokens the sessions use can only read, the
sender alone uses the token that writes, and `create-repository` is refused
until a later design.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
the GitHub App stands for the operator's one city, on Babbie.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release of the factory is planned for others to install, so no release's
gate brings it about that the workers hold no root. That rule is this city's
own, and what this record says of the key until it holds stands.

## Context

[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md)
has the factory work as the person who installs it, "with that person's
keys".
[ADR 0022](0022-on-github-the-factory-works-as-the-person-s-account-and-writes-only-to-what-that-account-owns.md)
read that onto GitHub: the factory is `gh` logged in as the person, through a
fine-grained personal access token of no expiry, and on Babbie the agents and
the operator share the operator's GitHub account. On Radicle the reading was
already different: a key is a node's, so Babbie signs as `babbie`
([ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)).

The design of the feature `owner-merge` then had the factory write on a
proposal under its owner's own name, marked by a fixed line, so that the
factory's words and its owner's could be told apart on one account. The
operator said, on 2026-11-18, that their approval of that spec did not cover
the item: what they had stated was a fact of Radicle, that a node signs as
itself.

The operator decided on 2026-11-18, at about 04:49Z: on every forge the
factory signs as itself, and the owner signs as themselves. On GitHub the
factory acts through a GitHub App of its own, registered by the owner for
their factory and installed on the repositories they choose, with short-lived
tokens from the App's key and never with the owner's login. Their reason is
one principle on both forges. It also retires the mark on the factory's
comments, lets GitHub notify the owner of the factory's pull requests, makes
the owner on a proposal simply the human account, and keeps the owner's
credentials away from the workers. Two other courses were put to them and
declined: a machine account, because it looks like a person, carries a
long-lived token and is a second account for every adopter to keep; and the
owner's account with a mark.

The design that carries the decision was made on 2026-11-18 in the revision
named `factory-identity` of weforge-method's
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`) specs of `github-adapter` and
`owner-merge`, and read against GitHub's documentation of that day. It is
recorded here because it binds the pack, the hosts the factory runs on, the
release's install and every project the factory delivers to.

GitHub's documentation gives the means. An installation access token expires
after an hour; it is made by signing a JWT of at most ten minutes with the
App's private key; it can be narrowed when it is made to fewer repositories
and permissions than the installation holds; and it "cannot be granted access
to repositories that the installation was not granted access to". GitHub
calls the private key "the single most valuable secret for a GitHub App". An
owner installs an App on "All repositories" or "Only select repositories".
"Pull request authors cannot approve their own pull requests."

## Decision

**On every forge the factory signs as itself, and its owner signs as
themselves:** in its proposals, its comments, its reviews and its commits.
What the factory delivers is still its owner's.

**On Radicle** the factory's node signs with its own key, as Babbie does. A
light install, which ADR 0019 gave the adopter's own keys, needs a node
identity of the factory's own; that is a requirement on the change that
builds the install.

**On GitHub** the factory is a GitHub App that its owner registers from the
WeForge pack's manifest, by GitHub's manifest flow, and installs on the
repositories they choose. The install proposes the name `<owner's
login>-weforge`, which the owner may edit on GitHub's page; WeForge's own
factory on Babbie is `pentaxis93-weforge`. The factory acts with installation
tokens of at most an hour, and never with its owner's login. Its commits
carry the App's bot name and its noreply address as author and committer.

**The boundary is the installation.** The factory writes only to the
repositories its owner installed its App on, and the owner chooses them one
by one. The test of the boundary is a write refused on a repository that the
owner's account owns and the installation does not include: the account could
make it, so the refusal is the App's.

**The App holds the permissions the forge contract uses and repository
creation**, since the operator requires that the factory's agents can
create repositories, as `github-adapter`'s approved spec states it. It holds no
administration, so no session can delete, transfer or reconfigure a
repository, or change who can see one.

**The App's key is the factory's one lasting credential, and the sessions
do not hold it.** A program apart from the sessions holds it, and makes the
tokens the sessions use. In every form of the factory the key is written
straight into that program's own account, apart from the workers' account,
and rests nowhere else; it is not readable by the workers' account. What
makes that true is the release's gate that the factory's workers hold no
root, no passwordless sudo included, on Babbie and in the product, which
the operator decided on 2026-11-18; until that gate lands, a session that
escalates can read the key. A
lost key is replaced by a new one from the App's settings, not restored from
a copy. A token is never put on a command line, in a log, or in any record or
message. Nor is the one-time code GitHub's manifest flow returns, since
whoever exchanges it first receives the key: the owner exchanges it at a
terminal, or pastes it into the prompt of the program that exchanges it,
and never into mail, a bead or any store.

## Consequences

ADR 0022 is superseded. Its boundary in other people's repositories survives
here in a stronger form, since an App reaches only where it is installed.
The fine-grained token it described is revoked by the operator once Babbie's
App is proven, and its secret is removed.

ADR 0019's decision that the factory works "as that person, with that
person's keys" becomes: the factory works for that person, under an identity
of its own on each forge. The light install and the box stand.

ADR 0023's fixed sentence becomes "This is the factory's own review, made by
a separate session of the factory, and not a second person's approval",
which is true on both forges. The factory still gives no approval under a
second identity, and on GitHub it could not: it is the author of every pull
request it opens. Its owner is not, and can now approve, request changes, and
meet a repository's rule that needs an approval.

ADR 0031's sentence that the factory works with its owner's keys becomes
that it works with credentials its owner granted. Its conclusion stands: a
setting holds the product's own paths, and what makes a branch unwritable is
the forge.

An adopter whose work is on GitHub registers and installs an App at install,
from any browser and a terminal on the factory's machine.

On GitHub the factory's commits stop counting toward the owner's own account
activity.

ADR 0020's forge contract gains a verb, `create-repository`, through which
the factory's agents create a repository in the owner's account on GitHub;
GitHub grants the App access to a repository it creates. The App may create
a public repository as well as a private one, the visibility always named
by the caller, and cannot delete or change one that exists.

On Babbie the operator's own GitHub login is removed from the account the
workers run as, with the fine-grained token's revocation, because Babbie
becomes the factory's machine and the factory's path uses no credential of
the owner's.

A light install creates an account for the factory at install, apart from
the owner's own, which the change that builds the install records by
amending ADR 0019 again; it creates the minter's account beside it, as the
box and Babbie have one. The factory's path uses no credential of the
owner's in any form: the adapter reads no stored login, and its git calls
read none of a person's configuration. Until the release's gate that the
workers hold no root lands, a session that escalates can reach what the
other accounts on its machine hold, the key among it.

Until a change of its own, Babbie's commits on Radicle still name the
operator's git identity. That change, and the light install's own Radicle
identity, are filed for the work that owns them.
