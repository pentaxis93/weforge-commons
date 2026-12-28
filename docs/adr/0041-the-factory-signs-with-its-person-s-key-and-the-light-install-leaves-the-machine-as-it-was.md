# 41. The factory signs with its person's key and the light install leaves the machine as it was

Date: 2026-12-12

## Status

Proposed

Amends
[ADR 0019](0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md),
[ADR 0025](0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md)
and
[ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md).

Amended 2026-12-21 by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md):
the light install's forms on a person's own machine are not built, and this
record's decisions that bear only on such a machine no longer bind, its
numbered points among them. A city's own account, whose workers hold no
administrator's right, holds for every city on WeForge's hosting. The GitHub
path that this record's last consequence leaves to the next release, with the
account that holds ADR 0033's GitHub App key, is the private city's. One
Radicle identity and the upgrade's verification are not decided by these
records, and stand until a change of their own.

Amended 2026-12-25 by
[ADR 0057](0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md):
the GitHub path is this city's, on Babbie, and no private city is stood
up.

Amended 2026-12-26 by
[ADR 0058](0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md):
the account rule holds for the operator's one city, on Babbie, and there
is no other city on WeForge's hosting.

Amended 2026-12-27 by
[ADR 0059](0059-no-release-of-the-factory-is-planned-for-others-to-install.md):
no release is planned for others to install, so no upgrade verifies a
release's signed statement.

## Context

On 2026-11-11 the operator chose the light install in ADR 0019 so that a
person could try the factory on their own machine without setting up a
virtual machine and could uninstall it easily. The work the factory
delivers belongs to that person. On 2026-11-18 the operator gave the
factory an identity of its own on each forge in ADR 0033. The light
install revisits that choice on Radicle. The factory's agents do the
person's work, so it is the person's reputation that grows with the key
that signs it. The agents also run unattended and can be steered by
material they read, so a first trial must protect the person's
credentials unless the person chooses to share their account.

The decisions and their reasons are recorded in the light-install spec
in weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`,
`docs/superpowers/specs/2026-12-04-light-install-design.md`).

## Decision

**One Radicle identity.** The factory signs with the person's key. On
Radicle this replaces ADR 0033's decision of 2026-11-18 that the factory
signs as itself with a node identity of its own. On 2026-12-04 at 18:46Z
the operator chose this because a second key would split the person's
record and leave their work under an identity others would not recognize.
A person with a Radicle identity on the machine chooses between that
identity and one made for them, with neither preselected. A person
without one gets a new identity. The operator limited the choice at
18:49Z that day to the local Radicle profile and its node, because that is
where the person's identity has its history.

**Where the factory runs.** On 2026-12-04 at 15:32Z and 18:46Z
the operator chose to run the factory on a new key in a separate account
that the installer creates and the uninstall removes. The separate
account keeps the person's other credentials out of the workers' reach.
On the person's existing identity the factory runs as them, in their
own account on their existing node, with access to what that account
holds. The person chooses that access when they choose their identity.

**The key and the work stay with the person.** The operator decided on
2026-12-04 at 18:46Z that a new key belongs to the person from its
creation, because it is a lasting identity. The key is never destroyed.
On a new key the uninstall hands it back with its node's state and the
work, including work held only on that node. On the existing identity
the person's key and node stay where they are. The operator's
2026-12-04 rule is that uninstall removes only what the installer made
and preserves the person's repositories, city records, and keys. That
is how the machine is left as it was and the person keeps what the
factory delivered.

**Nix and Linux.** On 2026-12-04 the operator chose to install Nix where
it is absent so the one install command supplies what the factory
requires. Uninstall removes Nix only if this installer put it there and
nothing else has come to depend on it. If the person has since used that
Nix installation for a profile or root of their own, it stays with their
work. The operator also limited Release 1 to Linux on 2026-12-04 because
they had no Mac on which to test or support the install.

**Administrator rights.** The install leaves no administrator's rule.
The operator's 2026-11-18 decision that the release ships no passwordless
sudo was narrowed on 2026-12-05 so the check that workers hold no
administrator's right applies to the separate account on a new key.
The release is proven on WeForge's own machine, and its workers hold no
root there or in the product. On the person's existing identity, the 18:43Z
and 18:54Z decisions on 2026-12-05 call for the installer to disclose any
existing rule that lets the account become administrator without a
password before proceeding with the person's choice. The disclosure
lets the person judge what unattended workers could do with that access.

**Upgrade verification.** ADR 0025 makes upgrades an act of the owner
alone and requires a verified release signature. The light-install spec
carries that gate into the install and upgrade through the statement
signed by the release signers. The statement names the revision that
the tag points to and binds it to the factory delivered to the machine.
An upgrade verifies that statement before switching. This amends
ADR 0025's requirement to verify the signature of the release tag.

The following numbered points are the liaison's readings of “Answered
from silence” until the operator has read that section.

- **3.** A new-key uninstall can leave a kept directory in the person's
  home. Its contents are the person's own identity and work returned to
  them, which they can delete if they want nothing kept.
- **4.** On a new key the factory starts at boot, so a reboot does not
  add a manual start to the trial. The person can stop it with their
  command.
- **5.** The installer refuses a new-key install if the person's home
  is open to other accounts. Otherwise the separate account could
  reach what it was made to protect. The person can close their home
  and run the install again. The install on their existing identity
  makes no separate account and has no closed-home requirement.
- **7.** System logs and account-tool backups remain after uninstall,
  and the closing words say so. Those are records the system keeps of
  itself.
- **8.** On the person's existing identity the factory starts with
  their session, or at boot if their account already lingers. The
  installer leaves lingering as it found it because the setting
  affects the whole account.
- **9.** On a new key the administrator keeps a copy from the time it
  is made, outside the factory account, and the uninstall hands that
  copy back. This preserves the key even if a worker overwrites the
  copy it signs with.
- **10.** The existing-identity form still uses the owner's merge
  setting. [ADR 0031](0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md)
  ships that setting off, and the owner decides when to turn it on.
  The liaison confirmed this reading on 2026-12-05 at 18:31Z.
- **12.** On a new key, beside a Gas City the person already runs,
  the factory's supervisor takes a port of its own. This makes the
  offered new-key form usable when the existing supervisor holds the
  usual port.
- **13.** If the person already had a `weforge` command, uninstall keeps
  it at the newer version. Its factory verbs say no factory is
  installed. The person keeps a working command without being sent
  back to an older version.

## Consequences

The operator decided on 2026-12-05 at 18:54Z that the person has one
Radicle identity in both forms. It owns their repositories, signs
their agents' work, and gives their word on a merge. The newcomer owns
their repository, and WeForge itself runs on one identity.
Where both carry that identity, nothing on a proposal tells the
owner's words from the factory's, and the factory reads none of them
([ADR 0034](0034-a-build-ends-at-its-reviewed-proposal-where-its-owner-merges-and-the-forge-is-the-record-of-the-owner-s-verdict.md)).
On a new key the separate account and the cautious merge default are the
safeguards.

The account beside the factory's that holds the GitHub App key in ADR
0033 belongs to the next release, when the GitHub path is built.
