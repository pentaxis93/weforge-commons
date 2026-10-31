# 11. A service reports a repository's status in a document the seed advertises

Date: 2026-10-30

## Status

Accepted

## Context

A WeForge service acts on a repository from the files the repository commits
and records what it did in a journal only the operator reads. WeForge Pages is
gaining chosen labels, where a repository asks for a name such as
`docs.weforge.page` that another repository may already hold. A publisher must
be able to learn that verdict, and every other verdict on their names, from
the `weforge` command, which is WeForge's primary interface today, and later
from a website view. CI and Docket will have verdicts of their own to report.

Three places for those verdicts were weighed in weforge-infra's chosen labels
design (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`,
`docs/superpowers/specs/2026-10-30-chosen-labels-design.md`). The registry
could carry every service's state, but it would have to learn each future
service, and each service's state would gain a second owner. The command could
recompute the state from the seed's list and the repository's files, but it
cannot know who holds a label or whether a deploy succeeded. Each service can
publish its own verdicts once, where the command, the explorer and anyone can
read them. The design chose the third, from these passages:

- Gregor Hohpe, *The Software Architect Elevator*, 978-1-492-07754-1,
  `softwarearchitectelevator.epub`, sha256 `5033c5d7…`,
  `OEBPS/ch30.html#idm46778096723896` "Asking Doesn't Scale—Build a Cache!"
  and `#idm46778096707752` "Self-Service Is Better Service". Answer once "so
  that everyone can see (and search) the answer", and offer functions as
  service APIs that others can build their own interfaces on. This decides
  that a service publishes its verdicts rather than answering for them
  through the registry or the operator.

A shape held only in prose binds no writer and reader to one definition, so
the document is held as the registry API is held: as a contract in the weforge
repository, with a crate that both sides compile against.

## Decision

A WeForge service reports how it sees a repository in one public JSON document
per repository, which it rewrites after every run and serves read-only to any
origin. The seed's discovery document advertises each service under its
`services` member, a map from the service's name to its public addresses,
among them `status`. A repository's document is named `<rid>.json` under that
address, with the repository ID in full, `rad:` and its case kept, as in
`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr.json`. WeForge's seed advertises Pages as
`{"pages": {"status": "https://pages.weforge.build/status/"}}`.
`weforge status` reads the registry's status for the repository and then the
document of each service the seed advertises. It needs no key and changes
nothing. A service that answers 404 holds nothing for the repository.

The document's shape is a wire contract in the weforge repository
(`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`), `contracts/service-status.md`, with the
crate `weforge-status-api` in its workspace. The writing service and the
reading command both compile against that crate, and a service pins it by
revision. The contract follows the registry API's evolution rules: a member
may be added, optional to readers, and a reader ignores members it does not
know; renaming or removing a member, changing its type or meaning, or making
an added member required is a breaking change and the only reason
`schema_version` changes. WeForge Pages is the first service to report.

## Consequences

The weforge repository adds the contract, the crate, the discovery document's
`services` member with the registry's configuration for it, and
`weforge status`, citing this record. weforge-infra's Pages poller writes its
documents with the crate, serves them at that address, and the seed's registry
advertises it. A later service reports through the same member and contract,
extending the shape under the contract's rules, and a website view, such as
the explorer's, reads the same documents.

A status document is public, so it carries only facts that are already public:
the repository's files, the seed's list and what the service serves. Anything
a service cannot disclose stays in its journal.

Publishers learn the command with the `weforge` client release that carries
it. The weforge README and the explorer's `/pages` guide and `agents.md`
describe `weforge status` when that release is published.
