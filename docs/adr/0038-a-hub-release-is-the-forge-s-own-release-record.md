# 38. A Hub release is the forge's own release record

Date: 2026-11-28

## Status

Accepted

## Context

A project that builds binaries needs somewhere to put them: an address a
newcomer can `curl`, that does not change, and that does not add the files'
megabytes to the repository's history with every release. WeForge's Hub is to
give that to any repository registered on its seed.

The operator's requirements of 2026-11-26, which this record carries out, are
three. Binaries never enter a repository's history. An installer's address is
final, so the Hub gives a final address from the first day and never changes
it. And upstream comes first: the release record is the one Radicle
Artifact, Radicle's own tool for releases, already defines, and nothing is
designed beside it before it has been read. Prayer Wheel, about to publish its
first binaries, showed the need, and neither place WeForge had for them would
do.

The Hub will read GitHub as well, in a later change. The terms below are
therefore defined so that they hold on both forges, and the service is built
from them.

## Decision

The Hub adds no release format, takes no upload and holds no publishing
credential. On Radicle, a Hub release is Radicle Artifact's record, adopted
whole and bound to a canonical annotated tag. A project publishes with
upstream's tool, and the Hub fetches the files the record names, checks each
against the record's hash and serves it.

The Hub's own terms, with what each means on Radicle, where the first service
is built, and on GitHub, where a later change will build one:

| Term | Meaning | On Radicle | On GitHub |
|---|---|---|---|
| Release | A version of the project its maintainers published, bound to a tag | A Radicle Artifact record bound to a canonical annotated tag | A published GitHub Release bound to a tag; a draft is not one |
| File | A named sequence of bytes in a release, fixed once the Hub serves it | An artifact: a name and a BLAKE3 content ID the publisher signed, so the Hub checks the bytes against the publisher's word | A release asset; GitHub's record holds no signed hash, so the Hub records the hash of what it first took and holds the file to that |
| Version | The tag's name read as a semantic version | The same | The same |
| Candidate | A release whose version has a pre-release part, or that the forge marks as a pre-release | By the version | By the version or GitHub's prerelease flag |
| Latest | The highest final version the Hub serves complete | Derived by the Hub | Derived by the Hub the same way |
| Publisher | Whoever the forge proves is a maintainer | A delegate, by signature | An account with write access |
| Withdrawal | A maintainer's lasting statement that a file must not be used | A redaction in the record | GitHub has none; a deletion there is a removal |
| Removal | A file or release that is no longer in the forge's record | A deleted release, or a tag no longer canonical | A deleted asset or release |

Two rules hold on both forges.

- **A served name is bound to its bytes for good.** Once the Hub has served a
  file, its version and name are bound to those bytes for good. After a
  withdrawal or a removal the address answers 404 and is never given other
  bytes, so a mended file is a new version.
- **The project's place in an address is the Hub's to name.** A Radicle
  repository is named by its ID or by a label, and a GitHub repository, whose
  name has two parts, under a first segment reserved for its forge. The
  segments `gh` and `github` are reserved for that, and a project's label is
  never one of them.

The publisher signs and the Hub signs nothing. The Hub serves a release a
delegate wrote and holds no key worth stealing. A project that wants a proof
independent of the forge signs its own files with a delegate's key, as
ordinary files of the release, and the Hub requires none.

## Consequences

Radicle's record is signed by a delegate's key, and GitHub's is whatever an
account with write access did. The Hub's rule is therefore "the project's
maintainers, as the forge proves them", and no stronger.

Under upstream's trust, one delegate is enough. The tag is the delegates'
statement under their threshold, but the files are not: any one delegate can
make a release for a canonical tag, add a file to it at any time, and withdraw
any file for good. A project with several delegates takes this with upstream's
trust model, and the publisher's guide says so.

Who vouches for a file's bytes differs by forge. On Radicle it is the
publisher's signed hash, checked before the Hub serves anything. GitHub's
record vouches for no bytes, so there the Hub's first copy does: the Hub holds
the file to the hash of what it first took.

Because a served name never takes other bytes, a project that registered the
wrong file mends it with a new version, as on PyPI, crates.io and npm, and not
under the same name.

This record binds weforge, weforge-infra and every project that publishes
through the Hub. weforge-infra's design of 2026-11-28, "WeForge Hub Releases",
is the service built on it, and the GitHub side is built from it later.
