# 19. The factory's front door is a light install in the adopter's own account, and the box is its always-on form

Date: 2026-11-11

## Status

Superseded by
[ADR 0045](0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md)
and
[ADR 0047](0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md)
on 2026-12-21: the ecosystem has no front door and WeForge offers no light
install for strangers, and a factory WeForge serves runs in a city of its own
on WeForge's hosting.

Amends
[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md).

Amended 2026-11-18 by [ADR 0033](0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md):
the factory works for the person, under an identity of its own on each forge,
not with the person's keys; what it delivers is still theirs.

Amended 2026-12-12 by [ADR 0041](0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md):
on Radicle the factory signs with the person's key, whether they bring it or
the installer makes it for them. This replaces the factory's own Radicle
node identity under ADR 0033. The light install has two forms. With the
person's existing key the factory runs in their account, and on a new key
the factory runs in an account of its own.

## Context

[ADR 0017](0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md)
delivered the factory as a box of its own, a guest on the adopter's machine or
the same environment on a server, and never installed it into the adopter's
own account by default. Its reason was that the factory's workers run
unattended and hold whatever their account holds, which on a person's own
account is the person's keys, tokens and files. It declined the install into
the adopter's account as the first build and left it possible later.

The operator revisited it on 2026-11-11, in the strategy session
`release-milestones`, which set the first release of the new WeForge: the
factory, released for a person to install and try. It is recorded here
because it binds every member the factory is built from and the repository
that builds it, as ADR 0017 does.

The operator's reason is the first trial: "For a first trial of a new
package, it really should be low friction. It shouldn't require setting up
new VMs. It should be an install with an easy uninstall."

On the factory working as the person, the operator said: "If I install that
software factory on my computer, that's a tool that I'm using, and it's now
my work, submitted with my key, because that's my hand using my hammer." This
applies to the adopter what
[ADR 0015](0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md)
found for Babbie, that a worker runs as its machine with its machine's keys,
and what
[ADR 0018](0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md)
decided of the active pole, that it is whoever holds the key. No guardrail is
built ahead of need.

A factory that runs day and night still needs a home that stays up, such as
Babbie, a person's VPS or Cloud. The box remains that home.

The session declined keeping the box as the only first build, which was
ADR 0017's choice of 9 November. It made the first trial cost a virtual
machine.

## Decision

A person first installs WeForge's factory into their own account, from the
site, and removes it with an uninstall that leaves the machine as it was.

The factory then works as that person, with that person's keys, and what it
delivers is theirs.

A factory that runs day and night lives in a box of its own, on the adopter's
server or on WeForge's.

The install and the box are both built from the one definition that WeForge
maintains and that its own machines consume.

## Consequences

ADR 0017's rule that the factory is never installed into the adopter's own
account by default is reversed. Its reason for the box becomes giving the
factory a home that stays up.

The definition has the forms of two consumers from its first design: an
account and a machine.

The box's change follows the release instead of preceding it.

A release of WeForge is still a release of the definition's whole pinned set.

The adopter's project is no longer private because a guest is built around
it. It stays private because nothing publishes it until the adopter does.

The cost taken is the one ADR 0017 named: the factory's workers, running
unattended in the person's account, hold whatever that account holds.
